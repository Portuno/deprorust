//! El Chrome de Deprocast. Claude, Varona, Instinct, Gemini y Google se usan ahí, no por clave.
//! El depurador solo escucha en 127.0.0.1.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::time::Duration;

use serde_json::{json, Value};

use crate::{biblioteca, Error, Result};

pub const PUERTO: u16 = 9222;
pub const PUERTO_VARONA: u16 = 9223;

pub fn escucha(puerto: u16) -> bool {
    TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], puerto)), Duration::from_millis(200)).is_ok()
}

pub fn frase(texto: &str) -> Result<Option<String>> {
    let Some(pedido) = pedido_de(texto) else {
        return Ok(None);
    };
    match actuar(&pedido.accion, &pedido.sitio, &pedido.texto) {
        Ok(valor) => Ok(Some(resumen(&valor))),
        Err(error) => Ok(Some(error.0)),
    }
}

pub fn probar(sitio: &str) -> Result<String> {
    let valor = actuar("abrir", sitio, "")?;
    let titulo = valor.get("titulo").and_then(Value::as_str).unwrap_or("");
    let url = valor.get("url").and_then(Value::as_str).unwrap_or("");
    Ok(format!("Abierto {url}. Título: {titulo}."))
}

pub fn actuar(accion: &str, sitio: &str, texto: &str) -> Result<Value> {
    let accion = accion.trim().to_lowercase();
    let (puerto, url) = destino(sitio, texto, &accion)?;
    if accion == "estado" {
        return Ok(json!({"sitio": sitio, "puerto": puerto, "chrome": escucha(puerto)}));
    }
    if !matches!(accion.as_str(), "abrir" | "leer" | "escribir" | "enviar") {
        return Err(Error("La web entiende abrir, leer, escribir o enviar.".into()));
    }
    if accion != "abrir" && !escucha(puerto) {
        return Err(aviso_chrome(puerto));
    }
    asegurar(puerto)?;
    if accion == "abrir" {
        let pagina = abrir_pagina(puerto, &url)?;
        return Ok(json!({"accion": "abrir", "sitio": sitio, "url": url, "titulo": pagina}));
    }
    let socket = socket_de(puerto, &url)?;
    match accion.as_str() {
        "leer" => {
            let texto = evaluar(&socket, LEER)?;
            Ok(json!({"accion": "leer", "sitio": sitio, "texto": texto.chars().take(4000).collect::<String>()}))
        }
        "escribir" => {
            if texto.trim().is_empty() {
                return Err(Error("Falta el texto.".into()));
            }
            let marca = evaluar(&socket, &js_escribir(texto))?;
            Ok(json!({"accion": "escribir", "sitio": sitio, "resultado": marca}))
        }
        "enviar" => {
            llamar(&socket, "Input.dispatchKeyEvent", json!({"type": "keyDown", "key": "Enter", "code": "Enter", "windowsVirtualKeyCode": 13}))?;
            llamar(&socket, "Input.dispatchKeyEvent", json!({"type": "keyUp", "key": "Enter", "code": "Enter", "windowsVirtualKeyCode": 13}))?;
            Ok(json!({"accion": "enviar", "sitio": sitio, "resultado": "enter"}))
        }
        _ => Err(Error("La web entiende abrir, leer, escribir o enviar.".into())),
    }
}

pub(crate) struct PedidoWeb {
    pub accion: String,
    pub sitio: String,
    pub texto: String,
}

pub(crate) fn pedido_de(texto: &str) -> Option<PedidoWeb> {
    let mut partes = texto.split_whitespace();
    let accion = partes.next()?.to_lowercase();
    if !matches!(accion.as_str(), "abrir" | "leer" | "escribir" | "enviar") {
        return None;
    }
    let sitio = partes.next().unwrap_or("").to_string();
    let resto = partes.collect::<Vec<_>>().join(" ");
    Some(PedidoWeb { accion, sitio, texto: resto })
}

