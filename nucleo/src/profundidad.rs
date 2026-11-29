//! Personas, autocrítica, soñador, Fragua, gemelo y la taxonomía.

use rusqlite::{params, Connection};

use crate::{ahora_ms, captura, corpus, geometria, liga, misiones, validar, vitalidad, Error, Result};

pub fn fuentes() -> Vec<(&'static str, &'static str)> {
    let mut v = Vec::new();
    for (clase, _) in liga::CLASES {
        v.push(("clase_liga", *clase));
    }
    for dominio in geometria::DOMINIOS {
        v.push(("dominio_72", *dominio));
    }
    for nivel in corpus::NIVELES {
        v.push(("nivel_voz", *nivel));
    }
    for tipo in corpus::TIPOS {
        v.push(("tipo_pieza", *tipo));
    }
    for nivel in misiones::NIVELES {
        v.push(("nivel_mision", *nivel));
    }
    for tipo in captura::TIPOS {
        v.push(("tipo_captura", *tipo));
    }
    for rubro in vitalidad::RUBROS {
        v.push(("rubro_logos", *rubro));
    }
    for estado in ["proto", "sellado", "propuesta", "superado", "descartado"] {
        v.push(("estado_quantomo", estado));
    }
    v
}

pub fn sembrar(conn: &Connection) -> Result<()> {
    for (familia, valor) in fuentes() {
        conn.execute(
            "INSERT OR IGNORE INTO taxonomia (familia, valor) VALUES (?1, ?2)",
            params![familia, valor],
        )?;
    }
    Ok(())
}

pub fn verificar(conn: &Connection) -> Result<()> {
    for (familia, valor) in fuentes() {
        let n: i64 = conn.query_row(
            "SELECT COUNT(*) FROM taxonomia WHERE familia = ?1 AND valor = ?2",
            params![familia, valor],
            |f| f.get(0),
        )?;
        if n == 0 {
            return Err(Error(format!("La taxonomía no tiene {familia}/{valor}.")));
        }
    }
    Ok(())
}

pub fn persona(conn: &Connection, nombre: &str, relacion: &str) -> Result<i64> {
    let nombre = nombre.trim();
    if nombre.is_empty() {
        return Err(Error("La persona necesita nombre.".into()));
    }
    if let Ok(id) = conn.query_row(
        "SELECT id FROM personas WHERE nombre = ?1 COLLATE NOCASE",
        [nombre],
        |f| f.get(0),
    ) {
        return Ok(id);
    }
    conn.execute(
        "INSERT INTO personas (nombre, relacion, creada_en) VALUES (?1, ?2, ?3)",
        params![nombre, relacion.trim(), ahora_ms()],
    )?;
    let id = conn.last_insert_rowid();
    if !relacion.trim().is_empty() {
        conn.execute(
            "INSERT INTO relaciones (persona_id, texto, creada_en) VALUES (?1, ?2, ?3)",
            params![id, relacion.trim(), ahora_ms()],
        )?;
    }
    Ok(id)
}

pub fn corregir_persona(conn: &Connection, id: i64, relacion: &str) -> Result<()> {
    let anterior: String = conn.query_row("SELECT relacion FROM personas WHERE id = ?1", [id], |f| f.get(0))?;
    conn.execute(
        "UPDATE personas SET anterior = ?1, relacion = ?2 WHERE id = ?3",
        params![anterior, relacion.trim(), id],
    )?;
    conn.execute(
        "INSERT INTO relaciones (persona_id, texto, creada_en) VALUES (?1, ?2, ?3)",
        params![id, relacion.trim(), ahora_ms()],
    )?;
    Ok(())
}

