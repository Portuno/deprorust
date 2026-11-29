//! Teles de la red de casa. Se descubren por SSDP y se les pasa un medio por DLNA.
//! El archivo local se publica un rato en la LAN para que la tele lo tome.

use std::collections::HashSet;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream, ToSocketAddrs, UdpSocket};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use rusqlite::{params, Connection};
use serde_json::{json, Value};

use crate::{ahora_ms, Error, Result};

struct Tele {
    id: i64,
    nombre: String,
    ubicacion: String,
    control: String,
    anfitrion: String,
}

impl Tele {
    fn json(&self) -> Value {
        json!({
            "id": self.id,
            "nombre": self.nombre,
            "anfitrion": self.anfitrion,
        })
    }
}

pub fn asegurar(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS televisores (
           id INTEGER PRIMARY KEY,
           nombre TEXT NOT NULL,
           udn TEXT NOT NULL UNIQUE,
           ubicacion TEXT NOT NULL,
           control TEXT NOT NULL,
           anfitrion TEXT NOT NULL,
           visto_en INTEGER NOT NULL,
           elegido INTEGER NOT NULL DEFAULT 0
         );",
    )?;
    Ok(())
}

pub fn buscar(conn: &Connection) -> Result<Value> {
    asegurar(conn)?;
    let halladas = descubrir()?;
    let ahora = ahora_ms();
    if halladas.is_empty() {
        conn.execute("DELETE FROM televisores", [])?;
        return Ok(json!({"televisores": []}));
    }
    for tele in &halladas {
        conn.execute(
            "INSERT INTO televisores (nombre, udn, ubicacion, control, anfitrion, visto_en, elegido)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0)
             ON CONFLICT(udn) DO UPDATE SET
               nombre = excluded.nombre,
               ubicacion = excluded.ubicacion,
               control = excluded.control,
               anfitrion = excluded.anfitrion,
               visto_en = excluded.visto_en",
            params![tele.nombre, tele.udn, tele.ubicacion, tele.control, tele.anfitrion, ahora],
        )?;
    }
    conn.execute("DELETE FROM televisores WHERE visto_en < ?1", [ahora])?;
    Ok(json!({"televisores": en_json(&leer(conn)?)?}))
}

pub fn conectar(conn: &Connection, nombre: &str, id: Option<i64>) -> Result<Value> {
    asegurar(conn)?;
    if nombre.trim().is_empty() && id.is_none() {
        buscar(conn)?;
    }
    let lista = leer(conn)?;
    if lista.is_empty() {
        return Err(Error("No hay una tele cerca.".into()));
    }
    let tele = if let Some(id) = id {
        lista
            .into_iter()
            .find(|t| t.id == id)
            .ok_or_else(|| Error("Esa tele ya no está en la lista.".into()))?
    } else if !nombre.trim().is_empty() {
        let pedido = nombre.trim();
        let mut halladas: Vec<Tele> = lista
            .into_iter()
            .filter(|t| t.nombre.eq_ignore_ascii_case(pedido) || t.anfitrion == pedido)
            .collect();
        if halladas.len() != 1 {
            return Err(Error("No ubico esa tele por el nombre.".into()));
        }
        halladas.remove(0)
    } else if lista.len() == 1 {
        let mut lista = lista;
        lista.remove(0)
    } else {
        return Ok(json!({
            "conectado": false,
            "televisores": en_json(&lista)?,
        }));
    };
    exigir_local(&tele.control)?;
    viva(&tele.ubicacion)?;
    conn.execute("UPDATE televisores SET elegido = 0", [])?;
    conn.execute("UPDATE televisores SET elegido = 1 WHERE id = ?1", [tele.id])?;
    Ok(json!({
        "conectado": true,
        "id": tele.id,
        "nombre": tele.nombre,
        "anfitrion": tele.anfitrion,
    }))
}

pub fn ver(conn: &Connection) -> Result<Value> {
    asegurar(conn)?;
    match elegido(conn)? {
        Some(tele) => Ok(json!({
            "conectado": true,
            "id": tele.id,
            "nombre": tele.nombre,
            "anfitrion": tele.anfitrion,
        })),
        None => Ok(json!({"conectado": false, "televisores": en_json(&leer(conn)?)?})),
    }
}

pub fn estado(conn: &Connection) -> Result<Value> {
    let tele = elegido(conn)?.ok_or_else(|| Error("No hay una tele conectada.".into()))?;
    exigir_local(&tele.control)?;
    let cuerpo = jabon(&tele.control, "GetTransportInfo", "<InstanceID>0</InstanceID>")?;
    let transporte = etiqueta(&cuerpo, "CurrentTransportState").unwrap_or_else(|| "desconocido".into());
    Ok(json!({
        "conectado": true,
        "nombre": tele.nombre,
        "anfitrion": tele.anfitrion,
        "estado": transporte,
    }))
}

