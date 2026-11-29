//! Importa una exportación `deprocast-estado` v1 línea a línea.
//! Las cuentas de redes no pisan al creador. Lo que el núcleo no usa queda en tablas aparte.

use std::collections::HashSet;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

use rusqlite::{params_from_iter, Connection};
use rusqlite::types::Value as Sql;
use serde::Serialize;
use serde_json::Value;

use crate::{ahora_ms, Error, Result};

/// Tablas que el núcleo ya usa y no hay que pisar con el archivo crudo.
const PROPIAS: &[&str] = &[
    "corpus",
    "fuentes",
    "entidades",
    "corpus_entidades",
    "memoria",
    "misiones",
    "agentes",
    "proyectos",
    "lapidas",
    "tareas",
    "auditoria",
    "cronica",
    "conversaciones",
    "mensajes",
    "jornadas",
    "ajustes",
    "cuentas",
    "rutinas",
];

const VIVOS: &[&str] = &[
    "corpus",
    "fuentes",
    "entidades",
    "corpus_entidades",
    "memoria",
    "misiones",
    "agentes",
    "proyectos",
    "lapidas",
    "tareas",
    "auditoria",
    "cronica",
    "conversaciones",
    "mensajes",
    "jornadas",
    "ajustes",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Informe {
    pub tablas: i64,
    pub filas: i64,
    pub respaldo: Option<String>,
}

enum Clase {
    Vivo,
    Nuevo,
}

enum Origen {
    Col(usize),
    Fijo(Sql),
}

struct Tabla {
    destino: String,
    columnas: usize,
    campos: Vec<(String, Origen)>,
    sql: String,
    filas: i64,
}

pub fn importar(ruta: &Path, archivo: &Path, forzar: bool, avance: Option<&Path>) -> Result<Informe> {
    match correr(ruta, archivo, forzar, avance) {
        Ok(informe) => {
            anotar(avance, &serde_json::json!({
                "ok": true,
                "listo": true,
                "tablas": informe.tablas,
                "filas": informe.filas,
                "respaldo": informe.respaldo,
            }));
            Ok(informe)
        }
        Err(error) => {
            anotar(avance, &serde_json::json!({
                "ok": false,
                "listo": true,
                "error": error.0,
            }));
            Err(error)
        }
    }
}

fn correr(ruta: &Path, archivo: &Path, forzar: bool, avance: Option<&Path>) -> Result<Informe> {
    if !archivo.is_file() {
        return Err(Error(format!("No está el archivo {}.", archivo.display())));
    }
    let previas = {
        let conn = super::conectar(ruta)?;
        let n: i64 = conn.query_row("SELECT COUNT(*) FROM corpus", [], |fila| fila.get(0))?;
        let _ = conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE)");
        n
    };
    if previas > 0 && !forzar {
        return Err(Error(
            "Esta base ya tiene piezas. Confirmá con --forzar.".into(),
        ));
    }
    let respaldo = if previas > 0 {
        Some(copiar(ruta)?.display().to_string())
    } else {
        None
    };

    let conn = super::conectar(ruta)?;
    conn.execute_batch("PRAGMA foreign_keys = OFF; PRAGMA synchronous = OFF;")?;
    conn.execute_batch(
        "BEGIN;
         DROP TRIGGER IF EXISTS corpus_fts_ai;
         DROP TRIGGER IF EXISTS corpus_fts_ad;
         DROP TRIGGER IF EXISTS corpus_fts_au;",
    )?;
    let cargado = (|| cargar(&conn, archivo, avance))();
    match cargado {
        Ok((tablas, filas)) => {
            conn.execute_batch("INSERT INTO corpus_fts(corpus_fts) VALUES('rebuild'); COMMIT;")?;
            conn.execute_batch("PRAGMA foreign_keys = ON;")?;
            crate::corpus::asegurar(&conn)?;
            crate::organos::asegurar(&conn)?;
            crate::aire::asegurar(&conn)?;
            crate::profundidad::sembrar(&conn)?;
            crate::rutinas::asegurar(&conn)?;
            super::asegurar_creador(&conn)?;
            super::asegurar_conversacion(&conn)?;
            Ok(Informe { tablas, filas, respaldo })
        }
        Err(error) => {
            let _ = conn.execute_batch("ROLLBACK");
            let _ = conn.execute_batch("PRAGMA foreign_keys = ON;");
            let _ = crate::corpus::asegurar(&conn);
            Err(error)
        }
    }
}

