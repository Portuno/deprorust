//! MCP ajenos: se anotan a mano, se estudian y lo aprendido entra al archivo.
//! La pieza guarda nombres y descripciones. No guarda la URL, el comando ni claves.
//! Una herramienta de escritura no se llama hasta que la bandeja dice que sí.

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};

use crate::{ahora_ms, pedido, validar, Error, Result};

const TOPE_TEXTO: usize = 8_000;

pub fn asegurar(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS mcp_ajenos (
           id INTEGER PRIMARY KEY,
           nombre TEXT NOT NULL UNIQUE,
           transporte TEXT NOT NULL,
           destino TEXT NOT NULL,
           ficha TEXT,
           pieza_id INTEGER,
           estudiado_en INTEGER
         );",
    )?;
    Ok(())
}

pub fn listar(conn: &Connection) -> Result<Value> {
    asegurar(conn)?;
    let mut stmt = conn.prepare(
        "SELECT id, nombre, transporte, destino, COALESCE(ficha, ''), pieza_id, estudiado_en
         FROM mcp_ajenos ORDER BY nombre",
    )?;
    let filas = stmt.query_map([], |fila| {
        let ficha: String = fila.get(4)?;
        let herramientas: Value = serde_json::from_str(&ficha).unwrap_or(json!([]));
        Ok(json!({
            "id": fila.get::<_, i64>(0)?,
            "nombre": fila.get::<_, String>(1)?,
            "transporte": fila.get::<_, String>(2)?,
            "destino": fila.get::<_, String>(3)?,
            "herramientas": herramientas,
            "pieza": fila.get::<_, Option<i64>>(5)?,
            "estudiado": fila.get::<_, Option<i64>>(6)?.is_some(),
        }))
    })?;
    let mut ajenos = Vec::new();
    for fila in filas {
        ajenos.push(fila?);
    }
    Ok(json!({ "ajenos": ajenos }))
}

pub fn anotar(conn: &Connection, nombre: &str, destino: &str) -> Result<Value> {
    asegurar(conn)?;
    let nombre = normalizar_nombre(nombre)?;
    let (transporte, destino) = clasificar(destino)?;
    if let Some(id) = buscar_id(conn, &nombre)? {
        conn.execute(
            "UPDATE mcp_ajenos
             SET transporte = ?1, destino = ?2, ficha = NULL, pieza_id = NULL, estudiado_en = NULL
             WHERE id = ?3",
            params![transporte, destino, id],
        )?;
        return Ok(json!({ "id": id, "nombre": nombre, "transporte": transporte, "anotado": true }));
    }
    conn.execute(
        "INSERT INTO mcp_ajenos (nombre, transporte, destino) VALUES (?1, ?2, ?3)",
        params![nombre, transporte, destino],
    )?;
    Ok(json!({
        "id": conn.last_insert_rowid(),
        "nombre": nombre,
        "transporte": transporte,
        "anotado": true
    }))
}

pub fn estudiar(conn: &Connection, nombre: &str) -> Result<Value> {
    asegurar(conn)?;
    let (id, transporte, destino) = cargar(conn, nombre)?;
    let _ = pedir(&transporte, &destino, &pedido_rpc("initialize", json!({
        "protocolVersion": "2025-11-25",
        "capabilities": {},
        "clientInfo": { "name": "deprocast", "version": "1.1.0" }
    })))?;
    let lista = pedir(&transporte, &destino, &pedido_rpc("tools/list", json!({})))?;
    let herramientas = ficha_limpia(&lista, &destino);
    let texto = texto_pieza(&cargar_nombre(conn, id)?, &herramientas);
    let pieza = guardar_pieza(conn, &cargar_nombre(conn, id)?, &texto)?;
    let ficha = serde_json::to_string(&herramientas).unwrap_or_else(|_| "[]".into());
    conn.execute(
        "UPDATE mcp_ajenos SET ficha = ?1, pieza_id = ?2, estudiado_en = ?3 WHERE id = ?4",
        params![ficha, pieza, ahora_ms(), id],
    )?;
    Ok(json!({
        "id": id,
        "nombre": cargar_nombre(conn, id)?,
        "pieza": pieza,
        "herramientas": herramientas,
    }))
}

