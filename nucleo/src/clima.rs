//! Tiempo y clima. Open-Meteo, sin clave.
//! Dónde está el usuario: un lugar tipo «acá», si no la última percepción de la red, si no la zona.

use chrono::{DateTime, Datelike, Utc};
use rusqlite::{params, Connection};
use serde_json::{json, Value};

use crate::{ahora_ms, pedido, territorio, Error, Result};

#[derive(Debug, Clone, PartialEq)]
pub struct Sitio {
    pub nombre: String,
    pub region: String,
    pub pais: String,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub zona: String,
    pub fuente: String,
    pub altura: Option<f64>,
}

pub fn consulta_de(args: &Value) -> String {
    for clave in ["consulta", "texto", "lugar", "nombre", "titulo"] {
        let valor = pedido::texto(args, clave);
        if !valor.is_empty() {
            return valor.chars().take(120).collect();
        }
    }
    String::new()
}

pub fn percibir(conn: &Connection) -> Sitio {
    if let Some(sitio) = lugar_aca(conn) {
        return sitio;
    }
    if let Some(sitio) = leer_percepcion(conn, 7 * 24 * 3_600_000) {
        return sitio;
    }
    sitio_de_zona(&crate::zona_de(conn))
}

pub fn mapa(conn: &Connection) -> Result<Value> {
    let aqui = percibir(conn);
    let puntos = puntos(conn)?;
    let mut lineas = vec![format!("Vos · {}", aqui.nombre)];
    for punto in &puntos {
        let mut linea = format!("{} · {}", punto.tipo, punto.nombre);
        if punto.lat.is_none() {
            linea.push_str(" · sin coordenadas");
        }
        lineas.push(linea);
    }
    Ok(json!({
        "aqui": sitio_json(&aqui),
        "reloj": reloj_de(&aqui, Utc::now()),
        "puntos": puntos.iter().map(punto_json).collect::<Vec<_>>(),
        "lineas": lineas,
    }))
}

pub fn consultar(conn: &Connection, consulta: &str, reloj_primero: bool) -> Result<Value> {
    let (mut sitio, otros, busqueda) = resolver(conn, consulta)?;
    let mut valor = match (sitio.lat, sitio.lon) {
        (Some(lat), Some(lon)) => match traer(&url_pronostico(lat, lon), 8, "No llegué al clima.") {
            Ok(bruto) => armar(&mut sitio, &bruto, reloj_primero, consulta),
            Err(error) => {
                let mut base = base_sin_parte(&sitio, reloj_primero, consulta);
                base["error"] = json!(error.0);
                let mut texto = base["texto"].as_str().unwrap_or("").to_string();
                texto.push_str("\nNo llegué al clima.");
                base["texto"] = json!(texto);
                base
            }
        },
        _ => {
            return Err(Error(format!(
                "Sé la zona {} y no tengo coordenadas. Decime la ciudad.",
                sitio.zona
            )));
        }
    };
    if !consulta.trim().is_empty() {
        let casa = percibir(conn);
        if let (Some(lat1), Some(lon1), Some(lat2), Some(lon2)) = (casa.lat, casa.lon, sitio.lat, sitio.lon) {
            let km = distancia_km(lat1, lon1, lat2, lon2);
            valor["distancia_km"] = json!((km * 10.0).round() / 10.0);
            valor["desde"] = json!(casa.nombre);
            let mut texto = valor["texto"].as_str().unwrap_or("").to_string();
            texto.push_str(&format!(
                "\nA {} km de {}, que es donde lo percibo.",
                formato(km, 0),
                casa.nombre
            ));
            valor["texto"] = json!(texto);
        }
    }
    if !otros.is_empty() {
        valor["otros"] = json!(otros.iter().map(sitio_json).collect::<Vec<_>>());
        if busqueda {
            let mut texto = valor["texto"].as_str().unwrap_or("").to_string();
            let lista = otros
                .iter()
                .map(|s| format!("{} · {} · {}", s.nombre, s.region, s.pais))
                .collect::<Vec<_>>()
                .join("; ");
            texto.push_str(&format!("\nTambién está: {lista}."));
            valor["texto"] = json!(texto);
        }
    }
    Ok(valor)
}

pub fn ubicar(conn: &Connection, nombre: &str, tipo: &str) -> Result<Value> {
    let nombre = nombre.trim();
    if nombre.is_empty() {
        return Err(Error("Falta el lugar.".into()));
    }
    let sitio = geocodificar(nombre)?
        .into_iter()
        .next()
        .ok_or_else(|| Error(format!("No encontré «{nombre}».")))?;
    let (Some(lat), Some(lon)) = (sitio.lat, sitio.lon) else {
        return Err(Error(format!("«{nombre}» no tiene coordenadas.")));
    };
    let tipo = if tipo.trim().is_empty() { "lugar" } else { tipo.trim() };
    let region = region_de(&sitio);
    let id = territorio::lugar(conn, &sitio.nombre, tipo, &region, Some(lat), Some(lon))?;
    Ok(json!({
        "id": id,
        "lugar": sitio.nombre,
        "tipo": tipo,
        "region": region,
        "lat": lat,
        "lon": lon,
        "zona": sitio.zona,
    }))
}

pub fn situar(conn: &Connection, id: i64) -> Result<Value> {
    if id <= 0 {
        return Err(Error("Falta el lugar.".into()));
    }
    let (nombre, region): (String, String) = conn
        .query_row(
            "SELECT nombre, region FROM lugares WHERE id = ?1",
            [id],
            |fila| Ok((fila.get(0)?, fila.get(1)?)),
        )
        .map_err(|_| Error("No está ese lugar.".into()))?;
    let consulta = if region.trim().is_empty() {
        nombre.clone()
    } else {
        format!("{nombre}, {region}")
    };
    let sitio = geocodificar(&consulta)
        .ok()
        .and_then(|lista| lista.into_iter().next())
        .or_else(|| geocodificar(&nombre).ok().and_then(|lista| lista.into_iter().next()))
        .ok_or_else(|| Error(format!("No encontré «{nombre}».")))?;
    let (Some(lat), Some(lon)) = (sitio.lat, sitio.lon) else {
        return Err(Error(format!("«{nombre}» no tiene coordenadas.")));
    };
    let region_nueva = if region.trim().is_empty() { region_de(&sitio) } else { region };
    conn.execute(
        "UPDATE lugares SET lat = ?1, lon = ?2, region = ?3 WHERE id = ?4",
        params![lat, lon, region_nueva, id],
    )?;
    Ok(json!({
        "id": id,
        "lugar": nombre,
        "region": region_nueva,
        "lat": lat,
        "lon": lon,
    }))
}