fn destino(sitio: &str, texto: &str, accion: &str) -> Result<(u16, String)> {
    let sitio = sitio.trim();
    if sitio.is_empty() && texto.trim().is_empty() {
        return Err(Error("Falta el sitio.".into()));
    }
    if let Some(url) = url_nombrada(sitio) {
        let puerto = if sitio.eq_ignore_ascii_case("varona") { PUERTO_VARONA } else { PUERTO };
        return Ok((puerto, url.to_string()));
    }
    let candidato = if sitio.starts_with("http://") || sitio.starts_with("https://") {
        sitio.to_string()
    } else if accion == "abrir" && (texto.starts_with("http://") || texto.starts_with("https://")) {
        texto.to_string()
    } else {
        return Err(Error("No conozco ese sitio.".into()));
    };
    if biblioteca::destino_prohibido(&candidato) {
        return Err(Error("No abro localhost ni una IP privada.".into()));
    }
    Ok((PUERTO, candidato))
}

fn url_nombrada(sitio: &str) -> Option<&'static str> {
    Some(match sitio.trim().to_lowercase().as_str() {
        "claude" | "varona" => "https://claude.ai/new",
        "instinct" | "whatsapp" => "https://web.whatsapp.com/",
        "gemini" => "https://gemini.google.com/app",
        "google" => "https://www.google.com/",
        "gmail" => "https://mail.google.com/",
        "calendario" | "calendar" => "https://calendar.google.com/",
        "drive" => "https://drive.google.com/",
        _ => return None,
    })
}

fn resumen(valor: &Value) -> String {
    let accion = valor.get("accion").and_then(Value::as_str).unwrap_or("web");
    let sitio = valor.get("sitio").and_then(Value::as_str).unwrap_or("");
    match accion {
        "abrir" => format!(
            "Abrí {sitio} en {}. Título: {}.",
            valor.get("url").and_then(Value::as_str).unwrap_or(""),
            valor.get("titulo").and_then(Value::as_str).unwrap_or("")
        ),
        "leer" => valor.get("texto").and_then(Value::as_str).unwrap_or("").to_string(),
        "escribir" => format!("Escribí en {sitio}: {}.", valor.get("resultado").and_then(Value::as_str).unwrap_or("")),
        "enviar" => format!("Envié Enter en {sitio}."),
        _ => valor.to_string(),
    }
}

fn aviso_chrome(puerto: u16) -> Error {
    let cual = if puerto == PUERTO_VARONA { "de Varona" } else { "de Deprocast" };
    Error(format!("El Chrome {cual} no está. Se abre en 127.0.0.1:{puerto} la primera vez que decís abrir."))
}

fn asegurar(puerto: u16) -> Result<()> {
    if escucha(puerto) {
        return Ok(());
    }
    if std::env::var_os("DISPLAY").is_none() && std::env::var_os("WAYLAND_DISPLAY").is_none() {
        return Err(Error("No hay pantalla para abrir el Chrome.".into()));
    }
    let bin = buscar_chrome()?;
    let perfil = directorio(puerto == PUERTO_VARONA);
    std::fs::create_dir_all(&perfil).map_err(|e| Error(format!("No pude crear el perfil: {e}")))?;
    std::process::Command::new(bin)
        .arg(format!("--remote-debugging-port={puerto}"))
        .arg("--remote-debugging-address=127.0.0.1")
        .arg(format!("--user-data-dir={}", perfil.display()))
        .arg("--no-first-run")
        .arg("--no-default-browser-check")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| Error(format!("No pude abrir el Chrome: {e}")))?;
    for _ in 0..25 {
        if escucha(puerto) {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    Err(aviso_chrome(puerto))
}

fn directorio(varona: bool) -> PathBuf {
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("."))
                .join(".local")
                .join("share")
        });
    base.join("deprocast").join(if varona { "chrome-varona" } else { "chrome" })
}

fn buscar_chrome() -> Result<&'static str> {
    for bin in ["google-chrome", "google-chrome-stable", "chromium", "chromium-browser"] {
        if std::process::Command::new(bin).arg("--version").output().is_ok() {
            return Ok(bin);
        }
    }
    Err(Error("No está Chrome ni Chromium.".into()))
}

