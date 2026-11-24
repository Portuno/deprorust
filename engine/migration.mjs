import fs from 'node:fs'
import path from 'node:path'
import { createHash, randomUUID } from 'node:crypto'
import { DatabaseSync, backup } from 'node:sqlite'
import { createInterface } from 'node:readline'

const roots = new Set(['adjuntos', 'taller', 'tandas', 'cargas', 'agentes', 'takeout', 'capsulas', 'videos', 'rescate', 'drive-cola', 'archivos-recuperados', 'bitacora.md'])
const sql = (name) => '"' + name.replaceAll('"', '""') + '"'
const internal = /^(sqlite_|corpus_fts(?:_|$)|desktop_)/
const own = (object, key) => Object.prototype.hasOwnProperty.call(object, key)

export function workspaceEnv(directory) {
  process.env.MASTRO_DB = path.join(directory, 'mastro.db')
  for (const [key, name] of Object.entries({
    MASTRO_CARGAS: 'cargas', MASTRO_ADJUNTOS: 'adjuntos', MASTRO_TALLER: 'taller',
    MASTRO_TANDAS: 'tandas', MASTRO_TAKEOUT: 'takeout', MASTRO_BITACORA: 'bitacora.md',
  })) process.env[key] = path.join(directory, name)
}

function relative(name) {
  const parts = name.replaceAll('\\', '/').split('/')
  if (parts.some(p => !p || p === '.' || p === '..' || /[<>:"|?*\u0000-\u001f]/.test(p) || /[. ]$/.test(p)
      || /^(con|prn|aux|nul|com[1-9¹²³]|lpt[1-9¹²³])(?:\.|$)/i.test(p))) {
    throw new Error('Ruta de archivo incompatible con Windows en la copia')
  }
  return parts
}

function decode(text) {
  if (typeof text !== 'string' || !/^(?:[A-Za-z0-9+/]{4})*(?:[A-Za-z0-9+/]{2}==|[A-Za-z0-9+/]{3}=)?$/.test(text))
    throw new Error('Archivo o BLOB con base64 inválido')
  return Buffer.from(text, 'base64')
}

function digest(file) {
  const sha = createHash('sha256')
  const fd = fs.openSync(file, 'r')
  const buffer = Buffer.allocUnsafe(1024 * 1024)
  try {
    for (let bytes; (bytes = fs.readSync(fd, buffer)) > 0;) sha.update(buffer.subarray(0, bytes))
    return sha.digest('hex')
  } finally { fs.closeSync(fd) }
}

function copyTree(source, destination, report) {
  const stat = fs.lstatSync(source)
  if (stat.isSymbolicLink()) throw new Error('La carpeta seleccionada contiene un enlace simbólico: ' + path.basename(source))
  if (stat.isDirectory()) {
    fs.mkdirSync(destination, { recursive: true })
    for (const entry of fs.readdirSync(source)) {
      if (relative(entry).length !== 1) throw new Error('Nombre de archivo inválido')
      copyTree(path.join(source, entry), path.join(destination, entry), report)
    }
  } else if (stat.isFile()) {
    fs.mkdirSync(path.dirname(destination), { recursive: true })
    if (fs.existsSync(destination)) {
      if (stat.size !== fs.statSync(destination).size || digest(source) !== digest(destination)) {
        throw new Error('La exportación y la carpeta adicional tienen versiones distintas de ' + path.basename(source))
      }
      return
    }
    fs.copyFileSync(source, destination, fs.constants.COPYFILE_EXCL)
    report.files++
  } else throw new Error('La copia contiene un archivo especial')
}

function validateManifest(value) {
  if (value?.format !== 'deprocast-estado' || value.version !== 1) throw new Error('Se esperaba una exportación Deprocast Web de versión 1')
}

function writer(db, stage, report) {
  const native = new Set(db.prepare("SELECT name FROM sqlite_schema WHERE type='table'").all().map(row => row.name))
  db.exec("CREATE TABLE IF NOT EXISTS desktop_import_schema(name TEXT PRIMARY KEY, columns TEXT NOT NULL); CREATE TABLE IF NOT EXISTS desktop_import_rows(name TEXT NOT NULL, row_number INTEGER NOT NULL, data TEXT NOT NULL, PRIMARY KEY(name,row_number));")
  const archive = db.prepare('INSERT INTO desktop_import_rows VALUES (?,?,?)')
  const schema = db.prepare('INSERT INTO desktop_import_schema VALUES (?,?)')
  const seen = new Set()
  const imported = new Map()
  function table(name, columns) {
    if (typeof name !== 'string' || !name || seen.has(name) || !Array.isArray(columns) || columns.some(c => typeof c !== 'string') || new Set(columns).size !== columns.length)
      throw new Error('Tabla o columnas inválidas en la exportación')
    seen.add(name)
    const target = native.has(name) && !internal.test(name)
    const actual = target ? new Set(db.prepare('SELECT name FROM pragma_table_info(?)').all(name).map(row => row.name)) : new Set()
    const mapped = columns.map((c, i) => actual.has(c) ? i : -1).filter(i => i >= 0)
    const insert = mapped.length ? db.prepare('INSERT INTO ' + sql(name) + '(' + mapped.map(i => sql(columns[i])).join(',') + ') VALUES (' + mapped.map(() => '?').join(',') + ')') : null
    if (target) db.exec('DELETE FROM ' + sql(name))
    const keep = !insert || mapped.length !== columns.length
    if (keep) schema.run(name, JSON.stringify(columns))
    let n = 0
    imported.set(name, 0)
    return (row) => {
      if (!Array.isArray(row) || row.length !== columns.length) throw new Error('Fila inválida en ' + name)
      n++
      imported.set(name, n)
      if (keep) {
        archive.run(name, n, JSON.stringify(row))
        report.archived++
      }
      if (insert) {
        try {
          insert.run(...mapped.map(i => {
            const value = row[i]
            if (value === null || ['string', 'number'].includes(typeof value)) return value
            if (value && typeof value === 'object' && own(value, '$b64')) return decode(value.$b64)
            throw new Error('Valor SQLite inválido')
          }))
        } catch (e) { throw new Error('No se pudo restaurar ' + name + ', fila ' + n + ': ' + e.message) }
        report.rows++
      }
    }
  }
  function file(name, bytes) {
    const parts = relative(name)
    if (parts[0] === 'bitacora.md' && parts.length !== 1) throw new Error('Ruta de bitácora inválida')
    if (!roots.has(parts[0])) parts.unshift('archivos-recuperados')
    const output = path.join(stage, ...parts)
    fs.mkdirSync(path.dirname(output), { recursive: true })
    fs.writeFileSync(output, decode(bytes), { flag: 'wx' })
    report.files++
  }
  function check(counts) {
    if (!['corpus', 'conversaciones', 'mensajes'].every(name => seen.has(name))) throw new Error('El JSON no contiene las tablas principales de Deprocast')
    for (const [name, n] of Object.entries(counts ?? {})) if (imported.get(name) !== n) throw new Error('El recuento de ' + name + ' difiere del manifiesto')
  }
  return { table, file, check }
}

async function loadJson(db, source, stage, report) {
  const write = writer(db, stage, report)
  const lines = createInterface({ input: fs.createReadStream(source, { encoding: 'utf8' }), crlfDelay: Infinity })
  const input = lines[Symbol.asyncIterator]()
  const header = []
  let cursor = await input.next()
  try {
    let headerBytes = 0
    while (!cursor.done && cursor.value.trim() !== '"tables":{' && headerBytes < 1024 * 1024) {
      header.push(cursor.value)
      headerBytes += cursor.value.length + 1
      cursor = await input.next()
    }
    if (cursor.done || cursor.value.trim() !== '"tables":{') {
      if (fs.statSync(source).size > 64 * 1024 * 1024) throw new Error('Para copias grandes usá el formato que genera Exportar estado')
      const dump = JSON.parse(fs.readFileSync(source, 'utf8').replace(/^\uFEFF/, ''))
      validateManifest(dump)
      for (const [name, content] of Object.entries(dump.tables ?? {})) {
        const put = write.table(name, content.columns)
        for (const row of content.rows) put(row)
      }
      for (const [name, bytes] of Object.entries(dump.files ?? {})) write.file(name, bytes)
      write.check(dump.counts)
      return
    }
    const manifest = JSON.parse((header.join('\n') + '\n"tables":{}}').replace(/^\uFEFF/, ''))
    validateManifest(manifest)
    let state = 'tables'
    let put = null
    const tableStart = /^("(?:[^"\\]|\\.)*"):\{"columns":(\[.*\]),"rows":\[(\]\})?$/
    for (cursor = await input.next(); !cursor.done; cursor = await input.next()) {
      const line = cursor.value.trim().replace(/,$/, '')
      if (!line) continue
      if (state === 'tables') {
        if (put) {
          if (!line.startsWith('[')) throw new Error('Fila de la exportación cortada')
          const last = line.endsWith(']]}')
          put(JSON.parse(last ? line.slice(0, -2) : line))
          if (last) put = null
        } else if (line === '}') state = 'files-header'
        else {
          const match = tableStart.exec(line)
          if (!match) throw new Error('Cabecera de tabla inválida')
          put = write.table(JSON.parse(match[1]), JSON.parse(match[2]))
          if (match[3]) put = null
        }
      } else if (state === 'files-header' && line === '"files":{') state = 'files'
      else if (state === 'files' && line === '}}') state = 'done'
      else if (state === 'files') {
        const entry = JSON.parse('{' + line + '}')
        const values = Object.entries(entry)
        if (values.length !== 1) throw new Error('Entrada de archivo inválida')
        write.file(...values[0])
      } else throw new Error('Cierre de la exportación inválido')
    }
    if (state !== 'done') throw new Error('La exportación está incompleta')
    write.check(manifest.counts)
  } finally {
    lines.close()
    await input.return?.()
  }
}

