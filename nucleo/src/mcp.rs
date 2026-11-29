//! Puerta MCP por stdin: solo lectura del archivo, sin credenciales y sin escrituras.

use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

use crate::{clima, corpus, entidades, liga, memoria, misiones, Error, Result};

const TOPE_POR_MINUTO: usize = 60;
const VERSIONES: &[&str] = &["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

pub const INSTRUCCIONES: &str = "Deprocast de solo lectura. Citá las piezas con [#id]. No escribe, no publica y no muestra credenciales. Tope de 60 llamadas por minuto. Una notificación no espera respuesta.";

/// La ficha del servidor propio: nombre, contrato y herramientas. Sin la llamada a MCP ajenos.
pub fn ficha() -> Value {
    json!({
        "nombre": "deprocast",
        "titulo": "Deprocast",
        "version": "1.1.0",
        "instrucciones": INSTRUCCIONES,
        "transporte": "stdio",
        "tope_por_minuto": TOPE_POR_MINUTO,
        "herramientas": herramientas(),
    })
}

/// Lo que muestra la sección: ficha, bloque para pegar en un cliente, y los dos textos.
pub fn seccion() -> Value {
    let mut valor = ficha();
    let exe = std::env::current_exe()
        .ok()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "deprocast".into());
    let config = json!({
        "mcpServers": {
            "deprocast": {
                "command": exe,
                "args": ["mcp"]
            }
        }
    });
    valor["config"] = config.clone();
    valor["config_texto"] = serde_json::Value::String(serde_json::to_string_pretty(&config).unwrap_or_default());
    valor["ensenar"] = json!(include_str!("../../docs/mcp/ensenar.md"));
    valor["agentes"] = json!(include_str!("../../docs/mcp/agentes.md"));
    valor
}

pub fn servir(ruta: &Path) -> Result<()> {
    let stdin = std::io::stdin();
    let mut entrada = BufReader::new(stdin.lock());
    let mut salida = std::io::stdout().lock();
    let mut marcas = Vec::new();
    loop {
        let mut linea = String::new();
        let n = entrada
            .read_line(&mut linea)
            .map_err(|e| Error(format!("No pude leer el pedido MCP: {e}")))?;
        if n == 0 {
            break;
        }
        let linea = linea.trim();
        if linea.is_empty() {
            continue;
        }
        if let Some(respuesta) = despachar(ruta, linea, &mut marcas)? {
            writeln!(salida, "{respuesta}").map_err(|e| Error(format!("No pude responder: {e}")))?;
            salida.flush().map_err(|e| Error(format!("No pude responder: {e}")))?;
        }
    }
    Ok(())
}

#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn responder(ruta: &Path, mensaje: &str) -> Result<Option<String>> {
    let mut marcas = Vec::new();
    despachar(ruta, mensaje, &mut marcas)
}

fn despachar(ruta: &Path, mensaje: &str, marcas: &mut Vec<u64>) -> Result<Option<String>> {
    let pedido: Value = serde_json::from_str(mensaje)
        .map_err(|_| Error("El pedido MCP no es JSON.".into()))?;
    if pedido.is_array() {
        let mut respuestas = Vec::new();
        for uno in pedido.as_array().unwrap() {
            if let Some(respuesta) = uno_de(ruta, uno, marcas)? {
                respuestas.push(serde_json::from_str::<Value>(&respuesta).unwrap_or(json!({})));
            }
        }
        if respuestas.is_empty() {
            return Ok(None);
        }
        return Ok(Some(serde_json::to_string(&Value::Array(respuestas)).unwrap_or_else(|_| "[]".into())));
    }
    uno_de(ruta, &pedido, marcas)
}

