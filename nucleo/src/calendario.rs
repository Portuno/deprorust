//! Calendario de solo lectura. Un ICS: día entero, hora UTC o de pared, y repetición diaria o semanal.

use chrono::{Datelike, NaiveDate};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evento {
    pub titulo: String,
    pub hora: Option<String>,
    pub lugar: Option<String>,
    pub todo_el_dia: bool,
    pub minutos: i64,
}

pub fn del_dia(ics: &str, fecha: &str) -> Vec<Evento> {
    let Ok(dia) = NaiveDate::parse_from_str(fecha, "%Y-%m-%d") else {
        return Vec::new();
    };
    let mut eventos = Vec::new();
    for bloque in bloques(ics) {
        let Some(inicio) = bloque.get("DTSTART") else { continue };
        if bloque.get("STATUS").map(|s| s.valor == "CANCELLED").unwrap_or(false) {
            continue;
        }
        let Some(cuando) = instante(&inicio.valor, &inicio.params) else { continue };
        let cae = if let Some(regla) = bloque.get("RRULE") {
            repite(&regla.valor, cuando.fecha, dia, cuando.todo_el_dia)
        } else {
            cuando.fecha == dia
        };
        if !cae {
            continue;
        }
        let titulo = bloque.get("SUMMARY").map(|p| limpiar(&p.valor)).unwrap_or_else(|| "(sin título)".into());
        let lugar = bloque.get("LOCATION").map(|p| limpiar(&p.valor)).filter(|s| !s.is_empty());
        let minutos = if cuando.todo_el_dia {
            0
        } else {
            minutos_entre(&cuando, bloque.get("DTEND"))
        };
        eventos.push(Evento {
            titulo,
            hora: if cuando.todo_el_dia { None } else { Some(format!("{:02}:{:02}", cuando.hora, cuando.minuto)) },
            lugar,
            todo_el_dia: cuando.todo_el_dia,
            minutos,
        });
    }
    eventos.sort_by(|a, b| a.hora.cmp(&b.hora).then(a.titulo.cmp(&b.titulo)));
    eventos
}

struct Prop {
    valor: String,
    params: Vec<(String, String)>,
}

struct Cuando {
    fecha: NaiveDate,
    hora: u32,
    minuto: u32,
    todo_el_dia: bool,
}

fn bloques(ics: &str) -> Vec<std::collections::HashMap<String, Prop>> {
    let plano = ics.replace("\r\n", "\n").replace("\n ", "").replace("\n\t", "");
    let mut out = Vec::new();
    let mut actual: Option<std::collections::HashMap<String, Prop>> = None;
    for linea in plano.lines() {
        if linea == "BEGIN:VEVENT" {
            actual = Some(std::collections::HashMap::new());
        } else if linea == "END:VEVENT" {
            if let Some(bloque) = actual.take() {
                out.push(bloque);
            }
        } else if let Some(bloque) = actual.as_mut() {
            let Some((cabeza, valor)) = linea.split_once(':') else { continue };
            let mut partes = cabeza.split(';');
            let nombre = partes.next().unwrap_or("").to_string();
            let params = partes.filter_map(|p| p.split_once('=').map(|(k, v)| (k.to_string(), v.to_string()))).collect();
            bloque.insert(nombre, Prop { valor: valor.to_string(), params });
        }
    }
    out
}

fn instante(valor: &str, params: &[(String, String)]) -> Option<Cuando> {
    if valor.len() < 8 {
        return None;
    }
    let anio: i32 = valor.get(0..4)?.parse().ok()?;
    let mes: u32 = valor.get(4..6)?.parse().ok()?;
    let dia: u32 = valor.get(6..8)?.parse().ok()?;
    let fecha = NaiveDate::from_ymd_opt(anio, mes, dia)?;
    let todo = params.iter().any(|(k, v)| k == "VALUE" && v == "DATE") || !valor.contains('T');
    if todo {
        return Some(Cuando { fecha, hora: 0, minuto: 0, todo_el_dia: true });
    }
    let hora: u32 = valor.get(9..11)?.parse().ok()?;
    let minuto: u32 = valor.get(11..13)?.parse().ok()?;
    Some(Cuando { fecha, hora, minuto, todo_el_dia: false })
}

fn minutos_entre(inicio: &Cuando, fin: Option<&Prop>) -> i64 {
    let Some(fin) = fin else { return 5 };
    let Some(hasta) = instante(&fin.valor, &fin.params) else { return 5 };
    if hasta.todo_el_dia {
        return 5;
    }
    let a = inicio.hora * 60 + inicio.minuto;
    let b = hasta.hora * 60 + hasta.minuto;
    let delta = b as i64 - a as i64;
    if delta > 0 { delta } else { 5 }
}

