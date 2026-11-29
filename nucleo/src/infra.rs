//! Índice de OpenInfraES. Guarda la ficha (organismo, licencia, fecha, hueco)
//! y deja la geometría en el clon. Una cifra sin fecha no entra.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use rusqlite::{params, Connection};
use serde_json::{json, Value};

use crate::{ahora_ms, pedido, Error, Result};

const CLON_DEFECTO: &str = "/home/lautaro/Descargas/OpenInfraES";
const EMSC: &str = "https://www.seismicportal.eu/fdsnws/event/1/query?format=json&limit=5&orderby=time";

struct Fila {
    id: String,
    titulo: String,
    grupo: String,
    objetos: Option<i64>,
    organismo: String,
    licencia: String,
    fecha_dato: String,
    fecha_descarga: String,
    fichero: String,
    hueco: String,
    alcance: String,
    url: String,
    publica: String,
}

pub fn asegurar(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS infra_capas (
           id TEXT PRIMARY KEY,
           titulo TEXT NOT NULL DEFAULT '',
           grupo TEXT NOT NULL DEFAULT '',
           objetos INTEGER,
           organismo TEXT NOT NULL DEFAULT '',
           licencia TEXT NOT NULL DEFAULT '',
           fecha_dato TEXT NOT NULL DEFAULT '',
           fecha_descarga TEXT NOT NULL DEFAULT '',
           fichero TEXT NOT NULL DEFAULT '',
           hueco TEXT NOT NULL DEFAULT '',
           alcance TEXT NOT NULL DEFAULT 'espana',
           url TEXT NOT NULL DEFAULT '',
           publica TEXT NOT NULL DEFAULT '',
           actualizado_en INTEGER NOT NULL DEFAULT 0
         );",
    )?;
    Ok(())
}

pub fn clon_pedido(args: &Value) -> PathBuf {
    let pedido = pedido::texto(args, "clon");
    if !pedido.is_empty() {
        return PathBuf::from(pedido);
    }
    if let Ok(valor) = std::env::var("DEPROCAST_INFRA") {
        let valor = valor.trim();
        if !valor.is_empty() {
            return PathBuf::from(valor);
        }
    }
    PathBuf::from(CLON_DEFECTO)
}

pub fn id_pedido(args: &Value) -> String {
    for clave in ["capa", "nombre", "texto"] {
        let valor = pedido::texto(args, clave);
        if !valor.is_empty() {
            return valor;
        }
    }
    String::new()
}

pub fn catalogo(conn: &Connection, clon: &Path) -> Result<Value> {
    asegurar(conn)?;
    let filas = leer_espana(clon)?;
    let generado = generado_de(clon)?;
    let ahora = ahora_ms();
    let tx = conn.unchecked_transaction()?;
    tx.execute("DELETE FROM infra_capas WHERE alcance = 'espana'", [])?;
    for fila in filas.iter().chain(fichas_mundo().iter()) {
        tx.execute(
            "INSERT INTO infra_capas (
               id, titulo, grupo, objetos, organismo, licencia, fecha_dato, fecha_descarga,
               fichero, hueco, alcance, url, publica, actualizado_en
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)
             ON CONFLICT(id) DO UPDATE SET
               titulo = excluded.titulo,
               grupo = excluded.grupo,
               objetos = excluded.objetos,
               organismo = excluded.organismo,
               licencia = excluded.licencia,
               fecha_dato = excluded.fecha_dato,
               fecha_descarga = excluded.fecha_descarga,
               fichero = excluded.fichero,
               hueco = excluded.hueco,
               alcance = excluded.alcance,
               url = excluded.url,
               publica = excluded.publica,
               actualizado_en = excluded.actualizado_en",
            params![
                fila.id,
                fila.titulo,
                fila.grupo,
                fila.objetos,
                fila.organismo,
                fila.licencia,
                fila.fecha_dato,
                fila.fecha_descarga,
                fila.fichero,
                fila.hueco,
                fila.alcance,
                fila.url,
                fila.publica,
                ahora,
            ],
        )?;
    }
    tx.commit()?;
    let capas = listar(conn)?;
    Ok(json!({
        "clon": clon.display().to_string(),
        "generado": generado,
        "n": capas.len(),
        "capas": capas,
    }))
}

