//! Criba intra plataforma. El voto, de Lautaro o de un agente, elige la acción.
//! 1–3 silencia. 4–6 agrega. 7–9 boostea. 10–12 elige lo fino.
//! La nota al pie no es el comentario público.

use rusqlite::{params, Connection, OptionalExtension};

use crate::{ahora_ms, corpus, fecha_local, Error, Result};

const BOOST: &[&str] = &["like", "retuit", "guardar", "compartir"];
const FINO: &[&str] = &["comentar", "seguir", "lista"];

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Efecto {
    pub posteo: i64,
    pub red: String,
    pub bloque: String,
    pub gesto: String,
    pub estado: String,
    pub pieza: Option<i64>,
}

pub fn bloque(peso: i64) -> Result<&'static str> {
    match peso {
        1..=3 => Ok("silenciar"),
        4..=6 => Ok("agregar"),
        7..=9 => Ok("boost"),
        10..=12 => Ok("fino"),
        _ => Err(Error("La criba de redes va de 1 a 12.".into())),
    }
}

pub fn asegurar(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS criba_cuentas (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           red TEXT NOT NULL,
           usuario TEXT NOT NULL,
           creada_en INTEGER NOT NULL,
           UNIQUE(red, usuario)
         );
         CREATE TABLE IF NOT EXISTS criba_posteos (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           red TEXT NOT NULL,
           usuario TEXT NOT NULL,
           url TEXT NOT NULL DEFAULT '',
           texto TEXT NOT NULL,
           fecha TEXT NOT NULL,
           estado TEXT NOT NULL DEFAULT 'sin_voto',
           pieza_id INTEGER,
           creada_en INTEGER NOT NULL
         );
         CREATE UNIQUE INDEX IF NOT EXISTS criba_posteos_url ON criba_posteos(red, url) WHERE url != '';
         CREATE TABLE IF NOT EXISTS criba_red_votos (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           posteo_id INTEGER NOT NULL,
           red TEXT NOT NULL,
           peso INTEGER NOT NULL,
           quien TEXT NOT NULL,
           bloque TEXT NOT NULL,
           gesto TEXT NOT NULL DEFAULT '',
           lista TEXT NOT NULL DEFAULT '',
           dicho TEXT NOT NULL DEFAULT '',
           estado TEXT NOT NULL DEFAULT 'vigente',
           creada_en INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS criba_silencios (
           red TEXT NOT NULL,
           usuario TEXT NOT NULL,
           posteo_id INTEGER NOT NULL,
           quien TEXT NOT NULL,
           creada_en INTEGER NOT NULL,
           PRIMARY KEY (red, usuario)
         );
         CREATE TABLE IF NOT EXISTS criba_listas (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           red TEXT NOT NULL,
           nombre TEXT NOT NULL,
           creada_en INTEGER NOT NULL,
           UNIQUE(red, nombre)
         );
         CREATE TABLE IF NOT EXISTS criba_lista_miembros (
           lista_id INTEGER NOT NULL,
           usuario TEXT NOT NULL,
           posteo_id INTEGER NOT NULL,
           PRIMARY KEY (lista_id, usuario)
         );
         CREATE TABLE IF NOT EXISTS criba_notas (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           posteo_id INTEGER NOT NULL,
           texto TEXT NOT NULL,
           entidad_id INTEGER,
           proyecto_id TEXT,
           creada_en INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS criba_ordenes (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           posteo_id INTEGER NOT NULL,
           red TEXT NOT NULL,
           usuario TEXT NOT NULL,
           bloque TEXT NOT NULL,
           gesto TEXT NOT NULL DEFAULT '',
           lista TEXT NOT NULL DEFAULT '',
           dicho TEXT NOT NULL DEFAULT '',
           estado TEXT NOT NULL,
           creada_en INTEGER NOT NULL
         );",
    )?;
    Ok(())
}

pub fn extraer(conn: &Connection, red: &str, usuario: &str, url: &str, texto: &str, fecha: &str) -> Result<i64> {
    let red = red_de(red)?;
    let usuario = usuario_de(usuario)?;
    let texto = texto.trim();
    if texto.is_empty() {
        return Err(Error("El posteo está vacío.".into()));
    }
    if silenciado(conn, &red, &usuario)? {
        return Err(Error(format!("{usuario} está silenciado en {red}.")));
    }
    let fecha = if fecha.trim().is_empty() { fecha_local() } else { fecha.trim().to_string() };
    let url = url.trim();
    if !url.is_empty() {
        if let Some(id) = conn
            .query_row(
                "SELECT id FROM criba_posteos WHERE red = ?1 AND url = ?2",
                params![red, url],
                |f| f.get(0),
            )
            .ok()
        {
            return Ok(id);
        }
    }
    conn.execute(
        "INSERT INTO criba_cuentas (red, usuario, creada_en) VALUES (?1, ?2, ?3) ON CONFLICT(red, usuario) DO NOTHING",
        params![red, usuario, ahora_ms()],
    )?;
    conn.execute(
        "INSERT INTO criba_posteos (red, usuario, url, texto, fecha, creada_en) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![red, usuario, url, texto, fecha, ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn votar(
    conn: &Connection,
    posteo: i64,
    peso: i64,
    quien: &str,
    gesto: &str,
    lista: &str,
    dicho: &str,
) -> Result<Efecto> {
    let quien = quien.trim();
    if quien.is_empty() {
        return Err(Error("El voto necesita quién.".into()));
    }
    let bloque = bloque(peso)?.to_string();
    let (red, usuario, texto) = leer_posteo(conn, posteo)?;
    let gesto = gesto.trim().to_lowercase();
    let lista = lista.trim();
    let dicho = dicho.trim();
    if bloque == "boost" && !gesto.is_empty() && gesto != "boost" && !BOOST.contains(&gesto.as_str()) {
        return Err(Error("El boost es like, retuit, guardar o compartir.".into()));
    }
    if bloque == "fino" && !gesto.is_empty() && !FINO.contains(&gesto.as_str()) {
        return Err(Error("Lo fino es comentar, seguir o lista.".into()));
    }
    if bloque == "fino" && gesto == "comentar" && dicho.is_empty() {
        return Err(Error("El comentario público necesita texto.".into()));
    }
    if bloque == "fino" && gesto == "lista" && lista.is_empty() {
        return Err(Error("La lista necesita nombre.".into()));
    }
    conn.execute(
        "UPDATE criba_red_votos SET estado = 'superado' WHERE posteo_id = ?1 AND estado = 'vigente'",
        [posteo],
    )?;
    conn.execute(
        "UPDATE criba_ordenes SET estado = 'superada' WHERE posteo_id = ?1 AND estado != 'superada'",
        [posteo],
    )?;
    conn.execute(
        "INSERT INTO criba_red_votos (posteo_id, red, peso, quien, bloque, gesto, lista, dicho, creada_en)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![posteo, red, peso, quien, bloque, gesto, lista, dicho, ahora_ms()],
    )?;
    let efecto = aplicar(conn, posteo, &red, &usuario, &texto, &bloque, &gesto, &lista, &dicho)?;
    reconciliar_silencio(conn, &red, &usuario)?;
    conn.execute("UPDATE criba_posteos SET estado = 'cribado' WHERE id = ?1", [posteo])?;
    Ok(efecto)
}

pub fn notar(conn: &Connection, posteo: i64, texto: &str, entidad: Option<i64>, proyecto: Option<&str>) -> Result<i64> {
    let texto = texto.trim();
    if texto.is_empty() {
        return Err(Error("La nota al pie está vacía.".into()));
    }
    let _ = posteo_id(conn, posteo)?;
    if let Some(id) = entidad {
        let esta: Option<i64> = conn.query_row("SELECT id FROM entidades WHERE id = ?1", [id], |f| f.get(0)).ok();
        if esta.is_none() {
            return Err(Error(format!("No está la entidad {id}.")));
        }
    }
    let proyecto = proyecto.map(str::trim).filter(|s| !s.is_empty());
    if let Some(id) = proyecto {
        let esta: Option<String> = conn
            .query_row("SELECT id FROM proyectos WHERE id = ?1", [id], |f| f.get(0))
            .ok();
        if esta.is_none() {
            return Err(Error(format!("No está el proyecto {id}.")));
        }
    }
    conn.execute(
        "INSERT INTO criba_notas (posteo_id, texto, entidad_id, proyecto_id, creada_en) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![posteo, texto, entidad, proyecto, ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn pendientes(conn: &Connection) -> Result<i64> {
    Ok(conn.query_row("SELECT COUNT(*) FROM criba_posteos WHERE estado = 'sin_voto'", [], |f| f.get(0))?)
}

pub fn jornada(conn: &Connection, fecha: &str) -> Result<serde_json::Value> {
    let fecha = if fecha.trim().is_empty() { fecha_local() } else { fecha.trim().to_string() };
    let mut stmt = conn.prepare(
        "SELECT id, red, usuario, texto FROM criba_posteos WHERE estado = 'sin_voto' AND fecha = ?1 ORDER BY id",
    )?;
    let filas = stmt.query_map(params![fecha], |f| {
        Ok((f.get::<_, i64>(0)?, f.get::<_, String>(1)?, f.get::<_, String>(2)?, f.get::<_, String>(3)?))
    })?;
    let mut posteos = Vec::new();
    for fila in filas {
        let (id, red, usuario, texto) = fila?;
        posteos.push(serde_json::json!({"id": id, "red": red, "usuario": usuario, "texto": texto}));
    }
    Ok(serde_json::json!({"fecha": fecha, "posteos": posteos}))
}

pub fn lineas(conn: &Connection) -> Result<Vec<String>> {
    let mut lineas = Vec::new();
    let mut stmt = conn.prepare("SELECT red, usuario FROM criba_cuentas ORDER BY red, usuario")?;
    let cuentas: Vec<(String, String)> = stmt.query_map([], |f| Ok((f.get(0)?, f.get(1)?)))?.collect::<std::result::Result<_, _>>()?;
    if !cuentas.is_empty() {
        lineas.push("Cuentas".into());
        for (red, usuario) in cuentas {
            lineas.push(format!("{red} · {usuario}"));
        }
    }
    let mut stmt = conn.prepare(
        "SELECT id, red, usuario, texto FROM criba_posteos WHERE estado = 'sin_voto' ORDER BY id DESC LIMIT 12",
    )?;
    let abiertos: Vec<(i64, String, String, String)> = stmt
        .query_map([], |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?, f.get(3)?)))?
        .collect::<std::result::Result<_, _>>()?;
    if !abiertos.is_empty() {
        lineas.push("Sin voto".into());
        for (id, red, usuario, texto) in abiertos {
            lineas.push(format!("#{id} {red} · {usuario} · {}", recorte(&texto)));
        }
    }
    let mut stmt = conn.prepare("SELECT red, usuario FROM criba_silencios ORDER BY red, usuario")?;
    let silencios: Vec<(String, String)> = stmt.query_map([], |f| Ok((f.get(0)?, f.get(1)?)))?.collect::<std::result::Result<_, _>>()?;
    if !silencios.is_empty() {
        lineas.push("Silencios".into());
        for (red, usuario) in silencios {
            lineas.push(format!("{red} · {usuario}"));
        }
    }
    let mut stmt = conn.prepare(
        "SELECT posteo_id, bloque, gesto, estado FROM criba_ordenes WHERE estado != 'superada' ORDER BY id DESC LIMIT 12",
    )?;
    let ordenes: Vec<(i64, String, String, String)> = stmt
        .query_map([], |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?, f.get(3)?)))?
        .collect::<std::result::Result<_, _>>()?;
    if !ordenes.is_empty() {
        lineas.push("Órdenes".into());
        for (id, bloque, gesto, estado) in ordenes {
            let gesto = if gesto.is_empty() { bloque } else { gesto };
            lineas.push(format!("#{id} {gesto} · {estado}"));
        }
    }
    Ok(lineas)
}

