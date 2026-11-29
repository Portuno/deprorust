# Correr, vínculos, GitHub y MCP.md

- Estado: abierto
- Abierto: 2026-11-29 23:24
- Cerrado: —

## Log

### 2026-11-30 00:30

**Pedido.** Seguir sin pedirle que entienda: release, Chiwt, media.
**Hecho.** Chiwt server levantado; release rebuild; YouTube baja subtítulos con yt-dlp y `youtube_tick`; binario preferido release en la cara.
**Cambios.** `nucleo/src/captura.rs`, `nucleo/src/api.rs`, `.gitignore`, `nucleo/PENDIENTES.md`

### 2026-11-29 23:54

**Pedido.** Título sin DEBUG; todos los botones del menú vivos; menú ultra fluido (sin OS.execute bloqueante en el click).
**Hecho.** Título fijado a «Deprocast»; clicks abren al toque (crecer/cargas en hilo + cache de lecturas; `abrir` una sola vez; prefer release); 39 destinos del menú OK contra el núcleo; UI verificada: Hablar, Calendario, Chiwt.
**Cambios.** `cara/main.gd`, `Chat/2026-11-29-correr-vinculos-github-mcp.md`

### 2026-11-29 23:50

**Pedido.** Explicar mapa de pendientes; vínculos los deja él; construir ya (NaN en ~2 días; Chiwt creativo).
**Hecho.** Stubs API cableados; streaming NaN del primer modelo con fallback; puente `chiwt_*` + página en la cara; catálogo NaN ampliado con Chiwt/Fragua/sueños.
**Cambios.** `nucleo/src/chiwt.rs`, `nucleo/src/api.rs`, `nucleo/src/nan.rs`, `nucleo/src/organos.rs`, `nucleo/src/vista.rs`, `nucleo/src/claves.rs`, `cara/main.gd`, `integraciones.env.example`, `nucleo/PENDIENTES.md`

### 2026-11-29 23:42

**Pedido.** Follow-up del inventario gaps web vs 1.1.
**Hecho.** Se reescriben `STATUS.md` y `nucleo/PENDIENTES.md` para alinearlos al código (órganos vivos; bloqueos y profundidad).
**Cambios.** `STATUS.md`, `nucleo/PENDIENTES.md`

### 2026-11-29 23:40

**Pedido.** Inventario thorough (medium) de qué falta para seguir con todas las features web 1.0 + capa web 1.1.
**Hecho.** `PENDIENTES`/`STATUS` desactualizados: academia/salud/plata/redes ya tienen tablas (`organos.rs`), acciones (`api.rs`) y menú en `cara/main.gd`. Bloqueadores: NaN hasta 1-dic, Chrome CDP, HTTP estrecho (`servidor.rs` 5 rutas vs `/api/*` de engine), streaming SSE post-facto, YouTube sin transcribir, Taller/Directo/Google/encargos a medias. No rehacer núcleo de órganos ni puerta unificada.
**Cambios.** —

### 2026-11-29 23:35

**Pedido.** Qué falta para seguir con todas las features de Deprocast web.
**Hecho.** Inventario: `PENDIENTES`/`STATUS` viejos frente a `organos`+`api` ya vivos; bloqueos de vínculos (Grok, Chrome); huecos de producto (streaming NaN, herramientas chicas, HTTP estrecho, cara vs menú web).
**Cambios.** —

### 2026-11-29 23:28

**Pedido.** (sigue) Empujar a Portuno/deprorust y dejar el remoto.
**Hecho.** Commit `370fea9`; remoto `github` → https://github.com/Portuno/deprorust.git; `main` pusheado y tracking `github/main`. `origin` de Cursor Origin se mantiene.
**Cambios.** remoto `github`, push a `Portuno/deprorust`

### 2026-11-29 23:30

**Pedido.** Correr el programa; listar vinculaciones pendientes; subir todo a https://github.com/Portuno/deprorust y vincular el remoto; escribir `MCP.md`.
**Hecho.** Se abre este documento; se compila el núcleo, se baja Godot 4.7.2 y se abre la cara; `doctor` marca lo pendiente; se escribe `MCP.md`.
**Cambios.** `Chat/2026-11-29-correr-vinculos-github-mcp.md`, `MCP.md`