fn resolver(conn: &Connection, consulta: &str) -> Result<(Sitio, Vec<Sitio>, bool)> {
    let consulta = consulta.trim();
    if consulta.is_empty() {
        if let Some(sitio) = lugar_aca(conn) {
            return Ok((sitio, Vec::new(), false));
        }
        if let Some(sitio) = percibir_red(conn) {
            return Ok((sitio, Vec::new(), false));
        }
        return Ok((sitio_de_zona(&crate::zona_de(conn)), Vec::new(), false));
    }
    let mut lista = geocodificar(consulta)?;
    if lista.is_empty() {
        return Err(Error(format!("No encontré «{consulta}».")));
    }
    let sitio = lista.remove(0);
    lista.truncate(4);
    Ok((sitio, lista, true))
}

fn percibir_red(conn: &Connection) -> Option<Sitio> {
    if let Some(sitio) = leer_percepcion(conn, 6 * 3_600_000) {
        return Some(sitio);
    }
    let bruto = traer("https://ipwho.is/", 4, "red").ok()?;
    let sitio = sitio_de_ip(&bruto)?;
    let _ = guardar_percepcion(conn, &sitio);
    Some(sitio)
}

fn lugar_aca(conn: &Connection) -> Option<Sitio> {
    let mut stmt = conn
        .prepare(
            "SELECT nombre, tipo, region, lat, lon FROM lugares
             WHERE lat IS NOT NULL AND lon IS NOT NULL ORDER BY id DESC",
        )
        .ok()?;
    let filas = stmt
        .query_map([], |fila| {
            Ok((
                fila.get::<_, String>(0)?,
                fila.get::<_, String>(1)?,
                fila.get::<_, String>(2)?,
                fila.get::<_, f64>(3)?,
                fila.get::<_, f64>(4)?,
            ))
        })
        .ok()?;
    for fila in filas.flatten() {
        let (nombre, tipo, region, lat, lon) = fila;
        if es_aca(&tipo) {
            let (region, pais) = partir_region(&region);
            return Some(Sitio {
                nombre,
                region,
                pais,
                lat: Some(lat),
                lon: Some(lon),
                zona: crate::zona_de(conn),
                fuente: "aca".into(),
                altura: None,
            });
        }
    }
    None
}

fn leer_percepcion(conn: &Connection, max_edad_ms: i64) -> Option<Sitio> {
    let crudo: String = conn
        .query_row("SELECT valor FROM ajustes WHERE clave = 'percepcion'", [], |fila| fila.get(0))
        .ok()?;
    let valor: Value = serde_json::from_str(&crudo).ok()?;
    let cuando = valor.get("cuando_ms").and_then(Value::as_i64).unwrap_or(0);
    if ahora_ms().saturating_sub(cuando) > max_edad_ms {
        return None;
    }
    let lat = numero(valor.get("lat"))?;
    let lon = numero(valor.get("lon"))?;
    Some(Sitio {
        nombre: texto_json(&valor, "nombre"),
        region: texto_json(&valor, "region"),
        pais: pais_es(&texto_json(&valor, "pais")),
        lat: Some(lat),
        lon: Some(lon),
        zona: {
            let zona = texto_json(&valor, "zona");
            if zona.is_empty() { "UTC".into() } else { zona }
        },
        fuente: "red".into(),
        altura: numero(valor.get("altura")),
    })
}

fn guardar_percepcion(conn: &Connection, sitio: &Sitio) -> Result<()> {
    let valor = json!({
        "nombre": sitio.nombre,
        "region": sitio.region,
        "pais": sitio.pais,
        "lat": sitio.lat,
        "lon": sitio.lon,
        "zona": sitio.zona,
        "altura": sitio.altura,
        "cuando_ms": ahora_ms(),
    });
    conn.execute(
        "INSERT INTO ajustes (clave, valor) VALUES ('percepcion', ?1)
         ON CONFLICT(clave) DO UPDATE SET valor = excluded.valor",
        [valor.to_string()],
    )?;
    Ok(())
}

fn geocodificar(consulta: &str) -> Result<Vec<Sitio>> {
    let url = format!(
        "https://geocoding-api.open-meteo.com/v1/search?name={}&count=5&language=es&format=json",
        codificar(consulta.trim())
    );
    let bruto = traer(&url, 8, &format!("No encontré «{consulta}»."))?;
    Ok(sitios_de_geocodigo(&bruto))
}

fn url_pronostico(lat: f64, lon: f64) -> String {
    format!(
        "https://api.open-meteo.com/v1/forecast?latitude={lat:.5}&longitude={lon:.5}\
&current=temperature_2m,relative_humidity_2m,apparent_temperature,precipitation,rain,snowfall,weather_code,cloud_cover,pressure_msl,wind_speed_10m,wind_direction_10m,wind_gusts_10m,is_day\
&hourly=temperature_2m,apparent_temperature,precipitation_probability,precipitation,weather_code,wind_speed_10m,relative_humidity_2m,cloud_cover,uv_index\
&daily=weather_code,temperature_2m_max,temperature_2m_min,sunrise,sunset,precipitation_sum,precipitation_probability_max,uv_index_max,wind_speed_10m_max\
&timezone=auto&forecast_days=7&wind_speed_unit=kmh"
    )
}

fn traer(url: &str, segundos: u64, fallo: &str) -> Result<Value> {
    let agente = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(segundos))
        .build();
    match agente.get(url).call() {
        Ok(respuesta) => respuesta.into_json().map_err(|_| Error("La respuesta llegó ilegible.".into())),
        Err(_) => Err(Error(fallo.into())),
    }
}