fn repite(regla: &str, inicio: NaiveDate, dia: NaiveDate, _todo: bool) -> bool {
    if dia < inicio {
        return false;
    }
    let campos: std::collections::HashMap<&str, &str> = regla.split(';').filter_map(|p| p.split_once('=')).collect();
    let intervalo = campos.get("INTERVAL").and_then(|n| n.parse::<i64>().ok()).unwrap_or(1).max(1);
    let dias = (dia - inicio).num_days();
    match *campos.get("FREQ").unwrap_or(&"") {
        "DAILY" => dias % intervalo == 0,
        "WEEKLY" => {
            let pedido = campos.get("BYDAY").copied().unwrap_or("");
            let codigo = match dia.weekday() {
                chrono::Weekday::Mon => "MO",
                chrono::Weekday::Tue => "TU",
                chrono::Weekday::Wed => "WE",
                chrono::Weekday::Thu => "TH",
                chrono::Weekday::Fri => "FR",
                chrono::Weekday::Sat => "SA",
                chrono::Weekday::Sun => "SU",
            };
            pedido.split(',').any(|d| d.ends_with(codigo)) && (dias / 7) % intervalo == 0
        }
        _ => false,
    }
}

fn limpiar(s: &str) -> String {
    s.replace("\\n", " ").replace("\\,", ",").replace("\\;", ";").trim().to_string()
}

const CACHE_MS: i64 = 10 * 60 * 1000;

/// Varias URLs separadas por coma. Solo https: el enlace del calendario es la credencial.
pub fn urls(valor: &str) -> Vec<String> {
    valor
        .split(',')
        .map(|s| {
            s.trim()
                .trim_matches(|c| c == '"' || c == '\'')
                .trim()
                .to_string()
        })
        .filter(|s| s.starts_with("https://") && !s.contains(' ') && s.len() < 2000)
        .collect()
}

/// El ICS pegado en el espacio, más los de `GCAL_ICS_URLS`. Un enlace que falla no frena a los otros.
pub fn texto_configurado(conn: &rusqlite::Connection) -> String {
    let _ = conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS ics_cache (
           url TEXT PRIMARY KEY,
           texto TEXT NOT NULL,
           en INTEGER NOT NULL
         );",
    );
    let mut textos = Vec::new();
    let mut vistas = std::collections::HashSet::new();
    let guardado: String = conn
        .query_row("SELECT valor FROM ajustes WHERE clave = 'gcal_ics'", [], |f| f.get(0))
        .unwrap_or_default();
    let guardado = guardado.trim().to_string();
    if guardado.starts_with("https://") {
        if vistas.insert(guardado.clone()) {
            if let Some(texto) = traer(conn, &guardado) {
                textos.push(texto);
            }
        }
    } else if !guardado.is_empty() && !guardado.starts_with("http://") {
        textos.push(guardado);
    }
    if let Some(lista) = crate::claves::leer("GCAL_ICS_URLS") {
        for url in urls(&lista) {
            if !vistas.insert(url.clone()) {
                continue;
            }
            if let Some(texto) = traer(conn, &url) {
                textos.push(texto);
            }
        }
    }
    textos.join("\n")
}

fn traer(conn: &rusqlite::Connection, url: &str) -> Option<String> {
    let ahora = crate::ahora_ms();
    if let Some((texto, en)) = leer_cache(conn, url) {
        if ahora.saturating_sub(en) < CACHE_MS {
            return Some(texto);
        }
    }
    let agente = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(15))
        .build();
    match agente.get(url).call() {
        Ok(respuesta) => {
            let texto = respuesta.into_string().unwrap_or_default();
            if texto.contains("BEGIN:VEVENT") {
                let _ = conn.execute(
                    "INSERT INTO ics_cache (url, texto, en) VALUES (?1, ?2, ?3)
                     ON CONFLICT(url) DO UPDATE SET texto = excluded.texto, en = excluded.en",
                    rusqlite::params![url, texto, ahora],
                );
                Some(texto)
            } else {
                leer_cache(conn, url).map(|(texto, _)| texto)
            }
        }
        Err(_) => leer_cache(conn, url).map(|(texto, _)| texto),
    }
}

fn leer_cache(conn: &rusqlite::Connection, url: &str) -> Option<(String, i64)> {
    conn.query_row(
        "SELECT texto, en FROM ics_cache WHERE url = ?1",
        [url],
        |f| Ok((f.get(0)?, f.get(1)?)),
    )
    .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parte_las_urls_y_deja_lo_que_no_es_https() {
        let lista = urls(" https://cal.example/a.ics , http://inseguro/a.ics, 'https://cal.example/b.ics' ");
        assert_eq!(
            lista,
            vec![
                "https://cal.example/a.ics".to_string(),
                "https://cal.example/b.ics".to_string()
            ]
        );
    }

    #[test]
    fn junta_dos_calendarios_en_el_mismo_dia() {
        let ics = "\
BEGIN:VCALENDAR
BEGIN:VEVENT
DTSTART;VALUE=DATE:20261127
SUMMARY:Uno
END:VEVENT
END:VCALENDAR
BEGIN:VCALENDAR
BEGIN:VEVENT
DTSTART:20261127T090000
SUMMARY:Dos
END:VEVENT
END:VCALENDAR
";
        let eventos = del_dia(ics, "2026-11-27");
        let titulos: Vec<&str> = eventos.iter().map(|e| e.titulo.as_str()).collect();
        assert_eq!(titulos, vec!["Uno", "Dos"]);
    }
}
