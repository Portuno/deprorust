//! Una sola puerta para el chat, el CLI, el MCP y la cara.

use std::path::Path;

use rusqlite::Connection;
use serde_json::{json, Value};

use crate::{
    aire, biblioteca, captura, chiwt, clima, conectar, corpus, criba, criba_red, doctor, finanzas, infra, liga, memoria, misiones,
    pedido, pipeline, profundidad, quantomos, respaldo, rutinas, territorio, validar, vista, vitalidad, Error, Result,
};

pub fn ejecutar_en(ruta: &Path, accion: &str, args: &Value) -> Result<Value> {
    if accion == "doctor" {
        return doctor::revisar(ruta);
    }
    let conn = conectar(ruta)?;
    let valor = ejecutar(&conn, accion, args)?;
    if accion == "resolver" {
        if let Some(id) = valor.get("id").and_then(Value::as_i64) {
            if valor.get("estado").and_then(Value::as_str) == Some("hecha") {
                validar::cerrar(&conn, id)?;
            }
        }
    }
    Ok(valor)
}

pub fn ejecutar(conn: &Connection, accion: &str, args: &Value) -> Result<Value> {
    let texto = pedido::texto(args, "texto");
    let titulo = pedido::texto(args, "titulo");
    match accion {
        "ver" => vista::ver(conn, &pedido::texto(args, "espacio")),
        "bandeja" => Ok(validar::bandeja(conn)?),
        "resolver" => resolver(conn, args),
        "aceptar_recuerdo" => {
            let tipo = pedido::texto(args, "tipo");
            let tipo = if tipo.is_empty() { "hecho" } else { &tipo };
            Ok(serde_json::to_value(memoria::recordar(conn, &texto, tipo, None)?).unwrap_or(json!({})))
        }
        "anotar_prueba" => Ok(json!({
            "id": profundidad::proponer_prueba(
                conn,
                pedido::entero(args, "fallo_id").or_else(|| pedido::entero(args, "id")).unwrap_or(0),
                &if texto.is_empty() { pedido::texto(args, "prueba") } else { texto.clone() },
            )?
        })),
        "juntar_suenos" => Ok(json!({"propuestas": profundidad::podar_suenos(conn)?})),
        "puente_sueno" => Ok(json!({
            "id": profundidad::puente_sueno(
                conn,
                pedido::entero(args, "a").unwrap_or(0),
                pedido::entero(args, "b").unwrap_or(0),
            )?
        })),
        "ver_fragua" => Ok(json!({
            "abiertas": textos_fragua(conn)?,
        })),
        "sellar_quantomo" => Ok(serde_json::to_value(quantomos::sellar(conn, pedido::entero(args, "id"), &texto, pedido::entero(args, "peso").unwrap_or(0))?).unwrap_or(json!({}))),
        "crear_quantomo" => Ok(serde_json::to_value(quantomos::crear(conn, &texto)?).unwrap_or(json!({}))),
        "proponer_quantomo" => Ok(serde_json::to_value(quantomos::proponer(conn, &texto, pedido::entero(args, "padre"))?).unwrap_or(json!({}))),
        "superar_quantomo" => Ok(serde_json::to_value(quantomos::superar(conn, pedido::entero(args, "id").unwrap_or(0))?).unwrap_or(json!({}))),
        "descartar_quantomo" => Ok(serde_json::to_value(quantomos::descartar(conn, pedido::entero(args, "id").unwrap_or(0), args)?).unwrap_or(json!({}))),
        "ver_quantomos" => Ok(json!({"quantomos": quantomos::listar(conn)?})),
        "fijar_tipo" => Ok(serde_json::to_value(pipeline::fijar_tipo(conn, pedido::entero(args, "id").unwrap_or(0), &pedido::texto(args, "tipo"))?).unwrap_or(json!({}))),
        "avanzar_pieza" => Ok(json!({"estado": pipeline::avanzar(conn, pedido::entero(args, "id").unwrap_or(0))?})),
        "cargar" => Ok(json!({"piezas": pipeline::cargar(conn, &pedido::texto(args, "origen"), &pedido::texto(args, "tipo"), &titulo, &texto)?})),
        "deshacer_carga" => {
            validar::exigir(conn, "deshacer_carga", args)?;
            pipeline::deshacer(conn, pedido::entero(args, "id").unwrap_or(0))?;
            Ok(json!({"deshecha": true}))
        }
        "progreso" => Ok(serde_json::to_value(misiones::progreso(conn, pedido::entero(args, "id").unwrap_or(0), pedido::entero(args, "valor").unwrap_or(0))?).unwrap_or(json!({}))),
        "side" => Ok(serde_json::to_value(misiones::side_con_disparador(conn, &titulo, pedido::texto(args, "disparador").as_str())?).unwrap_or(json!({}))),
        "disenar_run" => Ok(serde_json::to_value(misiones::disenar_run(conn, &titulo, pedido::entero(args, "minutos").unwrap_or(0), pedido::entero(args, "bandas").unwrap_or(0))?).unwrap_or(json!({}))),
        "plantilla_oficina" => Ok(serde_json::to_value(misiones::plantilla_oficina(conn)?).unwrap_or(json!({}))),
        "reporte" => Ok(json!({"texto": misiones::reporte(conn, args.get("cierre").and_then(Value::as_bool).unwrap_or(false))?})),
        "acomodar_run" => {
            territorio::acomodar(conn, pedido::entero(args, "id").unwrap_or(0), &pedido::texto(args, "fecha"), pedido::entero(args, "inicio").unwrap_or(0))?;
            Ok(json!({"acomodada": true}))
        }
        "editar_rutina" => {
            let activa = args.get("activa").and_then(Value::as_bool);
            rutinas::editar(conn, &pedido::texto(args, "id"), args.get("hora").and_then(Value::as_str), args.get("dias").and_then(Value::as_str), activa)?;
            Ok(json!({"editada": true}))
        }
        "apagar_rutina" => {
            rutinas::apagar(conn, &pedido::texto(args, "id"))?;
            Ok(json!({"apagada": true}))
        }
        "fijar_motor" => {
            liga::fijar_motor(conn, &pedido::texto(args, "id"), &pedido::texto(args, "motor"))?;
            Ok(json!({"motor": pedido::texto(args, "motor")}))
        }
        "vacantes" => Ok(liga::vacantes(conn)?),
        "cadena" => Ok(json!({"cadena": liga::cadena(&pedido::texto(args, "clase"))})),
        "hoja" => Ok(json!({"id": captura::hoja(conn, &texto, &pedido::texto(args, "origen"))?})),
        "tanda" => Ok(json!({"id": captura::tanda(conn, &texto)?})),
        "clasificar_captura" => {
            let (id, tipo) = captura::clasificar(conn, &texto, &{
                let o = pedido::texto(args, "origen");
                if o.is_empty() { "frase".into() } else { o }
            })?;
            Ok(json!({"id": id, "tipo": tipo}))
        }
        "deshacer_captura" => {
            validar::exigir(conn, "deshacer_captura", args)?;
            captura::deshacer(conn, pedido::entero(args, "id").unwrap_or(0))?;
            Ok(json!({"deshecha": true}))
        }
        "youtube_encolar" => Ok(json!({"id": captura::encolar_youtube(conn, &pedido::texto(args, "url"))?})),
        "youtube_tick" => Ok(json!({"hechos": captura::tick_youtube(conn)?})),
        "youtube_censo" => Ok(json!({"id": captura::censo_canal(conn, &texto, args)?})),
        "musica" => Ok(json!({"id": captura::musica(conn, &pedido::texto(args, "origen"), &titulo)?})),
        "puerta" => {
            let (id, destino) = captura::puerta(conn, &pedido::texto(args, "canal"), &pedido::texto(args, "tipo"), &texto)?;
            Ok(json!({"id": id, "destino": destino}))
        }
        "puerta_responder" => {
            captura::responder(conn, pedido::entero(args, "id").unwrap_or(0), &texto)?;
            Ok(json!({"corregido": true}))
        }
        "votar" => Ok(json!({"id": criba::votar(conn, pedido::entero(args, "id").unwrap_or(0), pedido::entero(args, "peso").unwrap_or(0))?})),
        "heredar_voto" => Ok(json!({"peso": criba::heredar(conn, pedido::entero(args, "nueva").unwrap_or(0), pedido::entero(args, "vieja").unwrap_or(0))?})),
        "descartar_pieza" => {
            validar::exigir(conn, "descartar_pieza", args)?;
            criba::descartar(conn, pedido::entero(args, "id").unwrap_or(0))?;
            Ok(json!({"descartada": true}))
        }
        "mano" => {
            if let Some(id) = pedido::entero(args, "quantomo") {
                let peso = pedido::entero(args, "peso");
                let jugada = criba::jugar(conn, id, &pedido::texto(args, "gesto"), peso)?;
                Ok(json!({"id": jugada}))
            } else {
                criba::mano(conn, &lista(args, "frases"), &enteros(args, "pesos"))
            }
        }
        "hipotesis" => Ok(json!({"id": criba::hipotesis(conn, &pedido::texto(args, "condicion"), &pedido::texto(args, "resultado"), &pedido::texto(args, "metrica"), pedido::entero(args, "umbral").unwrap_or(1))?})),
        "veredicto" => Ok(json!({"estado": criba::veredicto(conn, pedido::entero(args, "id").unwrap_or(0))?})),
        "criba72" => Ok(json!({"id": criba::criba72_crear(conn, &titulo, &lista(args, "ejes"), &lista(args, "frases"))?})),
        "criba72_votar" => {
            criba::criba72_votar(conn, pedido::entero(args, "id").unwrap_or(0), pedido::entero(args, "indice").unwrap_or(0), pedido::entero(args, "peso").unwrap_or(0))?;
            Ok(json!({"votado": true}))
        }
        "criba72_cerrar" => Ok(json!({"lectura": criba::criba72_cerrar(conn, pedido::entero(args, "id").unwrap_or(0))?})),
        "criba72_exportar" => Ok(json!({"texto": criba::criba72_exportar(conn, pedido::entero(args, "id").unwrap_or(0))?})),
        "explorar" => Ok(json!({"id": biblioteca::explorar(conn, &pedido::texto(args, "fuente"), &pedido::texto(args, "consulta"), &pedido::texto(args, "url"), args.get("traer").and_then(Value::as_bool).unwrap_or(false))?})),
        "vectorizar" => {
            biblioteca::vectorizar(conn, pedido::entero(args, "id").unwrap_or(0))?;
            Ok(json!({"vector": true}))
        }
        "buscar_hibrido" => Ok(json!({"piezas": biblioteca::buscar_hibrido(conn, &pedido::texto(args, "consulta"))?})),
        "pasaje" => Ok(json!({"id": biblioteca::pasaje(conn, pedido::entero(args, "id").unwrap_or(0), &texto)?})),
        "destilar" => Ok(json!({"texto": biblioteca::destilar_mes(conn, &pedido::texto(args, "mes"))?})),
        "grafo" => {
            let (nodos, aristas) = biblioteca::grafo(conn)?;
            Ok(json!({"nodos": nodos, "aristas": aristas}))
        }
        "cuaderno" => Ok(json!({"id": biblioteca::cuaderno(conn, &titulo)?})),
        "preguntar" => Ok(json!({"texto": biblioteca::preguntar(conn, &texto)?})),
        "dominio" => Ok(json!({"id": biblioteca::dominio(conn, &titulo)?})),
        "clase_academia" => Ok(json!({"id": biblioteca::clase(conn, pedido::entero(args, "dominio").unwrap_or(0), &titulo)?})),
        "tarjeta" => Ok(json!({"id": biblioteca::tarjeta(conn, pedido::entero(args, "dominio").unwrap_or(0), &pedido::texto(args, "frente"), &pedido::texto(args, "dorso"))?})),
        "examen" => {
            let pares = args.get("respuestas").and_then(Value::as_array).map(|lista| {
                lista.iter().filter_map(|v| Some((v.get("id")?.as_i64()?, pedido::texto(v, "texto")))).collect::<Vec<_>>()
            }).unwrap_or_default();
            let (bien, total) = biblioteca::examen(conn, pedido::entero(args, "dominio").unwrap_or(0), &pares)?;
            Ok(json!({"bien": bien, "total": total}))
        }
        "idioma" => Ok(json!({"id": biblioteca::idioma(conn, &pedido::texto(args, "codigo"), &titulo)?})),
        "obra" => Ok(json!({"id": biblioteca::obra(conn, &titulo, &pedido::texto(args, "autor"))?})),
        "estudiar" => {
            biblioteca::estudiar(conn, pedido::entero(args, "id").unwrap_or(0), &texto)?;
            Ok(json!({"estudio": true}))
        }
        "artefacto" => Ok(json!({"id": biblioteca::artefacto(conn, &titulo, &pedido::texto(args, "tipo"), &pedido::texto(args, "ruta"))?})),
        "producir" => Ok(json!({"estado": biblioteca::producir(conn, pedido::entero(args, "id").unwrap_or(0))?})),
        "prensa" => Ok(json!({"id": biblioteca::prensa(conn, &pedido::texto(args, "original"), &texto, &pedido::texto(args, "tema"), &pedido::texto(args, "territorio"))?})),
        "marcar_prensa" => {
            biblioteca::marcar_prensa(conn, pedido::entero(args, "id").unwrap_or(0), args.get("importa").and_then(Value::as_bool).unwrap_or(true))?;
            Ok(json!({"marcada": true}))
        }
        "observatorio" => Ok(json!({"id": biblioteca::observatorio(conn, &titulo, &texto)?})),
        "feed" => Ok(json!({"id": biblioteca::feed(conn, &titulo, &pedido::texto(args, "fuente"))?})),
        "radar" => Ok(json!({"id": biblioteca::radar(conn, &texto, &pedido::texto(args, "fuente"))?})),
        "campana" => Ok(json!({"id": biblioteca::campana(conn, &titulo)?})),
        "construir_pagina" => Ok(json!({"cuerpo": biblioteca::construir_pagina(conn, pedido::entero(args, "numero").unwrap_or(0))?})),
        "nombrar_pagina" => {
            biblioteca::nombrar_pagina(conn, pedido::entero(args, "numero").unwrap_or(0), &titulo)?;
            Ok(json!({"nombrada": true}))
        }
        "persona" => Ok(json!({"id": profundidad::persona(conn, &titulo, &texto)?})),
        "corregir_persona" => {
            profundidad::corregir_persona(conn, pedido::entero(args, "id").unwrap_or(0), &texto)?;
            Ok(json!({"corregida": true}))
        }
        "fallo" => Ok(json!({"id": profundidad::fallo(conn, &texto)?})),
        "repetidos" => Ok(json!({"fallos": profundidad::repetidos(conn)?})),
        "proponer_prueba" => Ok(json!({"id": profundidad::proponer_prueba(conn, pedido::entero(args, "id").unwrap_or(0), &texto)?})),
        "podar_suenos" => Ok(json!({"propuestas": profundidad::podar_suenos(conn)?})),
        "puente_sueno" => Ok(json!({"id": profundidad::puente_sueno(conn, pedido::entero(args, "a").unwrap_or(0), pedido::entero(args, "b").unwrap_or(0))?})),
        "sellar_sueno" => {
            profundidad::sellar_sueno(conn, pedido::entero(args, "id").unwrap_or(0), args)?;
            Ok(json!({"sellado": true}))
        }
        "fragua_proponer" => Ok(json!({"id": profundidad::fragua_proponer(conn, &titulo, &texto)?})),
        "fragua_aplicar" => {
            profundidad::fragua_aplicar(conn, pedido::entero(args, "id").unwrap_or(0), args)?;
            Ok(json!({"aplicada": false}))
        }
        "fragua_cerrar" => Ok(json!({"cerrada": profundidad::fragua_cerrar(conn, pedido::entero(args, "id").unwrap_or(0), &texto)?})),
        "gemelo" => Ok(json!({"texto": profundidad::gemelo(conn)?})),
        "yo" => Ok(json!({"texto": profundidad::yo(conn)?})),
        "taxonomia" => {
            profundidad::verificar(conn)?;
            Ok(json!({"ok": true, "entradas": profundidad::fuentes().len()}))
        }
        "brujula" => Ok(json!({"id": territorio::brujula(conn, &pedido::texto(args, "fecha"), &texto, &pedido::texto(args, "fuente"))?})),
        "brujula_hoy" => Ok(json!({"lineas": territorio::del_dia(conn, &pedido::texto(args, "fecha"))?})),
        "evento" => Ok(json!({"id": territorio::evento(conn, &pedido::texto(args, "fecha"), &titulo, &pedido::texto(args, "hora"), pedido::entero(args, "minutos").unwrap_or(60), args.get("todo_el_dia").and_then(Value::as_bool).unwrap_or(false), &pedido::texto(args, "regla"), &pedido::texto(args, "zona"))?})),
        "guardar_token_google" => {
            territorio::guardar_token(conn, &pedido::texto(args, "token"))?;
            Ok(json!({"google": true}))
        }
        "lugar" => Ok(json!({"id": territorio::lugar(conn, &titulo, &pedido::texto(args, "tipo"), &pedido::texto(args, "region"), args.get("lat").and_then(Value::as_f64), args.get("lon").and_then(Value::as_f64))?})),
        "infra_catalogo" => infra::catalogo(conn, &infra::clon_pedido(args)),
        "infra_capa" => infra::capa(&infra::clon_pedido(args), &infra::id_pedido(args)),
        "infra_mundo" => Ok(infra::mundo()),
        "infra_muestra" => infra::muestra(),
        "clima" => clima::consultar(conn, &clima::consulta_de(args), false),
        "tiempo" => clima::consultar(conn, &clima::consulta_de(args), true),
        "chiwt_estado" => Ok(chiwt::estado()),
        "chiwt_listar" => chiwt::listar(conn),
        "chiwt_remoto" => chiwt::listar_remoto(),
        "chiwt_ver" => chiwt::ver_remoto(&id_chiwt(args)),
        "chiwt_crear" => {
            let creado = chiwt::crear_remoto(&if titulo.is_empty() { texto.clone() } else { titulo.clone() })?;
            if let Some(id) = creado
                .pointer("/project/id")
                .or_else(|| creado.get("id"))
                .and_then(Value::as_str)
            {
                let nombre = creado
                    .pointer("/project/name")
                    .or_else(|| creado.get("name"))
                    .and_then(Value::as_str)
                    .unwrap_or(id);
                let _ = chiwt::vincular(conn, id, nombre, "creado desde Deprocast");
            }
            Ok(creado)
        }
        "chiwt_vincular" => chiwt::vincular(
            conn,
            &id_chiwt(args),
            &if titulo.is_empty() { texto.clone() } else { titulo.clone() },
            &pedido::texto(args, "nota"),
        ),
        "chiwt_prompt" => {
            let prompt = if texto.is_empty() {
                pedido::texto(args, "prompt")
            } else {
                texto.clone()
            };
            chiwt::prompt_remoto(&id_chiwt(args), &prompt)
        }
        "chiwt_livestream" => {
            let instruction = {
                let i = pedido::texto(args, "instruction");
                if i.is_empty() { texto.clone() } else { i }
            };
            chiwt::livestream_remoto(&id_chiwt(args), &pedido::texto(args, "lut"), &instruction)
        }
        "ubicar" => clima::ubicar(conn, &clima::consulta_de(args), &pedido::texto(args, "tipo")),
        "situar" => clima::situar(conn, pedido::entero(args, "id").unwrap_or(0)),
        "recorrido" => Ok(json!({"id": territorio::recorrido(conn, &titulo, &enteros(args, "lugares"))?})),
        "mapamundi" => Ok(json!({"regiones": territorio::mapamundi(conn)?})),
        "directo_abrir" => Ok(json!({"id": territorio::directo_abrir(conn, &titulo)?})),
        "directo_anotar" => {
            territorio::directo_anotar(conn, &texto)?;
            Ok(json!({"anotado": true}))
        }
        "directo_cerrar" => {
            territorio::directo_cerrar(conn)?;
            Ok(json!({"cerrado": true}))
        }
        "uso" => {
            territorio::uso(conn, &pedido::texto(args, "fecha"), pedido::entero(args, "hablo").unwrap_or(0), pedido::entero(args, "escucho").unwrap_or(0), pedido::entero(args, "camino").unwrap_or(0), pedido::entero(args, "quieto").unwrap_or(0))?;
            Ok(json!({"uso": true}))
        }
        "programar" => Ok(json!({"id": territorio::programar(conn, pedido::entero(args, "cuando").unwrap_or(0), &texto)?})),
        "programados" => Ok(json!({"items": territorio::pendientes(conn, pedido::entero(args, "ahora").unwrap_or(0))?})),
        "linea" => Ok(json!({"items": territorio::linea(conn)?})),
        "movimiento" => Ok(json!({"id": finanzas::movimiento(conn, &pedido::texto(args, "fecha"), &pedido::texto(args, "tipo"), &pedido::texto(args, "monto"), &texto, &pedido::texto(args, "origen"))?})),
        "importar_extracto" => Ok(json!({"nuevos": finanzas::importar_csv(conn, &texto)?})),
        "plata_mes" => Ok(json!({"total": finanzas::mes(conn, &pedido::texto(args, "fecha"))?})),
        "tesoro_cuenta" => Ok(json!({"id": finanzas::cuenta(conn, &titulo, &pedido::texto(args, "tipo"))?})),
        "tesoro_proponer" => Ok(json!({"id": finanzas::proponer(conn, &titulo, &pedido::texto(args, "monto"), &texto)?})),
        "tesoro_firmar" => {
            finanzas::firmar(conn, pedido::entero(args, "id").unwrap_or(0), args)?;
            Ok(json!({"firmado": true, "movido": false}))
        }
        "compra" => Ok(json!({"id": finanzas::compra(conn, &texto)?})),
        "reserva" => Ok(json!({"id": finanzas::reserva(conn, &texto, &pedido::texto(args, "cuando"))?})),
        "aviso_pago" => Ok(json!({"id": finanzas::aviso(conn, &texto, &pedido::texto(args, "vence"))?})),
        "benchmark" => Ok(json!({"id": finanzas::benchmark(conn, &pedido::texto(args, "modelo"), args.get("puntaje").and_then(Value::as_f64).unwrap_or(0.0))?})),
        "recomendar_modelo" => Ok(json!({"modelo": finanzas::recomendar(conn)?})),
        "salud" => Ok(json!({"id": vitalidad::registro(conn, &pedido::texto(args, "fecha"), &pedido::texto(args, "tipo"), &texto)?})),
        "habito" => Ok(json!({"id": vitalidad::habito(conn, &titulo)?})),
        "sonar" => Ok(json!({"id": vitalidad::sonar(conn, &texto, &pedido::texto(args, "emociones"))?})),
        "interpretar" => Ok(json!({"texto": vitalidad::interpretar(conn, pedido::entero(args, "id").unwrap_or(0), args.get("pedido").and_then(Value::as_bool).unwrap_or(false))?})),
        "capsula" => Ok(json!({"id": vitalidad::capsula(conn, &pedido::texto(args, "ruta"), args.get("consentimiento").and_then(Value::as_bool).unwrap_or(false))?})),
        "voz" => Ok(json!({"id": vitalidad::voz(conn, &pedido::texto(args, "hablante"), &texto)?})),
        "logos_fuente" => Ok(json!({"id": vitalidad::fuente_logos(conn, &pedido::texto(args, "rubro"), &texto)?})),
        "logos" => Ok(json!({"texto": vitalidad::logos(conn, &pedido::texto(args, "rubro"), &texto)?})),
        "logos_forjar" => Ok(json!({"id": vitalidad::logos_forjar(conn, &pedido::texto(args, "rubro"), args)?})),
        "gmail_regla" => Ok(json!({"id": vitalidad::gmail_regla(conn, &texto)?})),
        "gmail_borrar" => {
            vitalidad::gmail_borrar()?;
            Ok(json!({}))
        }
        "gmail_enviar" => {
            vitalidad::gmail_enviar()?;
            Ok(json!({}))
        }
        "cuenta_red" => Ok(json!({"id": vitalidad::cuenta(conn, &pedido::texto(args, "red"), &titulo)?})),
        "criba_extraer" => Ok(json!({
            "id": criba_red::extraer(conn, &pedido::texto(args, "red"), &pedido::texto(args, "usuario"), &pedido::texto(args, "url"), &texto, &pedido::texto(args, "fecha"))?
        })),
        "criba_votar" => Ok(serde_json::to_value(criba_red::votar(
            conn,
            pedido::entero(args, "id").unwrap_or(0),
            pedido::entero(args, "peso").unwrap_or(0),
            &pedido::texto(args, "quien"),
            &pedido::texto(args, "gesto"),
            &pedido::texto(args, "lista"),
            &pedido::texto(args, "dicho"),
        )?).unwrap_or(json!({}))),
        "criba_notar" => {
            let proyecto = pedido::texto(args, "proyecto");
            let proyecto = if proyecto.is_empty() { None } else { Some(proyecto.as_str()) };
            Ok(json!({
                "id": criba_red::notar(conn, pedido::entero(args, "id").unwrap_or(0), &texto, pedido::entero(args, "entidad"), proyecto)?
            }))
        }
        "criba_jornada" => criba_red::jornada(conn, &pedido::texto(args, "fecha")),
        "compartir" => compartir(conn, &texto, &pedido::texto(args, "url")),
        "tema" => {
            let tema = if pedido::texto(args, "tema") == "claro" { "claro" } else { "oscuro" };
            conn.execute(
                "INSERT INTO ajustes (clave, valor) VALUES ('tema', ?1) ON CONFLICT(clave) DO UPDATE SET valor = excluded.valor",
                [tema],
            )?;
            Ok(json!({"tema": tema}))
        }
        "ver_tema" => {
            let tema: String = conn.query_row("SELECT valor FROM ajustes WHERE clave = 'tema'", [], |f| f.get(0)).unwrap_or_else(|_| "oscuro".into());
            Ok(json!({"tema": tema}))
        }
        "listar_mcp_ajenos" | "anotar_mcp_ajeno" | "estudiar_mcp_ajeno" | "usar_mcp_ajeno" => {
            crate::mcp_ajeno::desde_pedido(conn, accion, args)
        }
        "tv_buscar" => crate::televisor::buscar(conn),
        "tv_conectar" => crate::televisor::conectar(conn, &pedido::texto(args, "nombre"), pedido::entero(args, "id")),
        "tv_ver" => crate::televisor::ver(conn),
        "tv_estado" => crate::televisor::estado(conn),
        "tv_reproducir" => crate::televisor::reproducir(conn, &pedido::texto(args, "url"), &pedido::texto(args, "archivo")),
        "tv_parar" => crate::televisor::parar(conn),
        "tv_streamear" => crate::televisor::streamear(
            conn,
            pedido::entero(args, "id"),
            pedido::entero(args, "x").unwrap_or(0),
            pedido::entero(args, "y").unwrap_or(0),
            pedido::entero(args, "ancho").unwrap_or(0),
            pedido::entero(args, "alto").unwrap_or(0),
            matches!(pedido::texto(args, "puntero").as_str(), "si" | "sí" | "1"),
        ),
        "aire" => aire::panorama(conn),
        "aire_orden" => Ok(json!({"texto": aire::desde_frase(conn, &texto)?})),
        "aire_radio" => aire::anotar_radio(conn, &nombrado(args), &pedido::texto(args, "clase")),
        "aire_bluetooth" => aire::anotar_bluetooth(conn, &nombrado(args), &pedido::texto(args, "perfil")),
        "aire_enlazar" => aire::enlazar(conn, &nombrado(args)),
        "aire_soltar" => aire::soltar(conn, &nombrado(args)),
        "aire_banda" => aire::anotar_banda(
            conn,
            &nombrado(args),
            &pedido::texto(args, "desde"),
            &pedido::texto(args, "hasta"),
            &pedido::texto(args, "uso"),
            pedido::entero(args, "potencia").unwrap_or(0),
        ),
        "aire_frecuencia" => aire::anotar_frecuencia(
            conn,
            &nombrado(args),
            &pedido::texto(args, "hz"),
            &pedido::texto(args, "modo"),
            pedido::entero(args, "ancho"),
        ),
        "aire_mover" => aire::mover(conn, &nombrado(args), &pedido::texto(args, "hz")),
        "aire_retirar" => aire::retirar(conn, &nombrado(args)),
        "aire_wifi" => aire::anotar_wifi(conn, &pedido::texto(args, "canal")),
        "aire_escuchar" => aire::sesion(conn, &radio_de(args), &pedido::texto(args, "frecuencia"), "recepcion", ""),
        "aire_emitir" => {
            aire::sesion(conn, &radio_de(args), &pedido::texto(args, "frecuencia"), "emision", &pedido::texto(args, "convivir"))
        }
        "aire_callar" => aire::callar(conn),
        "aire_cerrar" => aire::cerrar(conn, &radio_de(args)),
        otro => Err(Error(format!("No existe la acción {otro}."))),
    }
}