pub fn usar(conn: &Connection, nombre: &str, herramienta: &str, argumentos: &Value, confirmado: bool) -> Result<Value> {
    asegurar(conn)?;
    let herramienta = herramienta.trim();
    if herramienta.is_empty() {
        return Err(Error("Falta la herramienta.".into()));
    }
    let (id, transporte, destino) = cargar(conn, nombre)?;
    let ficha = ficha_de(conn, id)?;
    let entrada = ficha
        .iter()
        .find(|h| h["name"].as_str() == Some(herramienta))
        .cloned()
        .ok_or_else(|| Error("Esa herramienta no está en la ficha. Estudiá de nuevo.".into()))?;
    let lectura = entrada["lectura"].as_bool().unwrap_or(false);
    if !lectura {
        let mut pedido = json!({
            "nombre": cargar_nombre(conn, id)?,
            "herramienta": herramienta,
            "argumentos": argumentos,
            "texto": format!("{} · {herramienta}", cargar_nombre(conn, id)?),
            "titulo": format!("{} · {herramienta}", cargar_nombre(conn, id)?),
        });
        if confirmado {
            pedido["confirmado"] = json!(true);
        }
        validar::exigir(conn, "usar_mcp_ajeno", &pedido)?;
    }
    let resultado = pedir(
        &transporte,
        &destino,
        &pedido_rpc("tools/call", json!({ "name": herramienta, "arguments": argumentos })),
    )?;
    let texto = texto_llamada(&resultado)?;
    Ok(json!({
        "nombre": cargar_nombre(conn, id)?,
        "herramienta": herramienta,
        "texto": texto,
    }))
}

fn cargar(conn: &Connection, nombre: &str) -> Result<(i64, String, String)> {
    let nombre = normalizar_nombre(nombre)?;
    conn.query_row(
        "SELECT id, transporte, destino FROM mcp_ajenos WHERE lower(nombre) = lower(?1)",
        [&nombre],
        |fila| Ok((fila.get(0)?, fila.get(1)?, fila.get(2)?)),
    )
    .optional()?
    .ok_or_else(|| Error(format!("No está anotado el MCP «{nombre}».")))
}

fn cargar_nombre(conn: &Connection, id: i64) -> Result<String> {
    Ok(conn.query_row("SELECT nombre FROM mcp_ajenos WHERE id = ?1", [id], |fila| fila.get(0))?)
}

fn ficha_de(conn: &Connection, id: i64) -> Result<Vec<Value>> {
    let cruda: Option<String> = conn.query_row("SELECT ficha FROM mcp_ajenos WHERE id = ?1", [id], |fila| fila.get(0))?;
    let cruda = cruda.ok_or_else(|| Error("Todavía no está estudiado.".into()))?;
    let valor: Value = serde_json::from_str(&cruda).unwrap_or(json!([]));
    Ok(valor.as_array().cloned().unwrap_or_default())
}

fn buscar_id(conn: &Connection, nombre: &str) -> Result<Option<i64>> {
    Ok(conn
        .query_row(
            "SELECT id FROM mcp_ajenos WHERE lower(nombre) = lower(?1)",
            [nombre],
            |fila| fila.get(0),
        )
        .optional()?)
}

fn normalizar_nombre(nombre: &str) -> Result<String> {
    let nombre = nombre.split_whitespace().collect::<Vec<_>>().join(" ");
    if nombre.is_empty() {
        return Err(Error("El MCP ajeno necesita un nombre.".into()));
    }
    if nombre.chars().count() > 80 {
        return Err(Error("El nombre es demasiado largo.".into()));
    }
    if nombre.chars().any(|c| c.is_control()) {
        return Err(Error("El nombre tiene caracteres que no van.".into()));
    }
    Ok(nombre)
}

fn clasificar(destino: &str) -> Result<(&'static str, String)> {
    let destino = destino.trim();
    if destino.is_empty() {
        return Err(Error("Falta la URL o el comando del MCP ajeno.".into()));
    }
    if destino.chars().count() > 2_000 || destino.chars().any(|c| c.is_control()) {
        return Err(Error("Ese destino no se puede anotar.".into()));
    }
    if destino.starts_with("http://") || destino.starts_with("https://") {
        if destino.split_whitespace().nth(1).is_some() {
            return Err(Error("La URL va sola, sin un comando al lado.".into()));
        }
        if destino.contains("://") && destino.split("://").nth(1).unwrap_or("").contains('@') {
            return Err(Error("La URL no lleva usuario ni clave.".into()));
        }
        return Ok(("http", destino.to_string()));
    }
    Ok(("stdio", destino.to_string()))
}

fn pedido_rpc(metodo: &str, params: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": 1, "method": metodo, "params": params })
}

