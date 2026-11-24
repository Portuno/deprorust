import { randomUUID } from 'node:crypto'
import { setTimeout as sleep } from 'node:timers/promises'

export function settings(input) {
  if (input == null || !String(input.models ?? '').trim()) return null
  const address = new URL(String(input.endpoint))
  if (!['127.0.0.1', '[::1]'].includes(address.hostname) || !['http:', 'https:'].includes(address.protocol)
      || address.username || address.password || address.search || address.hash) {
    throw new Error('El modelo local tiene que estar en 127.0.0.1 o [::1]')
  }
  const models = String(input.models).split(',').map(model => model.trim()).filter(Boolean)
  if (!models.length || models.length > 4 || models.some(model => model.length > 180)) throw new Error('Indicá de uno a cuatro modelos')
  return { endpoint: address.href.replace(/\/$/, ''), models: models.join(', ') }
}

export function localModel(config) {
  const target = config.endpoint + '/chat/completions'
  return async (call, options, partial) => {
    let failure = 'Los modelos locales no respondieron'
    for (const model of config.models.split(', ')) {
      const id = randomUUID()
      const started = Date.now()
      const db = call.db
      db.exec(`CREATE TABLE IF NOT EXISTS desktop_model_calls (
        id TEXT PRIMARY KEY, model TEXT NOT NULL, created INTEGER NOT NULL, elapsed INTEGER,
        tokens INTEGER, state TEXT NOT NULL, agent TEXT
      )`)
      const consumed = db.prepare('SELECT COUNT(*) AS n FROM desktop_model_calls WHERE created>?').get(started - 60_000).n
      if (consumed >= 30) throw new Error('Límite local de 30 solicitudes por minuto')
      db.prepare("INSERT INTO desktop_model_calls VALUES (?,?,?,NULL,NULL,'en curso',?)").run(id, model, started, call.agenteId ?? null)
      const done = (state, tokens = null) => db.prepare('UPDATE desktop_model_calls SET state=?, elapsed=?, tokens=? WHERE id=?')
        .run(state, Date.now() - started, tokens, id)
      const request = {
        model, messages: options.mensajes, max_tokens: options.maxTokens, temperature: options.temperatura, stream: false,
        ...(options.herramientas?.length ? { tools: options.herramientas } : options.json ? { response_format: { type: 'json_object' } } : {}),
      }
      try {
        const response = await fetch(target, {
          method: 'POST', headers: { 'content-type': 'application/json' },
          body: JSON.stringify(request), signal: AbortSignal.timeout(90_000), redirect: 'error',
        })
        if (!response.ok) {
          await response.body?.cancel()
          done('HTTP ' + response.status)
          failure = 'El servidor local devolvió HTTP ' + response.status
          if (response.status === 401 || response.status === 403) break
          if (response.status === 429) await sleep(750)
          continue
        }
        const text = await response.text()
        if (text.length > 2_000_000) throw new Error('Respuesta del modelo demasiado larga')
        const json = JSON.parse(text)
        const message = json.choices?.[0]?.message
        if (!message) throw new Error('El modelo local devolvió una respuesta inválida')
        const texto = typeof message.content === 'string' ? message.content : ''
        const llamadas = (message.tool_calls ?? []).slice(0, 12).map(call => ({
          id: typeof call.id === 'string' ? call.id : randomUUID(), nombre: call.function?.name ?? '',
          argumentos: typeof call.function?.arguments === 'string' ? call.function.arguments : JSON.stringify(call.function?.arguments ?? {}),
        }))
        if (!texto && !llamadas.length) throw new Error('El modelo devolvió un turno vacío')
        const tokens = Math.max(0, Number(json.usage?.prompt_tokens ?? 0) + Number(json.usage?.completion_tokens ?? 0)) || 0
        partial?.(texto)
        done('ok', tokens)
        return { texto, llamadas, razonamiento: null, modelo: model, tokens }
      } catch {
        done('fallo')
        failure = 'No se pudo leer una respuesta válida del servidor local'
      }
    }
    throw new Error(failure)
  }
}