fn cargar(conn: &Connection, archivo: &Path, avance: Option<&Path>) -> Result<(i64, i64)> {
    let file = std::fs::File::open(archivo)
        .map_err(|e| Error(format!("No pude leer {}: {e}", archivo.display())))?;
    let mut lector = BufReader::new(file);
    let mut linea = String::new();
    let mut en_tablas = false;
    let mut vio_formato = false;
    let mut cerro = false;
    let mut abierta: Option<Tabla> = None;
    let mut tablas = 0i64;
    let mut filas = 0i64;

    loop {
        linea.clear();
        let leidos = lector
            .read_line(&mut linea)
            .map_err(|e| Error(format!("No pude leer la exportación: {e}")))?;
        if leidos == 0 {
            break;
        }
        let cruda = linea.trim();
        if cruda.is_empty() {
            continue;
        }
        let sin_coma = cruda.trim_end_matches(',').trim_start_matches(',').trim();
        if sin_coma.is_empty() {
            continue;
        }
        if !en_tablas {
            if sin_coma.contains("\"format\"") {
                if !sin_coma.contains("\"format\":\"deprocast-estado\"") {
                    return Err(Error("No es una exportación de estado de Deprocast.".into()));
                }
                if !sin_coma.contains("\"version\":1,") && !sin_coma.contains("\"version\":1}") {
                    return Err(Error(
                        "La exportación es de una versión más nueva. Actualizá este Deprocast primero.".into(),
                    ));
                }
                vio_formato = true;
            }
            if sin_coma == "\"tables\":{" {
                en_tablas = true;
            }
            continue;
        }
        if sin_coma == "}" {
            cerro = true;
            break;
        }
        if let Some((nombre, cols, cerrada)) = partir_cabecera(sin_coma) {
            if abierta.take().is_some() {
                tablas += 1;
            }
            let tabla = preparar(conn, &nombre, &cols)?;
            anotar(avance, &serde_json::json!({
                "ok": true,
                "listo": false,
                "tabla": tabla.destino,
                "tablas": tablas,
                "filas": filas,
            }));
            if cerrada {
                tablas += 1;
            } else {
                abierta = Some(tabla);
            }
            continue;
        }
        if sin_coma.starts_with('[') {
            let tabla = abierta
                .as_mut()
                .ok_or_else(|| Error("Hay una fila fuera de su tabla.".into()))?;
            let fila = parsear_fila(sin_coma).map_err(|e| {
                Error(format!("{}: {e}", tabla.destino))
            })?;
            if fila.len() != tabla.columnas {
                return Err(Error(format!(
                    "{}: una fila no coincide con las columnas.",
                    tabla.destino
                )));
            }
            let valores = valores(tabla, &fila)?;
            conn.execute(&tabla.sql, params_from_iter(valores.iter()))
                .map_err(|e| Error(format!("No pude guardar {}, fila {}: {e}", tabla.destino, tabla.filas + 1)))?;
            tabla.filas += 1;
            filas += 1;
            if tabla.filas % 2000 == 0 {
                anotar(avance, &serde_json::json!({
                    "ok": true,
                    "listo": false,
                    "tabla": tabla.destino,
                    "tablas": tablas,
                    "filas": filas,
                }));
            }
            continue;
        }
        let muestra: String = sin_coma.chars().take(80).collect();
        return Err(Error(format!("No entendí la exportación cerca de «{muestra}».")));
    }
    if abierta.take().is_some() {
        tablas += 1;
    }
    if !vio_formato || !en_tablas || !cerro {
        return Err(Error("La exportación está cortada o no tiene el formato de Deprocast.".into()));
    }
    Ok((tablas, filas))
}

