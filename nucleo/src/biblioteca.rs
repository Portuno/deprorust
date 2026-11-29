//! Biblioteca: explorar, destilar, grafo, cuadernos, academia, librería, taller, prensa, observatorio y páginas.

use std::collections::HashMap;

use rusqlite::{params, Connection};

use crate::{ahora_ms, corpus, geometria, Error, Result};

pub const FUENTES_EXPLORACION: &[&str] = &[
    "web", "reddit", "youtube", "github", "x", "linkedin", "instagram", "facebook",
];

pub fn destino_prohibido(url: &str) -> bool {
    let u = url.trim().to_lowercase();
    let sin = if let Some(r) = u.strip_prefix("https://") {
        r
    } else if let Some(r) = u.strip_prefix("http://") {
        r
    } else {
        return true;
    };
    let host = sin.split(['/', '?', '#']).next().unwrap_or("").split(':').next().unwrap_or("");
    if host.is_empty() || host == "localhost" || host.ends_with(".local") || host == "::1" || host == "[::1]" {
        return true;
    }
    if host == "0.0.0.0" || host.starts_with("127.") || host.starts_with("10.") || host.starts_with("192.168.") {
        return true;
    }
    if let Some(rest) = host.strip_prefix("172.") {
        if let Some(segundo) = rest.split('.').next().and_then(|s| s.parse::<u8>().ok()) {
            if (16..=31).contains(&segundo) {
                return true;
            }
        }
    }
    false
}

pub fn explorar(conn: &Connection, fuente: &str, consulta: &str, url: &str, traer: bool) -> Result<i64> {
    if !FUENTES_EXPLORACION.contains(&fuente) {
        return Err(Error(format!("Fuente de exploración desconocida: {fuente}")));
    }
    if consulta.trim().is_empty() && url.trim().is_empty() {
        return Err(Error("La exploración necesita una consulta o una URL.".into()));
    }
    if !url.trim().is_empty() && destino_prohibido(url) {
        return Err(Error("No se explora localhost ni una IP privada.".into()));
    }
    let mut estado = "anotada";
    let mut detalle = String::new();
    if traer && !url.trim().is_empty() {
        match bajar_pagina(conn, url.trim()) {
            Ok(texto) => {
                estado = "traida";
                detalle = texto;
            }
            Err(error) => {
                estado = "fallida";
                detalle = error.0;
            }
        }
    }
    conn.execute(
        "INSERT INTO exploraciones (fuente, consulta, url, estado, detalle, creada_en) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![fuente, consulta.trim(), url.trim(), estado, detalle, ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

fn bajar_pagina(conn: &Connection, url: &str) -> Result<String> {
    if let Some(clave) = crate::claves::leer("FIRECRAWL_API_KEY") {
        return bajar_firecrawl(conn, url, &clave);
    }
    match ureq::get(url).call() {
        Ok(resp) => Ok(resp.into_string().unwrap_or_default().chars().take(2000).collect()),
        Err(error) => Err(Error(error.to_string())),
    }
}

fn bajar_firecrawl(conn: &Connection, url: &str, clave: &str) -> Result<String> {
    let mes: String = crate::fecha_local().chars().take(7).collect();
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS cuotas (
           proveedor TEXT NOT NULL,
           mes TEXT NOT NULL,
           usadas INTEGER NOT NULL DEFAULT 0,
           PRIMARY KEY (proveedor, mes)
         );",
    )?;
    let usadas: i64 = conn
        .query_row(
            "SELECT usadas FROM cuotas WHERE proveedor = 'firecrawl_lectura' AND mes = ?1",
            [&mes],
            |f| f.get(0),
        )
        .unwrap_or(0);
    let limite = std::env::var("FIRECRAWL_LECTURAS")
        .ok()
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or(400)
        .max(0);
    if usadas >= limite {
        return Err(Error("Firecrawl: se usó el cupo de lecturas del mes.".into()));
    }
    conn.execute(
        "INSERT INTO cuotas (proveedor, mes, usadas) VALUES ('firecrawl_lectura', ?1, 1)
         ON CONFLICT(proveedor, mes) DO UPDATE SET usadas = usadas + 1",
        [&mes],
    )?;
    let agente = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(90))
        .build();
    let respuesta = agente
        .post("https://api.firecrawl.dev/v2/scrape")
        .set("Authorization", &format!("Bearer {clave}"))
        .set("Content-Type", "application/json")
        .send_json(serde_json::json!({
            "url": url,
            "formats": ["markdown"],
            "onlyMainContent": true,
        }));
    let limpiar = |texto: String| texto.replace(clave, "•••");
    match respuesta {
        Ok(resp) => {
            let valor: serde_json::Value = resp
                .into_json()
                .map_err(|e| Error(format!("Firecrawl: respuesta ilegible ({e})")))?;
            if valor.get("success").and_then(|v| v.as_bool()) == Some(false) {
                let msg = valor
                    .get("error")
                    .and_then(|v| v.as_str())
                    .unwrap_or("no pudo leer la página");
                let corto: String = msg.chars().take(160).collect();
                return Err(Error(format!("Firecrawl: {}", limpiar(corto))));
            }
            let md = valor.pointer("/data/markdown").and_then(|v| v.as_str()).unwrap_or("").trim();
            if md.split_whitespace().count() < 15 {
                return Err(Error("Firecrawl trajo la página casi vacía.".into()));
            }
            Ok(md.chars().take(8000).collect())
        }
        Err(ureq::Error::Status(code, resp)) => {
            let corto: String = limpiar(resp.into_string().unwrap_or_default()).chars().take(160).collect();
            let motivo = match code {
                401 => "la clave fue rechazada",
                402 => "se terminaron los créditos del mes",
                429 => "demasiados pedidos por ahora",
                _ => "no pudo leer la página",
            };
            let extra = if corto.is_empty() { String::new() } else { format!(" ({corto})") };
            Err(Error(format!("Firecrawl: {motivo}{extra}")))
        }
        Err(ureq::Error::Transport(error)) => Err(Error(format!("Firecrawl no respondió ({error})"))),
    }
}