pub fn capa(clon: &Path, id: &str) -> Result<Value> {
    let id = id.trim();
    if id.is_empty() {
        return Err(Error("Decime la capa.".into()));
    }
    if let Some(fila) = fichas_mundo().into_iter().find(|fila| fila.id == id) {
        return Ok(valor_de(&fila));
    }
    let filas = leer_espana(clon)?;
    filas
        .into_iter()
        .find(|fila| fila.id == id)
        .map(|fila| valor_de(&fila))
        .ok_or_else(|| Error(format!("No está la capa {id}.")))
}

pub fn mundo() -> Value {
    let capas: Vec<Value> = fichas_mundo().iter().map(valor_de).collect();
    json!({"n": capas.len(), "capas": capas})
}

pub fn muestra() -> Result<Value> {
    let bruto = traer(EMSC)?;
    muestra_de(&bruto)
}

pub fn muestra_de(bruto: &Value) -> Result<Value> {
    let features = bruto
        .get("features")
        .and_then(Value::as_array)
        .ok_or_else(|| Error("EMSC no trajo una colección. No invento sismos.".into()))?;
    let mut eventos = Vec::new();
    for feature in features.iter().take(5) {
        let Some(props) = feature.get("properties") else {
            continue;
        };
        let fecha = props.get("time").and_then(Value::as_str).unwrap_or("").trim().to_string();
        let Some(mag) = props.get("mag").and_then(Value::as_f64) else {
            continue;
        };
        if fecha.is_empty() {
            continue;
        }
        eventos.push(json!({
            "fecha": fecha,
            "region": props.get("flynn_region").and_then(Value::as_str).unwrap_or(""),
            "mag": mag,
            "lat": props.get("lat").and_then(Value::as_f64),
            "lon": props.get("lon").and_then(Value::as_f64),
        }));
    }
    eventos.sort_by(|a, b| {
        let fa = a.get("fecha").and_then(Value::as_str).unwrap_or("");
        let fb = b.get("fecha").and_then(Value::as_str).unwrap_or("");
        fb.cmp(fa)
    });
    let fecha = eventos
        .first()
        .and_then(|evento| evento.get("fecha"))
        .cloned()
        .unwrap_or(Value::Null);
    Ok(json!({
        "organismo": "EMSC-CSEM",
        "licencia": "CC BY 4.0",
        "url": "https://www.seismicportal.eu/",
        "fecha": fecha,
        "n": eventos.len(),
        "eventos": eventos,
        "guardado": false,
        "hueco": "Muestra en memoria. No se escribe geometría ni se recorta a España.",
    }))
}