pub fn reproducir(conn: &Connection, url: &str, archivo: &str) -> Result<Value> {
    let tele = elegido(conn)?.ok_or_else(|| Error("No hay una tele conectada.".into()))?;
    exigir_local(&tele.control)?;
    let (medio, mime, clase) = if !archivo.trim().is_empty() && !url.trim().is_empty() {
        return Err(Error("Pasá un enlace o un archivo, no los dos.".into()));
    } else if !archivo.trim().is_empty() {
        let ruta = PathBuf::from(archivo.trim());
        let ruta = ruta.canonicalize().map_err(|_| Error("No está ese archivo.".into()))?;
        if !ruta.is_file() {
            return Err(Error("Eso no es un archivo.".into()));
        }
        let (mime, clase) = tipo_de(ruta.extension().and_then(|e| e.to_str()).unwrap_or(""));
        let publicado = publicar(&ruta, &tele.anfitrion)?;
        (publicado, mime, clase)
    } else {
        let url = url.trim();
        if !(url.starts_with("http://") || url.starts_with("https://")) {
            return Err(Error("El enlace tiene que ser http o https.".into()));
        }
        if url.chars().count() > 2000 {
            return Err(Error("El enlace es demasiado largo.".into()));
        }
        let ext = url.split('?').next().unwrap_or(url).rsplit('.').next().unwrap_or("");
        let (mime, clase) = tipo_de(ext);
        (url.to_string(), mime, clase)
    };
    let _ = jabon(&tele.control, "Stop", "<InstanceID>0</InstanceID>");
    let puesto = jabon(&tele.control, "SetAVTransportURI", &interior_uri(&medio, &mime, &clase));
    if puesto.is_err() {
        let simple = format!(
            "<InstanceID>0</InstanceID><CurrentURI>{}</CurrentURI><CurrentURIMetaData></CurrentURIMetaData>",
            escapar(&medio)
        );
        jabon(&tele.control, "SetAVTransportURI", &simple)?;
    }
    thread::sleep(Duration::from_millis(250));
    jabon(&tele.control, "Play", "<InstanceID>0</InstanceID><Speed>1</Speed>")?;
    Ok(json!({
        "nombre": tele.nombre,
        "anfitrion": tele.anfitrion,
        "url": medio,
        "estado": "PLAYING",
    }))
}

pub fn streamear(conn: &Connection, id: Option<i64>, x: i64, y: i64, ancho: i64, alto: i64, puntero: bool) -> Result<Value> {
    let ancho = medida(ancho)?;
    let alto = medida(alto)?;
    let hecho = conectar(conn, "", id)?;
    if hecho.get("conectado").and_then(Value::as_bool) != Some(true) {
        return Ok(hecho);
    }
    let tele = elegido(conn)?.ok_or_else(|| Error("No hay una tele conectada.".into()))?;
    exigir_local(&tele.control)?;
    let medio = publicar_espejo(x, y, ancho, alto, &tele.anfitrion, puntero)?;
    let _ = jabon(&tele.control, "Stop", "<InstanceID>0</InstanceID>");
    let puesto = jabon(
        &tele.control,
        "SetAVTransportURI",
        &interior_uri(&medio, "video/mpeg", "object.item.videoItem"),
    );
    if puesto.is_err() {
        let simple = format!(
            "<InstanceID>0</InstanceID><CurrentURI>{}</CurrentURI><CurrentURIMetaData></CurrentURIMetaData>",
            escapar(&medio)
        );
        jabon(&tele.control, "SetAVTransportURI", &simple)?;
    }
    thread::sleep(Duration::from_millis(400));
    jabon(&tele.control, "Play", "<InstanceID>0</InstanceID><Speed>1</Speed>")?;
    Ok(json!({
        "conectado": true,
        "espejo": true,
        "nombre": tele.nombre,
        "anfitrion": tele.anfitrion,
        "url": medio,
        "estado": "PLAYING",
    }))
}

pub fn parar(conn: &Connection) -> Result<Value> {
    let tele = elegido(conn)?.ok_or_else(|| Error("No hay una tele conectada.".into()))?;
    exigir_local(&tele.control)?;
    apagar_servidor();
    jabon(&tele.control, "Stop", "<InstanceID>0</InstanceID>")?;
    Ok(json!({"nombre": tele.nombre, "estado": "STOPPED"}))
}

pub fn arrancar_espejo(args: &[String]) -> Result<()> {
    let mut x = None;
    let mut y = None;
    let mut ancho = None;
    let mut alto = None;
    let mut aviso = None;
    let mut hacia = None;
    let mut puntero = false;
    let mut i = 0;
    while i < args.len() {
        let tomar = |i: &mut usize| -> Option<String> {
            let valor = args.get(*i + 1).filter(|v| !v.starts_with("--")).cloned();
            *i += if valor.is_some() { 2 } else { 1 };
            valor
        };
        match args[i].as_str() {
            "--x" => x = tomar(&mut i).and_then(|v| v.parse().ok()),
            "--y" => y = tomar(&mut i).and_then(|v| v.parse().ok()),
            "--ancho" => ancho = tomar(&mut i).and_then(|v| v.parse().ok()),
            "--alto" => alto = tomar(&mut i).and_then(|v| v.parse().ok()),
            "--aviso" => aviso = tomar(&mut i).map(PathBuf::from),
            "--hacia" => hacia = tomar(&mut i),
            "--puntero" => puntero = tomar(&mut i).is_some_and(|v| v == "si" || v == "sí" || v == "1"),
            _ => i += 1,
        }
    }
    let x = x.ok_or_else(|| Error("Falta la ventana.".into()))?;
    let y = y.ok_or_else(|| Error("Falta la ventana.".into()))?;
    let ancho = ancho.ok_or_else(|| Error("Falta la ventana.".into()))?;
    let alto = alto.ok_or_else(|| Error("Falta la ventana.".into()))?;
    let aviso = aviso.ok_or_else(|| Error("Falta --aviso.".into()))?;
    let hacia = hacia.ok_or_else(|| Error("Falta --hacia.".into()))?;
    servir_espejo(x, y, ancho, alto, &aviso, &hacia, puntero)
}

