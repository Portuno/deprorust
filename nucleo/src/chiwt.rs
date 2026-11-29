//! Puente a Chiwt: editor creativo/distributivo en 127.0.0.1:8787.
//! Deprocast anota vínculos y, si el servidor está, lista, crea y manda prompts.
//! No arranca Chiwt. Sin servidor, las lecturas locales siguen y las remotas lo dicen.

use std::time::Duration;

use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};

use crate::{ahora_ms, Error, Result};

const BASE_DEFECTO: &str = "http://127.0.0.1:8787";

pub fn asegurar(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS chiwt_vinculos (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           project_id TEXT NOT NULL UNIQUE,
           nombre TEXT NOT NULL DEFAULT '',
           nota TEXT NOT NULL DEFAULT '',
           creada_en INTEGER NOT NULL DEFAULT 0
         );",
    )?;
    Ok(())
}

pub fn base() -> String {
    let cruda = std::env::var("CHIWT_BASE")
        .or_else(|_| std::env::var("CHWIT_BASE"))
        .unwrap_or_default();
    let cruda = cruda.trim().trim_end_matches('/');
    if cruda.starts_with("http://") || cruda.starts_with("https://") {
        return cruda.to_string();
    }
    BASE_DEFECTO.to_string()
}

pub fn estado() -> Value {
    match get_json("/api/healthz") {
        Ok(valor) => json!({
            "ok": true,
            "base": base(),
            "servidor": valor,
        }),
        Err(error) => json!({
            "ok": false,
            "base": base(),
            "error": error.0,
        }),
    }
}

pub fn listar_remoto() -> Result<Value> {
    get_json("/api/projects")
}

pub fn ver_remoto(project_id: &str) -> Result<Value> {
    let id = exigir_id(project_id)?;
    get_json(&format!("/api/projects/{id}"))
}

pub fn crear_remoto(nombre: &str) -> Result<Value> {
    let nombre = nombre.trim();
    if nombre.is_empty() {
        return Err(Error("Falta el nombre del proyecto Chiwt.".into()));
    }
    post_json("/api/projects", &json!({ "name": nombre }))
}

pub fn prompt_remoto(project_id: &str, prompt: &str) -> Result<Value> {
    let id = exigir_id(project_id)?;
    let prompt = prompt.trim();
    if prompt.is_empty() {
        return Err(Error("Falta el prompt.".into()));
    }
    post_json(
        &format!("/api/projects/{id}/prompt"),
        &json!({ "prompt": prompt }),
    )
}

pub fn livestream_remoto(project_id: &str, lut: &str, instruction: &str) -> Result<Value> {
    let id = exigir_id(project_id)?;
    let mut cuerpo = json!({});
    if !lut.trim().is_empty() {
        cuerpo["lut"] = json!(lut.trim());
    }
    if !instruction.trim().is_empty() {
        cuerpo["instruction"] = json!(instruction.trim());
    }
    post_json(&format!("/api/projects/{id}/livestream"), &cuerpo)
}

pub fn vincular(conn: &Connection, project_id: &str, nombre: &str, nota: &str) -> Result<Value> {
    asegurar(conn)?;
    let project_id = exigir_id(project_id)?;
    let nombre = if nombre.trim().is_empty() {
        project_id.clone()
    } else {
        nombre.trim().to_string()
    };
    if let Some(id) = buscar_id(conn, &project_id)? {
        conn.execute(
            "UPDATE chiwt_vinculos SET nombre = ?1, nota = ?2 WHERE id = ?3",
            params![nombre, nota.trim(), id],
        )?;
        return Ok(json!({
            "id": id,
            "project_id": project_id,
            "nombre": nombre,
            "actualizado": true,
        }));
    }
    conn.execute(
        "INSERT INTO chiwt_vinculos (project_id, nombre, nota, creada_en) VALUES (?1, ?2, ?3, ?4)",
        params![project_id, nombre, nota.trim(), ahora_ms()],
    )?;
    Ok(json!({
        "id": conn.last_insert_rowid(),
        "project_id": project_id,
        "nombre": nombre,
        "vinculado": true,
    }))
}

pub fn listar(conn: &Connection) -> Result<Value> {
    asegurar(conn)?;
    let mut stmt = conn.prepare(
        "SELECT id, project_id, nombre, nota, creada_en FROM chiwt_vinculos ORDER BY id DESC",
    )?;
    let filas = stmt.query_map([], |fila| {
        Ok(json!({
            "id": fila.get::<_, i64>(0)?,
            "project_id": fila.get::<_, String>(1)?,
            "nombre": fila.get::<_, String>(2)?,
            "nota": fila.get::<_, String>(3)?,
            "creada_en": fila.get::<_, i64>(4)?,
        }))
    })?;
    let mut vinculos = Vec::new();
    for fila in filas {
        vinculos.push(fila?);
    }
    Ok(json!({
        "servidor": estado(),
        "vinculos": vinculos,
    }))
}

