//! Rutinas deterministas. Corren una vez por día si la hora ya pasó. Ninguna llama a un modelo.

use chrono::{Datelike, Local, TimeZone, Timelike};
use rusqlite::{params, Connection};

use crate::{ahora_ms, calendario, memoria, misiones, Error, Result};

struct Rutina {
    id: String,
    nombre: String,
    hora: String,
    dias: String,
    accion: String,
}

const FABRICA: &[(&str, &str, &str, &str, &str)] = &[
    ("jornada", "Saludo del día", "08:30", "0123456", "jornada"),
    ("semana", "Proponer las primarias de la semana", "08:00", "1", "semana"),
    ("cierre", "Cierre del día", "22:30", "0123456", "cierre"),
    ("informe", "Reporte de la semana", "21:00", "0", "informe"),
];

pub fn asegurar(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS rutinas (
           id TEXT PRIMARY KEY,
           nombre TEXT NOT NULL,
           hora TEXT NOT NULL,
           dias TEXT NOT NULL,
           accion TEXT NOT NULL,
           activa INTEGER NOT NULL DEFAULT 1,
           ultima_fecha TEXT
         );",
    )?;
    for (id, nombre, hora, dias, accion) in FABRICA {
        conn.execute(
            "INSERT OR IGNORE INTO rutinas (id, nombre, hora, dias, accion, activa) VALUES (?1, ?2, ?3, ?4, ?5, 1)",
            params![id, nombre, hora, dias, accion],
        )?;
    }
    Ok(())
}

pub fn poner_al_dia(conn: &Connection, ahora: i64) -> Result<Vec<String>> {
    let dt = Local.timestamp_millis_opt(ahora).single().unwrap_or_else(Local::now);
    let fecha = dt.format("%Y-%m-%d").to_string();
    let minuto = i64::from(dt.hour()) * 60 + i64::from(dt.minute());
    let dia = dt.weekday().num_days_from_sunday().to_string();
    let mut mensajes = Vec::new();
    for rutina in listar(conn)? {
        if rutina.ultima(conn)? == Some(fecha.clone()) {
            continue;
        }
        if !rutina.dias.contains(&dia) || minutos(&rutina.hora) > minuto {
            continue;
        }
        conn.execute("UPDATE rutinas SET ultima_fecha = ?1 WHERE id = ?2", params![fecha, rutina.id])?;
        if let Some(texto) = accion(conn, &rutina.accion, &fecha, dt.hour())? {
            conn.execute(
                "INSERT INTO mensajes (conversacion_id, rol, texto, creado_en)
                 SELECT id, 'mastropiero', ?1, ?2 FROM conversaciones ORDER BY id LIMIT 1",
                params![texto, ahora_ms()],
            )?;
            mensajes.push(texto);
        }
    }
    Ok(mensajes)
}

pub fn guardar_ics(conn: &Connection, valor: &str) -> Result<()> {
    let valor = valor.trim();
    if valor.is_empty() {
        return Err(Error("Falta el calendario.".into()));
    }
    conn.execute(
        "INSERT INTO ajustes (clave, valor) VALUES ('gcal_ics', ?1)
         ON CONFLICT(clave) DO UPDATE SET valor = excluded.valor",
        [valor],
    )?;
    Ok(())
}

pub fn agenda(conn: &Connection, fecha: &str) -> Result<Vec<String>> {
    let crudo: Option<String> = conn
        .query_row("SELECT valor FROM ajustes WHERE clave = 'gcal_ics'", [], |f| f.get(0))
        .ok();
    let Some(crudo) = crudo else { return Ok(Vec::new()) };
    let ics = if crudo.starts_with("http://") || crudo.starts_with("https://") {
        match ureq::get(&crudo).call() {
            Ok(r) => r.into_string().unwrap_or_default(),
            Err(_) => return Ok(Vec::new()),
        }
    } else {
        crudo
    };
    Ok(calendario::del_dia(&ics, fecha).into_iter().map(|e| {
        let hora = if e.todo_el_dia { "todo el día".to_string() } else { e.hora.unwrap_or_default() };
        match e.lugar {
            Some(lugar) => format!("{hora} {titulo} · {lugar}", titulo = e.titulo),
            None => format!("{hora} {}", e.titulo),
        }
    }).collect())
}

