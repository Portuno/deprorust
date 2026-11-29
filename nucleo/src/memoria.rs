//! Memoria del portador. Corregir no borra: la versión vieja queda como corregida.

use rusqlite::{params, Connection, OptionalExtension};

use crate::{ahora_ms, Error, Result};

const TIPOS: &[&str] = &["hecho", "meta", "preferencia", "sueño", "vision", "correccion"];

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Recuerdo {
    pub id: i64,
    pub texto: String,
    pub tipo: String,
    pub estado: String,
    pub reemplaza: Option<i64>,
    pub pieza_id: Option<i64>,
}

pub fn asegurar(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS memoria (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           texto TEXT NOT NULL,
           tipo TEXT NOT NULL,
           horizonte TEXT,
           fecha TEXT NOT NULL,
           origen INTEGER,
           estado TEXT NOT NULL,
           revisada INTEGER NOT NULL DEFAULT 0,
           reemplaza INTEGER,
           pieza_id INTEGER,
           creada_por TEXT NOT NULL,
           creada_en INTEGER NOT NULL
         );
         CREATE INDEX IF NOT EXISTS memoria_estado ON memoria(estado, tipo);",
    )?;
    Ok(())
}

pub fn recordar(conn: &Connection, texto: &str, tipo: &str, pieza_id: Option<i64>) -> Result<Recuerdo> {
    guardar(conn, texto, tipo, "operador", pieza_id)
}

pub fn recordar_como(conn: &Connection, texto: &str, tipo: &str, creada_por: &str) -> Result<Recuerdo> {
    guardar(conn, texto, tipo, creada_por, None)
}

fn guardar(
    conn: &Connection,
    texto: &str,
    tipo: &str,
    creada_por: &str,
    pieza_id: Option<i64>,
) -> Result<Recuerdo> {
    let texto = texto.split_whitespace().collect::<Vec<_>>().join(" ");
    if texto.is_empty() {
        return Err(Error("Un recuerdo vacío no se guarda.".into()));
    }
    let tipo = if TIPOS.contains(&tipo) { tipo } else { "hecho" };
    if let Some(igual) = vigente_igual(conn, &texto)? {
        return Ok(igual);
    }
    let fecha = crate::fecha_local();
    let quien = if creada_por.trim().is_empty() { "operador" } else { creada_por.trim() };
    conn.execute(
        "INSERT INTO memoria (texto, tipo, fecha, pieza_id, estado, revisada, creada_por, creada_en)
         VALUES (?1, ?2, ?3, ?4, 'vigente', 0, ?5, ?6)",
        params![texto, tipo, fecha, pieza_id, quien, ahora_ms()],
    )?;
    leer(conn, conn.last_insert_rowid())
}

pub fn revisar(conn: &Connection, id: i64) -> Result<()> {
    let n = conn.execute("UPDATE memoria SET revisada = 1 WHERE id = ?1 AND estado = 'vigente'", [id])?;
    if n == 0 {
        return Err(Error(format!("No hay un recuerdo vigente #{id}.")));
    }
    Ok(())
}

pub fn archivar(conn: &Connection, id: i64) -> Result<()> {
    let n = conn.execute("UPDATE memoria SET estado = 'archivada' WHERE id = ?1", [id])?;
    if n == 0 {
        return Err(Error(format!("No existe el recuerdo {id}.")));
    }
    Ok(())
}

pub fn corregir(conn: &Connection, id: i64, texto: &str) -> Result<Recuerdo> {
    let viejo = leer(conn, id)?;
    if viejo.estado != "vigente" {
        return Err(Error(format!("No hay un recuerdo vigente #{id}.")));
    }
    let texto = texto.split_whitespace().collect::<Vec<_>>().join(" ");
    if texto.is_empty() || texto == viejo.texto {
        return Ok(viejo);
    }
    conn.execute("UPDATE memoria SET estado = 'corregida' WHERE id = ?1", [id])?;
    let fecha = crate::fecha_local();
    conn.execute(
        "INSERT INTO memoria (texto, tipo, fecha, origen, estado, revisada, reemplaza, pieza_id, creada_por, creada_en)
         VALUES (?1, ?2, ?3, NULL, 'vigente', 1, ?4, ?5, 'operador', ?6)",
        params![texto, viejo.tipo, fecha, id, viejo.pieza_id, ahora_ms()],
    )?;
    leer(conn, conn.last_insert_rowid())
}

pub fn metas(conn: &Connection) -> Result<Vec<String>> {
    let mut stmt = conn.prepare("SELECT texto FROM memoria WHERE estado = 'vigente' AND tipo = 'meta' ORDER BY id")?;
    let filas = stmt.query_map([], |fila| fila.get(0))?;
    let mut out = Vec::new();
    for fila in filas {
        out.push(fila?);
    }
    Ok(out)
}

pub fn listar(conn: &Connection) -> Result<Vec<Recuerdo>> {
    let mut stmt = conn.prepare(
        "SELECT id, texto, tipo, estado, reemplaza, pieza_id FROM memoria WHERE estado = 'vigente' ORDER BY id DESC LIMIT 40",
    )?;
    let filas = stmt.query_map([], fila)?;
    let mut out = Vec::new();
    for fila in filas {
        out.push(fila?);
    }
    Ok(out)
}

fn vigente_igual(conn: &Connection, texto: &str) -> Result<Option<Recuerdo>> {
    let n = normal(texto);
    let mut stmt = conn.prepare(
        "SELECT id, texto, tipo, estado, reemplaza, pieza_id FROM memoria WHERE estado = 'vigente'",
    )?;
    let filas = stmt.query_map([], fila)?;
    for fila in filas {
        let recuerdo = fila?;
        let m = normal(&recuerdo.texto);
        let igual = m == n || (m.len() > 24 && n.contains(&m)) || (n.len() > 24 && m.contains(&n));
        if igual {
            return Ok(Some(recuerdo));
        }
    }
    Ok(None)
}

fn leer(conn: &Connection, id: i64) -> Result<Recuerdo> {
    conn.query_row(
        "SELECT id, texto, tipo, estado, reemplaza, pieza_id FROM memoria WHERE id = ?1",
        [id],
        fila,
    )
    .optional()?
    .ok_or_else(|| Error(format!("No existe el recuerdo {id}.")))
}

fn fila(fila: &rusqlite::Row<'_>) -> rusqlite::Result<Recuerdo> {
    Ok(Recuerdo {
        id: fila.get(0)?,
        texto: fila.get(1)?,
        tipo: fila.get(2)?,
        estado: fila.get(3)?,
        reemplaza: fila.get(4)?,
        pieza_id: fila.get(5)?,
    })
}

fn normal(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' => 'a',
            'é' | 'è' | 'ë' => 'e',
            'í' | 'ì' | 'ï' => 'i',
            'ó' | 'ò' | 'ö' => 'o',
            'ú' | 'ù' | 'ü' => 'u',
            otro => otro,
        })
        .filter(|c| c.is_ascii_alphanumeric() || *c == 'ñ' || c.is_whitespace())
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