fn aplicar(
    conn: &Connection,
    posteo: i64,
    red: &str,
    usuario: &str,
    texto: &str,
    bloque: &str,
    gesto: &str,
    lista: &str,
    dicho: &str,
) -> Result<Efecto> {
    let mut pieza = None;
    let mut gesto_final = gesto.to_string();
    let mut estado = "hecha".to_string();
    match bloque {
        "silenciar" => {
            conn.execute(
                "INSERT INTO criba_silencios (red, usuario, posteo_id, quien, creada_en) VALUES (?1, ?2, ?3, '', ?4)
                 ON CONFLICT(red, usuario) DO UPDATE SET posteo_id = excluded.posteo_id",
                params![red, usuario, posteo, ahora_ms()],
            )?;
        }
        "agregar" => {
            let creada = corpus::ingerir(conn, &format!("{red} · {usuario}"), texto, "investigacion")?;
            pieza = Some(creada.id);
            conn.execute("UPDATE criba_posteos SET pieza_id = ?1 WHERE id = ?2", params![creada.id, posteo])?;
        }
        "boost" => {
            if gesto_final.is_empty() {
                gesto_final = "boost".into();
            }
            estado = "ordenada".into();
            orden(conn, posteo, red, usuario, bloque, &gesto_final, "", "", &estado)?;
        }
        "fino" => {
            if gesto_final.is_empty() {
                estado = "elegir".into();
            } else {
                if gesto_final == "lista" {
                    miembro(conn, red, lista, usuario, posteo)?;
                }
                estado = "ordenada".into();
            }
            orden(conn, posteo, red, usuario, bloque, &gesto_final, lista, dicho, &estado)?;
        }
        _ => return Err(Error(format!("Bloque desconocido: {bloque}"))),
    }
    Ok(Efecto {
        posteo,
        red: red.into(),
        bloque: bloque.into(),
        gesto: gesto_final,
        estado,
        pieza,
    })
}

