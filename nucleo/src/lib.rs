//! El primer aliento: un espacio, el creador, una conversación, y el corpus con cita.

mod aire;
mod api;
mod biblioteca;
mod calendario;
mod captura;
mod chat_reglas;
mod chiwt;
mod claves;
mod clima;
mod conexiones;
mod corpus;
mod criba;
mod criba_red;
mod doctor;
mod entidades;
mod finanzas;
mod geometria;
mod herramientas;
mod importar;
mod infra;
mod liga;
mod mcp;
mod mcp_ajeno;
mod memoria;
mod misiones;
mod nan;
mod organos;
mod pedido;
mod pipeline;
mod profundidad;
mod quantomos;
mod respaldo;
mod rutinas;
mod servidor;
mod televisor;
mod territorio;
mod validar;
mod vista;
mod vitalidad;
mod web;

pub use api::ejecutar_en;
pub use doctor::revisar as doctor;
pub use importar::{importar, Informe};
pub use mcp::servir as servir_mcp;
pub use mcp::seccion as seccion_mcp;
pub use servidor::servir as servir_http;
pub use televisor::arrancar as servir_tv;
pub use televisor::arrancar_espejo as servir_espejo;

pub fn listar_mcp_ajenos(ruta: &Path) -> Result<serde_json::Value> {
    let conn = conectar(ruta)?;
    mcp_ajeno::listar(&conn)
}

pub fn anotar_mcp_ajeno(ruta: &Path, nombre: &str, destino: &str) -> Result<serde_json::Value> {
    let conn = conectar(ruta)?;
    mcp_ajeno::anotar(&conn, nombre, destino)
}

pub fn estudiar_mcp_ajeno(ruta: &Path, nombre: &str) -> Result<serde_json::Value> {
    let conn = conectar(ruta)?;
    mcp_ajeno::estudiar(&conn, nombre)
}

pub fn usar_mcp_ajeno(
    ruta: &Path,
    nombre: &str,
    herramienta: &str,
    argumentos: &serde_json::Value,
    confirmado: bool,
) -> Result<serde_json::Value> {
    let conn = conectar(ruta)?;
    mcp_ajeno::usar(&conn, nombre, herramienta, argumentos, confirmado)
}

pub use corpus::Pieza;

use std::path::{Path, PathBuf};

use chrono::{DateTime, Datelike, Local, TimeZone};
use rusqlite::{Connection, OptionalExtension};
use serde::Serialize;

pub const NOMBRE_CREADOR: &str = "Lautaro Joaquin Sarni Santos Estiben Riveron";
pub const ROL_CREADOR: &str = "creador";
pub const TRATO_INICIAL: &str = "Lautaro";
pub const ORACULO_WEB: &str = "e49c512c4ee0114dc7ca588f5816636cb521bd25";

const TEXTO_MAX: usize = 32_000;

#[derive(Debug)]
pub struct Error(pub String);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

impl From<rusqlite::Error> for Error {
    fn from(value: rusqlite::Error) -> Self {
        Error(value.to_string())
    }
}

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Estado {
    pub creador: String,
    pub rol: String,
    pub trato: String,
    pub espacio: String,
    pub conversacion: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Perfil {
    pub nombre: String,
    pub trato: String,
    pub nan: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Dia {
    pub fecha: String,
    pub titulo: String,
    pub nota: String,
    pub agenda: Vec<String>,
    pub partes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Ficha {
    pub id: i64,
    pub titulo: String,
    pub nivel: String,
    pub fuente: String,
    pub extracto: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Mensaje {
    pub id: i64,
    pub rol: String,
    pub texto: String,
    pub creado_en: i64,
}

/// Lee `.env` e `integraciones.env` antes de hablar con NaN o con el calendario.
pub fn preparar(ruta: &Path) {
    claves::cargar(ruta);
}

/// `DEPROCAST_ESPACIO` si está puesta; si no, el espacio del usuario.
pub fn ruta_por_defecto() -> PathBuf {
    if let Ok(puesta) = std::env::var("DEPROCAST_ESPACIO") {
        if !puesta.is_empty() {
            return PathBuf::from(puesta);
        }
    }
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("."))
                .join(".local")
                .join("share")
        });
    base.join("deprocast").join("espacio.sqlite3")
}

pub fn abrir(ruta: &Path) -> Result<Estado> {
    let conn = conectar(ruta)?;
    let (creador, rol, trato) = creador_de(&conn)?;
    let conversacion = conversacion_de(&conn)?;
    Ok(Estado {
        creador,
        rol,
        trato,
        espacio: ruta.display().to_string(),
        conversacion,
    })
}

pub fn decir(ruta: &Path, texto: &str) -> Result<Vec<Mensaje>> {
    decir_en(ruta, texto, "mastropiero")
}

pub fn decir_en(ruta: &Path, texto: &str, con: &str) -> Result<Vec<Mensaje>> {
    let texto = texto.trim();
    if texto.is_empty() {
        return Err(Error("El mensaje está vacío.".into()));
    }
    if texto.chars().count() > TEXTO_MAX {
        return Err(Error(format!("El mensaje pasa de {TEXTO_MAX} caracteres.")));
    }
    let con = if con.trim().is_empty() { "mastropiero" } else { con.trim() };
    if con != "mastropiero" && con != "conexiones" {
        return Err(Error("Esa conversación no existe.".into()));
    }
    let conn = conectar(ruta)?;
    let conversacion = conversacion_por(&conn, con)?;
    let ahora = ahora_ms();
    conn.execute(
        "INSERT INTO mensajes (conversacion_id, rol, texto, creado_en) VALUES (?1, 'operador', ?2, ?3)",
        (conversacion, texto, ahora),
    )?;
    let id_operador = conn.last_insert_rowid();
    let respuesta_en = ahora_ms().max(ahora);
    let trato = creador_de(&conn)?.2;
    let (rol, respuesta) = if con == "conexiones" {
        let respuesta = if let Some(nota) = conexiones::anotar(&conn, texto)? {
            nota
        } else if let Some(hecho) = web::frase(texto)? {
            claves::tapar(&hecho)
        } else {
            match conexiones::pensar(&conn, &trato, &turnos_para_modelo(&conn, conversacion)?) {
                Ok(texto) => texto,
                Err(error) => claves::tapar(&error.0),
            }
        };
        ("conexiones", respuesta)
    } else {
        chat_reglas::escriba(&conn, texto)?;
        let _ = misiones::marcar_disparos(&conn, texto);
        let citas = corpus::buscar(&conn, texto, 5)?;
        let respuesta = if let Some(aviso) = chat_reglas::guardia(texto) {
            aviso
        } else if let Some(aviso) = vitalidad::entrada_de_sueno(&conn, texto)? {
            aviso
        } else if let Some(clave) = clave_nan(&conn)? {
            match dialogar(
                &conn,
                &clave,
                &trato,
                &hora_de(respuesta_en),
                &corpus::citar(&citas),
                &turnos_para_modelo(&conn, conversacion)?,
            ) {
                Ok(texto) => texto,
                Err(error) => format!("{}\n\n{}", error, respuesta_de(&trato, respuesta_en, &citas)),
            }
        } else {
            respuesta_de(&trato, respuesta_en, &citas)
        };
        ("mastropiero", respuesta)
    };
    conn.execute(
        "INSERT INTO mensajes (conversacion_id, rol, texto, creado_en) VALUES (?1, ?2, ?3, ?4)",
        (conversacion, rol, &respuesta, respuesta_en),
    )?;
    let id_mastropiero = conn.last_insert_rowid();
    Ok(vec![
        Mensaje {
            id: id_operador,
            rol: "operador".into(),
            texto: texto.into(),
            creado_en: ahora,
        },
        Mensaje {
            id: id_mastropiero,
            rol: rol.into(),
            texto: respuesta,
            creado_en: respuesta_en,
        },
    ])
}

pub fn historial(ruta: &Path) -> Result<Vec<Mensaje>> {
    let conn = conectar(ruta)?;
    let conversacion = conversacion_de(&conn)?;
    let mut consulta = conn.prepare(
        "SELECT id, rol, texto, creado_en FROM (
            SELECT id, rol, texto, creado_en FROM mensajes
            WHERE conversacion_id = ?1
            ORDER BY id DESC
            LIMIT 40
         ) ORDER BY id",
    )?;
    let filas = consulta.query_map([conversacion], |fila| {
        Ok(Mensaje {
            id: fila.get(0)?,
            rol: fila.get(1)?,
            texto: fila.get(2)?,
            creado_en: fila.get(3)?,
        })
    })?;
    let mut mensajes = Vec::new();
    for fila in filas {
        mensajes.push(fila?);
    }
    Ok(mensajes)
}

