//! El aire del cuaderno: bluetooth, radios, bandas y la sesión abierta.
//! Una sola emisión a la vez. El 2.4 se comparte con el bluetooth y con el wifi.
//! La sesión queda anotada. No pulsa el PTT ni toca el adaptador del sistema.

use rusqlite::{Connection, OptionalExtension};
use serde_json::{json, Value};

use crate::{ahora_ms, Error, Result};

const ISM_DESDE: i64 = 2_402_000_000;
const ISM_HASTA: i64 = 2_480_000_000;

#[derive(Clone)]
struct Banda {
    id: i64,
    nombre: String,
    desde: i64,
    hasta: i64,
    uso: String,
    potencia: i64,
}

struct Enlace {
    id: i64,
    nombre: String,
    perfil: String,
    estado: String,
}

struct Frecuencia {
    id: i64,
    nombre: String,
    hz: i64,
    ancho: i64,
}

struct Abierta {
    radio: String,
    frecuencia_id: i64,
    frecuencia: String,
    desde: i64,
    hasta: i64,
    sentido: String,
}

enum Derecho {
    Libre(i64),
    SoloEscucha,
    Fuera,
}

pub fn asegurar(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS aire_radios (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           nombre TEXT NOT NULL DEFAULT '',
           clase TEXT NOT NULL DEFAULT 'vhf',
           estado TEXT NOT NULL DEFAULT 'presente',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS aire_enlaces (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           nombre TEXT NOT NULL DEFAULT '',
           perfil TEXT NOT NULL DEFAULT 'le',
           estado TEXT NOT NULL DEFAULT 'anotado',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS aire_bandas (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           nombre TEXT NOT NULL DEFAULT '',
           hz_desde INTEGER NOT NULL DEFAULT 0,
           hz_hasta INTEGER NOT NULL DEFAULT 0,
           uso TEXT NOT NULL DEFAULT 'escucha',
           potencia_max_mw INTEGER NOT NULL DEFAULT 0,
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS aire_frecuencias (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           nombre TEXT NOT NULL DEFAULT '',
           hz INTEGER NOT NULL DEFAULT 0,
           modo TEXT NOT NULL DEFAULT 'FM',
           ancho_hz INTEGER NOT NULL DEFAULT 12500,
           estado TEXT NOT NULL DEFAULT 'activa',
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS aire_ocupantes (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           nombre TEXT NOT NULL DEFAULT '',
           hz_desde INTEGER NOT NULL DEFAULT 0,
           hz_hasta INTEGER NOT NULL DEFAULT 0,
           creada_en INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS aire_sesiones (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           radio_id INTEGER NOT NULL DEFAULT 0,
           frecuencia_id INTEGER NOT NULL DEFAULT 0,
           sentido TEXT NOT NULL DEFAULT 'recepcion',
           estado TEXT NOT NULL DEFAULT 'abierta',
           nota TEXT NOT NULL DEFAULT '',
           abierta_en INTEGER NOT NULL DEFAULT 0,
           cerrada_en INTEGER
         );",
    )?;
    Ok(())
}

pub fn es_orden(verbo: &str) -> bool {
    matches!(
        verbo,
        "aire" | "bluetooth"
            | "radio"
            | "banda"
            | "frecuencia"
            | "wifi"
            | "escuchar"
            | "emitir"
            | "callar"
            | "enlazar"
            | "soltar"
            | "mover"
            | "cerrar"
            | "retirar"
    )
}

pub fn contestar(conn: &Connection, verbo: &str, resto: &str) -> String {
    match orden(conn, verbo, resto) {
        Ok(valor) => valor.get("texto").and_then(Value::as_str).unwrap_or("Listo.").to_string(),
        Err(error) => error.0,
    }
}

pub fn desde_frase(conn: &Connection, texto: &str) -> Result<String> {
    let mut partes = texto.split_whitespace();
    let verbo = partes.next().unwrap_or("").to_lowercase();
    if !es_orden(&verbo) {
        return Err(Error(
            "El aire entiende radio, bluetooth, enlazar, soltar, banda, frecuencia, mover, retirar, wifi, escuchar, emitir, cerrar, callar y aire.".into(),
        ));
    }
    let resto = partes.collect::<Vec<_>>().join(" ");
    let valor = orden(conn, &verbo, &resto)?;
    Ok(valor.get("texto").and_then(Value::as_str).unwrap_or("Listo.").to_string())
}

pub fn panorama(conn: &Connection) -> Result<Value> {
    let lineas = lineas(conn)?;
    Ok(json!({
        "lineas": lineas,
        "marcas": marcas(conn)?,
        "texto": lineas.join("\n"),
    }))
}

fn orden(conn: &Connection, verbo: &str, resto: &str) -> Result<Value> {
    match verbo {
        "aire" => panorama(conn),
        "radio" => orden_radio(conn, resto),
        "bluetooth" => orden_bluetooth(conn, resto),
        "enlazar" => enlazar(conn, resto),
        "soltar" => soltar(conn, resto),
        "banda" => orden_banda(conn, resto),
        "frecuencia" => orden_frecuencia(conn, resto),
        "mover" => orden_mover(conn, resto),
        "retirar" => retirar(conn, resto),
        "wifi" => anotar_wifi(conn, resto),
        "escuchar" => orden_sesion(conn, resto, "recepcion"),
        "emitir" => orden_sesion(conn, resto, "emision"),
        "cerrar" => cerrar(conn, resto),
        "callar" => callar(conn),
        _ => Err(Error("Esa orden no es del aire.".into())),
    }
}

pub fn anotar_radio(conn: &Connection, nombre: &str, clase: &str) -> Result<Value> {
    let nombre = exigir(nombre, "Falta el nombre de la radio.")?;
    let clase = clase_o(clase)?;
    if let Some(id) = buscar(conn, "aire_radios", &nombre, "")? {
        conn.execute("UPDATE aire_radios SET clase = ?1 WHERE id = ?2", (clase, id))?;
        return Ok(json!({"id": id, "texto": format!("La radio {nombre} quedó en {clase}.")}));
    }
    conn.execute(
        "INSERT INTO aire_radios (nombre, clase, creada_en) VALUES (?1, ?2, ?3)",
        (&nombre, clase, ahora_ms()),
    )?;
    Ok(json!({"id": conn.last_insert_rowid(), "texto": format!("Anoté la radio {nombre}, {clase}.")}))
}

pub fn anotar_bluetooth(conn: &Connection, nombre: &str, perfil: &str) -> Result<Value> {
    let nombre = exigir(nombre, "Falta el nombre del bluetooth.")?;
    let perfil = perfil_o(perfil)?;
    if let Some(id) = buscar(conn, "aire_enlaces", &nombre, "")? {
        conn.execute("UPDATE aire_enlaces SET perfil = ?1 WHERE id = ?2", (perfil, id))?;
        return Ok(json!({"id": id, "texto": format!("El bluetooth {nombre} quedó en {perfil}.")}));
    }
    conn.execute(
        "INSERT INTO aire_enlaces (nombre, perfil, creada_en) VALUES (?1, ?2, ?3)",
        (&nombre, perfil, ahora_ms()),
    )?;
    Ok(json!({"id": conn.last_insert_rowid(), "texto": format!("Anoté el bluetooth {nombre}, {perfil}.")}))
}

pub fn enlazar(conn: &Connection, nombre: &str) -> Result<Value> {
    let nombre = exigir(nombre, "Falta el nombre del bluetooth.")?;
    let enlace = enlace_por(conn, &nombre)?;
    if enlace.estado == "enlazado" {
        return Ok(json!({"id": enlace.id, "texto": format!("{nombre} ya está enlazado.")}));
    }
    if enlace.estado == "callado" {
        return Err(Error(format!(
            "{nombre} está callado por una emisión en el 2.4. Cerrá esa emisión antes de volver a enlazarlo."
        )));
    }
    if es_perfil_que_cede(&enlace.perfil) {
        if let Some(emision) = emision_abierta(conn)? {
            if solapa(emision.desde, emision.hasta, ISM_DESDE, ISM_HASTA) {
                return Err(Error(format!(
                    "Hay una emisión de {} en el 2.4. Callala antes de enlazar {}.",
                    emision.radio, enlace.nombre
                )));
            }
        }
    }
    conn.execute("UPDATE aire_enlaces SET estado = 'enlazado' WHERE id = ?1", [enlace.id])?;
    let mut texto = format!("Enlacé {}.", enlace.nombre);
    if enlace.perfil == "hid" {
        if let Some(emision) = emision_abierta(conn)? {
            if solapa(emision.desde, emision.hasta, ISM_DESDE, ISM_HASTA) {
                texto.push_str(" Hay una emisión en el 2.4: el HID convive, el audio no.");
            }
        }
    }
    Ok(json!({"id": enlace.id, "texto": texto}))
}

pub fn soltar(conn: &Connection, nombre: &str) -> Result<Value> {
    let nombre = exigir(nombre, "Falta el nombre del bluetooth.")?;
    let enlace = enlace_por(conn, &nombre)?;
    conn.execute("UPDATE aire_enlaces SET estado = 'anotado' WHERE id = ?1", [enlace.id])?;
    Ok(json!({"id": enlace.id, "texto": format!("Solté {}.", enlace.nombre)}))
}

pub fn anotar_banda(conn: &Connection, nombre: &str, desde: &str, hasta: &str, uso: &str, potencia: i64) -> Result<Value> {
    let nombre = exigir(nombre, "Falta el nombre de la banda.")?;
    let desde_hz = hercios(desde)?;
    let hasta_hz = hercios(hasta)?;
    if desde_hz >= hasta_hz {
        return Err(Error("El desde tiene que ser menor que el hasta.".into()));
    }
    if potencia < 0 {
        return Err(Error("La potencia no puede ser negativa.".into()));
    }
    let uso = uso_o(uso)?;
    let dicho = uso_dicho(uso);
    let rango = format!("{}–{}", mhz(desde_hz), mhz(hasta_hz));
    if let Some(id) = buscar(conn, "aire_bandas", &nombre, "")? {
        seguiria(conn, id, desde_hz, hasta_hz, uso)?;
        conn.execute(
            "UPDATE aire_bandas SET hz_desde = ?1, hz_hasta = ?2, uso = ?3, potencia_max_mw = ?4 WHERE id = ?5",
            (desde_hz, hasta_hz, uso, potencia, id),
        )?;
        return Ok(json!({"id": id, "texto": format!("La banda {nombre} quedó en {rango}, {dicho}.")}));
    }
    conn.execute(
        "INSERT INTO aire_bandas (nombre, hz_desde, hz_hasta, uso, potencia_max_mw, creada_en) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        (&nombre, desde_hz, hasta_hz, uso, potencia, ahora_ms()),
    )?;
    Ok(json!({"id": conn.last_insert_rowid(), "texto": format!("Anoté la banda {nombre}, {rango}, {dicho}.")}))
}

pub fn anotar_frecuencia(conn: &Connection, nombre: &str, hz_texto: &str, modo: &str, ancho: Option<i64>) -> Result<Value> {
    let nombre = exigir(nombre, "Falta el nombre de la frecuencia.")?;
    let hz = hercios(hz_texto)?;
    let modo = modo_o(modo)?;
    let ancho = ancho_de(modo, ancho)?;
    if let Some(id) = buscar(conn, "aire_frecuencias", &nombre, "AND estado = 'activa'")? {
        if frecuencia_ocupada(conn, id)? {
            return Err(Error(format!("Hay una sesión abierta en {nombre}.")));
        }
        conn.execute(
            "UPDATE aire_frecuencias SET hz = ?1, modo = ?2, ancho_hz = ?3 WHERE id = ?4",
            (hz, modo, ancho, id),
        )?;
        return Ok(json!({"id": id, "texto": format!("Dejé {nombre} en {}, {modo}.", mhz(hz))}));
    }
    conn.execute(
        "INSERT INTO aire_frecuencias (nombre, hz, modo, ancho_hz, creada_en) VALUES (?1, ?2, ?3, ?4, ?5)",
        (&nombre, hz, modo, ancho, ahora_ms()),
    )?;
    Ok(json!({"id": conn.last_insert_rowid(), "texto": format!("Anoté la frecuencia {nombre} en {}, {modo}.", mhz(hz))}))
}

pub fn mover(conn: &Connection, nombre: &str, hz_texto: &str) -> Result<Value> {
    let nombre = exigir(nombre, "Falta el nombre de la frecuencia.")?;
    let frec = frecuencia_por(conn, &nombre)?;
    if frecuencia_ocupada(conn, frec.id)? {
        return Err(Error(format!("Hay una sesión abierta en {}.", frec.nombre)));
    }
    let hz = hercios(hz_texto)?;
    conn.execute("UPDATE aire_frecuencias SET hz = ?1 WHERE id = ?2", (hz, frec.id))?;
    Ok(json!({"id": frec.id, "texto": format!("Dejé {} en {}.", frec.nombre, mhz(hz))}))
}

pub fn retirar(conn: &Connection, nombre: &str) -> Result<Value> {
    let nombre = exigir(nombre, "Falta el nombre de la frecuencia.")?;
    let frec = frecuencia_por(conn, &nombre)?;
    if frecuencia_ocupada(conn, frec.id)? {
        return Err(Error(format!("Hay una sesión abierta en {}.", frec.nombre)));
    }
    conn.execute("UPDATE aire_frecuencias SET estado = 'retirada' WHERE id = ?1", [frec.id])?;
    Ok(json!({"id": frec.id, "texto": format!("Retiré {}.", frec.nombre)}))
}

pub fn anotar_wifi(conn: &Connection, canal_texto: &str) -> Result<Value> {
    let limpio = canal_texto.trim().trim_start_matches("canal").trim();
    let canal: i64 = limpio.parse().map_err(|_| Error("El canal de wifi va de 1 a 14.".into()))?;
    if !(1..=14).contains(&canal) {
        return Err(Error("El canal de wifi va de 1 a 14.".into()));
    }
    let (desde, hasta) = rango_wifi(canal);
    let nombre = format!("wifi {canal}");
    let rango = format!("{}–{}", mhz(desde), mhz(hasta));
    if let Some(id) = buscar(conn, "aire_ocupantes", &nombre, "")? {
        conn.execute(
            "UPDATE aire_ocupantes SET hz_desde = ?1, hz_hasta = ?2 WHERE id = ?3",
            (desde, hasta, id),
        )?;
        return Ok(json!({"id": id, "texto": format!("El wifi del canal {canal} quedó en {rango}.")}));
    }
    conn.execute(
        "INSERT INTO aire_ocupantes (nombre, hz_desde, hz_hasta, creada_en) VALUES (?1, ?2, ?3, ?4)",
        (&nombre, desde, hasta, ahora_ms()),
    )?;
    Ok(json!({"id": conn.last_insert_rowid(), "texto": format!("Anoté el wifi del canal {canal}, {rango}.")}))
}

pub fn sesion(conn: &Connection, radio_nombre: &str, frec_nombre: &str, sentido: &str, convivir: &str) -> Result<Value> {
    let radio_nombre = exigir(radio_nombre, "Falta la radio.")?;
    let frec_nombre = exigir(frec_nombre, "Falta la frecuencia.")?;
    let radio_id = radio_por(conn, &radio_nombre)?;
    let radio = radio_nombre;
    let frec = frecuencia_por(conn, &frec_nombre)?;
    if radio_ocupada(conn, radio_id)? {
        return Err(Error(format!("{radio} ya tiene una sesión abierta.")));
    }
    let (desde, hasta) = paso(frec.hz, frec.ancho);
    let abiertas = abiertas(conn)?;
    if sentido == "emision" {
        if !convivir.is_empty() && !es_convivir(convivir) {
            return Err(Error("Para convivir en el 2.4, el valor es callar.".into()));
        }
        if let Some(otra) = abiertas.iter().find(|s| s.sentido == "emision") {
            return Err(Error(format!("Ya hay una emisión abierta en {}.", otra.radio)));
        }
        let tope = match derecho(&cargar_bandas(conn)?, frec.hz) {
            Derecho::Libre(tope) => tope,
            Derecho::SoloEscucha => {
                return Err(Error("Esa frecuencia cae en una banda que está solo para escucha.".into()))
            }
            Derecho::Fuera => {
                return Err(Error(
                    "Esa frecuencia no está en una banda de emisión. Marcá la banda antes, con uso emision o ambas.".into(),
                ))
            }
        };
        if let Some(rx) = abiertas.iter().find(|s| s.sentido == "recepcion" && solapa(desde, hasta, s.desde, s.hasta)) {
            return Err(Error(format!("La emisión taparía la escucha de {} en {}.", rx.radio, rx.frecuencia)));
        }
        let mut nota = String::new();
        let mut callados = Vec::new();
        if solapa(desde, hasta, ISM_DESDE, ISM_HASTA) {
            let enlaces = cargar_enlaces(conn)?;
            let ceder: Vec<&Enlace> = enlaces
                .iter()
                .filter(|e| e.estado == "enlazado" && es_perfil_que_cede(&e.perfil))
                .collect();
            if !ceder.is_empty() && !es_convivir(convivir) {
                let nombres = ceder.iter().map(|e| e.nombre.as_str()).collect::<Vec<_>>().join(", ");
                return Err(Error(format!(
                    "Hay bluetooth enlazado en el 2.4 ({nombres}). Para emitir ahí, la orden es «emitir {radio} {} callar».",
                    frec.nombre
                )));
            }
            let hid: Vec<&str> = enlaces
                .iter()
                .filter(|e| e.estado == "enlazado" && e.perfil == "hid")
                .map(|e| e.nombre.as_str())
                .collect();
            if !hid.is_empty() {
                nota = format!(
                    "Sigue enlazado el HID {}: es poco tráfico, pero está en el mismo 2.4.",
                    hid.join(", ")
                );
            }
            for wifi in cargar_ocupantes(conn)? {
                if solapa(desde, hasta, wifi.0, wifi.1) {
                    if !nota.is_empty() {
                        nota.push(' ');
                    }
                    nota.push_str(&format!("El {} pisa esta emisión.", wifi.2));
                }
            }
            con_transaccion(conn, |conn| {
                if es_convivir(convivir) {
                    for enlace in &ceder {
                        conn.execute("UPDATE aire_enlaces SET estado = 'callado' WHERE id = ?1", [enlace.id])?;
                        callados.push(enlace.nombre.clone());
                    }
                }
                insertar_sesion(conn, radio_id, frec.id, "emision", &nota)?;
                Ok(())
            })?;
        } else {
            insertar_sesion(conn, radio_id, frec.id, "emision", "")?;
        }
        let mut texto = format!("Emito {} en {radio}.", frec.nombre);
        if tope > 0 {
            texto.push_str(&format!(" Tope {tope} mW."));
        }
        if !callados.is_empty() {
            texto.push_str(&format!(" Callé el bluetooth: {}.", callados.join(", ")));
        }
        if !nota.is_empty() {
            texto.push(' ');
            texto.push_str(&nota);
        }
        return Ok(json!({"texto": texto}));
    }
    if let Some(tx) = abiertas.iter().find(|s| s.sentido == "emision" && solapa(desde, hasta, s.desde, s.hasta)) {
        return Err(Error(format!("La emisión de {} en {} tapa esa escucha.", tx.radio, tx.frecuencia)));
    }
    insertar_sesion(conn, radio_id, frec.id, "recepcion", "")?;
    Ok(json!({"texto": format!("Escucho {} en {radio}.", frec.nombre)}))
}

pub fn callar(conn: &Connection) -> Result<Value> {
    let (emisiones, devueltos) = con_transaccion(conn, |conn| {
        let emisiones = conn.execute(
            "UPDATE aire_sesiones SET estado = 'cerrada', cerrada_en = ?1 WHERE estado = 'abierta' AND sentido = 'emision'",
            [ahora_ms()],
        )?;
        let devueltos = conn.execute("UPDATE aire_enlaces SET estado = 'enlazado' WHERE estado = 'callado'", [])?;
        Ok((emisiones, devueltos))
    })?;
    let texto = match (emisiones, devueltos) {
        (0, 0) => "No había emisión abierta.".to_string(),
        (0, _) => "No había emisión abierta. El bluetooth volvió a enlazarse.".to_string(),
        (_, 0) => "Callé la emisión.".to_string(),
        _ => "Callé la emisión y el bluetooth volvió a enlazarse.".to_string(),
    };
    Ok(json!({"texto": texto}))
}

pub fn cerrar(conn: &Connection, nombre: &str) -> Result<Value> {
    let nombre = exigir(nombre, "Falta la radio.")?;
    let radio_id = radio_por(conn, &nombre)?;
    let cerro = con_transaccion(conn, |conn| {
        let n = conn.execute(
            "UPDATE aire_sesiones SET estado = 'cerrada', cerrada_en = ?1 WHERE radio_id = ?2 AND estado = 'abierta'",
            (ahora_ms(), radio_id),
        )?;
        if n == 0 {
            return Err(Error(format!("{nombre} no tiene nada abierto.")));
        }
        let queda: i64 = conn.query_row(
            "SELECT COUNT(*) FROM aire_sesiones WHERE estado = 'abierta' AND sentido = 'emision'",
            [],
            |f| f.get(0),
        )?;
        if queda == 0 {
            Ok(conn.execute("UPDATE aire_enlaces SET estado = 'enlazado' WHERE estado = 'callado'", [])?)
        } else {
            Ok(0)
        }
    })?;
    let mut texto = format!("Cerré {nombre}.");
    if cerro > 0 {
        texto.push_str(" El bluetooth volvió a enlazarse.");
    }
    Ok(json!({"texto": texto}))
}

fn lineas(conn: &Connection) -> Result<Vec<String>> {
    let mut lineas = Vec::new();
    let radios = textos(conn, "SELECT nombre || ' · ' || clase FROM aire_radios ORDER BY id")?;
    if !radios.is_empty() {
        lineas.push("Radios".into());
        lineas.extend(radios);
    }
    let enlaces = textos(conn, "SELECT nombre || ' · ' || perfil || ' · ' || estado FROM aire_enlaces ORDER BY id")?;
    if !enlaces.is_empty() {
        lineas.push("Bluetooth".into());
        lineas.extend(enlaces);
    }
    let mut bandas = Vec::new();
    for banda in cargar_bandas(conn)? {
        let mut linea = format!(
            "{} · {}–{} · {}",
            banda.nombre,
            mhz(banda.desde),
            mhz(banda.hasta),
            uso_dicho(&banda.uso)
        );
        if banda.potencia > 0 {
            linea.push_str(&format!(" · {} mW", banda.potencia));
        }
        bandas.push(linea);
    }
    if !bandas.is_empty() {
        lineas.push("Bandas".into());
        lineas.extend(bandas);
    }
    let frecuencias = textos(
        conn,
        "SELECT nombre || ' · ' || hz || ' · ' || modo FROM aire_frecuencias WHERE estado = 'activa' ORDER BY hz",
    )?;
    if !frecuencias.is_empty() {
        lineas.push("Frecuencias".into());
        for cruda in frecuencias {
            let mut partes = cruda.splitn(3, " · ");
            let nombre = partes.next().unwrap_or("");
            let hz: i64 = partes.next().unwrap_or("0").parse().unwrap_or(0);
            let modo = partes.next().unwrap_or("");
            lineas.push(format!("{nombre} · {} · {modo}", mhz(hz)));
        }
    }
    let ocupantes = textos(conn, "SELECT nombre || ' · ' || hz_desde || ' · ' || hz_hasta FROM aire_ocupantes ORDER BY hz_desde")?;
    if !ocupantes.is_empty() {
        lineas.push("Wifi".into());
        for cruda in ocupantes {
            let mut partes = cruda.splitn(3, " · ");
            let nombre = partes.next().unwrap_or("");
            let desde: i64 = partes.next().unwrap_or("0").parse().unwrap_or(0);
            let hasta: i64 = partes.next().unwrap_or("0").parse().unwrap_or(0);
            lineas.push(format!("{nombre} · {}–{}", mhz(desde), mhz(hasta)));
        }
    }
    let mut ahora = Vec::new();
    for sesion in abiertas(conn)? {
        let verbo = if sesion.sentido == "emision" { "emisión" } else { "escucha" };
        ahora.push(format!("{verbo} · {} · {}", sesion.radio, sesion.frecuencia));
    }
    if !ahora.is_empty() {
        lineas.push("Ahora".into());
        lineas.extend(ahora);
    }
    if lineas.is_empty() {
        lineas.push("Todavía no hay radios ni frecuencias. El 2.4 ya está ocupado por el bluetooth.".into());
    } else {
        lineas.push(format!("2.4 · bluetooth {}–{}", mhz(ISM_DESDE), mhz(ISM_HASTA)));
    }
    Ok(lineas)
}

fn marcas(conn: &Connection) -> Result<Vec<Value>> {
    let mut marcas = Vec::new();
    let mut estado = "libre";
    for enlace in cargar_enlaces(conn)? {
        if enlace.estado == "callado" {
            estado = "callado";
            break;
        }
        if enlace.estado == "enlazado" {
            estado = "enlazado";
        }
    }
    marcas.push(json!({
        "tipo": "ocupante",
        "nombre": "bluetooth",
        "desde": ISM_DESDE,
        "hasta": ISM_HASTA,
        "estado": estado,
    }));
    for banda in cargar_bandas(conn)? {
        marcas.push(json!({
            "tipo": "banda",
            "nombre": banda.nombre,
            "desde": banda.desde,
            "hasta": banda.hasta,
            "uso": banda.uso,
        }));
    }
    for (desde, hasta, nombre) in cargar_ocupantes(conn)? {
        marcas.push(json!({"tipo": "ocupante", "nombre": nombre, "desde": desde, "hasta": hasta}));
    }
    let abiertas = abiertas(conn)?;
    let mut stmt = conn.prepare(
        "SELECT id, nombre, hz, modo, ancho_hz FROM aire_frecuencias WHERE estado = 'activa' ORDER BY hz",
    )?;
    let filas = stmt.query_map([], |f| {
        Ok((f.get::<_, i64>(0)?, f.get::<_, String>(1)?, f.get::<_, i64>(2)?, f.get::<_, String>(3)?, f.get::<_, i64>(4)?))
    })?;
    for fila in filas {
        let (id, nombre, hz, modo, ancho) = fila?;
        let sentido = if abiertas.iter().any(|s| s.frecuencia_id == id && s.sentido == "emision") {
            "emision"
        } else if abiertas.iter().any(|s| s.frecuencia_id == id && s.sentido == "recepcion") {
            "recepcion"
        } else {
            ""
        };
        marcas.push(json!({
            "tipo": "frecuencia",
            "nombre": nombre,
            "hz": hz,
            "modo": modo,
            "ancho": ancho,
            "sentido": sentido,
        }));
    }
    Ok(marcas)
}

fn orden_radio(conn: &Connection, resto: &str) -> Result<Value> {
    let (nombre, clase) = cortar(resto, clase_de);
    anotar_radio(conn, &nombre, clase.unwrap_or("vhf"))
}

fn orden_bluetooth(conn: &Connection, resto: &str) -> Result<Value> {
    let (nombre, perfil) = cortar(resto, perfil_de);
    anotar_bluetooth(conn, &nombre, perfil.unwrap_or("le"))
}

fn orden_banda(conn: &Connection, resto: &str) -> Result<Value> {
    let mut tokens: Vec<&str> = resto.split_whitespace().collect();
    if tokens.len() < 3 {
        return Err(Error(
            "La banda necesita nombre, desde y hasta. El uso puede ser escucha, emision o ambas.".into(),
        ));
    }
    let mut potencia = 0i64;
    if tokens.len() >= 5 && uso_de(tokens[tokens.len() - 2]).is_some() {
        if let Ok(p) = tokens[tokens.len() - 1].parse::<i64>() {
            potencia = p;
            tokens.pop();
        }
    }
    let uso = if let Some(u) = uso_de(tokens[tokens.len() - 1]) {
        tokens.pop();
        u
    } else {
        "escucha"
    };
    if tokens.len() < 3 {
        return Err(Error("La banda necesita nombre, desde y hasta.".into()));
    }
    let hasta = tokens.pop().unwrap_or("");
    let desde = tokens.pop().unwrap_or("");
    anotar_banda(conn, &tokens.join(" "), desde, hasta, uso, potencia)
}

fn orden_frecuencia(conn: &Connection, resto: &str) -> Result<Value> {
    let mut tokens: Vec<&str> = resto.split_whitespace().collect();
    if tokens.len() < 2 {
        return Err(Error("La frecuencia necesita nombre y MHz. El modo puede ser AM, FM, SSB, CW o digital.".into()));
    }
    let modo = if tokens.len() >= 3 {
        if let Some(m) = modo_de(tokens[tokens.len() - 1]) {
            tokens.pop();
            m
        } else {
            "FM"
        }
    } else {
        "FM"
    };
    let hz = tokens.pop().unwrap_or("");
    anotar_frecuencia(conn, &tokens.join(" "), hz, modo, None)
}

fn orden_mover(conn: &Connection, resto: &str) -> Result<Value> {
    let mut tokens: Vec<&str> = resto.split_whitespace().collect();
    if tokens.len() < 2 {
        return Err(Error("Hace falta el nombre y la frecuencia nueva.".into()));
    }
    let hz = tokens.pop().unwrap_or("");
    mover(conn, &tokens.join(" "), hz)
}

fn orden_sesion(conn: &Connection, resto: &str, sentido: &str) -> Result<Value> {
    let mut tokens: Vec<&str> = resto.split_whitespace().collect();
    let mut convivir = "";
    if sentido == "emision" && tokens.len() >= 3 && es_convivir(tokens[tokens.len() - 1]) {
        convivir = tokens.pop().unwrap_or("");
    }
    if tokens.len() < 2 {
        return Err(Error("Hace falta la radio y la frecuencia.".into()));
    }
    let frec = tokens.pop().unwrap_or("");
    sesion(conn, &tokens.join(" "), frec, sentido, convivir)
}

fn cortar(resto: &str, conocer: fn(&str) -> Option<&'static str>) -> (String, Option<&'static str>) {
    let mut partes: Vec<&str> = resto.split_whitespace().collect();
    if partes.len() >= 2 {
        if let Some(conocido) = conocer(partes[partes.len() - 1]) {
            partes.pop();
            return (partes.join(" "), Some(conocido));
        }
    }
    (resto.trim().to_string(), None)
}

fn seguiria(conn: &Connection, id: i64, desde: i64, hasta: i64, uso: &str) -> Result<()> {
    let originales = cargar_bandas(conn)?;
    let mut nuevas = originales.clone();
    for banda in &mut nuevas {
        if banda.id == id {
            banda.desde = desde;
            banda.hasta = hasta;
            banda.uso = uso.to_string();
        }
    }
    for sesion in abiertas(conn)? {
        if sesion.sentido != "emision" {
            continue;
        }
        let cubria = originales.iter().any(|b| b.id == id && sesion.desde <= b.hasta && b.desde <= sesion.hasta);
        if cubria && !matches!(derecho(&nuevas, (sesion.desde + sesion.hasta) / 2), Derecho::Libre(_)) {
            return Err(Error(format!("La emisión abierta en {} quedaría fuera de banda.", sesion.frecuencia)));
        }
    }
    Ok(())
}

fn insertar_sesion(conn: &Connection, radio_id: i64, frecuencia_id: i64, sentido: &str, nota: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO aire_sesiones (radio_id, frecuencia_id, sentido, nota, abierta_en) VALUES (?1, ?2, ?3, ?4, ?5)",
        (radio_id, frecuencia_id, sentido, nota, ahora_ms()),
    )?;
    Ok(())
}

fn con_transaccion<T>(conn: &Connection, cuerpo: impl FnOnce(&Connection) -> Result<T>) -> Result<T> {
    conn.execute_batch("BEGIN")?;
    match cuerpo(conn) {
        Ok(valor) => {
            conn.execute_batch("COMMIT")?;
            Ok(valor)
        }
        Err(error) => {
            let _ = conn.execute_batch("ROLLBACK");
            Err(error)
        }
    }
}

fn radio_por(conn: &Connection, nombre: &str) -> Result<i64> {
    buscar(conn, "aire_radios", nombre, "")?.ok_or_else(|| Error(format!("No está la radio {nombre}.")))
}

fn enlace_por(conn: &Connection, nombre: &str) -> Result<Enlace> {
    conn.query_row(
        "SELECT id, nombre, perfil, estado FROM aire_enlaces WHERE nombre = ?1 COLLATE NOCASE ORDER BY id DESC LIMIT 1",
        [nombre.trim()],
        |f| {
            Ok(Enlace {
                id: f.get(0)?,
                nombre: f.get(1)?,
                perfil: f.get(2)?,
                estado: f.get(3)?,
            })
        },
    )
    .optional()?
    .ok_or_else(|| Error(format!("No está el bluetooth {nombre}.")))
}

fn frecuencia_por(conn: &Connection, nombre: &str) -> Result<Frecuencia> {
    conn.query_row(
        "SELECT id, nombre, hz, ancho_hz FROM aire_frecuencias WHERE nombre = ?1 COLLATE NOCASE AND estado = 'activa' ORDER BY id DESC LIMIT 1",
        [nombre.trim()],
        |f| {
            Ok(Frecuencia {
                id: f.get(0)?,
                nombre: f.get(1)?,
                hz: f.get(2)?,
                ancho: f.get(3)?,
            })
        },
    )
    .optional()?
    .ok_or_else(|| Error(format!("No está la frecuencia {nombre}.")))
}

fn radio_ocupada(conn: &Connection, radio_id: i64) -> Result<bool> {
    let n: i64 = conn.query_row(
        "SELECT COUNT(*) FROM aire_sesiones WHERE radio_id = ?1 AND estado = 'abierta'",
        [radio_id],
        |f| f.get(0),
    )?;
    Ok(n > 0)
}

fn frecuencia_ocupada(conn: &Connection, frecuencia_id: i64) -> Result<bool> {
    let n: i64 = conn.query_row(
        "SELECT COUNT(*) FROM aire_sesiones WHERE frecuencia_id = ?1 AND estado = 'abierta'",
        [frecuencia_id],
        |f| f.get(0),
    )?;
    Ok(n > 0)
}

fn emision_abierta(conn: &Connection) -> Result<Option<Abierta>> {
    Ok(abiertas(conn)?.into_iter().find(|s| s.sentido == "emision"))
}

fn abiertas(conn: &Connection) -> Result<Vec<Abierta>> {
    let mut stmt = conn.prepare(
        "SELECT r.nombre, f.id, f.nombre, f.hz, f.ancho_hz, s.sentido
         FROM aire_sesiones s
         JOIN aire_radios r ON r.id = s.radio_id
         JOIN aire_frecuencias f ON f.id = s.frecuencia_id
         WHERE s.estado = 'abierta'
         ORDER BY s.id",
    )?;
    let filas = stmt.query_map([], |f| {
        let hz: i64 = f.get(3)?;
        let ancho: i64 = f.get(4)?;
        let (desde, hasta) = paso(hz, ancho);
        Ok(Abierta {
            radio: f.get(0)?,
            frecuencia_id: f.get(1)?,
            frecuencia: f.get(2)?,
            desde,
            hasta,
            sentido: f.get(5)?,
        })
    })?;
    let mut out = Vec::new();
    for fila in filas {
        out.push(fila?);
    }
    Ok(out)
}

fn cargar_bandas(conn: &Connection) -> Result<Vec<Banda>> {
    let mut stmt = conn.prepare(
        "SELECT id, nombre, hz_desde, hz_hasta, uso, potencia_max_mw FROM aire_bandas ORDER BY hz_desde",
    )?;
    let filas = stmt.query_map([], |f| {
        Ok(Banda {
            id: f.get(0)?,
            nombre: f.get(1)?,
            desde: f.get(2)?,
            hasta: f.get(3)?,
            uso: f.get(4)?,
            potencia: f.get(5)?,
        })
    })?;
    let mut out = Vec::new();
    for fila in filas {
        out.push(fila?);
    }
    Ok(out)
}

fn cargar_enlaces(conn: &Connection) -> Result<Vec<Enlace>> {
    let mut stmt = conn.prepare("SELECT id, nombre, perfil, estado FROM aire_enlaces ORDER BY id")?;
    let filas = stmt.query_map([], |f| {
        Ok(Enlace {
            id: f.get(0)?,
            nombre: f.get(1)?,
            perfil: f.get(2)?,
            estado: f.get(3)?,
        })
    })?;
    let mut out = Vec::new();
    for fila in filas {
        out.push(fila?);
    }
    Ok(out)
}

fn cargar_ocupantes(conn: &Connection) -> Result<Vec<(i64, i64, String)>> {
    let mut stmt = conn.prepare("SELECT hz_desde, hz_hasta, nombre FROM aire_ocupantes ORDER BY hz_desde")?;
    let filas = stmt.query_map([], |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?)))?;
    let mut out = Vec::new();
    for fila in filas {
        out.push(fila?);
    }
    Ok(out)
}

fn buscar(conn: &Connection, tabla: &str, nombre: &str, extra: &str) -> Result<Option<i64>> {
    if !matches!(tabla, "aire_radios" | "aire_enlaces" | "aire_bandas" | "aire_frecuencias" | "aire_ocupantes") {
        return Err(Error("Tabla de aire desconocida.".into()));
    }
    let sql = format!("SELECT id FROM {tabla} WHERE nombre = ?1 COLLATE NOCASE {extra} ORDER BY id DESC LIMIT 1");
    Ok(conn.query_row(&sql, [nombre.trim()], |f| f.get(0)).optional()?)
}

fn textos(conn: &Connection, sql: &str) -> Result<Vec<String>> {
    let mut stmt = conn.prepare(sql)?;
    let filas = stmt.query_map([], |f| f.get(0))?;
    let mut out = Vec::new();
    for fila in filas {
        out.push(fila?);
    }
    Ok(out)
}

fn derecho(bandas: &[Banda], hz: i64) -> Derecho {
    let cubren: Vec<&Banda> = bandas.iter().filter(|b| hz >= b.desde && hz <= b.hasta).collect();
    if cubren.is_empty() {
        return Derecho::Fuera;
    }
    let emiten: Vec<&&Banda> = cubren.iter().filter(|b| b.uso == "emision" || b.uso == "ambas").collect();
    if emiten.is_empty() {
        return Derecho::SoloEscucha;
    }
    let tope = emiten.iter().filter_map(|b| (b.potencia > 0).then_some(b.potencia)).min().unwrap_or(0);
    Derecho::Libre(tope)
}

fn paso(hz: i64, ancho: i64) -> (i64, i64) {
    let medio = ancho.max(1) / 2;
    (hz.saturating_sub(medio), hz.saturating_add(medio))
}

fn solapa(a0: i64, a1: i64, b0: i64, b1: i64) -> bool {
    a0 <= b1 && b0 <= a1
}

fn rango_wifi(canal: i64) -> (i64, i64) {
    let centro_mhz = if canal == 14 { 2484 } else { 2412 + (canal - 1) * 5 };
    let centro = centro_mhz * 1_000_000;
    let medio = 10 * 1_000_000;
    (centro - medio, centro + medio)
}

fn hercios(texto: &str) -> Result<i64> {
    let crudo = texto.trim().to_lowercase().replace(',', ".");
    let crudo = crudo.replace(' ', "");
    if crudo.is_empty() {
        return Err(Error("Falta la frecuencia.".into()));
    }
    let (numero, unidad) = if let Some(n) = crudo.strip_suffix("mhz") {
        (n, "mhz")
    } else if let Some(n) = crudo.strip_suffix("khz") {
        (n, "khz")
    } else if let Some(n) = crudo.strip_suffix("hz") {
        (n, "hz")
    } else {
        (crudo.as_str(), "")
    };
    let n: f64 = numero.parse().map_err(|_| Error(format!("No entiendo la frecuencia {texto}.")))?;
    if !n.is_finite() || n <= 0.0 {
        return Err(Error("La frecuencia tiene que ser mayor que cero.".into()));
    }
    let hz = match unidad {
        "mhz" => n * 1_000_000.0,
        "khz" => n * 1_000.0,
        "hz" => n,
        _ if numero.contains('.') || n < 1_000_000.0 => n * 1_000_000.0,
        _ => n,
    };
    let redondo = hz.round();
    if redondo < 1.0 || redondo > 300_000_000_000.0 {
        return Err(Error("Esa frecuencia queda fuera de 0 a 300 GHz.".into()));
    }
    Ok(redondo as i64)
}

fn mhz(hz: i64) -> String {
    if hz >= 1_000_000_000 {
        unidad(hz, 1_000_000_000, "GHz")
    } else if hz >= 1_000_000 {
        unidad(hz, 1_000_000, "MHz")
    } else if hz >= 1_000 {
        unidad(hz, 1_000, "kHz")
    } else {
        format!("{hz} Hz")
    }
}

fn unidad(hz: i64, escala: i64, sufijo: &str) -> String {
    let ent = hz / escala;
    let frac = hz % escala;
    if frac == 0 {
        return format!("{ent} {sufijo}");
    }
    let ancho = escala.to_string().len() - 1;
    let mut frac = format!("{frac:0ancho$}");
    while frac.ends_with('0') {
        frac.pop();
    }
    format!("{ent}.{frac} {sufijo}")
}

fn exigir(valor: &str, falta: &str) -> Result<String> {
    let valor = valor.trim();
    if valor.is_empty() {
        return Err(Error(falta.into()));
    }
    if valor.chars().count() > 80 {
        return Err(Error("El nombre es demasiado largo.".into()));
    }
    Ok(valor.to_string())
}

fn clase_o(texto: &str) -> Result<&str> {
    if texto.trim().is_empty() {
        return Ok("vhf");
    }
    clase_de(texto).ok_or_else(|| Error("La clase es hf, vhf, uhf, ism o sdr.".into()))
}

fn perfil_o(texto: &str) -> Result<&str> {
    if texto.trim().is_empty() {
        return Ok("le");
    }
    perfil_de(texto).ok_or_else(|| Error("El perfil es audio, hid, serial o le.".into()))
}

fn modo_o(texto: &str) -> Result<&str> {
    if texto.trim().is_empty() {
        return Ok("FM");
    }
    modo_de(texto).ok_or_else(|| Error("El modo es AM, FM, SSB, CW o digital.".into()))
}

fn uso_o(texto: &str) -> Result<&str> {
    if texto.trim().is_empty() {
        return Ok("escucha");
    }
    uso_de(texto).ok_or_else(|| Error("El uso es escucha, emision o ambas.".into()))
}

fn clase_de(token: &str) -> Option<&'static str> {
    match token.trim().to_lowercase().as_str() {
        "hf" => Some("hf"),
        "vhf" => Some("vhf"),
        "uhf" => Some("uhf"),
        "ism" => Some("ism"),
        "sdr" => Some("sdr"),
        _ => None,
    }
}

