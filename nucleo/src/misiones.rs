//! Misiones del jugador. Una principal vigente. Corregir una side quest dicha dos veces no la duplica.

use chrono::{Datelike, Local};
use rusqlite::{params, Connection, OptionalExtension};

use crate::{ahora_ms, Error, Result};

const JUGADOR: &str = "jugador";
pub const NIVELES: &[&str] = &["principal", "primaria", "secundaria", "terciaria"];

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
    let (titulo, hora) = partir_hora(titulo);
    let titulo: String = titulo.chars().take(200).collect();
    let mision = match nivel {
        "principal" => fijar_principal(conn, &titulo)?,
        "primaria" => insertar(conn, "primaria", &titulo, "activa", Some(semana_actual()))?,
        "secundaria" => insertar(conn, "secundaria", &titulo, "activa", None)?,
        "terciaria" => side(conn, &titulo)?,
        otro => return Err(Error(format!("Nivel de misión inválido: {otro}"))),
    };
    if let Some(hora) = hora {
        let detalle: String = conn
            .query_row("SELECT COALESCE(detalle, '') FROM misiones WHERE id = ?1", [mision.id], |f| f.get(0))
            .unwrap_or_default();
        let detalle = if detalle.trim().is_empty() { hora } else { format!("{detalle} {hora}") };
        conn.execute("UPDATE misiones SET detalle = ?1 WHERE id = ?2", params![detalle, mision.id])?;
    }
    Ok(mision)
}

pub fn marcar_disparos(conn: &Connection, texto: &str) -> Result<Vec<i64>> {
    let mut ambito = normal(texto);
    let hoy = crate::fecha_local();
    if let Ok(bloqueos) = crate::territorio::bloqueos(conn, &hoy) {
        for bloqueo in bloqueos {
            ambito.push(' ');
            ambito.push_str(&normal(&bloqueo.titulo));
        }
    }
    let ics = crate::calendario::texto_configurado(conn);
    for evento in crate::calendario::del_dia(&ics, &hoy) {
        if let Some(lugar) = evento.lugar {
            ambito.push(' ');
            ambito.push_str(&normal(&lugar));
        }
    }
    let mut stmt = conn.prepare(
        "SELECT id, disparador FROM misiones WHERE personaje = 'jugador' AND nivel = 'terciaria' AND estado = 'activa' AND disparador IS NOT NULL",
    )?;
    let lados: Vec<(i64, String)> = stmt.query_map([], |f| Ok((f.get(0)?, f.get(1)?)))?.collect::<std::result::Result<_, _>>()?;
    let palabras: Vec<String> = ambito.split_whitespace().filter(|w| w.chars().count() >= 5).map(str::to_string).collect();
    let mut ids = Vec::new();
    for (id, disparador) in lados {
        let claves: Vec<String> = normal(&disparador)
            .split_whitespace()
            .filter(|w| w.chars().count() >= 5)
            .map(str::to_string)
            .collect();
        if claves.iter().any(|clave| palabras.iter().any(|p| p == clave)) {
            ids.push(id);
        }
    }
    Ok(ids)
}

