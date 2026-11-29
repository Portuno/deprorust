# Deprocast abre su puerta MCP

Conversación del 24 de noviembre de 2026, cerrada el 27 con el pedido de este texto. El trabajo quedó en el núcleo, en la cara y en `docs/mcp/`.

## Metapuntaje

**6/12.** Eje: este chat, la sección MCP que salió de él. Lectura mía, con la criba de Deprocast. No es un voto de Lautaro y no entra en la lista de puntajes hasta que él lo diga.

6 es «se entiende y se usa, con fricción». El enchufe existe, un agente puede seguir el manual, y estudiar un MCP ajeno deja una pieza en el archivo sin la URL. La fricción es el lugar donde eso se muestra: la misma ventana de botones, listas y un campo, que al día siguiente él puntuó 2/12.

No sube de 6 porque un 7 ya sería la forma en que quiere vivir con esto, y la cara de este chat no lo es. No baja de 6 porque el servidor, el contrato y las pruebas están, y se pueden usar sin la ventana.

## Qué se pidió

Cuatro partes, en una sección, «como la sección de MCP»:

1. **Crea.** Deprocast como servidor que otros agentes usan.
2. **Enseña.** Un texto para leer y entender qué es MCP y cómo habla.
3. **Manual agéntico.** Instrucciones para que un agente se conecte sin interpretar.
4. **Usa.** Deprocast anota MCP ajenos, los estudia y los vuelve a meter en sí mismo.

El «también» venía de esa noche. En paralelo se estaba armando el chat de conexiones y claves, y el día anterior el núcleo ya había quedado con `deprocast mcp`: stdin, solo lectura, tope de 60 llamadas por minuto. Este chat no inventó el servidor. Lo volvió visible, explicable y capaz de mirar para afuera.

## Qué pasó

Primero se leyó lo que ya había, para no abrir una quinta arquitectura.

El servidor propio estaba en `nucleo/src/mcp.rs`. La versión 1.0, en `engine/src/mcp.ts`, habla HTTP con token y la misma idea de solo lectura. Exa ya se consumía a mano en `engine/src/explorar/web.ts`. La cara de la 1.1, `cara/main.gd`, tenía Hoy, Archivo, Vida, Liga y Perfil, y le habla al núcleo con un comando que devuelve JSON.

Con eso se escribió un plan: un botón MCP, dos markdown, una ficha que no deja el proceso colgado en el bucle, y un cliente de ajenos que guarda herramientas en el archivo y manda las escrituras a la bandeja. El plan se aprobó y se implementó en el mismo hilo, sin una corrección de por medio.

Al final se pidió este archivo.

## Qué quedó hecho

**Crea.** `deprocast mcp-ficha` imprime la ficha en JSON: nombre, instrucciones, nueve herramientas de lectura y el bloque para pegar en un cliente. La cara lo muestra. `initialize` repite el contrato del manual. `usar_mcp_ajeno` no está en la lista, y si un agente la llama igual, la puerta contesta que esa herramienta no está. El servidor propio no sirve de puente.

**Enseña.** `docs/mcp/ensenar.md`. Enchufe, una línea de JSON-RPC, `initialize`, el aviso que no espera respuesta, `tools/list`, `tools/call`, qué es una herramienta, stdin contra HTTP, y el límite de esta puerta: no es la API de la cara, no escribe, no muestra claves, cita con `[#id]`.

**Manual.** `docs/mcp/agentes.md`. Comando, JSON de cada paso, las nueve herramientas con sus argumentos, el tope de 60, y la regla de no esperar respuesta a una notificación. El párrafo de `instructions` es el mismo texto en los dos lados.

**Usa.** `nucleo/src/mcp_ajeno.rs`. Se anota un nombre y una URL o un comando. No se descubren servidores solos. Estudiar hace `initialize` y `tools/list`, guarda la ficha y mete una pieza `MCP · {nombre}`. La pieza tiene nombres y descripciones. La URL y el comando se sacan del texto antes de guardarlo. Usar llama `tools/call` si la ficha dice solo lectura. Si no, queda en la bandeja y no sale hasta un sí. Reintegrar, en este chat, es esa pieza más la llamada: el archivo ya puede citar lo aprendido, y el chat del núcleo tiene `estudiar_mcp_ajeno` y `usar_mcp_ajeno`. El código del servidor ajeno no se copia adentro.

La cara suma el botón MCP, con Crea, Enseña, Manual agéntico y Usa. Anotar, Estudiar, Usar y Aceptar el número de bandeja.

## Qué se comprobó

Los 28 tests del núcleo pasaron. Los de este chat cubren la ficha (`buscar_corpus` está, la llamada a ajenos no), el `initialize` alineado con el manual, un MCP HTTP de prueba cuya descripción trae su propia URL y cuya pieza y ficha no la conservan, una herramienta de solo lectura que responde, una que escribe y no se ejecuta hasta aceptar la bandeja, una respuesta en líneas `data:` de la que se queda la última, y un comando local por stdin.

`deprocast mcp-ficha` devolvió 9 herramientas, el texto de enseñar y el manual.

La ventana no se abrió. El Godot de esta máquina espera `config_version` 4 y el proyecto está en 5, el de Godot 4.7. El script de la cara quedó escrito y sin una pasada en esa ventana.

## Lectura

El pedido era de cuatro públicos distintos metidos en una sola sección: Lautaro que quiere entender, un agente que quiere conectarse, Deprocast como servidor, y Deprocast como cliente que estudia. El plan los separó y el código los dejó separados. Eso es lo que el chat hizo bien. Enseñar y el manual no son el mismo texto, y el servidor propio no ejecuta lo que el cliente de ajenos aprende a llamar.

La parte floja es «reintegrar en sí mismo». Lo que entró al cuerpo de Deprocast es una pieza del archivo y una llamada con nombre. Un agente que busca en el corpus puede citar «Catalejo» o `mirar`. Deprocast no absorbe esa herramienta como si fuera suya, ni la ofrece en su propia `tools/list`. El plan lo decía así, y así se construyó. Queda corto respecto de la frase original, «los analiza, los estudia y los reintegra», si reintegrar significaba que el servidor ajeno pase a ser parte del carácter de Deprocast y no solo una ficha guardada.

La otra deuda es la cara. El 25 de noviembre la visualización de la ventana quedó en 2/12: filas de botones, listas de texto y un campo para crear. Este chat, del 24, sumó otra fila de ese tipo. El núcleo de la puerta está por delante de la superficie donde se lee. Un 1–3 no se arregla sumando funciones, y la cara de MCP es una función más en la cosa que ya estaba en 2.

El chat en sí fue derecho. El pedido era ancho, se acotó a lo que el núcleo ya sabía hacer, se escribió el plan, se implementó entero y las pruebas del contrato pasaron. No hubo una vuelta de corrección sobre el código. La verificación que faltó es la de la ventana, y esa es la que más importa para el puntaje de la cara.

## Qué queda abierto

- Abrir la sección con Godot 4.7 y ver si los cuatro bloques se leen, se copian y se usan.
- Decidir si reintegrar sigue siendo «pieza más llamada» o si una herramienta estudiada tiene que poder ofrecerse, con su sí, como herramienta de Deprocast.
- Un puntaje de Lautaro sobre esta sección, con el eje dicho, para reemplazar este 6.
