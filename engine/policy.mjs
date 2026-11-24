import { AsyncLocalStorage } from 'node:async_hooks'

const approved = new AsyncLocalStorage()
const previewOnly = new Set(['ver_bitacora', 'escribir_hoja', 'agregar_filas', 'crear_hoja', 'guardar_en_drive', 'borrador_mail'])
const canonical = (value) => Array.isArray(value) ? value.map(canonical)
  : value && typeof value === 'object' ? Object.fromEntries(Object.keys(value).sort().map(key => [key, canonical(value[key])])) : value

export function initPolicy(db) {
  db.exec(`CREATE TABLE IF NOT EXISTS desktop_actions (
    id INTEGER PRIMARY KEY AUTOINCREMENT, conversation INTEGER, tool TEXT NOT NULL,
    arguments TEXT NOT NULL, status TEXT NOT NULL DEFAULT 'pendiente', created INTEGER NOT NULL, result TEXT
  );
  UPDATE desktop_actions SET status='incierta' WHERE status='en curso';`)
}

export function solicitar(db, conversation, tool, args) {
  if (tool.familia === 'lectura' && !previewOnly.has(tool.nombre)) return null
  if (!args || typeof args !== 'object' || Array.isArray(args)) throw new Error('Los argumentos de una herramienta deben ser un objeto')
  const serial = JSON.stringify(canonical(args))
  const ticket = approved.getStore()
  if (ticket?.tool === tool.nombre && ticket.arguments === serial && !ticket.used) {
    ticket.used = true
    return null
  }
  if (conversation == null) return { estado: 'sin_autorización', aviso: 'Esta acción requiere una conversación con el operador.' }
  const existing = db.prepare("SELECT id FROM desktop_actions WHERE conversation=? AND tool=? AND arguments=? AND status='pendiente'").get(conversation, tool.nombre, serial)
  const id = existing?.id ?? Number(db.prepare('INSERT INTO desktop_actions(conversation,tool,arguments,created) VALUES (?,?,?,?)')
    .run(conversation, tool.nombre, serial, Date.now()).lastInsertRowid)
  return { estado: 'requiere_aprobación', id, aviso: 'Mostrá esta acción para revisión. Todavía no se ejecutó. No le pidas al modelo que se confirme a sí mismo.' }
}

export function actions(db, conversation) {
  return db.prepare('SELECT * FROM desktop_actions WHERE conversation=? ORDER BY id DESC LIMIT 100').all(conversation)
    .map(({ arguments: args, result, ...row }) => ({ ...row, arguments: JSON.parse(args), result: result ? JSON.parse(result) : null }))
}

export async function decide(db, id, conversation, accept, run) {
  const action = db.prepare("SELECT * FROM desktop_actions WHERE id=? AND conversation=? AND status='pendiente'").get(id, conversation)
  if (!action) throw new Error('La acción ya se resolvió o pertenece a otra conversación')
  const status = accept ? 'en curso' : 'rechazada'
  db.prepare('UPDATE desktop_actions SET status=? WHERE id=?').run(status, id)
  if (!accept) return { status }
  const args = { ...JSON.parse(action.arguments), confirmado: true }
  const argumentsJson = JSON.stringify(canonical(args))
  try {
    const result = await approved.run({ tool: action.tool, arguments: argumentsJson, used: false }, () => run(action.tool, argumentsJson))
    const final = result.ok ? 'ejecutada' : 'fallida'
    db.prepare('UPDATE desktop_actions SET status=?, result=? WHERE id=?').run(final, JSON.stringify(result.resultado), id)
    return { status: final, result: result.resultado, inverse: result.inversa ?? null, summary: result.resumen, tool: action.tool }
  } catch (error) {
    db.prepare("UPDATE desktop_actions SET status='incierta' WHERE id=?").run(id)
    throw error
  }
}

export function direct(tool, args, run) {
  const argumentsJson = JSON.stringify(canonical({ ...args, confirmado: true }))
  return approved.run({ tool, arguments: argumentsJson, used: false }, () => run(tool, argumentsJson))
}


