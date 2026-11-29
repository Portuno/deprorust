//! NaN (api.nan.builders). La clave no se escribe en la respuesta ni en los errores.

use std::time::Duration;

use serde_json::{json, Value};

use crate::{Error, Result};

pub const BASE_DEFECTO: &str = "https://api.nan.builders/v1";

pub fn base() -> String {
    let cruda = crate::claves::leer("NAN_BASE_URL").unwrap_or_default();
    if cruda.starts_with("https://") && !cruda.contains(' ') && !cruda.contains('@') && cruda.len() < 200 {
        return cruda.trim_end_matches('/').to_string();
    }
    BASE_DEFECTO.to_string()
}

const CADENA: &[&str] = &["deepseek-v4-flash", "qwen3.8-flash", "glm5.3-flash"];

pub struct Paso {
    pub mensaje: Value,
    pub texto: String,
    pub llamadas: Vec<Llamada>,
}

pub struct Llamada {
    pub id: String,
    pub nombre: String,
    pub argumentos: Value,
}

pub fn paso(base: &str, clave: &str, mensajes: &[Value], herramientas: &Value) -> Result<Paso> {
    let base = base.trim().trim_end_matches('/');
    let mut motivos = Vec::new();
    let modelos = modelos();
    for modelo in &modelos {
        let tope = if modelo == "deepseek-v4-flash" { 16384 } else { 4096 };
        match pedir(base, clave, modelo, mensajes, herramientas, tope) {
            Ok(mensaje) => {
                let texto = mensaje.get("content").and_then(Value::as_str).unwrap_or("").trim().to_string();
                let llamadas = llamadas_de(&mensaje);
                if texto.is_empty() && llamadas.is_empty() {
                    motivos.push(format!("{modelo}: contestó vacío"));
                    continue;
                }
                return Ok(Paso { mensaje, texto, llamadas });
            }
            Err(error) => {
                let seguir = error.0.starts_with("siguiente:");
                motivos.push(format!("{modelo}: {}", error.0.trim_start_matches("siguiente:").trim()));
                if !seguir {
                    break;
                }
            }
        }
    }
    Err(Error(format!("NaN no contestó. {}", motivos.join(" · "))))
}

pub fn paso_fijo(base: &str, clave: &str, modelo: &str, mensajes: &[Value], herramientas: &Value) -> Result<Paso> {
    let mensaje = pedir(base, clave, modelo, mensajes, herramientas, 2048)?;
    let texto = mensaje.get("content").and_then(Value::as_str).unwrap_or("").trim().to_string();
    let llamadas = llamadas_de(&mensaje);
    if texto.is_empty() && llamadas.is_empty() {
        return Err(Error(format!("{modelo}: contestó vacío")));
    }
    Ok(Paso { mensaje, texto, llamadas })
}

pub fn modelos() -> Vec<String> {
    modelos_de(std::env::var("NAN_CADENA_MASTROPIERO").ok().as_deref())
}

pub fn modelos_de(valor: Option<&str>) -> Vec<String> {
    if let Some(valor) = valor {
        let lista: Vec<String> = valor.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
        if !lista.is_empty() {
            return lista;
        }
    }
    CADENA.iter().map(|s| (*s).to_string()).collect()
}

fn pedir(base: &str, clave: &str, modelo: &str, mensajes: &[Value], herramientas: &Value, max_tokens: u32) -> Result<Value> {
    let agente = ureq::AgentBuilder::new().timeout(Duration::from_secs(45)).build();
    let mut cuerpo = json!({
        "model": modelo,
        "messages": mensajes,
        "temperature": 0.5,
        "max_tokens": max_tokens,
    });
    if herramientas.as_array().map(|a| !a.is_empty()).unwrap_or(false) {
        cuerpo["tools"] = herramientas.clone();
    }
    let respuesta = agente
        .post(&format!("{base}/chat/completions"))
        .set("Authorization", &format!("Bearer {clave}"))
        .set("Content-Type", "application/json")
        .send_json(cuerpo);
    let respuesta = match respuesta {
        Ok(r) => r,
        Err(ureq::Error::Status(code, r)) => {
            let cuerpo = r.into_string().unwrap_or_default().replace(clave, "•••");
            let corto = cuerpo.chars().take(160).collect::<String>();
            let motivo = match code {
                401 => "la clave fue rechazada".to_string(),
                402 => "sin saldo".to_string(),
                429 => "demasiados pedidos".to_string(),
                _ => format!("respondió {code}"),
            };
            let extra = if corto.is_empty() { String::new() } else { format!(" ({corto})") };
            let prefijo = if code == 401 { "" } else { "siguiente: " };
            return Err(Error(format!("{prefijo}{motivo}{extra}")));
        }
        Err(ureq::Error::Transport(t)) => return Err(Error(format!("siguiente: sin conexión ({t})"))),
    };
    let json: Value = respuesta.into_json().map_err(|e| Error(format!("siguiente: respuesta ilegible ({e})")))?;
    json.pointer("/choices/0/message").cloned().ok_or_else(|| Error("siguiente: la respuesta no trajo mensaje".into()))
}

fn llamadas_de(mensaje: &Value) -> Vec<Llamada> {
    mensaje.get("tool_calls").and_then(Value::as_array).map(|lista| {
        lista.iter().enumerate().filter_map(|(i, llamada)| {
            let nombre = llamada.pointer("/function/name").and_then(Value::as_str)?.to_string();
            let crudo = llamada.pointer("/function/arguments").and_then(Value::as_str).unwrap_or("{}");
            let argumentos = serde_json::from_str(crudo).unwrap_or(json!({}));
            let id = llamada.get("id").and_then(Value::as_str).map(str::to_string).unwrap_or_else(|| format!("llamada-{i}"));
            Some(Llamada { id, nombre, argumentos })
        }).collect()
    }).unwrap_or_default()
}

pub fn sistema(trato: &str, hora: &str, archivo: &str) -> String {
    format!(
        "Sos Mastropiero, lo que piensa adentro de Deprocast, el exoesqueleto cognitivo de {trato}. \
Trato de usted. Te dirigís a él como «{trato}». Lo útil primero, exacto y entero. Un remate como máximo, al final. \
No inventes sobre {trato} ni sobre el archivo. Si algo no está, decilo. Si usás una pieza, citá [#id]. \
Leer no cambia nada. Actuar escribe. Destruir solo si el operador ya dijo que sí. \
No armes una reunión con hora y sin fecha. Como máximo diez vueltas. \
Usá las herramientas cuando haga falta y contá en una frase qué hiciste. \
Si pregunta la hora o el clima, usá tiempo o clima. Sin lugar, es donde lo percibís. No inventes cifras: salen del parte. \
Ahora: {hora}.\n\nArchivo relacionado:\n{archivo}"
    )
}