fn partir_hora(titulo: &str) -> (String, Option<String>) {
    let lower = titulo.to_lowercase();
    if let Some(i) = lower.find(" a las ") {
        let resto = &titulo[i + " a las ".len()..];
        let hora: String = resto.trim().chars().take_while(|c| c.is_ascii_digit() || *c == ':').collect();
        let limpio = titulo[..i].trim();
        if !hora.is_empty() && !limpio.is_empty() {
            return (limpio.to_string(), Some(format!("a las {hora}")));
        }
    }
    let bytes = titulo.as_bytes();
    if let Some(pos) = bytes.windows(5).position(|w| {
        w[0].is_ascii_digit() && w[1].is_ascii_digit() && w[2] == b':' && w[3].is_ascii_digit() && w[4].is_ascii_digit()
    }) {
        let hora = &titulo[pos..pos + 5];
        let limpio = format!("{}{}", &titulo[..pos], &titulo[pos + 5..]).split_whitespace().collect::<Vec<_>>().join(" ");
        if !limpio.is_empty() {
            return (limpio, Some(hora.to_string()));
        }
    }
    (titulo.to_string(), None)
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

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Run {
    pub id: i64,
    pub nombre: String,
    pub minutos: i64,
    pub bandas: i64,
}

pub fn progreso(conn: &Connection, id: i64, valor: i64) -> Result<Mision> {
    if !(0..=100).contains(&valor) {
        return Err(Error("El progreso va de 0 a 100.".into()));
    }
    let _ = leer(conn, id)?;
    conn.execute("UPDATE misiones SET progreso = ?1 WHERE id = ?2", params![valor, id])?;
    leer(conn, id)
}

pub fn side_con_disparador(conn: &Connection, titulo: &str, disparador: &str) -> Result<Mision> {
    let mision = fijar(conn, "terciaria", titulo)?;
    if !disparador.trim().is_empty() {
        conn.execute(
            "UPDATE misiones SET disparador = ?1 WHERE id = ?2",
            params![disparador.trim(), mision.id],
        )?;
    }
    leer(conn, mision.id)
}

pub fn disenar_run(conn: &Connection, nombre: &str, minutos: i64, n: i64) -> Result<Run> {
    let nombre = nombre.trim();
    if nombre.is_empty() || n < 1 || minutos < n {
        return Err(Error("La run necesita nombre, minutos y al menos una banda.".into()));
    }
    conn.execute(
        "INSERT INTO runs (nombre, minutos, fecha, estado, creada_en) VALUES (?1, ?2, ?3, 'disenada', ?4)",
        params![nombre, minutos, crate::fecha_local(), ahora_ms()],
    )?;
    let id = conn.last_insert_rowid();
    let base = minutos / n;
    let resto = minutos % n;
    for orden in 1..=n {
        let largo = base + if orden == n { resto } else { 0 };
        conn.execute(
            "INSERT INTO bandas (run_id, orden, minutos, titulo, estado) VALUES (?1, ?2, ?3, ?4, 'pendiente')",
            params![id, orden, largo, format!("Banda {orden}")],
        )?;
    }
    Ok(Run { id, nombre: nombre.into(), minutos, bandas: n })
}

pub fn plantilla_oficina(conn: &Connection) -> Result<Run> {
    disenar_run(conn, "Mañana oficina", 180, 15)
}

pub fn reporte(conn: &Connection, cierre: bool) -> Result<String> {
    let misiones = listar(conn)?;
    let principal = misiones.iter().find(|m| m.nivel == "principal").map(|m| m.titulo.clone());
    let primarias: Vec<String> = misiones
        .iter()
        .filter(|m| m.nivel == "primaria")
        .map(|m| format!("{} ({}%)", m.titulo, m.progreso))
        .collect();
    let sides: Vec<String> = misiones.iter().filter(|m| m.nivel == "terciaria").map(|m| m.titulo.clone()).collect();
    let runs: Vec<String> = {
        let mut stmt = conn.prepare("SELECT nombre FROM runs ORDER BY id DESC LIMIT 1")?;
        let filas = stmt.query_map([], |f| f.get(0))?.collect::<std::result::Result<Vec<String>, _>>()?;
        filas
    };
    let mut partes = Vec::new();
    partes.push(if cierre { "Cierre." } else { "A esta hora." }.to_string());
    match principal {
        Some(titulo) => partes.push(format!("Principal: {titulo}.")),
        None => partes.push("Sin principal.".into()),
    }
    if primarias.is_empty() {
        partes.push("Sin primarias.".into());
    } else {
        partes.push(format!("Primarias: {}.", primarias.join(", ")));
    }
    if !sides.is_empty() {
        partes.push(format!("Side quests: {}.", sides.join(", ")));
    }
    match runs.first() {
        Some(nombre) => partes.push(format!("Run: {nombre}.")),
        None => partes.push("Sin run.".into()),
    }
    Ok(partes.join(" "))
}
