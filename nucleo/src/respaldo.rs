//! Respaldo, mudanza y export. Restaurar no pisa una base con datos si no se pide.

use std::path::{Path, PathBuf};

use rusqlite::{params, Connection};

use crate::{ahora_ms, importar, organos, Error, Result};

pub fn exportar(conn: &Connection, destino: &Path, tablas: Option<&[&str]>) -> Result<PathBuf> {
    let mut cuerpo = String::from(
        "{\"format\":\"deprocast-estado\",\"version\":1,\"app\":{\"version\":\"1.1.0\",\"commit\":null},\n",
    );
    cuerpo.push_str("\"purpose\":\"respaldo\",\n\"counts\":{},\n\"tables\":{\n");
    let nombres: Vec<String> = if let Some(tablas) = tablas {
        tablas.iter().map(|nombre| (*nombre).to_string()).collect()
    } else {
        nombres(conn)?
    };
    let mut primera = true;
    for nombre in &nombres {
        if !nombre_sano(nombre) {
            continue;
        }
        let cols = columnas(conn, nombre)?;
        if cols.is_empty() {
            continue;
        }
        if !primera {
            cuerpo.push_str(",\n");
        }
        primera = false;
        cuerpo.push_str(&format!(
            "\"{nombre}\":{{\"columns\":{},\"rows\":[",
            serde_json::to_string(&cols).unwrap_or_else(|_| "[]".into())
        ));
        let sql = format!(
            "SELECT {} FROM \"{}\"",
            cols.iter().map(|c| format!("\"{c}\"")).collect::<Vec<_>>().join(", "),
            nombre.replace('"', "")
        );
        let mut stmt = conn.prepare(&sql)?;
        let mut filas = stmt.query([])?;
        let mut n = 0i64;
        while let Some(fila) = filas.next()? {
            if n > 0 {
                cuerpo.push(',');
            }
            cuerpo.push('\n');
            let mut valores = Vec::new();
            let mut es_nan = false;
            for i in 0..cols.len() {
                let v = valor_json(fila.get_ref(i)?);
                if nombre == "ajustes" && cols[i] == "clave" && v.as_str() == Some("nan_api_key") {
                    es_nan = true;
                }
                valores.push(v);
            }
            if es_nan {
                if let Some(i) = cols.iter().position(|c| c == "valor") {
                    valores[i] = serde_json::Value::String(String::new());
                }
            }
            cuerpo.push_str(&serde_json::Value::Array(valores).to_string());
            n += 1;
        }
        cuerpo.push_str("]}");
    }
    cuerpo.push_str("\n}\n}\n");
    if let Some(dir) = destino.parent() {
        std::fs::create_dir_all(dir).map_err(|e| Error(e.to_string()))?;
    }
    std::fs::write(destino, cuerpo).map_err(|e| Error(e.to_string()))?;
    conn.execute(
        "INSERT INTO respaldos (ruta, tipo, creada_en) VALUES (?1, 'json', ?2)",
        params![destino.display().to_string(), ahora_ms()],
    )?;
    Ok(destino.to_path_buf())
}

pub fn restaurar(ruta: &Path, archivo: &Path, forzar: bool) -> Result<importar::Informe> {
    importar::importar(ruta, archivo, forzar, None)
}

pub fn mudar(origen: &Path, destino: &Path, forzar: bool) -> Result<()> {
    if destino.exists() {
        let previas = {
            let conn = crate::conectar(destino)?;
            conn.query_row("SELECT COUNT(*) FROM corpus", [], |f| f.get(0)).unwrap_or(0)
        };
        if previas > 0 && !forzar {
            return Err(Error("El destino ya tiene piezas. Confirmá con --forzar.".into()));
        }
    }
    if let Some(dir) = destino.parent() {
        std::fs::create_dir_all(dir).map_err(|e| Error(e.to_string()))?;
    }
    std::fs::copy(origen, destino).map_err(|e| Error(format!("No pude mudar el espacio: {e}")))?;
    Ok(())
}

fn nombres(conn: &Connection) -> Result<Vec<String>> {
    let mut stmt = conn.prepare(
        "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' AND name NOT LIKE '%_fts%' ORDER BY name",
    )?;
    let mut out: Vec<String> = stmt.query_map([], |f| f.get(0))?.collect::<std::result::Result<_, _>>()?;
    out.retain(|n| n != "ajustes" || true);
    let _ = organos::VIVAS;
    Ok(out)
}

fn columnas(conn: &Connection, tabla: &str) -> Result<Vec<String>> {
    let mut info = conn.prepare(&format!("PRAGMA table_info(\"{tabla}\")"))?;
    let cols = info.query_map([], |f| f.get::<_, String>(1))?;
    let mut out = Vec::new();
    for col in cols {
        let col = col?;
        if tabla == "ajustes" && col == "valor" {
            // se exporta, pero la clave de NaN se vacía abajo
        }
        out.push(col);
    }
    Ok(out)
}

fn valor_json(valor: rusqlite::types::ValueRef<'_>) -> serde_json::Value {
    use rusqlite::types::ValueRef;
    match valor {
        ValueRef::Null => serde_json::Value::Null,
        ValueRef::Integer(n) => serde_json::json!(n),
        ValueRef::Real(n) => serde_json::json!(n),
        ValueRef::Text(bytes) => {
            let texto = String::from_utf8_lossy(bytes).to_string();
            serde_json::Value::String(texto)
        }
        ValueRef::Blob(bytes) => serde_json::json!({ "$b64": base64(bytes) }),
    }
}

fn base64(bytes: &[u8]) -> String {
    const ALFABETO: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let mut n = (chunk[0] as u32) << 16;
        if chunk.len() > 1 {
            n |= (chunk[1] as u32) << 8;
        }
        if chunk.len() > 2 {
            n |= chunk[2] as u32;
        }
        out.push(ALFABETO[((n >> 18) & 63) as usize] as char);
        out.push(ALFABETO[((n >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            out.push(ALFABETO[((n >> 6) & 63) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(ALFABETO[(n & 63) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

fn nombre_sano(nombre: &str) -> bool {
    nombre.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && !nombre.starts_with("sqlite_")
}

pub fn redactar_nan(conn: &Connection) -> Result<()> {
    conn.execute("UPDATE ajustes SET valor = '' WHERE clave = 'nan_api_key'", [])?;
    Ok(())
}