fn accion(conn: &Connection, accion: &str, fecha: &str, hora: u32) -> Result<Option<String>> {
    match accion {
        "jornada" => Ok(Some(saludo(conn, fecha, hora)?)),
        "cierre" => Ok(Some(cierre(conn, fecha)?)),
        "semana" => semana(conn),
        "informe" => Ok(Some(informe(conn)?)),
        _ => Ok(None),
    }
}

fn saludo(conn: &Connection, fecha: &str, hora: u32) -> Result<String> {
    let trato = trato(conn)?;
    let momento = if hora < 13 { "Buen día" } else if hora < 20 { "Buenas tardes" } else { "Buenas noches" };
    let primarias = misiones::listar(conn)?.into_iter().filter(|m| m.nivel == "primaria" && m.estado == "activa").map(|m| m.titulo).collect::<Vec<_>>();
    let agenda = agenda(conn, fecha)?;
    let mut partes = vec![format!("{momento}, {trato}.")];
    if !agenda.is_empty() {
        partes.push(format!("Hoy: {}.", agenda.join("; ")));
    }
    if !primarias.is_empty() {
        partes.push(format!("Primarias de la semana: {}.", primarias.join(", ")));
    }
    partes.push("Cuando quiera arrancamos una run.".into());
    Ok(partes.join(" "))
}

fn cierre(conn: &Connection, fecha: &str) -> Result<String> {
    let nota: String = conn.query_row("SELECT nota FROM jornadas WHERE fecha = ?1", [fecha], |f| f.get(0)).unwrap_or_default();
    let abiertas = misiones::listar(conn)?.len();
    let mut texto = format!("Cierre del día. Quedan {abiertas} misiones abiertas.");
    if !nota.trim().is_empty() {
        texto.push_str(&format!(" La nota fue: {nota}."));
    }
    Ok(texto)
}

fn semana(conn: &Connection) -> Result<Option<String>> {
    let ya = misiones::listar(conn)?.iter().any(|m| m.nivel == "primaria");
    if ya {
        return Ok(None);
    }
    let metas = memoria::metas(conn)?;
    if metas.is_empty() {
        return Ok(Some("Arranca la semana. No hay primarias ni metas para proponer.".into()));
    }
    let mut titulos = Vec::new();
    for meta in metas.into_iter().take(6) {
        let mision = misiones::fijar(conn, "primaria", &meta)?;
        if mision.estado == "sugerida" || mision.estado == "activa" {
            titulos.push(mision.titulo);
        }
    }
    Ok(Some(format!("Arranca la semana. Quedaron como primarias: {}.", titulos.join(" · "))))
}

fn informe(conn: &Connection) -> Result<String> {
    let misiones = misiones::listar(conn)?;
    let primarias = misiones.iter().filter(|m| m.nivel == "primaria").count();
    let recuerdos = memoria::listar(conn)?.len();
    Ok(format!("Reporte de la semana. Primarias abiertas: {primarias}. Recuerdos vigentes: {recuerdos}."))
}

fn listar(conn: &Connection) -> Result<Vec<Rutina>> {
    let mut stmt = conn.prepare("SELECT id, nombre, hora, dias, accion FROM rutinas WHERE activa = 1 ORDER BY hora")?;
    let filas = stmt.query_map([], |f| {
        Ok(Rutina { id: f.get(0)?, nombre: f.get(1)?, hora: f.get(2)?, dias: f.get(3)?, accion: f.get(4)? })
    })?;
    let mut out = Vec::new();
    for fila in filas {
        out.push(fila?);
    }
    Ok(out)
}

impl Rutina {
    fn ultima(&self, conn: &Connection) -> Result<Option<String>> {
        Ok(conn.query_row("SELECT ultima_fecha FROM rutinas WHERE id = ?1", [&self.id], |f| f.get(0)).ok())
    }
}

fn minutos(hora: &str) -> i64 {
    let mut partes = hora.split(':');
    let h = partes.next().and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
    let m = partes.next().and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
    h * 60 + m
}

fn trato(conn: &Connection) -> Result<String> {
    Ok(conn.query_row(
        "SELECT COALESCE(NULLIF(trim(trato), ''), 'Lautaro') FROM cuentas WHERE rol = 'creador' LIMIT 1",
        [],
        |f| f.get(0),
    ).unwrap_or_else(|_| "Lautaro".into()))
}
