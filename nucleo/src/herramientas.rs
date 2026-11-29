//! El juego chico de herramientas del chat. Leer no cambia nada. Actuar escribe en el espacio.

use rusqlite::Connection;
use serde_json::{json, Value};

use crate::{api, chat_reglas, corpus, liga, memoria, misiones, Error, Result};

pub fn esquema() -> Value {
    let mut lista = vec![
        herramienta("buscar_corpus", "Busca en el archivo y devuelve piezas con id.", json!({"consulta": {"type": "string"}}), &["consulta"]),
        herramienta("ver_misiones", "Las misiones abiertas del jugador.", json!({}), &[]),
        herramienta("ver_roster", "Las fichas vivas de la liga.", json!({}), &[]),
        herramienta("ver_memoria", "Los recuerdos vigentes.", json!({}), &[]),
        herramienta("recordar", "Anota un recuerdo del operador. No duplica el mismo texto.", json!({"texto": {"type": "string"}, "tipo": {"type": "string"}}), &["texto"]),
        herramienta("forjar", "Forja un agente de una clase. El Omnívoro no se forja.", json!({"clase": {"type": "string"}}), &["clase"]),
        herramienta("publicar", "Publica un encargo en el bus.", json!({"clase": {"type": "string"}, "texto": {"type": "string"}}), &["clase", "texto"]),
        herramienta("tick", "Un tick de la liga: purga, reparte y corre.", json!({}), &[]),
    ];
    lista.extend(api::catalogo());
    Value::Array(lista)
}

pub fn ejecutar(conn: &Connection, nombre: &str, args: &Value) -> Result<Value> {
    let texto = |clave: &str| args.get(clave).and_then(Value::as_str).unwrap_or("").to_string();
    match nombre {
        "buscar_corpus" => {
            let piezas = corpus::buscar(conn, &texto("consulta"), 5)?;
            Ok(json!({
                "piezas": piezas.iter().map(|p| json!({"id": p.id, "titulo": p.titulo})).collect::<Vec<_>>()
            }))
        }
        "ver_misiones" => Ok(serde_json::to_value(misiones::listar(conn)?).unwrap_or(json!([]))),
        "ver_roster" => Ok(serde_json::to_value(liga::roster(conn)?).unwrap_or(json!([]))),
        "ver_memoria" => Ok(serde_json::to_value(memoria::listar(conn)?).unwrap_or(json!([]))),
        "recordar" => {
            let tipo = texto("tipo");
            let tipo = if tipo.is_empty() { "hecho" } else { &tipo };
            Ok(serde_json::to_value(memoria::recordar(conn, &texto("texto"), tipo, None)?).unwrap_or(json!({})))
        }
        "forjar" => Ok(serde_json::to_value(liga::forjar(conn, &texto("clase"), None)?).unwrap_or(json!({}))),
        "publicar" => Ok(serde_json::to_value(liga::publicar(conn, &texto("clase"), &texto("texto"), None)?).unwrap_or(json!({}))),
        "tick" => Ok(serde_json::to_value(liga::tick(conn)?).unwrap_or(json!([]))),
        otro => api::ejecutar(conn, otro, &chat_reglas::filtrar_confirmado(conn, args)),
    }
}

fn herramienta(nombre: &str, descripcion: &str, propiedades: Value, requeridos: &[&str]) -> Value {
    json!({
        "type": "function",
        "function": {
            "name": nombre,
            "description": descripcion,
            "parameters": {
                "type": "object",
                "properties": propiedades,
                "required": requeridos
            }
        }
    })
}