fn preparar(conn: &Connection, nombre: &str, cols: &[String]) -> Result<Tabla> {
    if cols.is_empty() || cols.iter().any(|c| !nombre_ok(c)) || cols.iter().collect::<HashSet<_>>().len() != cols.len() {
        return Err(Error(format!("Columnas inválidas en {nombre}.")));
    }
    let (destino, clase) = clasificar(nombre)?;
    match clase {
        Clase::Nuevo => crear_nueva(conn, &destino, cols)?,
        Clase::Vivo => {
            asegurar_columnas(conn, &destino, cols)?;
            if destino == "ajustes" {
                conn.execute("DELETE FROM ajustes WHERE clave != 'nan_api_key'", [])?;
            } else {
                conn.execute(&format!("DELETE FROM {}", cita(&destino)), [])?;
            }
        }
    }
    let tienen = columnas(conn, &destino)?;
    let mut campos = Vec::new();
    let mut vistos = HashSet::new();
    for (i, col) in cols.iter().enumerate() {
        let dest = map_col(&destino, col);
        if !tienen.iter().any(|c| c == &dest) || !vistos.insert(dest.clone()) {
            continue;
        }
        campos.push((dest, Origen::Col(i)));
    }
    if destino == "jornadas" && vistos.insert("nota".into()) {
        campos.push(("nota".into(), Origen::Fijo(Sql::Text(String::new()))));
    }
    if campos.is_empty() {
        return Err(Error(format!("La tabla {nombre} no tiene columnas usables.")));
    }
    let nombres: Vec<&str> = campos.iter().map(|(n, _)| n.as_str()).collect();
    let sql = format!(
        "INSERT OR REPLACE INTO {} ({}) VALUES ({})",
        cita(&destino),
        nombres.iter().map(|n| cita(n)).collect::<Vec<_>>().join(", "),
        vec!["?"; nombres.len()].join(", ")
    );
    Ok(Tabla {
        destino,
        columnas: cols.len(),
        campos,
        sql,
        filas: 0,
    })
}

fn clasificar(nombre: &str) -> Result<(String, Clase)> {
    if !nombre_ok(nombre) {
        return Err(Error(format!("Tabla inválida: {nombre}.")));
    }
    if nombre == "cuentas" {
        return Ok(("cuentas_red".into(), Clase::Nuevo));
    }
    if crate::organos::es_viva(nombre) || VIVOS.contains(&nombre) {
        return Ok((nombre.to_string(), Clase::Vivo));
    }
    if PROPIAS.contains(&nombre) {
        return Ok((format!("archivo_{nombre}"), Clase::Nuevo));
    }
    Ok((nombre.to_string(), Clase::Nuevo))
}

fn crear_nueva(conn: &Connection, destino: &str, cols: &[String]) -> Result<()> {
    conn.execute(&format!("DROP TABLE IF EXISTS {}", cita(destino)), [])?;
    let defs = cols.iter().map(|c| cita(c)).collect::<Vec<_>>().join(", ");
    conn.execute(&format!("CREATE TABLE {} ({defs})", cita(destino)), [])?;
    Ok(())
}

fn asegurar_columnas(conn: &Connection, destino: &str, cols: &[String]) -> Result<()> {
    let mut tienen = columnas(conn, destino)?;
    for col in cols {
        let dest = map_col(destino, col);
        if destino == "mensajes" && col == "en" {
            continue;
        }
        if tienen.iter().any(|c| c == &dest) {
            continue;
        }
        conn.execute(
            &format!("ALTER TABLE {} ADD COLUMN {} TEXT", cita(destino), cita(&dest)),
            [],
        )?;
        tienen.push(dest);
    }
    Ok(())
}

