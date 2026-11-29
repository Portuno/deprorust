# Lo que falta (1.1 frente a la web)

El núcleo manda. Las tablas de órganos ya están (`organos.rs`). La puerta unificada es `api.rs`. La cara abre esos espacios por CLI. Este archivo no lista “crear academia/salud/plata/redes”: eso ya pasó.

## Ya está

- Espacio SQLite, creador, trato, día, corpus FTS, importador.
- Entidades, memoria, misiones, runs, liga (bus, roster, tick), rutinas y calendario ICS.
- Órganos vivos: academia, salud, plata, redes/criba, biblioteca, captura, quantomos, fragua (propuestas), aire, TV, clima, infra, etc.
- Claves, doctor, MCP stdin (solo lectura) + MCP ajenos.
- Chat NaN con juego chico de herramientas y bandeja de validación.
- Cara Godot con menú de órganos y formularios mínimos.

## Bloquea seguir features web

1. **Docs viejos** — este archivo y `STATUS.md` ya no dicen “faltan órganos”.
2. **NaN sin crédito** hasta el 1 de diciembre de 2026 (`integraciones.env.example`).
3. **Grok** — falta `XAI_API_KEY` para Conexiones.
4. **Chrome CDP** — `:9222` / `:9223` para Claude, Varona, Instinct, Gemini, Google.
5. **HTTP estrecho** — `servidor.rs` solo tiene doctor/hoy/decir/espacio/compartir. La web 1.0 tenía decenas de `/api/*`. La cara no usa HTTP: llama al binario.
6. **ffmpeg / Firecrawl** — hace falta para Taller/media y páginas bien traídas.

## A medias (profundidad, no esquema)

| Área | Qué falta |
| --- | --- |
| Chat NaN | Streaming del primer modelo listo (cae a no-stream); adjuntos todavía no |
| SSE `/v1/decir` | Todavía parte la respuesta ya completa hacia el cliente HTTP |
| Chiwt | Puente local (`chiwt_*`); hace falta `pnpm dev` en 8787 para remoto |
| Academia | Sin audio de sesión ni flujo rico de la web |
| Plata | `tesoro_firmar` firma y no mueve plata |
| Redes | Voto y órdenes locales; no publica en X/Mastodon |
| Explorar | Genérico + Firecrawl; faltan exploradores especializados |
| YouTube cola | `youtube_tick` / latido: subtítulos vía `yt-dlp` (nucleo/bin o PATH); sin binario, lo dice |
| Taller / Estudio | `producir` marca listo si hay ffmpeg; sin montaje/capas |
| Directo | Sesión y notas; sin captura de pantalla/mic |
| Google | Por Chrome; `gmail_*` no envían/borran nativo |
| Telegram | El núcleo no escucha el bot (lo atiende la app 1.0) |
| MCP propio | Solo lectura chica; el catálogo grande está en `api` |
| Embeddings | `vectorizar` es bolsa de palabras |
| Fragua aplicar | Rechaza a propósito |
| Takeout / encargos / nube | Ausentes o parciales |

## Orden

Vínculos (Grok + Chrome) → NaN el 1-dic → decidir si la superficie es CLI+Godot o HTTP estilo engine → un órgano fino por vez → media (YouTube/Taller/Directo) → migración y encargos cuando toque.
