//! Misiones del jugador. Una principal vigente. Corregir una side quest dicha dos veces no la duplica.

use chrono::{Datelike, Local};
use rusqlite::{params, Connection, OptionalExtension};

use crate::{ahora_ms, Error, Result};

const JUGADOR: &str = "jugador";

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Mision {
    pub id: i64,
    pub nivel: String,
    pub titulo: String,
    pub estado: String,
    pub semana: Option<String>,
    pub progreso: i64,
}

pub fn asegurar(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS misiones (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           personaje TEXT NOT NULL,
           asignada_por TEXT NOT NULL,
           nivel TEXT NOT NULL,
           padre_id INTEGER,
           titulo TEXT NOT NULL,
           detalle TEXT,
           categoria TEXT,
           entidad_id INTEGER,
           estado TEXT NOT NULL,
           progreso INTEGER NOT NULL DEFAULT 0,
           feedback TEXT,
           armado TEXT,
           semana TEXT,
           run_id INTEGER,
           inicio TEXT,
           fin TEXT,
           minutos INTEGER,
           fijada INTEGER NOT NULL DEFAULT 0,
           con TEXT,
           gasto REAL,
           disparador TEXT,
           vence TEXT,
           orden INTEGER NOT NULL DEFAULT 0,
           creada_por TEXT NOT NULL,
           creada_en INTEGER NOT NULL,
           cerrada_en INTEGER
         );
         CREATE INDEX IF NOT EXISTS misiones_personaje ON misiones(personaje, nivel, estado);",
    )?;
    Ok(())
}

pub fn fijar(conn: &Connection, nivel: &str, titulo: &str) -> Result<Mision> {
    let titulo = titulo.trim();
    if titulo.is_empty() {
        return Err(Error("La misión necesita título.".into()));
    }
    let titulo: String = titulo.chars().take(200).collect();
    match nivel {
        "principal" => fijar_principal(conn, &titulo),
        "primaria" => insertar(conn, "primaria", &titulo, "activa", Some(semana_actual())),
        "secundaria" => insertar(conn, "secundaria", &titulo, "activa", None),
        "terciaria" => side(conn, &titulo),
        otro => Err(Error(format!("Nivel de misión inválido: {otro}"))),
    }
}

pub fn listar(conn: &Connection) -> Result<Vec<Mision>> {
    let mut stmt = conn.prepare(
        "SELECT id, nivel, titulo, estado, semana, progreso FROM misiones
         WHERE personaje = 'jugador' AND estado IN ('sugerida', 'activa')
         ORDER BY CASE nivel WHEN 'principal' THEN 0 WHEN 'primaria' THEN 1 WHEN 'secundaria' THEN 2 ELSE 3 END, id
         LIMIT 40",
    )?;
    let filas = stmt.query_map([], fila)?;
    let mut out = Vec::new();
    for fila in filas {
        out.push(fila?);
    }
    Ok(out)
}

fn fijar_principal(conn: &Connection, titulo: &str) -> Result<Mision> {
    let ahora = ahora_ms();
    if let Some(id) = principal_activa(conn)? {
        conn.execute(
            "UPDATE misiones SET estado = 'descartada', feedback = COALESCE(feedback, 'reemplazada'), cerrada_en = ?1 WHERE id = ?2",
            params![ahora, id],
        )?;
    }
    insertar(conn, "principal", titulo, "activa", None)
}

fn side(conn: &Connection, titulo: &str) -> Result<Mision> {
    let n = normal(titulo);
    for mision in listar(conn)? {
        if mision.nivel != "terciaria" {
            continue;
        }
        let x = normal(&mision.titulo);
        if x == n || (x.len() > 12 && n.contains(&x)) || (n.len() > 12 && x.contains(&n)) {
            return Ok(mision);
        }
    }
    insertar(conn, "terciaria", titulo, "activa", None)
}

fn insertar(conn: &Connection, nivel: &str, titulo: &str, estado: &str, semana: Option<String>) -> Result<Mision> {
    conn.execute(
        "INSERT INTO misiones (personaje, asignada_por, nivel, titulo, estado, progreso, semana, creada_por, creada_en)
         VALUES (?1, 'operador', ?2, ?3, ?4, 0, ?5, 'operador', ?6)",
        params![JUGADOR, nivel, titulo, estado, semana, ahora_ms()],
    )?;
    leer(conn, conn.last_insert_rowid())
}

fn principal_activa(conn: &Connection) -> Result<Option<i64>> {
    conn.query_row(
        "SELECT id FROM misiones WHERE personaje = ?1 AND nivel = 'principal' AND estado = 'activa' ORDER BY id DESC LIMIT 1",
        [JUGADOR],
        |f| f.get(0),
    )
    .optional()
    .map_err(Into::into)
}

fn leer(conn: &Connection, id: i64) -> Result<Mision> {
    conn.query_row(
        "SELECT id, nivel, titulo, estado, semana, progreso FROM misiones WHERE id = ?1",
        [id],
        fila,
    )
    .optional()?
    .ok_or_else(|| Error(format!("No existe la misión {id}.")))
}

fn fila(fila: &rusqlite::Row<'_>) -> rusqlite::Result<Mision> {
    Ok(Mision {
        id: fila.get(0)?,
        nivel: fila.get(1)?,
        titulo: fila.get(2)?,
        estado: fila.get(3)?,
        semana: fila.get(4)?,
        progreso: fila.get(5)?,
    })
}

fn semana_actual() -> String {
    let iso = Local::now().date_naive().iso_week();
    format!("{}-W{:02}", iso.year(), iso.week())
}

fn normal(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' => 'a',
            'é' | 'è' => 'e',
            'í' | 'ì' => 'i',
            'ó' | 'ò' => 'o',
            'ú' | 'ù' => 'u',
            otro => otro,
        })
        .filter(|c| c.is_ascii_alphanumeric() || *c == 'ñ' || c.is_whitespace())
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
