# La configuración que el núcleo lee

- Estado: abierto
- Abierto: 2026-11-27 22:08
- Cerrado: —

## Log

### 2026-11-27 22:32

**Pedido.** Telegram queda como está. NaN no tiene crédito hasta el 1 de diciembre: construir acá y abrir los tokens ese día. YouTube y el resto, después.
**Hecho.** Quedó escrito en el ejemplo de entorno. El `.env` sigue vacío y así está bien hasta esa fecha.
**Cambios.** `integraciones.env.example`, `Chat/2026-11-27-la-configuracion-que-el-nucleo-lee.md`

### 2026-11-27 22:31

**Pedido.** La cara es un 8. El menú a un clic es práctico, y todavía hay muchos cambios.
**Hecho.** Quedó el 8 en la criba. El menú no se toca. Falta el eje de lo que sigue.
**Cambios.** `.cursor/rules/criba.mdc`, `Chat/2026-11-27-la-configuracion-que-el-nucleo-lee.md`

### 2026-11-27 22:24

**Pedido.** Si queda algo más por hacer.
**Hecho.** El `.env` sigue en cero bytes. Lo que sigue o lo guarda él, o es una elección: Telegram en esta máquina, la cara, YouTube, el crawler, la liga con NaN, el gesto en la red o la Fragua.
**Cambios.** `Chat/2026-11-27-la-configuracion-que-el-nucleo-lee.md`

### 2026-11-27 22:18

**Pedido.** Mirar el código y seguir lo que se pueda. Las variables del `.env` son las de NaN y de la versión web.
**Hecho.** El núcleo lee `.env` e `integraciones.env`. NaN usa `NAN_BASE_URL`. La jornada junta los ICS de `GCAL_ICS_URLS`. Traer una página usa Firecrawl si hay clave. Telegram no se escucha acá, para no contestar dos veces. Gemini, Google y el token de la Fragua siguen afuera. El `.env` en disco está vacío: hay que guardarlo.
**Cambios.** `nucleo/src/claves.rs`, `nucleo/src/nan.rs`, `nucleo/src/lib.rs`, `nucleo/src/main.rs`, `nucleo/src/chat_reglas.rs`, `nucleo/src/calendario.rs`, `nucleo/src/rutinas.rs`, `nucleo/src/territorio.rs`, `nucleo/src/misiones.rs`, `nucleo/src/doctor.rs`, `nucleo/src/biblioteca.rs`, `nucleo/src/criba_red.rs`, `integraciones.env.example`, `Chat/2026-11-27-la-configuracion-que-el-nucleo-lee.md`

### 2026-11-27 22:08

**Pedido.** Mirar el código y seguir lo que se pueda, con el mapa de variables del `.env`.
**Hecho.** Se abre este documento.
**Cambios.** `Chat/2026-11-27-la-configuracion-que-el-nucleo-lee.md`
