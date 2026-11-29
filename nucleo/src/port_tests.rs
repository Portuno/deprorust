use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use chrono::TimeZone;
use serde_json::json;

use crate::{
    abrir, biblioteca, captura, chat_reglas, conectar, corpus, criba, decir, doctor, ejecutar_en, finanzas,
    geometria, ingerir, liga, listar_memoria, misiones, nan, pipeline, profundidad, quantomos, recordar,
    respaldo, rutinas_en, servidor, territorio, validar, vitalidad, ORACULO_WEB,
};

fn temporal() -> PathBuf {
    static N: AtomicU64 = AtomicU64::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!("deprocast-port-{}-{n}.sqlite3", std::process::id()))
}

fn espacio() -> PathBuf {
    let ruta = temporal();
    abrir(&ruta).unwrap();
    ruta
}

#[test]
fn el_oraculo_de_la_web_entra_y_se_puede_contar() {
    let ruta = espacio();
    let archivo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("oraculo").join("estado.json");
    let texto = std::fs::read_to_string(&archivo).unwrap();
    assert!(texto.contains(ORACULO_WEB));
    crate::importar(&ruta, &archivo, true, None).unwrap();
    let conn = conectar(&ruta).unwrap();
    let contar = |tabla: &str| -> i64 {
        conn.query_row(&format!("SELECT COUNT(*) FROM {tabla}"), [], |f| f.get(0)).unwrap()
    };
    assert!(contar("corpus") >= 1);
    assert!(contar("entidades") >= 1);
    assert!(contar("misiones") >= 1);
    assert!(contar("agentes") >= 1);
    assert!(contar("movimientos") >= 1);
    profundidad::verificar(&conn).unwrap();
    let informe = doctor(&ruta).unwrap();
    assert_eq!(informe["ok"], true);
    assert!(!informe.to_string().contains("nan-clave"));
    let _ = std::fs::remove_file(&ruta);
}

#[test]
fn el_chat_guarda_la_hora_el_escriba_y_el_sueno() {
    assert!(chat_reglas::guardia("Armemos una reunión a las 15").is_some());
    assert!(chat_reglas::guardia("Armemos una reunión el lunes a las 15").is_none());
    assert!(chat_reglas::guardia("a las 15 tomo café").is_none());
    let ruta = espacio();
    let turno = decir(&ruta, "Armemos una reunión a las 15").unwrap();
    assert!(turno[1].texto.contains("sin fecha"));
    decir(&ruta, "Recordá que tomo té de noche.").unwrap();
    let recuerdos = listar_memoria(&ruta).unwrap();
    assert_eq!(recuerdos.len(), 1);
    let conn = conectar(&ruta).unwrap();
    let revisada: i64 = conn.query_row("SELECT revisada FROM memoria WHERE id = ?1", [recuerdos[0].id], |f| f.get(0)).unwrap();
    let quien: String = conn.query_row("SELECT creada_por FROM memoria WHERE id = ?1", [recuerdos[0].id], |f| f.get(0)).unwrap();
    assert_eq!(revisada, 0);
    assert_eq!(quien, "escriba");
    let bandeja = validar::bandeja(&conn).unwrap();
    assert!(bandeja["total"].as_i64().unwrap() >= 1);
    assert!(bandeja["grupos"].as_array().unwrap().iter().any(|g| g["tipo"] == "recuerdo"));
    drop(conn);
    ejecutar_en(&ruta, "resolver", &json!({"tipo": "recuerdo", "id": recuerdos[0].id, "aceptar": true})).unwrap();
    let revisada: i64 = conectar(&ruta).unwrap().query_row("SELECT revisada FROM memoria WHERE id = ?1", [recuerdos[0].id], |f| f.get(0)).unwrap();
    assert_eq!(revisada, 1);
    let sueno = decir(&ruta, "Soñé que el archivo tenía una puerta.").unwrap();
    assert!(sueno[1].texto.contains("sin interpretación"));
    let _ = std::fs::remove_file(&ruta);
}

