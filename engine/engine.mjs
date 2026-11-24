import fs from 'node:fs'
import path from 'node:path'
import { randomUUID } from 'node:crypto'
import { Readable, Writable } from 'node:stream'
import { createInterface } from 'node:readline'
import { once } from 'node:events'
import { migrate, workspaceEnv } from './migration.mjs'
import { actions, decide, direct, initPolicy } from './policy.mjs'
import { localModel, settings as modelSettings } from './local-model.mjs'
import { audioDevices, captureController, gateway, googleConnection, preview } from './media.mjs'

// The pipe is reserved for protocol frames, including when legacy code reports progress.
console.log = console.info = console.warn = (...args) => console.error(...args)
const send = (value) => process.stdout.write(JSON.stringify(value) + '\n')
function fail(error) {
  return error instanceof Error ? error.message : String(error)
}
for (const key of Object.keys(process.env)) {
  if (/^(VERCEL|BLOB_|CRON_SECRET|MASTRO_|NAN_|GITHUB_FRAGUA_|GOOGLE_OAUTH_|GCAL_)/i.test(key)) delete process.env[key]
}
process.env.DEPROCAST_DESKTOP = '1'
process.env.MASTRO_HOST = '127.0.0.1'
process.env.MASTRO_REPROCESO_LOCAL = '1'

const approvedEnvironment = /^(NAN_(API_KEY|BASE_URL|CADENA_[A-Z0-9_]+|MIMO_ID|PARALELO|[A-Z0-9_]+_MODELO|TIEMPO(_FONDO)?_MS)|GEMINI_API_KEY|TAVILY_API_KEY|BRAVE_API_KEY|SUPADATA_API_KEY|YOUTUBE_API_KEY|TELEGRAM_BOT_TOKEN|TELEGRAM_CHAT_ID|MASTRO_(ZONA|TELEGRAM|TOPE_DIA|MOTOR|LLM_BASE_URL|LLM_KEY|LLM_MODEL|EMBED_MODEL|REPO)|DEPROCAST_FRAGUA_REPO|GOOGLE_OAUTH_(ID|SECRETO)|GCAL_[A-Z0-9_]+|GITHUB_FRAGUA_TOKEN)$/

const [mode, root, extra, companion] = process.argv.slice(2)
if (mode === '--migrate') {
  try { send({ ok: true, value: await migrate(root, extra, companion || undefined) }) }
  catch (error) { send({ ok: false, error: fail(error) }); process.exitCode = 1 }
} else {
  try { await serve(root) }
  catch (error) { send({ ok: false, error: fail(error) }); process.exitCode = 1 }
}



