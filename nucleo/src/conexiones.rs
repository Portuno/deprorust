//! El chat de Conexiones. El cerebro es Grok. El resto de las cuentas se usa por la web.

use rusqlite::Connection;
use serde_json::{json, Value};

use crate::{aire, biblioteca, claves, nan, vitalidad, web, Error, Result};

const BASE: &str = "https://api.x.ai/v1";
const MODELO: &str = "grok-4";

pub fn anotar(conn: &Connection, texto: &str) -> Result<Option<String>> {
    let mut partes = texto.split_whitespace();
    let verbo = partes.next().unwrap_or("").to_lowercase();
    let resto: Vec<&str> = partes.collect();
    match verbo.as_str() {
        "cuenta" => {
            let red = resto.first().copied().unwrap_or("");
            let nombre = resto.get(1..).map(|p| p.join(" ")).unwrap_or_default();
            if red.is_empty() || nombre.trim().is_empty() {
                return Ok(Some("Falta la red y el nombre.".into()));
            }
            let id = vitalidad::cuenta(conn, red, nombre.trim())?;
            Ok(Some(format!("Anoté la cuenta {red} · {nombre} (#{id}).")))
        }
        "aparato" => {
            let nombre = resto.join(" ");
            if nombre.trim().is_empty() {
                return Ok(Some("Falta el nombre del aparato.".into()));
            }
            let id = vitalidad::cuenta(conn, "aparato", nombre.trim())?;
            Ok(Some(format!("Anoté el aparato {nombre} (#{id}).")))
        }
        v if aire::es_orden(v) => Ok(Some(aire::contestar(conn, v, &resto.join(" ")))),
        "radar" => {
            let fuente = resto.first().copied().unwrap_or("");
            let consulta = resto.get(1..).map(|p| p.join(" ")).unwrap_or_default();
            if fuente.is_empty() || consulta.trim().is_empty() {
                return Ok(Some("Falta la fuente y la consulta.".into()));
            }
            let id = biblioteca::radar(conn, consulta.trim(), fuente)?;
            Ok(Some(format!("Anoté el radar {fuente} · {consulta} (#{id}).")))
        }
        _ => Ok(None),
    }
}

pub fn pensar(conn: &Connection, trato: &str, turnos: &[(String, String)]) -> Result<String> {
    let Some(clave) = claves::leer("XAI_API_KEY") else {
        return Ok("Falta XAI_API_KEY. El chat de Conexiones no llama a la red.".into());
    };
    let mut mensajes = vec![json!({"role": "system", "content": sistema(trato)})];
    for (rol, texto) in turnos {
        let role = if rol == "operador" { "user" } else { "assistant" };
        mensajes.push(json!({"role": role, "content": texto}));
    }
    let herramientas = esquema();
    for _ in 0..6 {
        let paso = nan::paso_fijo(BASE, &clave, MODELO, &mensajes, &herramientas)?;
        if paso.llamadas.is_empty() {
            return Ok(claves::tapar(&paso.texto));
        }
        let mut asistente = paso.mensaje;
        if asistente.get("role").is_none() {
            asistente["role"] = json!("assistant");
        }
        mensajes.push(asistente);
        for llamada in paso.llamadas {
            let resultado = match ejecutar(conn, &llamada.nombre, &llamada.argumentos) {
                Ok(valor) => valor.to_string(),
                Err(error) => json!({"error": error.0}).to_string(),
            };
            mensajes.push(json!({
                "role": "tool",
                "tool_call_id": llamada.id,
                "content": claves::tapar(&resultado),
            }));
        }
    }
    Err(Error("Corté acá: fueron demasiadas vueltas.".into()))
}

fn ejecutar(conn: &Connection, nombre: &str, args: &Value) -> Result<Value> {
    let texto = |clave: &str| args.get(clave).and_then(Value::as_str).unwrap_or("").to_string();
    match nombre {
        "brazos" => Ok(claves::brazos(conn)),
        "probar" => Ok(claves::probar(conn, &texto("brazo"))),
        "web" => web::actuar(&texto("accion"), &texto("sitio"), &texto("texto")),
        "aire_orden" => match aire::desde_frase(conn, &texto("texto")) {
            Ok(dicho) => Ok(json!({"texto": dicho})),
            Err(error) => Ok(json!({"texto": error.0})),
        },
        otro => Err(Error(format!("No está la herramienta {otro}."))),
    }
}