pub fn ingerir(ruta: &Path, titulo: &str, contenido: &str, nivel: &str) -> Result<Pieza> {
    let conn = conectar(ruta)?;
    corpus::ingerir(&conn, titulo, contenido, nivel)
}

pub fn cargar_archivo(ruta: &Path, archivo: &Path) -> Result<Vec<Pieza>> {
    let bytes = std::fs::read(archivo)
        .map_err(|e| Error(format!("No pude leer {}: {e}", archivo.display())))?;
    let texto = String::from_utf8(bytes).map_err(|_| Error("El archivo no es texto.".into()))?;
    let nombre = archivo
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("archivo");
    let conn = conectar(ruta)?;
    corpus::ingerir_archivo(&conn, nombre, &texto)
}

pub fn buscar(ruta: &Path, consulta: &str) -> Result<Vec<Pieza>> {
    let conn = conectar(ruta)?;
    corpus::buscar(&conn, consulta, 5)
}

pub fn alta_entidad(ruta: &Path, tipo: &str, nombre: &str) -> Result<entidades::Entidad> {
    let conn = conectar(ruta)?;
    entidades::alta(&conn, tipo, nombre, None)
}

pub fn listar_entidades(ruta: &Path) -> Result<Vec<entidades::Entidad>> {
    let conn = conectar(ruta)?;
    entidades::listar(&conn)
}

pub fn renombrar_entidad(ruta: &Path, id: i64, nombre: &str) -> Result<entidades::Entidad> {
    let conn = conectar(ruta)?;
    entidades::editar(&conn, id, nombre)
}

pub fn vincular_entidad(ruta: &Path, entidad: i64, pieza: i64) -> Result<entidades::Entidad> {
    let conn = conectar(ruta)?;
    entidades::vincular(&conn, entidad, pieza)
}

pub fn recordar(ruta: &Path, texto: &str, tipo: &str) -> Result<memoria::Recuerdo> {
    let conn = conectar(ruta)?;
    memoria::recordar(&conn, texto, tipo, None)
}

pub fn corregir_recuerdo(ruta: &Path, id: i64, texto: &str) -> Result<memoria::Recuerdo> {
    let conn = conectar(ruta)?;
    memoria::corregir(&conn, id, texto)
}

pub fn listar_memoria(ruta: &Path) -> Result<Vec<memoria::Recuerdo>> {
    let conn = conectar(ruta)?;
    memoria::listar(&conn)
}

pub fn fijar_mision(ruta: &Path, nivel: &str, titulo: &str) -> Result<misiones::Mision> {
    let conn = conectar(ruta)?;
    misiones::fijar(&conn, nivel, titulo)
}

pub fn listar_misiones(ruta: &Path) -> Result<Vec<misiones::Mision>> {
    let conn = conectar(ruta)?;
    misiones::listar(&conn)
}

pub fn forjar(ruta: &Path, clase: &str) -> Result<liga::Ficha> {
    let conn = conectar(ruta)?;
    liga::forjar(&conn, clase, None)
}

pub fn crear_proyecto(ruta: &Path, nombre: &str) -> Result<liga::Ficha> {
    let conn = conectar(ruta)?;
    Ok(liga::proyecto(&conn, nombre)?.1)
}

pub fn publicar_tarea(ruta: &Path, clase: &str, texto: &str, dominio: Option<&str>) -> Result<liga::Tarea> {
    let conn = conectar(ruta)?;
    liga::publicar(&conn, clase, texto, dominio)
}

pub fn roster(ruta: &Path) -> Result<Vec<liga::Ficha>> {
    let conn = conectar(ruta)?;
    liga::roster(&conn)
}

pub fn tareas_liga(ruta: &Path) -> Result<Vec<liga::Tarea>> {
    let conn = conectar(ruta)?;
    liga::tareas(&conn)
}

pub fn tick_liga(ruta: &Path) -> Result<Vec<liga::Evento>> {
    let conn = conectar(ruta)?;
    liga::tick(&conn)
}

pub fn rutinas(ruta: &Path) -> Result<Vec<String>> {
    let conn = conectar(ruta)?;
    rutinas::poner_al_dia(&conn, ahora_ms())
}

pub fn rutinas_en(ruta: &Path, ahora: i64) -> Result<Vec<String>> {
    let conn = conectar(ruta)?;
    rutinas::poner_al_dia(&conn, ahora)
}

pub fn guardar_calendario(ruta: &Path, valor: &str) -> Result<()> {
    let conn = conectar(ruta)?;
    rutinas::guardar_ics(&conn, valor)
}

pub fn perfil(ruta: &Path) -> Result<Perfil> {
    let conn = conectar(ruta)?;
    let (nombre, _, trato) = creador_de(&conn)?;
    Ok(Perfil {
        nombre,
        trato,
        nan: clave_nan(&conn)?.is_some(),
    })
}

pub fn fijar_nan(ruta: &Path, clave: &str) -> Result<()> {
    let clave = clave.trim();
    if clave.chars().count() < 8 || clave.chars().any(char::is_whitespace) {
        return Err(Error("La clave de NaN no sirve.".into()));
    }
    let conn = conectar(ruta)?;
    conn.execute(
        "INSERT INTO ajustes (clave, valor) VALUES ('nan_api_key', ?1)
         ON CONFLICT(clave) DO UPDATE SET valor = excluded.valor",
        [clave],
    )?;
    Ok(())
}

pub fn olvidar_nan(ruta: &Path) -> Result<()> {
    let conn = conectar(ruta)?;
    conn.execute("DELETE FROM ajustes WHERE clave = 'nan_api_key'", [])?;
    Ok(())
}

pub fn mesa(ruta: &Path) -> Result<serde_json::Value> {
    let conn = conectar(ruta)?;
    vista::mesa(&conn)
}

const MENU_CLAVE: &str = "menu_piezas";

pub fn menu_ver(ruta: &Path) -> Result<serde_json::Value> {
    let conn = conectar(ruta)?;
    Ok(serde_json::json!({ "piezas": menu_leer(&conn)? }))
}

pub fn menu_tocar(ruta: &Path, id: &str) -> Result<serde_json::Value> {
    let id = menu_id(id)?;
    let conn = conectar(ruta)?;
    let mut piezas = menu_leer(&conn)?;
    let mut pieza = piezas.get(&id).and_then(|v| v.as_object()).cloned().unwrap_or_default();
    let clics = pieza.get("clics").and_then(|v| v.as_i64()).unwrap_or(0).saturating_add(1);
    pieza.insert("clics".into(), serde_json::json!(clics));
    piezas.insert(id, serde_json::Value::Object(pieza));
    menu_guardar(&conn, &piezas)?;
    Ok(serde_json::json!({ "piezas": piezas }))
}

pub fn menu_vincular(ruta: &Path, id: &str, archivo: &str) -> Result<serde_json::Value> {
    let id = menu_id(id)?;
    let archivo = archivo.trim();
    if archivo.is_empty() {
        return Err(Error("Falta la carpeta o el archivo.".into()));
    }
    let camino = std::path::Path::new(archivo);
    if !camino.exists() {
        return Err(Error("No está esa carpeta o archivo.".into()));
    }
    let tipo = if camino.is_dir() { "carpeta" } else { "archivo" };
    let conn = conectar(ruta)?;
    let mut piezas = menu_leer(&conn)?;
    let mut pieza = piezas.get(&id).and_then(|v| v.as_object()).cloned().unwrap_or_default();
    pieza.insert("ruta".into(), serde_json::json!(archivo));
    pieza.insert("tipo".into(), serde_json::json!(tipo));
    piezas.insert(id, serde_json::Value::Object(pieza));
    menu_guardar(&conn, &piezas)?;
    Ok(serde_json::json!({ "piezas": piezas }))
}

