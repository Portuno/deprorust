//! La bandeja: lo que espera un sí. Nada de esto se aplica solo.

use rusqlite::{params, Connection, OptionalExtension};
use serde_json::Value;

use crate::{ahora_ms, pedido, Error, Result};

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Item {
    pub id: i64,
    pub accion: String,
    pub titulo: String,
    pub estado: String,
}

pub fn anotar(conn: &Connection, accion: &str, titulo: &str, dato: &Value) -> Result<i64> {
    conn.execute(
        "INSERT INTO validaciones (accion, titulo, dato, estado, creada_en) VALUES (?1, ?2, ?3, 'pendiente', ?4)",
        params![accion, titulo, dato.to_string(), ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn pendiente_con_titulo(conn: &Connection, titulo: &str) -> Result<bool> {
    let n: i64 = conn.query_row(
        "SELECT COUNT(*) FROM validaciones WHERE estado = 'pendiente' AND titulo = ?1",
        [titulo],
        |f| f.get(0),
    )?;
    Ok(n > 0)
}

pub fn exigir(conn: &Connection, accion: &str, args: &Value) -> Result<()> {
    if pedido::si(args) {
        return Ok(());
    }
    let mut dato = args.clone();
    if let Some(obj) = dato.as_object_mut() {
        obj.insert("confirmado".into(), Value::Bool(true));
        obj.insert("accion".into(), Value::String(accion.into()));
    }
    let mut titulo = pedido::texto(args, "texto");
    if titulo.is_empty() {
        titulo = pedido::texto(args, "titulo");
    }
    if titulo.is_empty() {
        titulo = accion.to_string();
    }
    let id = anotar(conn, accion, &titulo, &dato)?;
    Err(Error(format!("Hace falta un sí explícito. Quedó en la bandeja #{id}.")))
}

pub fn listar(conn: &Connection) -> Result<Vec<Item>> {
    let mut stmt = conn.prepare(
        "SELECT id, accion, titulo, estado FROM validaciones WHERE estado = 'pendiente' ORDER BY id",
    )?;
    let filas = stmt.query_map([], |f| {
        Ok(Item { id: f.get(0)?, accion: f.get(1)?, titulo: f.get(2)?, estado: f.get(3)? })
    })?;
    let mut out = Vec::new();
    for fila in filas {
        out.push(fila?);
    }
    Ok(out)
}

pub struct Tomada {
    pub accion: String,
    pub args: Value,
    pub seguir: bool,
}

pub fn tomar(conn: &Connection, id: i64, aceptar: bool) -> Result<Tomada> {
    let (accion, dato, estado): (String, String, String) = conn
        .query_row(
            "SELECT accion, dato, estado FROM validaciones WHERE id = ?1",
            [id],
            |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?)),
        )
        .optional()?
        .ok_or_else(|| Error(format!("No está la validación #{id}.")))?;
    if estado != "pendiente" {
        return Err(Error(format!("La validación #{id} ya está {estado}.")));
    }
    if !aceptar {
        conn.execute("UPDATE validaciones SET estado = 'descartada' WHERE id = ?1", [id])?;
        return Ok(Tomada { accion, args: Value::Null, seguir: false });
    }
    let args: Value = serde_json::from_str(&dato).unwrap_or(Value::Null);
    Ok(Tomada { accion, args, seguir: true })
}

pub fn cerrar(conn: &Connection, id: i64) -> Result<()> {
    conn.execute("UPDATE validaciones SET estado = 'hecha' WHERE id = ?1", [id])?;
    Ok(())
}

pub fn decision(conn: &Connection, tipo: &str, referencia: &str, accion: &str, deshacer: &Value) -> Result<i64> {
    conn.execute(
        "INSERT INTO decisiones (tipo, referencia, accion, deshacer, creada_en) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![tipo, referencia, accion, deshacer.to_string(), ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn bandeja(conn: &Connection) -> Result<Value> {
    let mut grupos = Vec::new();
    empujar(&mut grupos, grupo_montos(conn)?);
    empujar(&mut grupos, grupo_primarias(conn)?);
    empujar(&mut grupos, grupo_inventario(conn)?);
    empujar(&mut grupos, grupo_recuerdos(conn)?);
    empujar(&mut grupos, grupo_suenos(conn)?);
    empujar(&mut grupos, grupo_tesoro(conn)?);
    empujar(&mut grupos, grupo_propuestas(conn)?);
    empujar(&mut grupos, grupo_quantomos_propuesta(conn)?);
    empujar(&mut grupos, grupo_proto(conn)?);
    grupos.sort_by(|a, b| {
        let pa = a["peso"].as_f64().unwrap_or(0.0) * (a["n"].as_i64().unwrap_or(0).min(10) as f64);
        let pb = b["peso"].as_f64().unwrap_or(0.0) * (b["n"].as_i64().unwrap_or(0).min(10) as f64);
        pb.partial_cmp(&pa).unwrap_or(std::cmp::Ordering::Equal)
    });
    let total: i64 = grupos
        .iter()
        .filter(|g| g["peso"].as_f64().unwrap_or(0.0) >= 0.5)
        .map(|g| g["n"].as_i64().unwrap_or(0))
        .sum();
    Ok(serde_json::json!({ "grupos": grupos, "total": total, "hechoSolo": hecho_solo(conn), "ofertas": [] }))
}

pub fn resolver_tipo(conn: &Connection, tipo: &str, id: i64, accion: &str, edicion: &str) -> Result<Value> {
    let aceptar = accion == "aceptar";
    if accion != "aceptar" && accion != "descartar" {
        return Err(Error("Aceptar o descartar.".into()));
    }
    let edicion = edicion.trim();
    if aceptar && !edicion.is_empty() {
        aplicar_edicion(conn, tipo, id, edicion)?;
    }
    let hecho = match tipo {
        "monto" => {
            if aceptar {
                crate::finanzas::aceptar_sugerido(conn, id)?;
            } else {
                crate::finanzas::descartar_sugerido(conn, id)?;
            }
            "monto"
        }
        "primaria" => {
            let estado = if aceptar { "activa" } else { "descartada" };
            conn.execute("UPDATE misiones SET estado = ?1 WHERE id = ?2", params![estado, id])?;
            "primaria"
        }
        "inventario" => {
            let estado = if aceptar { "vigente" } else { "archivado" };
            conn.execute("UPDATE inventario SET estado = ?1 WHERE id = ?2", params![estado, id])?;
            "inventario"
        }
        "recuerdo" => {
            if aceptar {
                crate::memoria::revisar(conn, id)?;
            } else {
                crate::memoria::archivar(conn, id)?;
            }
            "recuerdo"
        }
        "sueno" => {
            let (accion, dato, estado): (String, String, String) = conn
                .query_row("SELECT accion, dato, estado FROM validaciones WHERE id = ?1", [id], |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?)))
                .map_err(|_| Error(format!("No está el sueño de la bandeja #{id}.")))?;
            if estado != "pendiente" {
                return Err(Error(format!("La validación #{id} ya está {estado}.")));
            }
            if aceptar {
                let valor: Value = serde_json::from_str(&dato).unwrap_or(Value::Null);
                let estado_sueno = match accion.as_str() {
                    "podar_sueno" => "podado",
                    "puente_sueno" => "puente",
                    _ => "fusionado",
                };
                if let Some(a) = valor.get("a").and_then(Value::as_i64) {
                    conn.execute("UPDATE suenos SET estado = ?1 WHERE id = ?2", params![estado_sueno, a])?;
                }
                if let Some(b) = valor.get("b").and_then(Value::as_i64) {
                    conn.execute("UPDATE suenos SET estado = ?1 WHERE id = ?2", params![estado_sueno, b])?;
                }
                cerrar(conn, id)?;
            } else {
                conn.execute("UPDATE validaciones SET estado = 'descartada' WHERE id = ?1", [id])?;
            }
            "sueno"
        }
        "tesoro" => {
            if aceptar {
                crate::finanzas::firmar(conn, id, &serde_json::json!({"confirmado": true}))?;
            } else {
                conn.execute("UPDATE tesoro_asientos SET estado = 'rechazado' WHERE id = ?1", [id])?;
            }
            "tesoro"
        }
        "propuesta" => {
            let estado = if aceptar { "en_curso" } else { "descartada" };
            conn.execute("UPDATE fragua SET estado = ?1 WHERE id = ?2", params![estado, id])?;
            "propuesta"
        }
        "quantomo_propuesta" => {
            if aceptar {
                crate::quantomos::superar(conn, id)?;
            } else {
                conn.execute("UPDATE quantomos SET estado = 'descartado' WHERE id = ?1", [id])?;
            }
            "quantomo_propuesta"
        }
        otro => return Err(Error(format!("«{otro}» se resuelve en su sección."))),
    };
    let verbo = if !aceptar {
        "rechazada"
    } else if edicion.is_empty() {
        "aceptada"
    } else {
        "editada"
    };
    decision(conn, tipo, &id.to_string(), verbo, &serde_json::json!({"que": hecho, "id": id}))?;
    Ok(serde_json::json!({"tipo": tipo, "id": id, "accion": verbo}))
}

