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
    paso_con(base, clave, mensajes, herramientas, None)
}

/// Igual que `paso`, pero si hay callback recibe el texto parcial del stream.
/// Si el stream falla, cae al pedido completo sin stream.
pub fn paso_con(
    base: &str,
    clave: &str,
    mensajes: &[Value],
    herramientas: &Value,
    mut al_texto: Option<&mut dyn FnMut(&str)>,
) -> Result<Paso> {
    let base = base.trim().trim_end_matches('/');
    let mut motivos = Vec::new();
    let modelos = modelos();
    for (i, modelo) in modelos.iter().enumerate() {
        let tope = if modelo == "deepseek-v4-flash" { 16384 } else { 4096 };
        let intento = if i == 0 {
            match pedir_stream(base, clave, modelo, mensajes, herramientas, tope, &mut al_texto) {
                Ok(paso) => Ok(paso),
                Err(error) => {
                    motivos.push(format!("{modelo}/stream: {}", error.0.trim_start_matches("siguiente:").trim()));
                    if let Some(cb) = al_texto.as_mut() {
                        cb("");
                    }
                    pedir(base, clave, modelo, mensajes, herramientas, tope).map(|mensaje| {
                        let texto = mensaje.get("content").and_then(Value::as_str).unwrap_or("").trim().to_string();
                        let llamadas = llamadas_de(&mensaje);
                        Paso { mensaje, texto, llamadas }
                    })
                }
            }
        } else {
            pedir(base, clave, modelo, mensajes, herramientas, tope).map(|mensaje| {
                let texto = mensaje.get("content").and_then(Value::as_str).unwrap_or("").trim().to_string();
                let llamadas = llamadas_de(&mensaje);
                Paso { mensaje, texto, llamadas }
            })
        };
        match intento {
            Ok(paso) => {
                if paso.texto.is_empty() && paso.llamadas.is_empty() {
                    motivos.push(format!("{modelo}: contestó vacío"));
                    continue;
                }
                return Ok(paso);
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
    let respuesta = post_chat(base, clave, modelo, mensajes, herramientas, max_tokens, false)?;
    let json: Value = respuesta.into_json().map_err(|e| Error(format!("siguiente: respuesta ilegible ({e})")))?;
    anotar_en_panteon(&json, modelo);
    json.pointer("/choices/0/message").cloned().ok_or_else(|| Error("siguiente: la respuesta no trajo mensaje".into()))
}

fn pedir_stream(
    base: &str,
    clave: &str,
    modelo: &str,
    mensajes: &[Value],
    herramientas: &Value,
    max_tokens: u32,
    al_texto: &mut Option<&mut dyn FnMut(&str)>,
) -> Result<Paso> {
    let respuesta = post_chat(base, clave, modelo, mensajes, herramientas, max_tokens, true)?;
    let reader = respuesta.into_reader();
    let mut acc = Acumulador::default();
    let mut buf = String::new();
    use std::io::BufRead;
    let mut lines = std::io::BufReader::new(reader);
    loop {
        buf.clear();
        let n = lines
            .read_line(&mut buf)
            .map_err(|e| Error(format!("siguiente: stream cortado ({e})")))?;
        if n == 0 {
            break;
        }
        if acc.empujar(buf.trim_end()) {
            if let Some(cb) = al_texto.as_mut() {
                cb(&acc.texto);
            }
        }
    }
    if acc.texto.trim().is_empty() && acc.llamadas.is_empty() {
        return Err(Error("siguiente: stream vacío".into()));
    }
    if acc.fin == "length" && acc.texto.trim().is_empty() && acc.llamadas.is_empty() {
        return Err(Error("siguiente: stream cortado".into()));
    }
    let llamadas = acc
        .llamadas
        .into_iter()
        .enumerate()
        .filter(|(_, l)| !l.nombre.is_empty())
        .map(|(i, l)| Llamada {
            id: if l.id.is_empty() { format!("llamada-{i}") } else { l.id },
            nombre: l.nombre,
            argumentos: serde_json::from_str(&l.argumentos).unwrap_or(json!({})),
        })
        .collect::<Vec<_>>();
    let mensaje = json!({
        "role": "assistant",
        "content": acc.texto,
        "tool_calls": llamadas.iter().map(|l| json!({
            "id": l.id,
            "type": "function",
            "function": {
                "name": l.nombre,
                "arguments": serde_json::to_string(&l.argumentos).unwrap_or_else(|_| "{}".into()),
            }
        })).collect::<Vec<_>>(),
    });
    Ok(Paso {
        texto: acc.texto.trim().to_string(),
        mensaje,
        llamadas,
    })
}

fn post_chat(
    base: &str,
    clave: &str,
    modelo: &str,
    mensajes: &[Value],
    herramientas: &Value,
    max_tokens: u32,
    stream: bool,
) -> Result<ureq::Response> {
    let agente = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(if stream { 180 } else { 45 }))
        .build();
    let mut cuerpo = json!({
        "model": modelo,
        "messages": mensajes,
        "temperature": 0.5,
        "max_tokens": max_tokens,
    });
    if stream {
        cuerpo["stream"] = json!(true);
        cuerpo["stream_options"] = json!({ "include_usage": true });
    }
    if herramientas.as_array().map(|a| !a.is_empty()).unwrap_or(false) {
        cuerpo["tools"] = herramientas.clone();
    }
    match agente
        .post(&format!("{base}/chat/completions"))
        .set("Authorization", &format!("Bearer {clave}"))
        .set("Content-Type", "application/json")
        .send_json(cuerpo)
    {
        Ok(r) => Ok(r),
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
            Err(Error(format!("{prefijo}{motivo}{extra}")))
        }
        Err(ureq::Error::Transport(t)) => Err(Error(format!("siguiente: sin conexión ({t})"))),
    }
}

#[derive(Default)]
struct Acumulador {
    texto: String,
    fin: String,
    llamadas: Vec<LlamadaCruda>,
}

#[derive(Default, Clone)]
struct LlamadaCruda {
    id: String,
    nombre: String,
    argumentos: String,
}

impl Acumulador {
    fn empujar(&mut self, linea: &str) -> bool {
        if !linea.starts_with("data: ") || linea == "data: [DONE]" {
            return false;
        }
        let Ok(j) = serde_json::from_str::<Value>(&linea[6..]) else {
            return false;
        };
        let Some(choice) = j.pointer("/choices/0") else {
            return false;
        };
        let delta = choice.get("delta").cloned().unwrap_or(json!({}));
        let mut sumo = false;
        if let Some(t) = delta.get("content").and_then(Value::as_str) {
            if !t.is_empty() {
                self.texto.push_str(t);
                sumo = true;
            }
        }
        if let Some(lista) = delta.get("tool_calls").and_then(Value::as_array) {
            for tc in lista {
                let i = tc.get("index").and_then(Value::as_u64).unwrap_or(self.llamadas.len() as u64) as usize;
                while self.llamadas.len() <= i {
                    self.llamadas.push(LlamadaCruda::default());
                }
                if let Some(id) = tc.get("id").and_then(Value::as_str) {
                    self.llamadas[i].id = id.to_string();
                }
                if let Some(nombre) = tc.pointer("/function/name").and_then(Value::as_str) {
                    self.llamadas[i].nombre.push_str(nombre);
                }
                if let Some(args) = tc.pointer("/function/arguments").and_then(Value::as_str) {
                    self.llamadas[i].argumentos.push_str(args);
                }
            }
        }
        if let Some(fin) = choice.get("finish_reason").and_then(Value::as_str) {
            self.fin = fin.to_string();
        }
        sumo
    }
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
Chiwt es el editor creativo y distributivo: chiwt_listar, chiwt_crear, chiwt_prompt, chiwt_livestream. Si el servidor no está, decilo. \
Ahora: {hora}.\n\nArchivo relacionado:\n{archivo}"
    )
}

