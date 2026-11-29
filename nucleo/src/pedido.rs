//! Lectura chica de los argumentos JSON que llegan del chat, del CLI y de la cara.

use serde_json::Value;

pub fn texto(args: &Value, clave: &str) -> String {
    args.get(clave).and_then(Value::as_str).unwrap_or("").trim().to_string()
}

pub fn entero(args: &Value, clave: &str) -> Option<i64> {
    args.get(clave)
        .and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|s| s.parse().ok())))
}

pub fn si(args: &Value) -> bool {
    match args.get("confirmado") {
        Some(Value::Bool(v)) => *v,
        Some(Value::String(s)) => {
            let n = s.trim().to_lowercase();
            n == "true" || n == "si" || n == "sí" || n == "1"
        }
        Some(Value::Number(n)) => n.as_i64() == Some(1),
        _ => false,
    }
}
