//! Captura: cuaderno, YouTube, la puerta y el clasificador. Los servicios de afuera se llaman, no se reescriben.

use rusqlite::{params, Connection, OptionalExtension};

use crate::{ahora_ms, corpus, validar, Error, Result};

pub const TIPOS: &[&str] = &[
    "comida", "ejercicio", "sueno", "peso", "gasto", "ingreso", "aprendizaje", "manuscrito", "audio", "foto",
];

pub fn hoja(conn: &Connection, texto: &str, origen: &str) -> Result<i64> {
    let origen = if ["tableta", "foto", "voz"].contains(&origen) { origen } else { "tableta" };
    let vacio = texto.trim().is_empty();
    if origen != "foto" && vacio {
        return Err(Error("La hoja está vacía.".into()));
    }
    let estado = if origen == "foto" && vacio { "pendiente_vision" } else { "lista" };
    conn.execute(
        "INSERT INTO hojas (texto, origen, estado, creada_en) VALUES (?1, ?2, ?3, ?4)",
        params![texto.trim(), origen, estado, ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn tanda(conn: &Connection, texto: &str) -> Result<i64> {
    let texto = texto.trim();
    if texto.is_empty() {
        return Err(Error("La tanda está vacía.".into()));
    }
    conn.execute(
        "INSERT INTO tandas (texto, estado, creada_en) VALUES (?1, 'aviso', ?2)",
        params![texto, ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn clasificar(conn: &Connection, texto: &str, origen: &str) -> Result<(i64, String)> {
    if origen == "foto" && texto.trim().is_empty() {
        let id = insertar(conn, "", "foto", "pendiente_vision", "", 0)?;
        return Ok((id, "foto".into()));
    }
    let tipo = tipo_de(texto).ok_or_else(|| Error("No sé qué es esta captura.".into()))?;
    let confianza = 0.9;
    if tipo == "otro" || confianza < umbral(conn) {
        let id = insertar(conn, texto.trim(), tipo, "pendiente", "", 0)?;
        return Ok((id, tipo.into()));
    }
    let (tabla, ref_id) = efecto(conn, tipo, texto)?;
    let id = insertar(conn, texto.trim(), tipo, "aplicada", &tabla, ref_id)?;
    validar::decision(
        conn,
        "captura",
        &id.to_string(),
        "auto",
        &serde_json::json!({"tabla": tabla, "ref": ref_id}),
    )?;
    Ok((id, tipo.into()))
}

fn umbral(conn: &Connection) -> f64 {
    let modo: String = conn
        .query_row("SELECT valor FROM ajustes WHERE clave = 'captura_modo'", [], |f| f.get(0))
        .unwrap_or_default();
    if modo == "manual" || modo == "sombra" {
        return 2.0;
    }
    0.7
}

pub fn deshacer(conn: &Connection, id: i64) -> Result<()> {
    let (estado, tabla, ref_id): (String, String, i64) = conn
        .query_row(
            "SELECT estado, ref_tabla, ref_id FROM capturas WHERE id = ?1",
            [id],
            |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?)),
        )
        .optional()?
        .ok_or_else(|| Error(format!("No existe la captura {id}.")))?;
    if estado == "deshecha" {
        return Ok(());
    }
    match tabla.as_str() {
        "movimientos" => {
            conn.execute("DELETE FROM movimientos WHERE id = ?1", [ref_id])?;
        }
        "salud" => {
            conn.execute("DELETE FROM salud WHERE id = ?1", [ref_id])?;
        }
        "suenos" => {
            conn.execute("DELETE FROM suenos WHERE id = ?1", [ref_id])?;
        }
        "corpus" => {
            conn.execute("UPDATE corpus SET estado = 'retirada' WHERE id = ?1", [ref_id])?;
        }
        "hojas" => {
            conn.execute("DELETE FROM hojas WHERE id = ?1", [ref_id])?;
        }
        "practicas" => {
            conn.execute("DELETE FROM practicas WHERE id = ?1", [ref_id])?;
        }
        _ => {}
    }
    conn.execute("UPDATE capturas SET estado = 'deshecha' WHERE id = ?1", [id])?;
    validar::decision(
        conn,
        "captura",
        &id.to_string(),
        "deshecha",
        &serde_json::json!({"tabla": tabla, "ref": ref_id}),
    )?;
    Ok(())
}

pub fn encolar_youtube(conn: &Connection, url: &str) -> Result<i64> {
    let url = url.trim();
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err(Error("El video necesita una URL.".into()));
    }
    if let Some(id) = conn
        .query_row("SELECT id FROM youtube_cola WHERE url = ?1", [url], |f| f.get(0))
        .optional()?
    {
        return Ok(id);
    }
    conn.execute(
        "INSERT INTO youtube_cola (url, estado, intentos, transcripcion, creada_en) VALUES (?1, 'pendiente', 0, '', ?2)",
        params![url, ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn tick_youtube(conn: &Connection) -> Result<usize> {
    let mut stmt = conn.prepare(
        "SELECT id, intentos FROM youtube_cola WHERE estado IN ('pendiente', 'reintento') ORDER BY id",
    )?;
    let filas: Vec<(i64, i64)> = stmt.query_map([], |f| Ok((f.get(0)?, f.get(1)?)))?.collect::<std::result::Result<_, _>>()?;
    for (id, intentos) in &filas {
        let siguiente = intentos + 1;
        if siguiente >= 3 {
            conn.execute(
                "UPDATE youtube_cola SET intentos = ?1, estado = 'agotada', transcripcion = 'sin transcripción todavía' WHERE id = ?2",
                params![siguiente, id],
            )?;
        } else {
            conn.execute(
                "UPDATE youtube_cola SET intentos = ?1, estado = 'reintento', transcripcion = 'sin transcripción todavía' WHERE id = ?2",
                params![siguiente, id],
            )?;
        }
    }
    Ok(filas.len())
}

pub fn censo_canal(conn: &Connection, canal: &str, args: &serde_json::Value) -> Result<i64> {
    let canal = canal.trim();
    if canal.is_empty() {
        return Err(Error("Falta el canal.".into()));
    }
    validar::exigir(conn, "youtube_censo", args)?;
    conn.execute(
        "INSERT INTO youtube_canales (canal, estado, creada_en) VALUES (?1, 'autorizado', ?2)",
        params![canal, ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn musica(conn: &Connection, origen: &str, titulo: &str) -> Result<i64> {
    let origen = if origen == "api" { "api" } else { "takeout" };
    let titulo = titulo.trim();
    if titulo.is_empty() {
        return Err(Error("La pista no tiene título.".into()));
    }
    if let Some(id) = conn
        .query_row(
            "SELECT id FROM musica WHERE origen = ?1 AND titulo = ?2",
            params![origen, titulo],
            |f| f.get(0),
        )
        .optional()?
    {
        return Ok(id);
    }
    conn.execute(
        "INSERT INTO musica (origen, titulo, creada_en) VALUES (?1, ?2, ?3)",
        params![origen, titulo, ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn puerta(conn: &Connection, canal: &str, tipo: &str, texto: &str) -> Result<(i64, String)> {
    let canal = if canal == "whatsapp" { "whatsapp" } else { "telegram" };
    let tipo = if ["texto", "foto", "audio", "link"].contains(&tipo) { tipo } else { "texto" };
    let (destino, destino_id): (String, i64) = match tipo {
        "link" => {
            let pieza = corpus::ingerir(conn, "Link", texto, "primaria")?;
            ("corpus".into(), pieza.id)
        }
        "audio" => ("puerta".into(), 0),
        "foto" => {
            let (id, _) = clasificar(conn, texto, "foto")?;
            ("capturas".into(), id)
        }
        _ => {
            if texto.trim().starts_with("http://") || texto.trim().starts_with("https://") {
                let pieza = corpus::ingerir(conn, "Link", texto, "primaria")?;
                ("corpus".into(), pieza.id)
            } else if let Ok((id, _)) = clasificar(conn, texto, "frase") {
                ("capturas".into(), id)
            } else {
                let pieza = corpus::ingerir(conn, "Puerta", texto, "primaria")?;
                ("corpus".into(), pieza.id)
            }
        }
    };
    conn.execute(
        "INSERT INTO puerta (canal, tipo, texto, destino, destino_id, creada_en) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![canal, tipo, texto.trim(), destino, destino_id, ahora_ms()],
    )?;
    let id = conn.last_insert_rowid();
    let destino: String = conn.query_row("SELECT destino FROM puerta WHERE id = ?1", [id], |f| f.get(0))?;
    Ok((id, destino))
}

pub fn responder(conn: &Connection, id: i64, texto: &str) -> Result<()> {
    let fila: Option<(String, i64)> = conn
        .query_row(
            "SELECT destino, destino_id FROM puerta WHERE id = ?1",
            [id],
            |f| Ok((f.get(0)?, f.get(1)?)),
        )
        .optional()?;
    let Some((destino, destino_id)) = fila else {
        return Err(Error(format!("No está el mensaje {id} de la puerta.")));
    };
    conn.execute("UPDATE puerta SET correccion = ?1 WHERE id = ?2", params![texto.trim(), id])?;
    if destino == "capturas" && destino_id > 0 {
        deshacer(conn, destino_id)?;
    }
    if texto.trim().chars().count() >= 4 {
        let _ = clasificar(conn, texto, "correccion");
    }
    Ok(())
}

fn tipo_de(texto: &str) -> Option<&'static str> {
    let n = texto.to_lowercase();
    if n.contains("soñé") || n.contains("sone") || n.contains("soñe") {
        return Some("sueno");
    }
    if n.contains("peso") || n.contains(" kg") || n.contains("kg ") {
        return Some("peso");
    }
    if n.contains("gast") || n.contains("pagué") || n.contains("pague") {
        return Some("gasto");
    }
    if n.contains("cobr") || n.contains("ingreso") || n.contains("me pagaron") {
        return Some("ingreso");
    }
    if n.contains("corr") || n.contains("entren") || n.contains("ejercicio") {
        return Some("ejercicio");
    }
    if n.contains("comí") || n.contains("comi") || n.contains("almuerzo") || n.contains("cena") || n.contains("desayuno") {
        return Some("comida");
    }
    if n.contains("aprend") {
        return Some("aprendizaje");
    }
    if n.contains("página") || n.contains("pagina") || n.contains("manuscrito") {
        return Some("manuscrito");
    }
    None
}

fn efecto(conn: &Connection, tipo: &str, texto: &str) -> Result<(String, i64)> {
    let fecha = crate::fecha_local();
    match tipo {
        "gasto" | "ingreso" => {
            let id = crate::finanzas::movimiento(conn, &fecha, tipo, &monto_de(texto), texto.trim(), "captura")?;
            Ok(("movimientos".into(), id))
        }
        "comida" | "ejercicio" | "peso" | "sueno" => {
            conn.execute(
                "INSERT INTO salud (fecha, tipo, valor, creada_en) VALUES (?1, ?2, ?3, ?4)",
                params![fecha, tipo, texto.trim(), ahora_ms()],
            )?;
            Ok(("salud".into(), conn.last_insert_rowid()))
        }
        "aprendizaje" => {
            conn.execute(
                "INSERT INTO practicas (fecha, texto, creada_en) VALUES (?1, ?2, ?3)",
                params![fecha, texto.trim(), ahora_ms()],
            )?;
            Ok(("practicas".into(), conn.last_insert_rowid()))
        }
        "manuscrito" | "pagina" => {
            let id = hoja(conn, texto, "foto")?;
            Ok(("hojas".into(), id))
        }
        _ => Ok((String::new(), 0)),
    }
}

fn monto_de(texto: &str) -> String {
    let mut numero = String::new();
    for c in texto.chars() {
        if c.is_ascii_digit() || c == '.' || c == ',' {
            numero.push(if c == ',' { '.' } else { c });
        } else if !numero.is_empty() {
            break;
        }
    }
    if numero.is_empty() { "0".into() } else { numero }
}

fn insertar(conn: &Connection, texto: &str, tipo: &str, estado: &str, tabla: &str, ref_id: i64) -> Result<i64> {
    conn.execute(
        "INSERT INTO capturas (texto, tipo, estado, ref_tabla, ref_id, creada_en) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![texto, tipo, estado, tabla, ref_id, ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}