fn uno_de(ruta: &Path, pedido: &Value, marcas: &mut Vec<u64>) -> Result<Option<String>> {
    let metodo = pedido.get("method").and_then(Value::as_str).unwrap_or("");
    let id = pedido.get("id").cloned();
    if id.is_none() {
        return Ok(None);
    }
    let id = id.unwrap();
    let params = pedido.get("params").cloned().unwrap_or(json!({}));
    let resultado = match metodo {
        "initialize" => {
            let pedida = params.get("protocolVersion").and_then(Value::as_str).unwrap_or("");
            let version = if VERSIONES.contains(&pedida) { pedida } else { VERSIONES[0] };
            Ok(json!({
                "protocolVersion": version,
                "capabilities": { "tools": { "listChanged": false } },
                "serverInfo": { "name": "deprocast", "title": "Deprocast", "version": "1.1.0" },
                "instructions": INSTRUCCIONES
            }))
        }
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": herramientas() })),
        "tools/call" => {
            let nombre = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or(json!({}));
            if !dentro_del_tope(marcas) {
                Ok(texto_mcp(&format!("Muchas llamadas: el tope es {TOPE_POR_MINUTO} por minuto."), true))
            } else {
                match llamar(ruta, nombre, &args) {
                    Ok(cuerpo) => Ok(texto_mcp(&cuerpo, false)),
                    Err(error) => Ok(texto_mcp(&error.0, true)),
                }
            }
        }
        "" => Err(Error("Falta el método.".into())),
        otro => Err(Error(format!("Método desconocido: {otro}"))),
    };
    match resultado {
        Ok(valor) => Ok(Some(rpc(&id, Some(valor), None))),
        Err(error) => Ok(Some(rpc(&id, None, Some(error.0)))),
    }
}

fn es_puente(nombre: &str) -> bool {
    nombre.contains("mcp_ajeno") || nombre.contains("mcp-ajeno")
}

