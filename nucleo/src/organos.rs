//! Tablas de los órganos. Cuando una está viva, el importador la llena columna a columna.

use rusqlite::Connection;

use crate::Result;

pub const VIVAS: &[&str] = &[
    "quantomos",
    "cargas",
    "runs",
    "bandas",
    "hojas",
    "tandas",
    "youtube_cola",
    "youtube_canales",
    "musica",
    "puerta",
    "capturas",
    "criba_votos",
    "mano_partidas",
    "hipotesis",
    "criba72",
    "criba72_votos",
    "exploraciones",
    "vectores",
    "pasajes",
    "destilados",
    "grafo_nodos",
    "grafo_aristas",
    "cuadernos",
    "dominios",
    "clases_academia",
    "tarjetas",
    "idiomas",
    "obras",
    "artefactos",
    "prensa",
    "observatorio",
    "feed",
    "radar",
    "campanas",
    "paginas",
    "personas",
    "relaciones",
    "fallos",
    "suenos",
    "fragua",
    "gemelo",
    "taxonomia",
    "brujula_notas",
    "eventos_cal",
    "lugares",
    "recorridos",
    "sesiones_directo",
    "uso_dia",
    "programados",
    "linea",
    "movimientos",
    "tesoro_cuentas",
    "tesoro_asientos",
    "compras",
    "reservas",
    "avisos_pago",
    "benchmark",
    "salud",
    "habitos",
    "capsulas",
    "voces",
    "hablantes",
    "logos_fuentes",
    "logos_organos",
    "cuentas_servicio",
    "reglas_correo",
    "validaciones",
    "respaldos",
    "aire_radios",
    "aire_enlaces",
    "aire_bandas",
    "aire_frecuencias",
    "aire_ocupantes",
    "aire_sesiones",
    "chiwt_vinculos",
];

pub fn es_viva(nombre: &str) -> bool {
    VIVAS.contains(&nombre)
}