#[test]
fn corpus_quantomos_runs_y_liga_cumplen_el_contrato() {
    let ruta = espacio();
    let pieza = ingerir(&ruta, "Voz", "Tomo té en la mañana.", "mia").unwrap();
    assert_eq!(pieza.nivel, "mia");
    let conn = conectar(&ruta).unwrap();
    pipeline::fijar_tipo(&conn, pieza.id, "enlace").unwrap();
    assert!(pipeline::fijar_tipo(&conn, pieza.id, "foo").is_err());
    assert_eq!(pipeline::avanzar(&conn, pieza.id).unwrap(), "extraido");
    assert_eq!(pipeline::avanzar(&conn, pieza.id).unwrap(), "clasificado");
    assert_eq!(pipeline::avanzar(&conn, pieza.id).unwrap(), "vectorizado");
    assert_eq!(pipeline::avanzar(&conn, pieza.id).unwrap(), "disponible");
    let carga = pipeline::cargar(&conn, "origen-1", "txt", "Nota", "Una nota con origen.").unwrap();
    let otra = pipeline::cargar(&conn, "origen-1", "txt", "Nota", "Otra.").unwrap();
    assert_eq!(carga[0].id, otra[0].id);
    let id_carga: i64 = conn.query_row("SELECT id FROM cargas WHERE origen = 'origen-1'", [], |f| f.get(0)).unwrap();
    pipeline::deshacer(&conn, id_carga).unwrap();
    assert!(corpus::buscar(&conn, "origen", 5).unwrap().iter().all(|p| p.id != carga[0].id));

    let proto = quantomos::crear(&conn, "el archivo cita").unwrap();
    let vista = validar::bandeja(&conn).unwrap();
    assert_eq!(vista["total"].as_i64(), Some(0));
    assert!(vista["grupos"].as_array().unwrap().iter().any(|g| g["tipo"] == "quantomo" && g["peso"].as_f64().unwrap() < 0.5));
    let sellado = quantomos::sellar(&conn, Some(proto.id), "el archivo cita", 8).unwrap();
    assert_eq!(sellado.estado, "sellado");
    assert!(quantomos::sellar(&conn, None, "peso", 13).is_err());
    let otra = quantomos::sellar(&conn, Some(sellado.id), "el archivo cita mejor", 9).unwrap();
    assert_eq!(otra.id, sellado.id);
    assert_eq!(otra.peso, Some(9));
    assert_eq!(quantomos::listar(&conn).unwrap().len(), 1);
    let propuesta = quantomos::proponer(&conn, "el archivo cita de nuevo", Some(sellado.id)).unwrap();
    assert_eq!(propuesta.padre_id, Some(sellado.id));
    assert_eq!(propuesta.estado, "propuesta");
    let aceptada = quantomos::superar(&conn, propuesta.id).unwrap();
    assert_eq!(aceptada.estado, "sellado");
    assert_eq!(aceptada.peso, Some(9));
    assert_eq!(quantomos::listar(&conn).unwrap().iter().find(|q| q.id == sellado.id).unwrap().estado, "superado");
    let suelto = quantomos::crear(&conn, "un proto suelto").unwrap();
    assert!(quantomos::descartar(&conn, suelto.id, &json!({})).is_err());
    let descartado = quantomos::descartar(&conn, suelto.id, &json!({"confirmado": true})).unwrap();
    assert_eq!(descartado.id, suelto.id);
    assert_eq!(descartado.estado, "descartado");

    recordar(&ruta, "Meta uno", "meta").unwrap();
    recordar(&ruta, "Meta dos", "meta").unwrap();
    recordar(&ruta, "Meta tres", "meta").unwrap();
    recordar(&ruta, "Meta cuatro", "meta").unwrap();
    recordar(&ruta, "Meta cinco", "meta").unwrap();
    recordar(&ruta, "Meta seis", "meta").unwrap();
    recordar(&ruta, "Meta siete", "meta").unwrap();
    recordar(&ruta, "Meta ocho", "meta").unwrap();
    drop(conn);
    let lunes = chrono::Local.with_ymd_and_hms(2026, 11, 23, 9, 0, 0).single().unwrap();
    rutinas_en(&ruta, lunes.timestamp_millis()).unwrap();
    let primarias = misiones::listar(&conectar(&ruta).unwrap()).unwrap().into_iter().filter(|m| m.nivel == "primaria").count();
    assert_eq!(primarias, 6);

    let conn = conectar(&ruta).unwrap();
    let run = misiones::plantilla_oficina(&conn).unwrap();
    assert_eq!(run.nombre, "Mañana oficina");
    assert_eq!(run.bandas, 15);
    let minutos: Vec<i64> = {
        let mut stmt = conn.prepare("SELECT minutos FROM bandas WHERE run_id = ?1").unwrap();
        stmt.query_map([run.id], |f| f.get(0)).unwrap().map(|r| r.unwrap()).collect()
    };
    assert!(minutos.iter().all(|m| *m == 12));
    let propia = misiones::disenar_run(&conn, "Lectura", 20, 2).unwrap();
    assert_eq!(propia.nombre, "Lectura");
    let mision = misiones::fijar(&conn, "primaria", "Medir").unwrap();
    assert!(misiones::progreso(&conn, mision.id, 101).is_err());
    assert_eq!(misiones::progreso(&conn, mision.id, 40).unwrap().progreso, 40);
    let side = misiones::side_con_disparador(&conn, "Llamar", "al cerrar el día").unwrap();
    assert_eq!(misiones::side_con_disparador(&conn, "Llamar", "al cerrar el día").unwrap().id, side.id);
    let cita = misiones::fijar(&conn, "secundaria", "Reunión a las 15").unwrap();
    assert!(!cita.titulo.contains("15"));
    let detalle: String = conn.query_row("SELECT COALESCE(detalle, '') FROM misiones WHERE id = ?1", [cita.id], |f| f.get(0)).unwrap();
    assert!(detalle.contains("15"));
    let disparada = misiones::side_con_disparador(&conn, "Comprar pan", "cuando pase por la panaderia").unwrap();
    let tocadas = misiones::marcar_disparos(&conn, "hoy paso por la panaderia del barrio").unwrap();
    assert!(tocadas.contains(&disparada.id));
    assert!(misiones::reporte(&conn, true).unwrap().contains("Lectura"));
    drop(conn);

    assert_eq!(liga::nivel(0), 1);
    assert_eq!(liga::nivel(50), 2);
    assert_eq!(liga::nivel(200), 3);
    assert_eq!(liga::nivel(450), 4);
    assert_eq!(liga::nivel(800), 5);
    assert_eq!(liga::nivel(1250), 6);
    let mut mapa = std::collections::HashMap::new();
    mapa.insert("BUSCADOR".into(), "modelo-a,modelo-b".into());
    assert_eq!(liga::cadena_de("buscador", &mapa), "modelo-a,modelo-b");
    assert!(nan::modelos_de(Some("a,b")) == vec!["a".to_string(), "b".to_string()]);
    let conn = conectar(&ruta).unwrap();
    for (clase, url) in [
        ("crawler", "https://ejemplo.test/nota"),
        ("extractor", "sacar el titulo"),
        ("vectorizador", "vector"),
        ("auditor", "mirar"),
        ("ejecutivo", "hacer"),
    ] {
        liga::forjar(&conn, clase, None).unwrap();
        liga::publicar(&conn, clase, url, None).unwrap();
    }
    liga::tick(&conn).unwrap();
    drop(conn);
    let hechas: i64 = conectar(&ruta).unwrap().query_row(
        "SELECT COUNT(*) FROM tareas WHERE estado = 'hecha' AND clase != 'buscador'",
        [],
        |f| f.get(0),
    ).unwrap();
    assert!(hechas >= 5);
    liga::forjar(&conectar(&ruta).unwrap(), "buscador", None).unwrap();
    liga::forjar(&conectar(&ruta).unwrap(), "buscador", None).unwrap();
    liga::forjar(&conectar(&ruta).unwrap(), "buscador", None).unwrap();
    liga::forjar(&conectar(&ruta).unwrap(), "buscador", None).unwrap();
    assert!(liga::forjar(&conectar(&ruta).unwrap(), "buscador", None).is_ok());
    let conn = conectar(&ruta).unwrap();
    conn.execute(
        "INSERT INTO ajustes (clave, valor) VALUES ('tokens_dia_max', '10') ON CONFLICT(clave) DO UPDATE SET valor = excluded.valor",
        [],
    )
    .unwrap();
    liga::anotar_gasto(&conn, 50).unwrap();
    drop(conn);
    let limitado = liga::forjar(&conectar(&ruta).unwrap(), "buscador", None).unwrap();
    liga::publicar(&conectar(&ruta).unwrap(), "buscador", "otro quinoto", Some("corpus")).unwrap();
    let eventos = liga::tick(&conectar(&ruta).unwrap()).unwrap();
    assert!(eventos.iter().any(|e| e.tipo == "tope"));
    let estado: String = conectar(&ruta)
        .unwrap()
        .query_row("SELECT estado FROM tareas WHERE estado != 'hecha' ORDER BY id DESC LIMIT 1", [], |f| f.get(0))
        .unwrap();
    assert_eq!(estado, "asignada");
    let racha: i64 = conectar(&ruta)
        .unwrap()
        .query_row("SELECT racha_fallos FROM agentes WHERE id = ?1", [&limitado.id], |f| f.get(0))
        .unwrap();
    assert_eq!(racha, 0);
    let conn = conectar(&ruta).unwrap();
    assert!(liga::fijar_motor(&conn, "BUS-0001", "funcion:no").is_err());
    liga::fijar_motor(&conn, "BUS-0001", "llm").unwrap();
    let _ = std::fs::remove_file(&ruta);
}

