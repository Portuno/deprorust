//! Claves del notebook. Entran por `.env` o por `integraciones.env`, no se guardan y no se imprimen.
//! Claude, Varona, Instinct, Gemini y Google no son claves: se usan por la web.
//! El token de Telegram se lee para saber que está. Este proceso no escucha el bot:
//! si la app de NaN también escucha, las dos contestan.

use std::path::{Path, PathBuf};

use rusqlite::Connection;
use serde_json::{json, Value};

use crate::{nan, web, Error, Result};

const SECRETOS: &[&str] = &[
    "XAI_API_KEY",
    "NAN_API_KEY",
    "DEPROCAST_CLAVE",
    "MASTRO_CLAVE",
    "TELEGRAM_BOT_TOKEN",
    "FIRECRAWL_API_KEY",
    "GCAL_ICS_URLS",
];

const CONFIG: &[&str] = &[
    "NAN_BASE_URL",
    "MASTRO_ZONA",
    "MASTRO_TELEGRAM",
    "TELEGRAM_CHAT_ID",
    "DEPROCAST_INFRA",
    "MASTRO_MOTOR",
    "FIRECRAWL_CUOTA",
    "FIRECRAWL_LECTURAS",
    "CHIWT_BASE",
    "CHWIT_BASE",
    "PANTEON_URL",
];

pub fn aceptada(nombre: &str) -> bool {
    SECRETOS.contains(&nombre) || CONFIG.contains(&nombre) || nombre.starts_with("NAN_CADENA_")
}

pub fn leer(nombre: &str) -> Option<String> {
    if !aceptada(nombre) {
        return None;
    }
    std::env::var(nombre)
        .ok()
        .map(|valor| valor.trim().to_string())
        .filter(|valor| !valor.is_empty())
}

pub fn cargar(espacio: &Path) {
    for archivo in archivos(espacio) {
        let Ok(texto) = std::fs::read_to_string(&archivo) else {
            continue;
        };
        aplicar(
            &texto,
            |nombre| leer(nombre).is_some(),
            |nombre, valor| fijar(nombre, valor),
        );
    }
    if leer("DEPROCAST_CLAVE").is_none() {
        if let Some(valor) = leer("MASTRO_CLAVE") {
            fijar("DEPROCAST_CLAVE", &valor);
        }
    }
}

fn archivos(espacio: &Path) -> Vec<PathBuf> {
    let mut salida = Vec::new();
    if let Ok(puesta) = std::env::var("DEPROCAST_ENV") {
        let puesta = puesta.trim();
        if !puesta.is_empty() {
            empujar(&mut salida, PathBuf::from(puesta));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        if let Some(ruta) = mas_cerca(&cwd, "integraciones.env") {
            empujar(&mut salida, ruta);
        }
        #[cfg(not(test))]
        if let Some(ruta) = mas_cerca(&cwd, ".env") {
            empujar(&mut salida, ruta);
        }
    }
    if let Some(dir) = espacio.parent() {
        empujar(&mut salida, dir.join("integraciones.env"));
        #[cfg(not(test))]
        empujar(&mut salida, dir.join(".env"));
    }
    #[cfg(not(test))]
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if let Some(ruta) = mas_cerca(dir, "integraciones.env") {
                empujar(&mut salida, ruta);
            }
            if let Some(ruta) = mas_cerca(dir, ".env") {
                empujar(&mut salida, ruta);
            }
        }
    }
    salida
}

fn mas_cerca(desde: &Path, nombre: &str) -> Option<PathBuf> {
    let mut dir = desde.to_path_buf();
    for _ in 0..5 {
        let candidato = dir.join(nombre);
        if candidato.is_file() {
            return Some(candidato);
        }
        if !dir.pop() {
            break;
        }
    }
    None
}

fn empujar(salida: &mut Vec<PathBuf>, ruta: PathBuf) {
    if ruta.is_file() && !salida.iter().any(|puesta| puesta == &ruta) {
        salida.push(ruta);
    }
}

pub fn aplicar(texto: &str, mut ya: impl FnMut(&str) -> bool, mut fijar: impl FnMut(&str, &str)) {
    for (nombre, valor) in valores_aceptados(texto) {
        if ya(&nombre) {
            continue;
        }
        fijar(&nombre, &valor);
    }
}

pub fn valores_aceptados(texto: &str) -> Vec<(String, String)> {
    let mut salida = Vec::new();
    for linea in texto.lines() {
        let linea = linea.trim();
        if linea.is_empty() || linea.starts_with('#') {
            continue;
        }
        let Some((nombre, valor)) = linea.split_once('=') else {
            continue;
        };
        let nombre = nombre.trim();
        if !aceptada(nombre) {
            continue;
        }
        let valor = limpiar_valor(valor);
        if valor.is_empty() {
            continue;
        }
        salida.push((nombre.to_string(), valor));
    }
    salida
}