fn abrir_pagina(puerto: u16, url: &str) -> Result<String> {
    if let Some(socket) = socket_de(puerto, url).ok() {
        let _ = llamar(&socket, "Page.navigate", json!({"url": url}));
        return evaluar(&socket, "document.title");
    }
    let dir = format!("http://127.0.0.1:{puerto}/json/new?{url}");
    let agente = ureq::AgentBuilder::new().timeout(Duration::from_secs(8)).build();
    let respuesta = match agente.put(&dir).call() {
        Ok(respuesta) => respuesta,
        Err(_) => agente.get(&dir).call().map_err(|e| Error(format!("Chrome no abrió la página ({e})")))?,
    };
    let valor: Value = respuesta.into_json().map_err(|e| Error(format!("Chrome contestó mal ({e})")))?;
    let ws = valor.get("webSocketDebuggerUrl").and_then(Value::as_str).unwrap_or("");
    if ws.is_empty() {
        return Ok(String::new());
    }
    let socket = conectar_ws(ws)?;
    evaluar(&socket, "document.title")
}

fn socket_de(puerto: u16, url: &str) -> Result<String> {
    let host = host_de(url);
    let lista = lista(puerto)?;
    let paginas = lista.as_array().ok_or_else(|| Error("Chrome no listó pestañas.".into()))?;
    for pagina in paginas {
        let actual = pagina.get("url").and_then(Value::as_str).unwrap_or("");
        if host_de(actual) == host {
            let ws = pagina.get("webSocketDebuggerUrl").and_then(Value::as_str).unwrap_or("");
            if !ws.is_empty() {
                return Ok(ws.to_string());
            }
        }
    }
    Err(Error("Esa página no está abierta.".into()))
}

fn lista(puerto: u16) -> Result<Value> {
    let agente = ureq::AgentBuilder::new().timeout(Duration::from_secs(5)).build();
    let respuesta = agente
        .get(&format!("http://127.0.0.1:{puerto}/json/list"))
        .call()
        .map_err(|_| Error(aviso_chrome(puerto).0))?;
    respuesta.into_json().map_err(|e| Error(format!("Chrome contestó mal ({e})")))
}

fn host_de(url: &str) -> String {
    let sin = url
        .trim()
        .trim_start_matches("https://")
        .trim_start_matches("http://");
    sin.split(['/', '?', '#']).next().unwrap_or("").split(':').next().unwrap_or("").to_lowercase()
}

const LEER: &str = "(function(){ var t = document.body ? document.body.innerText : ''; return t.slice(0, 4000); })()";

fn js_escribir(texto: &str) -> String {
    let literal = serde_json::to_string(texto).unwrap_or_else(|_| "\"\"".into());
    format!(
        "(function() {{ var texto = {literal}; var el = document.querySelector('div[contenteditable=\"true\"], textarea'); if (!el) return 'sin caja'; el.focus(); if (el.tagName === 'TEXTAREA' || el.tagName === 'INPUT') {{ el.value = (el.value || '') + texto; el.dispatchEvent(new Event('input', {{bubbles: true}})); return 'escrito'; }} document.execCommand('insertText', false, texto); return 'escrito'; }})()"
    )
}

fn evaluar(ws: &str, expresion: &str) -> Result<String> {
    let valor = llamar(ws, "Runtime.evaluate", json!({"expression": expresion, "returnByValue": true}))?;
    if valor.get("exceptionDetails").is_some() {
        return Err(Error("La página no se dejó leer.".into()));
    }
    Ok(valor
        .pointer("/result/value")
        .and_then(|v| v.as_str().map(str::to_string).or_else(|| Some(v.to_string())))
        .unwrap_or_default())
}