pub(crate) fn armar(sitio: &mut Sitio, bruto: &Value, reloj_primero: bool, consulta: &str) -> Value {
    if let Some(zona) = bruto.get("timezone").and_then(Value::as_str) {
        if !zona.is_empty() {
            sitio.zona = zona.to_string();
        }
    }
    let offset = bruto.get("utc_offset_seconds").and_then(Value::as_i64).unwrap_or(0) as i32;
    let reloj = if let Some(marca) = bruto.pointer("/current/time").and_then(Value::as_str) {
        reloj_marcado(sitio, marca, offset)
    } else {
        reloj_de(sitio, Utc::now())
    };
    let ahora = ahora_de(bruto.get("current"));
    let hoy = hoy_de(bruto.get("daily"), 0);
    let horas = horas_de(bruto.get("hourly"), bruto.pointer("/current/time").and_then(Value::as_str).unwrap_or(""));
    let dias = (0..7).filter_map(|i| dia_de(bruto.get("daily"), i)).collect::<Vec<_>>();
    let mut valor = json!({
        "lugar": sitio.nombre,
        "region": sitio.region,
        "pais": sitio.pais,
        "lat": sitio.lat,
        "lon": sitio.lon,
        "zona": sitio.zona,
        "fuente": sitio.fuente,
        "altura": sitio.altura,
        "nota": nota_de(sitio, consulta),
        "consulta": consulta,
        "reloj": reloj,
        "ahora": ahora,
        "hoy": hoy,
        "horas": horas,
        "dias": dias,
    });
    valor["texto"] = json!(redactar(sitio, &valor, reloj_primero, consulta));
    valor
}

fn base_sin_parte(sitio: &Sitio, reloj_primero: bool, consulta: &str) -> Value {
    let reloj = reloj_de(sitio, Utc::now());
    let mut valor = json!({
        "lugar": sitio.nombre,
        "region": sitio.region,
        "pais": sitio.pais,
        "lat": sitio.lat,
        "lon": sitio.lon,
        "zona": sitio.zona,
        "fuente": sitio.fuente,
        "nota": nota_de(sitio, consulta),
        "consulta": consulta,
        "reloj": reloj,
    });
    valor["texto"] = json!(redactar(sitio, &valor, reloj_primero, consulta));
    valor
}

fn redactar(sitio: &Sitio, valor: &Value, reloj_primero: bool, consulta: &str) -> String {
    let reloj = valor.get("reloj").cloned().unwrap_or(json!({}));
    let hora = texto_json(&reloj, "hora");
    let titulo = texto_json(&reloj, "titulo");
    let offset = texto_json(&reloj, "offset");
    let mut donde = sitio.nombre.clone();
    if !sitio.pais.is_empty() {
        donde.push_str(", ");
        donde.push_str(&sitio.pais);
    }
    let mut lineas = Vec::new();
    if reloj_primero {
        lineas.push(format!("{hora}, {titulo}. {donde}. {} (UTC{offset}).", sitio.zona));
    } else {
        lineas.push(format!("{donde}. {} · {titulo}, {hora} (UTC{offset}).", sitio.zona));
    }
    lineas.push(nota_de(sitio, consulta));
    if let Some(altura) = sitio.altura {
        if altura > 0.0 {
            lineas.push(format!("Altura {} m.", formato(altura, 0)));
        }
    }
    if let Some(ahora) = valor.get("ahora") {
        lineas.push(String::new());
        lineas.push(linea_ahora(ahora));
    }
    if let Some(hoy) = valor.get("hoy").filter(|v| !v.is_null()) {
        lineas.push(linea_dia("Hoy", hoy));
    }
    if let Some(horas) = valor.get("horas").and_then(Value::as_array) {
        if !horas.is_empty() {
            lineas.push(String::new());
            lineas.push("Próximas horas:".into());
            for hora in horas {
                lineas.push(linea_hora(hora));
            }
        }
    }
    if let Some(dias) = valor.get("dias").and_then(Value::as_array) {
        if !dias.is_empty() {
            lineas.push(String::new());
            lineas.push("Siguientes días:".into());
            for dia in dias.iter().skip(1) {
                let titulo = texto_json(dia, "titulo");
                lineas.push(linea_dia(&titulo, dia));
            }
        }
    }
    lineas.join("\n")
}

fn linea_ahora(ahora: &Value) -> String {
    let mut partes = vec![format!(
        "Ahora: {} (sensación {}), {}.",
        grados(ahora, "temperatura"),
        grados(ahora, "aparente"),
        texto_json(ahora, "estado")
    )];
    if let Some(humedad) = entero(ahora.get("humedad")) {
        partes.push(format!("Humedad {humedad}%."));
    }
    if let Some(viento) = numero(ahora.get("viento")) {
        let rumbo = texto_json(ahora, "viento_texto");
        let mut frase = format!("Viento {} km/h", formato(viento, 0));
        if !rumbo.is_empty() {
            frase.push_str(" del ");
            frase.push_str(&rumbo);
        }
        if let Some(rafagas) = numero(ahora.get("rafagas")) {
            frase.push_str(&format!(", ráfagas {} km/h", formato(rafagas, 0)));
        }
        frase.push('.');
        partes.push(frase);
    }
    if let Some(nubes) = entero(ahora.get("nubes")) {
        partes.push(format!("Nubes {nubes}%."));
    }
    if let Some(presion) = numero(ahora.get("presion")) {
        partes.push(format!("Presión {} hPa.", formato(presion, 0)));
    }
    let lluvia = numero(ahora.get("lluvia")).unwrap_or(0.0);
    let nieve = numero(ahora.get("nieve")).unwrap_or(0.0);
    let prec = numero(ahora.get("precipitacion")).unwrap_or(0.0);
    if lluvia < 0.05 && nieve < 0.05 && prec < 0.05 {
        partes.push("Sin lluvia ni nieve en este momento.".into());
    } else {
        partes.push(format!(
            "Precipitación {} mm (lluvia {}, nieve {}).",
            formato(prec, 1),
            formato(lluvia, 1),
            formato(nieve, 1)
        ));
    }
    if ahora.get("dia").and_then(Value::as_bool) == Some(false) {
        partes.push("Es de noche.".into());
    } else if ahora.get("dia").and_then(Value::as_bool) == Some(true) {
        partes.push("Es de día.".into());
    }
    partes.join(" ")
}

