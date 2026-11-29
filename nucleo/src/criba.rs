//! Criba de piezas, La Mano, el experimentador y la Criba del 72. La Mano no llama a un modelo.

use rusqlite::{params, Connection};

use crate::{ahora_ms, Error, Result};

pub fn votar(conn: &Connection, pieza: i64, peso: i64) -> Result<i64> {
    if peso == 0 {
        descartar(conn, pieza)?;
        return Ok(0);
    }
    if !(1..=12).contains(&peso) {
        return Err(Error("El peso de la criba va de 1 a 12.".into()));
    }
    conn.execute(
        "UPDATE criba_votos SET estado = 'superado' WHERE pieza_id = ?1 AND estado = 'vigente'",
        [pieza],
    )?;
    conn.execute(
        "INSERT INTO criba_votos (pieza_id, peso, estado, creada_en) VALUES (?1, ?2, 'vigente', ?3)",
        params![pieza, peso, ahora_ms()],
    )?;
    conn.execute("UPDATE corpus SET peso = ?1 WHERE id = ?2", params![peso, pieza])?;
    heredar_hermanas(conn, pieza, peso)?;
    Ok(conn.last_insert_rowid())
}

pub fn deshacer_ultima(conn: &Connection, pieza: i64) -> Result<()> {
    let id: Option<i64> = conn
        .query_row(
            "SELECT id FROM criba_votos WHERE pieza_id = ?1 AND estado = 'vigente' ORDER BY id DESC LIMIT 1",
            [pieza],
            |f| f.get(0),
        )
        .ok();
    let Some(id) = id else {
        return Ok(());
    };
    conn.execute("UPDATE criba_votos SET estado = 'deshecho' WHERE id = ?1", [id])?;
    let previo: Option<i64> = conn
        .query_row(
            "SELECT peso FROM criba_votos WHERE pieza_id = ?1 AND estado = 'superado' ORDER BY id DESC LIMIT 1",
            [pieza],
            |f| f.get(0),
        )
        .ok();
    if let Some(previo) = previo {
        conn.execute(
            "UPDATE criba_votos SET estado = 'vigente' WHERE pieza_id = ?1 AND peso = ?2 AND estado = 'superado'",
            params![pieza, previo],
        )?;
        conn.execute("UPDATE corpus SET peso = ?1 WHERE id = ?2", params![previo, pieza])?;
    } else {
        conn.execute("UPDATE corpus SET peso = NULL WHERE id = ?1", [pieza])?;
    }
    Ok(())
}

fn heredar_hermanas(conn: &Connection, pieza: i64, peso: i64) -> Result<()> {
    let fila: Option<(String, String, String)> = conn
        .query_row(
            "SELECT fuente, titulo, nivel FROM corpus WHERE id = ?1",
            [pieza],
            |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?)),
        )
        .ok();
    let Some((fuente, titulo, nivel)) = fila else { return Ok(()) };
    if nivel != "investigacion" {
        return Ok(());
    }
    let mut stmt = conn.prepare(
        "SELECT id FROM corpus WHERE fuente = ?1 AND titulo = ?2 AND id != ?3 AND estado != 'retirada' AND peso IS NULL",
    )?;
    let hermanas: Vec<i64> = stmt
        .query_map(params![fuente, titulo, pieza], |f| f.get(0))?
        .collect::<std::result::Result<_, _>>()?;
    for hermana in hermanas {
        conn.execute(
            "INSERT INTO criba_votos (pieza_id, peso, estado, origen_pieza, creada_en) VALUES (?1, ?2, 'vigente', ?3, ?4)",
            params![hermana, peso, pieza, ahora_ms()],
        )?;
        conn.execute("UPDATE corpus SET peso = ?1 WHERE id = ?2", params![peso, hermana])?;
    }
    Ok(())
}

pub fn heredar(conn: &Connection, nueva: i64, vieja: i64) -> Result<Option<i64>> {
    let peso: Option<i64> = conn
        .query_row(
            "SELECT peso FROM criba_votos WHERE pieza_id = ?1 AND estado = 'vigente' ORDER BY id DESC LIMIT 1",
            [vieja],
            |f| f.get(0),
        )
        .ok();
    let Some(peso) = peso else { return Ok(None) };
    conn.execute(
        "INSERT INTO criba_votos (pieza_id, peso, estado, origen_pieza, creada_en) VALUES (?1, ?2, 'vigente', ?3, ?4)",
        params![nueva, peso, vieja, ahora_ms()],
    )?;
    Ok(Some(peso))
}

pub fn descartar(conn: &Connection, pieza: i64) -> Result<()> {
    conn.execute("UPDATE corpus SET peso = 0 WHERE id = ?1", [pieza])?;
    conn.execute(
        "UPDATE criba_votos SET estado = 'descartado' WHERE pieza_id = ?1 AND estado = 'vigente'",
        [pieza],
    )?;
    Ok(())
}