fn resolver(conn: &Connection, args: &Value) -> Result<Value> {
    if let Some(tipo) = args.get("tipo").and_then(Value::as_str) {
        let id = pedido::entero(args, "id").ok_or_else(|| Error("Falta el id de la bandeja.".into()))?;
        let accion = if args.get("aceptar").and_then(Value::as_bool) == Some(false) || pedido::texto(args, "accion") == "descartar" {
            "descartar"
        } else if pedido::texto(args, "accion") == "aceptar" || pedido::si(args) || args.get("aceptar").and_then(Value::as_bool) != Some(false) {
            "aceptar"
        } else {
            "descartar"
        };
        return validar::resolver_tipo(conn, tipo, id, accion, &pedido::texto(args, "texto"));
    }
    let id = pedido::entero(args, "id").ok_or_else(|| Error("Falta el id de la bandeja.".into()))?;
    let aceptar = match args.get("aceptar") {
        Some(Value::Bool(v)) => *v,
        Some(Value::String(s)) => s != "no",
        None => pedido::si(args),
        _ => false,
    };
    let tomada = validar::tomar(conn, id, aceptar)?;
    if !tomada.seguir {
        return Ok(json!({"id": id, "estado": "descartada"}));
    }
    let hecho = ejecutar(conn, &tomada.accion, &tomada.args);
    match hecho {
        Ok(valor) => {
            validar::cerrar(conn, id)?;
            Ok(json!({"id": id, "estado": "hecha", "resultado": valor}))
        }
        Err(error) => Err(error),
    }
}

