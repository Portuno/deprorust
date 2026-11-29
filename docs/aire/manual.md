# El aire: creación y mantenimiento

Manual del 27 de noviembre de 2026. La misma copia está en `Chat/2026-11-27-el-aire-creacion-y-mantenimiento.md`.

El aire es el cuaderno de radios, bluetooth, bandas y frecuencias. Una orden anota, otra abre una sesión, otra la cierra. La sesión queda escrita en el espacio. El PTT de la radio y el adaptador de bluetooth siguen como los tenga el sistema.

Se habla desde tres lugares, con la misma frase:

- En la cara, **Aire**. El espectro muestra las franjas. El campo de abajo toma la orden.
- En el chat de Conexiones, la frase es el mensaje.
- En la terminal, `deprocast decir --con conexiones --texto "la frase"` o `deprocast espacio aire_orden --texto "la frase"`.

`aire` muestra el mapa: radios, bluetooth, bandas, frecuencias, wifi, lo que está abierto, y la línea del 2.4.

## Cómo se escribe una frecuencia

| Escritura | Lectura |
| --- | --- |
| `145.5`, `145,5`, `145.5mhz` | 145,5 MHz |
| `145` o `2437` | megahercios, porque el entero es menor que un millón |
| `145500000` o `145500000hz` | hercios |
| `12.5khz` | kilohercios |

El desde de una banda tiene que ser menor que el hasta. Un nombre pasa de 80 caracteres y se rechaza.

## Creación

El orden para dejar una estación lista es este: la radio, el bluetooth si lo hay, la banda con su derecho, la frecuencia, y el wifi si la franja es el 2.4. Repetir una frase con el mismo nombre corrige lo ya anotado.

### Radio

```text
radio yaesu vhf
```

Clases: `hf`, `vhf`, `uhf`, `ism`, `sdr`. Si no escribís clase, queda `vhf`. El nombre puede llevar espacios: `radio yaesu ft-60 vhf` se llama «yaesu ft-60». Repetir la frase cambia la clase y conserva el nombre.

### Bluetooth

```text
bluetooth auriculares audio
```

Perfiles: `audio`, `hid`, `serial`, `le`. Si no escribís perfil, queda `le`. Entra en estado `anotado`: está en el cuaderno y todavía no ocupa el aire.

```text
enlazar auriculares
soltar auriculares
```

`enlazar` lo pasa a `enlazado`. `soltar` lo devuelve a `anotado`. Repetir `bluetooth auriculares audio` cambia el perfil y deja el estado como estaba.

### Banda

La banda es el derecho. Sin una banda de emisión, la radio puede escuchar y no puede emitir.

```text
banda 2m 144 148 emision
banda 70cm 430 440 escucha
banda ism24 2400 2483 ambas 100
```

Usos: `escucha`, `emision`, `ambas`. Si no escribís uso, queda `escucha`. El número final, si está, es el tope en miliwatts. Repetir la banda sin ese número deja el tope en cero. Si hay una emisión abierta dentro de esa banda, el cuaderno rechaza un cambio que la dejaría afuera.

### Frecuencia

```text
frecuencia simplex 145.5 FM
frecuencia llamada 433.92
```

Modos: `AM`, `FM`, `SSB`, `CW`, `digital`. Si no escribís modo, queda `FM`. El ancho que usa el mapa sale del modo: SSB 2,7 kHz, CW 500 Hz, AM 6 kHz, FM y digital 12,5 kHz. Repetir la frase mueve el canal, siempre que no tenga una sesión abierta.

### Wifi

```text
wifi 6
```

El canal va de 1 a 14. Del 1 al 13 el centro arranca en 2412 MHz y sube de a 5. El 14 está en 2484 MHz. Cada canal ocupa 20 MHz, diez para cada lado. Repetir el número actualiza el mismo ocupante. El wifi no bloquea una emisión: si la pisa, el mapa lo dice.

## Mantenimiento

### Mirar antes de tocar

`aire` es el parte. Leé qué radio tiene sesión, qué bluetooth está enlazado o callado, y si la frecuencia sigue dentro de su banda. En la cara, el 2.4 aparece siempre, aunque todavía no hayas anotado nada: es la franja del bluetooth, de 2402 a 2480 MHz.

### Mover y retirar un canal

```text
mover simplex 145.2
retirar simplex
```

Las dos se niegan mientras ese canal tenga una sesión abierta. Primero `cerrar` la radio o `callar` la emisión, y después mové o retirá.

### Escuchar

```text
escuchar handy simplex
```

La escucha no pide banda de emisión. Cada radio tiene una sola sesión. Si otra radio está emitiendo encima de esa escucha, la orden no abre.

### Emitir

```text
emitir yaesu simplex
```

Abre si se cumplen las cuatro condiciones:

1. La frecuencia cae dentro de una banda `emision` o `ambas`. Si todas las bandas que la cubren son de escucha, no abre. Si no la cubre ninguna, tampoco.
2. No hay otra emisión abierta en el espacio. Una sola portadora.
3. La emisión no tapa una escucha ya abierta en otra radio.
4. En el 2.4, el bluetooth de audio, le o serial que esté enlazado tiene que ceder.

Si la banda tiene tope, la respuesta lo nombra. El tope queda anotado junto a la sesión.

### Convivir en el 2.4

Con auriculares, un enlace le o un serial enlazados, la frase es esta:

```text
emitir yaesu ism callar
```

Esos enlaces pasan a `callado`. Un `hid` puede seguir enlazado: es poco tráfico, y la respuesta lo dice. Si además el canal wifi pisa la emisión, la respuesta lo nombra y la sesión igual abre.

`enlazar` un audio, un le o un serial se niega mientras haya una emisión abierta en el 2.4. Un enlace `callado` tampoco se vuelve a enlazar hasta que esa emisión cierre.

### Cerrar

```text
cerrar handy
callar
```

`cerrar` termina la sesión de esa radio, sea escucha o emisión. `callar` termina todas las emisiones y deja las escuchas como estaban. En los dos casos, si ya no queda ninguna emisión, el bluetooth callado vuelve a `enlazado`.

`soltar` durante un callado lo deja en `anotado`. `callar` después no lo revive: solo devuelve a quienes seguían `callado`.

## Un armado

```text
radio yaesu vhf
radio handy uhf
bluetooth auriculares audio
enlazar auriculares
banda 2m 144 148 emision
frecuencia simplex 145.5 FM
escuchar handy simplex
cerrar handy
emitir yaesu simplex
callar
wifi 6
banda ism24 2400 2483 emision
frecuencia ism 2437 FM
emitir yaesu ism callar
```

La primera emisión, en 145,5, entra porque la banda 2m es de emisión y el handy ya no escucha. La segunda, en 2437, pide `callar` porque los auriculares están enlazados en el 2.4, y avisa que el wifi 6 pisa esa franja. Al terminar, `callar` devuelve los auriculares a `enlazado`.

## Dónde vive

El motor está en `nucleo/src/aire.rs`. La cara lo dibuja en **Aire**. Las tablas son `aire_radios`, `aire_enlaces`, `aire_bandas`, `aire_frecuencias`, `aire_ocupantes` y `aire_sesiones`.