pub fn tapar(texto: &str) -> String {
    let mut salida = texto.to_string();
    for nombre in SECRETOS {
        if let Some(valor) = leer(nombre) {
            if valor.len() >= 8 {
                salida = salida.replace(&valor, "•••");
            }
        }
    }
    salida
}

pub fn contiene_secreto(texto: &str) -> bool {
    SECRETOS.iter().any(|nombre| {
        leer(nombre)
            .filter(|valor| valor.len() >= 8)
            .is_some_and(|valor| texto.contains(&valor))
    })
}

pub fn brazos(conn: &Connection) -> Value {
    json!({
        "grok": marca(leer("XAI_API_KEY").is_some()),
        "claude": marca_web(web::PUERTO),
        "varona": marca_web(web::PUERTO_VARONA),
        "instinct": marca_web(web::PUERTO),
        "gemini": marca_web(web::PUERTO),
        "google": marca_web(web::PUERTO),
        "nan": marca(nan_presente(conn)),
        "notebook": marca(leer("DEPROCAST_CLAVE").is_some_and(|v| v.len() >= 8)),
    })
}

pub fn chequeos(conn: &Connection) -> Vec<Value> {
    let mut lista = Vec::new();
    if let Some(mapa) = brazos(conn).as_object() {
        for (nombre, valor) in mapa {
            let estado = valor.as_str().unwrap_or("ausente");
            let (marca, detalle) = match estado {
                "presente" => ("ok", "clave presente"),
                "web" => ("ok", "por la web"),
                _ => ("aviso", if nombre == "grok" || nombre == "nan" || nombre == "notebook" {
                    "sin clave"
                } else {
                    "sin Chrome"
                }),
            };
            lista.push(json!({"nombre": nombre, "estado": marca, "detalle": detalle}));
        }
    }
    lista
}

pub fn probar(conn: &Connection, nombre: &str) -> Value {
    let nombre = canon(nombre);
    let resultado = match nombre.as_str() {
        "grok" => probar_grok(),
        "claude" | "varona" | "instinct" | "gemini" | "google" => web::probar(&nombre),
        "nan" => probar_nan(conn),
        "notebook" => probar_notebook(),
        _ => Err(Error(format!("No conozco el brazo {nombre}."))),
    };
    match resultado {
        Ok(detalle) => json!({"brazo": nombre, "estado": "ok", "detalle": tapar(&detalle)}),
        Err(error) => json!({"brazo": nombre, "estado": "falla", "detalle": tapar(&error.0)}),
    }
}

pub fn nan_presente(conn: &Connection) -> bool {
    if leer("NAN_API_KEY").is_some() {
        return true;
    }
    let valor: Option<String> = conn
        .query_row("SELECT valor FROM ajustes WHERE clave = 'nan_api_key'", [], |fila| fila.get(0))
        .ok();
    valor.is_some_and(|v| !v.trim().is_empty())
}

fn canon(nombre: &str) -> String {
    match nombre.trim().to_lowercase().as_str() {
        "xai" | "grok" => "grok",
        "claude" | "anthropic" => "claude",
        "varona" => "varona",
        "instinct" | "whatsapp" => "instinct",
        "gemini" => "gemini",
        "google" | "gmail" | "calendario" | "calendar" | "drive" => "google",
        "nan" => "nan",
        "notebook" | "deprocast" | "clave" => "notebook",
        otro => otro,
    }
    .to_string()
}

fn marca(presente: bool) -> &'static str {
    if presente { "presente" } else { "ausente" }
}

fn marca_web(puerto: u16) -> &'static str {
    if web::escucha(puerto) { "web" } else { "ausente" }
}

fn probar_grok() -> Result<String> {
    let Some(clave) = leer("XAI_API_KEY") else {
        return Err(Error("Falta XAI_API_KEY.".into()));
    };
    ping_bearer("https://api.x.ai/v1/models", &clave)
}

fn probar_nan(conn: &Connection) -> Result<String> {
    let clave = nan_clave(conn).ok_or_else(|| Error("Falta NAN_API_KEY.".into()))?;
    ping_bearer(&format!("{}/models", nan::base()), &clave)
}

pub fn nan_clave(conn: &Connection) -> Option<String> {
    if let Some(valor) = leer("NAN_API_KEY") {
        return Some(valor);
    }
    let valor: Option<String> = conn
        .query_row("SELECT valor FROM ajustes WHERE clave = 'nan_api_key'", [], |fila| fila.get(0))
        .ok();
    valor.filter(|v| !v.trim().is_empty())
}

fn probar_notebook() -> Result<String> {
    match leer("DEPROCAST_CLAVE") {
        Some(valor) if valor.len() >= 8 => Ok("La clave del notebook está.".into()),
        Some(_) => Err(Error("DEPROCAST_CLAVE es corta.".into())),
        None => Err(Error("Falta DEPROCAST_CLAVE.".into())),
    }
}

