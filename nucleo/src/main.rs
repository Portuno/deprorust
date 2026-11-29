//! `deprocast abrir` · `decir` · `historial` · `ingerir` · `buscar`

use std::collections::HashMap;
use std::process::ExitCode;

use deprocast::{
    abrir, alta_entidad, anotar_dia, avanzar_mision, buscar, cargar_archivo, corregir_recuerdo, crear_proyecto, decir_en,
    dia, doctor, ejecutar_en, fijar_mision, fijar_nan, fijar_trato, forjar, historial, importar, ingerir, listar,
    listar_entidades, menu_tocar, menu_ver, menu_vincular, mesa,
    listar_memoria, listar_misiones, olvidar_nan, perfil, publicar_tarea, recordar, roster, ruta_por_defecto,
    rutinas, guardar_calendario, servir_http, servir_mcp, seccion_mcp, tareas_liga, tick_liga,
    anotar_mcp_ajeno, estudiar_mcp_ajeno, listar_mcp_ajenos, usar_mcp_ajeno, servir_espejo, servir_tv,
};
use serde_json::{json, Value};

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let comando = match args.next() {
        Some(c) => c,
        None => {
            eprintln!("Uso: deprocast abrir | mesa | perfil | dia | decir | historial | ingerir | buscar | listar | trato | nan | importar | mcp | mcp-ficha | mcp-ajenos | mcp-anotar | mcp-estudiar | mcp-usar");
            return ExitCode::from(2);
        }
    };
    let ruta = ruta_por_defecto();
    deprocast::preparar(&ruta);
    if comando == "mcp" {
        return match servir_mcp(&ruta) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("{error}");
                ExitCode::from(1)
            }
        };
    }
    if comando == "tv-espejo" {
        let resto: Vec<String> = args.collect();
        return match servir_espejo(&resto) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("{error}");
                ExitCode::from(1)
            }
        };
    }
    if comando == "tv-servir" {
        let resto: Vec<String> = args.collect();
        return match servir_tv(&resto) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("{error}");
                ExitCode::from(1)
            }
        };
    }
    if comando == "servir" {
        return match servir_http(&ruta) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("{error}");
                ExitCode::from(1)
            }
        };
    }
    let resultado = match comando.as_str() {
        "abrir" => abrir(&ruta).map(|estado| serde_json::to_value(estado).expect("estado")),
        "historial" => historial(&ruta).map(|mensajes| json!({ "mensajes": mensajes })),
        "perfil" => perfil(&ruta).map(|p| serde_json::to_value(p).expect("perfil")),
        "menu" => banderas(args).and_then(|flags| match (flags.get("texto"), flags.get("archivo")) {
            (None, _) => menu_ver(&ruta),
            (Some(id), None) => menu_tocar(&ruta, id),
            (Some(id), Some(archivo)) => menu_vincular(&ruta, id, archivo),
        }),
        "dia" => banderas(args).and_then(|flags| match flags.get("texto") {
            Some(texto) => anotar_dia(&ruta, texto).map(|d| serde_json::to_value(d).expect("dia")),
            None => dia(&ruta).map(|d| serde_json::to_value(d).expect("dia")),
        }),
        "misiones" => listar_misiones(&ruta).map(|misiones| json!({ "misiones": misiones })),
        "mesa" => mesa(&ruta),
        "mision" => banderas(args).and_then(|flags| {
            if flags.contains_key("id") || flags.contains_key("progreso") {
                let id: i64 = flags
                    .get("id")
                    .and_then(|s| s.parse().ok())
                    .ok_or_else(|| deprocast::Error("Falta --id.".into()))?;
                let valor: i64 = flags
                    .get("progreso")
                    .and_then(|s| s.parse().ok())
                    .ok_or_else(|| deprocast::Error("Falta --progreso.".into()))?;
                return avanzar_mision(&ruta, id, valor).map(|mision| serde_json::to_value(mision).expect("misión"));
            }
            let titulo = flags.get("texto").cloned().ok_or_else(|| deprocast::Error("Falta --texto.".into()))?;
            let nivel = flags.get("nivel").cloned().unwrap_or_else(|| "primaria".into());
            fijar_mision(&ruta, &nivel, &titulo).map(|mision| serde_json::to_value(mision).expect("misión"))
        }),
        "memoria" => listar_memoria(&ruta).map(|recuerdos| json!({ "recuerdos": recuerdos })),
        "recordar" => banderas(args).and_then(|flags| {
            let texto = flags.get("texto").cloned().ok_or_else(|| deprocast::Error("Falta --texto.".into()))?;
            let tipo = flags.get("tipo").cloned().unwrap_or_else(|| "hecho".into());
            recordar(&ruta, &texto, &tipo).map(|recuerdo| serde_json::to_value(recuerdo).expect("recuerdo"))
        }),
        "corregir" => banderas(args).and_then(|flags| {
            let id: i64 = flags.get("id").and_then(|s| s.parse().ok()).ok_or_else(|| deprocast::Error("Falta --id.".into()))?;
            let texto = flags.get("texto").cloned().ok_or_else(|| deprocast::Error("Falta --texto.".into()))?;
            corregir_recuerdo(&ruta, id, &texto).map(|recuerdo| serde_json::to_value(recuerdo).expect("recuerdo"))
        }),
        "entidades" => listar_entidades(&ruta).map(|entidades| json!({ "entidades": entidades })),
        "roster" => roster(&ruta).map(|fichas| json!({ "fichas": fichas })),
        "tareas" => tareas_liga(&ruta).map(|tareas| json!({ "tareas": tareas })),
        "tick" => tick_liga(&ruta).map(|eventos| json!({ "eventos": eventos })),
        "rutinas" => rutinas(&ruta).map(|mensajes| json!({ "mensajes": mensajes })),
        "calendario" => banderas(args).and_then(|flags| {
            let texto = flags.get("texto").cloned().ok_or_else(|| deprocast::Error("Falta --texto.".into()))?;
            guardar_calendario(&ruta, &texto).map(|_| json!({ "calendario": true }))
        }),
        "forjar" => banderas(args).and_then(|flags| {
            let clase = flags.get("clase").cloned().ok_or_else(|| deprocast::Error("Falta --clase.".into()))?;
            forjar(&ruta, &clase).map(|ficha| serde_json::to_value(ficha).expect("ficha"))
        }),
        "proyecto" => banderas(args).and_then(|flags| {
            let nombre = flags.get("texto").cloned().ok_or_else(|| deprocast::Error("Falta --texto.".into()))?;
            crear_proyecto(&ruta, &nombre).map(|ficha| serde_json::to_value(ficha).expect("gerente"))
        }),
        "publicar" => banderas(args).and_then(|flags| {
            let clase = flags.get("clase").cloned().ok_or_else(|| deprocast::Error("Falta --clase.".into()))?;
            let texto = flags.get("texto").cloned().unwrap_or_default();
            let dominio = flags.get("dominio").cloned();
            publicar_tarea(&ruta, &clase, &texto, dominio.as_deref()).map(|tarea| serde_json::to_value(tarea).expect("tarea"))
        }),
        "entidad" => banderas(args).and_then(|flags| {
            let nombre = flags.get("texto").cloned().ok_or_else(|| deprocast::Error("Falta --texto.".into()))?;
            let tipo = flags.get("tipo").cloned().unwrap_or_else(|| "persona".into());
            alta_entidad(&ruta, &tipo, &nombre).map(|entidad| serde_json::to_value(entidad).expect("entidad"))
        }),
        "listar" => banderas(args).and_then(|flags| {
            let consulta = flags.get("texto").cloned().unwrap_or_default();
            listar(&ruta, &consulta).map(|piezas| json!({ "piezas": piezas }))
        }),
        "nan" => {
            let resto: Vec<String> = args.collect();
            if resto.first().map(String::as_str) == Some("olvidar") {
                olvidar_nan(&ruta).map(|_| json!({ "nan": false }))
            } else {
                let clave = std::env::var("DEPROCAST_NAN_CLAVE").unwrap_or_default();
                fijar_nan(&ruta, &clave).map(|_| json!({ "nan": true }))
            }
        }
        "decir" => banderas(args).and_then(|flags| {
            let texto = flags.get("texto").cloned().ok_or_else(|| deprocast::Error("Falta --texto.".into()))?;
            let con = flags.get("con").cloned().unwrap_or_else(|| "mastropiero".into());
            decir_en(&ruta, &texto, &con).map(|turno| json!({ "turno": turno }))
        }),
        "importar" => {
            let args: Vec<String> = args.collect();
            leer_importar(&args).and_then(|(archivo, forzar, avance)| {
                importar(&ruta, &archivo, forzar, avance.as_deref())
                    .map(|informe| serde_json::to_value(informe).expect("informe"))
            })
        }
        "ingerir" => banderas(args).and_then(|flags| {
            if let Some(archivo) = flags.get("archivo") {
                return cargar_archivo(&ruta, std::path::Path::new(archivo))
                    .map(|piezas| json!({ "piezas": piezas }));
            }
            let texto = flags
                .get("texto")
                .cloned()
                .ok_or_else(|| deprocast::Error("Falta --texto o --archivo.".into()))?;
            let titulo = flags.get("titulo").cloned().unwrap_or_default();
            let nivel = flags.get("nivel").cloned().unwrap_or_default();
            ingerir(&ruta, &titulo, &texto, &nivel)
                .map(|pieza| serde_json::to_value(pieza).expect("pieza"))
        }),
        "buscar" => texto_de(args)
            .and_then(|texto| buscar(&ruta, &texto).map(|piezas| json!({ "piezas": piezas }))),
        "trato" => banderas(args).and_then(|flags| match flags.get("texto") {
            Some(texto) => fijar_trato(&ruta, texto).map(|trato| json!({ "trato": trato })),
            None => abrir(&ruta).map(|estado| json!({ "trato": estado.trato })),
        }),
        "doctor" => doctor(&ruta),
        "mcp-ficha" => Ok(seccion_mcp()),
        "mcp-ajenos" => listar_mcp_ajenos(&ruta),
        "mcp-anotar" => banderas(args).and_then(|flags| {
            let nombre = flags.get("texto").cloned().ok_or_else(|| deprocast::Error("Falta --texto.".into()))?;
            let url = flags.get("url").cloned();
            let comando = flags.get("comando").cloned();
            let destino = match (url, comando) {
                (Some(_), Some(_)) => return Err(deprocast::Error("Anotá una URL o un comando, no los dos.".into())),
                (Some(url), None) => url,
                (None, Some(comando)) => comando,
                (None, None) => return Err(deprocast::Error("Falta --url o --comando.".into())),
            };
            anotar_mcp_ajeno(&ruta, &nombre, &destino)
        }),
        "mcp-estudiar" => banderas(args).and_then(|flags| {
            let nombre = flags.get("texto").cloned().ok_or_else(|| deprocast::Error("Falta --texto.".into()))?;
            estudiar_mcp_ajeno(&ruta, &nombre)
        }),
        "mcp-usar" => banderas(args).and_then(|flags| {
            let nombre = flags.get("texto").cloned().ok_or_else(|| deprocast::Error("Falta --texto.".into()))?;
            let herramienta = flags.get("herramienta").cloned().ok_or_else(|| deprocast::Error("Falta --herramienta.".into()))?;
            let argumentos = match flags.get("args") {
                Some(crudo) => serde_json::from_str(crudo).map_err(|_| deprocast::Error("Los argumentos no son JSON.".into()))?,
                None => json!({}),
            };
            let confirmado = flags.get("confirmado").map(|v| v == "si" || v == "sí" || v == "true").unwrap_or(false);
            usar_mcp_ajeno(&ruta, &nombre, &herramienta, &argumentos, confirmado)
        }),
        "compartir" => banderas(args).and_then(|flags| {
            let mut cuerpo = serde_json::Map::new();
            if let Some(texto) = flags.get("texto") {
                cuerpo.insert("texto".into(), Value::String(texto.clone()));
            }
            if let Some(url) = flags.get("url") {
                cuerpo.insert("url".into(), Value::String(url.clone()));
            }
            ejecutar_en(&ruta, "compartir", &Value::Object(cuerpo))
        }),
        "espacio" => {
            let args: Vec<String> = args.collect();
            leer_espacio(&args).and_then(|(accion, cuerpo)| ejecutar_en(&ruta, &accion, &cuerpo))
        }
        otro => Err(deprocast::Error(format!("Comando desconocido: {otro}"))),
    };
    match resultado {
        Ok(valor) => {
            println!("{}", linea(con_ok(valor, true)));
            ExitCode::SUCCESS
        }
        Err(error) => {
            println!("{}", linea(json!({ "ok": false, "error": error.0 })));
            ExitCode::from(1)
        }
    }
}

