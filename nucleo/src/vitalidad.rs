//! Vitalidad y derecho: cuerpo, sueños, cápsulas, voces, Logos y las cuentas.

use rusqlite::{params, Connection};

use crate::{ahora_ms, validar, Error, Result};

pub const RUBROS: &[&str] = &["laboral", "mercantil", "fiscal"];

pub fn registro(conn: &Connection, fecha: &str, tipo: &str, valor: &str) -> Result<i64> {
    conn.execute(
        "INSERT INTO salud (fecha, tipo, valor, creada_en) VALUES (?1, ?2, ?3, ?4)",
        params![fecha, tipo.trim(), valor.trim(), ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn habito(conn: &Connection, nombre: &str) -> Result<i64> {
    conn.execute(
        "INSERT INTO habitos (nombre, creada_en) VALUES (?1, ?2)",
        params![nombre.trim(), ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn sonar(conn: &Connection, texto: &str, emociones: &str) -> Result<i64> {
    let texto = texto.trim();
    if texto.is_empty() {
        return Err(Error("El sueño está vacío.".into()));
    }
    conn.execute(
        "INSERT INTO suenos (texto, emociones, interpretacion, estado, creada_en) VALUES (?1, ?2, '', 'anotado', ?3)",
        params![texto, emociones.trim(), ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn interpretar(conn: &Connection, id: i64, pedido: bool) -> Result<String> {
    if !pedido {
        return Ok("No interpreto si no me lo pedís.".into());
    }
    let _ = id;
    Ok("No invento una interpretación sin modelo.".into())
}

pub fn entrada_de_sueno(conn: &Connection, texto: &str) -> Result<Option<String>> {
    let n = texto.trim().to_lowercase();
    if !(n.starts_with("soñé") || n.starts_with("sone") || n.starts_with("soñe")) {
        return Ok(None);
    }
    sonar(conn, texto, "")?;
    Ok(Some("Quedó en Sueños, sin interpretación.".into()))
}

pub fn capsula(conn: &Connection, ruta: &str, consentimiento: bool) -> Result<i64> {
    if !consentimiento {
        return Err(Error("La cápsula necesita consentimiento.".into()));
    }
    conn.execute(
        "INSERT INTO capsulas (ruta, consentimiento, creada_en) VALUES (?1, 1, ?2)",
        params![ruta.trim(), ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn hablante(conn: &Connection, nombre: &str) -> Result<i64> {
    if let Ok(id) = conn.query_row(
        "SELECT id FROM hablantes WHERE nombre = ?1 COLLATE NOCASE",
        [nombre.trim()],
        |f| f.get(0),
    ) {
        return Ok(id);
    }
    conn.execute(
        "INSERT INTO hablantes (nombre, creada_en) VALUES (?1, ?2)",
        params![nombre.trim(), ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn voz(conn: &Connection, nombre: &str, texto: &str) -> Result<i64> {
    hablante(conn, nombre)?;
    conn.execute(
        "INSERT INTO voces (hablante, texto, creada_en) VALUES (?1, ?2, ?3)",
        params![nombre.trim(), texto.trim(), ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn fuente_logos(conn: &Connection, rubro: &str, cita: &str) -> Result<i64> {
    if !RUBROS.contains(&rubro) {
        return Err(Error(format!("Rubro desconocido: {rubro}")));
    }
    conn.execute(
        "INSERT INTO logos_fuentes (rubro, cita, creada_en) VALUES (?1, ?2, ?3)",
        params![rubro, cita.trim(), ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn logos(conn: &Connection, rubro: &str, _pregunta: &str) -> Result<String> {
    if !RUBROS.contains(&rubro) {
        return Err(Error(format!("Rubro desconocido: {rubro}")));
    }
    let mut stmt = conn.prepare("SELECT cita FROM logos_fuentes WHERE rubro = ?1 ORDER BY id")?;
    let citas: Vec<String> = stmt.query_map([rubro], |f| f.get(0))?.collect::<std::result::Result<_, _>>()?;
    if citas.is_empty() {
        return Ok("No hay fuente de este rubro.".into());
    }
    Ok(format!("Según la norma guardada: {}", citas.join(" · ")))
}

pub fn logos_forjar(conn: &Connection, rubro: &str, args: &serde_json::Value) -> Result<i64> {
    if !RUBROS.contains(&rubro) {
        return Err(Error(format!("Rubro desconocido: {rubro}")));
    }
    validar::exigir(conn, "logos_forjar", args)?;
    conn.execute(
        "INSERT INTO logos_organos (rubro, estado, creada_en) VALUES (?1, 'forjado', ?2)",
        params![rubro, ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn gmail_regla(conn: &Connection, regla: &str) -> Result<i64> {
    conn.execute(
        "INSERT INTO reglas_correo (regla, creada_en) VALUES (?1, ?2)",
        params![regla.trim(), ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn gmail_borrar() -> Result<()> {
    Err(Error("El correo no se borra solo, ni con un sí de la herramienta.".into()))
}

pub fn gmail_enviar() -> Result<()> {
    Err(Error("El correo no se envía solo.".into()))
}

pub fn cuenta(conn: &Connection, red: &str, nombre: &str) -> Result<i64> {
    conn.execute(
        "INSERT INTO cuentas_servicio (red, nombre, creada_en) VALUES (?1, ?2, ?3)",
        params![red.trim(), nombre.trim(), ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}
