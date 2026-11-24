//! La liga: el bus, el roster, el tick, el gerente y el auditor.
//! Nadie llama a nadie. Mastropiero no se forja.

use std::collections::HashMap;

use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};

use crate::{ahora_ms, Error, Result};

const DIA_MS: i64 = 24 * 60 * 60 * 1000;
const PRUEBA_EXITOS: i64 = 3;
const PRUEBA_FALLOS: i64 = 3;
const RACHA_BANCA: i64 = 3;
const DIAS_SIN_CORRER: i64 = 7;
const XP_EXITO: i64 = 10;
const XP_ASIGNACION: i64 = 2;
const MIN_ESPECIALIDAD: i64 = 3;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Ficha {
    pub id: String,
    pub clase: String,
    pub nombre: Option<String>,
    pub xp: i64,
    pub estado: String,
    pub proyecto_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Tarea {
    pub id: i64,
    pub clase: String,
    pub estado: String,
    pub asignada_a: Option<String>,
    pub dominio: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Evento {
    pub tipo: String,
    pub texto: String,
}

pub fn asegurar(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS proyectos (
           id TEXT PRIMARY KEY,
           nombre TEXT NOT NULL UNIQUE,
           creado_en INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS agentes (
           id TEXT PRIMARY KEY,
           clase TEXT NOT NULL,
           nombre TEXT,
           xp INTEGER NOT NULL DEFAULT 0,
           estado TEXT NOT NULL,
           creador TEXT NOT NULL,
           proyecto_id TEXT,
           celda INTEGER,
           motor TEXT NOT NULL,
           instrucciones TEXT NOT NULL,
           atributos TEXT NOT NULL,
           exitos INTEGER NOT NULL DEFAULT 0,
           fallos INTEGER NOT NULL DEFAULT 0,
           racha_fallos INTEGER NOT NULL DEFAULT 0,
           creado_en INTEGER NOT NULL,
           ultima_corrida INTEGER
         );
         CREATE TABLE IF NOT EXISTS lapidas (
           id TEXT PRIMARY KEY,
           clase TEXT NOT NULL,
           nombre TEXT,
           xp INTEGER NOT NULL,
           especializacion TEXT,
           causa TEXT NOT NULL,
           ficha TEXT NOT NULL,
           retirado_en INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS tareas (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           tipo TEXT NOT NULL,
           clase TEXT NOT NULL,
           proyecto_id TEXT,
           dominio TEXT,
           payload TEXT NOT NULL,
           estado TEXT NOT NULL,
           asignada_a TEXT,
           asignada_por TEXT,
           publicada_por TEXT NOT NULL,
           pipeline TEXT,
           etapa INTEGER,
           corpus_id INTEGER,
           intentos INTEGER NOT NULL DEFAULT 0,
           resultado TEXT,
           error TEXT,
           creada_en INTEGER NOT NULL,
           actualizada_en INTEGER NOT NULL
         );
         CREATE INDEX IF NOT EXISTS tareas_estado ON tareas(estado, clase);
         CREATE TABLE IF NOT EXISTS auditoria (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           tarea_id INTEGER,
           agente_id TEXT NOT NULL,
           input TEXT,
           decision TEXT,
           output TEXT,
           ok INTEGER NOT NULL,
           dominio TEXT,
           en INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS cronica (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           tick INTEGER NOT NULL,
           tipo TEXT NOT NULL,
           texto TEXT NOT NULL,
           en INTEGER NOT NULL
         );",
    )?;
    Ok(())
}

pub fn forjar(conn: &Connection, clase: &str, proyecto_id: Option<&str>) -> Result<Ficha> {
    if clase == "omnivoro" || clase == "omnívoro" {
        return Err(Error("Mastropiero no se forja: el Omnívoro es la liga entera, no una ficha.".into()));
    }
    let sigla = sigla_de(clase)?;
    let motor = if clase == "ejecutivo" { "funcion:eco" } else { "local" };
    let id = designacion(conn, sigla)?;
    let ahora = ahora_ms();
    conn.execute(
        "INSERT INTO agentes (id, clase, estado, creador, proyecto_id, motor, instrucciones, atributos, creado_en)
         VALUES (?1, ?2, 'prueba', 'operador', ?3, ?4, ?5, '{}', ?6)",
        params![id, clase, proyecto_id, motor, format!("Sos un {clase}."), ahora],
    )?;
    conn.execute(
        "INSERT INTO misiones (personaje, asignada_por, nivel, titulo, estado, creada_por, creada_en)
         VALUES (?1, 'operador', 'principal', ?2, 'activa', 'operador', ?3)",
        params![format!("agente:{id}"), format!("Producir como {clase}"), ahora],
    )?;
    leer_ficha(conn, &id)
}

pub fn proyecto(conn: &Connection, nombre: &str) -> Result<(String, Ficha)> {
    let id = slug(nombre);
    if id.is_empty() {
        return Err(Error("Nombre de proyecto vacío.".into()));
    }
    conn.execute(
        "INSERT INTO proyectos (id, nombre, creado_en) VALUES (?1, ?2, ?3)",
        params![id, nombre.trim(), ahora_ms()],
    )?;
    let gerente = forjar(conn, "gerente", Some(&id))?;
    Ok((id, gerente))
}

pub fn publicar(conn: &Connection, clase: &str, texto: &str, dominio: Option<&str>) -> Result<Tarea> {
    if clase == "omnivoro" {
        return Err(Error("Nadie le asigna tareas a Mastropiero.".into()));
    }
    sigla_de(clase)?;
    let ahora = ahora_ms();
    conn.execute(
        "INSERT INTO tareas (tipo, clase, dominio, payload, estado, publicada_por, creada_en, actualizada_en)
         VALUES (?1, ?1, ?2, ?3, 'pendiente', 'operador', ?4, ?4)",
        params![clase, dominio, serde_json::to_string(&json!({"texto": texto})).unwrap_or_else(|_| "{}".into()), ahora],
    )?;
    leer_tarea(conn, conn.last_insert_rowid())
}

pub fn roster(conn: &Connection) -> Result<Vec<Ficha>> {
    let mut stmt = conn.prepare(
        "SELECT id, clase, nombre, xp, estado, proyecto_id FROM agentes ORDER BY xp DESC, id",
    )?;
    let filas = stmt.query_map([], fila_ficha)?;
    let mut out = Vec::new();
    for fila in filas {
        out.push(fila?);
    }
    Ok(out)
}

pub fn tareas(conn: &Connection) -> Result<Vec<Tarea>> {
    let mut stmt = conn.prepare(
        "SELECT id, clase, estado, asignada_a, dominio FROM tareas ORDER BY id DESC LIMIT 40",
    )?;
    let filas = stmt.query_map([], fila_tarea)?;
    let mut out = Vec::new();
    for fila in filas {
        out.push(fila?);
    }
    Ok(out)
}

pub fn tick(conn: &Connection) -> Result<Vec<Evento>> {
    let ahora = ahora_ms();
    let mut eventos = Vec::new();
    purgar(conn, ahora, &mut eventos)?;
    repartir(conn, &mut eventos)?;
    correr(conn, &mut eventos)?;
    let n = numero(conn)? + 1;
    if eventos.is_empty() {
        conn.execute(
            "INSERT INTO cronica (tick, tipo, texto, en) VALUES (?1, 'quieto', 'tick sin novedades', ?2)",
            params![n, ahora],
        )?;
    }
    for evento in &eventos {
        conn.execute(
            "INSERT INTO cronica (tick, tipo, texto, en) VALUES (?1, ?2, ?3, ?4)",
            params![n, evento.tipo, evento.texto, ahora],
        )?;
    }
    Ok(eventos)
}

pub fn especializacion(conn: &Connection, agente: &str) -> Result<Option<String>> {
    let fila = conn
        .query_row(
            "SELECT dominio, COUNT(*) AS n FROM auditoria
             WHERE agente_id = ?1 AND ok = 1 AND dominio IS NOT NULL AND tarea_id IS NOT NULL
             GROUP BY dominio ORDER BY n DESC, dominio LIMIT 1",
            [agente],
            |f| Ok((f.get::<_, String>(0)?, f.get::<_, i64>(1)?)),
        )
        .optional()?;
    Ok(fila.and_then(|(dominio, n)| if n >= MIN_ESPECIALIDAD { Some(dominio) } else { None }))
}

fn purgar(conn: &Connection, ahora: i64, eventos: &mut Vec<Evento>) -> Result<()> {
    let limite = ahora - DIAS_SIN_CORRER * DIA_MS;
    let mut stmt = conn.prepare(
        "SELECT id FROM agentes WHERE ultima_corrida IS NOT NULL AND ultima_corrida < ?1",
    )?;
    let ids: Vec<String> = stmt.query_map([limite], |f| f.get(0))?.collect::<std::result::Result<_, _>>()?;
    for id in ids {
        retirar(conn, &id, "siete días sin correr")?;
        eventos.push(Evento { tipo: "retirado".into(), texto: format!("{id} se retiró: siete días sin correr") });
    }
    Ok(())
}

fn repartir(conn: &Connection, eventos: &mut Vec<Evento>) -> Result<()> {
    let mut stmt = conn.prepare("SELECT id, clase, estado, asignada_a, dominio FROM tareas WHERE estado = 'pendiente' ORDER BY id")?;
    let pendientes: Vec<Tarea> = stmt.query_map([], fila_tarea)?.collect::<std::result::Result<_, _>>()?;
    let mut carga: HashMap<String, i64> = HashMap::new();
    for tarea in pendientes {
        let Some(agente) = elegir(conn, &tarea, &carga)? else {
            eventos.push(Evento { tipo: "vacante".into(), texto: format!("la tarea {} no tiene candidato", tarea.id) });
            continue;
        };
        let cambios = conn.execute(
            "UPDATE tareas SET estado = 'asignada', asignada_a = ?1, asignada_por = 'mastropiero', actualizada_en = ?2
             WHERE id = ?3 AND estado = 'pendiente'",
            params![agente.id, ahora_ms(), tarea.id],
        )?;
        if cambios == 1 {
            *carga.entry(agente.id.clone()).or_insert(0) += 1;
            conn.execute(
                "INSERT INTO auditoria (tarea_id, agente_id, decision, ok, dominio, en) VALUES (?1, ?2, ?3, 1, ?4, ?5)",
                params![tarea.id, agente.id, "asigna", tarea.dominio, ahora_ms()],
            )?;
            conn.execute("UPDATE agentes SET xp = xp + ?1 WHERE id = ?2", params![XP_ASIGNACION, agente.id])?;
            eventos.push(Evento { tipo: "asigna".into(), texto: format!("{} toma la tarea {}", agente.id, tarea.id) });
        }
    }
    Ok(())
}

fn elegir(conn: &Connection, tarea: &Tarea, carga: &HashMap<String, i64>) -> Result<Option<Ficha>> {
    let mut stmt = conn.prepare(
        "SELECT id, clase, nombre, xp, estado, proyecto_id FROM agentes WHERE clase = ?1 AND estado != 'banca'",
    )?;
    let candidatos: Vec<Ficha> = stmt.query_map([&tarea.clase], fila_ficha)?.collect::<std::result::Result<_, _>>()?;
    let mut mejor: Option<(Ficha, i64)> = None;
    for ficha in candidatos {
        let mut score = nivel_de(ficha.xp) * 2;
        if ficha.estado == "prueba" {
            score += 4;
        }
        if let Some(esp) = especializacion(conn, &ficha.id)? {
            if tarea.dominio.as_deref() == Some(esp.as_str()) {
                score += 3;
            }
        }
        score -= carga.get(&ficha.id).copied().unwrap_or(0) * 3;
        if mejor.as_ref().map(|(_, s)| score > *s).unwrap_or(true) {
            mejor = Some((ficha, score));
        }
    }
    Ok(mejor.map(|(ficha, _)| ficha))
}

fn correr(conn: &Connection, eventos: &mut Vec<Evento>) -> Result<()> {
    let fichas = roster(conn)?;
    for ficha in fichas {
        let ritmo = ritmo_de(&ficha.clase);
        let mut stmt = conn.prepare(
            "SELECT id FROM tareas WHERE asignada_a = ?1 AND estado = 'asignada' ORDER BY id LIMIT ?2",
        )?;
        let ids: Vec<i64> = stmt
            .query_map(params![ficha.id, ritmo], |f| f.get(0))?
            .collect::<std::result::Result<_, _>>()?;
        for id in ids {
            match salida_local(conn, id, &ficha.clase)? {
                Ok(salida) => {
                    if let Some(motivo) = contrato(&ficha.clase, &salida) {
                        fallar(conn, id, &ficha, &motivo, eventos)?;
                    } else {
                        conn.execute(
                            "UPDATE tareas SET estado = 'hecha', resultado = ?1, error = NULL, intentos = intentos + 1, actualizada_en = ?2 WHERE id = ?3",
                            params![salida.to_string(), ahora_ms(), id],
                        )?;
                        conn.execute(
                            "UPDATE agentes SET exitos = exitos + 1, racha_fallos = 0, xp = xp + ?1, ultima_corrida = ?2 WHERE id = ?3",
                            params![XP_EXITO, ahora_ms(), ficha.id],
                        )?;
                        anotar(conn, id, &ficha.id, true, Some(&salida))?;
                        promover(conn, &ficha.id, eventos)?;
                        eventos.push(Evento { tipo: "corre".into(), texto: format!("{} cerró la tarea {id}", ficha.id) });
                    }
                }
                Err(motivo) => fallar(conn, id, &ficha, &motivo, eventos)?,
            }
        }
    }
    Ok(())
}

fn fallar(conn: &Connection, tarea: i64, ficha: &Ficha, motivo: &str, eventos: &mut Vec<Evento>) -> Result<()> {
    let intentos: i64 = conn.query_row("SELECT intentos FROM tareas WHERE id = ?1", [tarea], |f| f.get(0))?;
    let reintentar = intentos + 1 < temple_de(&ficha.clase);
    conn.execute(
        "UPDATE tareas SET estado = ?1, asignada_a = CASE WHEN ?2 THEN NULL ELSE asignada_a END,
            error = ?3, intentos = intentos + 1, actualizada_en = ?4 WHERE id = ?5",
        params![if reintentar { "pendiente" } else { "fallida" }, reintentar, motivo, ahora_ms(), tarea],
    )?;
    conn.execute(
        "UPDATE agentes SET fallos = fallos + 1, racha_fallos = racha_fallos + 1, ultima_corrida = ?1 WHERE id = ?2",
        params![ahora_ms(), ficha.id],
    )?;
    anotar(conn, tarea, &ficha.id, false, None)?;
    let (estado, fallos, racha): (String, i64, i64) = conn.query_row(
        "SELECT estado, fallos, racha_fallos FROM agentes WHERE id = ?1",
        [&ficha.id],
        |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?)),
    )?;
    if estado == "prueba" && fallos >= PRUEBA_FALLOS {
        retirar(conn, &ficha.id, "tres fallos en prueba")?;
        eventos.push(Evento { tipo: "retirado".into(), texto: format!("{} se retiró en prueba", ficha.id) });
    } else if estado == "activo" && racha >= RACHA_BANCA {
        conn.execute("UPDATE agentes SET estado = 'banca', racha_fallos = 0 WHERE id = ?1", [&ficha.id])?;
        conn.execute(
            "UPDATE tareas SET estado = 'pendiente', asignada_a = NULL, actualizada_en = ?1 WHERE asignada_a = ?2 AND estado = 'asignada'",
            params![ahora_ms(), ficha.id],
        )?;
        eventos.push(Evento { tipo: "banca".into(), texto: format!("{} fue a la banca", ficha.id) });
    } else {
        eventos.push(Evento { tipo: "falla".into(), texto: format!("{} falló la tarea {tarea}: {motivo}", ficha.id) });
    }
    Ok(())
}

fn promover(conn: &Connection, id: &str, eventos: &mut Vec<Evento>) -> Result<()> {
    let ficha = leer_ficha(conn, id)?;
    if ficha.estado == "prueba" && exitos(conn, id)? >= PRUEBA_EXITOS {
        conn.execute("UPDATE agentes SET estado = 'activo' WHERE id = ?1", [id])?;
        eventos.push(Evento { tipo: "promovido".into(), texto: format!("{id} pasó a activo") });
    }
    Ok(())
}

fn retirar(conn: &Connection, id: &str, causa: &str) -> Result<()> {
    let ficha = leer_ficha(conn, id)?;
    let esp = especializacion(conn, id)?;
    conn.execute(
        "INSERT INTO lapidas (id, clase, nombre, xp, especializacion, causa, ficha, retirado_en)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![ficha.id, ficha.clase, ficha.nombre, ficha.xp, esp, causa, ficha.id, ahora_ms()],
    )?;
    conn.execute("DELETE FROM agentes WHERE id = ?1", [id])?;
    conn.execute(
        "UPDATE tareas SET estado = 'pendiente', asignada_a = NULL, actualizada_en = ?1 WHERE asignada_a = ?2 AND estado = 'asignada'",
        params![ahora_ms(), id],
    )?;
    Ok(())
}

fn salida_local(conn: &Connection, tarea: i64, clase: &str) -> Result<std::result::Result<Value, String>> {
    let payload: String = conn.query_row("SELECT payload FROM tareas WHERE id = ?1", [tarea], |f| f.get(0))?;
    let texto = serde_json::from_str::<Value>(&payload)
        .ok()
        .and_then(|v| v.get("texto").and_then(Value::as_str).map(str::to_string))
        .unwrap_or_default();
    let salida = match clase {
        "buscador" => {
            let piezas = crate::corpus::buscar(conn, &texto, 3)?;
            if piezas.is_empty() {
                return Ok(Err("sin citas: un buscador no responde sin fuente".into()));
            }
            json!({"respuesta": piezas[0].titulo, "citas": piezas.iter().map(|p| p.id).collect::<Vec<_>>()})
        }
        "generativo" => {
            if texto.trim().is_empty() {
                return Ok(Err("falta \"texto\"".into()));
            }
            json!({"texto": texto})
        }
        "gerente" => json!({"decision": "reparte por la casa"}),
        "clasificador" => json!({"etiquetas": [texto]}),
        _ => return Ok(Err(format!("el motor local no cubre la clase {clase}"))),
    };
    Ok(Ok(salida))
}

fn contrato(clase: &str, salida: &Value) -> Option<String> {
    let texto = |v: Option<&Value>| v.and_then(Value::as_str).map(|s| !s.trim().is_empty()).unwrap_or(false);
    match clase {
        "buscador" => {
            if !texto(salida.get("respuesta")) {
                Some("falta \"respuesta\"".into())
            } else if salida.get("citas").and_then(Value::as_array).map(|a| a.is_empty()).unwrap_or(true) {
                Some("sin citas: un buscador no responde sin fuente".into())
            } else {
                None
            }
        }
        "generativo" => if texto(salida.get("texto")) { None } else { Some("falta \"texto\"".into()) },
        "gerente" => if texto(salida.get("decision")) { None } else { Some("falta \"decision\"".into()) },
        "clasificador" => {
            if salida.get("etiquetas").and_then(Value::as_array).map(|a| !a.is_empty()).unwrap_or(false) {
                None
            } else {
                Some("sin etiquetas".into())
            }
        }
        _ => Some(format!("contrato sin motor para {clase}")),
    }
}

fn anotar(conn: &Connection, tarea: i64, agente: &str, ok: bool, salida: Option<&Value>) -> Result<()> {
    let dominio: Option<String> = conn
        .query_row("SELECT dominio FROM tareas WHERE id = ?1", [tarea], |f| f.get(0))
        .optional()?;
    conn.execute(
        "INSERT INTO auditoria (tarea_id, agente_id, output, ok, dominio, en) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![tarea, agente, salida.map(|v| v.to_string()), ok, dominio, ahora_ms()],
    )?;
    Ok(())
}

fn designacion(conn: &Connection, sigla: &str) -> Result<String> {
    let like = format!("{sigla}-%");
    let n: Option<i64> = conn.query_row(
        "SELECT MAX(CAST(SUBSTR(id, 5) AS INTEGER)) FROM (
           SELECT id FROM agentes WHERE id LIKE ?1 UNION ALL SELECT id FROM lapidas WHERE id LIKE ?1)",
        [&like],
        |f| f.get(0),
    )?;
    Ok(format!("{sigla}-{:04}", n.unwrap_or(0) + 1))
}

fn sigla_de(clase: &str) -> Result<&'static str> {
    Ok(match clase {
        "generativo" => "GEN",
        "ejecutivo" => "EJE",
        "gerente" => "GER",
        "buscador" => "BUS",
        "crawler" => "CRA",
        "vectorizador" => "VEC",
        "clasificador" => "CLA",
        "extractor" => "EXT",
        "auditor" => "AUD",
        otro => return Err(Error(format!("Clase desconocida: {otro}"))),
    })
}