fn leer_espacio(args: &[String]) -> deprocast::Result<(String, Value)> {
    let mut accion = String::new();
    let mut cuerpo = serde_json::Map::new();
    let mut i = 0;
    while i < args.len() {
        if let Some(nombre) = args[i].strip_prefix("--") {
            let sigue = args.get(i + 1).filter(|v| !v.starts_with("--")).cloned();
            if nombre == "confirmado" && sigue.is_none() {
                cuerpo.insert("confirmado".into(), Value::Bool(true));
                i += 1;
                continue;
            }
            let valor = sigue.ok_or_else(|| deprocast::Error(format!("Falta el valor de --{nombre}.")))?;
            if nombre == "json" {
                if let Value::Object(extra) = serde_json::from_str(&valor).unwrap_or(Value::Null) {
                    cuerpo.extend(extra);
                }
            } else if nombre == "confirmado" {
                cuerpo.insert("confirmado".into(), Value::Bool(valor == "true" || valor == "si" || valor == "sí"));
            } else {
                cuerpo.insert(nombre.to_string(), Value::String(valor));
            }
            i += 2;
        } else if accion.is_empty() {
            accion = args[i].clone();
            i += 1;
        } else {
            i += 1;
        }
    }
    if accion.is_empty() {
        return Err(deprocast::Error("Falta la acción.".into()));
    }
    Ok((accion, Value::Object(cuerpo)))
}