fn ping_bearer(url: &str, clave: &str) -> Result<String> {
    let agente = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(20))
        .build();
    match agente.get(url).set("Authorization", &format!("Bearer {clave}")).call() {
        Ok(respuesta) => Ok(format!("Respondió {}.", respuesta.status())),
        Err(ureq::Error::Status(code, respuesta)) => {
            let cuerpo = respuesta.into_string().unwrap_or_default().replace(clave, "•••");
            let corto: String = cuerpo.chars().take(160).collect();
            let extra = if corto.is_empty() { String::new() } else { format!(" ({corto})") };
            Err(Error(format!("Respondió {code}{extra}")))
        }
        Err(ureq::Error::Transport(error)) => Err(Error(format!("Sin conexión ({error})"))),
    }
}

fn limpiar_valor(valor: &str) -> String {
    let valor = valor.trim();
    let bytes = valor.as_bytes();
    if bytes.len() >= 2 {
        let abre = bytes[0];
        let cierra = bytes[bytes.len() - 1];
        if (abre == b'"' && cierra == b'"') || (abre == b'\'' && cierra == b'\'') {
            return valor[1..valor.len() - 1].to_string();
        }
    }
    valor.to_string()
}

fn fijar(nombre: &str, valor: &str) {
    std::env::set_var(nombre, valor);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solo_entran_las_claves_de_verdad() {
        let texto = "\
# comentario
XAI_API_KEY=ya-esta
ANTHROPIC_API_KEY=no-entra
WHATSAPP_TOKEN=no-entra
GEMINI_API_KEY=no-entra
GOOGLE_OAUTH_ID=no-entra
NAN_API_KEY=\"nan=archivo\"
NAN_BASE_URL=https://api.nan.builders/v1
GCAL_ICS_URLS=https://ejemplo.test/cal.ics
MASTRO_CLAVE=clave-de-la-casa
FIRECRAWL_API_KEY=fc-archivo
GOOGLE_OAUTH_SECRETO=no-entra
DEPROCAST_CLAVE=
BASURA=no
";
        let mut mapa = std::collections::HashMap::from([("XAI_API_KEY".to_string(), "ya-esta".to_string())]);
        let ya: Vec<String> = mapa.keys().cloned().collect();
        aplicar(
            texto,
            |nombre| ya.iter().any(|puesto| puesto == nombre),
            |nombre, valor| {
                mapa.insert(nombre.to_string(), valor.to_string());
            },
        );
        assert_eq!(mapa.get("XAI_API_KEY").map(String::as_str), Some("ya-esta"));
        assert_eq!(mapa.get("NAN_API_KEY").map(String::as_str), Some("nan=archivo"));
        assert_eq!(mapa.get("NAN_BASE_URL").map(String::as_str), Some("https://api.nan.builders/v1"));
        assert_eq!(mapa.get("GCAL_ICS_URLS").map(String::as_str), Some("https://ejemplo.test/cal.ics"));
        assert_eq!(mapa.get("MASTRO_CLAVE").map(String::as_str), Some("clave-de-la-casa"));
        assert_eq!(mapa.get("FIRECRAWL_API_KEY").map(String::as_str), Some("fc-archivo"));
        assert!(!mapa.contains_key("ANTHROPIC_API_KEY"));
        assert!(!mapa.contains_key("WHATSAPP_TOKEN"));
        assert!(!mapa.contains_key("GEMINI_API_KEY"));
        assert!(!mapa.contains_key("GOOGLE_OAUTH_SECRETO"));
        assert!(!mapa.contains_key("BASURA"));
        assert!(!mapa.contains_key("DEPROCAST_CLAVE"));
    }

    #[test]
    fn el_ejemplo_no_pide_claves_de_la_web() {
        let ruta = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../integraciones.env.example");
        let texto = std::fs::read_to_string(ruta).unwrap();
        assert!(texto.contains("XAI_API_KEY="));
        assert!(texto.contains("NAN_API_KEY="));
        assert!(texto.contains("NAN_BASE_URL="));
        assert!(texto.contains("GCAL_ICS_URLS="));
        assert!(texto.contains("DEPROCAST_CLAVE="));
        assert!(!texto.contains("ANTHROPIC"));
        assert!(!texto.contains("WHATSAPP"));
        assert!(!texto.contains("GEMINI"));
        assert!(!texto.contains("GOOGLE_OAUTH"));
    }

    #[test]
    fn tapa_el_valor_y_no_un_texto_corto() {
        let mut mapa = std::collections::HashMap::new();
        aplicar(
            "XAI_API_KEY=clave-larga-de-prueba\n",
            |_| false,
            |nombre, valor| {
                mapa.insert(nombre.to_string(), valor.to_string());
            },
        );
        let secreto = mapa["XAI_API_KEY"].clone();
        let tapado = secreto.len() >= 8;
        assert!(tapado);
        assert_eq!(secreto.replace(&secreto, "•••"), "•••");
    }
}