pub fn jugar(conn: &Connection, quantomo: i64, gesto: &str, peso: Option<i64>) -> Result<i64> {
    let gesto = gesto.trim();
    if !matches!(gesto, "peso" | "descartar" | "choca") {
        return Err(Error("El gesto de la Mano es peso, descartar o choca.".into()));
    }
    let (etapa, peso_antes): (String, Option<i64>) = conn.query_row(
        "SELECT estado, peso FROM quantomos WHERE id = ?1",
        [quantomo],
        |f| Ok((f.get(0)?, f.get(1)?)),
    )?;
    match gesto {
        "peso" => {
            let peso = peso.ok_or_else(|| Error("Falta el peso.".into()))?;
            if !(1..=12).contains(&peso) {
                return Err(Error("El peso va de 1 a 12.".into()));
            }
            let estado = if etapa == "proto" || etapa == "sellado" { "sellado" } else { etapa.as_str() };
            conn.execute(
                "UPDATE quantomos SET estado = ?1, peso = ?2 WHERE id = ?3",
                params![estado, peso, quantomo],
            )?;
        }
        "descartar" => {
            conn.execute("UPDATE quantomos SET estado = 'descartado' WHERE id = ?1", [quantomo])?;
        }
        _ => {}
    }
    conn.execute(
        "INSERT INTO mano_jugadas (quantomo_id, gesto, peso, porque, etapa_antes, peso_antes, creada_en)
         VALUES (?1, ?2, ?3, '', ?4, ?5, ?6)",
        params![quantomo, gesto, peso, etapa, peso_antes, ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn responder_sorpresa(conn: &Connection, id: i64, respuesta: &str) -> Result<()> {
    if !matches!(respuesta, "real" | "casualidad" | "actualizo" | "sostengo" | "pruebo") {
        return Err(Error("La respuesta es real, casualidad, actualizo, sostengo o pruebo.".into()));
    }
    let n = conn.execute(
        "UPDATE mano_eventos SET estado = ?1 WHERE id = ?2 AND estado IN ('pendiente', 'sin_hipotesis')",
        params![respuesta, id],
    )?;
    if n == 0 {
        return Err(Error(format!("No hay una sorpresa pendiente #{id}.")));
    }
    Ok(())
}

pub fn mano(conn: &Connection, frases: &[String], pesos: &[i64]) -> Result<serde_json::Value> {
    if frases.len() != 5 || pesos.len() != 5 {
        return Err(Error("La Mano son cinco afirmaciones.".into()));
    }
    if frases.iter().any(|f| f.trim().is_empty()) || pesos.iter().any(|p| !(1..=12).contains(p)) {
        return Err(Error("Cada afirmación necesita texto y un peso de 1 a 12.".into()));
    }
    let mut choques = Vec::new();
    let mut puentes = Vec::new();
    for i in 0..5 {
        for j in (i + 1)..5 {
            if (pesos[i] - pesos[j]).abs() >= 6 {
                choques.push(format!("{}↔{}", i + 1, j + 1));
            }
            if comparten(&frases[i], &frases[j]) {
                puentes.push(format!("{}↔{}", i + 1, j + 1));
            }
        }
    }
    conn.execute(
        "INSERT INTO mano_partidas (frases, pesos, choques, puentes, creada_en) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            serde_json::json!(frases).to_string(),
            serde_json::json!(pesos).to_string(),
            serde_json::json!(choques).to_string(),
            serde_json::json!(puentes).to_string(),
            ahora_ms()
        ],
    )?;
    Ok(serde_json::json!({
        "id": conn.last_insert_rowid(),
        "choques": choques,
        "puentes": puentes
    }))
}

pub fn hipotesis(conn: &Connection, condicion: &str, resultado: &str, metrica: &str, umbral: i64) -> Result<i64> {
    if condicion.trim().is_empty() || resultado.trim().is_empty() || metrica.trim().is_empty() {
        return Err(Error("La hipótesis necesita condición, resultado y métrica.".into()));
    }
    conn.execute(
        "INSERT INTO hipotesis (condicion, resultado, metrica, umbral, estado, creada_en) VALUES (?1, ?2, ?3, ?4, 'abierta', ?5)",
        params![condicion.trim(), resultado.trim(), metrica.trim(), umbral.max(1), ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn veredicto(conn: &Connection, id: i64) -> Result<String> {
    let (metrica, umbral): (String, i64) = conn.query_row(
        "SELECT metrica, umbral FROM hipotesis WHERE id = ?1",
        [id],
        |f| Ok((f.get(0)?, f.get(1)?)),
    )?;
    let hoy = chrono::Local::now().date_naive();
    let desde = hoy.checked_sub_days(chrono::Days::new(7)).unwrap_or(hoy).format("%Y-%m-%d").to_string();
    let n: i64 = conn.query_row(
        "SELECT COUNT(*) FROM salud WHERE tipo = ?1 AND fecha >= ?2",
        params![metrica, desde],
        |f| f.get(0),
    )?;
    let (estado, lectura) = if n == 0 {
        ("abierta", "sin mediciones".to_string())
    } else if n >= umbral {
        ("cumplida", format!("{n} mediciones, por encima de {umbral}"))
    } else {
        ("abierta", format!("{n} mediciones, bajo {umbral}"))
    };
    conn.execute(
        "UPDATE hipotesis SET estado = ?1, lectura = ?2 WHERE id = ?3",
        params![estado, lectura, id],
    )?;
    Ok(estado.into())
}

pub fn criba72_crear(conn: &Connection, titulo: &str, ejes: &[String], frases: &[String]) -> Result<i64> {
    if titulo.trim().is_empty() {
        return Err(Error("Falta el título de la criba.".into()));
    }
    if ejes.len() != 6 || ejes.iter().any(|e| e.trim().is_empty()) {
        return Err(Error("Tienen que ser 6 ejes.".into()));
    }
    if frases.len() != 72 || frases.iter().any(|f| f.trim().is_empty()) {
        return Err(Error("Tienen que ser 72 frases.".into()));
    }
    let mut pares = Vec::new();
    for eje in 0..6 {
        for par in 0..6 {
            let a = eje * 12 + par * 2 + 1;
            pares.push(serde_json::json!([eje, format!("par {}", par + 1), a, a + 1]));
        }
    }
    conn.execute(
        "INSERT INTO criba72 (titulo, ejes, frases, pares, creada_en) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            titulo.trim(),
            serde_json::json!(ejes).to_string(),
            serde_json::json!(frases).to_string(),
            serde_json::Value::Array(pares).to_string(),
            ahora_ms()
        ],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn criba72_votar(conn: &Connection, id: i64, indice: i64, peso: i64) -> Result<()> {
    if !(1..=72).contains(&indice) || !(1..=6).contains(&peso) {
        return Err(Error("El voto es una frase de 1 a 72 y un peso de 1 a 6.".into()));
    }
    conn.execute(
        "INSERT INTO criba72_votos (criba_id, indice, peso) VALUES (?1, ?2, ?3)
         ON CONFLICT(criba_id, indice) DO UPDATE SET peso = excluded.peso",
        params![id, indice, peso],
    )?;
    Ok(())
}

pub fn criba72_cerrar(conn: &Connection, id: i64) -> Result<String> {
    let n: i64 = conn.query_row("SELECT COUNT(*) FROM criba72_votos WHERE criba_id = ?1", [id], |f| f.get(0))?;
    if n != 72 {
        return Err(Error("Faltan votos para cerrar la criba.".into()));
    }
    let mut pesos = vec![0i64; 73];
    {
        let mut stmt = conn.prepare("SELECT indice, peso FROM criba72_votos WHERE criba_id = ?1")?;
        let filas = stmt.query_map([id], |f| Ok((f.get::<_, i64>(0)?, f.get::<_, i64>(1)?)))?;
        for fila in filas {
            let (indice, peso) = fila?;
            if (1..=72).contains(&indice) {
                pesos[indice as usize] = peso;
            }
        }
    }
    let mut partidos = 0;
    let mut tensiones = 0;
    let mut frias = 0;
    for i in (1..=72).step_by(2) {
        let a = pesos[i];
        let b = pesos[i + 1];
        if (a - b).abs() >= 3 {
            partidos += 1;
        }
        if a >= 5 && b >= 5 {
            tensiones += 1;
        }
        if a <= 3 && b <= 3 {
            frias += 1;
        }
    }
    let lectura = format!(
        "Pares partidos: {partidos}. Tensiones vivas: {tensiones}. Zonas frías: {frias}. ¿Cuál de esas tensiones querés mirar primero?"
    );
    conn.execute("UPDATE criba72 SET lectura = ?1, cerrada = 1 WHERE id = ?2", params![lectura, id])?;
    Ok(lectura)
}

pub fn criba72_exportar(conn: &Connection, id: i64) -> Result<String> {
    let (titulo, frases, lectura, cerrada): (String, String, String, i64) = conn.query_row(
        "SELECT titulo, frases, lectura, cerrada FROM criba72 WHERE id = ?1",
        [id],
        |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?, f.get(3)?)),
    )?;
    if cerrada == 0 {
        return Err(Error("La criba todavía no tiene lectura.".into()));
    }
    Ok(format!("Criba del 72 · {titulo}\n{lectura}\nFrases: {frases}\nPara otra IA: no diagnostiques. Seguí la lectura y hacé una sola pregunta."))
}

fn comparten(a: &str, b: &str) -> bool {
    let palabras = |s: &str| {
        s.to_lowercase()
            .split_whitespace()
            .filter(|w| w.chars().count() > 3)
            .map(|w| w.to_string())
            .collect::<Vec<_>>()
    };
    let bs = palabras(b);
    palabras(a).into_iter().any(|w| bs.iter().any(|x| x == &w))
}