async function serve(directory) {
  directory = path.resolve(directory)
  fs.mkdirSync(directory, { recursive: true })
  const secrets = path.join(directory, 'integraciones.env')
  if (fs.existsSync(secrets)) {
    const { parseEnv } = await import('node:util')
    for (const [key, value] of Object.entries(parseEnv(fs.readFileSync(secrets, 'utf8')))) {
      if (approvedEnvironment.test(key)) process.env[key] = value
    }
  }
  workspaceEnv(directory)
  const { servidor, db, rutas, activarFondo } = await import('./src/servidor-app.ts')
  const chat = await import('./src/chat/index.ts')
  const tools = await import('./src/chat/herramientas.ts')
  const models = await import('./src/modelo.ts')
  const nan = await import('./src/nan.ts')
  const { ajuste, fijarAjuste } = await import('./src/db.ts')
  initPolicy(db)
  const originalProvider = (call, options, partial) => {
    if (!nan.nanConfigurado()) throw new Error('Configurá un modelo local en Sistema o una clave de NaN en integraciones.env')
    return partial ? nan.nanChatHerramientasStream(call, options, partial) : nan.nanChatHerramientas(call, options)
  }
  let local = modelSettings(JSON.parse(ajuste(db, 'desktop_model') ?? 'null'))
  let background = false
  const directModule = await import('./src/directo.ts')
  const capture = captureController(db, directModule)
  const google = googleConnection(db, await import('./src/google/oauth.ts'))
  const integrations = gateway(servidor)
  const applyModel = () => models._probarModelo(local ? localModel(local) : originalProvider)
  applyModel()

  function conversation(id) {
    if (!Number.isSafeInteger(id) || !chat.leerConversacion(db, id)) throw new Error('La conversación no existe')
    return id
  }

  const catalogue = rutas.flatMap(([method, regex, handler]) => routeTemplates(regex)
    .filter(template => allowed(template)).map(template => {
      const code = handler.toString()
      const query = [...new Set([...code.matchAll(/q.get(['"]([^'"]+)['"])/g)].map(match => match[1]))]
      const fields = [...new Set([...code.matchAll(/b.([a-zA-Z_][w]*)/g)].map(match => match[1]))]
      return { method, template, file: false, query, fields }
    }))
  for (const [method, template, file, query] of specialRoutes()) catalogue.push({ method, template, file, query })
  catalogue.sort((a, b) => a.template.localeCompare(b.template) || a.method.localeCompare(b.method))

  const isJsonError = result => result && typeof result === 'object' && 'error' in result && !Array.isArray(result)
  async function execute(command) {
    switch (command.op) {
      case 'status':
        return { workspace: directory, model: local, nan: nan.nanConfigurado(), background,
          ffmpeg: (await import('./src/taller.ts')).hayFfmpeg(), listening: servidor.listening,
          migrated: fs.existsSync(path.join(directory, 'migration.json')) }
      case 'diagnostic': {
        const sqlite = db.prepare('PRAGMA quick_check').get().quick_check
        const relation = db.prepare('PRAGMA foreign_key_check').get()
        db.exec("INSERT INTO corpus_fts(corpus_fts) VALUES ('integrity-check')")
        if (sqlite !== 'ok' || relation) throw new Error('El espacio no pasó el diagnóstico SQLite')
        return { sqlite, fts: 'ok', listening: servidor.listening, workspace: directory,
          ffmpeg: (await import('./src/taller.ts')).hayFfmpeg() }
      }
      case 'catalogue':
        return { routes: catalogue, tools: tools.HERRAMIENTAS.map(item => ({
          name: item.nombre, description: item.descripcion, parameters: item.parametros, family: item.familia,
        })) }
      case 'configure-model':
        local = modelSettings(command.value)
        fijarAjuste(db, 'desktop_model', JSON.stringify(local))
        applyModel()
        return local
      case 'enable-background':
        background = activarFondo() || background
        return { background }
      case 'chat': {
        const id = conversation(command.conversation)
        const limit = Math.max(1, Math.min(200, Number(command.limit) || 100))
        const result = chat.ultimosMensajes(db, id, limit, command.before ?? null)
        return { ...result, conversacion: chat.leerConversacion(db, id), pensando: chat.estaPensando(id), vivo: chat.estadoEnVivo(id), actions: actions(db, id) }
      }
      case 'send': {
        const id = conversation(command.conversation)
        const text = typeof command.text === 'string' ? command.text.trim() : ''
        if (!text || text.length > 32_000) throw new Error('El mensaje necesita entre 1 y 32.000 caracteres')
        if (!local && !nan.nanConfigurado()) {
          const { listarPiezas } = await import('./src/corpus.ts')
          const words = [...new Set(text.match(/[\p{L}\p{N}]{4,}/gu) ?? [])].slice(0, 12)
          const ignored = /^(quiero|pod[eé]s|sobre|donde|d[oó]nde|cu[aá]ndo|cu[aá]les|decime|buscar|busc[aá]|tenemos|tengo|podr[ií]as|puedes|archivo|pregunta)$/iu
          const items = new Map()
          for (const word of words.filter(word=>!ignored.test(word))) {
            for (const item of listarPiezas(db, { q:word, limite:4 }).piezas) {
              if (!items.has(item.id)) items.set(item.id,item)
              if (items.size >= 5) break
            }
            if (items.size >= 5) break
          }
          const excerpts = [...items.values()].map(item =>
            (item.titulo ?? 'Pieza') + ' [#' + item.id + ']\n' + String(item.contenido ?? item.extracto ?? '').slice(0,400))
          const reply = excerpts.length ? excerpts.join('\n\n') + '\n\nConfigurá un modelo para conversar y pedir acciones.'
            : 'No encontré una fuente local para eso. Configurá un modelo en Datos y modelos para conversar y pedir acciones.'
          chat.guardarTurnoLocal(db, id, text, reply)
          return { sent: true, offline: true }
        }
        void chat.enviar(db, id, text).catch(error => chat.registrarEvento(db, id, 'No se pudo responder: ' + fail(error)))
        return { sent: true }
      }
      case 'decide': {
        const id = conversation(command.conversation)
        const decision = await decide(db, command.action, id, command.accept === true,
          (name, args) => tools.ejecutarHerramienta(tools.HERRAMIENTAS, name, args, { db, conversacionId: id }))
        const record = db.prepare(`SELECT id FROM mensajes WHERE conversacion_id=? AND rol='herramienta'
          AND CASE WHEN json_valid(texto) THEN json_extract(texto,'$.id')=? AND json_extract(texto,'$.estado')='requiere_aprobación' ELSE 0 END
          ORDER BY id DESC LIMIT 1`).get(id, command.action)
        if (record) db.prepare('UPDATE mensajes SET texto=?, resumen=coalesce(?,resumen), deshacer=? WHERE id=?').run(
          JSON.stringify({ estado: decision.status, resultado: decision.result ?? null }), decision.summary ?? null,
          decision.inverse ? JSON.stringify(decision.inverse) : null, record.id)
        chat.registrarEvento(db, id, 'Acción ' + decision.status + (decision.summary ? ': ' + decision.summary : ''))
        return { status: decision.status, result: decision.result ?? null }
      }
      case 'tool': {
        const tool = tools.HERRAMIENTAS.find(item => item.nombre === command.name)
        if (!tool) throw new Error('Herramienta desconocida')
        const args = command.args ?? {}
        if (typeof args !== 'object' || Array.isArray(args)) throw new Error('Los argumentos deben ser un objeto')
        const run = (name, args) => tools.ejecutarHerramienta(tools.HERRAMIENTAS, name, args, { db, conversacionId: null })
        const result = command.confirmed === true ? await direct(tool.nombre, args, run) : await run(tool.nombre, JSON.stringify(args))
        if (!result.ok) throw new Error(result.resultado?.error ?? result.resumen)
        return result.resultado
      }
      case 'audio-devices': return audioDevices()
      case 'capture-status': return capture.status()
      case 'capture-start':
        if (command.confirmed !== true) throw new Error('Confirmá las fuentes de Directo')
        if (!nan.nanConfigurado()) throw new Error('Directo necesita el proveedor NaN de audio e imagen en integraciones.env')
        return capture.start(command)
      case 'capture-stop': return { session: await capture.stop(), closed:true }
      case 'google-start': return google.start(command.port)
      case 'google-state': return google.state()
      case 'gateway-status': return integrations.status()
      case 'gateway-start':
        if (command.confirmed !== true) throw new Error('Confirmá la apertura de la puerta de integraciones')
        return integrations.start(command.port)
      case 'gateway-stop': return integrations.stop()
      case 'device-code':
        if (!integrations.status().listening) throw new Error('Abrí primero la puerta de integraciones')
        return { ...(await import('./src/dispositivos.ts')).crearCodigo(db), ...integrations.status() }
      case 'takeout-folder': {
        if (command.confirmed !== true || !path.isAbsolute(command.source)) throw new Error('Elegí y confirmá la carpeta')
        const client = await import('./src/takeout/cliente.ts')
        const takeout = await import('./src/takeout/nube.ts')
        const lote = client.loteDe(command.source)
        if (!takeout.loteValido(lote) || lote.startsWith('.')) throw new Error('Nombre de lote inválido')
        const staged = path.join(takeout.dirTakeout(), 'preparados', lote)
        const prepared = await client.prepararTakeout(command.source, { salida: staged })
        const target = path.join(takeout.dirTakeout(), lote + '.jsonl')
        if (!fs.existsSync(target)) fs.copyFileSync(prepared.paquete, target, fs.constants.COPYFILE_EXCL)
        takeout.paqueteListo(db, lote, fs.statSync(target).size)
        const text = await takeout.ingerirPaquete(db, lote)
        const needed = new Set(takeout.faltan(db, prepared.medios.map(item => item.huella)))
        for (const item of prepared.medios) {
          if (needed.has(item.huella)) takeout.recibirMedio(db, lote, item.huella, item.ext.replace(/^./, ''), fs.readFileSync(item.ruta))
        }
        takeout.cerrarLote(db, lote)
        if (local || nan.nanConfigurado()) void takeout.trabajarTakeout(db).catch(error => console.error(error))
        return { lote, texto: text, medios: prepared.medios.length }
      }
      case 'request': {
        if (command.route?.split('?')[0] === '/api/estudio/archivo') {
          if (command.confirmed !== true || typeof command.upload !== 'string' || !path.isAbsolute(command.upload)) throw new Error('Confirmá el archivo del Estudio')
          const estudio = await import('./src/estudio.ts')
          return estudio.crearEstudio(db, { archivo: command.upload, titulo: path.parse(command.upload).name })
        }
        const result = await request(servidor, command)
        if (result?.trabajo && command.wait === true) {
          for (let i = 0; i < 720; i++) {
            await new Promise(resolve => setTimeout(resolve, 500))
            const job = await request(servidor, { method: 'GET', route: '/api/trabajos/' + encodeURIComponent(result.trabajo) })
            if (job?.estado === 'listo') return job.resultado
            if (job?.estado === 'error' || isJsonError(job)) throw new Error(job.error ?? 'El encargo falló')
            if (!job) throw new Error('El encargo ya no está en memoria')
          }
        }
        return result
      }
      case 'file': return workspaceFile(directory, command)
      case 'backup': {
        if (!path.isAbsolute(command.destination)) throw new Error('Elegí una carpeta absoluta')
        const destination = fs.realpathSync(command.destination)
        const relativeToWorkspace = path.relative(fs.realpathSync(directory), destination)
        if (!relativeToWorkspace || (!path.isAbsolute(relativeToWorkspace) && relativeToWorkspace !== '..' && !relativeToWorkspace.startsWith('..' + path.sep))) {
          throw new Error('Elegí una carpeta fuera del espacio actual para guardar la copia')
        }
        const candidate = path.join(destination, 'Deprocast-' + new Date().toISOString().slice(0, 10) + '-' + randomUUID().slice(0,8))
        fs.mkdirSync(candidate)
        const { backup } = await import('node:sqlite')
        await backup(db, path.join(candidate, 'mastro.db'))
        for (const name of ['cargas','adjuntos','taller','tandas','takeout','agentes','capsulas','videos','rescate','drive-cola','archivos-recuperados','bitacora.md','migration.json']) {
          const from = path.join(directory, name)
          if (fs.existsSync(from)) fs.cpSync(from, path.join(candidate, name), { recursive: true, errorOnExist: true, force: false })
        }
        return { backup: candidate }
      }
      default: throw new Error('Operación de escritorio desconocida')
    }
  }
  const input = createInterface({ input: process.stdin, crlfDelay: Infinity })
  send({ ok: true, value: { protocol: 1 } })
  for await (const line of input) {
    let command
    try {
      if (line.length > 16_000_000) throw new Error('La solicitud supera el límite local')
      command = JSON.parse(line)
      const value = await execute(command)
      send({ id: command.id, ok: true, value: value ?? null })
    } catch (error) { send({ id: command?.id, ok: false, error: fail(error) }) }
  }
  // The parent owns this process, including its background jobs.
  process.exit(0)
}

