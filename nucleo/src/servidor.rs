//! El proceso que queda prendido: HTTP en 127.0.0.1:7272, rutinas y colas.
//! Si el bind no es local, hace falta clave.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::time::Duration;

use serde_json::{json, Value};

use crate::{ahora_ms, captura, conectar, decir_en, rutinas, Error, Result};

pub struct Pedido {
    pub metodo: String,
    pub camino: String,
    pub cuerpo: String,
    pub acepta_stream: bool,
    pub clave: String,
    pub exige_clave: bool,
}

pub struct Respuesta {
    pub estado: u16,
    pub tipo: String,
    pub cuerpo: String,
}

pub fn latido(ruta: &Path) -> Result<()> {
    let conn = conectar(ruta)?;
    rutinas::poner_al_dia(&conn, ahora_ms())?;
    captura::tick_youtube(&conn)?;
    Ok(())
}

pub fn responder(ruta: &Path, pedido: &Pedido) -> Respuesta {
    if pedido.exige_clave {
        let esperada = std::env::var("DEPROCAST_CLAVE").unwrap_or_default();
        if esperada.len() < 8 || pedido.clave != esperada {
            return Respuesta {
                estado: 401,
                tipo: "application/json".into(),
                cuerpo: json!({"ok": false, "error": "Hace falta la clave."}).to_string(),
            };
        }
    }
    if pedido.metodo == "GET" && (pedido.camino == "/v1/doctor" || pedido.camino == "/salud") {
        return json_ok(crate::doctor::revisar(ruta));
    }
    if pedido.metodo == "GET" && pedido.camino == "/v1/hoy" {
        return json_ok(crate::dia(ruta).map(|d| serde_json::to_value(d).unwrap_or(json!({}))));
    }
    if pedido.metodo == "POST" && pedido.camino == "/v1/decir" {
        let valor = serde_json::from_str::<Value>(&pedido.cuerpo).ok();
        let texto = valor
            .as_ref()
            .and_then(|v| v.get("texto").and_then(Value::as_str).map(str::to_string))
            .unwrap_or_default();
        let con = valor
            .as_ref()
            .and_then(|v| v.get("con").and_then(Value::as_str))
            .unwrap_or("mastropiero");
        return match decir_en(ruta, &texto, con) {
            Ok(turno) => {
                let respuesta = turno.iter().find(|m| m.rol == "mastropiero").map(|m| m.texto.clone()).unwrap_or_default();
                if pedido.acepta_stream {
                    Respuesta {
                        estado: 200,
                        tipo: "text/event-stream".into(),
                        cuerpo: trozos(&respuesta),
                    }
                } else {
                    Respuesta {
                        estado: 200,
                        tipo: "application/json".into(),
                        cuerpo: json!({"ok": true, "turno": turno}).to_string(),
                    }
                }
            }
            Err(error) => error_json(error),
        };
    }
    if pedido.metodo == "POST" && (pedido.camino == "/compartir" || pedido.camino == "/v1/compartir") {
        let valor: Value = serde_json::from_str(&pedido.cuerpo).unwrap_or(json!({}));
        return json_ok(crate::api::ejecutar_en(ruta, "compartir", &valor));
    }
    if pedido.metodo == "POST" && pedido.camino == "/v1/espacio" {
        let valor: Value = serde_json::from_str(&pedido.cuerpo).unwrap_or(json!({}));
        let accion = valor.get("accion").and_then(Value::as_str).unwrap_or("");
        let args = valor.get("args").cloned().unwrap_or(json!({}));
        return json_ok(crate::api::ejecutar_en(ruta, accion, &args));
    }
    Respuesta {
        estado: 404,
        tipo: "application/json".into(),
        cuerpo: json!({"ok": false, "error": "No está esa ruta."}).to_string(),
    }
}