fn servir_espejo(x: i64, y: i64, ancho: u32, alto: u32, aviso: &Path, hacia: &str, puntero: bool) -> Result<()> {
    let listener = TcpListener::bind("0.0.0.0:0").map_err(|e| Error(format!("No pude abrir el espejo: {e}")))?;
    let puerto = listener.local_addr().map_err(|e| Error(e.to_string()))?.port();
    let ip = ip_hacia(hacia)?;
    let url = format!("http://{ip}:{puerto}/deprocast.ts");
    std::fs::write(aviso, &url).map_err(|e| Error(format!("No pude anunciar el espejo: {e}")))?;
    let tengo_pid = std::fs::write(ruta_pid(), std::process::id().to_string()).is_ok();
    listener.set_nonblocking(true).map_err(|e| Error(e.to_string()))?;
    let limite = Instant::now() + Duration::from_secs(6 * 60 * 60);
    while Instant::now() < limite {
        if tengo_pid && !ruta_pid().exists() {
            break;
        }
        match listener.accept() {
            Ok((stream, _)) => atender_espejo(stream, x, y, ancho, alto, puntero),
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(80));
            }
            Err(_) => break,
        }
    }
    if tengo_pid {
        let _ = std::fs::remove_file(ruta_pid());
    }
    Ok(())
}

fn atender_espejo(mut stream: TcpStream, x: i64, y: i64, ancho: u32, alto: u32, puntero: bool) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
    let mut buf = [0u8; 2048];
    let n = stream.read(&mut buf).unwrap_or(0);
    let pedido = String::from_utf8_lossy(&buf[..n]);
    let primera = pedido.lines().next().unwrap_or("");
    let mut partes = primera.split_whitespace();
    let metodo = partes.next().unwrap_or("");
    let camino = partes.next().unwrap_or("/");
    if metodo == "HEAD" {
        let _ = stream.write_all(b"HTTP/1.0 200 OK\r\nContent-Type: video/mpeg\r\n\r\n");
        return;
    }
    if metodo != "GET" || !camino.split('?').next().unwrap_or("/").starts_with("/deprocast") {
        let _ = stream.write_all(b"HTTP/1.0 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        return;
    }
    let mut captura = match lanzar_ffmpeg(x, y, ancho, alto, puntero) {
        Ok(hijo) => hijo,
        Err(_) => {
            let _ = stream.write_all(b"HTTP/1.0 500 Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            return;
        }
    };
    let Some(mut salida) = captura.stdout.take() else {
        let _ = captura.kill();
        return;
    };
    let cabeza = b"HTTP/1.0 200 OK\r\nContent-Type: video/mpeg\r\ntransferMode.dlna.org: Streaming\r\nConnection: close\r\n\r\n";
    if stream.write_all(cabeza).is_err() {
        let _ = captura.kill();
        return;
    }
    let _ = stream.set_read_timeout(None);
    let mut bloque = [0u8; 32 * 1024];
    loop {
        if !ruta_pid().exists() {
            break;
        }
        match salida.read(&mut bloque) {
            Ok(0) | Err(_) => break,
            Ok(leido) => {
                if stream.write_all(&bloque[..leido]).is_err() {
                    break;
                }
            }
        }
    }
    let _ = captura.kill();
    let _ = captura.wait();
}

fn lanzar_ffmpeg(x: i64, y: i64, ancho: u32, alto: u32, puntero: bool) -> Result<std::process::Child> {
    let display = std::env::var("DISPLAY").unwrap_or_else(|_| ":0".into());
    let pantalla = if display.contains('.') {
        display.clone()
    } else {
        format!("{display}.0")
    };
    let (x, y, ancho, alto) = recorte_visible(x, y, ancho, alto)?;
    let medida = format!("{ancho}x{alto}");
    let origen = format!("{pantalla}+{x},{y}");
    let error = std::fs::File::create(std::env::temp_dir().join("deprocast-espejo.err")).ok();
    let bin = if Path::new("/usr/bin/ffmpeg").is_file() { "/usr/bin/ffmpeg" } else { "ffmpeg" };
    let mut cmd = Command::new(bin);
    cmd.args([
        "-loglevel", "error",
        "-f", "x11grab",
        "-draw_mouse", if puntero { "1" } else { "0" },
        "-framerate", "12",
        "-video_size", &medida,
        "-i", &origen,
        "-an",
        "-c:v", "libx264",
        "-preset", "ultrafast",
        "-tune", "zerolatency",
        "-pix_fmt", "yuv420p",
        "-g", "12",
        "-f", "mpegts",
        "pipe:1",
    ])
    .stdin(Stdio::null())
    .stdout(Stdio::piped());
    if let Some(archivo) = error {
        cmd.stderr(Stdio::from(archivo));
    } else {
        cmd.stderr(Stdio::null());
    }
    cmd.spawn().map_err(|e| Error(format!("No pude mirar la ventana: {e}")))
}

fn recorte_visible(x: i64, y: i64, ancho: u32, alto: u32) -> Result<(i64, i64, u32, u32)> {
    let (sw, sh) = limite_pantalla();
    let mut x = x;
    let mut y = y;
    let mut ancho = ancho as i64;
    let mut alto = alto as i64;
    if x < 0 {
        ancho += x;
        x = 0;
    }
    if y < 0 {
        alto += y;
        y = 0;
    }
    if x >= sw || y >= sh {
        return Err(Error("La ventana quedó fuera de la pantalla.".into()));
    }
    if x + ancho > sw {
        ancho = sw - x;
    }
    if y + alto > sh {
        alto = sh - y;
    }
    ancho = ancho / 2 * 2;
    alto = alto / 2 * 2;
    if ancho < 2 || alto < 2 {
        return Err(Error("No veo la ventana de Deprocast.".into()));
    }
    Ok((x, y, ancho as u32, alto as u32))
}

fn limite_pantalla() -> (i64, i64) {
    let display = std::env::var("DISPLAY").unwrap_or_else(|_| ":0".into());
    let Ok(salida) = Command::new("xdpyinfo").arg("-display").arg(display).output() else {
        return (1920, 1200);
    };
    let texto = String::from_utf8_lossy(&salida.stdout);
    for linea in texto.lines() {
        let linea = linea.trim();
        let Some(resto) = linea.strip_prefix("dimensions:") else {
            continue;
        };
        let medida = resto.split_whitespace().next().unwrap_or("");
        if let Some((w, h)) = medida.split_once('x') {
            if let (Ok(w), Ok(h)) = (w.parse::<i64>(), h.parse::<i64>()) {
                return (w, h);
            }
        }
    }
    (1920, 1200)
}

fn medida(valor: i64) -> Result<u32> {
    if !(2..=7680).contains(&valor) {
        return Err(Error("No veo la ventana de Deprocast.".into()));
    }
    Ok((valor as u32) / 2 * 2)
}

fn publicar_espejo(x: i64, y: i64, ancho: u32, alto: u32, hacia: &str, puntero: bool) -> Result<String> {
    apagar_servidor();
    let aviso = std::env::temp_dir().join(format!("deprocast-tv-aviso-{}", std::process::id()));
    let _ = std::fs::remove_file(&aviso);
    let exe = std::env::current_exe().map_err(|e| Error(format!("No ubico el núcleo: {e}")))?;
    let mut lista = vec![
        "tv-espejo".to_string(),
        "--x".into(),
        x.to_string(),
        "--y".into(),
        y.to_string(),
        "--ancho".into(),
        ancho.to_string(),
        "--alto".into(),
        alto.to_string(),
        "--aviso".into(),
        aviso.display().to_string(),
        "--hacia".into(),
        hacia.to_string(),
    ];
    if puntero {
        lista.push("--puntero".into());
        lista.push("si".into());
    }
    let mut cmd = Command::new(exe);
    cmd.args(&lista)
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::null());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    cmd.spawn().map_err(|e| Error(format!("No pude abrir el espejo: {e}")))?;
    let fin = Instant::now() + Duration::from_secs(3);
    while Instant::now() < fin {
        if let Ok(texto) = std::fs::read_to_string(&aviso) {
            let url = texto.trim();
            if url.starts_with("http://") {
                return Ok(url.to_string());
            }
        }
        thread::sleep(Duration::from_millis(40));
    }
    Err(Error("No pude abrir el espejo para la tele.".into()))
}

