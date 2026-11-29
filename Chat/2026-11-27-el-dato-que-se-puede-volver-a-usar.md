# El dato que se puede volver a usar

27 de noviembre de 2026.

El visor público está en [OpenInfraES](https://ntizar.github.io/OpenInfraES/). El código está en [Ntizar/OpenInfraES](https://github.com/Ntizar/OpenInfraES).

## Prompt 1 — analizar y decidir

Pediste analizar ese visor, clonar lo que se pueda, mirar y jugar con los datos, buscar lo mismo en el resto del mundo, y que Deprocast quede como la herramienta de manejo de datos. También este texto, actualizado en cada prompt.

El visor dice que el proyecto vive en un repositorio privado. La API de GitHub lo muestra público, actualizado el mismo día. El código es MIT. Los ficheros de `datos/` conservan la licencia de cada organismo, y el conjunto hereda ODbL porque hay OpenStreetMap. Por eso el clon no entra en el git de Deprocast.

Adentro hay 104 capas y 332.482 objetos, en 17 grupos. Un script por fuente escribe el GeoJSON y su recibo. Nadie edita `datos/` a mano. El índice es `datos/fuentes.json` y `datos/catalogo.json`: organismo, licencia, fecha del dato y fecha de descarga. El mapa es `index.html`. No hay base de datos ni build. El visor arranca vacío y baja una capa cuando se enciende.

Deprocast, en `nucleo/src/territorio.rs`, solo guarda lugares sueltos: nombre, tipo, región y un par de coordenadas. Meter ahí cientos de miles de geometrías, o sumar otra pantalla de botones en la cara, repite el 2/12 de la visualización.

La forma elegida fue esta. El clon queda al lado, en `/home/lautaro/Descargas/OpenInfraES`. Se juega con el visor de ellos. Deprocast lee el catálogo y lo guarda como índice: fuente, licencia, fecha y hueco. No copia los GeoJSON. El mundo entra con el mismo contrato, usando fuentes que ya son globales, sin bajar el planeta.

## Prompt 2 — construir el índice

Pediste implementar el plan. El clon quedó en `/home/lautaro/Descargas/OpenInfraES`, con `--depth 1`: el árbol actual, sin el historial. No entra en el git de Deprocast. El visor se sirve en `http://127.0.0.1:8765/`.

Encendí la capa nuclear. El mapa muestra los reactores y la ficha de Almaraz I dice organismo CSN, licencia CC BY 4.0 y dato del 22 de septiembre de 2026. También dice que el dato tiene 66 días y el TTL es de 720 horas. El catálogo lo marca caducado, y el índice lo deja escrito así, sin inventar otra fecha.

El órgano está en `nucleo/src/infra.rs`. Cuatro lecturas:

- `infra_catalogo` lee `datos/catalogo.json` y `datos/fuentes.json`, y el grupo y el fichero de `index.html`. Los guarda en `infra_capas`. Si no hay fecha de dato, el conteo queda vacío y el hueco dice «sin fecha de dato».
- `infra_capa` devuelve una ficha. Nuclear, contra el clon real: 7 objetos, CSN, CC BY 4.0, fichero `datos/oficial/nuclear.geojson`, hueco «caducado».
- `infra_mundo` lista cinco fuentes que ya pasan de España: EMSC-CSEM, GDACS, OurAirports, Overpass y OpenInfraMap. Ninguna trae conteo, porque no hay fecha de censo. Cada una declara su hueco.
- `infra_muestra` pidió cinco sismos a EMSC. Volvieron con hora, magnitud y región (Chile, Turquía, Indonesia, Panamá). `guardado` es falso. Un evento sin hora no entra.

La ruta del clon va en `integraciones.env.example` como `DEPROCAST_INFRA`. Si la carpeta no está, el comando lo dice y no inventa cifras. La geometría no se copia: la tabla no tiene columna de geometría, y un GeoJSON de prueba con una marca interna no aparece en la respuesta. Cinco tests del módulo pasaron. La cara de Godot no se tocó.

## Qué quedó

- El clon, al lado.
- El visor local, con la capa nuclear abierta.
- El índice en el núcleo, y las cinco fichas del mundo.
- Este texto.

## Qué no quedó

- Un país nuevo descargado.
- Los GeoJSON dentro de Deprocast.
- Otra pantalla en la cara.

## Prompt 3 — el mapa se traba y el mapamundi está vacío

A las 22:41 el mapa de la cara se quedó en una grilla alrededor de Paterna, y el mapamundi en la línea «Comunidad Valenciana, España · 1» sobre un panel negro. El clic se trababa y no abría.

El clima y la ubicación corrían en el mismo hilo que la ventana: mientras el núcleo esperaba la red, el clic no se dibujaba y el arrastre, al soltarse, mandaba el mapa a otro lado. El mapamundi no era un mapa. Era el conteo de lugares por región.

Quedó así: la ventana se abre al toque y el núcleo trabaja atrás. Mientras carga, el lienzo no se arrastra. El mapa de lugar se queda a menos de un grado de donde estás y ya no salta a Madrid. Un toque en el punto abre la ficha debajo del mapa. El mapamundi encuadra el lugar a escala de país y dibuja la silueta de España, con la línea de la región como pie.