function allowed(route) {
  return /^\/api\//.test(route) &&
    !/^\/api\/(?:mudanza|dispositivo|apps|latido|importar-estado|exportar-estado|zona|rescate\/subir|whatsapp\/webhook)(?:\/|$)/.test(route)
}

function routeTemplates(regex) {
  let template = regex.source.replace(/^\^|\$$/g, '').replaceAll('\\/', '/')
  template = template.replace(/\(\?![^)]*\)/g, '')
  let slot = 0
  const options = []
  template = template.replace(/\(([^()]*)\)/g, (_, pattern) => {
    const marker = '{' + (++slot) + '}'
    if (/^[a-z0-9-]+(?:\|[a-z0-9-]+)+$/i.test(pattern)) options.push([marker, pattern.split('|')])
    return marker
  })
  if (/[()[\]\\?+^$|]/.test(template)) return []
  return options.reduce((result, [marker, choices]) => result.flatMap(route => choices.map(choice => route.replace(marker, choice))), [template])
}

function specialRoutes() {
  return [
    ['GET','/api/exportar',false,['archivos']], ['GET','/api/libreria.csv',false,['tipo']],
    ['GET','/api/corpus/{1}.md',false], ['GET','/api/cuadernos/{1}.md',false],
    ['GET','/api/estudio/qr',false,['d']], ['GET','/api/estudio/plantillas/{1}.zip',false],
    ['POST','/api/chat/archivo',true], ['POST','/api/chat/imagen',true], ['POST','/api/captura/foto',true,['texto']],
    ['POST','/api/diario/audio',true,['conversacion']], ['POST','/api/tandas',true,['tipo','fecha','cuaderno','hoja']],
    ['GET','/api/takeout',false], ['POST','/api/takeout/reintentar',false], ['POST','/api/takeout/nombre',false],
    ['POST','/api/cargas',true], ['POST','/api/finanzas/csv',true], ['POST','/api/estudio/archivo',true],
    ['POST','/api/estudio/{1}/imagen',true], ['POST','/api/estudio/plantillas/importar',true],
    ['POST','/api/directo/{1}/cuadro',true], ['POST','/api/directo/{1}/audio',true],
    ['POST','/api/chat/{1}/voz',true], ['POST','/api/academia/sesion/{1}/audio',true], ['POST','/api/idiomas/{1}/audio',true],
    ['POST','/api/encargos/{1}/entrevista-audio',true], ['POST','/api/encargos/{1}/documento',true],
    ['POST','/api/encargos/{1}/log',true], ['POST','/api/encargos/{1}/sombra',true],
    ['POST','/api/videos',true], ['POST','/api/capsulas',true],
    ['GET','/api/capsulas/{1}/video',false],
  ]
}