pub fn arrancar(args: &[String]) -> Result<()> {
    let mut archivo = None;
    let mut aviso = None;
    let mut hacia = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--archivo" => {
                archivo = args.get(i + 1).map(PathBuf::from);
                i += 2;
            }
            "--aviso" => {
                aviso = args.get(i + 1).map(PathBuf::from);
                i += 2;
            }
            "--hacia" => {
                hacia = args.get(i + 1).cloned();
                i += 2;
            }
            _ => i += 1,
        }
    }
    let archivo = archivo.ok_or_else(|| Error("Falta --archivo.".into()))?;
    let aviso = aviso.ok_or_else(|| Error("Falta --aviso.".into()))?;
    let hacia = hacia.ok_or_else(|| Error("Falta --hacia.".into()))?;
    servir_archivo(&archivo, &aviso, &hacia)
}

pub fn servir_archivo(archivo: &Path, aviso: &Path, hacia: &str) -> Result<()> {
    let listener = TcpListener::bind("0.0.0.0:0").map_err(|e| Error(format!("No pude abrir el puente: {e}")))?;
    let puerto = listener.local_addr().map_err(|e| Error(e.to_string()))?.port();
    let ip = ip_hacia(hacia)?;
    let ext = archivo.extension().and_then(|e| e.to_str()).unwrap_or("bin");
    let url = format!("http://{ip}:{puerto}/medio.{ext}");
    std::fs::write(aviso, &url).map_err(|e| Error(format!("No pude anunciar el puente: {e}")))?;
    let tengo_pid = std::fs::write(ruta_pid(), std::process::id().to_string()).is_ok();
    let (mime, _) = tipo_de(ext);
    listener.set_nonblocking(true).map_err(|e| Error(e.to_string()))?;
    let limite = Instant::now() + Duration::from_secs(6 * 60 * 60);
    while Instant::now() < limite {
        if tengo_pid && !ruta_pid().exists() {
            break;
        }
        match listener.accept() {
            Ok((stream, _)) => {
                let archivo = archivo.to_path_buf();
                let mime = mime.clone();
                thread::spawn(move || atender_medio(stream, &archivo, &mime));
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(80));
            }
            Err(_) => break,
        }
    }
    if tengo_pid {
        let _ = std::fs::remove_file(ruta_pid());
    }
    Ok(())
}