#[test]
fn los_organos_hacen_lo_que_la_web_hacia() {
    let ruta = espacio();
    let conn = conectar(&ruta).unwrap();
    let (id, tipo) = captura::clasificar(&conn, "gasté 10 en cafe", "frase").unwrap();
    assert_eq!(tipo, "gasto");
    let movs: i64 = conn.query_row("SELECT COUNT(*) FROM movimientos", [], |f| f.get(0)).unwrap();
    assert_eq!(movs, 1);
    captura::deshacer(&conn, id).unwrap();
    let movs: i64 = conn.query_row("SELECT COUNT(*) FROM movimientos", [], |f| f.get(0)).unwrap();
    assert_eq!(movs, 0);
    assert_eq!(captura::encolar_youtube(&conn, "https://ejemplo.test/v").unwrap(), captura::encolar_youtube(&conn, "https://ejemplo.test/v").unwrap());
    servidor::latido(&ruta).unwrap();
    let intentos: i64 = conn.query_row("SELECT intentos FROM youtube_cola", [], |f| f.get(0)).unwrap();
    assert_eq!(intentos, 1);
    assert!(captura::censo_canal(&conn, "canal", &json!({})).is_err());
    captura::censo_canal(&conn, "canal", &json!({"confirmado": true})).unwrap();
    let (mensaje, destino) = captura::puerta(&conn, "telegram", "link", "https://ejemplo.test/nota").unwrap();
    assert_eq!(destino, "corpus");
    captura::responder(&conn, mensaje, "era otro link").unwrap();

    let a = ingerir(&ruta, "A", "el puente de la criba", "propia").unwrap();
    let b = ingerir(&ruta, "B", "version nueva", "propia").unwrap();
    criba::votar(&conn, a.id, 8).unwrap();
    assert_eq!(criba::heredar(&conn, b.id, a.id).unwrap(), Some(8));
    let una = ingerir(&ruta, "Hermanas", "texto uno de la criba", "investigacion").unwrap();
    let dos = ingerir(&ruta, "Hermanas", "texto dos de la criba", "investigacion").unwrap();
    criba::votar(&conn, una.id, 7).unwrap();
    let heredado: Option<i64> = conn.query_row("SELECT peso FROM corpus WHERE id = ?1", [dos.id], |f| f.get(0)).unwrap();
    assert_eq!(heredado, Some(7));
    criba::deshacer_ultima(&conn, una.id).unwrap();
    let vuelto: Option<i64> = conn.query_row("SELECT peso FROM corpus WHERE id = ?1", [una.id], |f| f.get(0)).unwrap();
    assert!(vuelto.is_none());
    let carta = quantomos::crear(&conn, "la mano juega esto").unwrap();
    criba::jugar(&conn, carta.id, "peso", Some(4)).unwrap();
    criba::jugar(&conn, carta.id, "choca", None).unwrap();
    let jugadas: i64 = conn.query_row("SELECT COUNT(*) FROM mano_jugadas WHERE quantomo_id = ?1", [carta.id], |f| f.get(0)).unwrap();
    assert_eq!(jugadas, 2);
    let mano = criba::mano(
        &conn,
        &["uno largo".into(), "dos largo".into(), "tres largo".into(), "cuatro puente largo".into(), "cinco puente largo".into()],
        &[1, 12, 3, 4, 5],
    ).unwrap();
    assert!(!mano["choques"].as_array().unwrap().is_empty());
    assert!(!mano["puentes"].as_array().unwrap().is_empty());
    let hip = criba::hipotesis(&conn, "si camino", "duermo", "camino", 1).unwrap();
    assert_eq!(criba::veredicto(&conn, hip).unwrap(), "abierta");
    vitalidad::registro(&conn, &crate::fecha_local(), "camino", "1").unwrap();
    assert_eq!(criba::veredicto(&conn, hip).unwrap(), "cumplida");
    let frases: Vec<String> = (1..=72).map(|n| format!("frase {n}")).collect();
    let ejes: Vec<String> = (1..=6).map(|n| format!("eje {n}")).collect();
    let criba = criba::criba72_crear(&conn, "Polar", &ejes, &frases).unwrap();
    for i in 1..=72 {
        criba::criba72_votar(&conn, criba, i, 1).unwrap();
    }
    let lectura = criba::criba72_cerrar(&conn, criba).unwrap();
    assert!(lectura.contains('¿'));
    assert!(!lectura.to_lowercase().contains("diagnostico"));
    let exportada = criba::criba72_exportar(&conn, criba).unwrap();
    assert!(exportada.contains("otra IA"));

    assert!(biblioteca::explorar(&conn, "web", "x", "http://127.0.0.1/a", false).is_err());
    assert!(biblioteca::explorar(&conn, "web", "x", "http://10.0.0.2/a", false).is_err());
    assert!(biblioteca::explorar(&conn, "github", "deprocast", "", false).is_ok());
    let cerca = ingerir(&ruta, "Cerca", "quinoto dulce de archivo", "propia").unwrap();
    let lejos = ingerir(&ruta, "Lejos", "otra cosa distinta", "propia").unwrap();
    biblioteca::vectorizar(&conn, cerca.id).unwrap();
    biblioteca::vectorizar(&conn, lejos.id).unwrap();
    let halladas = biblioteca::buscar_hibrido(&conn, "quinoto dulce").unwrap();
    assert_eq!(halladas[0].id, cerca.id);
    biblioteca::pasaje(&conn, cerca.id, "el quinoto").unwrap();
    let mes = crate::fecha_local().chars().take(7).collect::<String>();
    assert!(biblioteca::destilar_mes(&conn, &mes).unwrap().contains("quinoto"));
    crate::alta_entidad(&ruta, "persona", "Ana").unwrap();
    crate::alta_entidad(&ruta, "persona", "Luis").unwrap();
    let ana = crate::listar_entidades(&ruta).unwrap().into_iter().find(|e| e.nombre == "Ana").unwrap();
    let luis = crate::listar_entidades(&ruta).unwrap().into_iter().find(|e| e.nombre == "Luis").unwrap();
    let gen = ingerir(&ruta, "Maquina", "Ana y Luis en lo generado", "generada").unwrap();
    crate::vincular_entidad(&ruta, ana.id, gen.id).unwrap();
    crate::vincular_entidad(&ruta, luis.id, gen.id).unwrap();
    let (nodos, aristas) = biblioteca::grafo(&conn).unwrap();
    assert_eq!(aristas, 0);
    let propia = ingerir(&ruta, "Juntos", "Ana y Luis en la voz", "propia").unwrap();
    crate::vincular_entidad(&ruta, ana.id, propia.id).unwrap();
    crate::vincular_entidad(&ruta, luis.id, propia.id).unwrap();
    let (nodos, aristas) = biblioteca::grafo(&conn).unwrap();
    assert!(nodos >= 2 && aristas >= 1);
    assert_eq!(biblioteca::preguntar(&conn, "zzzz-no-esta").unwrap(), "No está en las fuentes.");
    assert!(biblioteca::preguntar(&conn, "quinoto").unwrap().contains("[#"));
    let dom = biblioteca::dominio(&conn, "Mate").unwrap();
    biblioteca::tarjeta(&conn, dom, "frente", "dorso").unwrap();
    let tarjeta: i64 = conn.query_row("SELECT id FROM tarjetas", [], |f| f.get(0)).unwrap();
    assert_eq!(biblioteca::examen(&conn, dom, &[(tarjeta, "dorso".into())]).unwrap(), (1, 1));
    biblioteca::construir_pagina(&conn, 1).unwrap();
    let cuerpo: String = conn.query_row("SELECT cuerpo FROM paginas WHERE numero = 1", [], |f| f.get(0)).unwrap();
    assert!(cuerpo.contains("01 · Captura · Input·Cuerpo"));
    let nombre: String = conn.query_row("SELECT nombre FROM paginas WHERE numero = 1", [], |f| f.get(0)).unwrap();
    assert!(nombre.is_empty());
    biblioteca::nombrar_pagina(&conn, 1, "La puerta").unwrap();
    biblioteca::construir_pagina(&conn, 1).unwrap();
    let nombre: String = conn.query_row("SELECT nombre FROM paginas WHERE numero = 1", [], |f| f.get(0)).unwrap();
    assert_eq!(nombre, "La puerta");
    assert!(geometria::celda(0).is_err() && geometria::celda(73).is_err());
    assert_eq!(geometria::celda(72).unwrap().dominio, "Vitalidad");

    ingerir(&ruta, "Nivel I", "Tomo té.", "propia").unwrap();
    ingerir(&ruta, "Maquina", "Soy astronauta.", "generada").unwrap();
    let capa = profundidad::gemelo(&conn).unwrap();
    assert!(capa.contains("No puedo predecir"));
    misiones::disenar_run(&conn, "Lectura gemela", 20, 1).unwrap();
    let capa = profundidad::gemelo(&conn).unwrap();
    assert!(capa.contains("Lectura gemela"));
    assert!(!capa.contains("astronauta"));
    let persona = profundidad::persona(&conn, "Ana", "amiga").unwrap();
    profundidad::corregir_persona(&conn, persona, "colega").unwrap();
    let anterior: String = conn.query_row("SELECT anterior FROM personas WHERE id = ?1", [persona], |f| f.get(0)).unwrap();
    assert_eq!(anterior, "amiga");
    let fallo = profundidad::fallo(&conn, "llegué tarde").unwrap();
    profundidad::fallo(&conn, "llegué tarde").unwrap();
    assert_eq!(profundidad::repetidos(&conn).unwrap().len(), 1);
    profundidad::proponer_prueba(&conn, fallo, "salir antes").unwrap();
    vitalidad::sonar(&conn, "el mismo puente", "").unwrap();
    vitalidad::sonar(&conn, "el mismo puente", "").unwrap();
    assert!(profundidad::podar_suenos(&conn).unwrap() >= 1);
    let sueno: i64 = conn.query_row("SELECT id FROM suenos ORDER BY id LIMIT 1", [], |f| f.get(0)).unwrap();
    assert!(profundidad::sellar_sueno(&conn, sueno, &json!({})).is_err());
    let estado: String = conn.query_row("SELECT estado FROM suenos WHERE id = ?1", [sueno], |f| f.get(0)).unwrap();
    assert_ne!(estado, "sellado");
    profundidad::sellar_sueno(&conn, sueno, &json!({"confirmado": true})).unwrap();
    let fragua = profundidad::fragua_proponer(&conn, "Port", "pasar el doctor a Rust").unwrap();
    assert!(profundidad::fragua_aplicar(&conn, fragua, &json!({"confirmado": true})).is_err());
    assert!(!profundidad::fragua_cerrar(&conn, fragua, &format!("Fragua #{fragua} aplicada")).unwrap());
    assert!(profundidad::fragua_cerrar(&conn, fragua, &format!("Fragua #{fragua}")).unwrap());
    profundidad::verificar(&conn).unwrap();
    conn.execute("DELETE FROM taxonomia WHERE familia = 'clase_liga' AND valor = 'buscador'", []).unwrap();
    assert!(profundidad::verificar(&conn).is_err());

    territorio::brujula(&conn, "2026-11-22", "ayer", "agenda").unwrap();
    territorio::brujula(&conn, "2026-11-23", "hoy", "agenda").unwrap();
    let hoy = territorio::del_dia(&conn, "2026-11-23").unwrap();
    assert!(hoy.iter().any(|l| l.contains("hoy")));
    assert!(hoy.iter().all(|l| !l.contains("ayer")));
    crate::guardar_calendario(&ruta, "BEGIN:VCALENDAR\nBEGIN:VEVENT\nDTSTART:20261123T090000\nSUMMARY:Trabajo\nEND:VEVENT\nEND:VCALENDAR\n").unwrap();
    let run = misiones::disenar_run(&conn, "Después del trabajo", 30, 1).unwrap();
    territorio::acomodar(&conn, run.id, "2026-11-23", 9 * 60).unwrap();
    let inicio: i64 = conn.query_row("SELECT inicio_min FROM bandas WHERE run_id = ?1", [run.id], |f| f.get(0)).unwrap();
    assert_eq!(inicio, 9 * 60 + 5);
    territorio::evento(&conn, "2026-11-24", "Feriado", "", 0, true, "", "").unwrap();
    let libre = misiones::disenar_run(&conn, "Dia libre", 30, 1).unwrap();
    territorio::acomodar(&conn, libre.id, "2026-11-24", 9 * 60).unwrap();
    let quieto: i64 = conn.query_row("SELECT inicio_min FROM bandas WHERE run_id = ?1", [libre.id], |f| f.get(0)).unwrap();
    assert_eq!(quieto, 9 * 60);
    assert!(territorio::directo_anotar(&conn, "sin sesión").is_err());
    territorio::directo_abrir(&conn, "Pantalla").unwrap();
    territorio::directo_anotar(&conn, "lo intencional").unwrap();
    territorio::uso(&conn, "2026-11-23", 10, 20, 30, 40).unwrap();
    territorio::lugar(&conn, "Casa", "casa", "Sur", None, None).unwrap();
    territorio::lugar(&conn, "Plaza", "plaza", "Sur", None, None).unwrap();
    assert_eq!(territorio::mapamundi(&conn).unwrap()[0].1, 2);
    territorio::programar(&conn, 9_000_000_000_000, "mañana").unwrap();
    territorio::programar(&conn, 1, "pasado").unwrap();
    let pendientes = territorio::pendientes(&conn, 10).unwrap();
    assert!(pendientes.iter().any(|p| p == "mañana"));
    assert!(pendientes.iter().all(|p| p != "pasado"));

    finanzas::movimiento(&conn, "2026-11-23", "gasto", "10", "cafe", "mano").unwrap();
    finanzas::movimiento(&conn, "2026-11-23", "gasto", "10", "cafe", "mano").unwrap();
    let cafes: i64 = conn.query_row("SELECT COUNT(*) FROM movimientos WHERE detalle = 'cafe'", [], |f| f.get(0)).unwrap();
    assert_eq!(cafes, 1);
    let nuevos = finanzas::importar_csv(&conn, "fecha,monto,detalle\n2026-11-23,10,cafe\n2026-11-23,4,pan\n").unwrap();
    assert_eq!(nuevos, 1);
    assert!(finanzas::proponer(&conn, "caja", "5000", "demasiado").is_err());
    let asiento = finanzas::proponer(&conn, "caja", "20", "libros").unwrap();
    assert!(finanzas::firmar(&conn, asiento, &json!({})).is_err());
    let antes: i64 = conn.query_row("SELECT COUNT(*) FROM movimientos", [], |f| f.get(0)).unwrap();
    finanzas::firmar(&conn, asiento, &json!({"confirmado": true})).unwrap();
    let despues: i64 = conn.query_row("SELECT COUNT(*) FROM movimientos", [], |f| f.get(0)).unwrap();
    assert_eq!(antes, despues);
    let estado: String = conn.query_row("SELECT estado FROM tesoro_asientos WHERE id = ?1", [asiento], |f| f.get(0)).unwrap();
    assert_eq!(estado, "firmado");
    finanzas::benchmark(&conn, "a", 1.0).unwrap();
    finanzas::benchmark(&conn, "b", 3.0).unwrap();
    assert_eq!(finanzas::recomendar(&conn).unwrap().as_deref(), Some("b"));

    vitalidad::sonar(&conn, "un río", "calma").unwrap();
    assert!(vitalidad::interpretar(&conn, 1, false).unwrap().contains("No interpreto"));
    assert!(vitalidad::capsula(&conn, "clip.mp4", false).is_err());
    vitalidad::capsula(&conn, "clip.mp4", true).unwrap();
    vitalidad::voz(&conn, "Lautaro", "hola").unwrap();
    assert!(vitalidad::logos(&conn, "fiscal", "iva").unwrap().starts_with("No hay fuente"));
    vitalidad::fuente_logos(&conn, "fiscal", "la norma 1").unwrap();
    assert!(vitalidad::logos(&conn, "fiscal", "iva").unwrap().contains("norma 1"));
    assert!(vitalidad::logos_forjar(&conn, "laboral", &json!({})).is_err());
    vitalidad::logos_forjar(&conn, "laboral", &json!({"confirmado": true})).unwrap();
    assert!(vitalidad::gmail_borrar().is_err());
    assert!(vitalidad::gmail_enviar().is_err());
    let cuenta = vitalidad::cuenta(&conn, "gmail", "lautaro").unwrap();
    let volcado = cuenta.to_string();
    assert!(!volcado.contains("token"));

    let servicio = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("deprocast.service");
    let unidad = std::fs::read_to_string(servicio).unwrap();
    assert!(unidad.contains("Restart=always"));
    assert!(unidad.contains("127.0.0.1"));
    let pedido = servidor::Pedido {
        metodo: "POST".into(),
        camino: "/v1/decir".into(),
        cuerpo: json!({"texto": "una nota corta"}).to_string(),
        acepta_stream: true,
        clave: String::new(),
        exige_clave: false,
    };
    let respuesta = servidor::responder(&ruta, &pedido);
    assert!(respuesta.cuerpo.contains("data:"));
    let negado = servidor::responder(&ruta, &servidor::Pedido {
        metodo: "GET".into(),
        camino: "/v1/doctor".into(),
        cuerpo: String::new(),
        acepta_stream: false,
        clave: String::new(),
        exige_clave: true,
    });
    assert_eq!(negado.estado, 401);
    assert!(servidor::exige_clave("0.0.0.0"));
    drop(conn);
    crate::fijar_nan(&ruta, "nan-clave-de-export").unwrap();
    let conn = conectar(&ruta).unwrap();
    let exportado = temporal();
    respaldo::exportar(&conn, &exportado, None).unwrap();
    let crudo = std::fs::read_to_string(&exportado).unwrap();
    assert!(!crudo.contains("nan-clave-de-export"));
    drop(conn);
    assert!(respaldo::restaurar(&ruta, &exportado, false).is_err());
    let destino = temporal();
    respaldo::mudar(&ruta, &destino, false).unwrap();
    assert_eq!(abrir(&destino).unwrap().creador, crate::NOMBRE_CREADOR);
    assert!(respaldo::mudar(&ruta, &destino, false).is_err());
    let _ = std::fs::remove_file(&ruta);
    let _ = std::fs::remove_file(&destino);
    let _ = std::fs::remove_file(&exportado);
}