fn leer_espana(clon: &Path) -> Result<Vec<Fila>> {
    let ruta = clon.join("datos").join("catalogo.json");
    if !ruta.is_file() {
        return Err(Error(format!(
            "No está el clon de OpenInfraES en {}. No invento cifras.",
            clon.display()
        )));
    }
    let catalogo: Value = leer_json(&ruta)?;
    let fuentes = leer_json(&clon.join("datos").join("fuentes.json")).unwrap_or(json!({}));
    let fuentes = fuentes.get("capas").cloned().unwrap_or(json!({}));
    let visor = std::fs::read_to_string(clon.join("index.html"))
        .map(|html| mapa_visor(&html))
        .unwrap_or_default();
    let capas = catalogo
        .get("capas")
        .and_then(Value::as_object)
        .ok_or_else(|| Error("El catálogo no trae capas.".into()))?;
    let mut out = Vec::new();
    for (clave, valor) in capas {
        out.push(fila_espana(clave, valor, &visor, fuentes.get(clave)));
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(out)
}

fn fila_espana(clave: &str, valor: &Value, visor: &HashMap<String, (String, String)>, fuente: Option<&Value>) -> Fila {
    let id = texto(valor, "id");
    let id = if id.is_empty() { clave.to_string() } else { id };
    let mut fila = Fila {
        id: id.clone(),
        titulo: texto(valor, "titulo"),
        grupo: String::new(),
        objetos: None,
        organismo: texto(valor, "organismo"),
        licencia: licencia_de(valor.get("licencia")),
        fecha_dato: texto(valor, "fecha_dato"),
        fecha_descarga: texto(valor, "fecha_descarga"),
        fichero: String::new(),
        hueco: String::new(),
        alcance: "espana".into(),
        url: texto(valor, "endpoint"),
        publica: texto(valor, "producto"),
    };
    if let Some(fuente) = fuente {
        if fila.organismo.is_empty() {
            fila.organismo = primero(fuente, &["fuente", "editor", "organismo"]);
        }
        if fila.licencia.is_empty() {
            fila.licencia = texto(fuente, "licencia");
        }
        if fila.fecha_dato.is_empty() {
            fila.fecha_dato = texto(fuente, "actualizado");
        }
        if fila.fecha_descarga.is_empty() {
            fila.fecha_descarga = texto(fuente, "descargado");
        }
        if fila.url.is_empty() {
            fila.url = texto(fuente, "url");
        }
        if fila.titulo.is_empty() {
            fila.titulo = texto(fuente, "titulo");
        }
        if fila.publica.is_empty() {
            fila.publica = texto(fuente, "metodo");
        }
    }
    if let Some((grupo, fichero)) = visor.get(&id) {
        fila.grupo = grupo.clone();
        fila.fichero = fichero.clone();
    }
    let features = valor.get("features").and_then(Value::as_i64).or_else(|| {
        valor
            .get("features")
            .and_then(Value::as_f64)
            .map(|n| n as i64)
    });
    if fila.fecha_dato.is_empty() {
        fila.hueco = "sin fecha de dato".into();
    } else {
        fila.objetos = features;
        if valor.get("caducado").and_then(Value::as_bool) == Some(true) {
            fila.hueco = "caducado".into();
        }
    }
    fila
}

fn fichas_mundo() -> Vec<Fila> {
    vec![
        mundial(
            "emsc",
            "Sismos",
            "EMSC-CSEM",
            "CC BY 4.0",
            "https://www.seismicportal.eu/fdsnws/event/1/query",
            "Sismos recientes del mundo, con hora y magnitud.",
            "OpenInfraES pide este servicio con un bbox de España. Esta ficha no recorta. Un evento sin hora no entra.",
        ),
        mundial(
            "gdacs",
            "Alertas de desastre",
            "GDACS",
            "Condiciones del organismo. Hay que citar a GDACS.",
            "https://www.gdacs.org/xml/rss.xml",
            "Alertas activas de terremoto, ciclón, inundación, volcán y sequía.",
            "Son alertas, no un censo. No se baja el historial ni se guarda el XML.",
        ),
        mundial(
            "ourairports",
            "Aeródromos",
            "OurAirports",
            "Dominio público",
            "https://ourairports.com/data/",
            "Aeródromos del mundo.",
            "OpenInfraES se queda con España. No es el AIP oficial de cada país. Sin fecha de fila, no guardo el conteo.",
        ),
        mundial(
            "overpass",
            "OpenStreetMap por caja",
            "OpenStreetMap",
            "ODbL 1.0",
            "https://overpass-api.de/api/interpreter",
            "Infraestructura de OSM pedida por una caja.",
            "Una caja, no un país. Mezclar este dato con CC BY obliga a compartir igual el conjunto.",
        ),
        mundial(
            "openinframap",
            "Infraestructura mundial",
            "OpenInfraMap",
            "ODbL 1.0 para el dato de OpenStreetMap",
            "https://openinframap.org",
            "Visor mundial de energía, agua y telecomunicaciones sacadas de OSM.",
            "Es un visor, no una copia. No trae recibo por organismo ni teselas del IGN.",
        ),
    ]
}

fn mundial(
    id: &str,
    titulo: &str,
    organismo: &str,
    licencia: &str,
    url: &str,
    publica: &str,
    hueco: &str,
) -> Fila {
    Fila {
        id: id.into(),
        titulo: titulo.into(),
        grupo: "mundo".into(),
        objetos: None,
        organismo: organismo.into(),
        licencia: licencia.into(),
        fecha_dato: String::new(),
        fecha_descarga: String::new(),
        fichero: String::new(),
        hueco: hueco.into(),
        alcance: "mundo".into(),
        url: url.into(),
        publica: publica.into(),
    }
}

fn listar(conn: &Connection) -> Result<Vec<Value>> {
    let mut stmt = conn.prepare(
        "SELECT id, titulo, grupo, objetos, organismo, licencia, fecha_dato, fecha_descarga,
                fichero, hueco, alcance, url, publica
         FROM infra_capas ORDER BY alcance, id",
    )?;
    let filas = stmt.query_map([], fila_sql)?;
    let mut out = Vec::new();
    for fila in filas {
        out.push(fila?);
    }
    Ok(out)
}

fn fila_sql(fila: &rusqlite::Row<'_>) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": fila.get::<_, String>(0)?,
        "titulo": fila.get::<_, String>(1)?,
        "grupo": fila.get::<_, String>(2)?,
        "objetos": fila.get::<_, Option<i64>>(3)?,
        "organismo": fila.get::<_, String>(4)?,
        "licencia": fila.get::<_, String>(5)?,
        "fecha_dato": fila.get::<_, String>(6)?,
        "fecha_descarga": fila.get::<_, String>(7)?,
        "fichero": fila.get::<_, String>(8)?,
        "hueco": fila.get::<_, String>(9)?,
        "alcance": fila.get::<_, String>(10)?,
        "url": fila.get::<_, String>(11)?,
        "publica": fila.get::<_, String>(12)?,
    }))
}