fn leer_importar(args: &[String]) -> deprocast::Result<(std::path::PathBuf, bool, Option<std::path::PathBuf>)> {
    let mut archivo = None;
    let mut forzar = false;
    let mut avance = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--forzar" => {
                forzar = true;
                i += 1;
            }
            "--archivo" => {
                let valor = args.get(i + 1).filter(|v| !v.starts_with("--")).ok_or_else(|| {
                    deprocast::Error("Falta --archivo.".into())
                })?;
                archivo = Some(std::path::PathBuf::from(valor));
                i += 2;
            }
            "--avance" => {
                let valor = args.get(i + 1).filter(|v| !v.starts_with("--")).ok_or_else(|| {
                    deprocast::Error("Falta el valor de --avance.".into())
                })?;
                avance = Some(std::path::PathBuf::from(valor));
                i += 2;
            }
            _ => i += 1,
        }
    }
    let archivo = archivo.ok_or_else(|| deprocast::Error("Falta --archivo.".into()))?;
    Ok((archivo, forzar, avance))
}

fn texto_de(args: impl Iterator<Item = String>) -> deprocast::Result<String> {
    banderas(args)?
        .get("texto")
        .cloned()
        .ok_or_else(|| deprocast::Error("Falta --texto.".into()))
}

fn banderas(args: impl Iterator<Item = String>) -> deprocast::Result<HashMap<String, String>> {
    let args: Vec<String> = args.collect();
    let mut mapa = HashMap::new();
    let mut i = 0;
    while i < args.len() {
        let Some(nombre) = args[i].strip_prefix("--") else {
            i += 1;
            continue;
        };
        let valor = args
            .get(i + 1)
            .filter(|v| !v.starts_with("--"))
            .cloned()
            .ok_or_else(|| deprocast::Error(format!("Falta el valor de --{nombre}.")))?;
        mapa.insert(nombre.to_string(), valor);
        i += 2;
    }
    Ok(mapa)
}

fn con_ok(mut valor: Value, ok: bool) -> Value {
    if let Value::Object(mapa) = &mut valor {
        mapa.insert("ok".into(), Value::Bool(ok));
        return valor;
    }
    json!({ "ok": ok, "valor": valor })
}

fn linea(valor: Value) -> String {
    serde_json::to_string(&valor)
        .unwrap_or_else(|_| r#"{"ok":false,"error":"No pude escribir la respuesta."}"#.into())
}