fn esquema() -> Value {
    json!([
        {
            "type": "function",
            "function": {
                "name": "brazos",
                "description": "Dice si Grok y NaN tienen clave, si el Chrome local está, y si el notebook tiene clave. Nunca devuelve el valor.",
                "parameters": {"type": "object", "properties": {}}
            }
        },
        {
            "type": "function",
            "function": {
                "name": "probar",
                "description": "Prueba un brazo. Grok es la conexión nativa. Claude, Varona, Instinct, Gemini y Google se abren en el Chrome de Deprocast.",
                "parameters": {
                    "type": "object",
                    "properties": {"brazo": {"type": "string"}},
                    "required": ["brazo"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "web",
                "description": "Maneja el Chrome local. Acciones: abrir, leer, escribir, enviar. Sitios: claude, varona, instinct, gemini, google, gmail, calendario, drive. Varona es el otro perfil.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "accion": {"type": "string"},
                        "sitio": {"type": "string"},
                        "texto": {"type": "string"}
                    },
                    "required": ["accion", "sitio"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "aire_orden",
                "description": "Orden al aire. El argumento texto es la frase completa: radio, bluetooth, enlazar, soltar, banda, frecuencia, mover, retirar, wifi, escuchar, emitir, cerrar, callar o aire. Emitir solo entra en una banda marcada emision o ambas. En el 2.4, con bluetooth de audio, le o serial enlazado, la frase termina en callar. La sesión queda anotada: no pulsa el PTT ni apaga el adaptador.",
                "parameters": {
                    "type": "object",
                    "properties": {"texto": {"type": "string"}},
                    "required": ["texto"]
                }
            }
        }
    ])
}

fn sistema(trato: &str) -> String {
    format!(
        "Sos el chat de Conexiones de Deprocast, en el notebook de {trato}. \
Trato de usted. Te dirigís a él como «{trato}». \
Solo hablás de cuentas, aparatos, radares, el aire y la web. No inventás claves ni las repetís. \
Grok es la conexión nativa. Claude, Varona, Instinct, Gemini y Google se usan en el Chrome de Deprocast, no por clave. \
Varona es el otro perfil de Chrome. Instinct es WhatsApp Web. \
brazos dice presente, ausente o web. probar hace un ping o abre el sitio. web abre, lee, escribe o envía. \
Una cuenta se anota con «cuenta <red> <nombre>», un aparato con «aparato <nombre>» y un radar con «radar <fuente> <consulta>». \
El aire convive en este chat. «bluetooth <nombre> [audio|hid|serial|le]» anota un enlace y «enlazar <nombre>» lo deja activo. «soltar <nombre>» lo suelta. \
«radio <nombre> [hf|vhf|uhf|ism|sdr]» anota una radio. «banda <nombre> <desde> <hasta> [escucha|emision|ambas]» marca el derecho. «frecuencia <nombre> <MHz> [AM|FM|SSB|CW|digital]» fija el canal. \
«escuchar <radio> <frecuencia>» abre recepción. «emitir <radio> <frecuencia>» abre emisión solo dentro de una banda de emisión, y una sola vez. \
En el 2.4, si hay bluetooth de audio, le o serial enlazado, la emisión no abre: hace falta «emitir <radio> <frecuencia> callar». «callar» cierra la emisión y devuelve el bluetooth. «cerrar <radio>» cierra la sesión de esa radio. \
«wifi <canal>» anota el canal que comparte el 2.4. «aire» muestra el mapa. «mover <frecuencia> <MHz>» y «retirar <frecuencia>» no tocan un canal con sesión abierta. \
La sesión queda anotada en el cuaderno. No pulsa el PTT ni apaga el adaptador. \
Esas frases las escribe el operador."
    )
}