fn perfil_de(token: &str) -> Option<&'static str> {
    match token.trim().to_lowercase().as_str() {
        "audio" => Some("audio"),
        "hid" => Some("hid"),
        "serial" => Some("serial"),
        "le" => Some("le"),
        _ => None,
    }
}

fn modo_de(token: &str) -> Option<&'static str> {
    match token.trim().to_lowercase().as_str() {
        "am" => Some("AM"),
        "fm" => Some("FM"),
        "ssb" => Some("SSB"),
        "cw" => Some("CW"),
        "digital" => Some("digital"),
        _ => None,
    }
}

fn uso_de(token: &str) -> Option<&'static str> {
    match token.trim().to_lowercase().as_str() {
        "escucha" | "rx" => Some("escucha"),
        "emision" | "emisión" | "tx" => Some("emision"),
        "ambas" => Some("ambas"),
        _ => None,
    }
}

fn uso_dicho(uso: &str) -> &str {
    match uso {
        "emision" => "emisión",
        "ambas" => "escucha y emisión",
        _ => "escucha",
    }
}

fn es_convivir(texto: &str) -> bool {
    matches!(texto.trim().to_lowercase().as_str(), "callar" | "callar_bt")
}

fn es_perfil_que_cede(perfil: &str) -> bool {
    matches!(perfil, "audio" | "le" | "serial")
}

