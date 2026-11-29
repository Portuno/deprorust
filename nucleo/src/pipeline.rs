//! Cargas con deshacer, tipo de pieza y el pipeline del corpus.

use rusqlite::{params, Connection, OptionalExtension};

use crate::{ahora_ms, corpus, Error, Result};

pub const PIPELINE: &[&str] = &["crudo", "extraido", "clasificado", "vectorizado", "disponible"];
pub const TIPOS_CARGA: &[&str] = &["respaldo-0.7", "ficha", "quantomos", "csv", "txt", "md", "html", "nota"];

pub fn fijar_tipo(conn: &Connection, id: i64, tipo: &str) -> Result<corpus::Pieza> {
    if !corpus::TIPOS.contains(&tipo) {
        return Err(Error(format!("Tipo de pieza desconocido: {tipo}")));
    }
    let n = conn.execute("UPDATE corpus SET tipo = ?1 WHERE id = ?2", params![tipo, id])?;
    if n == 0 {
        return Err(Error(format!("No existe la pieza {id}.")));
    }
    corpus::leer(conn, id)
}

pub fn avanzar(conn: &Connection, id: i64) -> Result<String> {
    let estado: String = conn
        .query_row("SELECT estado FROM corpus WHERE id = ?1", [id], |f| f.get(0))
        .optional()?
        .ok_or_else(|| Error(format!("No existe la pieza {id}.")))?;
    let siguiente = PIPELINE
        .iter()
        .position(|e| *e == estado.as_str())
        .and_then(|i| PIPELINE.get(i + 1).copied())
        .unwrap_or(if PIPELINE.contains(&estado.as_str()) { "disponible" } else { "extraido" });
    let siguiente = if estado == "disponible" { "disponible" } else { siguiente };
    conn.execute("UPDATE corpus SET estado = ?1 WHERE id = ?2", params![siguiente, id])?;
    Ok(siguiente.to_string())
}

pub fn cargar(conn: &Connection, origen: &str, tipo: &str, titulo: &str, contenido: &str) -> Result<Vec<corpus::Pieza>> {
    let tipo = if TIPOS_CARGA.contains(&tipo) { tipo } else { "nota" };
    if !origen.trim().is_empty() {
        if let Some(ids) = ya(conn, origen)? {
            let mut piezas = Vec::new();
            for id in ids {
                if let Ok(pieza) = corpus::leer(conn, id) {
                    piezas.push(pieza);
                }
            }
            if !piezas.is_empty() {
                return Ok(piezas);
            }
        }
    }
    let pieza = corpus::ingerir(conn, titulo, contenido, "propia")?;
    let ids = serde_json::json!([pieza.id]).to_string();
    conn.execute(
        "INSERT INTO cargas (origen, tipo, pieza_ids, deshecha, creada_en) VALUES (?1, ?2, ?3, 0, ?4)",
        params![origen.trim(), tipo, ids, ahora_ms()],
    )?;
    Ok(vec![pieza])
}

pub fn deshacer(conn: &Connection, id: i64) -> Result<()> {
    let (ids, deshecha): (String, i64) = conn
        .query_row("SELECT pieza_ids, deshecha FROM cargas WHERE id = ?1", [id], |f| Ok((f.get(0)?, f.get(1)?)))
        .optional()?
        .ok_or_else(|| Error(format!("No existe la carga {id}.")))?;
    if deshecha == 1 {
        return Ok(());
    }
    if let Ok(lista) = serde_json::from_str::<Vec<i64>>(&ids) {
        for pieza in lista {
            conn.execute("UPDATE corpus SET estado = 'retirada' WHERE id = ?1", [pieza])?;
        }
    }
    conn.execute("UPDATE cargas SET deshecha = 1 WHERE id = ?1", [id])?;
    Ok(())
}

fn ya(conn: &Connection, origen: &str) -> Result<Option<Vec<i64>>> {
    let crudo: Option<String> = conn
        .query_row(
            "SELECT pieza_ids FROM cargas WHERE origen = ?1 AND deshecha = 0 ORDER BY id DESC LIMIT 1",
            [origen],
            |f| f.get(0),
        )
        .optional()?;
    Ok(crudo.and_then(|s| serde_json::from_str(&s).ok()))
}