pub fn fallo(conn: &Connection, texto: &str) -> Result<i64> {
    let texto = texto.trim();
    if texto.is_empty() {
        return Err(Error("El fallo está vacío.".into()));
    }
    if let Ok(id) = conn.query_row("SELECT id FROM fallos WHERE texto = ?1", [texto], |f| f.get(0)) {
        conn.execute("UPDATE fallos SET veces = veces + 1 WHERE id = ?1", [id])?;
        return Ok(id);
    }
    conn.execute(
        "INSERT INTO fallos (texto, veces, creada_en) VALUES (?1, 1, ?2)",
        params![texto, ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn repetidos(conn: &Connection) -> Result<Vec<String>> {
    let out: Vec<String> = {
        let mut stmt = conn.prepare("SELECT texto FROM fallos WHERE veces >= 2 ORDER BY veces DESC")?;
        let filas = stmt.query_map([], |f| f.get(0))?.collect::<std::result::Result<Vec<String>, _>>()?;
        filas
    };
    Ok(out)
}

pub fn proponer_prueba(conn: &Connection, fallo_id: i64, prueba: &str) -> Result<i64> {
    let texto: String = conn.query_row("SELECT texto FROM fallos WHERE id = ?1", [fallo_id], |f| f.get(0))?;
    validar::anotar(
        conn,
        "anotar_prueba",
        &format!("Prueba para: {texto}"),
        &serde_json::json!({ "fallo_id": fallo_id, "prueba": prueba, "confirmado": true }),
    )
}

pub fn podar_suenos(conn: &Connection) -> Result<usize> {
    let filas: Vec<(i64, String)> = {
        let mut stmt = conn.prepare("SELECT id, texto FROM suenos WHERE estado = 'anotado' ORDER BY id")?;
        let filas = stmt.query_map([], |f| Ok((f.get(0)?, f.get(1)?)))?.collect::<std::result::Result<Vec<(i64, String)>, _>>()?;
        filas
    };
    let mut n = 0;
    for i in 0..filas.len() {
        for j in (i + 1)..filas.len() {
            if normal(&filas[i].1) == normal(&filas[j].1) {
                validar::anotar(
                    conn,
                    "juntar_suenos",
                    &format!("Juntar sueños #{} y #{}", filas[i].0, filas[j].0),
                    &serde_json::json!({ "a": filas[i].0, "b": filas[j].0, "confirmado": true }),
                )?;
                n += 1;
            }
        }
    }
    Ok(n)
}

pub fn puente_sueno(conn: &Connection, a: i64, b: i64) -> Result<i64> {
    let texto_a: String = conn.query_row("SELECT texto FROM suenos WHERE id = ?1", [a], |f| f.get(0)).unwrap_or_default();
    let texto_b: String = conn.query_row("SELECT texto FROM suenos WHERE id = ?1", [b], |f| f.get(0)).unwrap_or_default();
    let cita_a = cita_de(&texto_a);
    let cita_b = cita_de(&texto_b);
    if cita_a.is_none() || cita_b.is_none() || cita_a == cita_b {
        return Ok(0);
    }
    validar::anotar(
        conn,
        "puente_sueno",
        &format!("Puente entre sueños #{a} y #{b}"),
        &serde_json::json!({ "a": a, "b": b, "confirmado": true }),
    )
}

fn cita_de(texto: &str) -> Option<String> {
    let inicio = texto.find("[#")?;
    let resto = &texto[inicio + 2..];
    let numero: String = resto.chars().take_while(|c| c.is_ascii_digit()).collect();
    if numero.is_empty() { None } else { Some(numero) }
}

pub fn sellar_sueno(conn: &Connection, id: i64, args: &serde_json::Value) -> Result<()> {
    validar::exigir(conn, "sellar_sueno", args)?;
    let n = conn.execute("UPDATE suenos SET estado = 'sellado' WHERE id = ?1", [id])?;
    if n == 0 {
        return Err(Error(format!("No está el sueño {id}.")));
    }
    Ok(())
}

pub fn fragua_proponer(conn: &Connection, titulo: &str, plan: &str) -> Result<i64> {
    if titulo.trim().is_empty() || plan.trim().is_empty() {
        return Err(Error("La Fragua necesita título y plan.".into()));
    }
    conn.execute(
        "INSERT INTO fragua (titulo, plan, estado, repo, creada_en) VALUES (?1, ?2, 'abierta', 'deprocast-rust', ?3)",
        params![titulo.trim(), plan.trim(), ahora_ms()],
    )?;
    let id = conn.last_insert_rowid();
    validar::anotar(
        conn,
        "ver_fragua",
        &format!("Fragua #{id}: {titulo}"),
        &serde_json::json!({ "id": id, "confirmado": true }),
    )?;
    Ok(id)
}

pub fn fragua_aplicar(_conn: &Connection, _id: i64, _args: &serde_json::Value) -> Result<()> {
    Err(Error("La Fragua no se aplica sola. Queda el plan, el parche y el pull request para un sí humano.".into()))
}

pub fn fragua_cerrar(conn: &Connection, id: i64, mensaje: &str) -> Result<bool> {
    if !cierra_fragua(mensaje, id) {
        return Ok(false);
    }
    conn.execute(
        "UPDATE fragua SET estado = 'cerrada', cerrada_en = ?1 WHERE id = ?2 AND estado = 'abierta'",
        params![ahora_ms(), id],
    )?;
    Ok(true)
}

fn cierra_fragua(mensaje: &str, id: i64) -> bool {
    let n = id.to_string();
    let agujas = [
        format!("Fragua #{n}"),
        format!("fragua-{n}"),
        format!("Fragua:{n}"),
        format!("Fragua {n}"),
    ];
    if agujas.iter().any(|aguja| contiene_cierre(mensaje, aguja)) {
        return true;
    }
    let limpio = mensaje.trim_start();
    let marca = format!("#{n}");
    limpio.starts_with(&marca)
        && limpio[marca.len()..].chars().next().map(|c| !c.is_ascii_digit()).unwrap_or(true)
}

fn contiene_cierre(mensaje: &str, aguja: &str) -> bool {
    let todo = mensaje.to_lowercase();
    let aguja = aguja.to_lowercase();
    let mut desde = 0;
    while let Some(rel) = todo[desde..].find(&aguja) {
        let pos = desde + rel + aguja.len();
        let cola = todo[pos..].trim_start();
        if !cola.starts_with("aplicada") {
            return true;
        }
        desde = pos;
    }
    false
}

pub fn gemelo(conn: &Connection) -> Result<String> {
    let fecha = crate::fecha_de_zona(conn);
    let datos = contexto_gemelo(conn, &fecha)?;
    if datos.vacio {
        let texto = "No puedo predecir el día: no hay agenda, runs, misiones ni memoria.".to_string();
        guardar_capa(conn, &texto)?;
        return Ok(texto);
    }
    let mut dichas = Vec::new();
    if let Some(nombre) = &datos.run {
        dichas.push((
            format!("Va a arrancar la run «{nombre}»."),
            0.55,
            "run_arrancada",
            serde_json::json!({"tipo": "run_arrancada", "valor": true}).to_string(),
        ));
    }
    for primaria in datos.primarias.iter().take(3) {
        dichas.push((
            format!("Va a mover la primaria «{primaria}»."),
            0.55,
            "primaria_avanza",
            serde_json::json!({"tipo": "primaria_avanza", "primaria": primaria}).to_string(),
        ));
    }
    for evento in datos.agenda.iter().take(2) {
        dichas.push((format!("Va a estar en «{evento}»."), 0.5, "agenda", String::new()));
    }
    for side in datos.sides.iter().take(2) {
        dichas.push((format!("Puede cruzarse con «{side}»."), 0.4, "side", String::new()));
    }
    if dichas.is_empty() {
        if let Some(memoria) = datos.memoria.first() {
            dichas.push((format!("Va a hablar de «{memoria}»."), 0.5, "habla_de", String::new()));
        }
    }
    let ya: i64 = conn.query_row(
        "SELECT COUNT(*) FROM predicciones WHERE fecha = ?1",
        [&fecha],
        |f| f.get(0),
    )?;
    if ya == 0 {
        for (texto, p, tipo, criterio) in &dichas {
            conn.execute(
                "INSERT INTO predicciones (fecha, texto, probabilidad, tipo, criterio, estado, creada_en)
                 VALUES (?1, ?2, ?3, ?4, ?5, 'abierta', ?6)",
                params![fecha, texto, p, tipo, criterio, ahora_ms()],
            )?;
        }
    }
    let mut texto = dichas.into_iter().map(|(t, _, _, _)| t).collect::<Vec<_>>().join(" ");
    if let Some(pct) = conocimiento(conn)? {
        texto.push_str(&format!(" Te conozco {pct} %."));
    }
    guardar_capa(conn, &texto)?;
    Ok(texto)
}

pub fn calificar_gemelo(conn: &Connection, fecha: &str) -> Result<String> {
    let mut stmt = conn.prepare(
        "SELECT id, tipo, criterio, probabilidad FROM predicciones WHERE fecha = ?1 AND resultado IS NULL",
    )?;
    let filas: Vec<(i64, String, String, f64)> = stmt
        .query_map([fecha], |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?, f.get(3)?)))?
        .collect::<std::result::Result<_, _>>()?;
    for (id, tipo, criterio, probabilidad) in filas {
        let resultado = match tipo.as_str() {
            "run_arrancada" => {
                let n: i64 = conn.query_row(
                    "SELECT COUNT(*) FROM runs WHERE fecha = ?1 AND estado != 'disenada'",
                    [fecha],
                    |f| f.get(0),
                ).unwrap_or(0);
                Some(if n > 0 { 1 } else { 0 })
            }
            "primaria_avanza" => {
                let titulo = serde_json::from_str::<serde_json::Value>(&criterio)
                    .ok()
                    .and_then(|v| v.get("primaria").and_then(|p| p.as_str()).map(str::to_string))
                    .unwrap_or_default();
                let progreso: i64 = conn.query_row(
                    "SELECT COALESCE(progreso, 0) FROM misiones WHERE titulo = ?1 AND nivel = 'primaria' ORDER BY id DESC LIMIT 1",
                    [titulo],
                    |f| f.get(0),
                ).unwrap_or(0);
                Some(if progreso > 0 { 1 } else { 0 })
            }
            _ => None,
        };
        if let Some(resultado) = resultado {
            conn.execute("UPDATE predicciones SET resultado = ?1, estado = 'calificada' WHERE id = ?2", params![resultado, id])?;
            if resultado == 0 {
                let texto: String = conn.query_row("SELECT texto FROM predicciones WHERE id = ?1", [id], |f| f.get(0))?;
                let _ = crate::memoria::recordar_como(conn, &format!("Falló la predicción: {texto}"), "correccion", "gemelo");
                let _ = probabilidad;
            }
        }
    }
    match conocimiento(conn)? {
        Some(pct) => Ok(format!("Te conozco {pct} %.")),
        None => Ok("Todavía no hay predicciones calificadas.".into()),
    }
}

fn conocimiento(conn: &Connection) -> Result<Option<i64>> {
    let mut stmt = conn.prepare("SELECT probabilidad, resultado FROM predicciones WHERE resultado IS NOT NULL")?;
    let filas: Vec<(f64, i64)> = stmt.query_map([], |f| Ok((f.get(0)?, f.get(1)?)))?.collect::<std::result::Result<_, _>>()?;
    if filas.is_empty() {
        return Ok(None);
    }
    let brier = filas.iter().map(|(p, r)| {
        let real = *r as f64;
        (p - real) * (p - real)
    }).sum::<f64>() / filas.len() as f64;
    let pct = ((1.0 - brier / 0.25).max(0.0) * 100.0).round() as i64;
    Ok(Some(pct))
}

struct ContextoGemelo {
    vacio: bool,
    run: Option<String>,
    primarias: Vec<String>,
    agenda: Vec<String>,
    sides: Vec<String>,
    memoria: Vec<String>,
}

fn contexto_gemelo(conn: &Connection, fecha: &str) -> Result<ContextoGemelo> {
    let local = crate::fecha_local();
    let run: Option<String> = conn
        .query_row(
            "SELECT nombre FROM runs WHERE fecha IN (?1, ?2) ORDER BY id DESC LIMIT 1",
            params![fecha, local],
            |f| f.get(0),
        )
        .ok();
    let primarias: Vec<String> = {
        let mut stmt = conn.prepare(
            "SELECT titulo FROM misiones WHERE personaje = 'jugador' AND nivel = 'primaria' AND estado = 'activa' ORDER BY id LIMIT 6",
        )?;
        let filas = stmt.query_map([], |f| f.get(0))?.collect::<std::result::Result<Vec<String>, _>>()?;
        filas
    };
    let agenda = crate::territorio::bloqueos(conn, fecha)?.into_iter().map(|b| b.titulo).collect::<Vec<_>>();
    let sides: Vec<String> = {
        let mut stmt = conn.prepare(
            "SELECT titulo FROM misiones WHERE personaje = 'jugador' AND nivel = 'terciaria' AND estado = 'activa' ORDER BY id LIMIT 5",
        )?;
        let filas = stmt.query_map([], |f| f.get(0))?.collect::<std::result::Result<Vec<String>, _>>()?;
        filas
    };
    let memoria = crate::memoria::listar(conn)?.into_iter().take(8).map(|r| r.texto).collect::<Vec<_>>();
    let vacio = run.is_none() && primarias.is_empty() && agenda.is_empty() && sides.is_empty() && memoria.is_empty();
    Ok(ContextoGemelo { vacio, run, primarias, agenda, sides, memoria })
}

fn guardar_capa(conn: &Connection, texto: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO gemelo (id, texto, actualizada_en) VALUES (1, ?1, ?2)
         ON CONFLICT(id) DO UPDATE SET texto = excluded.texto, actualizada_en = excluded.actualizada_en",
        params![texto, ahora_ms()],
    )?;
    Ok(())
}

pub fn yo(conn: &Connection) -> Result<String> {
    let trato: String = conn
        .query_row(
            "SELECT COALESCE(NULLIF(trim(trato), ''), 'Lautaro') FROM cuentas WHERE rol = 'creador' LIMIT 1",
            [],
            |f| f.get(0),
        )
        .unwrap_or_else(|_| "Lautaro".into());
    let recuerdos = crate::memoria::listar(conn)?.into_iter().take(8).map(|r| r.texto).collect::<Vec<_>>();
    let capa = if recuerdos.is_empty() {
        "Todavía no hay memoria del operador.".to_string()
    } else {
        recuerdos.join("\n")
    };
    Ok(format!("Trato: {trato}.\n{capa}"))
}

fn normal(s: &str) -> String {
    s.to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ")
}
