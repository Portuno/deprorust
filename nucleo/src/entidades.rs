//! Entidades: nombran y agrupan piezas. Alta idempotente por origen o por tipo y nombre.

use rusqlite::{params, Connection, OptionalExtension};

use crate::{ahora_ms, Error, Result};

const TIPOS: &[&str] = &[
    "persona", "proyecto", "agrupacion", "empresa", "dominio", "lugar", "concepto",
];

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Entidad {
    pub id: i64,
    pub tipo: String,
    pub nombre: String,
    pub alias: Vec<String>,
    pub notas: Option<String>,
    pub piezas: i64,
}

pub fn asegurar(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS entidades (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           origen_id TEXT UNIQUE,
           tipo TEXT NOT NULL,
           nombre TEXT NOT NULL,
           alias TEXT,
           notas TEXT,
           meta TEXT,
           carga_id INTEGER,
           creada_en INTEGER NOT NULL
         );
         CREATE INDEX IF NOT EXISTS entidades_nombre ON entidades(nombre COLLATE NOCASE);
         CREATE TABLE IF NOT EXISTS corpus_entidades (
           pieza_id INTEGER NOT NULL,
           entidad_id INTEGER NOT NULL,
           PRIMARY KEY (pieza_id, entidad_id)
         );",
    )?;
    Ok(())
}

pub fn alta(conn: &Connection, tipo: &str, nombre: &str, origen_id: Option<&str>) -> Result<Entidad> {
    let tipo = tipo.trim();
    if !TIPOS.contains(&tipo) {
        return Err(Error(format!("Tipo de entidad inválido: {tipo}")));
    }
    let nombre = nombre.trim();
    if nombre.is_empty() {
        return Err(Error("La entidad necesita nombre.".into()));
    }
    if let Some(origen) = origen_id {
        if let Some(id) = conn
            .query_row("SELECT id FROM entidades WHERE origen_id = ?1", [origen], |f| f.get::<_, i64>(0))
            .optional()?
        {
            return leer(conn, id);
        }
    } else if let Some(id) = conn
        .query_row(
            "SELECT id FROM entidades WHERE tipo = ?1 AND nombre = ?2 COLLATE NOCASE",
            params![tipo, nombre],
            |f| f.get::<_, i64>(0),
        )
        .optional()?
    {
        return leer(conn, id);
    }
    conn.execute(
        "INSERT INTO entidades (origen_id, tipo, nombre, creada_en) VALUES (?1, ?2, ?3, ?4)",
        params![origen_id, tipo, nombre, ahora_ms()],
    )?;
    leer(conn, conn.last_insert_rowid())
}

pub fn leer(conn: &Connection, id: i64) -> Result<Entidad> {
    conn.query_row(
        "SELECT e.id, e.tipo, e.nombre, e.alias, e.notas,
                (SELECT COUNT(*) FROM corpus_entidades ce WHERE ce.entidad_id = e.id)
         FROM entidades e WHERE e.id = ?1",
        [id],
        fila,
    )
    .optional()?
    .ok_or_else(|| Error(format!("No existe la entidad {id}.")))
}

pub fn por_nombre(conn: &Connection, nombre: &str) -> Result<Vec<Entidad>> {
    let nombre = nombre.trim();
    if nombre.is_empty() {
        return Ok(Vec::new());
    }
    let mut stmt = conn.prepare(
        "SELECT e.id, e.tipo, e.nombre, e.alias, e.notas,
                (SELECT COUNT(*) FROM corpus_entidades ce WHERE ce.entidad_id = e.id)
         FROM entidades e
         WHERE e.nombre = ?1 COLLATE NOCASE
            OR e.alias LIKE ?2
         ORDER BY e.nombre
         LIMIT 20",
    )?;
    let como = format!("%{nombre}%");
    let filas = stmt.query_map(params![nombre, como], fila)?;
    let mut out = Vec::new();
    for fila in filas {
        out.push(fila?);
    }
    Ok(out)
}

pub fn listar(conn: &Connection) -> Result<Vec<Entidad>> {
    let mut stmt = conn.prepare(
        "SELECT e.id, e.tipo, e.nombre, e.alias, e.notas,
                (SELECT COUNT(*) FROM corpus_entidades ce WHERE ce.entidad_id = e.id) AS piezas
         FROM entidades e ORDER BY piezas DESC, e.id DESC LIMIT 40",
    )?;
    let filas = stmt.query_map([], fila)?;
    let mut out = Vec::new();
    for fila in filas {
        out.push(fila?);
    }
    Ok(out)
}

/// El nombre anterior queda como alias.
pub fn editar(conn: &Connection, id: i64, nombre: &str) -> Result<Entidad> {
    let actual = leer(conn, id)?;
    let nombre = nombre.trim();
    if nombre.is_empty() {
        return Err(Error("La entidad necesita nombre.".into()));
    }
    let mut alias = actual.alias;
    if !nombre.eq_ignore_ascii_case(&actual.nombre) && !alias.iter().any(|a| a.eq_ignore_ascii_case(&actual.nombre)) {
        alias.push(actual.nombre);
    }
    let alias = alias.into_iter().filter(|a| !a.eq_ignore_ascii_case(nombre)).collect::<Vec<_>>();
    let json = if alias.is_empty() { None } else { Some(serde_json::to_string(&alias).unwrap_or_else(|_| "[]".into())) };
    conn.execute(
        "UPDATE entidades SET nombre = ?1, alias = ?2 WHERE id = ?3",
        params![nombre, json, id],
    )?;
    leer(conn, id)
}

pub fn vincular(conn: &Connection, entidad: i64, pieza: i64) -> Result<Entidad> {
    let existe: Option<i64> = conn
        .query_row("SELECT id FROM corpus WHERE id = ?1", [pieza], |f| f.get(0))
        .optional()?;
    if existe.is_none() {
        return Err(Error(format!("No existe la pieza {pieza}.")));
    }
    leer(conn, entidad)?;
    conn.execute(
        "INSERT OR IGNORE INTO corpus_entidades (pieza_id, entidad_id) VALUES (?1, ?2)",
        params![pieza, entidad],
    )?;
    leer(conn, entidad)
}

fn fila(fila: &rusqlite::Row<'_>) -> rusqlite::Result<Entidad> {
    let alias: Option<String> = fila.get(3)?;
    Ok(Entidad {
        id: fila.get(0)?,
        tipo: fila.get(1)?,
        nombre: fila.get(2)?,
        alias: alias.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default(),
        notas: fila.get(4)?,
        piezas: fila.get(5)?,
    })
}