async function request(server, command) {
  const method = command.method
  const route = String(command.route ?? '')
  if (!['GET', 'POST'].includes(method) || !allowed(route) || route.startsWith('//')) throw new Error('Ruta de escritorio no disponible')
  const url = new URL(route, 'http://127.0.0.1')
  if (url.origin !== 'http://127.0.0.1' || !allowed(url.pathname)) throw new Error('Ruta inválida')
  if (method === 'POST' && command.confirmed !== true) throw new Error('Confirmá la operación en la ventana de escritorio')
  if (command.upload && !path.isAbsolute(command.upload)) throw new Error('Elegí un archivo local')
  if (command.save && !path.isAbsolute(command.save)) throw new Error('Elegí un destino local')
  const content = method === 'POST' ? JSON.stringify(command.body ?? {}) : ''
  const req = command.upload ? fs.createReadStream(command.upload) : Readable.from(content ? [Buffer.from(content)] : [])
  req.method = method
  req.url = url.pathname + url.search
  req.socket = { remoteAddress: '127.0.0.1' }
  req.headers = { host: '127.0.0.1', 'content-type': command.mime || (command.upload ? 'application/octet-stream' : 'application/json') }
  const parts = []
  let total = 0
  const headers = new Map()
  let file
  let created = false
  const res = new Writable({
    write(chunk, _encoding, callback) {
      this.headersSent = true
      try {
        if (command.save && this.statusCode < 300) {
          if (file == null) { file = fs.openSync(command.save, 'wx'); created = true }
          fs.writeFileSync(file, chunk)
        } else {
          total += chunk.length
          if (total > 12 * 1024 * 1024) return callback(new Error('La respuesta es grande. Usá Guardar en archivo.'))
          parts.push(Buffer.from(chunk))
        }
        callback()
      } catch (error) { callback(error) }
    }
  })
  Object.assign(res, {
    statusCode: 200, headersSent: false,
    setHeader: (name, value) => { headers.set(name.toLowerCase(), value); return res },
    getHeader: (name) => headers.get(name.toLowerCase()),
    writeHead: (code, values) => {
      res.statusCode = code
      if (values) for (const [key, value] of Object.entries(values)) headers.set(key.toLowerCase(), value)
      res.headersSent = true
      return res
    },
  })
  const finished = once(res, 'finish')
  req.on('error', error => res.destroy(error))
  try {
    const handler = server.listeners('request')[0]
    Promise.resolve().then(() => handler(req, res)).catch(error => res.destroy(error))
    await finished
    if (file != null) { fs.closeSync(file); file = undefined }
    if (created) return { saved: command.save, contentType: headers.get('content-type') ?? null }
    const contentType = String(headers.get('content-type') ?? '')
    const buffer = Buffer.concat(parts)
    const text = buffer.toString('utf8')
    let result
    try { result = JSON.parse(text) } catch {
      result = contentType.startsWith('text/') ? { text } : { bytes: buffer.length, contentType }
    }
    if (res.statusCode >= 400) throw new Error(result?.error ?? result?.text ?? ('Operación fallida (' + res.statusCode + ')'))
    if (res.statusCode >= 300) return { redirect: headers.get('location') ?? null }
    return result
  } catch (error) {
    if (file != null) fs.closeSync(file)
    if (created) fs.unlinkSync(command.save)
    throw error
  }
}

