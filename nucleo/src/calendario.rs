//! Calendario de solo lectura. Un ICS: día entero, hora UTC o de pared, y repetición diaria o semanal.

use chrono::{Datelike, NaiveDate};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evento {
    pub titulo: String,
    pub hora: Option<String>,
    pub lugar: Option<String>,
    pub todo_el_dia: bool,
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
        eventos.push(Evento {
            titulo,
            hora: if cuando.todo_el_dia { None } else { Some(format!("{:02}:{:02}", cuando.hora, cuando.minuto)) },
            lugar,
            todo_el_dia: cuando.todo_el_dia,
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