fn linea_dia(titulo: &str, dia: &Value) -> String {
    let mut frase = format!(
        "{titulo}: {} / {}, {}.",
        grados(dia, "min"),
        grados(dia, "max"),
        texto_json(dia, "estado")
    );
    if let Some(lluvia) = numero(dia.get("lluvia")) {
        let prob = entero(dia.get("probabilidad")).unwrap_or(0);
        frase.push_str(&format!(" Lluvia {} mm ({prob}%).", formato(lluvia, 1)));
    }
    if let Some(viento) = numero(dia.get("viento")) {
        frase.push_str(&format!(" Viento {} km/h.", formato(viento, 0)));
    }
    if let Some(uv) = numero(dia.get("uv")) {
        frase.push_str(&format!(" UV {}.", formato(uv, 0)));
    }
    let amanece = texto_json(dia, "amanecer");
    let anochece = texto_json(dia, "anochecer");
    if !amanece.is_empty() && !anochece.is_empty() {
        frase.push_str(&format!(" Amanece {amanece}, anochece {anochece}."));
    }
    frase
}

fn linea_hora(hora: &Value) -> String {
    let mut frase = format!(
        "{} {} {}",
        texto_json(hora, "hora"),
        grados(hora, "temperatura"),
        texto_json(hora, "estado")
    );
    if let Some(prob) = entero(hora.get("probabilidad")) {
        frase.push_str(&format!(", lluvia {prob}%"));
    }
    if let Some(viento) = numero(hora.get("viento")) {
        frase.push_str(&format!(", viento {} km/h", formato(viento, 0)));
    }
    if let Some(uv) = numero(hora.get("uv")) {
        frase.push_str(&format!(", UV {}", formato(uv, 0)));
    }
    frase
}

fn ahora_de(actual: Option<&Value>) -> Value {
    let Some(actual) = actual else {
        return Value::Null;
    };
    let codigo = entero(actual.get("weather_code")).unwrap_or(-1);
    let direccion = numero(actual.get("wind_direction_10m"));
    json!({
        "temperatura": numero(actual.get("temperature_2m")),
        "aparente": numero(actual.get("apparent_temperature")),
        "humedad": entero(actual.get("relative_humidity_2m")),
        "precipitacion": numero(actual.get("precipitation")),
        "lluvia": numero(actual.get("rain")),
        "nieve": numero(actual.get("snowfall")),
        "codigo": codigo,
        "estado": estado_de(codigo),
        "nubes": entero(actual.get("cloud_cover")),
        "presion": numero(actual.get("pressure_msl")),
        "viento": numero(actual.get("wind_speed_10m")),
        "direccion": direccion,
        "viento_texto": direccion.map(rumbo).unwrap_or(""),
        "rafagas": numero(actual.get("wind_gusts_10m")),
        "dia": actual.get("is_day").and_then(|v| v.as_i64().or_else(|| v.as_f64().map(|n| n as i64))).map(|n| n == 1),
    })
}

fn hoy_de(diario: Option<&Value>, indice: usize) -> Value {
    dia_de(diario, indice).unwrap_or(Value::Null)
}

fn dia_de(diario: Option<&Value>, indice: usize) -> Option<Value> {
    let diario = diario?;
    let fecha = en_valor(diario, "time", indice)?;
    let codigo = entero(en_valor(diario, "weather_code", indice)).unwrap_or(-1);
    let fecha = fecha.as_str().unwrap_or("");
    Some(json!({
        "fecha": fecha,
        "titulo": titulo_fecha(fecha),
        "max": numero(en_valor(diario, "temperature_2m_max", indice)),
        "min": numero(en_valor(diario, "temperature_2m_min", indice)),
        "estado": estado_de(codigo),
        "codigo": codigo,
        "lluvia": numero(en_valor(diario, "precipitation_sum", indice)),
        "probabilidad": entero(en_valor(diario, "precipitation_probability_max", indice)),
        "uv": numero(en_valor(diario, "uv_index_max", indice)),
        "viento": numero(en_valor(diario, "wind_speed_10m_max", indice)),
        "amanecer": hora_corta(en_valor(diario, "sunrise", indice)),
        "anochecer": hora_corta(en_valor(diario, "sunset", indice)),
    }))
}

fn horas_de(horario: Option<&Value>, ahora: &str) -> Vec<Value> {
    let Some(horario) = horario else {
        return Vec::new();
    };
    let tiempos = horario.get("time").and_then(Value::as_array);
    let Some(tiempos) = tiempos else {
        return Vec::new();
    };
    let desde = tiempos
        .iter()
        .position(|t| t.as_str().unwrap_or("") >= ahora)
        .unwrap_or(0);
    let mut out = Vec::new();
    for indice in desde..tiempos.len().min(desde + 12) {
        let marca = tiempos[indice].as_str().unwrap_or("");
        let marca_json = Value::String(marca.to_string());
        let codigo = entero(en_valor(horario, "weather_code", indice)).unwrap_or(-1);
        out.push(json!({
            "hora": hora_corta(Some(&marca_json)),
            "temperatura": numero(en_valor(horario, "temperature_2m", indice)),
            "aparente": numero(en_valor(horario, "apparent_temperature", indice)),
            "estado": estado_de(codigo),
            "probabilidad": entero(en_valor(horario, "precipitation_probability", indice)),
            "lluvia": numero(en_valor(horario, "precipitation", indice)),
            "viento": numero(en_valor(horario, "wind_speed_10m", indice)),
            "humedad": entero(en_valor(horario, "relative_humidity_2m", indice)),
            "nubes": entero(en_valor(horario, "cloud_cover", indice)),
            "uv": numero(en_valor(horario, "uv_index", indice)),
        }));
    }
    out
}

fn en_valor<'a>(nodo: &'a Value, clave: &str, indice: usize) -> Option<&'a Value> {
    nodo.get(clave).and_then(Value::as_array).and_then(|lista| lista.get(indice))
}

fn hora_corta(valor: Option<&Value>) -> String {
    let Some(texto) = valor.and_then(Value::as_str) else {
        return String::new();
    };
    let hora = texto.split('T').nth(1).unwrap_or(texto);
    hora.chars().take(5).collect()
}