fn menu_id(id: &str) -> Result<String> {
    let id = id.trim();
    if id.is_empty() || id.chars().count() > 80 || id.chars().any(|c| c.is_control()) {
        return Err(Error("Esa pieza del menú no sirve.".into()));
    }
    Ok(id.to_string())
}

fn menu_leer(conn: &Connection) -> Result<serde_json::Map<String, serde_json::Value>> {
    let crudo: String = conn
        .query_row("SELECT valor FROM ajustes WHERE clave = ?1", [MENU_CLAVE], |f| f.get(0))
        .unwrap_or_else(|_| "{}".into());
    let valor: serde_json::Value = serde_json::from_str(&crudo).unwrap_or_else(|_| serde_json::json!({}));
    Ok(valor.as_object().cloned().unwrap_or_default())
}

fn menu_guardar(conn: &Connection, piezas: &serde_json::Map<String, serde_json::Value>) -> Result<()> {
    let texto = serde_json::to_string(piezas).unwrap_or_else(|_| "{}".into());
    conn.execute(
        "INSERT INTO ajustes (clave, valor) VALUES (?1, ?2)
         ON CONFLICT(clave) DO UPDATE SET valor = excluded.valor",
        (MENU_CLAVE, texto),
    )?;
    Ok(())
}

pub fn avanzar_mision(ruta: &Path, id: i64, valor: i64) -> Result<misiones::Mision> {
    let conn = conectar(ruta)?;
    misiones::progreso(&conn, id, valor)
}

pub fn dia(ruta: &Path) -> Result<Dia> {
    let conn = conectar(ruta)?;
    let fecha = fecha_local();
    let nota = nota_de(&conn, &fecha)?;
    let agenda = rutinas::agenda(&conn, &fecha).unwrap_or_default();
    let partes = vista::lineas_hoy(&conn)?;
    Ok(Dia { titulo: titulo_de_fecha(&fecha), fecha, nota, agenda, partes })
}

pub fn anotar_dia(ruta: &Path, nota: &str) -> Result<Dia> {
    let nota = nota.trim();
    if nota.chars().count() > 2_000 {
        return Err(Error("La nota del día es demasiado larga.".into()));
    }
    let conn = conectar(ruta)?;
    let fecha = fecha_local();
    conn.execute(
        "INSERT INTO jornadas (fecha, nota, actualizada_en) VALUES (?1, ?2, ?3)
         ON CONFLICT(fecha) DO UPDATE SET nota = excluded.nota, actualizada_en = excluded.actualizada_en",
        (fecha, nota, ahora_ms()),
    )?;
    dia(ruta)
}

pub fn listar(ruta: &Path, consulta: &str) -> Result<Vec<Ficha>> {
    let conn = conectar(ruta)?;
    let piezas = if consulta.trim().is_empty() {
        let mut stmt = conn.prepare(
            "SELECT id, titulo, nivel, fuente, contenido FROM corpus WHERE estado != 'retirada' ORDER BY id DESC LIMIT 20",
        )?;
        let filas = stmt.query_map([], |fila| {
            Ok(Ficha {
                id: fila.get(0)?,
                titulo: fila.get(1)?,
                nivel: fila.get(2)?,
                fuente: fila.get(3)?,
                extracto: extracto(&fila.get::<_, String>(4)?),
            })
        })?;
        filas.collect::<std::result::Result<Vec<_>, _>>()?
    } else {
        corpus::buscar(&conn, consulta, 20)?
            .into_iter()
            .map(|p| Ficha {
                id: p.id,
                titulo: p.titulo,
                nivel: p.nivel,
                fuente: p.fuente,
                extracto: extracto(&p.contenido),
            })
            .collect()
    };
    Ok(piezas)
}

pub fn fijar_trato(ruta: &Path, trato: &str) -> Result<String> {
    let trato = normalizar_trato(trato)?;
    let conn = conectar(ruta)?;
    let n = conn.execute(
        "UPDATE cuentas SET trato = ?1 WHERE rol = ?2",
        (trato.as_str(), ROL_CREADOR),
    )?;
    if n == 0 {
        return Err(Error("El espacio no tiene creador.".into()));
    }
    Ok(trato)
}

pub fn contar_cuentas(ruta: &Path) -> Result<i64> {
    let conn = conectar(ruta)?;
    Ok(conn.query_row("SELECT COUNT(*) FROM cuentas", [], |fila| fila.get(0))?)
}