fn llamar(ruta: &Path, nombre: &str, args: &Value) -> Result<String> {
    if es_puente(nombre) {
        return Err(Error("Esa herramienta no está en este MCP.".into()));
    }
    let conn = super::conectar(ruta)?;
    match nombre {
        "buscar_corpus" => {
            let consulta = argumento(args, "consulta");
            if consulta.is_empty() {
                return Err(Error("Falta la consulta.".into()));
            }
            let piezas = corpus::buscar(&conn, &consulta, 5)?;
            if piezas.is_empty() {
                return Ok("Nada en el archivo.".into());
            }
            Ok(corpus::citar(&piezas))
        }
        "leer_pieza" => {
            let id = args.get("id").and_then(Value::as_i64).ok_or_else(|| Error("Falta el id.".into()))?;
            let pieza = corpus::leer(&conn, id)?;
            let mut cuerpo: String = pieza.contenido.chars().take(4000).collect();
            if pieza.contenido.chars().count() > 4000 {
                cuerpo.push('…');
            }
            Ok(format!(
                "{} [#{}]\n{} · {}\n\n{cuerpo}",
                pieza.titulo, pieza.id, pieza.fuente, pieza.nivel
            ))
        }
        "ver_entidad" => {
            if let Some(id) = args.get("id").and_then(Value::as_i64) {
                let entidad = entidades::leer(&conn, id)?;
                return Ok(format!("{} · {} · {} piezas", entidad.tipo, entidad.nombre, entidad.piezas));
            }
            let nombre = argumento(args, "nombre");
            let halladas = entidades::por_nombre(&conn, &nombre)?;
            if halladas.is_empty() {
                return Ok("No está esa entidad.".into());
            }
            Ok(halladas
                .iter()
                .map(|e| format!("{} · {} · {} piezas", e.tipo, e.nombre, e.piezas))
                .collect::<Vec<_>>()
                .join("\n"))
        }
        "listar_entidades" => {
            let mut lista = entidades::listar(&conn)?;
            let tipo = argumento(args, "tipo");
            if !tipo.is_empty() {
                lista.retain(|e| e.tipo == tipo);
            }
            if lista.is_empty() {
                return Ok("No hay entidades.".into());
            }
            Ok(lista
                .iter()
                .map(|e| format!("{} · {}", e.tipo, e.nombre))
                .collect::<Vec<_>>()
                .join("\n"))
        }
        "ver_memoria" => {
            let mut lista = memoria::listar(&conn)?;
            let tipo = argumento(args, "tipo");
            if !tipo.is_empty() {
                lista.retain(|r| r.tipo == tipo);
            }
            if lista.is_empty() {
                return Ok("No hay recuerdos vigentes.".into());
            }
            Ok(lista
                .iter()
                .map(|r| format!("{} · {}", r.tipo, r.texto))
                .collect::<Vec<_>>()
                .join("\n"))
        }
        "ver_misiones" => {
            let mut lista = misiones::listar(&conn)?;
            let nivel = argumento(args, "nivel");
            if !nivel.is_empty() {
                lista.retain(|m| m.nivel == nivel);
            }
            if lista.is_empty() {
                return Ok("No hay misiones abiertas.".into());
            }
            Ok(lista
                .iter()
                .map(|m| format!("{} · {}", m.nivel, m.titulo))
                .collect::<Vec<_>>()
                .join("\n"))
        }
        "ver_dia" => {
            let hoy = super::dia(ruta)?;
            if hoy.nota.is_empty() {
                Ok(format!("{}\nSin nota.", hoy.titulo))
            } else {
                Ok(format!("{}\n{}", hoy.titulo, hoy.nota))
            }
        }
        "ver_roster" => {
            let fichas = liga::roster(&conn)?;
            if fichas.is_empty() {
                return Ok("La liga no tiene fichas.".into());
            }
            Ok(fichas
                .iter()
                .map(|f| {
                    let nombre = f.nombre.clone().unwrap_or_else(|| f.clase.clone());
                    format!("{} · {} · {} xp · {}", f.id, nombre, f.xp, f.estado)
                })
                .collect::<Vec<_>>()
                .join("\n"))
        }
        "ver_televisor" => {
            let dato = crate::televisor::ver(&conn)?;
            if dato.get("conectado").and_then(Value::as_bool) == Some(true) {
                Ok(format!(
                    "Conectada: {} · {}",
                    dato.get("nombre").and_then(Value::as_str).unwrap_or(""),
                    dato.get("anfitrion").and_then(Value::as_str).unwrap_or("")
                ))
            } else {
                Ok("No hay una tele conectada.".into())
            }
        }
        "clima" | "tiempo" => {
            let mut consulta = argumento(args, "consulta");
            if consulta.is_empty() {
                consulta = argumento(args, "texto");
            }
            let valor = clima::consultar(&conn, &consulta, nombre == "tiempo")?;
            Ok(valor.get("texto").and_then(Value::as_str).unwrap_or("").to_string())
        }
        "ver_historial" => {
            let mensajes = super::historial(ruta)?;
            if mensajes.is_empty() {
                return Ok("Todavía no hay turnos.".into());
            }
            Ok(mensajes
                .iter()
                .map(|m| format!("{}: {}", m.rol, m.texto))
                .collect::<Vec<_>>()
                .join("\n\n"))
        }
        "" => Err(Error("Falta la herramienta.".into())),
        otro => {
            let conn = super::conectar(ruta)?;
            let valor = super::api::ejecutar(&conn, otro, args)?;
            Ok(valor.to_string())
        }
    }
}