pub(crate) fn reloj_de(sitio: &Sitio, utc: DateTime<Utc>) -> Value {
    let segundos = offset_segundos(&sitio.zona, utc);
    let offset = chrono::FixedOffset::east_opt(segundos).unwrap_or_else(|| chrono::FixedOffset::east_opt(0).unwrap());
    let local = utc.with_timezone(&offset);
    reloj_marcado(
        sitio,
        &local.format("%Y-%m-%dT%H:%M").to_string(),
        segundos,
    )
}

fn reloj_marcado(sitio: &Sitio, marca: &str, offset_seg: i32) -> Value {
    let (fecha, hora) = marca.split_once('T').unwrap_or((marca, ""));
    let hora: String = hora.chars().take(5).collect();
    let signo = if offset_seg >= 0 { '+' } else { '-' };
    let abs = offset_seg.abs();
    json!({
        "fecha": fecha,
        "hora": hora,
        "titulo": titulo_fecha(fecha),
        "offset": format!("{signo}{:02}:{:02}", abs / 3600, (abs % 3600) / 60),
        "zona": sitio.zona,
    })
}

fn nota_de(sitio: &Sitio, consulta: &str) -> String {
    if !consulta.trim().is_empty() {
        return format!("Busqué «{}» y tomé {}.", consulta.trim(), sitio.nombre);
    }
    match sitio.fuente.as_str() {
        "aca" => "Lo tengo marcado como Acá.".into(),
        "red" => "Lo percibo por la red de este aparato.".into(),
        _ => format!("No hay un Acá marcado. Uso la zona {}.", sitio.zona),
    }
}

pub(crate) fn sitios_de_geocodigo(bruto: &Value) -> Vec<Sitio> {
    let Some(lista) = bruto.get("results").and_then(Value::as_array) else {
        return Vec::new();
    };
    lista.iter().filter_map(sitio_de_resultado).collect()
}

fn sitio_de_resultado(valor: &Value) -> Option<Sitio> {
    let lat = numero(valor.get("latitude"))?;
    let lon = numero(valor.get("longitude"))?;
    let mut nombre = texto_json(valor, "name");
    if nombre.is_empty() {
        nombre = "Lugar".into();
    }
    Some(Sitio {
        nombre,
        region: texto_json(valor, "admin1"),
        pais: texto_json(valor, "country"),
        lat: Some(lat),
        lon: Some(lon),
        zona: {
            let zona = texto_json(valor, "timezone");
            if zona.is_empty() { "UTC".into() } else { zona }
        },
        fuente: "busqueda".into(),
        altura: numero(valor.get("elevation")),
    })
}

fn sitio_de_ip(valor: &Value) -> Option<Sitio> {
    if valor.get("success").and_then(Value::as_bool) == Some(false) {
        return None;
    }
    let lat = numero(valor.get("latitude"))?;
    let lon = numero(valor.get("longitude"))?;
    if !lat.is_finite() || !lon.is_finite() || (lat.abs() < 0.01 && lon.abs() < 0.01) {
        return None;
    }
    let mut nombre = texto_json(valor, "city");
    if nombre.is_empty() {
        nombre = texto_json(valor, "region");
    }
    if nombre.is_empty() {
        nombre = "Acá".into();
    }
    let zona = valor
        .pointer("/timezone/id")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .unwrap_or("UTC");
    Some(Sitio {
        nombre,
        region: texto_json(valor, "region"),
        pais: pais_es(&texto_json(valor, "country")),
        lat: Some(lat),
        lon: Some(lon),
        zona: zona.to_string(),
        fuente: "red".into(),
        altura: None,
    })
}

struct Ciudad {
    zona: &'static str,
    nombre: &'static str,
    region: &'static str,
    pais: &'static str,
    lat: f64,
    lon: f64,
}

fn sitio_de_zona(zona: &str) -> Sitio {
    const TABLA: &[Ciudad] = &[
        Ciudad { zona: "Europe/Madrid", nombre: "Madrid", region: "Madrid", pais: "España", lat: 40.4168, lon: -3.7038 },
        Ciudad { zona: "Europe/Paris", nombre: "París", region: "Isla de Francia", pais: "Francia", lat: 48.8566, lon: 2.3522 },
        Ciudad { zona: "Europe/Berlin", nombre: "Berlín", region: "Berlín", pais: "Alemania", lat: 52.52, lon: 13.405 },
        Ciudad { zona: "Europe/Rome", nombre: "Roma", region: "Lacio", pais: "Italia", lat: 41.9028, lon: 12.4964 },
        Ciudad { zona: "Europe/London", nombre: "Londres", region: "Inglaterra", pais: "Reino Unido", lat: 51.5072, lon: -0.1276 },
        Ciudad { zona: "Europe/Lisbon", nombre: "Lisboa", region: "Lisboa", pais: "Portugal", lat: 38.7223, lon: -9.1393 },
        Ciudad { zona: "Atlantic/Canary", nombre: "Santa Cruz de Tenerife", region: "Canarias", pais: "España", lat: 28.4636, lon: -16.2518 },
        Ciudad { zona: "America/Argentina/Buenos_Aires", nombre: "Buenos Aires", region: "Buenos Aires", pais: "Argentina", lat: -34.6037, lon: -58.3816 },
        Ciudad { zona: "America/Buenos_Aires", nombre: "Buenos Aires", region: "Buenos Aires", pais: "Argentina", lat: -34.6037, lon: -58.3816 },
        Ciudad { zona: "America/Montevideo", nombre: "Montevideo", region: "Montevideo", pais: "Uruguay", lat: -34.9011, lon: -56.1645 },
        Ciudad { zona: "America/Santiago", nombre: "Santiago", region: "Santiago", pais: "Chile", lat: -33.4489, lon: -70.6693 },
        Ciudad { zona: "America/Sao_Paulo", nombre: "São Paulo", region: "São Paulo", pais: "Brasil", lat: -23.5505, lon: -46.6333 },
        Ciudad { zona: "America/Mexico_City", nombre: "Ciudad de México", region: "Ciudad de México", pais: "México", lat: 19.4326, lon: -99.1332 },
        Ciudad { zona: "America/Bogota", nombre: "Bogotá", region: "Bogotá", pais: "Colombia", lat: 4.711, lon: -74.0721 },
        Ciudad { zona: "America/Lima", nombre: "Lima", region: "Lima", pais: "Perú", lat: -12.0464, lon: -77.0428 },
        Ciudad { zona: "America/New_York", nombre: "Nueva York", region: "Nueva York", pais: "Estados Unidos", lat: 40.7128, lon: -74.006 },
        Ciudad { zona: "America/Chicago", nombre: "Chicago", region: "Illinois", pais: "Estados Unidos", lat: 41.8781, lon: -87.6298 },
        Ciudad { zona: "America/Los_Angeles", nombre: "Los Ángeles", region: "California", pais: "Estados Unidos", lat: 34.0522, lon: -118.2437 },
    ];
    if let Some(ciudad) = TABLA.iter().find(|c| c.zona == zona) {
        return Sitio {
            nombre: ciudad.nombre.into(),
            region: ciudad.region.into(),
            pais: ciudad.pais.into(),
            lat: Some(ciudad.lat),
            lon: Some(ciudad.lon),
            zona: ciudad.zona.into(),
            fuente: "zona".into(),
            altura: None,
        };
    }
    let nombre = zona.rsplit('/').next().unwrap_or(zona).replace('_', " ");
    Sitio {
        nombre,
        region: String::new(),
        pais: String::new(),
        lat: None,
        lon: None,
        zona: zona.to_string(),
        fuente: "zona".into(),
        altura: None,
    }
}