fn llamar(ws: &str, metodo: &str, params: Value) -> Result<Value> {
    let mut stream = conectar_tcp(ws)?;
    let id = 1;
    let pedido = json!({"id": id, "method": metodo, "params": params}).to_string();
    enviar_texto(&mut stream, &pedido)?;
    let texto = leer_hasta(&mut stream, id, Duration::from_secs(15))?;
    let valor: Value = serde_json::from_str(&texto).map_err(|_| Error("Chrome contestó mal.".into()))?;
    Ok(valor.get("result").cloned().unwrap_or(valor))
}

fn conectar_tcp(ws: &str) -> Result<TcpStream> {
    let (host, puerto, camino) = partir_ws(ws)?;
    let mut stream = TcpStream::connect_timeout(&SocketAddr::from((host, puerto)), Duration::from_secs(5))
        .map_err(|e| Error(format!("No llegué al Chrome ({e})")))?;
    stream.set_read_timeout(Some(Duration::from_secs(15))).ok();
    stream.set_write_timeout(Some(Duration::from_secs(15))).ok();
    let clave = base64(&aleatorio16());
    let pedido = format!(
        "GET {camino} HTTP/1.1\r\nHost: 127.0.0.1:{puerto}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {clave}\r\nSec-WebSocket-Version: 13\r\n\r\n"
    );
    stream.write_all(pedido.as_bytes()).map_err(|e| Error(format!("No llegué al Chrome ({e})")))?;
    let mut cabeza = Vec::new();
    let mut byte = [0u8; 1];
    loop {
        if stream.read(&mut byte).map_err(|e| Error(format!("Chrome cortó ({e})")))? == 0 {
            return Err(Error("Chrome cortó.".into()));
        }
        cabeza.push(byte[0]);
        if cabeza.ends_with(b"\r\n\r\n") {
            break;
        }
        if cabeza.len() > 8192 {
            return Err(Error("Chrome contestó mal.".into()));
        }
    }
    let texto = String::from_utf8_lossy(&cabeza);
    if !texto.contains("101") {
        return Err(Error("Chrome no aceptó la conexión.".into()));
    }
    Ok(stream)
}

fn partir_ws(ws: &str) -> Result<([u8; 4], u16, String)> {
    let sin = ws.trim().trim_start_matches("ws://");
    if ws.trim().starts_with("wss://") || sin.contains('@') {
        return Err(Error("El depurador tiene que ser local.".into()));
    }
    let (autoridad, camino) = sin.split_once('/').unwrap_or((sin, ""));
    let (host, puerto) = autoridad.split_once(':').unwrap_or((autoridad, "9222"));
    if host != "127.0.0.1" && host != "localhost" && host != "[::1]" && host != "::1" {
        return Err(Error("El depurador tiene que ser local.".into()));
    }
    let puerto: u16 = puerto.parse().map_err(|_| Error("El depurador tiene que ser local.".into()))?;
    Ok(([127, 0, 0, 1], puerto, format!("/{camino}")))
}

fn enviar_texto(stream: &mut TcpStream, texto: &str) -> Result<()> {
    let payload = texto.as_bytes();
    let mascara = [0x11u8, 0x22, 0x33, 0x44];
    let mut cabeza = Vec::new();
    cabeza.push(0x81);
    let n = payload.len();
    if n < 126 {
        cabeza.push(0x80 | n as u8);
    } else if n <= u16::MAX as usize {
        cabeza.push(0x80 | 126);
        cabeza.extend_from_slice(&(n as u16).to_be_bytes());
    } else {
        cabeza.push(0x80 | 127);
        cabeza.extend_from_slice(&(n as u64).to_be_bytes());
    }
    cabeza.extend_from_slice(&mascara);
    stream.write_all(&cabeza).map_err(|e| Error(e.to_string()))?;
    let enmascarado: Vec<u8> = payload.iter().enumerate().map(|(i, b)| b ^ mascara[i % 4]).collect();
    stream.write_all(&enmascarado).map_err(|e| Error(e.to_string()))?;
    Ok(())
}