fn map_col(destino: &str, col: &str) -> String {
    if destino == "mensajes" && col == "en" {
        "creado_en".into()
    } else {
        col.to_string()
    }
}

fn valores(tabla: &Tabla, fila: &[Value]) -> Result<Vec<Sql>> {
    let vivo = VIVOS.contains(&tabla.destino.as_str());
    let mut out = Vec::with_capacity(tabla.campos.len());
    for (col, origen) in &tabla.campos {
        let valor = match origen {
            Origen::Fijo(fijo) => fijo.clone(),
            Origen::Col(i) => a_sql(&fila[*i])?,
        };
        out.push(if vivo { defecto(col, valor) } else { valor });
    }
    Ok(out)
}

fn a_sql(valor: &Value) -> Result<Sql> {
    match valor {
        Value::Null => Ok(Sql::Null),
        Value::Bool(v) => Ok(Sql::Integer(if *v { 1 } else { 0 })),
        Value::Number(n) => {
            if let Some(entero) = n.as_i64() {
                Ok(Sql::Integer(entero))
            } else if let Some(grande) = n.as_u64() {
                if grande <= i64::MAX as u64 {
                    Ok(Sql::Integer(grande as i64))
                } else {
                    Ok(Sql::Text(grande.to_string()))
                }
            } else {
                Ok(Sql::Real(n.as_f64().unwrap_or(0.0)))
            }
        }
        Value::String(s) => Ok(Sql::Text(s.clone())),
        Value::Object(mapa) => {
            if mapa.len() == 1 {
                if let Some(Value::String(texto)) = mapa.get("$b64") {
                    return Ok(Sql::Blob(base64(texto)?));
                }
            }
            Ok(Sql::Text(valor.to_string()))
        }
        Value::Array(_) => Ok(Sql::Text(valor.to_string())),
    }
}

fn defecto(col: &str, valor: Sql) -> Sql {
    if !matches!(valor, Sql::Null) {
        return valor;
    }
    match col {
        "fuente" => Sql::Text("operador".into()),
        "nivel" => Sql::Text("propia".into()),
        "tipo" => Sql::Text("materia".into()),
        "estado" => Sql::Text("crudo".into()),
        "atributos" => Sql::Text("{}".into()),
        "titulo" | "contenido" | "texto" | "nota" | "nombre" | "valor" | "rol" | "clave"
        | "clase" | "creador" | "motor" | "instrucciones" | "causa" | "ficha" | "personaje"
        | "asignada_por" | "creada_por" | "payload" | "publicada_por" | "fecha" => Sql::Text(String::new()),
        "creado_en" | "creada_en" | "actualizada_en" | "progreso" | "xp" | "exitos" | "fallos"
        | "racha_fallos" | "ok" | "pidio_cierre" | "archivada" | "activa" | "revisada" | "fijada"
        | "orden" | "sistema" => Sql::Integer(0),
        _ => valor,
    }
}

fn partir_cabecera(linea: &str) -> Option<(String, Vec<String>, bool)> {
    if !linea.starts_with('"') {
        return None;
    }
    let fin = linea[1..].find('"')? + 1;
    let nombre = linea[1..fin].to_string();
    let resto = linea.get(fin + 1..)?;
    let marca = ":{\"columns\":";
    if !resto.starts_with(marca) {
        return None;
    }
    let desde = marca.len();
    let cierre = "],\"rows\":[";
    let pos = resto.find(cierre)?;
    let cols: Vec<String> = serde_json::from_str(resto.get(desde..pos + 1)?).ok()?;
    let despues = resto.get(pos + cierre.len()..)?;
    Some((nombre, cols, despues.starts_with("]}")))
}

