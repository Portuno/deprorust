//! Doctor: SQLite, FTS5, NaN, calendario, ffmpeg y el puerto. La clave no sale de acá.

use std::path::Path;

use serde_json::{json, Value};

use crate::{conectar, Result};

pub fn revisar(ruta: &Path) -> Result<Value> {
    let mut chequeos = Vec::new();
    let nan_base;
    let conn = match conectar(ruta) {
        Ok(conn) => {
            let integro: String = conn
                .query_row("PRAGMA integrity_check", [], |f| f.get(0))
                .unwrap_or_else(|_| "error".into());
            if integro == "ok" {
                chequeos.push(json!({"nombre": "sqlite", "estado": "ok"}));
            } else {
                chequeos.push(json!({"nombre": "sqlite", "estado": "falla", "detalle": integro}));
            }
            match conn.query_row("SELECT COUNT(*) FROM corpus_fts", [], |f| f.get::<_, i64>(0)) {
                Ok(_) => chequeos.push(json!({"nombre": "fts5", "estado": "ok"})),
                Err(error) => chequeos.push(json!({"nombre": "fts5", "estado": "falla", "detalle": error.to_string()})),
            }
            nan_base = conn
                .query_row("SELECT valor FROM ajustes WHERE clave = 'nan_api_key'", [], |f| f.get::<_, String>(0))
                .ok()
                .filter(|s| s.len() > 12);
            chequeos.extend(crate::claves::chequeos(&conn));
            let cal: i64 = conn
                .query_row(
                    "SELECT (SELECT COUNT(*) FROM ajustes WHERE clave = 'gcal_ics') + (SELECT COUNT(*) FROM eventos_cal)",
                    [],
                    |f| f.get(0),
                )
                .unwrap_or(0);
            let enlaces = crate::claves::leer("GCAL_ICS_URLS")
                .map(|s| crate::calendario::urls(&s).len())
                .unwrap_or(0);
            if cal > 0 || enlaces > 0 {
                let detalle = if enlaces > 0 {
                    format!("{enlaces} enlace(s) en el entorno")
                } else {
                    "en el espacio".into()
                };
                chequeos.push(json!({"nombre": "calendario", "estado": "ok", "detalle": detalle}));
            } else {
                chequeos.push(json!({"nombre": "calendario", "estado": "aviso", "detalle": "sin calendario"}));
            }
            if crate::claves::leer("TELEGRAM_BOT_TOKEN").is_some() {
                let apagado = crate::claves::leer("MASTRO_TELEGRAM").as_deref() == Some("0");
                let detalle = if apagado {
                    "apagado con MASTRO_TELEGRAM=0"
                } else if crate::claves::leer("TELEGRAM_CHAT_ID").is_none() {
                    "falta TELEGRAM_CHAT_ID; este proceso no escucha el bot"
                } else {
                    "lo atiende la app; este proceso no escucha para no contestar dos veces"
                };
                chequeos.push(json!({"nombre": "telegram", "estado": "aviso", "detalle": detalle}));
            }
            if crate::claves::leer("FIRECRAWL_API_KEY").is_some() {
                chequeos.push(json!({"nombre": "firecrawl", "estado": "ok", "detalle": "con clave: al traer una página"}));
            } else {
                chequeos.push(json!({"nombre": "firecrawl", "estado": "aviso", "detalle": "sin clave: la página se baja en crudo"}));
            }
            conn
        }
        Err(error) => {
            chequeos.push(json!({"nombre": "sqlite", "estado": "falla", "detalle": error.0}));
            return Ok(json!({"ok": false, "chequeos": chequeos}));
        }
    };
    let _ = conn;
    if std::process::Command::new("ffmpeg").arg("-version").output().is_ok() {
        chequeos.push(json!({"nombre": "ffmpeg", "estado": "ok"}));
    } else {
        chequeos.push(json!({"nombre": "ffmpeg", "estado": "aviso", "detalle": "no está en el PATH"}));
    }
    match std::net::TcpListener::bind("127.0.0.1:7272") {
        Ok(listener) => {
            drop(listener);
            chequeos.push(json!({"nombre": "puerto", "estado": "ok", "detalle": "7272 libre"}));
        }
        Err(_) => chequeos.push(json!({"nombre": "puerto", "estado": "aviso", "detalle": "el puerto 7272 está ocupado"})),
    }
    let ok = chequeos.iter().all(|c| c.get("estado").and_then(|v| v.as_str()) != Some("falla"));
    let cuerpo = json!({"ok": ok, "oraculo": crate::ORACULO_WEB, "chequeos": chequeos});
    let serial = cuerpo.to_string();
    if let Some(clave) = nan_base.as_ref() {
        if serial.contains(clave) {
            return Ok(json!({"ok": false, "chequeos": [{"nombre": "nan", "estado": "falla", "detalle": "la clave se coló"}]}));
        }
    }
    if let Some(clave) = std::env::var("DEPROCAST_NAN_CLAVE").ok().filter(|s| s.len() > 12) {
        if serial.contains(&clave) {
            return Ok(json!({"ok": false, "chequeos": [{"nombre": "nan", "estado": "falla", "detalle": "la clave se coló"}]}));
        }
    }
    if crate::claves::contiene_secreto(&serial) {
        return Ok(json!({"ok": false, "chequeos": [{"nombre": "claves", "estado": "falla", "detalle": "la clave se coló"}]}));
    }
    Ok(cuerpo)
}
