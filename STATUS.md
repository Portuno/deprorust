# Deprocast — estado al 23 de noviembre de 2026

Deprocast 1.1 es el exoesqueleto cognitivo en construcción. El portador es Lautaro Joaquin Sarni Santos Estiben Riveron. Mastropiero es lo que piensa adentro. La cara es Godot. El núcleo es Rust. La 1.0, en TypeScript, queda como referencia de conducta y no se reescribe.

## Dónde está cada cosa

- `cara/` — la ventana de Godot 4. Hoy, Archivo, Vida, Liga y Perfil.
- `nucleo/` — el binario `deprocast`. SQLite va compilado adentro.
- `nucleo/PENDIENTES.md` — lo que falta pasar, y por qué espera.
- `engine/` y `Deprocast.exe` — la entrega de Windows de la 1.0. Referencia. No se toca.
- El espacio vive en `~/.local/share/deprocast/espacio.sqlite3`.

El Godot del sistema es la 3.1 y no abre este proyecto. La ventana corre con Godot 4.7.

## Qué hace hoy

**Hoy.** Muestra el trato, la fecha, la agenda si hay un calendario, y una nota del día. Al abrir, si ya pasó la hora, corren el saludo, el cierre, las primarias del lunes y el reporte del domingo. Sin modelo. La conversación sigue al cerrar. Con NaN, el chat puede buscar, recordar, forjar, publicar y correr un tick.

**Archivo.** Lista, busca, guarda una nota y abre un `.txt` o un `.md`.

**Vida.** Entidades, recuerdos y misiones.

**Liga.** Forja, bus y tick.

**Perfil.** El nombre de la cuenta no se edita. El trato sí. La clave de NaN se pega y no se vuelve a mostrar.

Hay diez tests en el núcleo.

## Qué no está

Academia, salud, plata y redes. El detalle está en `nucleo/PENDIENTES.md`.

NaN actúa con un juego chico de herramientas, sin streaming. Lo destructivo todavía no existe.

## Cómo se abre

```bash
cargo build --manifest-path nucleo/Cargo.toml --target-dir nucleo/target
```

Después, abrir `cara/` con Godot 4. El binario que busca la ventana es `nucleo/target/debug/deprocast`.