struct Punto {
    id: i64,
    nombre: String,
    tipo: String,
    region: String,
    lat: Option<f64>,
    lon: Option<f64>,
}

fn puntos(conn: &Connection) -> Result<Vec<Punto>> {
    let mut stmt = conn.prepare(
        "SELECT id, nombre, tipo, region, lat, lon FROM lugares ORDER BY id",
    )?;
    let filas = stmt.query_map([], |fila| {
        Ok(Punto {
            id: fila.get(0)?,
            nombre: fila.get(1)?,
            tipo: fila.get(2)?,
            region: fila.get(3)?,
            lat: fila.get(4)?,
            lon: fila.get(5)?,
        })
    })?;
    let mut out = Vec::new();
    for fila in filas {
        out.push(fila?);
    }
    Ok(out)
}

fn punto_json(punto: &Punto) -> Value {
    json!({
        "id": punto.id,
        "nombre": punto.nombre,
        "tipo": punto.tipo,
        "region": punto.region,
        "lat": punto.lat,
        "lon": punto.lon,
    })
}

fn sitio_json(sitio: &Sitio) -> Value {
    json!({
        "nombre": sitio.nombre,
        "region": sitio.region,
        "pais": sitio.pais,
        "lat": sitio.lat,
        "lon": sitio.lon,
        "zona": sitio.zona,
        "fuente": sitio.fuente,
        "altura": sitio.altura,
        "nota": nota_de(sitio, ""),
    })
}

fn region_de(sitio: &Sitio) -> String {
    match (sitio.region.is_empty(), sitio.pais.is_empty()) {
        (true, true) => String::new(),
        (false, true) => sitio.region.clone(),
        (true, false) => sitio.pais.clone(),
        (false, false) => format!("{}, {}", sitio.region, sitio.pais),
    }
}

fn partir_region(region: &str) -> (String, String) {
    if let Some((a, b)) = region.split_once(',') {
        (a.trim().to_string(), b.trim().to_string())
    } else {
        (region.trim().to_string(), String::new())
    }
}

fn pais_es(pais: &str) -> String {
    match pais {
        "Spain" => "España",
        "Argentina" => "Argentina",
        "France" => "Francia",
        "Germany" => "Alemania",
        "Italy" => "Italia",
        "Portugal" => "Portugal",
        "United Kingdom" => "Reino Unido",
        "United States" => "Estados Unidos",
        "Brazil" => "Brasil",
        "Mexico" => "México",
        "Chile" => "Chile",
        "Uruguay" => "Uruguay",
        "Colombia" => "Colombia",
        "Peru" => "Perú",
        otro => otro,
    }
    .to_string()
}

fn es_aca(tipo: &str) -> bool {
    matches!(plano(tipo).as_str(), "aca" | "aqui" | "yo" | "vos")
}

fn plano(texto: &str) -> String {
    texto
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' => 'a',
            'é' | 'è' | 'ë' => 'e',
            'í' | 'ì' | 'ï' => 'i',
            'ó' | 'ò' | 'ö' => 'o',
            'ú' | 'ù' | 'ü' => 'u',
            'ñ' => 'n',
            otro => otro.to_ascii_lowercase(),
        })
        .collect()
}

pub(crate) fn offset_segundos(zona: &str, utc: DateTime<Utc>) -> i32 {
    let zona = zona.trim();
    if let Some(horas) = zona.strip_prefix("UTC+").or_else(|| zona.strip_prefix('+')) {
        if let Ok(horas) = horas.parse::<i32>() {
            return horas * 3600;
        }
    }
    if let Some(horas) = zona.strip_prefix("UTC-").or_else(|| zona.strip_prefix('-')) {
        if let Ok(horas) = horas.parse::<i32>() {
            return -horas * 3600;
        }
    }
    match zona {
        "UTC" | "Z" | "Etc/UTC" => 0,
        "Europe/London" | "Europe/Lisbon" | "Atlantic/Canary" | "Europe/Dublin" => {
            if horario_europeo(utc) { 3600 } else { 0 }
        }
        "Europe/Madrid" | "Europe/Paris" | "Europe/Berlin" | "Europe/Rome" | "Europe/Amsterdam"
        | "Europe/Brussels" | "Europe/Zurich" | "Europe/Vienna" | "Europe/Prague" | "Europe/Warsaw"
        | "Europe/Stockholm" | "Europe/Oslo" | "Europe/Copenhagen" | "Europe/Budapest"
        | "Europe/Belgrade" | "Europe/Ljubljana" | "Europe/Zagreb" | "Europe/Andorra"
        | "Europe/Monaco" | "Europe/Malta" | "Europe/Gibraltar" | "Africa/Ceuta" => {
            if horario_europeo(utc) { 2 * 3600 } else { 3600 }
        }
        "America/Argentina/Buenos_Aires" | "America/Buenos_Aires" | "America/Argentina/Cordoba"
        | "America/Argentina/Mendoza" | "America/Montevideo" | "America/Sao_Paulo" => -3 * 3600,
        "America/Santiago" => {
            if horario_chile(utc) { -3 * 3600 } else { -4 * 3600 }
        }
        "America/New_York" => if horario_eeuu(utc) { -4 * 3600 } else { -5 * 3600 },
        "America/Chicago" => if horario_eeuu(utc) { -5 * 3600 } else { -6 * 3600 },
        "America/Denver" => if horario_eeuu(utc) { -6 * 3600 } else { -7 * 3600 },
        "America/Los_Angeles" => if horario_eeuu(utc) { -7 * 3600 } else { -8 * 3600 },
        "America/Mexico_City" => -6 * 3600,
        "America/Bogota" | "America/Lima" => -5 * 3600,
        _ => 0,
    }
}

