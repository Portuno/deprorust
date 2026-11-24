import { spawn } from 'node:child_process'
import path from 'node:path'
import fs from 'node:fs'
import { once } from 'node:events'
import http from 'node:http'
import { createHash, randomBytes } from 'node:crypto'

function ffmpeg(args, { signal, seconds = 16, tool = 'ffmpeg' } = {}) {
  return new Promise((resolve, reject) => {
    const command = spawn(tool, ['-hide_banner', ...args], { windowsHide: true, stdio: ['ignore', 'pipe', 'pipe'], signal })
    const chunks = []
    let size = 0
    let details = ''
    const timer = setTimeout(() => command.kill(), seconds * 1000)
    command.stdout.on('data', chunk => {
      size += chunk.length
      if (size > 25 * 1024 * 1024) command.kill()
      else chunks.push(chunk)
    })
    command.stderr.on('data', chunk => { details = (details + chunk.toString()).slice(-6000) })
    command.once('error', error => { clearTimeout(timer); reject(error) })
    command.once('close', code => {
      clearTimeout(timer)
      resolve({ code, data: Buffer.concat(chunks), details })
    })
  })
}

export async function audioDevices() {
  const result = await ffmpeg(['-list_devices', 'true', '-f', 'dshow', '-i', 'dummy'], { seconds: 8 })
  return [...new Set([...result.details.matchAll(/"([^"\r\n]+)" \(audio\)/gi)].map(match => match[1]))]
}

export async function preview(directory, target) {
  if (/\.html?$/i.test(target)) {
    if (fs.statSync(target).size > 16 * 1024 * 1024) throw new Error('El juego supera el tamaño máximo de vista previa')
    const token = randomBytes(24).toString('hex')
    const game = fs.readFileSync(target)
    const server = http.createServer((req, res) => {
      if (req.method !== 'GET' || req.url !== '/' + token) return void res.writeHead(404).end()
      res.writeHead(200, {
        'content-type': 'text/html; charset=utf-8', 'cache-control':'no-store', 'x-content-type-options':'nosniff',
        'content-security-policy': "sandbox allow-scripts allow-pointer-lock; default-src 'none'; script-src 'unsafe-inline' 'unsafe-eval'; style-src 'unsafe-inline'; img-src data: blob:; media-src data: blob:; connect-src 'none'; form-action 'none'; base-uri 'none'",
        'referrer-policy':'no-referrer',
      }).end(game)
    })
    server.listen(0,'127.0.0.1')
    await once(server,'listening')
    server.unref()
    setTimeout(() => {server.close();server.closeAllConnections()},20*60_000).unref()
    return { preview_url: 'http://127.0.0.1:' + server.address().port + '/' + token }
  }
  if (!/\.(mp4|webm|mov|mkv|wav|mp3|ogg|m4a|png|jpe?g|webp|gif)$/i.test(target)) throw new Error('Elegí un archivo multimedia compatible')
  const child = spawn('ffplay', ['-autoexit', '-loglevel', 'error', '-window_title', 'Deprocast · Vista previa', target], { cwd: directory, windowsHide: true, stdio: 'ignore' })
  await once(child, 'spawn')
  child.unref()
  return { preview: true }
}

export function captureController(db, directo) {
  let active = null
  let last = null
  const stopProcess = () => {
    if (!active) return null
    const capture = active
    active = null
    capture.abort.abort()
    for (const timer of capture.timers) clearInterval(timer)
    return capture
  }
  process.on('exit', stopProcess)
  const status = () => active ? { id: active.id, screen: active.screen, microphone: active.microphone, error: active.error } : last
  async function start({ screen, microphone, windowTitle }) {
    if (active) throw new Error('Ya hay una captura activa')
    if (!screen && !microphone) throw new Error('Elegí pantalla o micrófono')
    const session = directo.iniciarDirecto(db, [screen ? 'pantalla' : null, microphone ? 'microfono' : null].filter(Boolean))
    const capture = { id: session.id, screen: screen === true, microphone: microphone || '', abort: new AbortController(), timers: [], running: new Set(), error: null }
    active = capture
    last = null
    function schedule(kind, every, read) {
      const step = async () => {
        if (active !== capture || capture.running.has(kind)) return
        if (directo.leerSesion(db, capture.id)?.estado !== 'activa') {
          stopProcess()
          last = { id: capture.id, closed: true }
          return
        }
        capture.running.add(kind)
        try {
          const frame = await read()
          if (frame.code !== 0 || !frame.data.length) throw new Error('FFmpeg no pudo acceder a la fuente seleccionada')
          if (active !== capture) return
          if (kind === 'pantalla') await directo.registrarCuadro(db, capture.id, frame.data, 'image/jpeg')
          else await directo.registrarAudio(db, capture.id, frame.data, 'voz', 'micrófono.wav')
          capture.error = null
        } catch (error) {
          if (active === capture) capture.error = error.message
        } finally { capture.running.delete(kind) }
      }
      const timer = setInterval(step, every)
      timer.unref()
      capture.timers.push(timer)
      void step()
    }
    const input = windowTitle?.trim() ? 'title=' + windowTitle.trim() : 'desktop'
    if (screen) schedule('pantalla', 30_000, () => ffmpeg(
      ['-loglevel','error','-f','gdigrab','-framerate','2','-draw_mouse','0','-i',input,
        '-frames:v','1','-vf',"scale='min(1280,iw)':-2",'-f','image2pipe','-vcodec','mjpeg','pipe:1'],
      { signal: capture.abort.signal, seconds: 9 }))
    if (microphone) schedule('voz', 18_000, () => ffmpeg(
      ['-loglevel','error','-f','dshow','-i','audio=' + microphone,'-t','12','-ac','1','-ar','16000','-f','wav','pipe:1'],
      { signal: capture.abort.signal, seconds: 17 }))
    return status()
  }
  async function stop() {
    const capture = stopProcess()
    if (!capture) return last
    last = { id: capture.id, closed: true }
    return directo.cerrarDirecto(db, capture.id)
  }
  return { start, stop, status }
}

export function googleConnection(db, oauth) {
  let running = null
  let status = { phase: 'inactiva' }
  return {
    state: () => status,
    async start(port) {
      if (running) { running.close(); running = null }
      const requested = Number(port || 0)
      if (!Number.isInteger(requested) || requested < 0 || requested > 65535) throw new Error('Puerto inválido')
      const verifier = randomBytes(48).toString('base64url')
      let expected = null
      let callback = null
      let done = false
      const server = http.createServer(async (req, res) => {
        const incoming = new URL(req.url ?? '/', 'http://127.0.0.1')
        const state = incoming.searchParams.get('state')
        if (req.method !== 'GET' || incoming.pathname !== callback || done || !expected || state !== expected) {
          res.writeHead(404).end('Solicitud no válida')
          return
        }
        done = true
        server.close()
        running = null
        try {
          await oauth.volverDeGoogle(db, {
            code: incoming.searchParams.get('code'), state, error: incoming.searchParams.get('error'), codeVerifier: verifier,
          })
          status = { phase: 'conectada' }
          res.writeHead(200, { 'content-type': 'text/plain; charset=utf-8', 'cache-control': 'no-store' }).end('Google conectado. Podés cerrar esta pestaña y volver a Deprocast.')
        } catch (error) {
          status = { phase: 'error', error: error.message }
          res.writeHead(400, { 'content-type': 'text/plain; charset=utf-8', 'cache-control': 'no-store' }).end('La conexión falló. Volvé a Deprocast para revisar el error.')
        }
      })
      server.listen(requested, '127.0.0.1')
      await once(server, 'listening')
      const origin = 'http://127.0.0.1:' + server.address().port
      try {
        const url = new URL(oauth.urlDeConexion(db, origin))
        const redirect = new URL(url.searchParams.get('redirect_uri'))
        if (redirect.origin !== origin) throw new Error('La redirección configurada debe apuntar al puerto local de Deprocast')
        callback = redirect.pathname
        expected = url.searchParams.get('state')
        url.searchParams.set('code_challenge', createHash('sha256').update(verifier).digest('base64url'))
        url.searchParams.set('code_challenge_method', 'S256')
        server.unref()
        running = server
        const expiry = setTimeout(() => {
          if (running !== server) return
          running = null
          server.close()
          status = { phase: 'expirada' }
        }, 10 * 60_000)
        expiry.unref()
        status = { phase: 'esperando' }
        return { url: url.toString(), redirect: redirect.toString() }
      } catch (error) {
        server.close()
        throw error
      }
    },
  }
}

export function gateway(core) {
  let server = null
  let paired = []
  const status = () => server?.listening ? { listening: true, port: server.address().port, origin: 'http://127.0.0.1:' + server.address().port } : { listening: false }
  return {
    status,
    async start(port) {
      if (server?.listening) return status()
      const chosen = Number(port)
      if (!Number.isInteger(chosen) || chosen < 0 || chosen > 65535) throw new Error('Puerto inválido')
      const active = http.createServer(async (req, res) => {
        const route = new URL(req.url ?? '/', 'http://127.0.0.1').pathname
        if (!/^\/(?:api\/dispositivo\/|api\/apps\/|api\/whatsapp\/webhook$|mcp$)/.test(route)) {
          return void res.writeHead(404).end('Integración no disponible')
        }
        if (route === '/api/dispositivo/vincular') {
          const time = Date.now()
          paired = paired.filter(t => time-t<60_000)
          if (paired.length>=20) return void res.writeHead(429).end('Demasiados intentos de vinculación')
          paired.push(time)
        }
        try { await core.listeners('request')[0](req,res) }
        catch { if (!res.headersSent) res.writeHead(400); res.end('No se pudo completar la operación') }
      })
      active.listen(chosen, '127.0.0.1')
      await once(active, 'listening')
      active.unref()
      server = active
      return status()
    },
    stop() {
      if (server) { server.close(); server.closeAllConnections(); server=null }
      return status()
    },
  }
}


