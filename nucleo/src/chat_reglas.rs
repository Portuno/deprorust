//! Guardia de horas, escriba y el sí explícito. Destruir no se cuela por una herramienta.

use rusqlite::Connection;
use serde_json::{json, Value};

use crate::{finanzas, memoria, misiones, nan, Result};

pub fn guardia(texto: &str) -> Option<String> {
    let n = normalizar(texto);
    let reunion = ["reunion", "meeting", "llamada", "junta"]
        .iter()
        .any(|p| n.split_whitespace().any(|w| w == *p) || n.contains(p));
    if !reunion || !tiene_hora(&n) || tiene_fecha(&n) {
        return None;
    }
    Some("No anoto una reunión con hora y sin fecha.".into())
}

struct Baldes {
    recuerdos: Vec<(String, String)>,
    inventario: Vec<(String, String)>,
    sides: Vec<(String, String)>,
    montos: Vec<(f64, String, String)>,
}

pub fn escriba(conn: &Connection, texto: &str) -> Result<usize> {
    let limpio = texto.trim();
    if limpio.chars().count() < 12 {
        return Ok(0);
    }
    let baldes = if let Some(clave) = clave(conn)? {
        match pedir(limpio, &clave) {
            Ok(baldes) => baldes,
            Err(_) => return Ok(0),
        }
    } else {
        heuristica(limpio)
    };
    aplicar(conn, baldes)
}

pub fn afirma(texto: &str) -> bool {
    let palabras = normalizar(texto);
    palabras.split_whitespace().any(|w| {
        matches!(
            w,
            "si" | "confirmo"
                | "confirmado"
                | "dale"
                | "adelante"
                | "hacelo"
                | "hazlo"
                | "borralo"
                | "descartalo"
                | "descarta"
                | "descarte"
        )
    })
}

pub fn filtrar_confirmado(conn: &Connection, args: &Value) -> Value {
    if !crate::pedido::si(args) {
        return args.clone();
    }
    let dicho = ultimo_operador(conn).unwrap_or_default();
    if afirma(&dicho) {
        return args.clone();
    }
    let mut copia = args.clone();
    if let Some(obj) = copia.as_object_mut() {
        obj.insert("confirmado".into(), json!(false));
    }
    copia
}

fn clave(conn: &Connection) -> Result<Option<String>> {
    crate::clave_nan(conn)
}

fn pedir(texto: &str, clave: &str) -> Result<Baldes> {
    let sistema = "Devolvé solo JSON con recuerdos (0 a 3, texto y tipo hecho|meta|preferencia), inventario (0 a 2, nombre), side_quests (0 a 2, titulo y disparador), montos (0 a 3, monto numérico y descripcion). Nada pasajero.";
    let paso = nan::paso(
        &nan::base(),
        clave,
        &[
            json!({"role": "system", "content": sistema}),
            json!({"role": "user", "content": texto}),
        ],
        &json!([]),
    )?;
    Ok(desde_json(&paso.texto))
}

fn desde_json(texto: &str) -> Baldes {
    let crudo = texto.trim().trim_start_matches("```json").trim_start_matches("```").trim_end_matches("```");
    let valor: Value = serde_json::from_str(crudo).unwrap_or(Value::Null);
    let mut baldes = Baldes { recuerdos: Vec::new(), inventario: Vec::new(), sides: Vec::new(), montos: Vec::new() };
    if let Some(lista) = valor.get("recuerdos").and_then(Value::as_array) {
        for item in lista.iter().take(3) {
            let texto = item.get("texto").and_then(Value::as_str).unwrap_or("").trim().to_string();
            if texto.is_empty() {
                continue;
            }
            let tipo = item.get("tipo").and_then(Value::as_str).unwrap_or("hecho").to_string();
            baldes.recuerdos.push((texto, tipo));
        }
    }
    if let Some(lista) = valor.get("inventario").and_then(Value::as_array) {
        for item in lista.iter().take(2) {
            let nombre = item.get("nombre").and_then(Value::as_str).unwrap_or("").trim().to_string();
            if nombre.is_empty() {
                continue;
            }
            let tipo = item.get("tipo").and_then(Value::as_str).unwrap_or("recurso").to_string();
            baldes.inventario.push((nombre, tipo));
        }
    }
    if let Some(lista) = valor.get("side_quests").and_then(Value::as_array) {
        for item in lista.iter().take(2) {
            let titulo = item.get("titulo").and_then(Value::as_str).unwrap_or("").trim().to_string();
            if titulo.is_empty() {
                continue;
            }
            let disparador = item
                .get("disparador")
                .and_then(Value::as_str)
                .or_else(|| item.get("detalle").and_then(Value::as_str))
                .unwrap_or("")
                .to_string();
            baldes.sides.push((titulo, disparador));
        }
    }
    if let Some(lista) = valor.get("montos").and_then(Value::as_array) {
        for item in lista.iter().take(3) {
            let Some(monto) = item.get("monto").and_then(Value::as_f64) else { continue };
            let descripcion = item.get("descripcion").and_then(Value::as_str).unwrap_or("").trim().to_string();
            let dicho = item.get("dicho").and_then(Value::as_str).unwrap_or("").to_string();
            baldes.montos.push((monto, descripcion, dicho));
        }
    }
    baldes
}