fn empujar(grupos: &mut Vec<Value>, grupo: Option<Value>) {
    if let Some(grupo) = grupo {
        grupos.push(grupo);
    }
}

fn grupo_montos(conn: &Connection) -> Result<Option<Value>> {
    let filas = filas(
        conn,
        "SELECT id, descripcion, monto, fecha FROM movimientos_sugeridos WHERE estado = 'pendiente' ORDER BY id DESC LIMIT 8",
        |f| {
            let id: i64 = f.get(0)?;
            let desc: String = f.get(1)?;
            let monto: f64 = f.get(2)?;
            let fecha: String = f.get(3)?;
            Ok(serde_json::json!({"id": id, "texto": format!("{desc}: {monto}"), "sub": fecha}))
        },
    )?;
    let n: i64 = contar(conn, "SELECT COUNT(*) FROM movimientos_sugeridos WHERE estado = 'pendiente'")?;
    Ok(grupo_n("monto", "Montos que contaste", 3.0, n, filas, acciones()))
}

fn grupo_primarias(conn: &Connection) -> Result<Option<Value>> {
    let filas = filas(
        conn,
        "SELECT id, titulo, detalle FROM misiones WHERE personaje = 'jugador' AND nivel IN ('primaria', 'principal') AND estado = 'sugerida' ORDER BY id DESC LIMIT 8",
        |f| Ok(serde_json::json!({"id": f.get::<_, i64>(0)?, "texto": f.get::<_, String>(1)?, "sub": f.get::<_, Option<String>>(2)?})),
    )?;
    let n: i64 = contar(conn, "SELECT COUNT(*) FROM misiones WHERE personaje = 'jugador' AND nivel IN ('primaria', 'principal') AND estado = 'sugerida'")?;
    Ok(grupo_n("primaria", "Primarias que te propone", 3.0, n, filas, acciones()))
}