pub(crate) fn conectar(ruta: &Path) -> Result<Connection> {
    claves::cargar(ruta);
    if let Some(dir) = ruta.parent() {
        if !dir.as_os_str().is_empty() {
            std::fs::create_dir_all(dir)
                .map_err(|e| Error(format!("No pude crear {}: {e}", dir.display())))?;
        }
    }
    let conn = Connection::open(ruta)?;
    conn.execute_batch(
        "PRAGMA foreign_keys = ON;
         CREATE TABLE IF NOT EXISTS cuentas (
           id INTEGER PRIMARY KEY,
           nombre TEXT NOT NULL,
           rol TEXT NOT NULL,
           trato TEXT
         );
         CREATE TABLE IF NOT EXISTS conversaciones (
           id INTEGER PRIMARY KEY,
           titulo TEXT,
           creada_en INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS mensajes (
           id INTEGER PRIMARY KEY,
           conversacion_id INTEGER NOT NULL REFERENCES conversaciones(id),
           rol TEXT NOT NULL,
           texto TEXT NOT NULL,
           creado_en INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS ajustes (
           clave TEXT PRIMARY KEY,
           valor TEXT NOT NULL
         );
         CREATE TABLE IF NOT EXISTS jornadas (
           fecha TEXT PRIMARY KEY,
           nota TEXT NOT NULL,
           actualizada_en INTEGER NOT NULL
         );",
    )?;
    asegurar_trato(&conn)?;
    asegurar_creador(&conn)?;
    asegurar_conversacion(&conn)?;
    corpus::asegurar(&conn)?;
    entidades::asegurar(&conn)?;
    memoria::asegurar(&conn)?;
    misiones::asegurar(&conn)?;
    liga::asegurar(&conn)?;
    rutinas::asegurar(&conn)?;
    mcp_ajeno::asegurar(&conn)?;
    organos::asegurar(&conn)?;
    aire::asegurar(&conn)?;
    infra::asegurar(&conn)?;
    criba_red::asegurar(&conn)?;
    televisor::asegurar(&conn)?;
    profundidad::sembrar(&conn)?;
    Ok(conn)
}

fn asegurar_trato(conn: &Connection) -> Result<()> {
    let mut info = conn.prepare("PRAGMA table_info(cuentas)")?;
    let columnas = info.query_map([], |fila| fila.get::<_, String>(1))?;
    let mut tiene = false;
    for columna in columnas {
        if columna? == "trato" {
            tiene = true;
            break;
        }
    }
    if !tiene {
        conn.execute("ALTER TABLE cuentas ADD COLUMN trato TEXT", [])?;
    }
    Ok(())
}

fn asegurar_creador(conn: &Connection) -> Result<()> {
    conn.execute(
        "INSERT INTO cuentas (nombre, rol, trato)
         SELECT ?1, ?2, ?3
         WHERE NOT EXISTS (SELECT 1 FROM cuentas WHERE rol = ?2)",
        (NOMBRE_CREADOR, ROL_CREADOR, TRATO_INICIAL),
    )?;
    conn.execute(
        "UPDATE cuentas SET trato = ?1 WHERE rol = ?2 AND (trato IS NULL OR trim(trato) = '')",
        (TRATO_INICIAL, ROL_CREADOR),
    )?;
    Ok(())
}

fn asegurar_conversacion(conn: &Connection) -> Result<()> {
    if !tiene_columna(conn, "conversaciones", "con")? {
        conn.execute("ALTER TABLE conversaciones ADD COLUMN con TEXT", [])?;
    }
    conn.execute(
        "UPDATE conversaciones SET con = 'mastropiero' WHERE con IS NULL OR trim(con) = ''",
        [],
    )?;
    conn.execute(
        "INSERT INTO conversaciones (titulo, creada_en, con)
         SELECT 'Mastropiero', ?1, 'mastropiero'
         WHERE NOT EXISTS (SELECT 1 FROM conversaciones)",
        [ahora_ms()],
    )?;
    conn.execute(
        "INSERT INTO conversaciones (titulo, creada_en, con)
         SELECT 'Conexiones', ?1, 'conexiones'
         WHERE NOT EXISTS (SELECT 1 FROM conversaciones WHERE con = 'conexiones')",
        [ahora_ms()],
    )?;
    Ok(())
}

fn creador_de(conn: &Connection) -> Result<(String, String, String)> {
    conn.query_row(
        "SELECT nombre, rol, COALESCE(NULLIF(trim(trato), ''), ?2) FROM cuentas WHERE rol = ?1 ORDER BY id LIMIT 1",
        (ROL_CREADOR, TRATO_INICIAL),
        |fila| Ok((fila.get(0)?, fila.get(1)?, fila.get(2)?)),
    )
    .optional()?
    .ok_or_else(|| Error("El espacio no tiene creador.".into()))
}

fn normalizar_trato(trato: &str) -> Result<String> {
    let trato = trato.split_whitespace().collect::<Vec<_>>().join(" ");
    if trato.is_empty() {
        return Err(Error("El trato está vacío.".into()));
    }
    if trato.chars().count() > 80 {
        return Err(Error("El trato tiene que ser una frase corta.".into()));
    }
    Ok(trato)
}

fn nota_de(conn: &Connection, fecha: &str) -> Result<String> {
    if tiene_columna(conn, "jornadas", "resumen")? {
        let fila = conn
            .query_row(
                "SELECT nota, COALESCE(resumen, '') FROM jornadas WHERE fecha = ?1",
                [fecha],
                |fila| Ok((fila.get::<_, String>(0)?, fila.get::<_, String>(1)?)),
            )
            .optional()?;
        return Ok(match fila {
            Some((nota, resumen)) if nota.trim().is_empty() => resumen,
            Some((nota, _)) => nota,
            None => String::new(),
        });
    }
    Ok(conn
        .query_row(
            "SELECT nota FROM jornadas WHERE fecha = ?1",
            [fecha],
            |fila| fila.get(0),
        )
        .optional()?
        .unwrap_or_default())
}

pub(crate) fn tiene_columna(conn: &Connection, tabla: &str, columna: &str) -> Result<bool> {
    let mut info = conn.prepare(&format!("PRAGMA table_info(\"{tabla}\")"))?;
    let columnas = info.query_map([], |fila| fila.get::<_, String>(1))?;
    for existente in columnas {
        if existente? == columna {
            return Ok(true);
        }
    }
    Ok(false)
}

fn conversacion_de(conn: &Connection) -> Result<i64> {
    conversacion_por(conn, "mastropiero")
}

fn conversacion_por(conn: &Connection, con: &str) -> Result<i64> {
    if tiene_columna(conn, "conversaciones", "con")? {
        if let Some(id) = conn
            .query_row(
                "SELECT id FROM conversaciones WHERE con = ?1 ORDER BY id DESC LIMIT 1",
                [con],
                |fila| fila.get(0),
            )
            .optional()?
        {
            return Ok(id);
        }
    }
    if con != "mastropiero" {
        return Err(Error("Esa conversación no existe.".into()));
    }
    conn.query_row(
        "SELECT id FROM conversaciones ORDER BY id LIMIT 1",
        [],
        |fila| fila.get(0),
    )
    .map_err(Error::from)
}

fn dialogar(
    conn: &Connection,
    clave: &str,
    trato: &str,
    hora: &str,
    archivo: &str,
    turnos: &[(String, String)],
) -> Result<String> {
    let mut mensajes = vec![serde_json::json!({
        "role": "system",
        "content": nan::sistema(trato, hora, archivo),
    })];
    for (rol, texto) in turnos {
        let role = if rol == "operador" { "user" } else { "assistant" };
        mensajes.push(serde_json::json!({ "role": role, "content": texto }));
    }
    let herramientas = herramientas::esquema();
    for _ in 0..10 {
        let paso = nan::paso(&nan::base(), clave, &mensajes, &herramientas)?;
        if paso.llamadas.is_empty() {
            return Ok(paso.texto);
        }
        let mut asistente = paso.mensaje;
        if asistente.get("role").is_none() {
            asistente["role"] = serde_json::json!("assistant");
        }
        mensajes.push(asistente);
        for llamada in paso.llamadas {
            let resultado = match herramientas::ejecutar(conn, &llamada.nombre, &llamada.argumentos) {
                Ok(valor) => valor.to_string(),
                Err(error) => serde_json::json!({ "error": error.0 }).to_string(),
            };
            mensajes.push(serde_json::json!({
                "role": "tool",
                "tool_call_id": llamada.id,
                "content": resultado,
            }));
        }
    }
    Err(Error("Corté acá: fueron demasiadas vueltas de herramientas.".into()))
}

pub(crate) fn clave_nan(conn: &Connection) -> Result<Option<String>> {
    Ok(claves::nan_clave(conn))
}

fn turnos_para_modelo(conn: &Connection, conversacion: i64) -> Result<Vec<(String, String)>> {
    let mut stmt = conn.prepare(
        "SELECT rol, texto FROM mensajes WHERE conversacion_id = ?1 ORDER BY id DESC LIMIT 16",
    )?;
    let filas = stmt.query_map([conversacion], |fila| {
        Ok((fila.get::<_, String>(0)?, fila.get(1)?))
    })?;
    let mut turnos = Vec::new();
    for fila in filas {
        turnos.push(fila?);
    }
    turnos.reverse();
    Ok(turnos)
}

pub(crate) fn fecha_local() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

pub(crate) fn zona_de(conn: &Connection) -> String {
    if let Ok(zona) = std::env::var("MASTRO_ZONA") {
        let zona = zona.trim();
        if !zona.is_empty() {
            return zona.to_string();
        }
    }
    let guardada: String = conn
        .query_row("SELECT valor FROM ajustes WHERE clave = 'zona'", [], |fila| fila.get(0))
        .unwrap_or_default();
    if guardada.trim().is_empty() {
        "Europe/Madrid".into()
    } else {
        guardada.trim().to_string()
    }
}

pub(crate) fn fecha_de_zona(conn: &Connection) -> String {
    let utc = chrono::Utc::now();
    let offset = offset_de(&zona_de(conn), utc);
    utc.with_timezone(&offset).format("%Y-%m-%d").to_string()
}

pub(crate) fn semana_de_zona(conn: &Connection) -> String {
    let fecha = fecha_de_zona(conn);
    let dia = chrono::NaiveDate::parse_from_str(&fecha, "%Y-%m-%d").unwrap_or_else(|_| Local::now().date_naive());
    let iso = dia.iso_week();
    format!("{}-W{:02}", iso.year(), iso.week())
}

fn offset_de(zona: &str, utc: chrono::DateTime<chrono::Utc>) -> chrono::FixedOffset {
    let nombre = zona.trim();
    if let Some(horas) = nombre.strip_prefix("UTC+").or_else(|| nombre.strip_prefix('+')) {
        if let Ok(h) = horas.parse::<i32>() {
            return chrono::FixedOffset::east_opt(h * 3600).unwrap_or_else(|| chrono::FixedOffset::east_opt(3600).unwrap());
        }
    }
    if nombre == "UTC" || nombre == "Z" {
        return chrono::FixedOffset::east_opt(0).unwrap();
    }
    offset_madrid(utc)
}

fn offset_madrid(utc: chrono::DateTime<chrono::Utc>) -> chrono::FixedOffset {
    let anio = utc.year();
    let inicio = ultimo_domingo(anio, 3).and_hms_opt(1, 0, 0).unwrap().and_utc();
    let fin = ultimo_domingo(anio, 10).and_hms_opt(1, 0, 0).unwrap().and_utc();
    let segundos = if utc >= inicio && utc < fin { 2 * 3600 } else { 3600 };
    chrono::FixedOffset::east_opt(segundos).unwrap()
}

fn ultimo_domingo(anio: i32, mes: u32) -> chrono::NaiveDate {
    let mut dia = chrono::NaiveDate::from_ymd_opt(anio, mes, 31).unwrap();
    while dia.weekday() != chrono::Weekday::Sun {
        dia = dia.pred_opt().unwrap();
    }
    dia
}

pub(crate) fn titulo_de_fecha(fecha: &str) -> String {
    let hoy = Local::now().date_naive();
    let dias = [
        "lunes",
        "martes",
        "miércoles",
        "jueves",
        "viernes",
        "sábado",
        "domingo",
    ];
    let meses = [
        "enero",
        "febrero",
        "marzo",
        "abril",
        "mayo",
        "junio",
        "julio",
        "agosto",
        "septiembre",
        "octubre",
        "noviembre",
        "diciembre",
    ];
    let dia = dias[hoy.weekday().num_days_from_monday() as usize];
    let mes = meses[hoy.month0() as usize];
    if fecha == hoy.format("%Y-%m-%d").to_string() {
        format!("{dia} {} de {mes}", hoy.day())
    } else {
        fecha.to_string()
    }
}

fn extracto(texto: &str) -> String {
    texto.chars().take(160).collect()
}

fn respuesta_de(trato: &str, creado_en: i64, citas: &[Pieza]) -> String {
    let hora = hora_de(creado_en);
    let mut texto = format!("Anotado, {trato}. Quedó en el archivo a las {hora}.");
    if citas.is_empty() {
        texto.push_str(" Todavía no hay modelo: guardé el turno y nada más.");
        return texto;
    }
    texto.push_str("\n\n");
    texto.push_str(&corpus::citar(citas));
    texto.push_str("Todavía no hay modelo: esto sale del archivo.");
    texto
}

fn hora_de(ms: i64) -> String {
    let secs = ms.div_euclid(1000);
    let fecha = DateTime::from_timestamp(secs, 0).unwrap_or_else(|| DateTime::UNIX_EPOCH);
    Local
        .from_utc_datetime(&fecha.naive_utc())
        .format("%H:%M")
        .to_string()
}

pub(crate) fn ahora_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temporal() -> PathBuf {
        use std::sync::atomic::{AtomicU64, Ordering};
        static N: AtomicU64 = AtomicU64::new(0);
        let n = N.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("deprocast-test-{}-{n}.sqlite3", std::process::id()))
    }

    #[test]
    fn el_creador_nace_una_sola_vez_y_el_turno_queda_en_orden() {
        let ruta = temporal();
        let primero = abrir(&ruta).unwrap();
        let segundo = abrir(&ruta).unwrap();
        assert_eq!(primero.creador, NOMBRE_CREADOR);
        assert_eq!(primero.rol, ROL_CREADOR);
        assert_eq!(primero.trato, TRATO_INICIAL);
        assert_eq!(primero.conversacion, segundo.conversacion);
        assert_eq!(contar_cuentas(&ruta).unwrap(), 1);

        assert!(historial(&ruta).unwrap().is_empty());
        let turno = decir(&ruta, "  Hoy empiezo el exoesqueleto.  ").unwrap();
        assert_eq!(turno.len(), 2);
        assert_eq!(turno[0].rol, "operador");
        assert_eq!(turno[0].texto, "Hoy empiezo el exoesqueleto.");
        assert_eq!(turno[1].rol, "mastropiero");
        assert!(turno[1].texto.contains("Anotado, Lautaro."));
        assert!(turno[1].texto.contains("Todavía no hay modelo"));

        let otra = abrir(&ruta).unwrap();
        let mensajes = historial(&ruta).unwrap();
        assert_eq!(otra.conversacion, primero.conversacion);
        assert_eq!(contar_cuentas(&ruta).unwrap(), 1);
        assert_eq!(mensajes.len(), 2);
        assert_eq!(mensajes[0].id, turno[0].id);
        assert_eq!(mensajes[1].id, turno[1].id);
        assert!(mensajes[0].id < mensajes[1].id);
        assert_eq!(mensajes[0].texto, "Hoy empiezo el exoesqueleto.");
        assert_eq!(mensajes[1].texto, turno[1].texto);

        let _ = std::fs::remove_file(&ruta);
    }

    #[test]
    fn la_mesa_reune_el_dia_y_la_carta_avanza() {
        let ruta = temporal();
        abrir(&ruta).unwrap();
        fijar_mision(&ruta, "principal", "Terminar la cara").unwrap();
        let primaria = fijar_mision(&ruta, "primaria", "Escribir el comando").unwrap();
        let ficha = forjar(&ruta, "buscador").unwrap();
        publicar_tarea(&ruta, "buscador", "citar el archivo", None).unwrap();
        {
            let conn = conectar(&ruta).unwrap();
            misiones::side_con_disparador(&conn, "Llamar a casa", "ensayo").unwrap();
            territorio::evento(&conn, &fecha_local(), "Ensayo de la casa", "18:00", 90, false, "", "").unwrap();
            vitalidad::registro(&conn, &fecha_local(), "sueno", "7").unwrap();
        }
        let tablero = mesa(&ruta).unwrap();
        assert_eq!(tablero["trato"], "Lautaro");
        assert_eq!(tablero["principal"]["titulo"], "Terminar la cara");
        assert_eq!(tablero["primarias"][0]["titulo"], "Escribir el comando");
        assert_eq!(tablero["fichas"][0]["id"], ficha.id);
        assert_eq!(tablero["fichas"][0]["sigla"], "BUS");
        assert_eq!(tablero["fichas"][0]["estado"], "prueba");
        assert_eq!(tablero["tareas"][0]["estado"], "pendiente");
        assert!(tablero["bloques"]
            .as_array()
            .unwrap()
            .iter()
            .any(|b| b["titulo"] == "Ensayo de la casa" && b["inicio"] == 1080));
        assert!(tablero["disparadas"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["titulo"] == "Llamar a casa"));
        assert!(tablero["dominios"].as_array().unwrap().iter().any(|d| d == "Vitalidad"));
        let avanzada = avanzar_mision(&ruta, primaria.id, 25).unwrap();
        assert_eq!(avanzada.progreso, 25);
        assert!(avanzar_mision(&ruta, primaria.id, 140).is_err());
        let piezas = menu_tocar(&ruta, "archivo").unwrap();
        assert_eq!(piezas["piezas"]["archivo"]["clics"], 1);
        let piezas = menu_tocar(&ruta, "archivo").unwrap();
        assert_eq!(piezas["piezas"]["archivo"]["clics"], 2);
        let carpeta = std::env::temp_dir();
        let piezas = menu_vincular(&ruta, "archivo", carpeta.to_str().unwrap()).unwrap();
        assert_eq!(piezas["piezas"]["archivo"]["tipo"], "carpeta");
        assert_eq!(piezas["piezas"]["archivo"]["clics"], 2);
        assert!(menu_vincular(&ruta, "archivo", "/no/existe/deprocast-menu").is_err());
        let _ = std::fs::remove_file(&ruta);
    }

    #[test]
    fn el_archivo_se_cita_sin_modelo() {
        let ruta = temporal();
        abrir(&ruta).unwrap();
        let pieza = ingerir(
            &ruta,
            "El exoesqueleto",
            "El exoesqueleto cognitivo guarda la memoria del portador.",
            "propia",
        )
        .unwrap();
        let encontradas = buscar(&ruta, "memoria del exoesqueleto").unwrap();
        assert_eq!(encontradas[0].id, pieza.id);
        let turno = decir(&ruta, "contame de la memoria del exoesqueleto").unwrap();
        assert!(turno[1].texto.contains(&format!("[#{}]", pieza.id)));
        assert!(turno[1].texto.contains("Todavía no hay modelo"));
        let _ = std::fs::remove_file(&ruta);
    }

    #[test]
    fn un_espacio_viejo_pasa_a_lautaro() {
        let ruta = temporal();
        let conn = Connection::open(&ruta).unwrap();
        conn.execute_batch(
            "CREATE TABLE cuentas (
               id INTEGER PRIMARY KEY,
               nombre TEXT NOT NULL,
               rol TEXT NOT NULL
             );
             INSERT INTO cuentas (nombre, rol) VALUES ('Lautaro Joaquin Sarni Santos Estiben Riveron', 'creador');",
        )
        .unwrap();
        drop(conn);
        let estado = abrir(&ruta).unwrap();
        assert_eq!(estado.trato, "Lautaro");
        let turno = decir(&ruta, "hola").unwrap();
        assert!(turno[1].texto.starts_with("Anotado, Lautaro."));
        let _ = std::fs::remove_file(&ruta);
    }

    #[test]
    fn el_trato_se_puede_cambiar() {
        let ruta = temporal();
        abrir(&ruta).unwrap();
        assert_eq!(fijar_trato(&ruta, "  señor  ").unwrap(), "señor");
        let turno = decir(&ruta, "una nota").unwrap();
        assert!(turno[1].texto.starts_with("Anotado, señor."));
        assert!(fijar_trato(&ruta, "   ").is_err());
        assert_eq!(abrir(&ruta).unwrap().trato, "señor");
        assert_eq!(fijar_trato(&ruta, "Lautaro").unwrap(), "Lautaro");
        let visto = perfil(&ruta).unwrap();
        assert_eq!(visto.nombre, NOMBRE_CREADOR);
        assert_eq!(visto.nan, claves::leer("NAN_API_KEY").is_some());
        assert!(fijar_nan(&ruta, "corta").is_err());
        fijar_nan(&ruta, "nan-clave-de-prueba").unwrap();
        let vinculado = perfil(&ruta).unwrap();
        assert!(vinculado.nan);
        assert_eq!(vinculado.nombre, NOMBRE_CREADOR);
        let volcado = serde_json::to_string(&vinculado).unwrap();
        assert!(!volcado.contains("nan-clave-de-prueba"));
        olvidar_nan(&ruta).unwrap();
        assert_eq!(perfil(&ruta).unwrap().nan, claves::leer("NAN_API_KEY").is_some());
        let hoy = dia(&ruta).unwrap();
        assert!(hoy.titulo.contains("de "));
        assert!(hoy.nota.is_empty());
        assert_eq!(anotar_dia(&ruta, " oficina ").unwrap().nota, "oficina");
        let _ = std::fs::remove_file(&ruta);
    }

    #[test]
    fn un_markdown_entra_por_seccion_y_no_se_duplica() {
        let ruta = temporal();
        abrir(&ruta).unwrap();
        let dir = std::env::temp_dir().join(format!("deprocast-md-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let archivo = dir.join("ejemplo.md");
        std::fs::write(
            &archivo,
            "# Materia\nEl corpus guarda la materia.\n\n# Cita\nEl quinoto solo aparece en esta sección.\n",
        )
        .unwrap();
        let piezas = cargar_archivo(&ruta, &archivo).unwrap();
        assert_eq!(piezas.len(), 2);
        assert_eq!(piezas[0].titulo, "ejemplo · Materia");
        assert_eq!(piezas[1].titulo, "ejemplo · Cita");
        let halladas = buscar(&ruta, "quinoto").unwrap();
        assert_eq!(halladas.len(), 1);
        assert_eq!(halladas[0].id, piezas[1].id);
        let cita = corpus::citar(&halladas);
        assert!(cita.contains(&format!("[#{}]", halladas[0].id)));
        assert!(cita.contains("ejemplo · Cita"));
        let otra = cargar_archivo(&ruta, &archivo).unwrap();
        assert_eq!(otra[0].id, piezas[0].id);
        assert_eq!(otra[1].id, piezas[1].id);
        assert_eq!(listar(&ruta, "").unwrap().len(), 2);
        let suelto = dir.join("nota.txt");
        std::fs::write(&suelto, "Una nota sin secciones.\n").unwrap();
        let una = cargar_archivo(&ruta, &suelto).unwrap();
        assert_eq!(una.len(), 1);
        assert_eq!(una[0].titulo, "nota");
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_file(&ruta);
    }

    #[test]
    fn una_base_vieja_recibe_las_columnas_del_corpus() {
        let ruta = temporal();
        let conn = Connection::open(&ruta).unwrap();
        conn.execute_batch(
            "CREATE TABLE corpus (
               id INTEGER PRIMARY KEY AUTOINCREMENT,
               fuente TEXT NOT NULL,
               nivel TEXT NOT NULL DEFAULT 'propia',
               tipo TEXT NOT NULL DEFAULT 'materia',
               titulo TEXT NOT NULL,
               contenido TEXT NOT NULL,
               estado TEXT NOT NULL DEFAULT 'crudo',
               creado_en INTEGER NOT NULL
             );",
        )
        .unwrap();
        drop(conn);
        abrir(&ruta).unwrap();
        let conn = Connection::open(&ruta).unwrap();
        let mut info = conn.prepare("PRAGMA table_info(corpus)").unwrap();
        let columnas: Vec<String> = info
            .query_map([], |fila| fila.get(1))
            .unwrap()
            .map(|c| c.unwrap())
            .collect();
        for falta in [
            "url",
            "autor",
            "fecha",
            "etiquetas",
            "entidades",
            "datos",
            "meta",
            "origen_id",
            "carga_id",
        ] {
            assert!(columnas.iter().any(|c| c == falta), "{falta}");
        }
        let _ = std::fs::remove_file(&ruta);
    }

    #[test]
    fn entidades_memoria_y_una_sola_principal() {
        let ruta = temporal();
        abrir(&ruta).unwrap();
        let ana = alta_entidad(&ruta, "persona", "Ana").unwrap();
        let otra = alta_entidad(&ruta, "persona", "ana").unwrap();
        assert_eq!(ana.id, otra.id);
        let pieza = ingerir(&ruta, "Nota de Ana", "Ana aparece en esta nota.", "propia").unwrap();
        let vinculada = vincular_entidad(&ruta, ana.id, pieza.id).unwrap();
        assert_eq!(vinculada.piezas, 1);
        let renombrada = renombrar_entidad(&ruta, ana.id, "Ana López").unwrap();
        assert!(renombrada.alias.iter().any(|a| a == "Ana"));
        let recuerdo = recordar(&ruta, "Toma cafe de la manana", "hecho").unwrap();
        let repetido = recordar(&ruta, "toma cafe de la manana", "preferencia").unwrap();
        assert_eq!(recuerdo.id, repetido.id);
        let corregido = corregir_recuerdo(&ruta, recuerdo.id, "Toma te de la manana").unwrap();
        assert_eq!(corregido.reemplaza, Some(recuerdo.id));
        assert_eq!(listar_memoria(&ruta).unwrap().len(), 1);
        fijar_mision(&ruta, "principal", "Construir el exoesqueleto").unwrap();
        let nueva = fijar_mision(&ruta, "principal", "Sostener el dia").unwrap();
        let abiertas = listar_misiones(&ruta).unwrap();
        let principales: Vec<_> = abiertas.iter().filter(|m| m.nivel == "principal").collect();
        assert_eq!(principales.len(), 1);
        assert_eq!(principales[0].id, nueva.id);
        let side = fijar_mision(&ruta, "terciaria", "Llamar a Ana").unwrap();
        assert_eq!(fijar_mision(&ruta, "terciaria", "Llamar a Ana").unwrap().id, side.id);
        let primaria = fijar_mision(&ruta, "primaria", "El corpus").unwrap();
        assert!(primaria.semana.as_deref().unwrap_or("").contains("-W"));
        assert!(forjar(&ruta, "omnivoro").is_err());
        let buscador = forjar(&ruta, "buscador").unwrap();
        assert_eq!(buscador.id, "BUS-0001");
        assert_eq!(buscador.estado, "prueba");
        ingerir(&ruta, "Quinoto", "El quinoto está en el archivo.", "propia").unwrap();
        publicar_tarea(&ruta, "buscador", "quinoto", Some("corpus")).unwrap();
        publicar_tarea(&ruta, "buscador", "quinoto", Some("corpus")).unwrap();
        publicar_tarea(&ruta, "buscador", "quinoto", Some("corpus")).unwrap();
        tick_liga(&ruta).unwrap();
        tick_liga(&ruta).unwrap();
        let vivo = roster(&ruta).unwrap().into_iter().find(|f| f.id == "BUS-0001").unwrap();
        assert_eq!(vivo.estado, "activo");
        let hechas = tareas_liga(&ruta).unwrap().iter().filter(|t| t.estado == "hecha").count();
        assert_eq!(hechas, 3);
        let _ = std::fs::remove_file(&ruta);
    }

    #[test]
    fn una_herramienta_busca_y_forja() {
        let ruta = temporal();
        abrir(&ruta).unwrap();
        ingerir(&ruta, "Quinoto", "El quinoto está en el archivo.", "propia").unwrap();
        let conn = Connection::open(&ruta).unwrap();
        let halladas = herramientas::ejecutar(&conn, "buscar_corpus", &serde_json::json!({"consulta": "quinoto"})).unwrap();
        assert_eq!(halladas["piezas"][0]["titulo"], "Quinoto");
        let ficha = herramientas::ejecutar(&conn, "forjar", &serde_json::json!({"clase": "buscador"})).unwrap();
        assert_eq!(ficha["id"], "BUS-0001");
        assert!(herramientas::ejecutar(&conn, "forjar", &serde_json::json!({"clase": "omnivoro"})).is_err());
        drop(conn);
        let _ = std::fs::remove_file(&ruta);
    }

    #[test]
    fn el_calendario_y_el_saludo_corren_sin_modelo() {
        let ruta = temporal();
        abrir(&ruta).unwrap();
        let ics = "BEGIN:VCALENDAR\nBEGIN:VEVENT\nDTSTART;VALUE=DATE:20261123\nSUMMARY:Feriado\nEND:VEVENT\nBEGIN:VEVENT\nDTSTART:20261123T150000\nSUMMARY:Ensayo\nLOCATION:Sala\nEND:VEVENT\nBEGIN:VEVENT\nDTSTART:20261116T100000\nRRULE:FREQ=WEEKLY;BYDAY=MO\nSUMMARY:Clase\nEND:VEVENT\nEND:VCALENDAR\n";
        guardar_calendario(&ruta, ics).unwrap();
        let hoy = dia(&ruta).unwrap();
        if hoy.fecha == "2026-11-23" {
            assert!(hoy.agenda.iter().any(|e| e.contains("Feriado")));
            assert!(hoy.agenda.iter().any(|e| e.contains("Ensayo") && e.contains("Sala")));
            assert!(hoy.agenda.iter().any(|e| e.contains("Clase")));
        }
        recordar(&ruta, "Terminar el corpus", "meta").unwrap();
        let lunes = chrono::Local.with_ymd_and_hms(2026, 11, 23, 9, 0, 0).single().unwrap();
        let mensajes = rutinas_en(&ruta, lunes.timestamp_millis()).unwrap();
        assert!(mensajes.iter().any(|m| m.contains("Terminar el corpus")));
        assert!(mensajes.iter().any(|m| m.starts_with("Buen")));
        assert!(rutinas_en(&ruta, lunes.timestamp_millis()).unwrap().is_empty());
        let _ = std::fs::remove_file(&ruta);
    }

    #[test]
    fn un_mensaje_vacio_no_se_guarda() {
        let ruta = temporal();
        abrir(&ruta).unwrap();
        assert!(decir(&ruta, "   ").is_err());
        assert!(historial(&ruta).unwrap().is_empty());
        let _ = std::fs::remove_file(&ruta);
    }

    #[test]
    fn una_exportacion_chica_entra_sin_mostrar_secretos() {
        let ruta = temporal();
        abrir(&ruta).unwrap();
        fijar_nan(&ruta, "nan-clave-local").unwrap();
        let hoy = fecha_local();
        let secreto = "secreto-de-prueba-whatsapp";
        let credencial = "credencial-super-secreta";
        let cuerpo = [
            r#"{"format":"deprocast-estado","version":1,"app":{"version":"1.0.0","commit":null},"exported_at":"2026-11-23T00:00:00.000Z","include_files":false,"files":0,"bytes_files":0,"#.to_string(),
            r#""purpose":"prueba","#.to_string(),
            r#""counts":{},"#.to_string(),
            r#""tables":{"#.to_string(),
            r#""ajustes":{"columns":["clave","valor"],"rows":["#.to_string(),
            format!(r#"["whatsapp_token","{secreto}"]]}},"#),
            r#""brujulas":{"columns":["id","texto","dato"],"rows":["#.to_string(),
            r#"[1,"una brujula",{"$b64":"SGk="}]]},"#.to_string(),
            r#""conversaciones":{"columns":["id","con","titulo","creada_en"],"rows":["#.to_string(),
            r#"[1,"otro","Otra",1],"#.to_string(),
            r#"[2,"mastropiero","Mastropiero",2]]},"#.to_string(),
            r#""corpus":{"columns":["id","fuente","titulo","contenido","estado","nivel","tipo","creado_en"],"rows":["#.to_string(),
            r#"[7,"operador","Visible","el quinoto del archivo","disponible","propia","materia",1],"#.to_string(),
            r#"[8,"operador","Oculta","pieza retirada invisible","retirada","investigacion","materia",2]]},"#.to_string(),
            r#""cuentas":{"columns":["id","red","nombre","credencial"],"rows":["#.to_string(),
            format!(r#"[4,"whatsapp","linea","{credencial}"]]}},"#),
            r#""jornadas":{"columns":["fecha","estado","resumen","actualizada_en"],"rows":["#.to_string(),
            format!(r#"["{hoy}","cerrada","oficina de la mañana",1]]}},"#),
            r#""mensajes":{"columns":["id","conversacion_id","rol","texto","en"],"rows":["#.to_string(),
            r#"[1,1,"operador","mensaje de otra conversacion",10],"#.to_string(),
            r#"[2,2,"operador","el turno de mastropiero",20]]}"#.to_string(),
            "}".to_string(),
        ]
        .join("\n");
        let archivo = std::env::temp_dir().join(format!("deprocast-estado-{}.json", std::process::id()));
        std::fs::write(&archivo, cuerpo).unwrap();
        let avance = std::env::temp_dir().join(format!("deprocast-avance-{}.json", std::process::id()));
        let informe = importar(&ruta, &archivo, false, Some(&avance)).unwrap();
        assert!(informe.tablas >= 6);
        assert!(informe.filas >= 8);
        assert!(informe.respaldo.is_none());
        let avance_txt = std::fs::read_to_string(&avance).unwrap();
        assert!(avance_txt.contains("\"listo\":true"));
        assert!(!avance_txt.contains(secreto));
        assert!(!avance_txt.contains(credencial));

        let conn = Connection::open(&ruta).unwrap();
        let guardado: String = conn
            .query_row(
                "SELECT valor FROM ajustes WHERE clave = 'whatsapp_token'",
                [],
                |fila| fila.get(0),
            )
            .unwrap();
        assert_eq!(guardado, secreto);
        let cred: String = conn
            .query_row("SELECT credencial FROM cuentas_red WHERE id = 4", [], |fila| fila.get(0))
            .unwrap();
        assert_eq!(cred, credencial);
        let dato: Vec<u8> = conn
            .query_row("SELECT dato FROM brujulas WHERE id = 1", [], |fila| fila.get(0))
            .unwrap();
        assert_eq!(dato, b"Hi");
        let rutinas: i64 = conn.query_row("SELECT COUNT(*) FROM rutinas", [], |fila| fila.get(0)).unwrap();
        assert!(rutinas >= 4);
        drop(conn);

        assert_eq!(contar_cuentas(&ruta).unwrap(), 1);
        assert_eq!(abrir(&ruta).unwrap().creador, NOMBRE_CREADOR);
        assert!(perfil(&ruta).unwrap().nan);
        let perfil_json = serde_json::to_string(&perfil(&ruta).unwrap()).unwrap();
        assert!(!perfil_json.contains(secreto));
        assert!(!perfil_json.contains(credencial));
        assert!(dia(&ruta).unwrap().nota.contains("oficina de la mañana"));
        let piezas = buscar(&ruta, "quinoto").unwrap();
        assert_eq!(piezas[0].id, 7);
        assert!(buscar(&ruta, "invisible").unwrap().is_empty());
        let lista = listar(&ruta, "").unwrap();
        assert_eq!(lista.len(), 1);
        assert_eq!(lista[0].fuente, "operador");
        let mensajes = historial(&ruta).unwrap();
        assert!(mensajes.iter().any(|m| m.texto.contains("el turno de mastropiero")));
        assert!(mensajes.iter().all(|m| !m.texto.contains("otra conversacion")));

        let mut visto = String::new();
        let pedir = |metodo: &str, params: serde_json::Value| {
            let pedido = serde_json::json!({"jsonrpc":"2.0","id":1,"method":metodo,"params":params});
            mcp::responder(&ruta, &pedido.to_string()).unwrap().unwrap()
        };
        assert!(mcp::responder(&ruta, r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#)
            .unwrap()
            .is_none());
        visto.push_str(&pedir("initialize", serde_json::json!({})));
        visto.push_str(&pedir("tools/list", serde_json::json!({})));
        visto.push_str(&pedir("tools/call", serde_json::json!({"name":"buscar_corpus","arguments":{"consulta":"quinoto"}})));
        visto.push_str(&pedir("tools/call", serde_json::json!({"name":"buscar_corpus","arguments":{"consulta":"invisible"}})));
        visto.push_str(&pedir("tools/call", serde_json::json!({"name":"leer_pieza","arguments":{"id":7}})));
        visto.push_str(&pedir("tools/call", serde_json::json!({"name":"ver_entidad","arguments":{"nombre":"nadie"}})));
        visto.push_str(&pedir("tools/call", serde_json::json!({"name":"listar_entidades","arguments":{}})));
        visto.push_str(&pedir("tools/call", serde_json::json!({"name":"ver_memoria","arguments":{}})));
        visto.push_str(&pedir("tools/call", serde_json::json!({"name":"ver_misiones","arguments":{}})));
        visto.push_str(&pedir("tools/call", serde_json::json!({"name":"ver_dia","arguments":{}})));
        visto.push_str(&pedir("tools/call", serde_json::json!({"name":"ver_roster","arguments":{}})));
        visto.push_str(&pedir("tools/call", serde_json::json!({"name":"ver_historial","arguments":{}})));
        assert!(visto.contains("[#7]"));
        assert!(visto.contains("oficina de la mañana"));
        assert!(visto.contains("el turno de mastropiero"));
        assert!(!visto.contains("otra conversacion"));
        assert!(!visto.contains("pieza retirada"));
        assert!(!visto.contains(secreto));
        assert!(!visto.contains(credencial));
        assert!(!visto.contains("nan-clave-local"));

        assert!(importar(&ruta, &archivo, false, None).is_err());
        let segunda = importar(&ruta, &archivo, true, None).unwrap();
        let respaldo = segunda.respaldo.expect("respaldo");
        assert!(std::path::Path::new(&respaldo).is_file());
        let _ = std::fs::remove_file(&respaldo);
        let _ = std::fs::remove_file(&avance);
        let _ = std::fs::remove_file(&archivo);
        let _ = std::fs::remove_file(&ruta);
    }

    #[test]
    fn conexiones_anota_aparte_y_no_abre_una_ip_privada() {
        let ruta = temporal();
        abrir(&ruta).unwrap();
        let cuenta = decir_en(&ruta, "cuenta gemini personal", "conexiones").unwrap();
        assert_eq!(cuenta[1].rol, "conexiones");
        assert!(cuenta[1].texto.contains("Anoté la cuenta gemini · personal"));
        let radar = decir_en(&ruta, "radar boe ayudas del puerto", "conexiones").unwrap();
        assert!(radar[1].texto.contains("Anoté el radar boe"));
        let aparato = decir_en(&ruta, "aparato notebook de casa", "conexiones").unwrap();
        assert!(aparato[1].texto.contains("Anoté el aparato"));
        assert!(decir_en(&ruta, "hola", "otro").is_err());
        let privada = decir_en(&ruta, "abrir http://127.0.0.1/secreto", "conexiones").unwrap();
        assert!(privada[1].texto.contains("privada") || privada[1].texto.contains("localhost"));
        if claves::leer("XAI_API_KEY").is_none() {
            let falta = decir_en(&ruta, "qué brazos hay", "conexiones").unwrap();
            assert!(falta[1].texto.contains("XAI_API_KEY"));
        }
        let vida = decir(&ruta, "sigo en mastropiero").unwrap();
        assert_eq!(vida[1].rol, "mastropiero");
        assert!(historial(&ruta).unwrap().iter().all(|m| !m.texto.contains("cuenta gemini")));
        let serial = doctor(&ruta).unwrap().to_string();
        assert!(serial.contains("grok"));
        assert!(serial.contains("claude"));
        assert!(serial.contains("instinct"));
        assert!(!serial.contains("ANTHROPIC"));
        let respuesta = servidor::responder(
            &ruta,
            &servidor::Pedido {
                metodo: "POST".into(),
                camino: "/v1/decir".into(),
                cuerpo: "{\"texto\":\"cuenta drive la casa\",\"con\":\"conexiones\"}".into(),
                acepta_stream: false,
                clave: String::new(),
                exige_clave: false,
            },
        );
        assert!(respuesta.cuerpo.contains("Anoté la cuenta"));
        let _ = std::fs::remove_file(&ruta);
    }

    #[test]
    fn el_aire_convive_con_el_bluetooth_y_no_emite_sin_banda() {
        let ruta = temporal();
        abrir(&ruta).unwrap();
        let dicho = |texto: &str| decir_en(&ruta, texto, "conexiones").unwrap().pop().unwrap().texto;
        assert!(dicho("radio yaesu vhf").contains("yaesu"));
        assert!(dicho("radio handy uhf").contains("handy"));
        assert!(dicho("bluetooth auriculares audio").contains("auriculares"));
        assert!(dicho("enlazar auriculares").contains("Enlacé"));
        assert!(dicho("frecuencia simplex 145.5 FM").contains("145.5"));
        assert!(dicho("escuchar handy simplex").contains("Escucho"));
        assert!(dicho("emitir yaesu simplex").contains("banda"));
        assert!(dicho("banda 2m 144 148 emision").contains("2m"));
        assert!(dicho("emitir yaesu simplex").contains("escucha"));
        assert!(dicho("cerrar handy").contains("Cerré"));
        assert!(dicho("emitir yaesu simplex").contains("Emito"));
        let movido = ejecutar_en(&ruta, "aire_mover", &serde_json::json!({"titulo": "simplex", "hz": "145.6"}));
        assert!(movido.unwrap_err().0.contains("sesión"));
        assert!(dicho("callar").contains("Callé"));
        let quieto = dicho("aire");
        assert!(quieto.contains("enlazado"));
        assert!(!quieto.contains("callado"));
        assert!(dicho("frecuencia uhf 433.92 FM").contains("433.92"));
        assert!(dicho("banda solo 400 470 escucha").contains("escucha"));
        assert!(dicho("emitir handy uhf").contains("escucha"));
        assert!(dicho("wifi 6").contains("wifi"));
        assert!(dicho("banda ism24 2400 2483 emision").contains("ism24"));
        assert!(dicho("frecuencia ism 2437 FM").contains("2.437"));
        assert!(dicho("emitir yaesu ism").contains("callar"));
        let cedio = dicho("emitir yaesu ism callar");
        assert!(cedio.contains("Callé"));
        assert!(cedio.contains("wifi"));
        assert!(dicho("aire").contains("callado"));
        let _ = std::fs::remove_file(&ruta);
    }
}

#[cfg(test)]
mod port_tests;