fn valor_de(fila: &Fila) -> Value {
    json!({
        "id": fila.id,
        "titulo": fila.titulo,
        "grupo": fila.grupo,
        "objetos": fila.objetos,
        "organismo": fila.organismo,
        "licencia": fila.licencia,
        "fecha_dato": fila.fecha_dato,
        "fecha_descarga": fila.fecha_descarga,
        "fichero": fila.fichero,
        "hueco": fila.hueco,
        "alcance": fila.alcance,
        "url": fila.url,
        "publica": fila.publica,
    })
}

fn generado_de(clon: &Path) -> Result<String> {
    let valor = leer_json(&clon.join("datos").join("catalogo.json"))?;
    Ok(texto(&valor, "generado"))
}

fn leer_json(ruta: &Path) -> Result<Value> {
    let texto = std::fs::read_to_string(ruta)
        .map_err(|_| Error(format!("No pude leer {}.", ruta.display())))?;
    serde_json::from_str(&texto).map_err(|_| Error(format!("No pude leer {}.", ruta.display())))
}

fn mapa_visor(html: &str) -> HashMap<String, (String, String)> {
    let mut out = HashMap::new();
    let Some(inicio) = html.find("const CAPAS") else {
        return out;
    };
    let resto = &html[inicio..];
    let mut cursor = 0;
    while cursor < resto.len() {
        let hallado = resto[cursor..]
            .find("id:\"")
            .map(|pos| (pos, 4))
            .or_else(|| resto[cursor..].find("id: \"").map(|pos| (pos, 5)));
        let Some((pos, ancho)) = hallado else {
            break;
        };
        let desde = cursor + pos + ancho;
        let Some(fin) = resto[desde..].find('"') else {
            break;
        };
        let id = resto[desde..desde + fin].to_string();
        let ventana = recorte(resto, desde, 1500);
        if !id.is_empty() {
            out.insert(id, (campo_js(ventana, "grupo"), campo_js(ventana, "fichero")));
        }
        cursor = desde + fin + 1;
    }
    out
}

fn recorte(texto: &str, desde: usize, largo: usize) -> &str {
    let mut hasta = (desde + largo).min(texto.len());
    while hasta > desde && !texto.is_char_boundary(hasta) {
        hasta -= 1;
    }
    &texto[desde..hasta]
}

