# MCP en Deprocast

Cómo está armada la puerta MCP en la 1.1: el servidor propio, los ajenos, los límites y dónde vive cada pieza.

## Qué es acá

MCP (Model Context Protocol) es el enchufe entre un cliente que piensa (Cursor, Claude, otro agente) y Deprocast, que guarda el archivo, las personas, el día y la liga.

Hay dos direcciones:

1. **Crea.** Deprocast es servidor. Otros lo llaman.
2. **Usa.** Deprocast anota servidores ajenos, los estudia y, con permiso, les llama herramientas.

La cara (Godot) y `deprocast servir` hablan por la API HTTP local. La puerta MCP es otra: proceso local, stdin/stdout, solo lectura hacia afuera, sin credenciales en la respuesta.

## Servidor propio

Comando:

```bash
deprocast mcp
```

El cliente arranca ese binario. Cada pedido es una línea JSON-RPC. Cada respuesta es otra línea con el mismo `id`. Una notificación (sin `id`) no recibe respuesta.

Ficha para pegar en un cliente (Cursor, etc.):

```json
{
  "mcpServers": {
    "deprocast": {
      "command": "/ruta/al/binario/deprocast",
      "args": ["mcp"]
    }
  }
}
```

`deprocast mcp-ficha` imprime la ficha completa: nombre, contrato, herramientas y el bloque de configuración. La sección MCP de la cara muestra eso mismo, más los textos de enseñanza y del manual agéntico.

### Contrato

Deprocast de solo lectura. Citá las piezas con `[#id]`. No escribe, no publica y no muestra credenciales. Tope de 60 llamadas por minuto. Una notificación no espera respuesta.

### Secuencia

1. `initialize` (con `id`) → protocolo, `serverInfo`, `instructions`.
2. `notifications/initialized` (sin `id`) → no hay respuesta.
3. `tools/list` → nombres y esquemas.
4. `tools/call` → `result.content[].text`. Si `isError` es verdadero, no reintentar en bucle.
5. También responde `ping`.

Versiones de protocolo aceptadas: `2025-11-25`, `2025-06-18`, `2025-03-26`, `2024-11-05`. Si el cliente pide otra, se usa la más reciente de esa lista.

### Herramientas (todas `readOnlyHint: true`)

| Nombre | Qué hace |
| --- | --- |
| `buscar_corpus` | Busca en el archivo. Obligatorio: `consulta`. |
| `leer_pieza` | Lee una pieza por `id`. |
| `ver_entidad` | Por `id` o `nombre`. |
| `listar_entidades` | Lista; opcional `tipo`. |
| `ver_memoria` | Recuerdos vigentes; opcional `tipo`. |
| `ver_misiones` | Misiones abiertas; opcional `nivel`. |
| `ver_dia` | Fecha y nota del día. |
| `ver_roster` | Fichas vivas de la liga. |
| `ver_historial` | Últimos turnos con Mastropiero. |
| `clima` | Parte meteorológico; opcional `consulta` / `texto`. |
| `tiempo` | Hora local y el mismo parte. |
| `ver_televisor` | La tele que quedó conectada. No la busca ni le pasa un medio. |

No hay recursos ni prompts publicados. `capabilities` en `initialize` solo declara herramientas.

La puerta propia **no es un puente** hacia MCP ajenos. Si alguien llama `usar_mcp_ajeno` (o un nombre parecido) por esta stdin, la respuesta es que esa herramienta no está.

## MCP ajenos

Tabla `mcp_ajenos` en el espacio. Se anotan a mano: nombre + destino (URL HTTP o comando local).

| Comando | Rol |
| --- | --- |
| `deprocast mcp-ajenos` | Lista lo anotado. |
| `deprocast mcp-anotar <nombre> <destino>` | Registra o actualiza. |
| `deprocast mcp-estudiar <nombre>` | Habla con el ajeno (`initialize` + `tools/list`), limpia la ficha y guarda una **pieza** en el corpus con nombres y descripciones. |
| `deprocast mcp-usar <nombre> <herramienta> …` | Llama una herramienta del ajeno. |

Reglas:

- La pieza **no** guarda URL, comando ni claves.
- Una herramienta de escritura no se ejecuta hasta que la bandeja de validación dice que sí (`validar::exigir` con `usar_mcp_ajeno`).
- Estudiar de nuevo borra ficha y pieza previas de ese nombre y vuelve a armarlas.

La cara tiene la sección MCP para ver la ficha propia, pegar la config y manejar ajenos sin la terminal.

## Textos embebidos

- `docs/mcp/ensenar.md` — qué es MCP y cómo habla (para humanos).
- `docs/mcp/agentes.md` — manual corto para que un agente se conecte sin interpretar.

Los dos se incluyen en la ficha (`mcp-ficha` / sección de la cara) como campos `ensenar` y `agentes`.

## Código

| Archivo | Rol |
| --- | --- |
| `nucleo/src/mcp.rs` | Servidor stdin, herramientas, tope, ficha. |
| `nucleo/src/mcp_ajeno.rs` | Anotar, estudiar, usar, tabla SQLite. |
| `cara/main.gd` | UI de la sección MCP. |
| `engine/src/mcp.ts` | Referencia 1.0 (HTTP + token). No se reescribe. |

## Qué no es esta puerta

- No reemplaza a NaN ni al chat de Conexiones (Grok).
- No escucha Telegram.
- No expone claves: `.env` / `integraciones.env` quedan fuera; las respuestas pasan por `claves::tapar` donde corresponde.
- Claude, Varona, Instinct, Gemini y Google no van por MCP: van por Chrome remoto (`127.0.0.1:9222` / `9223`).