function workspaceFile(directory, command) {
  const name = String(command.name ?? '')
  if (!['cargas', 'taller', 'adjuntos', 'tandas', 'takeout', 'videos', 'capsulas', 'rescate', 'archivos-recuperados'].includes(name)) throw new Error('Carpeta de archivos desconocida')
  const root = path.join(directory, name)
  if (!command.relative) {
    if (!fs.existsSync(root)) return []
    const list = []
    function scan(dir) {
      for (const item of fs.readdirSync(dir, { withFileTypes: true })) {
        if (list.length >= 5000) return
        const file = path.join(dir, item.name)
        if (item.isDirectory() && !item.isSymbolicLink()) scan(file)
        else if (item.isFile()) list.push({ file: path.relative(root, file), bytes: fs.statSync(file).size })
      }
    }
    scan(root)
    return list
  }
  const source = fs.realpathSync(path.resolve(root, command.relative))
  const location = path.relative(fs.realpathSync(root), source)
  if (!location || path.isAbsolute(location) || location === '..' || location.startsWith('..' + path.sep)) throw new Error('El archivo está fuera del espacio')
  if (command.preview === true) return preview(directory, source)
  if (!path.isAbsolute(command.destination)) throw new Error('Elegí un destino local')
  fs.copyFileSync(source, command.destination, fs.constants.COPYFILE_EXCL)
  return { saved: command.destination }
}