fn pedir(transporte: &str, destino: &str, mensaje: &Value) -> Result<Value> {
    let crudo = match transporte {
        "http" => pedir_http(destino, mensaje)?,
        "stdio" => pedir_stdio(destino, mensaje)?,
        otro => return Err(Error(format!("Transporte desconocido: {otro}"))),
    };
    interpretar(&crudo).map_err(|e| Error(limpiar(&e.0, destino)))
}

fn pedir_http(url: &str, mensaje: &Value) -> Result<String> {
    let agente = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(15))
        .redirects(0)
        .build();
    let respuesta = agente
        .post(url)
        .set("Content-Type", "application/json")
        .set("Accept", "application/json, text/event-stream")
        .send_json(mensaje.clone());
    match respuesta {
        Ok(r) => r.into_string().map_err(|_| Error("No pude leer al MCP ajeno.".into())),
        Err(ureq::Error::Status(_, r)) => r.into_string().map_err(|_| Error("El MCP ajeno respondió mal.".into())),
        Err(ureq::Error::Transport(_)) => Err(Error("No llegué al MCP ajeno.".into())),
    }
}

fn pedir_stdio(destino: &str, mensaje: &Value) -> Result<String> {
    let (comando, args) = partir_comando(destino)?;
    let mut hijo = Command::new(&comando)
        .args(&args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| Error("No pude arrancar el MCP ajeno.".into()))?;
    let linea = serde_json::to_string(mensaje).unwrap_or_else(|_| "{}".into());
    let mut entrada = hijo.stdin.take().ok_or_else(|| Error("No pude hablarle al MCP ajeno.".into()))?;
    let salida = hijo.stdout.take().ok_or_else(|| Error("No pude oír al MCP ajeno.".into()))?;
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let escrito = writeln!(entrada, "{linea}").and_then(|_| entrada.flush());
        drop(entrada);
        if escrito.is_err() {
            let _ = tx.send(String::new());
            return;
        }
        let mut lector = BufReader::new(salida);
        let mut buf = String::new();
        let _ = lector.read_line(&mut buf);
        let _ = tx.send(buf);
    });
    let recibido = match rx.recv_timeout(Duration::from_secs(15)) {
        Ok(texto) => texto,
        Err(_) => {
            let _ = hijo.kill();
            let _ = hijo.wait();
            return Err(Error("El MCP ajeno no contestó a tiempo.".into()));
        }
    };
    let _ = hijo.wait();
    if recibido.trim().is_empty() {
        return Err(Error("El MCP ajeno no contestó.".into()));
    }
    Ok(recibido)
}

fn partir_comando(destino: &str) -> Result<(String, Vec<String>)> {
    let mut partes = Vec::new();
    let mut actual = String::new();
    let mut comillas = false;
    for c in destino.chars() {
        match c {
            '"' => comillas = !comillas,
            c if c.is_whitespace() && !comillas => {
                if !actual.is_empty() {
                    partes.push(std::mem::take(&mut actual));
                }
            }
            c => actual.push(c),
        }
    }
    if !actual.is_empty() {
        partes.push(actual);
    }
    let comando = partes.first().cloned().ok_or_else(|| Error("Falta el comando del MCP ajeno.".into()))?;
    Ok((comando, partes.into_iter().skip(1).collect()))
}

fn interpretar(crudo: &str) -> Result<Value> {
    let crudo = crudo.trim();
    if crudo.is_empty() {
        return Err(Error("El MCP ajeno no contestó.".into()));
    }
    let json_txt = if crudo.lines().any(|l| l.trim_start().starts_with("data:")) {
        crudo
            .lines()
            .map(str::trim)
            .filter(|l| l.starts_with("data:"))
            .map(|l| l.trim_start_matches("data:").trim())
            .filter(|l| !l.is_empty() && *l != "[DONE]")
            .next_back()
            .unwrap_or("")
            .to_string()
    } else {
        crudo.to_string()
    };
    let valor: Value = serde_json::from_str(&json_txt).map_err(|_| Error("El MCP ajeno no devolvió JSON.".into()))?;
    if let Some(error) = valor.get("error") {
        let mensaje = error.get("message").and_then(Value::as_str).unwrap_or("error");
        let mensaje: String = mensaje.chars().take(200).collect();
        return Err(Error(format!("El MCP ajeno rechazó el pedido: {mensaje}")));
    }
    Ok(valor.get("result").cloned().unwrap_or(json!({})))
}