fn orden(
    conn: &Connection,
    posteo: i64,
    red: &str,
    usuario: &str,
    bloque: &str,
    gesto: &str,
    lista: &str,
    dicho: &str,
    estado: &str,
) -> Result<()> {
    conn.execute(
        "INSERT INTO criba_ordenes (posteo_id, red, usuario, bloque, gesto, lista, dicho, estado, creada_en)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![posteo, red, usuario, bloque, gesto, lista, dicho, estado, ahora_ms()],
    )?;
    Ok(())
}

fn miembro(conn: &Connection, red: &str, nombre: &str, usuario: &str, posteo: i64) -> Result<()> {
    conn.execute(
        "INSERT INTO criba_listas (red, nombre, creada_en) VALUES (?1, ?2, ?3) ON CONFLICT(red, nombre) DO NOTHING",
        params![red, nombre, ahora_ms()],
    )?;
    let lista: i64 = conn.query_row(
        "SELECT id FROM criba_listas WHERE red = ?1 AND nombre = ?2",
        params![red, nombre],
        |f| f.get(0),
    )?;
    conn.execute(
        "INSERT INTO criba_lista_miembros (lista_id, usuario, posteo_id) VALUES (?1, ?2, ?3)
         ON CONFLICT(lista_id, usuario) DO UPDATE SET posteo_id = excluded.posteo_id",
        params![lista, usuario, posteo],
    )?;
    Ok(())
}