fn parsear_fila(linea: &str) -> Result<Vec<Value>> {
    let s = linea.trim().trim_end_matches(',');
    if !s.starts_with('[') {
        return Err(Error("La fila no es una lista.".into()));
    }
    let mut profundidad = 0i32;
    let mut en_texto = false;
    let mut escape = false;
    for (i, c) in s.char_indices() {
        if en_texto {
            if escape {
                escape = false;
                continue;
            }
            if c == '\\' {
                escape = true;
                continue;
            }
            if c == '"' {
                en_texto = false;
            }
            continue;
        }
        match c {
            '"' => en_texto = true,
            '[' => profundidad += 1,
            ']' => {
                profundidad -= 1;
                if profundidad == 0 {
                    return match serde_json::from_str::<Value>(&s[..=i]) {
                        Ok(Value::Array(fila)) => Ok(fila),
                        _ => Err(Error("No pude leer una fila.".into())),
                    };
                }
            }
            _ => {}
        }
    }
    Err(Error("No pude leer una fila.".into()))
}

fn columnas(conn: &Connection, tabla: &str) -> Result<Vec<String>> {
    let mut info = conn.prepare(&format!("PRAGMA table_info({})", cita(tabla)))?;
    let filas = info.query_map([], |fila| fila.get::<_, String>(1))?;
    let mut out = Vec::new();
    for fila in filas {
        out.push(fila?);
    }
    Ok(out)
}

fn copiar(ruta: &Path) -> Result<PathBuf> {
    let nombre = format!("espacio-respaldo-{}.sqlite3", ahora_ms());
    let destino = ruta.with_file_name(nombre);
    std::fs::copy(ruta, &destino)
        .map_err(|e| Error(format!("No pude respaldar el espacio: {e}")))?;
    Ok(destino)
}

fn anotar(path: Option<&Path>, valor: &Value) {
    let Some(path) = path else { return };
    let Ok(texto) = serde_json::to_string(valor) else { return };
    let parcial = path.with_extension("parcial");
    if std::fs::write(&parcial, texto).is_ok() {
        let _ = std::fs::rename(&parcial, path);
    }
}

fn cita(nombre: &str) -> String {
    format!("\"{}\"", nombre.replace('"', "\"\""))
}

fn nombre_ok(nombre: &str) -> bool {
    let mut chars = nombre.chars();
    let Some(primero) = chars.next() else { return false };
    (primero.is_ascii_alphabetic() || primero == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !nombre.starts_with("sqlite_")
        && nombre != "corpus_fts"
}

fn base64(texto: &str) -> Result<Vec<u8>> {
    fn valor(c: u8) -> Result<u8> {
        match c {
            b'A'..=b'Z' => Ok(c - b'A'),
            b'a'..=b'z' => Ok(c - b'a' + 26),
            b'0'..=b'9' => Ok(c - b'0' + 52),
            b'+' => Ok(62),
            b'/' => Ok(63),
            _ => Err(Error("BLOB con base64 inválido.".into())),
        }
    }
    let bytes = texto.as_bytes();
    if bytes.is_empty() || bytes.len() % 4 != 0 {
        return Err(Error("BLOB con base64 inválido.".into()));
    }
    let mut out = Vec::with_capacity(bytes.len() / 4 * 3);
    let mut i = 0;
    while i < bytes.len() {
        let (a, b, c, d) = (bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]);
        if c == b'=' && d != b'=' {
            return Err(Error("BLOB con base64 inválido.".into()));
        }
        let relleno = usize::from(c == b'=') + usize::from(d == b'=');
        let n = ((u32::from(valor(a)?)) << 18)
            | ((u32::from(valor(b)?)) << 12)
            | ((u32::from(if c == b'=' { 0 } else { valor(c)? })) << 6)
            | u32::from(if d == b'=' { 0 } else { valor(d)? });
        out.push((n >> 16) as u8);
        if relleno < 2 {
            out.push((n >> 8) as u8);
        }
        if relleno < 1 {
            out.push(n as u8);
        }
        i += 4;
    }
    Ok(out)
}
