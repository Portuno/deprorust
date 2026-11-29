//! Quántomos. El único hijo es la propuesta. Sellar y descartar no inventan otro.

use rusqlite::{params, Connection, OptionalExtension};

use crate::{ahora_ms, validar, Error, Result};

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Quantomo {
    pub id: i64,
    pub texto: String,
    pub estado: String,
    pub peso: Option<i64>,
    pub padre_id: Option<i64>,
}

pub fn crear(conn: &Connection, texto: &str) -> Result<Quantomo> {
    asegurar_columnas(conn)?;
    let texto = limpiar(texto)?;
    conn.execute(
        "INSERT INTO quantomos (texto, estado, creada_en, version) VALUES (?1, 'proto', ?2, 1)",
        params![texto, ahora_ms()],
    )?;
    leer(conn, conn.last_insert_rowid())
}

pub fn sellar(conn: &Connection, id: Option<i64>, texto: &str, peso: i64) -> Result<Quantomo> {
    asegurar_columnas(conn)?;
    if !(1..=12).contains(&peso) {
        return Err(Error("El peso de un quántomo sellado va de 1 a 12.".into()));
    }
    let texto = limpiar(texto)?;
    let Some(id) = id else {
        return insertar(conn, &texto, "sellado", Some(peso), None, 1, None, None);
    };
    let actual = leer(conn, id)?;
    match actual.estado.as_str() {
        "proto" | "sellado" => {
            conn.execute(
                "UPDATE quantomos SET estado = 'sellado', peso = ?1, texto = ?2 WHERE id = ?3",
                params![peso, texto, id],
            )?;
            leer(conn, id)
        }
        "propuesta" => aceptar(conn, id, Some(peso)),
        otro => Err(Error(format!("Un quántomo {otro} no se sella."))),
    }
}

pub fn proponer(conn: &Connection, texto: &str, padre: Option<i64>) -> Result<Quantomo> {
    asegurar_columnas(conn)?;
    let texto = limpiar(texto)?;
    let (version, pieza, universo) = if let Some(padre) = padre {
        let actual = leer(conn, padre)?;
        if actual.estado == "superado" || actual.estado == "descartado" {
            return Err(Error(format!("Un quántomo {} no se mejora.", actual.estado)));
        }
        (version_de(conn, padre)? + 1, pieza_de(conn, padre)?, universo_de(conn, padre)?)
    } else {
        (1, None, None)
    };
    let q = insertar(conn, &texto, "propuesta", None, padre, version, pieza, universo)?;
    validar::anotar(
        conn,
        "superar_quantomo",
        &format!("Quántomo: {texto}"),
        &serde_json::json!({ "id": q.id, "texto": texto, "confirmado": true }),
    )?;
    Ok(q)
}

pub fn superar(conn: &Connection, id: i64) -> Result<Quantomo> {
    asegurar_columnas(conn)?;
    let actual = leer(conn, id)?;
    if actual.estado != "propuesta" {
        return Err(Error("Solo una propuesta supera al padre.".into()));
    }
    aceptar(conn, id, actual.peso)
}

pub fn descartar(conn: &Connection, id: i64, args: &serde_json::Value) -> Result<Quantomo> {
    validar::exigir(conn, "descartar_quantomo", args)?;
    let actual = leer(conn, id)?;
    if actual.estado == "descartado" {
        return Ok(actual);
    }
    conn.execute("UPDATE quantomos SET estado = 'descartado' WHERE id = ?1", [id])?;
    leer(conn, id)
}

pub fn listar(conn: &Connection) -> Result<Vec<Quantomo>> {
    asegurar_columnas(conn)?;
    let mut stmt = conn.prepare(
        "SELECT id, texto, estado, peso, padre_id FROM quantomos ORDER BY id",
    )?;
    let filas = stmt.query_map([], fila)?;
    let mut out = Vec::new();
    for fila in filas {
        out.push(fila?);
    }
    Ok(out)
}