fn descubrir() -> Result<Vec<Borrador>> {
    let sock = UdpSocket::bind("0.0.0.0:0").map_err(|e| Error(format!("No pude buscar teles: {e}")))?;
    sock.set_read_timeout(Some(Duration::from_millis(400))).ok();
    let _ = sock.set_multicast_ttl_v4(2);
    for st in [
        "urn:schemas-upnp-org:device:MediaRenderer:1",
        "urn:schemas-upnp-org:service:AVTransport:1",
    ] {
        let msg = format!(
            "M-SEARCH * HTTP/1.1\r\nHOST: 239.255.255.250:1900\r\nMAN: \"ssdp:discover\"\r\nMX: 1\r\nST: {st}\r\n\r\n"
        );
        let _ = sock.send_to(msg.as_bytes(), "239.255.255.250:1900");
    }
    let fin = Instant::now() + Duration::from_millis(2200);
    let mut lugares = Vec::new();
    let mut vistos = HashSet::new();
    while Instant::now() < fin {
        let mut buf = [0u8; 2048];
        match sock.recv_from(&mut buf) {
            Ok((n, _)) => {
                let texto = String::from_utf8_lossy(&buf[..n]);
                if let Some(lugar) = cabecera(&texto, "location") {
                    if vistos.insert(lugar.clone()) {
                        lugares.push(lugar);
                    }
                }
            }
            Err(error)
                if error.kind() == std::io::ErrorKind::WouldBlock
                    || error.kind() == std::io::ErrorKind::TimedOut =>
            {
                continue;
            }
            Err(_) => break,
        }
    }
    let mut teles = Vec::new();
    for lugar in lugares {
        if teles.len() >= 8 {
            break;
        }
        if anfitrion_de(&lugar).and_then(|h| exigir_ip(&h)).is_err() {
            continue;
        }
        if let Some(tele) = leer_dispositivo(&lugar) {
            teles.push(tele);
        }
    }
    Ok(teles)
}

struct Borrador {
    nombre: String,
    udn: String,
    ubicacion: String,
    control: String,
    anfitrion: String,
}

fn leer_dispositivo(lugar: &str) -> Option<Borrador> {
    let agente = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(3))
        .redirects(0)
        .build();
    let respuesta = agente.get(lugar).call().ok()?;
    let mut xml = String::new();
    respuesta.into_reader().take(65_536).read_to_string(&mut xml).ok()?;
    let control_rel = control_av(&xml)?;
    let control = unir(lugar, &control_rel);
    exigir_local(&control).ok()?;
    let anfitrion = anfitrion_de(&control).ok()?;
    let nombre = etiqueta(&xml, "friendlyName").unwrap_or_else(|| "Tele".into());
    let udn = etiqueta(&xml, "UDN").filter(|u| !u.is_empty()).unwrap_or_else(|| lugar.to_string());
    Some(Borrador {
        nombre,
        udn,
        ubicacion: lugar.to_string(),
        control,
        anfitrion,
    })
}

fn viva(url: &str) -> Result<()> {
    if cfg!(test) {
        return Ok(());
    }
    let agente = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(3))
        .redirects(0)
        .build();
    match agente.get(url).call() {
        Ok(_) => Ok(()),
        Err(ureq::Error::Status(code, _)) if (200..500).contains(&code) => Ok(()),
        Err(ureq::Error::Status(code, _)) => Err(Error(format!("La tele respondió {code}."))),
        Err(ureq::Error::Transport(error)) => Err(Error(format!("No llegué a la tele ({error})."))),
    }
}

fn jabon(control: &str, accion: &str, interior: &str) -> Result<String> {
    let cuerpo = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\
<s:Envelope xmlns:s=\"http://schemas.xmlsoap.org/soap/envelope/\" s:encodingStyle=\"http://schemas.xmlsoap.org/soap/encoding/\">\
<s:Body><u:{accion} xmlns:u=\"urn:schemas-upnp-org:service:AVTransport:1\">{interior}</u:{accion}></s:Body></s:Envelope>"
    );
    let agente = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(5))
        .redirects(0)
        .build();
    let soap = format!("\"urn:schemas-upnp-org:service:AVTransport:1#{accion}\"");
    match agente
        .post(control)
        .set("Content-Type", "text/xml; charset=\"utf-8\"")
        .set("SOAPAction", &soap)
        .send_string(&cuerpo)
    {
        Ok(respuesta) => respuesta.into_string().map_err(|e| Error(e.to_string())),
        Err(ureq::Error::Status(code, respuesta)) => {
            let texto = respuesta.into_string().unwrap_or_default();
            let corto: String = texto.chars().take(240).collect();
            Err(Error(format!("La tele respondió {code}. {corto}")))
        }
        Err(ureq::Error::Transport(error)) => Err(Error(format!("No llegué a la tele ({error})."))),
    }
}