/// Panteón (el monitor de los MCP y del consumo) lleva la cuenta de los créditos de NaN.
/// Cada respuesta le manda su uso en segundo plano: si Panteón no está corriendo, no pasa nada
/// y la respuesta no espera. `PANTEON_URL` lo apunta a otro lado; `PANTEON_URL=no` lo apaga.
fn anotar_en_panteon(respuesta: &Value, modelo: &str) {
    let destino = crate::claves::leer("PANTEON_URL").unwrap_or_else(|| "http://127.0.0.1:7878".into());
    if destino == "no" {
        return;
    }
    let Some(registro) = registro_de_uso(respuesta, modelo) else {
        return;
    };
    let url = format!("{}/api/usage", destino.trim_end_matches('/'));
    std::thread::spawn(move || {
        let _ = ureq::post(&url).timeout(Duration::from_secs(3)).send_json(registro);
    });
}

/// El consumo de una respuesta de NaN, sin texto ni clave: modelo y tokens. Los créditos los
/// calcula Panteón con su tabla de precios.
fn registro_de_uso(respuesta: &Value, modelo: &str) -> Option<Value> {
    let uso = respuesta.get("usage")?;
    let entero = |ruta: &str| uso.pointer(ruta).and_then(Value::as_i64);
    let entrada = entero("/prompt_tokens").unwrap_or(0);
    let cache = entero("/prompt_tokens_details/cached_tokens")
        .or_else(|| entero("/prompt_cache_hit_tokens"))
        .unwrap_or(0)
        .clamp(0, entrada.max(0));
    Some(json!({
        "provider": "nan",
        "model": respuesta.get("model").and_then(Value::as_str).unwrap_or(modelo),
        "project": "deprorust",
        "input_tokens": entrada - cache,
        "cache_read_tokens": cache,
        "output_tokens": entero("/completion_tokens").unwrap_or(0),
        "id": respuesta.get("id").and_then(Value::as_str),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_registro_de_uso_separa_la_cache_y_no_lleva_texto() {
        let respuesta = json!({
            "id": "chatcmpl-1",
            "model": "deepseek-v4-flash",
            "choices": [{ "message": { "role": "assistant", "content": "algo privado" } }],
            "usage": { "prompt_tokens": 1000, "completion_tokens": 50, "prompt_tokens_details": { "cached_tokens": 800 } }
        });
        let r = registro_de_uso(&respuesta, "otro").unwrap();
        assert_eq!(r["provider"], "nan");
        assert_eq!(r["model"], "deepseek-v4-flash");
        assert_eq!(r["project"], "deprorust");
        assert_eq!(r["input_tokens"], 200);
        assert_eq!(r["cache_read_tokens"], 800);
        assert_eq!(r["output_tokens"], 50);
        assert_eq!(r["id"], "chatcmpl-1");
        assert!(!r.to_string().contains("algo privado"));
    }

    #[test]
    fn sin_usage_no_hay_registro_y_la_cache_no_pasa_la_entrada() {
        assert!(registro_de_uso(&json!({ "choices": [] }), "m").is_none());
        let r = registro_de_uso(&json!({ "usage": { "prompt_tokens": 10, "prompt_cache_hit_tokens": 99 } }), "mimo-v2.6-flash").unwrap();
        assert_eq!(r["model"], "mimo-v2.6-flash");
        assert_eq!(r["cache_read_tokens"], 10);
        assert_eq!(r["input_tokens"], 0);
        assert!(r["id"].is_null());
    }
}