fn leer_hasta(stream: &mut TcpStream, id: u64, tope: Duration) -> Result<String> {
    let inicio = std::time::Instant::now();
    loop {
        if inicio.elapsed() > tope {
            return Err(Error("Chrome no contestó a tiempo.".into()));
        }
        let texto = leer_frame(stream)?;
        if texto.is_empty() {
            continue;
        }
        if let Ok(valor) = serde_json::from_str::<Value>(&texto) {
            if valor.get("id").and_then(Value::as_u64) == Some(id) {
                return Ok(texto);
            }
        }
    }
}

fn leer_frame(stream: &mut TcpStream) -> Result<String> {
    let mut cabeza = [0u8; 2];
    stream.read_exact(&mut cabeza).map_err(|_| Error("Chrome cortó.".into()))?;
    let opcode = cabeza[0] & 0x0f;
    let mut largo = (cabeza[1] & 0x7f) as u64;
    if largo == 126 {
        let mut ext = [0u8; 2];
        stream.read_exact(&mut ext).map_err(|_| Error("Chrome cortó.".into()))?;
        largo = u16::from_be_bytes(ext) as u64;
    } else if largo == 127 {
        let mut ext = [0u8; 8];
        stream.read_exact(&mut ext).map_err(|_| Error("Chrome cortó.".into()))?;
        largo = u64::from_be_bytes(ext);
    }
    if largo > 1_000_000 {
        return Err(Error("Chrome contestó demasiado.".into()));
    }
    let mut mascara = [0u8; 4];
    let enmascarado = cabeza[1] & 0x80 != 0;
    if enmascarado {
        stream.read_exact(&mut mascara).map_err(|_| Error("Chrome cortó.".into()))?;
    }
    let mut datos = vec![0u8; largo as usize];
    if largo > 0 {
        stream.read_exact(&mut datos).map_err(|_| Error("Chrome cortó.".into()))?;
    }
    if enmascarado {
        for (i, byte) in datos.iter_mut().enumerate() {
            *byte ^= mascara[i % 4];
        }
    }
    if opcode == 0x9 {
        let mut pong = vec![0x8A, datos.len() as u8];
        pong.extend_from_slice(&datos);
        let _ = stream.write_all(&pong);
        return Ok(String::new());
    }
    if opcode == 0x8 {
        return Err(Error("Chrome cerró.".into()));
    }
    Ok(String::from_utf8_lossy(&datos).to_string())
}

fn conectar_ws(ws: &str) -> Result<String> {
    let _ = conectar_tcp(ws)?;
    Ok(ws.to_string())
}

fn aleatorio16() -> [u8; 16] {
    let mut bytes = [0u8; 16];
    if let Ok(mut archivo) = std::fs::File::open("/dev/urandom") {
        if archivo.read_exact(&mut bytes).is_ok() {
            return bytes;
        }
    }
    let n = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(1);
    for (i, byte) in bytes.iter_mut().enumerate() {
        *byte = ((n >> ((i % 8) * 8)) as u8).wrapping_add(i as u8);
    }
    bytes
}

