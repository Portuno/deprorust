# Conectar con Deprocast

Sos un cliente MCP. Deprocast es un servidor de solo lectura. Hablás con un proceso local, por stdin y stdout, un mensaje JSON por línea.

## Arranque

Ejecutá el binario `deprocast` con el argumento `mcp`. No abras un puerto. No mandes claves: esta puerta no las usa y no las devuelve.

En Cursor, la configuración es esta. `command` es la ruta del binario.

```json
{
  "mcpServers": {
    "deprocast": {
      "command": "deprocast",
      "args": ["mcp"]
    }
  }
}
```

## Contrato

Deprocast de solo lectura. Citá las piezas con [#id]. No escribe, no publica y no muestra credenciales. Tope de 60 llamadas por minuto. Una notificación no espera respuesta.

## Secuencia

1. Mandá `initialize` con `id`. Guardá `result.protocolVersion` y `result.instructions`.
2. Mandá `notifications/initialized` sin `id`. No esperes una línea de respuesta. Si esperás, te quedás colgado.
3. Mandá `tools/list` con `id`. Usá solo los `name` de `result.tools`.
4. Llamá con `tools/call`. `params.name` es el nombre. `params.arguments` es un objeto.
5. Leé `result.content[].text`. Si `result.isError` es verdadero, no reintentes en bucle: mostrá el texto.

Presentación:

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"agente","version":"1"}}}
```

Aviso, sin respuesta:

```json
{"jsonrpc":"2.0","method":"notifications/initialized"}
```

Lista:

```json
{"jsonrpc":"2.0","id":2,"method":"tools/list"}
```

Llamada:

```json
{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"buscar_corpus","arguments":{"consulta":"quinoto"}}}
```

También responde `ping` con un resultado vacío.

## Herramientas

Todas son de solo lectura. Citá cada pieza como `[#id]`.

- `buscar_corpus`. Obligatorio: `consulta` (string). Devuelve piezas del archivo. No incluye retiradas.
- `leer_pieza`. Obligatorio: `id` (entero). Devuelve el texto de esa pieza, recortado.
- `ver_entidad`. `id` (entero) o `nombre` (string).
- `listar_entidades`. Opcional: `tipo` (string).
- `ver_memoria`. Opcional: `tipo` (string). Recuerdos vigentes.
- `ver_misiones`. Opcional: `nivel` (string). Misiones abiertas.
- `ver_dia`. Sin argumentos. Fecha y nota del día.
- `ver_roster`. Sin argumentos. Fichas vivas de la liga.
- `ver_historial`. Sin argumentos. Últimos turnos con Mastropiero.
- `clima`. Opcional: `consulta` o `texto`. Parte completo. Sin argumento, donde se percibe al usuario.
- `tiempo`. Opcional: `consulta` o `texto`. Hora local y el mismo parte. Sin argumento, donde se percibe al usuario.
- `ver_televisor`. Sin argumentos. La tele que quedó conectada. No la busca ni le pasa un medio.

## Reglas

- Si el texto dice que el tope es 60 por minuto, esperá. No reintentes seguido.
- Llamá solo nombres que hayan salido de `tools/list`. Esta puerta no es un puente hacia otros MCP.
- No pidas credenciales. No hay una herramienta que las muestre.
- Un lote es un array de pedidos. Las notificaciones de adentro del lote tampoco tienen respuesta propia.