pub fn servir(ruta: &Path) -> Result<()> {
    let bind = std::env::var("DEPROCAST_BIND").unwrap_or_else(|_| "127.0.0.1".into());
    let puerto: u16 = std::env::var("DEPROCAST_PUERTO").ok().and_then(|s| s.parse().ok()).unwrap_or(7272);
    let exige = !es_loopback(&bind);
    if exige && std::env::var("DEPROCAST_CLAVE").unwrap_or_default().len() < 8 {
        return Err(Error("Para exponer el núcleo hace falta DEPROCAST_CLAVE.".into()));
    }
    let listener = TcpListener::bind(format!("{bind}:{puerto}"))
        .map_err(|e| Error(format!("No pude abrir {bind}:{puerto}: {e}")))?;
    listener.set_nonblocking(true).map_err(|e| Error(e.to_string()))?;
    let mut ultimo = 0i64;
    loop {
        let ahora = ahora_ms();
        if ahora - ultimo > 30_000 {
            let _ = latido(ruta);
            ultimo = ahora;
        }
        match listener.accept() {
            Ok((stream, _)) => {
                let _ = atender(ruta, stream, exige);
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(200));
            }
            Err(error) => return Err(Error(error.to_string())),
        }
    }
}

fn atender(ruta: &Path, mut stream: TcpStream, exige: bool) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut buf = vec![0u8; 65_536];
    let n = stream.read(&mut buf)?;
    let texto = String::from_utf8_lossy(&buf[..n]).to_string();
    let mut pedido = interpretar(&texto);
    pedido.exige_clave = exige;
    let respuesta = responder(ruta, &pedido);
    let razon = match respuesta.estado {
        200 => "OK",
        401 => "Unauthorized",
        404 => "Not Found",
        _ => "Error",
    };
    let bytes = respuesta.cuerpo.as_bytes();
    let cabeza = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        respuesta.estado, razon, respuesta.tipo, bytes.len()
    );
    stream.write_all(cabeza.as_bytes())?;
    stream.write_all(bytes)?;
    Ok(())
}

pub fn interpretar(raw: &str) -> Pedido {
    let mut lineas = raw.split("\r\n");
    let primera = lineas.next().unwrap_or("");
    let mut partes = primera.split_whitespace();
    let metodo = partes.next().unwrap_or("GET").to_string();
    let camino = partes.next().unwrap_or("/").split('?').next().unwrap_or("/").to_string();
    let mut acepta = false;
    let mut clave = String::new();
    let mut largo = 0usize;
    for linea in lineas.by_ref() {
        if linea.is_empty() {
            break;
        }
        let (nombre, valor) = linea.split_once(':').unwrap_or((linea, ""));
        let nombre = nombre.trim().to_ascii_lowercase();
        let valor = valor.trim();
        if nombre == "accept" && valor.contains("text/event-stream") {
            acepta = true;
        }
        if nombre == "x-deprocast-clave" || nombre == "authorization" {
            clave = valor.trim_start_matches("Bearer ").trim().to_string();
        }
        if nombre == "content-length" {
            largo = valor.parse().unwrap_or(0);
        }
    }
    let resto: String = lineas.collect::<Vec<_>>().join("\r\n");
    let cuerpo = resto.chars().take(largo.max(resto.len())).collect();
    Pedido { metodo, camino, cuerpo, acepta_stream: acepta, clave, exige_clave: false }
}

fn trozos(texto: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = texto.chars().collect();
    if chars.is_empty() {
        out.push_str("data: {\"fin\":true}\n\n");
        return out;
    }
    for chunk in chars.chunks(24) {
        let trozo: String = chunk.iter().collect();
        out.push_str("data: ");
        out.push_str(&json!({"texto": trozo}).to_string());
        out.push_str("\n\n");
    }
    out.push_str("data: {\"fin\":true}\n\n");
    out
}

fn json_ok(resultado: Result<Value>) -> Respuesta {
    match resultado {
        Ok(valor) => {
            let mut valor = valor;
            if let Some(obj) = valor.as_object_mut() {
                obj.entry("ok").or_insert(json!(true));
            }
            Respuesta { estado: 200, tipo: "application/json".into(), cuerpo: valor.to_string() }
        }
        Err(error) => error_json(error),
    }
}

fn error_json(error: Error) -> Respuesta {
    Respuesta {
        estado: 400,
        tipo: "application/json".into(),
        cuerpo: json!({"ok": false, "error": error.0}).to_string(),
    }
}

pub fn exige_clave(bind: &str) -> bool {
    !es_loopback(bind)
}

fn es_loopback(bind: &str) -> bool {
    matches!(bind, "127.0.0.1" | "localhost" | "::1")
}
