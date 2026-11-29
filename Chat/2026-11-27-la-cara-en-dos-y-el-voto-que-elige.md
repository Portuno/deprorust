# La cara en 2, y el voto que elige la acción

**Metapuntaje de este chat: 4/12.**

El número es mío, sobre el chat entero. No es un voto tuyo. El único puntaje tuyo de esta conversación es otro: la visualización de la cara, **2/12**, el 25 de noviembre de 2026.

Un 4, en la lectura provisional de Deprocast, quiere decir que se entiende y se puede usar, con fricción. El programa abre. El núcleo del repositorio corre. Hay pantallas para los órganos que antes no se veían. El voto de una red ya elige un bloque. Nada de eso se reconoce como tuyo. La cosa que mirás sigue siendo filas de botones, una lista y un campo.

## De qué fue

Empezó el 24 de noviembre a la noche y siguió el 25. El 27 solo quedaba cerrar ventanas viejas y pedir este texto.

Pediste copiar [deprocast-rust](https://github.com/Portuno/deprocast-rust) y correrlo. Después, que la ventana volviera a abrirse. Después, si faltaba algo por crear. Después, que se creara. Después, un esquema para puntuar del 1 al 12, y que esa memoria no se pierda. Al final, la criba de redes: el voto condiciona una acción, en cuatro bloques de tres, y hay que construir el motor.

El hilo no fue “agregar funciones”. Fue traer el código nuevo, verlo, y empezar a decir cómo se criba.

## Qué pasó, en orden

1. El código de GitHub era más nuevo que el de esta carpeta. El commit era *Hace de Rust la versión principal de Deprocast*. Se copió encima del proyecto, sin tocar `Deprocast.exe`, `engine` ni el JSON de estado.
2. Con Rust 1.98 no compilaba. Había tipos de Chrono, lecturas de SQLite y un tick de la liga que se caía si la tarea no tenía dominio. Se corrigió lo justo. Quince tests del núcleo pasaron.
3. Se bajó Godot 4.7.2 porque el del sistema es el 3.1 y este proyecto no lo abre. La ventana **Deprocast (DEBUG)** abrió tu espacio: trato Lautaro, el día, Mastropiero.
4. La ventana se cerró sola más de una vez. Pediste correrla de nuevo, y de nuevo. Cada reapertura era la misma cara.
5. Preguntaste si faltaba algo por crear. La respuesta fue: el núcleo ya tenía academia, salud, plata, redes, calendario, mapa, sueños, taller, fragua, criba, corpus y la bandeja. La ventana solo mostraba Hoy, Archivo, Vida, Liga, MCP y Perfil.
6. Dijiste que las creara. Aparecieron doce botones y, detrás de cada uno, una lista y un alta. Calendario anota una cita. Salud, un registro. Plata, un movimiento. Y así. Se probaron las altas en una base aparte, no en la tuya.
7. El 25 puntuaste la visualización: **2/12**. Pediste un esquema de referencia y que la memoria aguante. Quedó escrito en `.cursor/rules/criba.mdc`. Te pregunté dos cosas: si un 12 es una superficie densa o pocas pantallas con aire, y si el número es de la cosa entera o de un eje. No contestaste eso. Abriste otro tema.
8. El otro tema fue la criba de redes y de agentes. El voto, tuyo o de un agente, elige la acción. Intra plataforma. Todos los días se extrae info de las cuentas. En cualquier puntaje cabe una nota al pie, a menudo atada a un proyecto o a una entidad que ya existe.
9. Al anotarlo, dejé el 3 en los dos primeros tramos. Lo corregiste: son cuatro bloques de tres. El 3 silencia. Te gustó que eso quedara en un markdown, y pediste el motor.
10. El motor quedó en el núcleo. Un posteo entra con red, usuario y texto. El peso cae en un bloque. 1–3 silencia a ese usuario en esa red. 4–6 mete la extracción en el corpus y no ordena gesto. 7–9 deja una orden de boost. 10–12 comenta, sigue o agrega a una lista de esa red; si no hay gesto, queda para elegir. La nota al pie rechaza una entidad o un proyecto que no estén registrados. A las 09:10, si hay posteos sin voto, Mastropiero lo dice. Cinco tests de ese motor pasaron. En la ventana, Redes tiene los campos para hacerlo.

## Dónde me equivoqué

El 2 que diste no se tocó. Creé doce pantallas con la misma forma que ya habías puntuado: botón, lista, campo, Crear. Un 1–3 no se arregla sumando funciones. Lo escribí en la regla y, en el mismo chat, hice lo contrario.

Mezclé dos escalas. La de la cara describe si algo se puede usar. La de redes elige una acción. Al copiar tus rangos, el 3 quedó en silenciar y en agregar. Vos tuviste que decir “nono”.

Al probar la ventana, el primer clic de Calendario cayó bien y el resto se fue a otra ventana o a Liga. En un intento el texto de prueba fue a parar al campo “Encargo”. No se guardó. Igual, la verificación de la cara fue torpe.

La orden de like, retuit, silencio o seguimiento queda en Deprocast. No sale a la red. El silencio es del cuaderno: ese usuario no vuelve a entrar en esa plataforma. En Mastodon o en X no se aprieta nada.

## Qué quedó de este chat

- El núcleo de GitHub, compilado, en `nucleo/target/debug/deprocast`.
- Godot 4.7.2 en `/tmp/godot47/`. Si se borra `/tmp`, hay que volver a bajarlo.
- Doce pantallas en `cara/main.gd`.
- La escala de Deprocast y el 2 de la visualización, en `.cursor/rules/criba.mdc`.
- La escala de redes, ya con los cuatro bloques, en `.cursor/rules/criba-redes.mdc`.
- El motor en `nucleo/src/criba_red.rs`, enganchado al comando `espacio` y a la rutina de las 09:10.
- Tu espacio, `~/.local/share/deprocast/espacio.sqlite3`, sin las altas de prueba. Esas fueron a `/tmp/deprocast-organos.sqlite3`.

## Qué no quedó

- Una cara que merezca más que 2.
- La respuesta a cómo es un 12, y a si el número es de la cosa o de un eje.
- La mano que ejecuta el gesto en la red.
- Un agente que, cada día, extraiga solo y vote. Hoy el motor espera el posteo y el peso. La rutina solo avisa si algo quedó sin votar.

## Lectura

El chat sirvió para traer el código, dejarlo andando y oír la criba de verdad. El producto visible no se movió del 2. El motor de redes es la parte que sí responde a lo que pediste al final: el número elige, el 3 silencia, la nota al pie no es el comentario público, y una red no se mezcla con otra.

Por eso el metapuntaje es 4 y no 2. Hay algo que se puede usar. Por eso no es 6. Lo que se usa todavía pide que adivines el formulario, y la acción fina no cruza la puerta de la red.