pub fn lineas(conn: &Connection) -> Result<Vec<String>> {
    asegurar(conn)?;
    let mut lineas = Vec::new();
    let salud = estado();
    if salud.get("ok").and_then(Value::as_bool) == Some(true) {
        lineas.push(format!("Chiwt en {}", base()));
    } else {
        lineas.push(format!(
            "Chiwt apagado ({})",
            salud.get("error").and_then(Value::as_str).unwrap_or("sin servidor")
        ));
    }
    let mut stmt = conn.prepare(
        "SELECT project_id, nombre, nota FROM chiwt_vinculos ORDER BY id DESC LIMIT 20",
    )?;
    let filas = stmt.query_map([], |fila| {
        Ok((
            fila.get::<_, String>(0)?,
            fila.get::<_, String>(1)?,
            fila.get::<_, String>(2)?,
        ))
    })?;
    for fila in filas {
        let (id, nombre, nota) = fila?;
        if nota.is_empty() {
            lineas.push(format!("{nombre} · {id}"));
        } else {
            lineas.push(format!("{nombre} · {id} · {nota}"));
        }
    }
    if lineas.len() == 1 {
        lineas.push("Sin proyectos vinculados.".into());
    }
    Ok(lineas)
}

fn buscar_id(conn: &Connection, project_id: &str) -> Result<Option<i64>> {
    Ok(conn
        .query_row(
            "SELECT id FROM chiwt_vinculos WHERE project_id = ?1",
            [project_id],
            |fila| fila.get(0),
        )
        .optional()?)
}

fn exigir_id(project_id: &str) -> Result<String> {
    let id = project_id.trim();
    if id.is_empty() {
        return Err(Error("Falta el project_id de Chiwt.".into()));
    }
    if id.contains('/') || id.contains(' ') || id.len() > 120 {
        return Err(Error("El project_id de Chiwt no sirve.".into()));
    }
    Ok(id.to_string())
}

fn get_json(camino: &str) -> Result<Value> {
    let url = format!("{}{camino}", base());
    let agente = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(8))
        .build();
    match agente.get(&url).call() {
        Ok(respuesta) => respuesta
            .into_json()
            .map_err(|e| Error(format!("Chiwt respondió ilegible ({e})"))),
        Err(ureq::Error::Status(code, respuesta)) => {
            let cuerpo = respuesta.into_string().unwrap_or_default();
            let corto: String = cuerpo.chars().take(160).collect();
            Err(Error(format!("Chiwt respondió {code} ({corto})")))
        }
        Err(ureq::Error::Transport(error)) => Err(Error(format!(
            "Chiwt no responde en {} ({error}). Arrancalo con pnpm dev.",
            base()
        ))),
    }
}

fn post_json(camino: &str, cuerpo: &Value) -> Result<Value> {
    let url = format!("{}{camino}", base());
    let agente = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(60))
        .build();
    match agente.post(&url).send_json(cuerpo.clone()) {
        Ok(respuesta) => respuesta
            .into_json()
            .map_err(|e| Error(format!("Chiwt respondió ilegible ({e})"))),
        Err(ureq::Error::Status(code, respuesta)) => {
            let cuerpo = respuesta.into_string().unwrap_or_default();
            let corto: String = cuerpo.chars().take(160).collect();
            Err(Error(format!("Chiwt respondió {code} ({corto})")))
        }
        Err(ureq::Error::Transport(error)) => Err(Error(format!(
            "Chiwt no responde en {} ({error}). Arrancalo con pnpm dev.",
            base()
        ))),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use rusqlite::Connection;

    #[test]
    fn vincula_sin_servidor() {
        let conn = Connection::open_in_memory().unwrap();
        asegurar(&conn).unwrap();
        let v = vincular(&conn, "proj-1", "Demo", "prueba").unwrap();
        assert_eq!(v["project_id"], "proj-1");
        let lista = listar(&conn).unwrap();
        assert_eq!(lista["vinculos"].as_array().unwrap().len(), 1);
        let lineas = lineas(&conn).unwrap();
        assert!(lineas.iter().any(|l| l.contains("Demo")));
    }
}