fn reconciliar_silencio(conn: &Connection, red: &str, usuario: &str) -> Result<()> {
    let n: i64 = conn.query_row(
        "SELECT COUNT(*) FROM criba_red_votos v
         JOIN criba_posteos p ON p.id = v.posteo_id
         WHERE v.estado = 'vigente' AND v.bloque = 'silenciar' AND p.red = ?1 AND p.usuario = ?2",
        params![red, usuario],
        |f| f.get(0),
    )?;
    if n == 0 {
        conn.execute("DELETE FROM criba_silencios WHERE red = ?1 AND usuario = ?2", params![red, usuario])?;
    }
    Ok(())
}

fn silenciado(conn: &Connection, red: &str, usuario: &str) -> Result<bool> {
    let n: i64 = conn.query_row(
        "SELECT COUNT(*) FROM criba_silencios WHERE red = ?1 AND usuario = ?2",
        params![red, usuario],
        |f| f.get(0),
    )?;
    Ok(n > 0)
}

fn leer_posteo(conn: &Connection, id: i64) -> Result<(String, String, String)> {
    conn.query_row(
        "SELECT red, usuario, texto FROM criba_posteos WHERE id = ?1",
        [id],
        |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?)),
    )
    .optional()?
    .ok_or_else(|| Error(format!("No está el posteo {id}.")))
}

fn posteo_id(conn: &Connection, id: i64) -> Result<i64> {
    conn.query_row("SELECT id FROM criba_posteos WHERE id = ?1", [id], |f| f.get(0))
        .optional()?
        .ok_or_else(|| Error(format!("No está el posteo {id}.")))
}

fn red_de(red: &str) -> Result<String> {
    let red = red.trim().to_lowercase();
    if red.is_empty() {
        return Err(Error("La criba necesita la red.".into()));
    }
    Ok(red)
}

fn usuario_de(usuario: &str) -> Result<String> {
    let usuario = usuario.trim();
    if usuario.is_empty() {
        return Err(Error("La criba necesita el usuario.".into()));
    }
    Ok(usuario.to_string())
}