fn grupo_inventario(conn: &Connection) -> Result<Option<Value>> {
    let filas = filas(
        conn,
        "SELECT id, nombre, detalle FROM inventario WHERE personaje = 'jugador' AND estado = 'sugerido' ORDER BY id DESC LIMIT 8",
        |f| Ok(serde_json::json!({"id": f.get::<_, i64>(0)?, "texto": f.get::<_, String>(1)?, "sub": f.get::<_, String>(2)?})),
    )?;
    let n: i64 = contar(conn, "SELECT COUNT(*) FROM inventario WHERE personaje = 'jugador' AND estado = 'sugerido'")?;
    Ok(grupo_n("inventario", "Lo que tenés (según lo que contaste)", 1.0, n, filas, acciones()))
}

fn grupo_recuerdos(conn: &Connection) -> Result<Option<Value>> {
    let filas = filas(
        conn,
        "SELECT id, texto, fecha FROM memoria WHERE estado = 'vigente' AND revisada = 0 AND creada_por = 'escriba' ORDER BY id DESC LIMIT 8",
        |f| Ok(serde_json::json!({"id": f.get::<_, i64>(0)?, "texto": f.get::<_, String>(1)?, "sub": f.get::<_, String>(2)?})),
    )?;
    let n: i64 = contar(conn, "SELECT COUNT(*) FROM memoria WHERE estado = 'vigente' AND revisada = 0 AND creada_por = 'escriba'")?;
    Ok(grupo_n("recuerdo", "Lo que anotó de vos", 1.0, n, filas, acciones()))
}

fn grupo_suenos(conn: &Connection) -> Result<Option<Value>> {
    let filas = filas(
        conn,
        "SELECT id, titulo FROM validaciones WHERE estado = 'pendiente' AND accion IN ('juntar_suenos', 'puente_sueno', 'podar_sueno') ORDER BY id DESC LIMIT 8",
        |f| Ok(serde_json::json!({"id": f.get::<_, i64>(0)?, "texto": f.get::<_, String>(1)?, "sub": "sueño"})),
    )?;
    let n = filas.len() as i64;
    Ok(grupo_n("sueno", "Sueños para decidir", 1.0, n, filas, acciones()))
}