fn horario_europeo(utc: DateTime<Utc>) -> bool {
    let inicio = ultimo_domingo(utc.year(), 3).and_hms_opt(1, 0, 0).unwrap().and_utc();
    let fin = ultimo_domingo(utc.year(), 10).and_hms_opt(1, 0, 0).unwrap().and_utc();
    utc >= inicio && utc < fin
}

fn horario_chile(utc: DateTime<Utc>) -> bool {
    let mes = utc.month();
    mes >= 9 || mes <= 3
}

fn horario_eeuu(utc: DateTime<Utc>) -> bool {
    let inicio = enesimo_domingo(utc.year(), 3, 2).and_hms_opt(7, 0, 0).unwrap().and_utc();
    let fin = enesimo_domingo(utc.year(), 11, 1).and_hms_opt(6, 0, 0).unwrap().and_utc();
    utc >= inicio && utc < fin
}

fn ultimo_domingo(anio: i32, mes: u32) -> chrono::NaiveDate {
    let mut dia = chrono::NaiveDate::from_ymd_opt(anio, mes, 31).unwrap();
    while dia.weekday() != chrono::Weekday::Sun {
        dia = dia.pred_opt().unwrap();
    }
    dia
}

fn enesimo_domingo(anio: i32, mes: u32, n: u32) -> chrono::NaiveDate {
    let mut dia = chrono::NaiveDate::from_ymd_opt(anio, mes, 1).unwrap();
    let mut vistos = 0;
    loop {
        if dia.weekday() == chrono::Weekday::Sun {
            vistos += 1;
            if vistos == n {
                return dia;
            }
        }
        dia = dia.succ_opt().unwrap();
    }
}

fn titulo_fecha(fecha: &str) -> String {
    let Some(dia) = chrono::NaiveDate::parse_from_str(fecha, "%Y-%m-%d").ok() else {
        return fecha.to_string();
    };
    let dias = ["lunes", "martes", "miércoles", "jueves", "viernes", "sábado", "domingo"];
    let meses = [
        "enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre",
        "octubre", "noviembre", "diciembre",
    ];
    format!(
        "{} {} de {}",
        dias[dia.weekday().num_days_from_monday() as usize],
        dia.day(),
        meses[dia.month0() as usize]
    )
}

fn estado_de(codigo: i64) -> &'static str {
    match codigo {
        0 => "despejado",
        1 => "mayormente despejado",
        2 => "parcialmente nublado",
        3 => "cubierto",
        45 => "niebla",
        48 => "niebla con escarcha",
        51 => "llovizna débil",
        53 => "llovizna",
        55 => "llovizna fuerte",
        56 => "llovizna helada",
        57 => "llovizna helada fuerte",
        61 => "lluvia débil",
        63 => "lluvia",
        65 => "lluvia fuerte",
        66 => "lluvia helada",
        67 => "lluvia helada fuerte",
        71 => "nieve débil",
        73 => "nieve",
        75 => "nieve fuerte",
        77 => "granos de nieve",
        80 => "chaparrones",
        81 => "chaparrones fuertes",
        82 => "chaparrones violentos",
        85 => "nevadas",
        86 => "nevadas fuertes",
        95 => "tormenta",
        96 => "tormenta con granizo",
        99 => "tormenta con granizo fuerte",
        _ => "sin dato de cielo",
    }
}

fn rumbo(grados: f64) -> &'static str {
    let nombres = ["norte", "noreste", "este", "sureste", "sur", "suroeste", "oeste", "noroeste"];
    let indice = ((grados + 22.5) / 45.0).floor() as i64;
    nombres[indice.rem_euclid(8) as usize]
}

fn numero(valor: Option<&Value>) -> Option<f64> {
    valor.and_then(|v| v.as_f64().or_else(|| v.as_i64().map(|n| n as f64))).filter(|n| n.is_finite())
}

fn entero(valor: Option<&Value>) -> Option<i64> {
    valor.and_then(|v| v.as_i64().or_else(|| v.as_f64().map(|n| n.round() as i64)))
}

fn texto_json(valor: &Value, clave: &str) -> String {
    valor.get(clave).and_then(Value::as_str).unwrap_or("").to_string()
}

fn grados(valor: &Value, clave: &str) -> String {
    match numero(valor.get(clave)) {
        Some(n) => format!("{}°", formato(n, 1)),
        None => "—".into(),
    }
}

fn formato(valor: f64, decimales: usize) -> String {
    format!("{:.*}", decimales, valor).replace('.', ",")
}

