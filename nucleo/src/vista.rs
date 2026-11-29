//! Lo que cada espacio muestra en la cara.

use chrono::Timelike;
use rusqlite::{Connection, OptionalExtension};
use serde_json::{json, Value};

use crate::{aire, clima, criba_red, finanzas, liga, memoria, misiones, territorio, validar, Result};

pub fn lineas_hoy(conn: &Connection) -> Result<Vec<String>> {
    let mut lineas = Vec::new();
    for mision in misiones::listar(conn)? {
        match mision.nivel.as_str() {
            "principal" => lineas.push(format!("Principal: {}", mision.titulo)),
            "primaria" => lineas.push(format!("Primaria {}%: {}", mision.progreso, mision.titulo)),
            "terciaria" => lineas.push(format!("Side: {}", mision.titulo)),
            _ => {}
        }
    }
    let runs: Vec<(String, i64)> = {
        let mut stmt = conn.prepare("SELECT nombre, id FROM runs WHERE estado != 'cerrada' ORDER BY id DESC LIMIT 1")?;
        let filas = stmt.query_map([], |f| Ok((f.get(0)?, f.get(1)?)))?.collect::<std::result::Result<Vec<(String, i64)>, _>>()?;
        filas
    };
    for (nombre, id) in runs {
        lineas.push(format!("Run: {nombre}"));
        let mut stmt = conn.prepare("SELECT titulo, minutos FROM bandas WHERE run_id = ?1 ORDER BY orden")?;
        let bandas: Vec<(String, i64)> = stmt.query_map([id], |f| Ok((f.get(0)?, f.get(1)?)))?.collect::<std::result::Result<_, _>>()?;
        for (titulo, minutos) in bandas.into_iter().take(4) {
            lineas.push(format!("  {titulo} · {minutos} min"));
        }
    }
    let bandeja = validar::bandeja(conn).unwrap_or(serde_json::json!({"total": 0}));
    let deudas = bandeja.get("total").and_then(|v| v.as_i64()).unwrap_or(0);
    if deudas > 0 {
        lineas.push(format!("Para validar: {deudas}"));
    }
    let metas = memoria::metas(conn)?;
    if !metas.is_empty() {
        lineas.push(format!("Metas: {}", metas.join(" · ")));
    }
    Ok(lineas)
}

pub fn hoy(conn: &Connection) -> Result<serde_json::Value> {
    let fecha = crate::fecha_de_zona(conn);
    let semana = crate::semana_de_zona(conn);
    let misiones = misiones::listar(conn)?;
    let principal = misiones.iter().find(|m| m.nivel == "principal").map(|m| serde_json::json!({
        "id": m.id, "titulo": m.titulo, "estado": m.estado, "progreso": m.progreso
    }));
    let primarias: Vec<serde_json::Value> = misiones
        .iter()
        .filter(|m| m.nivel == "primaria")
        .map(|m| serde_json::json!({
            "id": m.id,
            "titulo": m.titulo,
            "estado": m.estado,
            "semana": m.semana,
            "avance": { "progreso": m.progreso }
        }))
        .collect();
    let terciarias: Vec<serde_json::Value> = misiones
        .iter()
        .filter(|m| m.nivel == "terciaria")
        .map(|m| serde_json::json!({"id": m.id, "titulo": m.titulo, "estado": m.estado}))
        .collect();
    let run: Option<(i64, String, String)> = conn
        .query_row(
            "SELECT id, nombre, estado FROM runs WHERE fecha IN (?1, ?2) ORDER BY id DESC LIMIT 1",
            rusqlite::params![fecha, crate::fecha_local()],
            |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?)),
        )
        .ok();
    let run = run.map(|(id, nombre, estado)| serde_json::json!({"id": id, "nombre": nombre, "estado": estado, "fecha": fecha}));
    let seguimientos: Vec<serde_json::Value> = {
        let mut stmt = conn.prepare(
            "SELECT id, titulo, personaje FROM misiones WHERE personaje != 'jugador' AND estado = 'activa' AND vence IS NOT NULL AND vence < ?1",
        )?;
        let filas = stmt.query_map([&fecha], |f| {
            Ok(serde_json::json!({"id": f.get::<_, i64>(0)?, "titulo": f.get::<_, String>(1)?, "quien": f.get::<_, String>(2)?}))
        })?;
        let mut out = Vec::new();
        for fila in filas {
            out.push(fila?);
        }
        out
    };
    Ok(serde_json::json!({
        "fecha": fecha,
        "semana": semana,
        "zona": crate::zona_de(conn),
        "run": run,
        "primarias": primarias,
        "principal": principal,
        "terciarias": terciarias,
        "seguimientos": seguimientos,
        "reporte": misiones::reporte(conn, false)?,
    }))
}