fn id_chiwt(args: &Value) -> String {
    let id = pedido::texto(args, "project_id");
    if id.is_empty() {
        pedido::texto(args, "id")
    } else {
        id
    }
}

fn textos_fragua(conn: &Connection) -> Result<Vec<Value>> {
    let mut stmt = conn.prepare(
        "SELECT id, titulo, estado, substr(plan, 1, 200) FROM fragua WHERE estado = 'abierta' ORDER BY id DESC LIMIT 20",
    )?;
    let filas = stmt.query_map([], |fila| {
        Ok(json!({
            "id": fila.get::<_, i64>(0)?,
            "titulo": fila.get::<_, String>(1)?,
            "estado": fila.get::<_, String>(2)?,
            "plan": fila.get::<_, String>(3)?,
        }))
    })?;
    let mut out = Vec::new();
    for fila in filas {
        out.push(fila?);
    }
    Ok(out)
}

fn compartir(conn: &Connection, texto: &str, url: &str) -> Result<Value> {
    let cuerpo = if !url.trim().is_empty() { url.trim() } else { texto.trim() };
    if cuerpo.is_empty() {
        return Err(Error("No hay nada para compartir.".into()));
    }
    let pieza = corpus::ingerir(conn, "Compartido", cuerpo, "primaria")?;
    let comentario = format!("Entró al archivo: {} [#{}].", pieza.titulo, pieza.id);
    conn.execute(
        "INSERT INTO mensajes (conversacion_id, rol, texto, creado_en) SELECT id, 'mastropiero', ?1, ?2 FROM conversaciones ORDER BY id LIMIT 1",
        rusqlite::params![comentario, crate::ahora_ms()],
    )?;
    Ok(json!({"pieza": pieza.id, "comentario": comentario}))
}