pub fn asegurar(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS quantomos (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           texto TEXT NOT NULL DEFAULT '',
           estado TEXT NOT NULL DEFAULT 'proto',
           peso INTEGER,
           padre_id INTEGER,
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS cargas (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           origen TEXT NOT NULL DEFAULT '',
           tipo TEXT NOT NULL DEFAULT 'nota',
           pieza_ids TEXT NOT NULL DEFAULT '[]',
           deshecha INTEGER NOT NULL DEFAULT 0,
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE UNIQUE INDEX IF NOT EXISTS cargas_origen_viva ON cargas(origen) WHERE origen != '' AND deshecha = 0;
         CREATE TABLE IF NOT EXISTS runs (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           nombre TEXT NOT NULL DEFAULT '',
           minutos INTEGER NOT NULL DEFAULT 0,
           fecha TEXT NOT NULL DEFAULT '',
           estado TEXT NOT NULL DEFAULT 'disenada',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS bandas (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           run_id INTEGER NOT NULL DEFAULT 0,
           orden INTEGER NOT NULL DEFAULT 0,
           minutos INTEGER NOT NULL DEFAULT 0,
           titulo TEXT NOT NULL DEFAULT '',
           inicio_min INTEGER,
           estado TEXT NOT NULL DEFAULT 'pendiente'
         );
         CREATE TABLE IF NOT EXISTS hojas (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           texto TEXT NOT NULL DEFAULT '',
           origen TEXT NOT NULL DEFAULT 'tableta',
           estado TEXT NOT NULL DEFAULT 'lista',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS tandas (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           texto TEXT NOT NULL DEFAULT '',
           estado TEXT NOT NULL DEFAULT 'aviso',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS youtube_cola (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           url TEXT NOT NULL DEFAULT '',
           estado TEXT NOT NULL DEFAULT 'pendiente',
           intentos INTEGER NOT NULL DEFAULT 0,
           transcripcion TEXT NOT NULL DEFAULT '',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE UNIQUE INDEX IF NOT EXISTS youtube_url ON youtube_cola(url);
         CREATE TABLE IF NOT EXISTS youtube_canales (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           canal TEXT NOT NULL DEFAULT '',
           estado TEXT NOT NULL DEFAULT 'propuesto',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS musica (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           origen TEXT NOT NULL DEFAULT '',
           titulo TEXT NOT NULL DEFAULT '',
           creada_en INTEGER NOT NULL DEFAULT 0,
           UNIQUE(origen, titulo)
         );
         CREATE TABLE IF NOT EXISTS puerta (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           canal TEXT NOT NULL DEFAULT '',
           tipo TEXT NOT NULL DEFAULT 'texto',
           texto TEXT NOT NULL DEFAULT '',
           correccion TEXT NOT NULL DEFAULT '',
           destino TEXT NOT NULL DEFAULT '',
           destino_id INTEGER NOT NULL DEFAULT 0,
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS capturas (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           texto TEXT NOT NULL DEFAULT '',
           tipo TEXT NOT NULL DEFAULT '',
           estado TEXT NOT NULL DEFAULT 'aplicada',
           ref_tabla TEXT NOT NULL DEFAULT '',
           ref_id INTEGER NOT NULL DEFAULT 0,
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS criba_votos (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           pieza_id INTEGER NOT NULL DEFAULT 0,
           peso INTEGER NOT NULL DEFAULT 0,
           estado TEXT NOT NULL DEFAULT 'vigente',
           origen_pieza INTEGER,
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS mano_partidas (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           frases TEXT NOT NULL DEFAULT '[]',
           pesos TEXT NOT NULL DEFAULT '[]',
           choques TEXT NOT NULL DEFAULT '[]',
           puentes TEXT NOT NULL DEFAULT '[]',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS hipotesis (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           condicion TEXT NOT NULL DEFAULT '',
           resultado TEXT NOT NULL DEFAULT '',
           metrica TEXT NOT NULL DEFAULT '',
           umbral INTEGER NOT NULL DEFAULT 1,
           estado TEXT NOT NULL DEFAULT 'abierta',
           lectura TEXT NOT NULL DEFAULT '',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS criba72 (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           titulo TEXT NOT NULL DEFAULT '',
           ejes TEXT NOT NULL DEFAULT '[]',
           frases TEXT NOT NULL DEFAULT '[]',
           pares TEXT NOT NULL DEFAULT '[]',
           lectura TEXT NOT NULL DEFAULT '',
           cerrada INTEGER NOT NULL DEFAULT 0,
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS criba72_votos (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           criba_id INTEGER NOT NULL DEFAULT 0,
           indice INTEGER NOT NULL DEFAULT 0,
           peso INTEGER NOT NULL DEFAULT 0,
           UNIQUE(criba_id, indice)
         );
         CREATE TABLE IF NOT EXISTS exploraciones (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           fuente TEXT NOT NULL DEFAULT '',
           consulta TEXT NOT NULL DEFAULT '',
           url TEXT NOT NULL DEFAULT '',
           estado TEXT NOT NULL DEFAULT 'anotada',
           detalle TEXT NOT NULL DEFAULT '',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS vectores (
           pieza_id INTEGER PRIMARY KEY,
           vector TEXT NOT NULL DEFAULT '{}'
         );
         CREATE TABLE IF NOT EXISTS pasajes (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           pieza_id INTEGER NOT NULL DEFAULT 0,
           texto TEXT NOT NULL DEFAULT '',
           mes TEXT NOT NULL DEFAULT '',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS destilados (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           mes TEXT NOT NULL DEFAULT '',
           texto TEXT NOT NULL DEFAULT '',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS grafo_nodos (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           entidad_id INTEGER NOT NULL DEFAULT 0,
           nombre TEXT NOT NULL DEFAULT '',
           UNIQUE(entidad_id)
         );
         CREATE TABLE IF NOT EXISTS grafo_aristas (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           a INTEGER NOT NULL DEFAULT 0,
           b INTEGER NOT NULL DEFAULT 0,
           peso INTEGER NOT NULL DEFAULT 1,
           UNIQUE(a, b)
         );
         CREATE TABLE IF NOT EXISTS cuadernos (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           titulo TEXT NOT NULL DEFAULT '',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS dominios (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           nombre TEXT NOT NULL DEFAULT '',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS clases_academia (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           dominio_id INTEGER NOT NULL DEFAULT 0,
           titulo TEXT NOT NULL DEFAULT '',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS tarjetas (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           dominio_id INTEGER NOT NULL DEFAULT 0,
           frente TEXT NOT NULL DEFAULT '',
           dorso TEXT NOT NULL DEFAULT '',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS idiomas (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           codigo TEXT NOT NULL DEFAULT '',
           nombre TEXT NOT NULL DEFAULT '',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS obras (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           titulo TEXT NOT NULL DEFAULT '',
           autor TEXT NOT NULL DEFAULT '',
           estado TEXT NOT NULL DEFAULT 'en_estante',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS artefactos (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           titulo TEXT NOT NULL DEFAULT '',
           tipo TEXT NOT NULL DEFAULT 'imagen',
           ruta TEXT NOT NULL DEFAULT '',
           estado TEXT NOT NULL DEFAULT 'registrado',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS prensa (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           original TEXT NOT NULL DEFAULT '',
           traduccion TEXT NOT NULL DEFAULT '',
           tema TEXT NOT NULL DEFAULT '',
           territorio TEXT NOT NULL DEFAULT '',
           importa INTEGER,
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS observatorio (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           titulo TEXT NOT NULL DEFAULT '',
           detalle TEXT NOT NULL DEFAULT '',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS feed (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           titulo TEXT NOT NULL DEFAULT '',
           fuente TEXT NOT NULL DEFAULT '',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS radar (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           consulta TEXT NOT NULL DEFAULT '',
           fuente TEXT NOT NULL DEFAULT '',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS campanas (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           nombre TEXT NOT NULL DEFAULT '',
           estado TEXT NOT NULL DEFAULT 'abierta',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS paginas (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           numero INTEGER NOT NULL DEFAULT 0 UNIQUE,
           nombre TEXT NOT NULL DEFAULT '',
           cuerpo TEXT NOT NULL DEFAULT '',
           actualizada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS personas (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           nombre TEXT NOT NULL DEFAULT '',
           relacion TEXT NOT NULL DEFAULT '',
           notas TEXT NOT NULL DEFAULT '',
           anterior TEXT NOT NULL DEFAULT '',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS relaciones (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           persona_id INTEGER NOT NULL DEFAULT 0,
           texto TEXT NOT NULL DEFAULT '',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS fallos (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           texto TEXT NOT NULL DEFAULT '',
           veces INTEGER NOT NULL DEFAULT 1,
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS suenos (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           texto TEXT NOT NULL DEFAULT '',
           emociones TEXT NOT NULL DEFAULT '',
           interpretacion TEXT NOT NULL DEFAULT '',
           estado TEXT NOT NULL DEFAULT 'anotado',
           padre_id INTEGER,
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS fragua (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           titulo TEXT NOT NULL DEFAULT '',
           plan TEXT NOT NULL DEFAULT '',
           estado TEXT NOT NULL DEFAULT 'abierta',
           repo TEXT NOT NULL DEFAULT 'deprocast-rust',
           creada_en INTEGER NOT NULL DEFAULT 0,
           cerrada_en INTEGER
         );
         CREATE TABLE IF NOT EXISTS gemelo (
           id INTEGER PRIMARY KEY CHECK (id = 1),
           texto TEXT NOT NULL DEFAULT '',
           actualizada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS taxonomia (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           familia TEXT NOT NULL DEFAULT '',
           valor TEXT NOT NULL DEFAULT '',
           UNIQUE(familia, valor)
         );
         CREATE TABLE IF NOT EXISTS brujula_notas (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           fecha TEXT NOT NULL DEFAULT '',
           texto TEXT NOT NULL DEFAULT '',
           fuente TEXT NOT NULL DEFAULT '',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS eventos_cal (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           fecha TEXT NOT NULL DEFAULT '',
           titulo TEXT NOT NULL DEFAULT '',
           hora TEXT NOT NULL DEFAULT '',
           minutos INTEGER NOT NULL DEFAULT 60,
           todo_el_dia INTEGER NOT NULL DEFAULT 0,
           regla TEXT NOT NULL DEFAULT '',
           zona TEXT NOT NULL DEFAULT '',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS lugares (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           nombre TEXT NOT NULL DEFAULT '',
           tipo TEXT NOT NULL DEFAULT 'lugar',
           region TEXT NOT NULL DEFAULT '',
           lat REAL,
           lon REAL,
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS recorridos (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           nombre TEXT NOT NULL DEFAULT '',
           lugares TEXT NOT NULL DEFAULT '[]',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS sesiones_directo (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           titulo TEXT NOT NULL DEFAULT '',
           estado TEXT NOT NULL DEFAULT 'abierta',
           notas TEXT NOT NULL DEFAULT '',
           creada_en INTEGER NOT NULL DEFAULT 0,
           cerrada_en INTEGER
         );
         CREATE TABLE IF NOT EXISTS uso_dia (
           fecha TEXT PRIMARY KEY,
           hablo INTEGER NOT NULL DEFAULT 0,
           escucho INTEGER NOT NULL DEFAULT 0,
           camino INTEGER NOT NULL DEFAULT 0,
           quieto INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS programados (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           cuando_ms INTEGER NOT NULL DEFAULT 0,
           texto TEXT NOT NULL DEFAULT '',
           estado TEXT NOT NULL DEFAULT 'pendiente',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS linea (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           cuando_ms INTEGER NOT NULL DEFAULT 0,
           texto TEXT NOT NULL DEFAULT '',
           fuente TEXT NOT NULL DEFAULT ''
         );
         CREATE TABLE IF NOT EXISTS movimientos (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           fecha TEXT NOT NULL DEFAULT '',
           tipo TEXT NOT NULL DEFAULT 'gasto',
           monto TEXT NOT NULL DEFAULT '0',
           detalle TEXT NOT NULL DEFAULT '',
           origen TEXT NOT NULL DEFAULT 'mano',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS tesoro_cuentas (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           nombre TEXT NOT NULL DEFAULT '',
           tipo TEXT NOT NULL DEFAULT 'caja',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS tesoro_asientos (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           cuenta_id INTEGER NOT NULL DEFAULT 0,
           monto TEXT NOT NULL DEFAULT '0',
           detalle TEXT NOT NULL DEFAULT '',
           estado TEXT NOT NULL DEFAULT 'propuesta',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS compras (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           texto TEXT NOT NULL DEFAULT '',
           estado TEXT NOT NULL DEFAULT 'pendiente',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS reservas (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           texto TEXT NOT NULL DEFAULT '',
           cuando TEXT NOT NULL DEFAULT '',
           estado TEXT NOT NULL DEFAULT 'activa',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS avisos_pago (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           texto TEXT NOT NULL DEFAULT '',
           vence TEXT NOT NULL DEFAULT '',
           estado TEXT NOT NULL DEFAULT 'abierto',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS benchmark (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           modelo TEXT NOT NULL DEFAULT '',
           puntaje REAL NOT NULL DEFAULT 0,
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS salud (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           fecha TEXT NOT NULL DEFAULT '',
           tipo TEXT NOT NULL DEFAULT '',
           valor TEXT NOT NULL DEFAULT '',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS habitos (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           nombre TEXT NOT NULL DEFAULT '',
           activo INTEGER NOT NULL DEFAULT 1,
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS capsulas (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           ruta TEXT NOT NULL DEFAULT '',
           consentimiento INTEGER NOT NULL DEFAULT 0,
           estado TEXT NOT NULL DEFAULT 'registrada',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS voces (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           hablante TEXT NOT NULL DEFAULT '',
           texto TEXT NOT NULL DEFAULT '',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS hablantes (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           nombre TEXT NOT NULL DEFAULT '',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS logos_fuentes (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           rubro TEXT NOT NULL DEFAULT '',
           cita TEXT NOT NULL DEFAULT '',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS logos_organos (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           rubro TEXT NOT NULL DEFAULT '',
           estado TEXT NOT NULL DEFAULT 'propuesto',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS cuentas_servicio (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           red TEXT NOT NULL DEFAULT '',
           nombre TEXT NOT NULL DEFAULT '',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS reglas_correo (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           regla TEXT NOT NULL DEFAULT '',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS validaciones (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           accion TEXT NOT NULL DEFAULT '',
           titulo TEXT NOT NULL DEFAULT '',
           dato TEXT NOT NULL DEFAULT '{}',
           estado TEXT NOT NULL DEFAULT 'pendiente',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS respaldos (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           ruta TEXT NOT NULL DEFAULT '',
           tipo TEXT NOT NULL DEFAULT 'json',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS decisiones (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           tipo TEXT NOT NULL DEFAULT '',
           referencia TEXT NOT NULL DEFAULT '',
           accion TEXT NOT NULL DEFAULT '',
           deshacer TEXT NOT NULL DEFAULT '{}',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS movimientos_sugeridos (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           fecha TEXT NOT NULL DEFAULT '',
           monto REAL NOT NULL DEFAULT 0,
           moneda TEXT NOT NULL DEFAULT '',
           descripcion TEXT NOT NULL DEFAULT '',
           dicho TEXT NOT NULL DEFAULT '',
           estado TEXT NOT NULL DEFAULT 'pendiente',
           movimiento_id INTEGER,
           creado_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS inventario (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           personaje TEXT NOT NULL DEFAULT 'jugador',
           nombre TEXT NOT NULL DEFAULT '',
           detalle TEXT NOT NULL DEFAULT '',
           tipo TEXT NOT NULL DEFAULT 'recurso',
           estado TEXT NOT NULL DEFAULT 'sugerido',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS practicas (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           fecha TEXT NOT NULL DEFAULT '',
           texto TEXT NOT NULL DEFAULT '',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS predicciones (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           fecha TEXT NOT NULL DEFAULT '',
           texto TEXT NOT NULL DEFAULT '',
           probabilidad REAL NOT NULL DEFAULT 0.5,
           tipo TEXT NOT NULL DEFAULT '',
           criterio TEXT NOT NULL DEFAULT '',
           resultado INTEGER,
           estado TEXT NOT NULL DEFAULT 'abierta',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS mano_jugadas (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           quantomo_id INTEGER NOT NULL DEFAULT 0,
           gesto TEXT NOT NULL DEFAULT '',
           peso INTEGER,
           porque TEXT NOT NULL DEFAULT '',
           etapa_antes TEXT NOT NULL DEFAULT '',
           peso_antes INTEGER,
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS mano_eventos (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           tipo TEXT NOT NULL DEFAULT '',
           texto TEXT NOT NULL DEFAULT '',
           ids TEXT NOT NULL DEFAULT '[]',
           estado TEXT NOT NULL DEFAULT 'pendiente',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS gasto_auto (
           fecha TEXT PRIMARY KEY,
           tokens INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS chiwt_vinculos (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           project_id TEXT NOT NULL UNIQUE,
           nombre TEXT NOT NULL DEFAULT '',
           nota TEXT NOT NULL DEFAULT '',
           creada_en INTEGER NOT NULL DEFAULT 0
         );",
    )?;
    Ok(())
}