fn campo_js(ventana: &str, clave: &str) -> String {
    for aguja in [format!("{clave}:\""), format!("{clave}: \"")] {
        if let Some(pos) = ventana.find(&aguja) {
            let desde = pos + aguja.len();
            if let Some(fin) = ventana[desde..].find('"') {
                return ventana[desde..desde + fin].to_string();
            }
        }
    }
    String::new()
}

fn licencia_de(valor: Option<&Value>) -> String {
    match valor {
        Some(Value::String(texto)) => texto.trim().to_string(),
        Some(Value::Object(mapa)) => {
            let nombre = mapa.get("nombre").and_then(Value::as_str).unwrap_or("").trim();
            let estado = mapa.get("estado").and_then(Value::as_str).unwrap_or("").trim();
            match (nombre.is_empty(), estado.is_empty()) {
                (true, true) => String::new(),
                (false, true) => nombre.to_string(),
                (true, false) => estado.to_string(),
                (false, false) => format!("{nombre} · {estado}"),
            }
        }
        _ => String::new(),
    }
}

fn texto(valor: &Value, clave: &str) -> String {
    valor.get(clave).and_then(Value::as_str).unwrap_or("").trim().to_string()
}

fn primero(valor: &Value, claves: &[&str]) -> String {
    for clave in claves {
        let hallado = texto(valor, clave);
        if !hallado.is_empty() {
            return hallado;
        }
    }
    String::new()
}

