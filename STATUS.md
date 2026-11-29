# Deprocast — estado al 29 de noviembre de 2026

Deprocast 1.1 es el exoesqueleto cognitivo en construcción. El portador es Lautaro Joaquin Sarni Santos Estiben Riveron. Mastropiero es lo que piensa adentro. La cara es Godot. El núcleo es Rust. La 1.0, en TypeScript (`engine/`), queda como referencia de conducta y no se reescribe.

## Dónde está cada cosa

- `cara/` — Godot 4. Menú de órganos, Hoy, Archivo, Liga, Perfil, MCP, TV, mapas.
- `nucleo/` — binario `deprocast`. SQLite compilado adentro. API unificada en `api.rs`.
- `nucleo/PENDIENTES.md` — profundidad y bloqueos frente a la web, no “órganos por crear”.
- `MCP.md` — puerta MCP propia y ajenos.
- `engine/` y `Deprocast.exe` — entrega Windows 1.0. Referencia. No se toca.
- Espacio: `~/.local/share/deprocast/espacio.sqlite3`.
- Remoto GitHub: `github` → https://github.com/Portuno/deprorust

El Godot del sistema (3.1) no abre este proyecto. La ventana corre con Godot 4.7.

## Qué hace hoy

**Núcleo.** Día, corpus, entidades, memoria, misiones/runs, liga, rutinas, calendario, finanzas, salud, academia, criba de redes, captura, biblioteca, clima, aire, TV, doctor, claves, MCP stdin + ajenos, `servir` en `127.0.0.1:7272` con rutas chicas.

**Cara.** Abre el espacio por CLI al binario. Formularios y listas por órgano. No habla HTTP.

**Chat.** Con NaN: catálogo de `api` + juego chico; streaming del primer modelo (cae a no-stream). Conexiones pide Grok (`XAI_API_KEY`).

**Chiwt.** Puente local `chiwt_*` hacia `127.0.0.1:8787`. Vínculos en el espacio; la cara tiene la página Chiwt.

## Qué no está (o está a medias)

HTTP amplio estilo 1.0, Taller/Directo con media real, Google nativo, bots Telegram en este proceso, publicación en redes, Fragua aplicar, takeout/encargos/nube. YouTube ya baja subtítulos con `yt-dlp` (`youtube_tick` / latido). Chiwt por `127.0.0.1:8787`. Detalle en `nucleo/PENDIENTES.md`.

NaN: crédito de construcción desde el 1 de diciembre de 2026.

## Cómo se abre

```bash
cargo build --manifest-path nucleo/Cargo.toml --target-dir nucleo/target
```

Después, abrir `cara/` con Godot 4. El binario que busca la ventana es `nucleo/target/debug/deprocast`.