fn recorte(texto: &str) -> String {
    let mut corto: String = texto.chars().take(80).collect();
    if texto.chars().count() > 80 {
        corto.push('…');
    }
    corto
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{conectar, entidades};

    fn espacio() -> Connection {
        let ruta = std::env::temp_dir().join(format!(
            "criba-red-{}-{:?}-{}.sqlite3",
            std::process::id(),
            std::thread::current().id(),
            ahora_ms()
        ));
        let _ = std::fs::remove_file(&ruta);
        conectar(&ruta).unwrap()
    }

    #[test]
    fn son_cuatro_bloques_de_tres() {
        for peso in 1..=3 {
            assert_eq!(bloque(peso).unwrap(), "silenciar");
        }
        for peso in 4..=6 {
            assert_eq!(bloque(peso).unwrap(), "agregar");
        }
        for peso in 7..=9 {
            assert_eq!(bloque(peso).unwrap(), "boost");
        }
        for peso in 10..=12 {
            assert_eq!(bloque(peso).unwrap(), "fino");
        }
        assert!(bloque(0).is_err());
        assert!(bloque(13).is_err());
    }

    #[test]
    fn el_tres_silencia_en_esa_red_y_el_otro_lado_sigue() {
        let conn = espacio();
        let id = extraer(&conn, "Mastodon", "slop", "", "compra esto", "").unwrap();
        let efecto = votar(&conn, id, 3, "lautaro", "", "", "").unwrap();
        assert_eq!(efecto.bloque, "silenciar");
        assert!(extraer(&conn, "mastodon", "slop", "", "otro", "").is_err());
        assert!(extraer(&conn, "x", "slop", "", "en otra red", "").is_ok());
    }

    #[test]
    fn el_cuatro_agrega_y_no_ordena_un_gesto() {
        let conn = espacio();
        let id = extraer(&conn, "x", "ada", "https://x/ada/1", "una cita", "2026-11-25").unwrap();
        let efecto = votar(&conn, id, 4, "agente-1", "", "", "").unwrap();
        assert_eq!(efecto.bloque, "agregar");
        assert_eq!(efecto.estado, "hecha");
        assert!(efecto.pieza.is_some());
        let ordenes: i64 = conn
            .query_row("SELECT COUNT(*) FROM criba_ordenes WHERE posteo_id = ?1", [id], |f| f.get(0))
            .unwrap();
        assert_eq!(ordenes, 0);
        let otra = extraer(&conn, "x", "ada", "https://x/ada/1", "una cita", "").unwrap();
        assert_eq!(otra, id);
    }

    #[test]
    fn el_ocho_ordena_el_boost_y_el_once_pide_lo_fino() {
        let conn = espacio();
        let id = extraer(&conn, "x", "ada", "", "vale la pena", "").unwrap();
        let boost = votar(&conn, id, 8, "lautaro", "like", "", "").unwrap();
        assert_eq!(boost.bloque, "boost");
        assert_eq!(boost.gesto, "like");
        assert_eq!(boost.estado, "ordenada");
        let fino = votar(&conn, id, 11, "lautaro", "", "", "").unwrap();
        assert_eq!(fino.bloque, "fino");
        assert_eq!(fino.estado, "elegir");
        assert!(votar(&conn, id, 12, "lautaro", "comentar", "", "").is_err());
        let comentado = votar(&conn, id, 12, "lautaro", "comentar", "", "esto dialoga con el taller").unwrap();
        assert_eq!(comentado.estado, "ordenada");
        let listado = votar(&conn, id, 10, "lautaro", "lista", "orfebrería", "").unwrap();
        assert_eq!(listado.gesto, "lista");
        let miembro: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM criba_lista_miembros m
                 JOIN criba_listas l ON l.id = m.lista_id
                 WHERE l.red = 'x' AND l.nombre = 'orfebrería' AND m.usuario = 'ada'",
                [],
                |f| f.get(0),
            )
            .unwrap();
        assert_eq!(miembro, 1);
    }

    #[test]
    fn la_nota_al_pie_ata_una_entidad_que_ya_esta() {
        let conn = espacio();
        let id = extraer(&conn, "x", "ada", "", "sobre el puente", "").unwrap();
        votar(&conn, id, 6, "lautaro", "", "", "").unwrap();
        assert!(notar(&conn, id, "va con el proyecto", Some(99), None).is_err());
        let entidad = entidades::alta(&conn, "proyecto", "Puente", None).unwrap();
        let nota = notar(&conn, id, "va con el puente", Some(entidad.id), None).unwrap();
        assert!(nota > 0);
    }
}