fn interior_uri(url: &str, mime: &str, clase: &str) -> String {
    let didl = format!(
        "<DIDL-Lite xmlns=\"urn:schemas-upnp-org:metadata-1-0/DIDL-Lite/\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\" xmlns:upnp=\"urn:schemas-upnp-org:metadata-1-0/upnp/\"><item id=\"0\" parentID=\"-1\" restricted=\"1\"><dc:title>Deprocast</dc:title><upnp:class>{clase}</upnp:class><res protocolInfo=\"http-get:*:{mime}:*\">{url}</res></item></DIDL-Lite>",
        clase = escapar(clase),
        mime = escapar(mime),
        url = escapar(url),
    );
    format!(
        "<InstanceID>0</InstanceID><CurrentURI>{}</CurrentURI><CurrentURIMetaData>{}</CurrentURIMetaData>",
        escapar(url),
        escapar(&didl),
    )
}

fn publicar(archivo: &Path, hacia: &str) -> Result<String> {
    apagar_servidor();
    let aviso = std::env::temp_dir().join(format!("deprocast-tv-aviso-{}", std::process::id()));
    let _ = std::fs::remove_file(&aviso);
    let exe = std::env::current_exe().map_err(|e| Error(format!("No ubico el núcleo: {e}")))?;
    let mut cmd = Command::new(exe);
    cmd.args([
        "tv-servir",
        "--archivo",
        &archivo.display().to_string(),
        "--aviso",
        &aviso.display().to_string(),
        "--hacia",
        hacia,
    ])
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::null());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    cmd.spawn().map_err(|e| Error(format!("No pude abrir el puente: {e}")))?;
    let fin = Instant::now() + Duration::from_secs(3);
    while Instant::now() < fin {
        if let Ok(texto) = std::fs::read_to_string(&aviso) {
            let url = texto.trim();
            if url.starts_with("http://") {
                return Ok(url.to_string());
            }
        }
        thread::sleep(Duration::from_millis(40));
    }
    Err(Error("No pude abrir el puente para la tele.".into()))
}

fn apagar_servidor() {
    let path = ruta_pid();
    let Ok(texto) = std::fs::read_to_string(&path) else {
        return;
    };
    let Ok(pid) = texto.trim().parse::<u32>() else {
        return;
    };
    if pid == std::process::id() {
        return;
    }
    matar(pid);
    let _ = std::fs::remove_file(&path);
    thread::sleep(Duration::from_millis(80));
}

