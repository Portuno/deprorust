# Deprocast para Windows

Descomprimí **Deprocast-Windows-x64.zip** y abrí **Deprocast.exe**. Conservá la carpeta `engine` junto al ejecutable. La ventana y los formularios son nativos de Windows, escritos en Rust con egui. El ejecutable reutiliza el núcleo de negocio original en un proceso local que habla por tuberías. El proceso de la aplicación abre sin publicar un puerto para su interfaz.

Los espacios se guardan en `%LOCALAPPDATA%\Deprocast\deprocast.espacios`. La primera versión en Rust conserva sus datos en `deprocast.sqlite3`. Si existe un espacio de esa versión, entrá por **Sistema → Abrir espacio completo o migrar versión web**. Podés volver al espacio anterior desde el menú lateral.

## Trasladar los datos web

1. Abrí **Datos y modelos → Migrar datos de Deprocast Web**.
2. Elegí el SQLite `mastro.db`, su carpeta de respaldo o el JSON que genera **Exportar estado** en la web. Si tenés adjuntos o medios por separado, seleccioná también la carpeta que contiene `adjuntos`, `cargas`, `taller`, `tandas` u otras carpetas del espacio original.
3. Revisá la selección y confirmá. El importador crea un espacio independiente, conserva los identificadores, reconstruye la búsqueda y comprueba SQLite antes de abrirlo.
4. Leé el informe `migration.json` del espacio importado. Si el origen no incluía algún archivo referenciado, figura en la lista de faltantes. Las filas y columnas de JSON que el esquema instalado no conoce se preservan en `desktop_import_schema` y `desktop_import_rows`. La copia SQLite conserva sus tablas originales.

La bitácora cifrada mantiene su formato y necesita la misma frase de paso. Las integraciones del espacio requieren sus credenciales. Las rutinas y los puertos opcionales arrancan apagados en cada sesión. Podés guardar una copia SQLite con los archivos del espacio, o exportar JSON compatible con la versión web desde **Datos y modelos**. La copia de carpeta es el formato que conserva también adjuntos de chat y medios de las otras áreas.

También podés migrar desde PowerShell:

```powershell
.\Deprocast.exe --migrar-web "C:\ruta\mastro.db"
.\Deprocast.exe --migrar-web "C:\ruta\deprocast-estado.json" --archivos-web "C:\ruta\data"
.\Deprocast.exe --diagnostico-motor
```

Usá `--db "C:\ruta\perfil.sqlite3"` para mantener un conjunto separado de espacios durante una prueba.

## Usar Mastropiero

**Mastropiero** abre el historial de conversaciones y diarios. Podés seguir un turno en curso, desplegar el resultado de las herramientas, abrir una cita y cargar mensajes anteriores. Una acción propuesta aparece con sus argumentos para aprobarla o rechazarla. Los cambios que el núcleo marca como reversibles también se pueden deshacer desde el historial.

En **Datos y modelos** configurá un servidor compatible que escuche en `127.0.0.1` o `[::1]`, con los nombres exactos de los modelos. También podés usar NaN con `NAN_API_KEY` en `integraciones.env`, dentro del espacio. Reiniciá el motor del espacio después de cambiar ese archivo. El modo sin modelo recupera fuentes del corpus y el catálogo de **Herramientas** permite operar directamente.

## Áreas de trabajo

El menú incluye jornada, misiones y runs, calendario y encargos programados, salud y finanzas, corpus y cuadernos, personas y grafo, liga, jugador, academia e idiomas, mundo, encargos de cliente, Taller y Estudio, Directo, integraciones y Fragua. Los botones de cada área abren las operaciones frecuentes. **Herramientas** reúne las operaciones y los formularios del núcleo, con edición JSON para parámetros avanzados.

- **Corpus** importa archivos, carpetas preparadas y exportaciones de Takeout. La búsqueda y las citas conservan los identificadores de las fuentes migradas.
- **Taller y Estudio** permiten crear y revisar artefactos, importar vídeo, editar capas, exportar montajes y abrir medios. La vista de juegos HTML abre una página local aislada en el navegador. FFmpeg, FFprobe y FFplay están en `engine\media`.
- **Directo** permite elegir pantalla o ventana y micrófono, iniciar una sesión explícitamente y detenerla desde el encabezado. El análisis de imágenes y la transcripción requieren el proveedor de medios.
- **Integraciones** permite configurar Google, vincular dispositivos y usar la puerta autenticada para apps, MCP y webhooks. La puerta opcional escucha en `127.0.0.1`. Un cliente en otro dispositivo necesita la URL HTTPS de un proxy que ya tengas configurado.
- **Fragua** conserva propuestas y trabajos previos. Para ejecutar una forja local hacen falta Git, el checkout de trabajo y los requisitos del núcleo para validar cambios. Configurá el checkout con `DEPROCAST_FRAGUA_REPO` en `integraciones.env`. La conexión a proveedores externos, incluidas cuentas de publicación y Google, depende de credenciales y permisos reales.

## Compilar y probar

Con Rust para Windows, Node 24 y npm, prepará la entrega desde la carpeta del proyecto:

```powershell
node desktop/prepare.mjs
cargo test --locked
node --disable-warning=ExperimentalWarning --test desktop/desktop.test.mjs
cargo build --release --locked
Copy-Item target/release/deprocast.exe dist/Deprocast.exe
```

`desktop/package.ps1` prepara también FFmpeg y crea el ZIP. Las pruebas del motor usan bases y archivos temporales, un servidor de modelos simulado y vídeo generado. El proceso de prueba no captura el escritorio ni usa el micrófono.