fn codificar(texto: &str) -> String {
    let mut out = String::new();
    for byte in texto.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(byte as char),
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

fn distancia_km(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let radio = 6371.0;
    let p1 = lat1.to_radians();
    let p2 = lat2.to_radians();
    let dp = (lat2 - lat1).to_radians();
    let dl = (lon2 - lon1).to_radians();
    let a = (dp / 2.0).sin().powi(2) + p1.cos() * p2.cos() * (dl / 2.0).sin().powi(2);
    radio * 2.0 * a.sqrt().asin()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn utc(anio: i32, mes: u32, dia: u32, hora: u32) -> DateTime<Utc> {
        chrono::NaiveDate::from_ymd_opt(anio, mes, dia)
            .unwrap()
            .and_hms_opt(hora, 32, 0)
            .unwrap()
            .and_utc()
    }

    #[test]
    fn madrid_en_invierno_es_utc_mas_uno() {
        let sitio = sitio_de_zona("Europe/Madrid");
        let reloj = reloj_de(&sitio, utc(2026, 11, 27, 18));
        assert_eq!(reloj["hora"], "19:32");
        assert_eq!(reloj["offset"], "+01:00");
        assert_eq!(reloj["titulo"], "viernes 27 de noviembre");
    }

    #[test]
    fn madrid_en_verano_es_utc_mas_dos() {
        let sitio = sitio_de_zona("Europe/Madrid");
        let reloj = reloj_de(&sitio, utc(2026, 7, 15, 10));
        assert_eq!(reloj["hora"], "12:32");
        assert_eq!(reloj["offset"], "+02:00");
    }

    #[test]
    fn un_aca_pisa_la_zona() {
        let conn = Connection::open_in_memory().unwrap();
        crate::organos::asegurar(&conn).unwrap();
        conn.execute(
            "CREATE TABLE IF NOT EXISTS ajustes (clave TEXT PRIMARY KEY, valor TEXT NOT NULL)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO ajustes (clave, valor) VALUES ('zona', 'America/Argentina/Buenos_Aires')",
            [],
        )
        .unwrap();
        territorio::lugar(&conn, "Casa", "Acá", "Chamberí, España", Some(40.43), Some(-3.70)).unwrap();
        let sitio = percibir(&conn);
        assert_eq!(sitio.nombre, "Casa");
        assert_eq!(sitio.fuente, "aca");
        assert_eq!(sitio.region, "Chamberí");
    }

    #[test]
    fn sin_aca_usa_la_zona() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute(
            "CREATE TABLE ajustes (clave TEXT PRIMARY KEY, valor TEXT NOT NULL)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO ajustes (clave, valor) VALUES ('zona', 'America/Argentina/Buenos_Aires')",
            [],
        )
        .unwrap();
        let sitio = percibir(&conn);
        assert_eq!(sitio.nombre, "Buenos Aires");
        assert!((sitio.lat.unwrap() + 34.6).abs() < 0.2);
        assert_eq!(sitio.fuente, "zona");
    }

    #[test]
    fn el_parte_trae_hora_viento_y_horas() {
        let bruto = json!({
            "timezone": "Europe/Madrid",
            "utc_offset_seconds": 3600,
            "current": {
                "time": "2026-11-27T19:32",
                "temperature_2m": 12.4,
                "apparent_temperature": 10.1,
                "relative_humidity_2m": 62,
                "precipitation": 0,
                "rain": 0,
                "snowfall": 0,
                "weather_code": 2,
                "cloud_cover": 35,
                "pressure_msl": 1018,
                "wind_speed_10m": 14,
                "wind_direction_10m": 320,
                "wind_gusts_10m": 22,
                "is_day": 0
            },
            "hourly": {
                "time": ["2026-11-27T19:00", "2026-11-27T20:00", "2026-11-27T21:00"],
                "temperature_2m": [12.0, 11.2, 10.4],
                "apparent_temperature": [10.0, 9.0, 8.5],
                "precipitation_probability": [0, 10, 20],
                "precipitation": [0, 0, 0.2],
                "weather_code": [2, 3, 61],
                "wind_speed_10m": [14, 12, 11],
                "relative_humidity_2m": [62, 70, 74],
                "cloud_cover": [35, 80, 90],
                "uv_index": [0, 0, 0]
            },
            "daily": {
                "time": ["2026-11-27", "2026-11-28"],
                "weather_code": [2, 61],
                "temperature_2m_max": [14.2, 13.0],
                "temperature_2m_min": [8.1, 7.4],
                "sunrise": ["2026-11-27T08:05", "2026-11-28T08:06"],
                "sunset": ["2026-11-27T17:48", "2026-11-28T17:47"],
                "precipitation_sum": [0.0, 1.2],
                "precipitation_probability_max": [10, 40],
                "uv_index_max": [2.1, 1.4],
                "wind_speed_10m_max": [18, 20]
            }
        });
        let mut sitio = sitio_de_zona("Europe/Madrid");
        let parte = armar(&mut sitio, &bruto, true, "");
        let texto = parte["texto"].as_str().unwrap();
        assert!(texto.starts_with("19:32"), "{texto}");
        assert!(texto.contains("12,4°"), "{texto}");
        assert!(texto.contains("noroeste"), "{texto}");
        assert!(texto.contains("1018 hPa"), "{texto}");
        assert!(texto.contains("Es de noche"), "{texto}");
        assert!(texto.contains("20:00"), "{texto}");
        assert!(!texto.contains("19:00"), "{texto}");
        assert!(texto.contains("Amanece 08:05"), "{texto}");
        assert!(texto.contains("sábado 28 de noviembre"), "{texto}");
        assert_eq!(parte["horas"].as_array().unwrap().len(), 2);
        let clima = armar(&mut sitio, &bruto, false, "retiro");
        assert!(clima["texto"].as_str().unwrap().contains("Busqué «retiro»"));
        assert!(clima["texto"].as_str().unwrap().starts_with("Madrid"));
    }

    #[test]
    fn la_busqueda_lista_los_otros() {
        let bruto = json!({
            "results": [
                {"name": "Madrid", "latitude": 40.4, "longitude": -3.7, "timezone": "Europe/Madrid", "admin1": "Madrid", "country": "España", "elevation": 655},
                {"name": "Madrid", "latitude": 40.0, "longitude": -4.0, "timezone": "Europe/Madrid", "admin1": "Toledo", "country": "España"}
            ]
        });
        let sitios = sitios_de_geocodigo(&bruto);
        assert_eq!(sitios.len(), 2);
        assert_eq!(sitios[0].nombre, "Madrid");
        assert_eq!(sitios[0].altura, Some(655.0));
        assert!((distancia_km(40.4168, -3.7038, 41.3874, 2.1686) - 505.0).abs() < 30.0);
        assert_eq!(estado_de(95), "tormenta");
        assert_eq!(rumbo(320.0), "noroeste");
    }
}