fn matar(pid: u32) {
    #[cfg(unix)]
    {
        let _ = Command::new("kill")
            .args(["-TERM", &format!("-{pid}")])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        let _ = Command::new("kill")
            .args(["-TERM", &pid.to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    #[cfg(windows)]
    {
        let _ = Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/F"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

fn ruta_pid() -> PathBuf {
    std::env::temp_dir().join("deprocast-tv-servir.pid")
}

fn ip_hacia(destino: &str) -> Result<String> {
    let sock = UdpSocket::bind("0.0.0.0:0").map_err(|e| Error(e.to_string()))?;
    sock.connect(format!("{destino}:9")).map_err(|_| Error("No ubico la salida hacia la tele.".into()))?;
    match sock.local_addr().map_err(|e| Error(e.to_string()))? {
        SocketAddr::V4(addr) if !addr.ip().is_unspecified() && !addr.ip().is_loopback() => Ok(addr.ip().to_string()),
        SocketAddr::V6(addr) if !addr.ip().is_unspecified() && !addr.ip().is_loopback() => Ok(format!("[{}]", addr.ip())),
        _ => Err(Error("No hay una salida de la red de casa.".into())),
    }
}

fn atender_medio(mut stream: TcpStream, archivo: &Path, mime: &str) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(8)));
    let mut buf = [0u8; 2048];
    let Ok(n) = stream.read(&mut buf) else {
        return;
    };
    let pedido = String::from_utf8_lossy(&buf[..n]);
    let mut lineas = pedido.split("\r\n");
    let primera = lineas.next().unwrap_or("");
    let mut partes = primera.split_whitespace();
    let metodo = partes.next().unwrap_or("");
    let camino = partes.next().unwrap_or("/");
    if metodo != "GET" && metodo != "HEAD" {
        let _ = stream.write_all(b"HTTP/1.1 405 Method Not Allowed\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        return;
    }
    if !camino.split('?').next().unwrap_or("/").starts_with("/medio") {
        let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        return;
    }
    let Ok(meta) = std::fs::metadata(archivo) else {
        let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        return;
    };
    let largo = meta.len();
    if largo == 0 {
        let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        return;
    }
    let mut inicio = 0u64;
    let mut fin = largo - 1;
    let mut parcial = false;
    for linea in lineas {
        if linea.is_empty() {
            break;
        }
        let (clave, valor) = linea.split_once(':').unwrap_or((linea, ""));
        if clave.eq_ignore_ascii_case("range") {
            if let Some(rango) = valor.trim().strip_prefix("bytes=") {
                if let Some((desde, hasta)) = rango.split_once('-') {
                    if let Ok(n) = desde.trim().parse::<u64>() {
                        inicio = n;
                        parcial = true;
                    }
                    if let Ok(n) = hasta.trim().parse::<u64>() {
                        fin = n;
                    }
                }
            }
        }
    }
    if inicio >= largo {
        let _ = stream.write_all(b"HTTP/1.1 416 Range Not Satisfiable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        return;
    }
    fin = fin.min(largo - 1);
    let cuenta = fin - inicio + 1;
    let estado = if parcial { "206 Partial Content" } else { "200 OK" };
    let mut cabeza = format!(
        "HTTP/1.1 {estado}\r\nContent-Type: {mime}\r\nContent-Length: {cuenta}\r\nAccept-Ranges: bytes\r\ntransferMode.dlna.org: Streaming\r\nConnection: close\r\n"
    );
    if parcial {
        cabeza.push_str(&format!("Content-Range: bytes {inicio}-{fin}/{largo}\r\n"));
    }
    cabeza.push_str("\r\n");
    if stream.write_all(cabeza.as_bytes()).is_err() {
        return;
    }
    if metodo == "HEAD" {
        return;
    }
    let Ok(mut file) = File::open(archivo) else {
        return;
    };
    if file.seek(SeekFrom::Start(inicio)).is_err() {
        return;
    }
    let mut restante = cuenta;
    let mut bloque = [0u8; 64 * 1024];
    while restante > 0 {
        let querer = restante.min(bloque.len() as u64) as usize;
        match file.read(&mut bloque[..querer]) {
            Ok(0) => break,
            Ok(leido) => {
                if stream.write_all(&bloque[..leido]).is_err() {
                    break;
                }
                restante -= leido as u64;
            }
            Err(_) => break,
        }
    }
}

fn leer(conn: &Connection) -> Result<Vec<Tele>> {
    let mut stmt = conn.prepare(
        "SELECT id, nombre, ubicacion, control, anfitrion FROM televisores ORDER BY nombre, id",
    )?;
    let filas = stmt.query_map([], |fila| {
        Ok(Tele {
            id: fila.get(0)?,
            nombre: fila.get(1)?,
            ubicacion: fila.get(2)?,
            control: fila.get(3)?,
            anfitrion: fila.get(4)?,
        })
    })?;
    let mut out = Vec::new();
    for fila in filas {
        out.push(fila?);
    }
    Ok(out)
}

fn elegido(conn: &Connection) -> Result<Option<Tele>> {
    asegurar(conn)?;
    let mut stmt = conn.prepare(
        "SELECT id, nombre, ubicacion, control, anfitrion FROM televisores WHERE elegido = 1 ORDER BY id LIMIT 1",
    )?;
    let mut filas = stmt.query_map([], |fila| {
        Ok(Tele {
            id: fila.get(0)?,
            nombre: fila.get(1)?,
            ubicacion: fila.get(2)?,
            control: fila.get(3)?,
            anfitrion: fila.get(4)?,
        })
    })?;
    match filas.next() {
        Some(fila) => Ok(Some(fila?)),
        None => Ok(None),
    }
}

fn en_json(lista: &[Tele]) -> Result<Vec<Value>> {
    Ok(lista.iter().map(Tele::json).collect())
}

fn tipo_de(ext: &str) -> (String, String) {
    let ext = ext.to_ascii_lowercase();
    let (mime, clase) = match ext.as_str() {
        "mp4" | "m4v" => ("video/mp4", "object.item.videoItem"),
        "mkv" => ("video/x-matroska", "object.item.videoItem"),
        "webm" => ("video/webm", "object.item.videoItem"),
        "mov" => ("video/quicktime", "object.item.videoItem"),
        "avi" => ("video/x-msvideo", "object.item.videoItem"),
        "mp3" => ("audio/mpeg", "object.item.audioItem"),
        "wav" => ("audio/wav", "object.item.audioItem"),
        "flac" => ("audio/flac", "object.item.audioItem"),
        "m4a" => ("audio/mp4", "object.item.audioItem"),
        "jpg" | "jpeg" => ("image/jpeg", "object.item.imageItem"),
        "png" => ("image/png", "object.item.imageItem"),
        "gif" => ("image/gif", "object.item.imageItem"),
        _ => ("application/octet-stream", "object.item"),
    };
    (mime.into(), clase.into())
}

fn exigir_local(url: &str) -> Result<()> {
    let host = anfitrion_de(url)?;
    exigir_ip(&host)
}

fn exigir_ip(host: &str) -> Result<()> {
    if let Ok(ip) = host.parse::<IpAddr>() {
        if es_red_local(ip) {
            return Ok(());
        }
        return Err(Error("Esa tele no está en la red de casa.".into()));
    }
    let mut alguna = false;
    let dirs = (host, 9u16)
        .to_socket_addrs()
        .map_err(|_| Error("No ubico esa tele.".into()))?;
    for dir in dirs {
        alguna = true;
        if !es_red_local(dir.ip()) {
            return Err(Error("Esa tele no está en la red de casa.".into()));
        }
    }
    if alguna {
        Ok(())
    } else {
        Err(Error("No ubico esa tele.".into()))
    }
}

fn es_red_local(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v) => v.is_private() || v.is_link_local(),
        IpAddr::V6(v) => (v.is_unique_local() || v.segments()[0] == 0xfe80) && !v.is_loopback(),
    }
}

fn anfitrion_de(url: &str) -> Result<String> {
    let resto = url.split("://").nth(1).unwrap_or(url);
    let resto = resto.split('/').next().unwrap_or(resto);
    if let Some(resto) = resto.strip_prefix('[') {
        let host = resto.split(']').next().unwrap_or("");
        if host.is_empty() {
            return Err(Error("La tele no tiene dirección.".into()));
        }
        return Ok(host.to_string());
    }
    let host = resto.split(':').next().unwrap_or("");
    if host.is_empty() {
        return Err(Error("La tele no tiene dirección.".into()));
    }
    Ok(host.to_string())
}

fn origen(url: &str) -> String {
    let (esquema, resto) = url.split_once("://").unwrap_or(("http", url));
    let host = resto.split('/').next().unwrap_or(resto);
    format!("{esquema}://{host}")
}

fn unir(base: &str, rel: &str) -> String {
    let rel = rel.trim();
    if rel.starts_with("http://") || rel.starts_with("https://") {
        return rel.to_string();
    }
    if let Some(camino) = rel.strip_prefix('/') {
        return format!("{}/{}", origen(base), camino);
    }
    format!("{}/{}", origen(base), rel)
}

fn cabecera(texto: &str, nombre: &str) -> Option<String> {
    for linea in texto.split('\n') {
        let linea = linea.trim();
        let Some((clave, valor)) = linea.split_once(':') else {
            continue;
        };
        if clave.eq_ignore_ascii_case(nombre) {
            let valor = valor.trim();
            if !valor.is_empty() {
                return Some(valor.to_string());
            }
        }
    }
    None
}

fn etiqueta(xml: &str, local: &str) -> Option<String> {
    let lower = xml.to_ascii_lowercase();
    let local_l = local.to_ascii_lowercase();
    let mut i = 0;
    while let Some(rel) = lower[i..].find(&local_l) {
        let start = i + rel;
        let antes = xml[..start].chars().next_back().unwrap_or(' ');
        if antes != '<' && antes != ':' {
            i = start + local_l.len();
            continue;
        }
        let despues = lower[start + local_l.len()..].chars().next().unwrap_or(' ');
        if despues != '>' && !despues.is_whitespace() && despues != '/' {
            i = start + local_l.len();
            continue;
        }
        let resto = &xml[start + local.len()..];
        let cierra = resto.find('>')?;
        if resto[..cierra].contains('/') {
            return Some(String::new());
        }
        let cuerpo = &resto[cierra + 1..];
        let fin = cuerpo.to_ascii_lowercase().find("</")?;
        return Some(decode_xml(cuerpo[..fin].trim()));
    }
    None
}

fn control_av(xml: &str) -> Option<String> {
    let lower = xml.to_ascii_lowercase();
    let pos = lower.find("avtransport")?;
    etiqueta(&xml[pos..], "controlURL")
}

fn escapar(texto: &str) -> String {
    texto
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn decode_xml(texto: &str) -> String {
    texto
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&amp;", "&")
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const XML: &str = r#"<?xml version="1.0"?>
<root>
  <device>
    <friendlyName>EShare-7603</friendlyName>
    <UDN>uuid:ad5b5e12</UDN>
    <serviceList>
      <service>
        <serviceType>urn:schemas-upnp-org:service:AVTransport:1</serviceType>
        <controlURL>/AVTransport/control.xml</controlURL>
      </service>
    </serviceList>
  </device>
</root>"#;

    #[test]
    fn lee_la_respuesta_ssdp() {
        let texto = "HTTP/1.1 200 OK\r\nCACHE-CONTROL: max-age=1800\r\nLOCATION: http://192.168.1.143:1150/\r\nST: urn:schemas-upnp-org:device:MediaRenderer:1\r\n";
        assert_eq!(
            cabecera(texto, "location").as_deref(),
            Some("http://192.168.1.143:1150/")
        );
    }

    #[test]
    fn lee_el_renderer() {
        assert_eq!(etiqueta(XML, "friendlyName").as_deref(), Some("EShare-7603"));
        assert_eq!(control_av(XML).as_deref(), Some("/AVTransport/control.xml"));
        assert_eq!(
            unir("http://192.168.1.143:1150/", "/AVTransport/control.xml"),
            "http://192.168.1.143:1150/AVTransport/control.xml"
        );
    }

    #[test]
    fn la_calle_no_es_la_casa() {
        assert!(exigir_ip("192.168.1.143").is_ok());
        assert!(exigir_ip("8.8.8.8").is_err());
        assert!(exigir_local("http://192.168.1.143:1150/control.xml").is_ok());
        assert!(exigir_local("http://1.1.1.1/control.xml").is_err());
    }

    #[test]
    fn elige_la_que_ya_estaba() {
        let dir = std::env::temp_dir().join(format!("deprocast-tv-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let ruta = dir.join("espacio.sqlite3");
        let _ = std::fs::remove_file(&ruta);
        let conn = crate::conectar(&ruta).unwrap();
        conn.execute(
            "INSERT INTO televisores (nombre, udn, ubicacion, control, anfitrion, visto_en, elegido)
             VALUES ('EShare-7603', 'uuid:1', 'http://192.168.0.20:1/', 'http://192.168.0.20:1/c', '192.168.0.20', 1, 0)",
            [],
        )
        .unwrap();
        let id: i64 = conn.query_row("SELECT id FROM televisores", [], |f| f.get(0)).unwrap();
        let valor = conectar(&conn, "", Some(id)).unwrap();
        assert_eq!(valor["conectado"], json!(true));
        assert_eq!(valor["nombre"], json!("EShare-7603"));
        let otra = ver(&conn).unwrap();
        assert_eq!(otra["conectado"], json!(true));
    }
}
