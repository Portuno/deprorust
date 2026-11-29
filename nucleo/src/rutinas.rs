//! Rutinas deterministas. Corren una vez por día si la hora ya pasó. Ninguna llama a un modelo.

use chrono::{Datelike, Days, Local, TimeZone, Timelike};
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
    ("ayudantes", "Ayudantes de la primaria", "07:45", "0123456", "ayudantes"),
    ("jornada", "Saludo del día", "08:30", "0123456", "jornada"),
    ("semana", "Proponer las primarias de la semana", "08:00", "1", "semana"),
    ("cierre", "Cierre del día", "22:30", "0123456", "cierre"),
    ("informe", "Reporte de la semana", "21:00", "0", "informe"),
    ("criba_red", "Criba de redes", "09:10", "0123456", "criba_red"),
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
    let mut mensajes = Vec::new();
    for rutina in listar(conn)? {
        let ultima = rutina.ultima(conn)?;
        for fecha in fechas(&dt, &rutina.dias, &rutina.hora, ultima.as_deref()) {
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
    }
    Ok(mensajes)
}

pub fn editar(conn: &Connection, id: &str, hora: Option<&str>, dias: Option<&str>, activa: Option<bool>) -> Result<()> {
    if conn.query_row("SELECT id FROM rutinas WHERE id = ?1", [id], |f| f.get::<_, String>(0)).is_err() {
        return Err(Error(format!("No está la rutina {id}.")));
    }
    if let Some(hora) = hora {
        if !hora.contains(':') {
            return Err(Error("La hora se escribe HH:MM.".into()));
        }
        conn.execute("UPDATE rutinas SET hora = ?1 WHERE id = ?2", params![hora, id])?;
    }
    if let Some(dias) = dias {
        conn.execute("UPDATE rutinas SET dias = ?1 WHERE id = ?2", params![dias, id])?;
    }
    if let Some(activa) = activa {
        conn.execute("UPDATE rutinas SET activa = ?1 WHERE id = ?2", params![if activa { 1 } else { 0 }, id])?;
    }
    Ok(())
}

pub fn apagar(conn: &Connection, id: &str) -> Result<()> {
    editar(conn, id, None, None, Some(false))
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
    let ics = calendario::texto_configurado(conn);
    if ics.is_empty() {
        return Ok(Vec::new());
    }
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
        "ayudantes" => ayudantes(conn),
        "criba_red" => criba_red(conn),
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
    if let Ok(prediccion) = crate::profundidad::gemelo(conn) {
        if !prediccion.is_empty() {
            partes.push(prediccion);
        }
    }
    Ok(partes.join(" "))
}

fn cierre(conn: &Connection, fecha: &str) -> Result<String> {
    let nota: String = conn.query_row("SELECT nota FROM jornadas WHERE fecha = ?1", [fecha], |f| f.get(0)).unwrap_or_default();
    let abiertas = misiones::listar(conn)?.len();
    let mut texto = format!("Cierre del día. Quedan {abiertas} misiones abiertas.");
    if !nota.trim().is_empty() {
        texto.push_str(&format!(" La nota fue: {nota}."));
    }
    if let Ok(nota) = crate::profundidad::calificar_gemelo(conn, fecha) {
        if nota.contains("Te conozco") {
            texto.push(' ');
            texto.push_str(&nota);
        }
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

fn criba_red(conn: &Connection) -> Result<Option<String>> {
    let n = crate::criba_red::pendientes(conn)?;
    if n == 0 {
        Ok(None)
    } else {
        Ok(Some(format!("Criba de redes. Quedan {n} posteos sin voto.")))
    }
}

fn ayudantes(conn: &Connection) -> Result<Option<String>> {
    let primaria = misiones::listar(conn)?.into_iter().find(|m| m.nivel == "primaria" && m.estado == "activa");
    let Some(primaria) = primaria else { return Ok(None) };
    let roster = crate::liga::roster(conn)?;
    let clase = if roster.iter().any(|f| f.clase == "generativo" && f.estado != "banca") {
        "generativo"
    } else if roster.iter().any(|f| f.clase == "buscador" && f.estado != "banca") {
        "buscador"
    } else {
        return Ok(Some(format!("La primaria «{}» no tiene ayudante forjado.", primaria.titulo)));
    };
    crate::liga::publicar(conn, clase, &primaria.titulo, None)?;
    Ok(Some(format!("Ayudante {clase} para «{}».", primaria.titulo)))
}

fn fechas(dt: &chrono::DateTime<Local>, dias: &str, hora: &str, ultima: Option<&str>) -> Vec<String> {
    let hoy = dt.date_naive();
    let minuto = i64::from(dt.hour()) * 60 + i64::from(dt.minute());
    let necesita = minutos(hora);
    let mut out = Vec::new();
    for retro in (0..7).rev() {
        let Some(fecha) = hoy.checked_sub_days(Days::new(retro)) else { continue };
        let marca = fecha.weekday().num_days_from_sunday().to_string();
        if !dias.contains(&marca) {
            continue;
        }
        if retro == 0 && necesita > minuto {
            continue;
        }
        let iso = fecha.format("%Y-%m-%d").to_string();
        if ultima.is_some_and(|u| u >= iso.as_str()) {
            continue;
        }
        out.push(iso);
    }
    out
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