fn heuristica(texto: &str) -> Baldes {
    let mut baldes = Baldes { recuerdos: Vec::new(), inventario: Vec::new(), sides: Vec::new(), montos: Vec::new() };
    for trozo in texto.split(|c| c == '.' || c == '\n' || c == ';') {
        let frase = trozo.split_whitespace().collect::<Vec<_>>().join(" ");
        if frase.chars().count() < 12 {
            continue;
        }
        let n = normalizar(&frase);
        if let Some(resto) = n
            .strip_prefix("recorda que ")
            .or_else(|| n.strip_prefix("recuerda que "))
            .or_else(|| n.strip_prefix("acordate que "))
            .or_else(|| n.strip_prefix("acordate de "))
        {
            empujar_recuerdo(&mut baldes, resto, if resto.contains("meta") { "meta" } else { "hecho" });
        } else if let Some(resto) = n.strip_prefix("mi meta es ") {
            empujar_recuerdo(&mut baldes, resto, "meta");
        } else if let Some(resto) = n.strip_prefix("prefiero ") {
            empujar_recuerdo(&mut baldes, resto, "preferencia");
        } else if n.starts_with("tengo que ") || n.starts_with("hay que ") || n.starts_with("cuando ") || n.starts_with("si salgo") {
            if baldes.sides.len() < 2 {
                baldes.sides.push((frase.clone(), n.clone()));
            }
        } else if n.starts_with("tengo ") {
            if baldes.inventario.len() < 2 {
                let nombre = n.trim_start_matches("tengo ").trim().to_string();
                if !nombre.is_empty() {
                    baldes.inventario.push((nombre, "recurso".into()));
                }
            }
        }
        if baldes.montos.len() < 3 {
            if let Some(monto) = monto_dicho(&n) {
                baldes.montos.push((monto, frase.clone(), frase));
            }
        }
    }
    baldes
}

fn empujar_recuerdo(baldes: &mut Baldes, resto: &str, tipo: &str) {
    if baldes.recuerdos.len() >= 3 {
        return;
    }
    let frase = resto.split_whitespace().collect::<Vec<_>>().join(" ");
    if !frase.is_empty() {
        baldes.recuerdos.push((frase, tipo.into()));
    }
}

fn monto_dicho(n: &str) -> Option<f64> {
    let sale = n.contains("gast") || n.contains("pague") || n.contains("pagué");
    let entra = n.contains("cobr") || n.contains("ingreso") || n.contains("me pagaron");
    if !sale && !entra {
        return None;
    }
    let mut numero = String::new();
    for c in n.chars() {
        if c.is_ascii_digit() || c == '.' || c == ',' {
            numero.push(if c == ',' { '.' } else { c });
        } else if !numero.is_empty() {
            break;
        }
    }
    let valor: f64 = numero.parse().ok()?;
    if valor == 0.0 {
        return None;
    }
    Some(if sale { -valor.abs() } else { valor.abs() })
}

fn aplicar(conn: &Connection, baldes: Baldes) -> Result<usize> {
    let mut n = 0usize;
    for (texto, tipo) in baldes.recuerdos {
        memoria::recordar_como(conn, &texto, &tipo, "escriba")?;
        n += 1;
    }
    for (nombre, tipo) in baldes.inventario {
        conn.execute(
            "INSERT INTO inventario (personaje, nombre, detalle, tipo, estado, creada_en) VALUES ('jugador', ?1, '', ?2, 'sugerido', ?3)",
            rusqlite::params![nombre, tipo, crate::ahora_ms()],
        )?;
        n += 1;
    }
    for (titulo, disparador) in baldes.sides {
        misiones::side_con_disparador(conn, &titulo, &disparador)?;
        n += 1;
    }
    for (monto, descripcion, dicho) in baldes.montos {
        if finanzas::sugerir(conn, monto, &descripcion, &dicho)?.is_some() {
            n += 1;
        }
    }
    Ok(n)
}

fn ultimo_operador(conn: &Connection) -> Result<String> {
    Ok(conn
        .query_row(
            "SELECT texto FROM mensajes WHERE rol = 'operador' ORDER BY id DESC LIMIT 1",
            [],
            |f| f.get(0),
        )
        .unwrap_or_default())
}

fn tiene_hora(n: &str) -> bool {
    if let Some(i) = n.find("a las ") {
        if n[i + 6..].chars().next().is_some_and(|c| c.is_ascii_digit()) {
            return true;
        }
    }
    let b = n.as_bytes();
    b.windows(3).any(|w| w[0].is_ascii_digit() && w[1] == b':' && w[2].is_ascii_digit())
}

fn tiene_fecha(n: &str) -> bool {
    const DIAS: &[&str] = &[
        "lunes", "martes", "miercoles", "jueves", "viernes", "sabado", "domingo", "hoy", "manana", "pasado",
    ];
    if DIAS.iter().any(|d| n.split_whitespace().any(|w| w == *d)) {
        return true;
    }
    n.chars().collect::<Vec<_>>().windows(4).any(|w| w.iter().all(|c| c.is_ascii_digit()))
        || n.split_whitespace().any(|w| w.contains('/'))
}

fn normalizar(texto: &str) -> String {
    texto
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' => 'a',
            'é' | 'è' | 'ë' => 'e',
            'í' | 'ì' | 'ï' => 'i',
            'ó' | 'ò' | 'ö' => 'o',
            'ú' | 'ù' | 'ü' => 'u',
            'ñ' => 'ñ',
            otro => otro,
        })
        .filter(|c| c.is_ascii_alphanumeric() || *c == 'ñ' || c.is_whitespace() || *c == ':')
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