fn base64(bytes: &[u8]) -> String {
    const ABC: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut salida = String::new();
    let mut i = 0;
    while i + 3 <= bytes.len() {
        let n = ((bytes[i] as u32) << 16) | ((bytes[i + 1] as u32) << 8) | bytes[i + 2] as u32;
        salida.push(ABC[((n >> 18) & 63) as usize] as char);
        salida.push(ABC[((n >> 12) & 63) as usize] as char);
        salida.push(ABC[((n >> 6) & 63) as usize] as char);
        salida.push(ABC[(n & 63) as usize] as char);
        i += 3;
    }
    if i < bytes.len() {
        let mut n = (bytes[i] as u32) << 16;
        salida.push(ABC[((n >> 18) & 63) as usize] as char);
        if i + 1 < bytes.len() {
            n |= (bytes[i + 1] as u32) << 8;
            salida.push(ABC[((n >> 12) & 63) as usize] as char);
            salida.push(ABC[((n >> 6) & 63) as usize] as char);
            salida.push('=');
        } else {
            salida.push(ABC[((n >> 12) & 63) as usize] as char);
            salida.push('=');
            salida.push('=');
        }
    }
    salida
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn los_sitios_son_la_web_y_no_claves() {
        assert_eq!(url_nombrada("claude"), Some("https://claude.ai/new"));
        assert_eq!(url_nombrada("varona"), Some("https://claude.ai/new"));
        assert_eq!(url_nombrada("instinct"), Some("https://web.whatsapp.com/"));
        assert_eq!(url_nombrada("gemini"), Some("https://gemini.google.com/app"));
        assert_eq!(url_nombrada("gmail"), Some("https://mail.google.com/"));
        assert!(url_nombrada("nan").is_none());
    }

    #[test]
    fn no_abre_una_ip_privada() {
        let error = actuar("abrir", "http://127.0.0.1/secreto", "").unwrap_err();
        assert!(error.0.contains("localhost") || error.0.contains("privada"));
    }

    #[test]
    fn la_frase_se_parte_sin_abrir_el_navegador() {
        let pedido = pedido_de("escribir claude hola lautaro").unwrap();
        assert_eq!(pedido.accion, "escribir");
        assert_eq!(pedido.sitio, "claude");
        assert_eq!(pedido.texto, "hola lautaro");
        assert!(pedido_de("cuenta gemini personal").is_none());
    }

    #[test]
    fn el_depurador_de_afuera_no_entra() {
        assert!(partir_ws("ws://8.8.8.8:9222/devtools/page/1").is_err());
        assert!(partir_ws("wss://127.0.0.1:9222/devtools/page/1").is_err());
        let (host, puerto, camino) = partir_ws("ws://127.0.0.1:9222/devtools/page/abc").unwrap();
        assert_eq!(host, [127, 0, 0, 1]);
        assert_eq!(puerto, 9222);
        assert_eq!(camino, "/devtools/page/abc");
    }

    #[test]
    fn un_chrome_falso_contesta() {
        use std::net::TcpListener;
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let puerto = listener.local_addr().unwrap().port();
        let servidor = std::thread::spawn(move || {
            let (mut cliente, _) = listener.accept().unwrap();
            cliente.set_read_timeout(Some(Duration::from_secs(3))).ok();
            let mut buf = [0u8; 2048];
            let n = cliente.read(&mut buf).unwrap_or(0);
            let cabeza = String::from_utf8_lossy(&buf[..n]);
            assert!(cabeza.contains("Upgrade: websocket"));
            cliente.write_all(b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\r\n").unwrap();
            let mut dos = [0u8; 2];
            cliente.read_exact(&mut dos).unwrap();
            let mut largo = (dos[1] & 0x7f) as usize;
            if largo == 126 {
                let mut ext = [0u8; 2];
                cliente.read_exact(&mut ext).unwrap();
                largo = u16::from_be_bytes(ext) as usize;
            }
            let mut mascara = [0u8; 4];
            cliente.read_exact(&mut mascara).unwrap();
            let mut datos = vec![0u8; largo];
            cliente.read_exact(&mut datos).unwrap();
            for (i, byte) in datos.iter_mut().enumerate() {
                *byte ^= mascara[i % 4];
            }
            let pedido: Value = serde_json::from_str(&String::from_utf8_lossy(&datos)).unwrap();
            assert_eq!(pedido["method"], "Runtime.evaluate");
            let respuesta = r#"{"id":1,"result":{"result":{"type":"string","value":"titulo"}}}"#;
            let bytes = respuesta.as_bytes();
            cliente.write_all(&[0x81, bytes.len() as u8]).unwrap();
            cliente.write_all(bytes).unwrap();
        });
        let ws = format!("ws://127.0.0.1:{puerto}/devtools/page/1");
        let valor = llamar(&ws, "Runtime.evaluate", json!({"expression": "document.title"})).unwrap();
        assert_eq!(valor.pointer("/result/value").and_then(Value::as_str), Some("titulo"));
        servidor.join().unwrap();
    }
}