fn nombrado(args: &Value) -> String {
    let nombre = pedido::texto(args, "nombre");
    if nombre.is_empty() {
        pedido::texto(args, "titulo")
    } else {
        nombre
    }
}

fn radio_de(args: &Value) -> String {
    let radio = pedido::texto(args, "radio");
    if radio.is_empty() {
        nombrado(args)
    } else {
        radio
    }
}

fn lista(args: &Value, clave: &str) -> Vec<String> {
    args.get(clave)
        .and_then(Value::as_array)
        .map(|lista| lista.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

fn enteros(args: &Value, clave: &str) -> Vec<i64> {
    args.get(clave)
        .and_then(Value::as_array)
        .map(|lista| lista.iter().filter_map(|v| v.as_i64()).collect())
        .unwrap_or_default()
}

pub fn catalogo() -> Vec<Value> {
    let mut out = Vec::new();
    for (nombre, familia, descripcion) in [
        ("ver_quantomos", "leer", "Lista los quántomos y su linaje."),
        ("ver", "leer", "Abre un espacio de la cara."),
        ("bandeja", "leer", "Lo que espera un sí."),
        ("buscar_hibrido", "leer", "Busca en el archivo con FTS5 y, si hay vectores, coseno."),
        ("preguntar", "leer", "Pregunta a un cuaderno. Si no está en las fuentes, lo dice."),
        ("logos", "leer", "Consulta Logos. Si no hay norma del rubro, lo dice antes."),
        ("gemelo", "leer", "La predicción de la mañana. A la noche se califica."),
        ("plata_mes", "leer", "La plata del mes."),
        ("recomendar_modelo", "leer", "Recomienda un modelo. No lo rota solo."),
        ("sellar_quantomo", "actuar", "Sella un quántomo con peso 1 a 12. El linaje no se pisa."),
        ("disenar_run", "actuar", "Diseña una run. Mañana oficina es solo la plantilla."),
        ("plantilla_oficina", "actuar", "La plantilla de fábrica: 3 horas, 15 bandas de 12 minutos."),
        ("clasificar_captura", "actuar", "Una frase o una foto se vuelve comida, ejercicio, sueño, peso, gasto, ingreso, aprendizaje o manuscrito."),
        ("youtube_encolar", "actuar", "Encola un video. La transcripción reintenta."),
        ("youtube_tick", "actuar", "Procesa un video de la cola: baja subtítulos con yt-dlp y los guarda."),
        ("puerta", "actuar", "Entra texto, foto, audio o link por Telegram o WhatsApp."),
        ("mano", "actuar", "La Mano juega un quántomo: peso, descartar o choca."),
        ("explorar", "actuar", "Explora una fuente pública. Nunca localhost ni una IP privada."),
        ("sonar", "actuar", "Anota un sueño con emociones, sin interpretar."),
        ("movimiento", "actuar", "Anota un gasto o un ingreso."),
        ("tesoro_proponer", "actuar", "Propone un asiento. No mueve plata."),
        ("fragua_proponer", "actuar", "Propone un plan sobre este repo Rust. No lo aplica."),
        ("descartar_quantomo", "destruir", "Descarta un quántomo. Solo con confirmado."),
        ("deshacer_carga", "destruir", "Deshace una carga. Solo con confirmado."),
        ("deshacer_captura", "destruir", "Deshace una captura. Solo con confirmado."),
        ("tesoro_firmar", "destruir", "Firma un asiento. No mueve la plata. Solo con confirmado."),
        ("sellar_sueno", "destruir", "Sella un sueño. Solo con confirmado."),
        ("fragua_aplicar", "destruir", "No se aplica sola."),
        ("gmail_borrar", "destruir", "No borra correo."),
        ("gmail_enviar", "destruir", "No envía correo."),
        ("youtube_censo", "destruir", "Censo de un canal. Solo con un sí."),
        ("logos_forjar", "destruir", "Forja un Logos. Solo con un sí."),
        ("listar_mcp_ajenos", "leer", "Los MCP ajenos anotados y las herramientas ya estudiadas."),
        ("estudiar_mcp_ajeno", "actuar", "Pide la lista de un MCP ajeno ya anotado y la guarda en el archivo, sin la URL ni el comando."),
        ("usar_mcp_ajeno", "actuar", "Llama una herramienta de un MCP ajeno ya estudiado. Si no es de solo lectura, queda en la bandeja."),
        ("aire_orden", "actuar", "Orden al aire. El texto es la frase completa: radio, bluetooth, enlazar, soltar, banda, frecuencia, mover, retirar, wifi, escuchar, emitir, cerrar, callar o aire. Emitir solo entra en una banda de emisión. En el 2.4, con bluetooth de audio, le o serial enlazado, la frase termina en callar."),
        ("tv_buscar", "leer", "Busca teles DLNA en la red de casa."),
        ("tv_ver", "leer", "La tele que quedó conectada, sin volver a buscar."),
        ("tv_estado", "leer", "Pregunta a la tele conectada si está reproduciendo."),
        ("tv_conectar", "actuar", "Conecta la tele de cerca. Si hay varias, hace falta el nombre o el id."),
        ("tv_reproducir", "actuar", "Pasa un enlace http(s) o un archivo local a la tele conectada."),
        ("tv_parar", "actuar", "Frena la tele conectada y cierra el puente del archivo."),
        ("tv_streamear", "actuar", "La tele mira la ventana entera de Deprocast, en vivo. Hace falta x, y, ancho y alto."),
        ("infra_catalogo", "leer", "Índice de OpenInfraES: organismo, licencia, fecha y hueco. No copia la geometría. Si el clon no está, lo dice y no inventa cifras."),
        ("infra_capa", "leer", "Ficha de una capa. El nombre va en capa. Sale del catálogo del clon, o de una fuente mundial."),
        ("infra_mundo", "leer", "Fuentes que ya cubren más que España, con licencia y hueco. Sin conteo si no hay fecha."),
        ("infra_muestra", "leer", "Cinco sismos recientes de EMSC, en memoria. No se escriben."),
        ("clima", "leer", "Parte meteorológico completo: ahora, el día, doce horas y siete días. Sin texto, donde se percibe al usuario. Con texto, ese lugar. Las cifras salen del parte."),
        ("tiempo", "leer", "Hora local y el mismo parte completo. Sin texto, donde se percibe al usuario. Con texto, ese lugar."),
        ("ver_fragua", "leer", "Planes abiertos de la Fragua."),
        ("anotar_prueba", "actuar", "Propone una prueba para un fallo. Usa fallo_id o id y el texto de la prueba."),
        ("juntar_suenos", "actuar", "Busca sueños repetidos y deja propuestas en la bandeja."),
        ("puente_sueno", "actuar", "Propone un puente entre dos sueños (a y b) que citan piezas."),
        ("chiwt_estado", "leer", "Si el servidor Chiwt responde en CHIWT_BASE o 127.0.0.1:8787."),
        ("chiwt_listar", "leer", "Vínculos Chiwt guardados en el espacio y estado del servidor."),
        ("chiwt_remoto", "leer", "Proyectos Chiwt en el servidor local."),
        ("chiwt_ver", "leer", "Un proyecto Chiwt por project_id."),
        ("chiwt_crear", "actuar", "Crea un proyecto en Chiwt y lo vincula. titulo o texto = nombre."),
        ("chiwt_vincular", "actuar", "Anota un project_id de Chiwt en el espacio."),
        ("chiwt_prompt", "actuar", "Manda un prompt creativo a un proyecto Chiwt. project_id + texto."),
        ("chiwt_livestream", "actuar", "Aplica look de livestream en Chiwt. project_id; lut e instruction opcionales."),
    ] {
        out.push(json!({
            "type": "function",
            "familia": familia,
            "function": {
                "name": nombre,
                "description": descripcion,
                "parameters": {
                    "type": "object",
                    "properties": {
                        "texto": {"type": "string"},
                        "capa": {"type": "string"},
                        "clon": {"type": "string"},
                        "titulo": {"type": "string"},
                        "nombre": {"type": "string"},
                        "herramienta": {"type": "string"},
                        "url": {"type": "string"},
                        "comando": {"type": "string"},
                        "id": {"type": "integer"},
                        "confirmado": {"type": "boolean"}
                    }
                }
            }
        }));
    }
    out
}
