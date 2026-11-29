//! Territorio: brújula, calendario, mapa, directo, tu día, programados y la línea.

use rusqlite::{params, Connection};

use crate::{ahora_ms, calendario, Error, Result};

pub fn brujula(conn: &Connection, fecha: &str, texto: &str, fuente: &str) -> Result<i64> {
    if fecha.trim().is_empty() || texto.trim().is_empty() {
        return Err(Error("La brújula necesita fecha, texto y fuente.".into()));
    }
    let fuente = if fuente.trim().is_empty() { "operador" } else { fuente.trim() };
    conn.execute(
        "INSERT INTO brujula_notas (fecha, texto, fuente, creada_en) VALUES (?1, ?2, ?3, ?4)",
        params![fecha.trim(), texto.trim(), fuente, ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn del_dia(conn: &Connection, fecha: &str) -> Result<Vec<String>> {
    let mut stmt = conn.prepare(
        "SELECT fuente, texto FROM brujula_notas WHERE fecha = ?1 ORDER BY id",
    )?;
    let mut out: Vec<String> = stmt
        .query_map([fecha], |f| Ok(format!("{} · {}", f.get::<_, String>(0)?, f.get::<_, String>(1)?)))?
        .collect::<std::result::Result<_, _>>()?;
    drop(stmt);
    out.extend(bloqueos(conn, fecha)?.into_iter().filter(|b| !b.todo_el_dia || true).map(|b| {
        if b.todo_el_dia {
            format!("todo el día {}", b.titulo)
        } else {
            format!("{} {}", minutos_a_hora(b.inicio), b.titulo)
        }
    }));
    Ok(out)
}

#[derive(Debug, Clone)]
pub struct Bloqueo {
    pub titulo: String,
    pub inicio: i64,
    pub fin: i64,
    pub todo_el_dia: bool,
}

pub fn bloqueos(conn: &Connection, fecha: &str) -> Result<Vec<Bloqueo>> {
    let mut out = Vec::new();
    let crudo = calendario::texto_configurado(conn);
    for evento in calendario::del_dia(&crudo, fecha) {
        if evento.todo_el_dia {
            out.push(Bloqueo { titulo: evento.titulo, inicio: 0, fin: 0, todo_el_dia: true });
        } else if let Some(hora) = evento.hora {
            let inicio = hora_a_minutos(&hora);
            let largo = evento.minutos.max(5);
            out.push(Bloqueo { titulo: evento.titulo, inicio, fin: inicio + largo, todo_el_dia: false });
        }
    }
    let mut stmt = conn.prepare(
        "SELECT titulo, hora, minutos, todo_el_dia, regla, fecha FROM eventos_cal",
    )?;
    let filas: Vec<(String, String, i64, i64, String, String)> = stmt
        .query_map([], |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?, f.get(3)?, f.get(4)?, f.get(5)?)))?
        .collect::<std::result::Result<_, _>>()?;
    for (titulo, hora, minutos, todo, regla, dia) in filas {
        let cae = dia == fecha || (regla == "semanal" && mismo_dia_semana(&dia, fecha));
        if !cae {
            continue;
        }
        if todo == 1 {
            out.push(Bloqueo { titulo, inicio: 0, fin: 0, todo_el_dia: true });
        } else {
            let inicio = hora_a_minutos(&hora);
            let largo = minutos.max(5);
            out.push(Bloqueo { titulo, inicio, fin: inicio + largo, todo_el_dia: false });
        }
    }
    Ok(out)
}

pub fn evento(conn: &Connection, fecha: &str, titulo: &str, hora: &str, minutos: i64, todo_el_dia: bool, regla: &str, zona: &str) -> Result<i64> {
    conn.execute(
        "INSERT INTO eventos_cal (fecha, titulo, hora, minutos, todo_el_dia, regla, zona, creada_en)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![fecha, titulo.trim(), hora, minutos, if todo_el_dia { 1 } else { 0 }, regla, zona, ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn guardar_token(conn: &Connection, token: &str) -> Result<()> {
    if token.trim().len() < 8 {
        return Err(Error("El token de Google es demasiado corto.".into()));
    }
    conn.execute(
        "INSERT INTO ajustes (clave, valor) VALUES ('google_oauth', ?1)
         ON CONFLICT(clave) DO UPDATE SET valor = excluded.valor",
        [token.trim()],
    )?;
    Ok(())
}

pub fn acomodar(conn: &Connection, run_id: i64, fecha: &str, inicio: i64) -> Result<()> {
    let ocupado = bloqueos(conn, fecha)?;
    let bandas: Vec<(i64, i64)> = {
        let mut stmt = conn.prepare("SELECT id, minutos FROM bandas WHERE run_id = ?1 ORDER BY orden")?;
        let filas = stmt.query_map([run_id], |f| Ok((f.get(0)?, f.get(1)?)))?.collect::<std::result::Result<Vec<(i64, i64)>, _>>()?;
        filas
    };
    let mut cursor = inicio;
    for (id, minutos) in bandas {
        loop {
            let choca = ocupado.iter().find(|b| !b.todo_el_dia && cursor < b.fin && cursor + minutos > b.inicio);
            let Some(b) = choca else { break };
            cursor = b.fin;
        }
        conn.execute("UPDATE bandas SET inicio_min = ?1 WHERE id = ?2", params![cursor, id])?;
        cursor += minutos;
    }
    Ok(())
}

pub fn lugar(conn: &Connection, nombre: &str, tipo: &str, region: &str, lat: Option<f64>, lon: Option<f64>) -> Result<i64> {
    conn.execute(
        "INSERT INTO lugares (nombre, tipo, region, lat, lon, creada_en) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![nombre.trim(), tipo.trim(), region.trim(), lat, lon, ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn recorrido(conn: &Connection, nombre: &str, lugares: &[i64]) -> Result<i64> {
    conn.execute(
        "INSERT INTO recorridos (nombre, lugares, creada_en) VALUES (?1, ?2, ?3)",
        params![nombre.trim(), serde_json::json!(lugares).to_string(), ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn mapamundi(conn: &Connection) -> Result<Vec<(String, i64)>> {
    let mut stmt = conn.prepare(
        "SELECT region, COUNT(*) FROM lugares WHERE region != '' GROUP BY region ORDER BY region",
    )?;
    let filas = stmt.query_map([], |f| Ok((f.get(0)?, f.get(1)?)))?;
    let mut out = Vec::new();
    for fila in filas {
        out.push(fila?);
    }
    Ok(out)
}

pub fn directo_abrir(conn: &Connection, titulo: &str) -> Result<i64> {
    conn.execute(
        "INSERT INTO sesiones_directo (titulo, estado, creada_en) VALUES (?1, 'abierta', ?2)",
        params![titulo.trim(), ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn directo_anotar(conn: &Connection, texto: &str) -> Result<()> {
    let id: Option<i64> = conn
        .query_row(
            "SELECT id FROM sesiones_directo WHERE estado = 'abierta' ORDER BY id DESC LIMIT 1",
            [],
            |f| f.get(0),
        )
        .ok();
    let Some(id) = id else {
        return Err(Error("No hay una sesión de Directo abierta.".into()));
    };
    conn.execute(
        "UPDATE sesiones_directo SET notas = CASE WHEN notas = '' THEN ?1 ELSE notas || '\n' || ?1 END WHERE id = ?2",
        params![texto.trim(), id],
    )?;
    Ok(())
}

pub fn directo_cerrar(conn: &Connection) -> Result<()> {
    conn.execute(
        "UPDATE sesiones_directo SET estado = 'cerrada', cerrada_en = ?1 WHERE estado = 'abierta'",
        [ahora_ms()],
    )?;
    Ok(())
}

pub fn uso(conn: &Connection, fecha: &str, hablo: i64, escucho: i64, camino: i64, quieto: i64) -> Result<()> {
    conn.execute(
        "INSERT INTO uso_dia (fecha, hablo, escucho, camino, quieto) VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(fecha) DO UPDATE SET hablo = excluded.hablo, escucho = excluded.escucho, camino = excluded.camino, quieto = excluded.quieto",
        params![fecha, hablo, escucho, camino, quieto],
    )?;
    Ok(())
}

pub fn programar(conn: &Connection, cuando_ms: i64, texto: &str) -> Result<i64> {
    conn.execute(
        "INSERT INTO programados (cuando_ms, texto, creada_en) VALUES (?1, ?2, ?3)",
        params![cuando_ms, texto.trim(), ahora_ms()],
    )?;
    let id = conn.last_insert_rowid();
    conn.execute(
        "INSERT INTO linea (cuando_ms, texto, fuente) VALUES (?1, ?2, 'programado')",
        params![cuando_ms, texto.trim()],
    )?;
    Ok(id)
}

pub fn pendientes(conn: &Connection, ahora: i64) -> Result<Vec<String>> {
    let mut stmt = conn.prepare(
        "SELECT texto FROM programados WHERE estado = 'pendiente' AND cuando_ms >= ?1 ORDER BY cuando_ms",
    )?;
    let filas = stmt.query_map([ahora], |f| f.get(0))?;
    let mut out = Vec::new();
    for fila in filas {
        out.push(fila?);
    }
    Ok(out)
}

pub fn linea(conn: &Connection) -> Result<Vec<String>> {
    let mut stmt = conn.prepare("SELECT texto, fuente FROM linea ORDER BY cuando_ms, id")?;
    let filas = stmt.query_map([], |f| Ok(format!("{} · {}", f.get::<_, String>(1)?, f.get::<_, String>(0)?)))?;
    let mut out = Vec::new();
    for fila in filas {
        out.push(fila?);
    }
    Ok(out)
}

pub fn anotar_linea(conn: &Connection, cuando_ms: i64, texto: &str, fuente: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO linea (cuando_ms, texto, fuente) VALUES (?1, ?2, ?3)",
        params![cuando_ms, texto, fuente],
    )?;
    Ok(())
}

fn hora_a_minutos(hora: &str) -> i64 {
    let mut partes = hora.split(':');
    let h = partes.next().and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
    let m = partes.next().and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
    h * 60 + m
}

fn minutos_a_hora(minutos: i64) -> String {
    format!("{:02}:{:02}", minutos / 60, minutos % 60)
}

fn mismo_dia_semana(a: &str, b: &str) -> bool {
    use chrono::{Datelike, NaiveDate};
    let Ok(da) = NaiveDate::parse_from_str(a, "%Y-%m-%d") else { return false };
    let Ok(db) = NaiveDate::parse_from_str(b, "%Y-%m-%d") else { return false };
    da.weekday() == db.weekday()
}