fn traer(url: &str) -> Result<Value> {
    let agente = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(12))
        .build();
    match agente.get(url).call() {
        Ok(respuesta) => respuesta
            .into_json()
            .map_err(|_| Error("La respuesta de EMSC llegó ilegible.".into())),
        Err(_) => Err(Error("No llegué a EMSC-CSEM. No invento sismos.".into())),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn memoria() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        asegurar(&conn).unwrap();
        conn
    }

    fn clon_minimo() -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "deprocast-infra-{}-{}",
            std::process::id(),
            ahora_ms()
        ));
        std::fs::create_dir_all(dir.join("datos").join("oficial")).unwrap();
        std::fs::write(
            dir.join("datos").join("catalogo.json"),
            r#"{
              "generado": "2026-11-27T00:00:00",
              "capas": {
                "nuclear": {
                  "id": "nuclear",
                  "titulo": "Nuclear",
                  "organismo": "CSN",
                  "producto": "Centrales y reactores autorizados",
                  "licencia": {"estado": "si", "nombre": "CC BY 4.0"},
                  "endpoint": "https://www.csn.es",
                  "features": 7,
                  "fecha_dato": "2026-09-22",
                  "fecha_descarga": "2026-11-27",
                  "caducado": false
                },
                "sin-fecha": {
                  "id": "sin-fecha",
                  "titulo": "Sin fecha",
                  "organismo": "Nadie",
                  "features": 99,
                  "fecha_dato": "",
                  "fecha_descarga": "2026-11-27"
                }
              }
            }"#,
        )
        .unwrap();
        std::fs::write(
            dir.join("datos").join("fuentes.json"),
            r#"{"capas": {"nuclear": {"capa": "nuclear", "fuente": "CSN", "licencia": "CC BY 4.0"}}}"#,
        )
        .unwrap();
        std::fs::write(
            dir.join("index.html"),
            r#"const CAPAS = [
              { id:"nuclear", grupo:"Generación", fichero:"datos/oficial/nuclear.geojson", on:false }
            ];"#,
        )
        .unwrap();
        std::fs::write(
            dir.join("datos").join("oficial").join("nuclear.geojson"),
            r#"{"type":"FeatureCollection","marca":"GEOMETRIA_QUE_NO_SE_COPIA","features":[]}"#,
        )
        .unwrap();
        dir
    }

    #[test]
    fn sin_clon_no_inventa_cifras() {
        let conn = memoria();
        let error = catalogo(&conn, Path::new("/tmp/deprocast-infra-que-no-existe")).unwrap_err();
        assert!(error.0.contains("No invento cifras"));
        let n: i64 = conn
            .query_row("SELECT COUNT(*) FROM infra_capas", [], |fila| fila.get(0))
            .unwrap();
        assert_eq!(n, 0);
    }

    #[test]
    fn el_indice_guarda_la_ficha_y_no_la_geometria() {
        let conn = memoria();
        let dir = clon_minimo();
        let valor = catalogo(&conn, &dir).unwrap();
        let texto = valor.to_string();
        assert!(!texto.contains("GEOMETRIA_QUE_NO_SE_COPIA"));
        let sql: String = conn
            .query_row(
                "SELECT sql FROM sqlite_master WHERE name = 'infra_capas'",
                [],
                |fila| fila.get(0),
            )
            .unwrap();
        assert!(!sql.to_lowercase().contains("geom"));
        let nuclear = valor["capas"]
            .as_array()
            .unwrap()
            .iter()
            .find(|capa| capa["id"] == "nuclear")
            .unwrap();
        assert_eq!(nuclear["objetos"], 7);
        assert_eq!(nuclear["organismo"], "CSN");
        assert_eq!(nuclear["licencia"], "CC BY 4.0 · si");
        assert_eq!(nuclear["fecha_dato"], "2026-09-22");
        assert_eq!(nuclear["fichero"], "datos/oficial/nuclear.geojson");
        assert_eq!(nuclear["grupo"], "Generación");
        assert_eq!(nuclear["alcance"], "espana");
        let hueca = valor["capas"]
            .as_array()
            .unwrap()
            .iter()
            .find(|capa| capa["id"] == "sin-fecha")
            .unwrap();
        assert!(hueca["objetos"].is_null());
        assert_eq!(hueca["hueco"], "sin fecha de dato");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn la_capa_sale_del_json_y_el_mundo_declara_el_hueco() {
        let dir = clon_minimo();
        let ficha = capa(&dir, "nuclear").unwrap();
        assert_eq!(ficha["fecha_descarga"], "2026-11-27");
        assert!(!ficha.to_string().contains("GEOMETRIA_QUE_NO_SE_COPIA"));
        let mundo = mundo();
        let capas = mundo["capas"].as_array().unwrap();
        assert_eq!(capas.len(), 5);
        assert!(capas.iter().all(|capa| {
            capa["alcance"] == "mundo"
                && !capa["hueco"].as_str().unwrap_or("").is_empty()
                && capa["objetos"].is_null()
                && capa["fichero"].as_str().unwrap_or("x").is_empty()
        }));
        assert_eq!(capa(&dir, "emsc").unwrap()["organismo"], "EMSC-CSEM");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn el_visor_no_parte_una_raya() {
        let mut html = String::from(
            "const CAPAS = [{ id:\"nuclear\", grupo:\"Generación\", fichero:\"datos/oficial/nuclear.geojson\"",
        );
        let desde = html.find("id:\"").unwrap() + 4;
        while html.len() < desde + 1502 {
            html.push('─');
        }
        html.push_str("}];");
        assert!(!html.is_char_boundary(desde + 1500));
        let mapa = mapa_visor(&html);
        assert_eq!(mapa.get("nuclear").map(|par| par.0.as_str()), Some("Generación"));
        assert_eq!(
            mapa.get("nuclear").map(|par| par.1.as_str()),
            Some("datos/oficial/nuclear.geojson")
        );
    }

    #[test]
    fn la_muestra_no_guarda_un_evento_sin_hora() {
        let bruto = json!({
            "features": [
                {"properties": {"time": "2026-11-27T19:49:22.0Z", "mag": 1.3, "flynn_region": "WESTERN TURKEY", "lat": 39.2, "lon": 28.1}},
                {"properties": {"time": "", "mag": 4.0, "flynn_region": "SIN HORA", "lat": 0, "lon": 0}},
                {"properties": {"mag": 2.0, "flynn_region": "TAMPOCO"}}
            ]
        });
        let valor = muestra_de(&bruto).unwrap();
        assert_eq!(valor["guardado"], false);
        assert_eq!(valor["n"], 1);
        assert_eq!(valor["fecha"], "2026-11-27T19:49:22.0Z");
        assert_eq!(valor["organismo"], "EMSC-CSEM");
        assert_eq!(valor["eventos"][0]["region"], "WESTERN TURKEY");
    }
}