fn ancho_de(modo: &str, pedido: Option<i64>) -> Result<i64> {
    if let Some(n) = pedido {
        if !(1..=40_000_000).contains(&n) {
            return Err(Error("El ancho tiene que estar entre 1 Hz y 40 MHz.".into()));
        }
        return Ok(n);
    }
    Ok(match modo {
        "SSB" => 2_700,
        "CW" => 500,
        "AM" => 6_000,
        _ => 12_500,
    })
}

#[cfg(test)]
mod pruebas {
    use super::{derecho, hercios, solapa, Banda, Derecho, ISM_DESDE, ISM_HASTA};

    #[test]
    fn lee_la_frecuencia_en_megahercios_o_en_hercios() {
        assert_eq!(hercios("145.5").unwrap(), 145_500_000);
        assert_eq!(hercios("145.5mhz").unwrap(), 145_500_000);
        assert_eq!(hercios("433.92").unwrap(), 433_920_000);
        assert_eq!(hercios("7.1").unwrap(), 7_100_000);
        assert_eq!(hercios("145500000").unwrap(), 145_500_000);
        assert_eq!(hercios("2437").unwrap(), 2_437_000_000);
        assert!(hercios("0").is_err());
        assert!(hercios("no").is_err());
    }

    #[test]
    fn el_paso_solapa_el_2_4_y_la_banda_de_escucha_no_habilita() {
        assert!(solapa(2_437_000_000, 2_437_012_500, ISM_DESDE, ISM_HASTA));
        assert!(!solapa(145_000_000, 146_000_000, ISM_DESDE, ISM_HASTA));
        let bandas = vec![Banda {
            id: 1,
            nombre: "2m".into(),
            desde: 144_000_000,
            hasta: 148_000_000,
            uso: "escucha".into(),
            potencia: 0,
        }];
        assert!(matches!(derecho(&bandas, 145_500_000), Derecho::SoloEscucha));
        assert!(matches!(derecho(&bandas, 433_000_000), Derecho::Fuera));
        let mut emiten = bandas.clone();
        emiten[0].uso = "emision".into();
        emiten[0].potencia = 5_000;
        assert!(matches!(derecho(&emiten, 145_500_000), Derecho::Libre(5_000)));
    }
}
