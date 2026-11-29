# Qué es MCP

MCP (Model Context Protocol) es el enchufe entre un programa que piensa y un programa que guarda datos o sabe hacer una tarea.

El que piensa es el cliente. Puede ser Cursor, Claude u otro agente. El que tiene los datos es el servidor. En esta puerta, el servidor es Deprocast: su archivo, sus personas, su día, su liga.

Los dos hablan un idioma fijo. El cliente no necesita conocer el interior de Deprocast. Le pregunta qué herramientas hay y llama a una por su nombre.

# Cómo habla

Cada pedido es una línea de texto. El texto es JSON-RPC: un objeto con `jsonrpc`, un `id`, un `method` y, si hace falta, `params`. El servidor contesta otra línea, con el mismo `id`.

La conversación arranca con una presentación.

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"cursor","version":"1"}}}
```

Deprocast contesta su nombre (`deprocast`), la versión del protocolo y un párrafo corto de instrucciones.

Después el cliente avisa que ya quedó listo. Ese aviso es una notificación: no lleva `id`. Deprocast lo lee y no contesta.

```json
{"jsonrpc":"2.0","method":"notifications/initialized"}
```

El cliente pide la lista de herramientas.

```json
{"jsonrpc":"2.0","id":2,"method":"tools/list"}
```

Y llama a una. Este pedido busca en el archivo.

```json
{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"buscar_corpus","arguments":{"consulta":"quinoto"}}}
```

La respuesta trae `result.content`: una lista de textos. Si hay una pieza, el texto la cita como `[#id]`. Con ese id se puede llamar a `leer_pieza`.

# Qué es una herramienta

Una herramienta es una función con tres cosas: un nombre, una descripción y los argumentos que acepta.

`buscar_corpus` pide `consulta`. `leer_pieza` pide `id`. `ver_entidad` acepta `id` o `nombre`. Las demás (`ver_dia`, `ver_misiones`, `ver_roster`, `ver_historial`, `ver_memoria`, `listar_entidades`, `clima`, `tiempo`) se pueden llamar vacías. `clima` y `tiempo` aceptan `consulta`.

Deprocast abre solo herramientas, y todas son de lectura. El protocolo también define recursos (un dato para leer, como un archivo) y prompts (una plantilla de pedido). Esta puerta todavía no los publica. El cliente se entera mirando `capabilities` en la respuesta de `initialize`: hoy dice que hay herramientas y nada más.

Cada herramienta declara `readOnlyHint`. En Deprocast está en verdadero. Un cliente serio no debería esperar que una llamada cambie el archivo.

# Dos formas de conectar

La de Deprocast es un proceso local. El cliente arranca el binario con el argumento `mcp` y le escribe por la entrada estándar. Cada línea es un pedido. Cada respuesta sale por la salida estándar. Así se conecta Cursor: guarda el comando en su configuración y lo arranca cuando hace falta.

La otra forma es una dirección HTTP. El mismo JSON viaja en un POST. Deprocast, cuando estudia un MCP de otro, puede hablar así o arrancar un comando local. Eso es la parte «Usa» de esta sección: el servidor ajeno se anota a mano, se le pide la lista de herramientas y esa lista entra al archivo como una pieza. La pieza no guarda la dirección ni el comando.

# Los límites de esta puerta

La cara y el comando `deprocast servir` hablan por su propia API HTTP. Esta puerta es la otra: stdin, solo lectura, sin claves en la respuesta.

Una llamada no escribe, no publica y no muestra credenciales. Hay un tope de 60 llamadas por minuto. Pasado el tope, la respuesta lo dice y no ejecuta la herramienta.

Las citas del archivo salen como `[#id]`.