fn grupo_tesoro(conn: &Connection) -> Result<Option<Value>> {
    let filas = filas(
        conn,
        "SELECT id, detalle, monto FROM tesoro_asientos WHERE estado = 'propuesta' ORDER BY id DESC LIMIT 8",
        |f| Ok(serde_json::json!({"id": f.get::<_, i64>(0)?, "texto": f.get::<_, String>(1)?, "sub": f.get::<_, String>(2)?})),
    )?;
    let n: i64 = contar(conn, "SELECT COUNT(*) FROM tesoro_asientos WHERE estado = 'propuesta'")?;
    Ok(grupo_n("tesoro", "Asientos del monedero", 2.0, n, filas, acciones()))
}

fn grupo_propuestas(conn: &Connection) -> Result<Option<Value>> {
    let filas = filas(
        conn,
        "SELECT id, titulo, plan FROM fragua WHERE estado = 'abierta' ORDER BY id DESC LIMIT 8",
        |f| Ok(serde_json::json!({"id": f.get::<_, i64>(0)?, "texto": f.get::<_, String>(1)?, "sub": f.get::<_, String>(2)?})),
    )?;
    let n: i64 = contar(conn, "SELECT COUNT(*) FROM fragua WHERE estado = 'abierta'")?;
    Ok(grupo_n("propuesta", "Propuestas de mejora (La Fragua)", 0.5, n, filas, acciones()))
}

fn grupo_quantomos_propuesta(conn: &Connection) -> Result<Option<Value>> {
    let filas = filas(
        conn,
        "SELECT id, texto FROM quantomos WHERE estado = 'propuesta' ORDER BY id DESC LIMIT 8",
        |f| Ok(serde_json::json!({"id": f.get::<_, i64>(0)?, "texto": f.get::<_, String>(1)?, "sub": "propuesta"})),
    )?;
    let n: i64 = contar(conn, "SELECT COUNT(*) FROM quantomos WHERE estado = 'propuesta'")?;
    Ok(grupo_n("quantomo_propuesta", "Propuestas de quántomo", 0.5, n, filas, acciones()))
}

fn grupo_proto(conn: &Connection) -> Result<Option<Value>> {
    let n: i64 = contar(conn, "SELECT COUNT(*) FROM quantomos WHERE estado = 'proto'")?;
    if n == 0 {
        return Ok(None);
    }
    Ok(Some(serde_json::json!({
        "tipo": "quantomo",
        "nombre": "Quántomos proto para pesar",
        "n": n,
        "peso": 0.2,
        "items": [],
        "acciones": null,
        "ir": "quantomos",
    })))
}

fn grupo_n(tipo: &str, nombre: &str, peso: f64, n: i64, items: Vec<Value>, acciones: Value) -> Option<Value> {
    if n == 0 {
        return None;
    }
    Some(serde_json::json!({
        "tipo": tipo,
        "nombre": nombre,
        "n": n,
        "peso": peso,
        "items": items,
        "acciones": acciones,
        "ir": null,
    }))
}

fn acciones() -> Value {
    serde_json::json!([["aceptar", "✓"], ["descartar", "✕"]])
}

fn contar(conn: &Connection, sql: &str) -> Result<i64> {
    Ok(conn.query_row(sql, [], |f| f.get(0)).unwrap_or(0))
}

fn hecho_solo(conn: &Connection) -> Vec<Value> {
    filas(
        conn,
        "SELECT id, tipo, referencia FROM decisiones WHERE accion = 'auto' ORDER BY id DESC LIMIT 8",
        |f| Ok(serde_json::json!({"id": f.get::<_, i64>(0)?, "tipo": f.get::<_, String>(1)?, "ref": f.get::<_, String>(2)?})),
    )
    .unwrap_or_default()
}

fn aplicar_edicion(conn: &Connection, tipo: &str, id: i64, texto: &str) -> Result<()> {
    let sql = match tipo {
        "monto" => "UPDATE movimientos_sugeridos SET descripcion = ?1 WHERE id = ?2",
        "recuerdo" => "UPDATE memoria SET texto = ?1 WHERE id = ?2",
        "primaria" => "UPDATE misiones SET titulo = ?1 WHERE id = ?2",
        "inventario" => "UPDATE inventario SET nombre = ?1 WHERE id = ?2",
        _ => return Ok(()),
    };
    conn.execute(sql, params![texto, id])?;
    Ok(())
}

fn filas(conn: &Connection, sql: &str, mapa: impl Fn(&rusqlite::Row<'_>) -> rusqlite::Result<Value>) -> Result<Vec<Value>> {
    let mut stmt = match conn.prepare(sql) {
        Ok(stmt) => stmt,
        Err(_) => return Ok(Vec::new()),
    };
    let mut out = Vec::new();
    let filas = stmt.query_map([], mapa)?;
    for fila in filas {
        out.push(fila?);
    }
    Ok(out)
}