fn aceptar(conn: &Connection, id: i64, peso: Option<i64>) -> Result<Quantomo> {
    let actual = leer(conn, id)?;
    if actual.estado != "propuesta" {
        return Err(Error(format!("El quántomo {id} no es una propuesta.")));
    }
    let peso = peso.or_else(|| actual.padre_id.and_then(|padre| leer(conn, padre).ok().and_then(|p| p.peso)));
    if let Some(peso) = peso {
        if !(1..=12).contains(&peso) {
            return Err(Error("El peso de un quántomo sellado va de 1 a 12.".into()));
        }
    }
    conn.execute("UPDATE quantomos SET estado = 'sellado', peso = ?1 WHERE id = ?2", params![peso, id])?;
    if let Some(padre) = actual.padre_id {
        conn.execute("UPDATE quantomos SET estado = 'superado' WHERE id = ?1", [padre])?;
    }
    leer(conn, id)
}

fn insertar(
    conn: &Connection,
    texto: &str,
    estado: &str,
    peso: Option<i64>,
    padre: Option<i64>,
    version: i64,
    pieza: Option<i64>,
    universo: Option<String>,
) -> Result<Quantomo> {
    conn.execute(
        "INSERT INTO quantomos (texto, estado, peso, padre_id, creada_en, version, pieza_id, universo)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![texto, estado, peso, padre, ahora_ms(), version, pieza, universo],
    )?;
    leer(conn, conn.last_insert_rowid())
}

fn leer(conn: &Connection, id: i64) -> Result<Quantomo> {
    conn.query_row(
        "SELECT id, texto, estado, peso, padre_id FROM quantomos WHERE id = ?1",
        [id],
        fila,
    )
    .optional()?
    .ok_or_else(|| Error(format!("No existe el quántomo {id}.")))
}

fn fila(fila: &rusqlite::Row<'_>) -> rusqlite::Result<Quantomo> {
    Ok(Quantomo {
        id: fila.get(0)?,
        texto: fila.get(1)?,
        estado: fila.get(2)?,
        peso: fila.get(3)?,
        padre_id: fila.get(4)?,
    })
}

fn version_de(conn: &Connection, id: i64) -> Result<i64> {
    Ok(conn.query_row("SELECT COALESCE(version, 1) FROM quantomos WHERE id = ?1", [id], |f| f.get(0))?)
}

fn pieza_de(conn: &Connection, id: i64) -> Result<Option<i64>> {
    Ok(conn.query_row("SELECT pieza_id FROM quantomos WHERE id = ?1", [id], |f| f.get(0))?)
}

fn universo_de(conn: &Connection, id: i64) -> Result<Option<String>> {
    Ok(conn.query_row("SELECT universo FROM quantomos WHERE id = ?1", [id], |f| f.get(0))?)
}

fn asegurar_columnas(conn: &Connection) -> Result<()> {
    let mut stmt = conn.prepare("PRAGMA table_info(quantomos)")?;
    let nombres: Vec<String> = stmt.query_map([], |f| f.get(1))?.collect::<std::result::Result<_, _>>()?;
    if !nombres.iter().any(|n| n == "version") {
        conn.execute("ALTER TABLE quantomos ADD COLUMN version INTEGER NOT NULL DEFAULT 1", [])?;
    }
    if !nombres.iter().any(|n| n == "pieza_id") {
        conn.execute("ALTER TABLE quantomos ADD COLUMN pieza_id INTEGER", [])?;
    }
    if !nombres.iter().any(|n| n == "universo") {
        conn.execute("ALTER TABLE quantomos ADD COLUMN universo TEXT", [])?;
    }
    Ok(())
}

fn limpiar(texto: &str) -> Result<String> {
    let texto = texto.split_whitespace().collect::<Vec<_>>().join(" ");
    if texto.is_empty() {
        return Err(Error("El quántomo está vacío.".into()));
    }
    Ok(texto)
}