fn ritmo_de(clase: &str) -> i64 {
    match clase {
        "buscador" | "crawler" | "ejecutivo" | "extractor" => 2,
        "vectorizador" => 4,
        "clasificador" => 3,
        _ => 1,
    }
}

fn temple_de(clase: &str) -> i64 {
    match clase {
        "ejecutivo" | "crawler" | "extractor" | "gerente" => 2,
        "generativo" | "buscador" | "clasificador" => 1,
        _ => 1,
    }
}

fn nivel_de(xp: i64) -> i64 {
    let mut n = 1;
    while n < 6 && xp >= 50 * n * n {
        n += 1;
    }
    n
}

fn numero(conn: &Connection) -> Result<i64> {
    Ok(conn.query_row("SELECT COALESCE(MAX(tick), 0) FROM cronica", [], |f| f.get(0))?)
}

fn exitos(conn: &Connection, id: &str) -> Result<i64> {
    Ok(conn.query_row("SELECT exitos FROM agentes WHERE id = ?1", [id], |f| f.get(0))?)
}

fn leer_ficha(conn: &Connection, id: &str) -> Result<Ficha> {
    conn.query_row(
        "SELECT id, clase, nombre, xp, estado, proyecto_id FROM agentes WHERE id = ?1",
        [id],
        fila_ficha,
    )
    .optional()?
    .ok_or_else(|| Error(format!("No existe {id}.")))
}

fn leer_tarea(conn: &Connection, id: i64) -> Result<Tarea> {
    conn.query_row(
        "SELECT id, clase, estado, asignada_a, dominio FROM tareas WHERE id = ?1",
        [id],
        fila_tarea,
    )
    .optional()?
    .ok_or_else(|| Error(format!("No existe la tarea {id}.")))
}

fn fila_ficha(fila: &rusqlite::Row<'_>) -> rusqlite::Result<Ficha> {
    Ok(Ficha {
        id: fila.get(0)?,
        clase: fila.get(1)?,
        nombre: fila.get(2)?,
        xp: fila.get(3)?,
        estado: fila.get(4)?,
        proyecto_id: fila.get(5)?,
    })
}

fn fila_tarea(fila: &rusqlite::Row<'_>) -> rusqlite::Result<Tarea> {
    Ok(Tarea {
        id: fila.get(0)?,
        clase: fila.get(1)?,
        estado: fila.get(2)?,
        asignada_a: fila.get(3)?,
        dominio: fila.get(4)?,
    })
}

fn slug(nombre: &str) -> String {
    nombre
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' => 'u',
            'ñ' => 'n',
            otro => otro,
        })
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .trim_matches('-')
        .to_string()
}