fn herramientas() -> Vec<Value> {
    vec![
        herramienta("buscar_corpus", "Busca en el archivo y cita con [#id]. No incluye piezas retiradas.", json!({"consulta": {"type": "string"}}), &["consulta"]),
        herramienta("leer_pieza", "Lee una pieza del archivo por id.", json!({"id": {"type": "integer"}}), &["id"]),
        herramienta("ver_entidad", "Una entidad por id o por nombre.", json!({"id": {"type": "integer"}, "nombre": {"type": "string"}}), &[]),
        herramienta("listar_entidades", "Entidades del archivo, con tope. Se puede filtrar por tipo.", json!({"tipo": {"type": "string"}}), &[]),
        herramienta("ver_memoria", "Recuerdos vigentes recientes.", json!({"tipo": {"type": "string"}}), &[]),
        herramienta("ver_misiones", "Misiones abiertas del jugador.", json!({"nivel": {"type": "string"}}), &[]),
        herramienta("ver_dia", "La fecha y la nota del día.", json!({}), &[]),
        herramienta("ver_roster", "Las fichas vivas de la liga.", json!({}), &[]),
        herramienta("ver_historial", "Los últimos turnos con Mastropiero.", json!({}), &[]),
        herramienta(
            "clima",
            "Parte meteorológico completo del lugar donde se percibe al usuario, o de la consulta.",
            json!({"consulta": {"type": "string"}, "texto": {"type": "string"}}),
            &[],
        ),
        herramienta(
            "tiempo",
            "Hora local y el mismo parte, del lugar percibido o de la consulta.",
            json!({"consulta": {"type": "string"}, "texto": {"type": "string"}}),
            &[],
        ),
        herramienta("ver_televisor", "La tele de la casa que quedó conectada. No la busca ni le pasa nada.", json!({}), &[]),
    ]
}

fn herramienta(nombre: &str, descripcion: &str, propiedades: Value, requeridos: &[&str]) -> Value {
    json!({
        "name": nombre,
        "description": descripcion,
        "inputSchema": {
            "type": "object",
            "properties": propiedades,
            "required": requeridos
        },
        "annotations": { "readOnlyHint": true, "openWorldHint": false }
    })
}

fn argumento(args: &Value, clave: &str) -> String {
    args.get(clave).and_then(Value::as_str).unwrap_or("").trim().to_string()
}

fn texto_mcp(cuerpo: &str, es_error: bool) -> Value {
    json!({
        "content": [{ "type": "text", "text": cuerpo }],
        "isError": es_error
    })
}

fn rpc(id: &Value, result: Option<Value>, error: Option<String>) -> String {
    let cuerpo = if let Some(mensaje) = error {
        json!({ "jsonrpc": "2.0", "id": id, "error": { "code": -32601, "message": mensaje } })
    } else {
        json!({ "jsonrpc": "2.0", "id": id, "result": result.unwrap_or(json!({})) })
    };
    serde_json::to_string(&cuerpo).unwrap_or_else(|_| r#"{"jsonrpc":"2.0","id":null,"error":{"code":-32603,"message":"No pude escribir la respuesta."}}"#.into())
}

fn dentro_del_tope(marcas: &mut Vec<u64>) -> bool {
    let ahora = ahora_ms();
    marcas.retain(|t| ahora.saturating_sub(*t) < 60_000);
    if marcas.len() >= TOPE_POR_MINUTO {
        return false;
    }
    marcas.push(ahora);
    true
}

fn ahora_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn la_ficha_propia_no_es_un_puente() {
        let ficha = ficha();
        let nombres: Vec<&str> = ficha["herramientas"]
            .as_array()
            .unwrap()
            .iter()
            .map(|h| h["name"].as_str().unwrap())
            .collect();
        assert!(nombres.contains(&"buscar_corpus"));
        assert!(nombres.iter().all(|n| !es_puente(n)));
        let seccion = seccion();
        let agentes = seccion["agentes"].as_str().unwrap();
        let ensenar = seccion["ensenar"].as_str().unwrap();
        assert!(agentes.contains(INSTRUCCIONES));
        assert!(ensenar.contains("JSON-RPC"));
        for nombre in &nombres {
            assert!(agentes.contains(nombre), "{nombre}");
        }
        assert!(!agentes.contains("usar_mcp_ajeno"));
        let respuesta = responder(
            Path::new("/tmp/deprocast-mcp-ficha-no-abre"),
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#,
        )
        .unwrap()
        .unwrap();
        assert!(respuesta.contains(INSTRUCCIONES));
        let puente = responder(
            Path::new("/tmp/deprocast-mcp-ficha-no-abre"),
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"usar_mcp_ajeno","arguments":{"nombre":"x","herramienta":"y"}}}"#,
        )
        .unwrap()
        .unwrap();
        assert!(puente.contains("Esa herramienta no está en este MCP."));
    }
}