pub fn hud(conn: &Connection) -> Result<serde_json::Value> {
    let fecha = crate::fecha_de_zona(conn);
    Ok(serde_json::json!({
        "plata": {
            "resumen": finanzas::resumen_mes(conn, &fecha)?,
            "ritmo": finanzas::ritmo_meta(conn, &fecha)?,
        }
    }))
}

pub fn ver(conn: &Connection, espacio: &str) -> Result<serde_json::Value> {
    let (titulo, lineas): (String, Vec<String>) = match espacio {
        "hoy" | "jugador" => {
            let lineas = lineas_hoy(conn)?;
            let datos = hoy(conn)?;
            let hud = hud(conn)?;
            return Ok(serde_json::json!({
                "espacio": espacio,
                "titulo": "Hoy",
                "lineas": lineas,
                "vacio": lineas.is_empty(),
                "hoy": datos,
                "hud": hud,
            }));
        }
        "chat" => ("Chat".into(), textos(conn, "SELECT rol || ': ' || texto FROM mensajes ORDER BY id DESC LIMIT 12")?),
        "misiones" => ("Misiones".into(), textos(conn, "SELECT nivel || ' · ' || titulo FROM misiones WHERE estado = 'activa' ORDER BY id")?),
        "calendario" => ("Calendario".into(), textos(conn, "SELECT fecha || ' ' || titulo FROM eventos_cal ORDER BY fecha")?),
        "linea" => ("Línea".into(), textos(conn, "SELECT fuente || ' · ' || texto FROM linea ORDER BY cuando_ms")?),
        "mapa" => {
            let mapa = clima::mapa(conn)?;
            let lineas: Vec<String> = mapa
                .get("lineas")
                .and_then(|v| v.as_array())
                .map(|lista| lista.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
                .unwrap_or_default();
            let mut salida = serde_json::json!({
                "espacio": "mapa",
                "titulo": "Mapa",
                "lineas": lineas,
                "vacio": false,
            });
            if let Some(objeto) = salida.as_object_mut() {
                if let Some(mapa) = mapa.as_object() {
                    for (clave, valor) in mapa {
                        objeto.insert(clave.clone(), valor.clone());
                    }
                }
            }
            return Ok(salida);
        }
        "salud" => ("Salud".into(), textos(conn, "SELECT fecha || ' · ' || tipo || ' · ' || valor FROM salud ORDER BY id DESC LIMIT 20")?),
        "personas" => ("Personas".into(), textos(conn, "SELECT nombre || ' · ' || relacion FROM personas ORDER BY nombre")?),
        "suenos" => ("Sueños".into(), textos(conn, "SELECT estado || ' · ' || texto FROM suenos ORDER BY id DESC LIMIT 20")?),
        "mano" => ("Mano".into(), textos(conn, "SELECT id || '' FROM mano_partidas ORDER BY id DESC LIMIT 10")?),
        "criba" => {
            let mut lineas = textos(conn, "SELECT 'pieza ' || pieza_id || ' · peso ' || peso FROM criba_votos WHERE estado = 'vigente' ORDER BY id DESC")?;
            let hipotesis = textos(conn, "SELECT condicion || ' → ' || resultado || ' · ' || estado FROM hipotesis ORDER BY id DESC")?;
            if !hipotesis.is_empty() {
                lineas.push("Hipótesis".into());
                lineas.extend(hipotesis);
            }
            ("Criba".into(), lineas)
        }
        "criba72" => ("Criba 72".into(), textos(conn, "SELECT titulo || CASE cerrada WHEN 1 THEN ' · leída' ELSE ' · abierta' END FROM criba72 ORDER BY id")?),
        "prensa" => ("Prensa".into(), textos(conn, "SELECT tema || ' · ' || COALESCE(traduccion, original) FROM prensa WHERE importa IS NULL OR importa = 1 ORDER BY id DESC")?),
        "capsulas" => ("Cápsulas".into(), textos(conn, "SELECT ruta FROM capsulas ORDER BY id DESC")?),
        "feed" => ("Feed".into(), textos(conn, "SELECT fuente || ' · ' || titulo FROM feed ORDER BY id DESC")?),
        "tudia" => ("Tu día".into(), textos(conn, "SELECT fecha || ' · habló ' || hablo || ' · caminó ' || camino FROM uso_dia ORDER BY fecha DESC")?),
        "mapamundi" => ("Mapamundi".into(), textos(conn, "SELECT region || ' · ' || COUNT(*) FROM lugares WHERE region != '' GROUP BY region")?),
        "idiomas" => ("Idiomas".into(), textos(conn, "SELECT codigo || ' · ' || nombre FROM idiomas ORDER BY nombre")?),
        "aprender" => ("Aprender".into(), textos(conn, "SELECT nombre FROM dominios ORDER BY nombre")?),
        "academia" => {
            let mut lineas = Vec::new();
            for (rotulo, sql) in [
                ("Dominios", "SELECT nombre FROM dominios ORDER BY nombre"),
                ("Idiomas", "SELECT codigo || ' · ' || nombre FROM idiomas ORDER BY nombre"),
                ("Librería", "SELECT titulo || ' · ' || autor FROM obras ORDER BY titulo"),
            ] {
                let filas = textos(conn, sql)?;
                if !filas.is_empty() {
                    lineas.push(rotulo.into());
                    lineas.extend(filas);
                }
            }
            ("Academia".into(), lineas)
        }
        "plata" => {
            let mut lineas = Vec::new();
            let cuentas = textos(conn, "SELECT tipo || ' · ' || nombre FROM tesoro_cuentas ORDER BY nombre")?;
            if !cuentas.is_empty() {
                lineas.push("Cuentas".into());
                lineas.extend(cuentas);
            }
            let movimientos = textos(conn, "SELECT fecha || ' · ' || tipo || ' · ' || monto || ' · ' || detalle FROM movimientos ORDER BY id DESC LIMIT 20")?;
            if !movimientos.is_empty() {
                lineas.push("Movimientos".into());
                lineas.extend(movimientos);
            }
            ("Plata".into(), lineas)
        }
        "corpus" => ("Corpus".into(), textos(conn, "SELECT titulo FROM corpus WHERE estado != 'retirada' ORDER BY id DESC LIMIT 20")?),
        "cuadernos" => ("Cuadernos".into(), textos(conn, "SELECT titulo FROM cuadernos ORDER BY id")?),
        "libreria" => ("Librería".into(), textos(conn, "SELECT titulo || ' · ' || autor FROM obras ORDER BY titulo")?),
        "entidades" => ("Entidades".into(), textos(conn, "SELECT tipo || ' · ' || nombre FROM entidades ORDER BY nombre")?),
        "taller" => ("Taller".into(), textos(conn, "SELECT tipo || ' · ' || titulo FROM artefactos ORDER BY id DESC")?),
        "radar" => ("Radar".into(), textos(conn, "SELECT fuente || ' · ' || consulta FROM radar ORDER BY id DESC")?),
        "aire" => {
            let mut panorama = aire::panorama(conn)?;
            let vacio = panorama.get("lineas").and_then(serde_json::Value::as_array).map(|a| a.is_empty()).unwrap_or(true);
            if let Some(mapa) = panorama.as_object_mut() {
                mapa.insert("espacio".into(), serde_json::json!("aire"));
                mapa.insert("titulo".into(), serde_json::json!("Aire"));
                mapa.insert("vacio".into(), serde_json::json!(vacio));
            }
            return Ok(panorama);
        }
        "cuentas" => ("Redes".into(), criba_red::lineas(conn)?),
        "discovery" => ("Discovery".into(), textos(conn, "SELECT fuente || ' · ' || consulta FROM exploraciones ORDER BY id DESC")?),
        "fragua" => ("Fragua".into(), textos(conn, "SELECT '#' || id || ' ' || estado || ' · ' || titulo FROM fragua ORDER BY id DESC")?),
        "chiwt" => ("Chiwt".into(), crate::chiwt::lineas(conn)?),
        "revision" => ("Para validar".into(), validar::listar(conn)?.into_iter().map(|i| format!("#{} {} · {}", i.id, i.accion, i.titulo)).collect()),
        "grafo" => ("Grafo".into(), textos(conn, "SELECT nombre FROM grafo_nodos ORDER BY nombre")?),
        "liga" | "agentes" => ("Liga".into(), textos(conn, "SELECT id || ' · ' || clase || ' · ' || estado FROM agentes ORDER BY id")?),
        "informe" => ("Informe".into(), textos(conn, "SELECT texto FROM mensajes WHERE rol = 'mastropiero' ORDER BY id DESC LIMIT 3")?),
        "campanas" => ("Campañas".into(), textos(conn, "SELECT estado || ' · ' || nombre FROM campanas ORDER BY id DESC")?),
        "observatorio" => ("Observatorio".into(), textos(conn, "SELECT titulo FROM observatorio ORDER BY id DESC")?),
        otro => (otro.into(), Vec::new()),
    };
    Ok(serde_json::json!({
        "espacio": espacio,
        "titulo": titulo,
        "lineas": lineas,
        "vacio": lineas.is_empty()
    }))
}

/// Un solo golpe para la mesa: el día, la mano, la liga y la matriz.
pub fn mesa(conn: &Connection) -> Result<Value> {
    let fecha = crate::fecha_local();
    let trato: String = conn
        .query_row(
            "SELECT COALESCE(trato, 'Lautaro') FROM cuentas WHERE rol = 'creador' ORDER BY id LIMIT 1",
            [],
            |f| f.get(0),
        )
        .unwrap_or_else(|_| "Lautaro".into());
    let nota: String = conn
        .query_row("SELECT nota FROM jornadas WHERE fecha = ?1", [&fecha], |f| f.get(0))
        .unwrap_or_default();
    let bloques: Vec<Value> = territorio::bloqueos(conn, &fecha)?
        .into_iter()
        .map(|b| {
            json!({
                "titulo": b.titulo,
                "inicio": b.inicio,
                "fin": b.fin,
                "todo_el_dia": b.todo_el_dia,
            })
        })
        .collect();
    let misiones = misiones::listar(conn)?;
    let principal = misiones.iter().find(|m| m.nivel == "principal").map(mision_json);
    let primarias: Vec<Value> = misiones.iter().filter(|m| m.nivel == "primaria").map(mision_json).collect();
    let mut ambito = nota.clone();
    for linea in territorio::del_dia(conn, &fecha)? {
        ambito.push(' ');
        ambito.push_str(&linea);
    }
    let disparos = misiones::marcar_disparos(conn, &ambito)?;
    let disparadas: Vec<Value> = misiones
        .iter()
        .filter(|m| m.nivel == "terciaria" && disparos.contains(&m.id))
        .map(mision_json)
        .collect();
    let fichas: Vec<Value> = liga::roster(conn)?
        .into_iter()
        .map(|ficha| {
            json!({
                "id": ficha.id,
                "clase": ficha.clase,
                "sigla": sigla(&ficha.clase),
                "xp": ficha.xp,
                "estado": ficha.estado,
            })
        })
        .collect();
    let lapidas: Vec<Value> = liga::lapidas_recientes(conn)?
        .into_iter()
        .map(|lapida| {
            json!({
                "id": lapida.id,
                "clase": lapida.clase,
                "sigla": sigla(&lapida.clase),
                "xp": lapida.xp,
                "causa": lapida.causa,
            })
        })
        .collect();
    let tareas: Vec<Value> = liga::en_juego(conn)?
        .into_iter()
        .map(|tarea| {
            json!({
                "id": tarea.id,
                "clase": tarea.clase,
                "sigla": sigla(&tarea.clase),
                "estado": tarea.estado,
                "asignada_a": tarea.asignada_a,
            })
        })
        .collect();
    let (linea, linea_de) = ultima_linea(conn)?;
    let ahora = chrono::Local::now();
    Ok(json!({
        "trato": trato,
        "fecha": fecha,
        "titulo": crate::titulo_de_fecha(&fecha),
        "minuto": ahora.hour() * 60 + ahora.minute(),
        "bloques": bloques,
        "principal": principal,
        "primarias": primarias,
        "disparadas": disparadas,
        "fichas": fichas,
        "lapidas": lapidas,
        "tareas": tareas,
        "linea": linea,
        "linea_de": linea_de,
        "dominios": dominios_vivos(conn, &fecha)?,
    }))
}

fn mision_json(mision: &misiones::Mision) -> Value {
    json!({
        "id": mision.id,
        "nivel": mision.nivel,
        "titulo": mision.titulo,
        "estado": mision.estado,
        "progreso": mision.progreso,
    })
}

fn sigla(clase: &str) -> String {
    liga::CLASES
        .iter()
        .find(|(nombre, _)| *nombre == clase)
        .map(|(_, marca)| (*marca).to_string())
        .unwrap_or_else(|| clase.chars().take(3).collect::<String>().to_uppercase())
}

fn ultima_linea(conn: &Connection) -> Result<(String, String)> {
    let cronica: Option<(String, i64)> = conn
        .query_row("SELECT texto, en FROM cronica ORDER BY id DESC LIMIT 1", [], |f| Ok((f.get(0)?, f.get(1)?)))
        .optional()?;
    let voz: Option<(String, i64)> = conn
        .query_row(
            "SELECT texto, creado_en FROM mensajes WHERE rol = 'mastropiero' ORDER BY id DESC LIMIT 1",
            [],
            |f| Ok((f.get(0)?, f.get(1)?)),
        )
        .optional()?;
    Ok(match (cronica, voz) {
        (Some((texto, en)), Some((dicha, cuando))) => {
            if en >= cuando {
                (texto, "cronica".into())
            } else {
                (dicha, "mastropiero".into())
            }
        }
        (Some((texto, _)), None) => (texto, "cronica".into()),
        (None, Some((dicha, _))) => (dicha, "mastropiero".into()),
        (None, None) => (String::new(), String::new()),
    })
}

fn dominios_vivos(conn: &Connection, fecha: &str) -> Result<Vec<String>> {
    let pares: &[(&str, &[&str])] = &[
        (
            "Captura",
            &[
                "SELECT COUNT(*) FROM capturas WHERE creada_en > 0 AND date(creada_en / 1000, 'unixepoch', 'localtime') = ?1",
                "SELECT COUNT(*) FROM cargas WHERE creada_en > 0 AND date(creada_en / 1000, 'unixepoch', 'localtime') = ?1",
            ],
        ),
        (
            "Criba",
            &[
                "SELECT COUNT(*) FROM criba_votos WHERE creada_en > 0 AND date(creada_en / 1000, 'unixepoch', 'localtime') = ?1",
                "SELECT COUNT(*) FROM hipotesis WHERE creada_en > 0 AND date(creada_en / 1000, 'unixepoch', 'localtime') = ?1",
                "SELECT COUNT(*) FROM criba72 WHERE creada_en > 0 AND date(creada_en / 1000, 'unixepoch', 'localtime') = ?1",
                "SELECT COUNT(*) FROM mano_partidas WHERE creada_en > 0 AND date(creada_en / 1000, 'unixepoch', 'localtime') = ?1",
            ],
        ),
        (
            "Biblioteca",
            &[
                "SELECT COUNT(*) FROM corpus WHERE creado_en > 0 AND date(creado_en / 1000, 'unixepoch', 'localtime') = ?1",
                "SELECT COUNT(*) FROM cuadernos WHERE creada_en > 0 AND date(creada_en / 1000, 'unixepoch', 'localtime') = ?1",
                "SELECT COUNT(*) FROM obras WHERE creada_en > 0 AND date(creada_en / 1000, 'unixepoch', 'localtime') = ?1",
            ],
        ),
        (
            "Memoria",
            &[
                "SELECT COUNT(*) FROM memoria WHERE creada_en > 0 AND date(creada_en / 1000, 'unixepoch', 'localtime') = ?1",
                "SELECT COUNT(*) FROM quantomos WHERE creada_en > 0 AND date(creada_en / 1000, 'unixepoch', 'localtime') = ?1",
            ],
        ),
        (
            "Territorio",
            &[
                "SELECT COUNT(*) FROM brujula_notas WHERE fecha = ?1",
                "SELECT COUNT(*) FROM eventos_cal WHERE fecha = ?1",
                "SELECT COUNT(*) FROM lugares WHERE creada_en > 0 AND date(creada_en / 1000, 'unixepoch', 'localtime') = ?1",
                "SELECT COUNT(*) FROM linea WHERE cuando_ms > 0 AND date(cuando_ms / 1000, 'unixepoch', 'localtime') = ?1",
            ],
        ),
        (
            "Finanzas",
            &[
                "SELECT COUNT(*) FROM movimientos WHERE fecha = ?1 OR (creada_en > 0 AND date(creada_en / 1000, 'unixepoch', 'localtime') = ?1)",
            ],
        ),
        (
            "Derecho",
            &[
                "SELECT COUNT(*) FROM logos_fuentes WHERE creada_en > 0 AND date(creada_en / 1000, 'unixepoch', 'localtime') = ?1",
                "SELECT COUNT(*) FROM logos_organos WHERE creada_en > 0 AND date(creada_en / 1000, 'unixepoch', 'localtime') = ?1",
                "SELECT COUNT(*) FROM cuentas_servicio WHERE creada_en > 0 AND date(creada_en / 1000, 'unixepoch', 'localtime') = ?1",
            ],
        ),
        (
            "Vitalidad",
            &[
                "SELECT COUNT(*) FROM salud WHERE fecha = ?1 OR (creada_en > 0 AND date(creada_en / 1000, 'unixepoch', 'localtime') = ?1)",
                "SELECT COUNT(*) FROM suenos WHERE creada_en > 0 AND date(creada_en / 1000, 'unixepoch', 'localtime') = ?1",
                "SELECT COUNT(*) FROM habitos WHERE creada_en > 0 AND date(creada_en / 1000, 'unixepoch', 'localtime') = ?1",
            ],
        ),
    ];
    let mut vivos = Vec::new();
    for (dominio, consultas) in pares {
        for sql in *consultas {
            let n: i64 = conn.query_row(sql, [fecha], |f| f.get(0))?;
            if n > 0 {
                vivos.push((*dominio).to_string());
                break;
            }
        }
    }
    Ok(vivos)
}

fn textos(conn: &Connection, sql: &str) -> Result<Vec<String>> {
    let mut stmt = conn.prepare(sql)?;
    let filas = stmt.query_map([], |f| f.get(0))?;
    let mut out = Vec::new();
    for fila in filas {
        out.push(fila?);
    }
    Ok(out)
}