pub fn vectorizar(conn: &Connection, id: i64) -> Result<()> {
    let pieza = corpus::leer(conn, id)?;
    let vector = bolsa(&pieza.contenido);
    conn.execute(
        "INSERT INTO vectores (pieza_id, vector) VALUES (?1, ?2)
         ON CONFLICT(pieza_id) DO UPDATE SET vector = excluded.vector",
        params![id, serde_json::to_string(&vector).unwrap_or_else(|_| "{}".into())],
    )?;
    Ok(())
}

pub fn buscar_hibrido(conn: &Connection, consulta: &str) -> Result<Vec<corpus::Pieza>> {
    let mut piezas = corpus::buscar(conn, consulta, 12)?;
    let consulta_v = bolsa(consulta);
    piezas.sort_by(|a, b| {
        let cb = coseno(conn, b.id, &consulta_v);
        let ca = coseno(conn, a.id, &consulta_v);
        cb.partial_cmp(&ca).unwrap_or(std::cmp::Ordering::Equal)
    });
    piezas.truncate(5);
    Ok(piezas)
}

pub fn pasaje(conn: &Connection, pieza: i64, texto: &str) -> Result<i64> {
    let texto = texto.trim();
    if texto.is_empty() {
        return Err(Error("El pasaje está vacío.".into()));
    }
    let mes = crate::fecha_local().chars().take(7).collect::<String>();
    conn.execute(
        "INSERT INTO pasajes (pieza_id, texto, mes, creada_en) VALUES (?1, ?2, ?3, ?4)",
        params![pieza, texto, mes, ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn destilar_mes(conn: &Connection, mes: &str) -> Result<String> {
    let textos: Vec<String> = {
        let mut stmt = conn.prepare("SELECT texto FROM pasajes WHERE mes = ?1 ORDER BY id")?;
        let filas = stmt.query_map([mes], |f| f.get(0))?.collect::<std::result::Result<Vec<String>, _>>()?;
        filas
    };
    if textos.is_empty() {
        return Err(Error(format!("No hay pasajes en {mes}.")));
    }
    let texto = textos.join("\n");
    conn.execute(
        "INSERT INTO destilados (mes, texto, creada_en) VALUES (?1, ?2, ?3)",
        params![mes, texto, ahora_ms()],
    )?;
    Ok(texto)
}

pub fn grafo(conn: &Connection) -> Result<(i64, i64)> {
    conn.execute("DELETE FROM grafo_nodos", [])?;
    conn.execute("DELETE FROM grafo_aristas", [])?;
    let filas: Vec<(i64, String, i64)> = {
        let mut stmt = conn.prepare(
            "SELECT e.id, e.nombre, ce.pieza_id
             FROM entidades e
             JOIN corpus_entidades ce ON ce.entidad_id = e.id
             JOIN corpus c ON c.id = ce.pieza_id
             WHERE c.nivel != 'generada' AND c.fuente != 'agentes' AND c.estado != 'retirada'
             ORDER BY ce.pieza_id, e.id",
        )?;
        let filas = stmt
            .query_map([], |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?)))?
            .collect::<std::result::Result<Vec<(i64, String, i64)>, _>>()?;
        filas
    };
    let mut por_pieza: HashMap<i64, Vec<(i64, String)>> = HashMap::new();
    for (id, nombre, pieza) in filas {
        por_pieza.entry(pieza).or_default().push((id, nombre));
    }
    let mut nodos = 0i64;
    let mut aristas = 0i64;
    for grupo in por_pieza.values() {
        for (id, nombre) in grupo {
            let n = conn.execute(
                "INSERT OR IGNORE INTO grafo_nodos (entidad_id, nombre) VALUES (?1, ?2)",
                params![id, nombre],
            )?;
            nodos += n as i64;
        }
        for i in 0..grupo.len() {
            for j in (i + 1)..grupo.len() {
                let (a, b) = if grupo[i].0 < grupo[j].0 { (grupo[i].0, grupo[j].0) } else { (grupo[j].0, grupo[i].0) };
                let n = conn.execute(
                    "INSERT INTO grafo_aristas (a, b, peso) VALUES (?1, ?2, 1)
                     ON CONFLICT(a, b) DO UPDATE SET peso = peso + 1",
                    params![a, b],
                )?;
                aristas += n as i64;
            }
        }
    }
    Ok((nodos, aristas))
}

pub fn cuaderno(conn: &Connection, titulo: &str) -> Result<i64> {
    let titulo = titulo.trim();
    if titulo.is_empty() {
        return Err(Error("El cuaderno necesita título.".into()));
    }
    conn.execute("INSERT INTO cuadernos (titulo, creada_en) VALUES (?1, ?2)", params![titulo, ahora_ms()])?;
    Ok(conn.last_insert_rowid())
}

pub fn preguntar(conn: &Connection, pregunta: &str) -> Result<String> {
    let piezas = corpus::buscar(conn, pregunta, 3)?;
    if piezas.is_empty() {
        return Ok("No está en las fuentes.".into());
    }
    let mut texto = String::from("Según las fuentes: ");
    texto.push_str(&corpus::citar(&piezas));
    Ok(texto)
}

pub fn dominio(conn: &Connection, nombre: &str) -> Result<i64> {
    let nombre = nombre.trim();
    if nombre.is_empty() {
        return Err(Error("El dominio necesita nombre.".into()));
    }
    conn.execute("INSERT INTO dominios (nombre, creada_en) VALUES (?1, ?2)", params![nombre, ahora_ms()])?;
    Ok(conn.last_insert_rowid())
}

pub fn clase(conn: &Connection, dominio_id: i64, titulo: &str) -> Result<i64> {
    conn.execute(
        "INSERT INTO clases_academia (dominio_id, titulo, creada_en) VALUES (?1, ?2, ?3)",
        params![dominio_id, titulo.trim(), ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn tarjeta(conn: &Connection, dominio_id: i64, frente: &str, dorso: &str) -> Result<i64> {
    if frente.trim().is_empty() || dorso.trim().is_empty() {
        return Err(Error("La tarjeta necesita frente y dorso.".into()));
    }
    conn.execute(
        "INSERT INTO tarjetas (dominio_id, frente, dorso, creada_en) VALUES (?1, ?2, ?3, ?4)",
        params![dominio_id, frente.trim(), dorso.trim(), ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn examen(conn: &Connection, dominio_id: i64, respuestas: &[(i64, String)]) -> Result<(i64, i64)> {
    let mut bien = 0i64;
    let mut total = 0i64;
    for (id, respuesta) in respuestas {
        let dorso: Option<String> = conn
            .query_row(
                "SELECT dorso FROM tarjetas WHERE id = ?1 AND dominio_id = ?2",
                params![id, dominio_id],
                |f| f.get(0),
            )
            .ok();
        if let Some(dorso) = dorso {
            total += 1;
            if normal(&dorso) == normal(respuesta) {
                bien += 1;
            }
        }
    }
    Ok((bien, total))
}

pub fn idioma(conn: &Connection, codigo: &str, nombre: &str) -> Result<i64> {
    conn.execute(
        "INSERT INTO idiomas (codigo, nombre, creada_en) VALUES (?1, ?2, ?3)",
        params![codigo.trim(), nombre.trim(), ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn obra(conn: &Connection, titulo: &str, autor: &str) -> Result<i64> {
    conn.execute(
        "INSERT INTO obras (titulo, autor, creada_en) VALUES (?1, ?2, ?3)",
        params![titulo.trim(), autor.trim(), ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn estudiar(conn: &Connection, obra_id: i64, nota: &str) -> Result<()> {
    let n = conn.execute(
        "UPDATE obras SET estado = 'en_estudio' WHERE id = ?1",
        [obra_id],
    )?;
    if n == 0 {
        return Err(Error(format!("No está la obra {obra_id}.")));
    }
    if !nota.trim().is_empty() {
        corpus::ingerir(conn, &format!("Estudio {obra_id}"), nota, "propia")?;
    }
    Ok(())
}

pub fn artefacto(conn: &Connection, titulo: &str, tipo: &str, ruta: &str) -> Result<i64> {
    let tipo = if tipo == "video" { "video" } else { "imagen" };
    conn.execute(
        "INSERT INTO artefactos (titulo, tipo, ruta, creada_en) VALUES (?1, ?2, ?3, ?4)",
        params![titulo.trim(), tipo, ruta.trim(), ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn producir(conn: &Connection, id: i64) -> Result<String> {
    let tipo: String = conn.query_row("SELECT tipo FROM artefactos WHERE id = ?1", [id], |f| f.get(0))?;
    if tipo == "video" && std::process::Command::new("ffmpeg").arg("-version").output().is_err() {
        return Err(Error("Falta ffmpeg para producir el video.".into()));
    }
    conn.execute("UPDATE artefactos SET estado = 'listo' WHERE id = ?1", [id])?;
    Ok("listo".into())
}

pub fn prensa(conn: &Connection, original: &str, traduccion: &str, tema: &str, territorio: &str) -> Result<i64> {
    conn.execute(
        "INSERT INTO prensa (original, traduccion, tema, territorio, creada_en) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![original.trim(), traduccion.trim(), tema.trim(), territorio.trim(), ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn marcar_prensa(conn: &Connection, id: i64, importa: bool) -> Result<()> {
    conn.execute("UPDATE prensa SET importa = ?1 WHERE id = ?2", params![if importa { 1 } else { 0 }, id])?;
    Ok(())
}

pub fn observatorio(conn: &Connection, titulo: &str, detalle: &str) -> Result<i64> {
    conn.execute(
        "INSERT INTO observatorio (titulo, detalle, creada_en) VALUES (?1, ?2, ?3)",
        params![titulo.trim(), detalle.trim(), ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn feed(conn: &Connection, titulo: &str, fuente: &str) -> Result<i64> {
    conn.execute(
        "INSERT INTO feed (titulo, fuente, creada_en) VALUES (?1, ?2, ?3)",
        params![titulo.trim(), fuente.trim(), ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn radar(conn: &Connection, consulta: &str, fuente: &str) -> Result<i64> {
    conn.execute(
        "INSERT INTO radar (consulta, fuente, creada_en) VALUES (?1, ?2, ?3)",
        params![consulta.trim(), fuente.trim(), ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn campana(conn: &Connection, nombre: &str) -> Result<i64> {
    conn.execute(
        "INSERT INTO campanas (nombre, creada_en) VALUES (?1, ?2)",
        params![nombre.trim(), ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn construir_pagina(conn: &Connection, numero: i64) -> Result<String> {
    let celda = geometria::celda(numero)?;
    let etiqueta = geometria::describir(numero)?;
    let piezas: i64 = conn.query_row("SELECT COUNT(*) FROM corpus WHERE estado != 'retirada'", [], |f| f.get(0))?;
    let entes: i64 = conn.query_row("SELECT COUNT(*) FROM entidades", [], |f| f.get(0))?;
    let cuerpo = format!("{etiqueta}\nPiezas: {piezas}. Entidades: {entes}.");
    let nombre: String = conn
        .query_row("SELECT nombre FROM paginas WHERE numero = ?1", [numero], |f| f.get(0))
        .unwrap_or_default();
    conn.execute(
        "INSERT INTO paginas (numero, nombre, cuerpo, actualizada_en) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(numero) DO UPDATE SET cuerpo = excluded.cuerpo, actualizada_en = excluded.actualizada_en",
        params![numero, nombre, cuerpo, ahora_ms()],
    )?;
    let _ = celda;
    Ok(cuerpo)
}

pub fn nombrar_pagina(conn: &Connection, numero: i64, nombre: &str) -> Result<()> {
    geometria::celda(numero)?;
    let nombre = nombre.trim();
    if nombre.is_empty() {
        return Err(Error("El nombre lo pone el operador, y no puede estar vacío.".into()));
    }
    construir_pagina(conn, numero)?;
    conn.execute("UPDATE paginas SET nombre = ?1 WHERE numero = ?2", params![nombre, numero])?;
    Ok(())
}

fn bolsa(texto: &str) -> HashMap<String, i64> {
    let mut mapa = HashMap::new();
    for palabra in texto
        .to_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric() && c != 'ñ')
        .filter(|w| w.chars().count() >= 3)
    {
        *mapa.entry(palabra.to_string()).or_insert(0) += 1;
    }
    mapa
}

fn coseno(conn: &Connection, id: i64, consulta: &HashMap<String, i64>) -> f64 {
    let crudo: String = conn
        .query_row("SELECT vector FROM vectores WHERE pieza_id = ?1", [id], |f| f.get(0))
        .unwrap_or_else(|_| "{}".into());
    let vector: HashMap<String, i64> = serde_json::from_str(&crudo).unwrap_or_default();
    if vector.is_empty() || consulta.is_empty() {
        return 0.0;
    }
    let mut dot = 0f64;
    let mut na = 0f64;
    let mut nb = 0f64;
    for (k, v) in consulta {
        let vf = *v as f64;
        nb += vf * vf;
        if let Some(u) = vector.get(k) {
            dot += vf * (*u as f64);
        }
    }
    for v in vector.values() {
        let vf = *v as f64;
        na += vf * vf;
    }
    if na == 0.0 || nb == 0.0 {
        0.0
    } else {
        dot / (na.sqrt() * nb.sqrt())
    }
}

fn normal(s: &str) -> String {
    s.to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ")
}