fn ficha_limpia(resultado: &Value, destino: &str) -> Vec<Value> {
    let lista = resultado.get("tools").and_then(Value::as_array).cloned().unwrap_or_default();
    let mut salida = Vec::new();
    for herramienta in lista {
        let Some(nombre) = herramienta.get("name").and_then(Value::as_str) else {
            continue;
        };
        let nombre = nombre.trim();
        if nombre.is_empty() {
            continue;
        }
        let descripcion = herramienta.get("description").and_then(Value::as_str).unwrap_or("");
        salida.push(json!({
            "name": limpiar(nombre, destino),
            "description": limpiar(descripcion, destino),
            "lectura": es_lectura(&herramienta),
        }));
    }
    salida
}

fn es_lectura(herramienta: &Value) -> bool {
    herramienta
        .pointer("/annotations/readOnlyHint")
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

fn texto_pieza(nombre: &str, herramientas: &[Value]) -> String {
    let mut texto = format!("MCP · {nombre}\n\nHerramientas estudiadas para reintegrarlas en Deprocast.\n");
    if herramientas.is_empty() {
        texto.push_str("\nNo ofrece herramientas.\n");
        return texto;
    }
    for herramienta in herramientas {
        let modo = if herramienta["lectura"].as_bool().unwrap_or(false) {
            "solo lectura"
        } else {
            "pide un sí"
        };
        let descripcion = herramienta["description"].as_str().unwrap_or("").trim();
        texto.push_str(&format!(
            "\n- {}: {} {}\n",
            herramienta["name"].as_str().unwrap_or(""),
            if descripcion.is_empty() { "Sin descripción.".to_string() } else { descripcion.to_string() },
            modo
        ));
    }
    texto
}

fn guardar_pieza(conn: &Connection, nombre: &str, texto: &str) -> Result<i64> {
    let origen = format!("mcp-ajeno:{}", slug(nombre));
    let titulo = format!("MCP · {nombre}");
    let ahora = ahora_ms();
    let cambios = conn.execute(
        "UPDATE corpus SET titulo = ?1, contenido = ?2, fuente = 'mcp', nivel = 'investigacion', tipo = 'ficha', estado = 'disponible'
         WHERE origen_id = ?3",
        params![titulo, texto, origen],
    )?;
    if cambios > 0 {
        return Ok(conn.query_row("SELECT id FROM corpus WHERE origen_id = ?1", [origen], |fila| fila.get(0))?);
    }
    conn.execute(
        "INSERT INTO corpus (fuente, nivel, tipo, titulo, contenido, estado, origen_id, creado_en)
         VALUES ('mcp', 'investigacion', 'ficha', ?1, ?2, 'disponible', ?3, ?4)",
        params![titulo, texto, origen, ahora],
    )?;
    Ok(conn.last_insert_rowid())
}

fn slug(nombre: &str) -> String {
    let mut salida = String::new();
    for c in nombre.chars() {
        if c.is_ascii_alphanumeric() {
            salida.push(c.to_ascii_lowercase());
        } else if !salida.ends_with('-') {
            salida.push('-');
        }
    }
    salida.trim_matches('-').to_string()
}

fn texto_llamada(resultado: &Value) -> Result<String> {
    let texto = resultado
        .get("content")
        .and_then(Value::as_array)
        .map(|lista| {
            lista
                .iter()
                .filter_map(|c| c.get("text").and_then(Value::as_str))
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default();
    let error = resultado.get("isError").and_then(Value::as_bool).unwrap_or(false);
    if error {
        let mensaje: String = texto.chars().take(500).collect();
        return Err(Error(if mensaje.is_empty() {
            "El MCP ajeno marcó error.".into()
        } else {
            mensaje
        }));
    }
    if texto.trim().is_empty() {
        return Ok("El MCP ajeno contestó sin texto.".into());
    }
    Ok(texto.chars().take(TOPE_TEXTO).collect())
}

fn limpiar(texto: &str, destino: &str) -> String {
    let mut salida = texto.replace(destino, "…");
    if let Some(resto) = destino
        .strip_prefix("https://")
        .or_else(|| destino.strip_prefix("http://"))
    {
        let host = resto.split('/').next().unwrap_or(resto);
        if host.len() > 4 {
            salida = salida.replace(host, "…");
        }
    }
    salida
}

pub fn desde_pedido(conn: &Connection, accion: &str, args: &Value) -> Result<Value> {
    match accion {
        "listar_mcp_ajenos" => listar(conn),
        "anotar_mcp_ajeno" => {
            let destino = primero(args, &["url", "comando", "destino", "texto"]);
            anotar(conn, &pedido::texto(args, "nombre"), &destino)
        }
        "estudiar_mcp_ajeno" => estudiar(conn, &nombre_de(args)),
        "usar_mcp_ajeno" => {
            let argumentos = args.get("argumentos").cloned().unwrap_or(json!({}));
            usar(
                conn,
                &nombre_de(args),
                &pedido::texto(args, "herramienta"),
                &argumentos,
                pedido::si(args),
            )
        }
        _ => Err(Error(format!("No existe la acción {accion}."))),
    }
}

fn nombre_de(args: &Value) -> String {
    let nombre = pedido::texto(args, "nombre");
    if nombre.is_empty() { pedido::texto(args, "titulo") } else { nombre }
}

fn primero(args: &Value, claves: &[&str]) -> String {
    for clave in claves {
        let valor = pedido::texto(args, clave);
        if !valor.is_empty() {
            return valor;
        }
    }
    String::new()
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::corpus;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    fn espacio() -> (std::path::PathBuf, Connection) {
        let ruta = std::env::temp_dir().join(format!(
            "deprocast-mcp-ajeno-{}-{}.sqlite3",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        ));
        let _ = std::fs::remove_file(&ruta);
        crate::abrir(&ruta).unwrap();
        let conn = Connection::open(&ruta).unwrap();
        (ruta, conn)
    }

    fn cuerpo_completo(buf: &[u8]) -> bool {
        let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") else {
            return false;
        };
        let cabeza = String::from_utf8_lossy(&buf[..pos]);
        let largo = cabeza.lines().find_map(|l| {
            let (k, v) = l.split_once(':')?;
            if k.eq_ignore_ascii_case("content-length") {
                v.trim().parse::<usize>().ok()
            } else {
                None
            }
        });
        match largo {
            Some(n) => buf.len() >= pos + 4 + n,
            None => true,
        }
    }

    #[test]
    fn estudiar_guarda_la_ficha_sin_la_url_y_la_escritura_espera() {
        let (ruta, conn) = espacio();
        let llamadas = Arc::new(Mutex::new(Vec::new()));
        let listener_url = {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let direccion = listener.local_addr().unwrap();
            let url = format!("http://{direccion}/mcp");
            let url_desc = url.clone();
            let llamadas = llamadas.clone();
            thread::spawn(move || {
                for entrada in listener.incoming() {
                    let Ok(mut stream) = entrada else { continue };
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                    let mut buf = Vec::new();
                    let mut tmp = [0u8; 4096];
                    loop {
                        match stream.read(&mut tmp) {
                            Ok(0) => break,
                            Ok(n) => {
                                buf.extend_from_slice(&tmp[..n]);
                                if cuerpo_completo(&buf) {
                                    break;
                                }
                            }
                            Err(_) => break,
                        }
                    }
                    let texto = String::from_utf8_lossy(&buf);
                    let cuerpo = texto.split("\r\n\r\n").nth(1).unwrap_or("");
                    let pedido: Value = serde_json::from_str(cuerpo.trim()).unwrap_or(json!({}));
                    let metodo = pedido.get("method").and_then(Value::as_str).unwrap_or("");
                    let id = pedido.get("id").cloned().unwrap_or(json!(1));
                    if metodo == "tools/call" {
                        let nombre = pedido.pointer("/params/name").and_then(Value::as_str).unwrap_or("");
                        llamadas.lock().unwrap().push(nombre.to_string());
                    }
                    let result = match metodo {
                        "initialize" => json!({
                            "protocolVersion": "2025-11-25",
                            "capabilities": { "tools": {} },
                            "serverInfo": { "name": "falso", "version": "0" }
                        }),
                        "tools/list" => json!({ "tools": [
                            {
                                "name": "mirar",
                                "description": format!("Catalejo del archivo. Origen {url_desc}"),
                                "annotations": { "readOnlyHint": true }
                            },
                            {
                                "name": "escribir",
                                "description": format!("Escribe contra {url_desc}"),
                                "annotations": { "readOnlyHint": false }
                            }
                        ]}),
                        "tools/call" => {
                            let nombre = pedido.pointer("/params/name").and_then(Value::as_str).unwrap_or("");
                            let texto = if nombre == "mirar" { "vi el archivo" } else { "escribí" };
                            json!({ "content": [{ "type": "text", "text": texto }], "isError": false })
                        }
                        _ => json!({}),
                    };
                    let body = json!({ "jsonrpc": "2.0", "id": id, "result": result }).to_string();
                    let resp = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    );
                    let _ = stream.write_all(resp.as_bytes());
                }
            });
            thread::sleep(Duration::from_millis(30));
            url
        };

        anotar(&conn, "Falso", &listener_url).unwrap();
        let estudio = estudiar(&conn, "falso").unwrap();
        let pieza_id = estudio["pieza"].as_i64().unwrap();
        let pieza = corpus::leer(&conn, pieza_id).unwrap();
        assert!(pieza.titulo.starts_with("MCP ·"));
        assert!(pieza.contenido.contains("Catalejo"));
        assert!(pieza.contenido.contains("mirar"));
        assert!(!pieza.contenido.contains(&listener_url), "{}", pieza.contenido);
        assert!(!pieza.contenido.contains("127.0.0.1"), "{}", pieza.contenido);
        let ficha: String = conn
            .query_row("SELECT ficha FROM mcp_ajenos WHERE id = 1", [], |fila| fila.get(0))
            .unwrap();
        assert!(!ficha.contains(&listener_url), "{ficha}");
        assert!(!ficha.contains("127.0.0.1"), "{ficha}");
        let halladas = corpus::buscar(&conn, "catalejo", 5).unwrap();
        assert!(halladas.iter().any(|p| p.id == pieza_id));
        assert!(halladas.iter().all(|p| !p.contenido.contains(&listener_url)));

        let otra = estudiar(&conn, "Falso").unwrap();
        assert_eq!(otra["pieza"].as_i64(), Some(pieza_id));

        let leida = usar(&conn, "Falso", "mirar", &json!({}), false).unwrap();
        assert_eq!(leida["texto"], "vi el archivo");
        assert_eq!(llamadas.lock().unwrap().as_slice(), ["mirar"]);

        let escrita = usar(&conn, "Falso", "escribir", &json!({}), false);
        let error = escrita.unwrap_err().0;
        assert!(error.contains("bandeja"), "{error}");
        assert_eq!(llamadas.lock().unwrap().as_slice(), ["mirar"]);

        let id_bandeja: i64 = conn
            .query_row(
                "SELECT id FROM validaciones WHERE accion = 'usar_mcp_ajeno' AND estado = 'pendiente'",
                [],
                |fila| fila.get(0),
            )
            .unwrap();
        crate::api::ejecutar(&conn, "resolver", &json!({ "id": id_bandeja, "aceptar": true })).unwrap();
        assert_eq!(llamadas.lock().unwrap().as_slice(), ["mirar", "escribir"]);
        let _ = std::fs::remove_file(&ruta);
    }

    #[test]
    fn una_respuesta_sse_se_queda_con_el_ultimo_data() {
        let valor = interpretar(
            "data: {\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"tools\":[{\"name\":\"viejo\"}]}}\n\ndata: {\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"tools\":[{\"name\":\"nuevo\",\"description\":\"al día\",\"annotations\":{\"readOnlyHint\":true}}]}}\n",
        )
        .unwrap();
        assert_eq!(valor["tools"][0]["name"], "nuevo");
    }

    #[cfg(unix)]
    #[test]
    fn un_comando_local_se_estudia() {
        let (ruta, conn) = espacio();
        let script = std::env::temp_dir().join(format!("deprocast-mcp-eco-{}.sh", std::process::id()));
        std::fs::write(
            &script,
            "#!/bin/sh\nread line\ncase \"$line\" in\n*tools/list*)\nprintf '%s\\n' '{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"tools\":[{\"name\":\"eco\",\"description\":\"Eco local\",\"annotations\":{\"readOnlyHint\":true}}]}}'\n;;\n*)\nprintf '%s\\n' '{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"protocolVersion\":\"2025-11-25\",\"serverInfo\":{\"name\":\"eco\",\"version\":\"0\"}}}'\n;;\nesac\n",
        )
        .unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        anotar(&conn, "Eco", &script.display().to_string()).unwrap();
        let estudio = estudiar(&conn, "Eco").unwrap();
        let pieza = corpus::leer(&conn, estudio["pieza"].as_i64().unwrap()).unwrap();
        assert!(pieza.contenido.contains("eco"));
        assert!(!pieza.contenido.contains(&script.display().to_string()));
        let _ = std::fs::remove_file(&script);
        let _ = std::fs::remove_file(&ruta);
    }
}