function rebasePaths(db, stage, final, report) {
  const rootsByTable = { cargas: ['ruta', 'cargas'], tandas: ['ruta', 'tandas'],
    takeout_medios: ['ruta', 'takeout'], rescate_items: ['archivo', 'rescate'] }
  for (const [table, [column, root]] of Object.entries(rootsByTable)) {
    const change = db.prepare('UPDATE ' + sql(table) + ' SET ' + sql(column) + '=? WHERE rowid=?')
    for (const row of db.prepare('SELECT rowid AS desktop_rowid,' + sql(column) + ' AS old FROM ' + sql(table) + ' WHERE ' + sql(column) + " IS NOT NULL AND " + sql(column) + "<>''").iterate()) {
      const parts = String(row.old).replaceAll('\\', '/').split('/')
      const anchor = parts.lastIndexOf(root)
      const tail = anchor >= 0 ? parts.slice(anchor + 1) : [parts.at(-1)]
      const normalized = relative(tail.join('/'))
      const file = path.join(root, ...normalized)
      if (!fs.existsSync(path.join(stage, file))) report.missing.push({ table, row: row.desktop_rowid, file })
      change.run(path.join(final, file), row.desktop_rowid)
    }
  }
}

function verifyAttachments(db, stage, report) {
  const visited = new Set(report.missing.map(item => item.file))
  const check = (table, row, relativePath) => {
    let parts
    try { parts = relative(relativePath) } catch { return }
    const file = path.join(...parts)
    if (!visited.has(file) && !fs.existsSync(path.join(stage, file))) {
      visited.add(file)
      report.missing.push({ table, row, file })
    }
  }
  for (const item of db.prepare("SELECT id, texto FROM mensajes WHERE texto LIKE '%/adjuntos/%'").iterate()) {
    for (const match of item.texto.matchAll(/\/adjuntos\/([^/\s)"'<>?#]+)/g)) {
      try { check('mensajes', item.id, 'adjuntos/' + decodeURIComponent(match[1])) } catch {}
    }
  }
  for (const item of db.prepare("SELECT id, archivos FROM artefactos WHERE archivos IS NOT NULL").iterate()) {
    let files
    try { files = JSON.parse(item.archivos) } catch { continue }
    if (Array.isArray(files)) for (const file of files) if (typeof file === 'string') check('artefactos', item.id, 'taller/' + item.id + '/' + file)
  }
  for (const item of db.prepare("SELECT id,nombre FROM video_cola WHERE estado IN ('pendiente','procesando')").iterate()) {
    check('video_cola', item.id, 'videos/' + item.id + (path.extname(item.nombre) || '.mp4'))
  }
}

export async function migrate(source, parent, extraFolder) {
  source = path.resolve(source)
  parent = path.resolve(parent)
  fs.mkdirSync(parent, { recursive: true })
  const stage = fs.mkdtempSync(path.join(parent, '.import-'))
  const final = path.join(parent, 'web-' + new Date().toISOString().slice(0, 10) + '-' + randomUUID().slice(0, 8))
  const report = { workspace: final, rows: 0, archived: 0, files: 0, missing: [] }
  let db
  try {
    const directory = fs.statSync(source).isDirectory() ? source : null
    if (directory) {
      const preferred = path.join(directory, 'mastro.db')
      if (fs.existsSync(preferred)) source = preferred
      else throw new Error('No se encontró mastro.db en la carpeta seleccionada')
    }
    const isJson = path.extname(source).toLowerCase() === '.json'
    const origin = extraFolder ? path.resolve(extraFolder) : directory ?? (!isJson ? path.dirname(source) : null)
    const dbfile = path.join(stage, 'mastro.db')
    if (!isJson) {
      const original = new DatabaseSync(source, { readOnly: true })
      try {
        if (original.prepare("SELECT count(*) AS n FROM sqlite_schema WHERE type='table' AND name IN ('corpus','conversaciones','mensajes')").get().n !== 3)
          throw new Error('La base seleccionada no es de Deprocast Web')
        await backup(original, dbfile)
      } finally { original.close() }
    }
    workspaceEnv(stage)
    const { abrir } = await import('./src/db.ts')
    db = abrir(dbfile)
    db.exec('PRAGMA foreign_keys=OFF; BEGIN IMMEDIATE')
    if (isJson) await loadJson(db, source, stage, report)
    if (origin) for (const root of roots) {
      const from = path.join(origin, root)
      const to = path.join(stage, root)
      if (fs.existsSync(from)) copyTree(from, to, report)
    }
    if (!isJson) {
      for (const row of db.prepare("SELECT name FROM sqlite_schema WHERE type='table' AND name NOT LIKE 'sqlite_%'").all()) {
        if (!internal.test(row.name)) report.rows += db.prepare('SELECT count(*) AS n FROM ' + sql(row.name)).get().n
      }
    }
    rebasePaths(db, stage, final, report)
    verifyAttachments(db, stage, report)
    db.exec("INSERT INTO corpus_fts(corpus_fts) VALUES ('rebuild');")
    const broken = db.prepare('PRAGMA foreign_key_check').get()
    if (broken) throw new Error('La copia tiene una relación inválida en ' + broken.table + ', fila ' + broken.rowid)
    db.exec('COMMIT; PRAGMA foreign_keys=ON; PRAGMA wal_checkpoint(TRUNCATE)')
    if (db.prepare('PRAGMA quick_check').get().quick_check !== 'ok') throw new Error('La copia no pasó el diagnóstico SQLite')
    db.close()
    db = null
    fs.writeFileSync(path.join(stage, 'migration.json'), JSON.stringify(report, null, 2), { flag: 'wx' })
    fs.renameSync(stage, final)
    return report
  } catch (error) {
    if (db) try { db.close() } catch {}
    if (path.dirname(path.resolve(stage)) === parent && path.basename(stage).startsWith('.import-')) fs.rmSync(stage, { recursive: true, force: true })
    throw error
  }
}




