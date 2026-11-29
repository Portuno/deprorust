//! El corpus, copiado en lo esencial de la 1.0: fuentes de fábrica, piezas y búsqueda FTS5 con cita.

use rusqlite::{params, Connection, OptionalExtension};

use crate::{ahora_ms, Error, Result};

const VACIAS: &[&str] = &[
    "para", "como", "pero", "esto", "esta", "este", "todo", "todos", "porque", "cuando", "donde",
    "sobre", "entre", "desde", "hasta", "tiene", "hace", "muy", "mas", "sus", "les", "que", "con",
    "una", "uno", "los", "las", "del", "por", "sin", "hay", "ser", "fue", "son", "the", "and",
    "with", "that", "this", "from",
];

pub const NIVELES: &[&str] = &["propia", "mia", "primaria", "investigacion", "generada"];
pub const TIPOS: &[&str] = &["materia", "referencia", "ficha", "lista", "enlace"];

const FUENTES: &[(&str, &str, &str, &str)] = &[
    (
        "operador",
        "Operador",
        "propia",
        "Lo que cargás a mano: notas, textos, archivos.",
    ),
    (
        "deprocast-0.7",
        "Deprocast 0.7",
        "propia",
        "Las instancias 0.7.x. Cada carga cuelga su subfuente de acá.",
    ),
    ("web", "Web", "primaria", "Lo que traen los crawlers."),
    (
        "agentes",
        "Agentes",
        "generada",
        "Lo que producen los agentes de la liga.",
    ),
];

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Pieza {
    pub id: i64,
    pub titulo: String,
    pub contenido: String,
    pub nivel: String,
    pub fuente: String,
}

const COLUMNAS_PIEZA: &[(&str, &str)] = &[
    ("etiquetas", "TEXT"),
    ("autor", "TEXT"),
    ("peso", "INTEGER"),
    ("url", "TEXT"),
    ("fecha", "TEXT"),
    ("entidades", "TEXT"),
    ("datos", "TEXT"),
    ("meta", "TEXT"),
    ("origen_id", "TEXT"),
    ("carga_id", "INTEGER"),
];

pub fn asegurar(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS fuentes (
           id TEXT PRIMARY KEY,
           nombre TEXT NOT NULL,
           nivel TEXT NOT NULL,
           descripcion TEXT,
           padre_id TEXT REFERENCES fuentes(id),
           sistema INTEGER NOT NULL DEFAULT 0,
           creada_en INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS corpus (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           fuente TEXT NOT NULL,
           nivel TEXT NOT NULL DEFAULT 'propia',
           tipo TEXT NOT NULL DEFAULT 'materia',
           titulo TEXT NOT NULL,
           contenido TEXT NOT NULL,
           estado TEXT NOT NULL DEFAULT 'crudo',
           etiquetas TEXT,
           autor TEXT,
           peso INTEGER,
           url TEXT,
           fecha TEXT,
           entidades TEXT,
           datos TEXT,
           meta TEXT,
           origen_id TEXT,
           carga_id INTEGER,
           creado_en INTEGER NOT NULL
         );",
    )?;
    migrar_columnas(conn)?;
    conn.execute_batch(
        "CREATE VIRTUAL TABLE IF NOT EXISTS corpus_fts USING fts5(
           titulo, contenido, etiquetas, autor,
           content='corpus', content_rowid='id',
           tokenize='unicode61 remove_diacritics 2'
         );
         CREATE TRIGGER IF NOT EXISTS corpus_fts_ai AFTER INSERT ON corpus BEGIN
           INSERT INTO corpus_fts(rowid, titulo, contenido, etiquetas, autor)
           VALUES (new.id, new.titulo, new.contenido, new.etiquetas, new.autor);
         END;
         CREATE TRIGGER IF NOT EXISTS corpus_fts_ad AFTER DELETE ON corpus BEGIN
           INSERT INTO corpus_fts(corpus_fts, rowid, titulo, contenido, etiquetas, autor)
           VALUES ('delete', old.id, old.titulo, old.contenido, old.etiquetas, old.autor);
         END;
         CREATE TRIGGER IF NOT EXISTS corpus_fts_au AFTER UPDATE OF titulo, contenido, etiquetas, autor ON corpus BEGIN
           INSERT INTO corpus_fts(corpus_fts, rowid, titulo, contenido, etiquetas, autor)
           VALUES ('delete', old.id, old.titulo, old.contenido, old.etiquetas, old.autor);
           INSERT INTO corpus_fts(rowid, titulo, contenido, etiquetas, autor)
           VALUES (new.id, new.titulo, new.contenido, new.etiquetas, new.autor);
         END;",
    )?;
    conn.execute_batch(
        "CREATE UNIQUE INDEX IF NOT EXISTS corpus_origen ON corpus(origen_id);
         CREATE INDEX IF NOT EXISTS corpus_fuente ON corpus(fuente, nivel);
         INSERT INTO corpus_fts(corpus_fts) VALUES('rebuild');",
    )?;
    let ahora = ahora_ms();
    for (id, nombre, nivel, descripcion) in FUENTES {
        conn.execute(
            "INSERT OR IGNORE INTO fuentes (id, nombre, nivel, descripcion, padre_id, sistema, creada_en)
             VALUES (?1, ?2, ?3, ?4, NULL, 1, ?5)",
            params![id, nombre, nivel, descripcion, ahora],
        )?;
    }
    Ok(())
}

fn migrar_columnas(conn: &Connection) -> Result<()> {
    let mut info = conn.prepare("PRAGMA table_info(corpus)")?;
    let existentes: std::collections::HashSet<String> = info
        .query_map([], |fila| fila.get::<_, String>(1))?
        .collect::<std::result::Result<_, _>>()?;
    for (nombre, tipo) in COLUMNAS_PIEZA {
        if !existentes.contains(*nombre) {
            conn.execute(
                &format!("ALTER TABLE corpus ADD COLUMN {nombre} {tipo}"),
                [],
            )?;
        }
    }
    Ok(())
}

pub fn ingerir(conn: &Connection, titulo: &str, contenido: &str, nivel: &str) -> Result<Pieza> {
    let contenido = contenido.trim();
    if contenido.is_empty() {
        return Err(Error("Nada que ingerir: el contenido está vacío.".into()));
    }
    let nivel = normalizar_nivel(nivel);
    if !NIVELES.contains(&nivel) {
        return Err(Error(format!("Nivel desconocido: {nivel}")));
    }
    let titulo = titulo_de(titulo, contenido);
    let ahora = ahora_ms();
    conn.execute(
        "INSERT INTO corpus (fuente, nivel, tipo, titulo, contenido, estado, creado_en)
         VALUES ('operador', ?1, 'materia', ?2, ?3, 'crudo', ?4)",
        params![nivel, titulo, contenido, ahora],
    )?;
    let id = conn.last_insert_rowid();
    Ok(Pieza {
        id,
        titulo,
        contenido: contenido.into(),
        nivel: nivel.into(),
        fuente: "operador".into(),
    })
}

/// Un `.txt` entra entero. Un `.md` con dos o más títulos `#` o `##` entra partido por sección.
/// El mismo `origen_id` no crea otra pieza.
pub fn ingerir_archivo(conn: &Connection, nombre: &str, texto: &str) -> Result<Vec<Pieza>> {
    let texto = texto.trim();
    if texto.is_empty() {
        return Err(Error("Nada que ingerir: el archivo está vacío.".into()));
    }
    let base = titulo_archivo(nombre);
    let partes = if es_markdown(nombre) {
        let secs = secciones(texto);
        if secs.len() >= 2 {
            secs.into_iter()
                .enumerate()
                .map(|(i, (titulo, cuerpo))| {
                    (
                        format!("{base} · {titulo}"),
                        cuerpo.trim().to_string(),
                        format!("texto:{nombre}:seccion:{i}"),
                    )
                })
                .collect()
        } else {
            vec![(
                base.clone(),
                texto.to_string(),
                format!("texto:{nombre}:entero"),
            )]
        }
    } else {
        vec![(
            base.clone(),
            texto.to_string(),
            format!("texto:{nombre}:entero"),
        )]
    };
    let mut piezas = Vec::new();
    for (titulo, contenido, origen) in partes {
        if contenido.trim().is_empty() {
            continue;
        }
        piezas.push(insertar(conn, &titulo, &contenido, &origen)?);
    }
    if piezas.is_empty() {
        return Err(Error("Nada que ingerir: el archivo está vacío.".into()));
    }
    Ok(piezas)
}

fn insertar(conn: &Connection, titulo: &str, contenido: &str, origen_id: &str) -> Result<Pieza> {
    let titulo: String = titulo.trim().chars().take(300).collect();
    let titulo = if titulo.is_empty() {
        "(sin título)".to_string()
    } else {
        titulo
    };
    let ahora = ahora_ms();
    let cambios = conn.execute(
        "INSERT OR IGNORE INTO corpus
           (fuente, nivel, tipo, titulo, contenido, estado, origen_id, creado_en)
         VALUES ('operador', 'propia', 'materia', ?1, ?2, 'crudo', ?3, ?4)",
        params![titulo, contenido, origen_id, ahora],
    )?;
    if cambios == 0 {
        return leer_origen(conn, origen_id);
    }
    Ok(Pieza {
        id: conn.last_insert_rowid(),
        titulo,
        contenido: contenido.into(),
        nivel: "propia".into(),
        fuente: "operador".into(),
    })
}

pub fn leer(conn: &Connection, id: i64) -> Result<Pieza> {
    conn.query_row(
        "SELECT id, titulo, contenido, nivel, fuente FROM corpus WHERE id = ?1",
        [id],
        fila_pieza,
    )
    .optional()?
    .ok_or_else(|| Error(format!("No existe la pieza {id}.")))
}

fn fila_pieza(fila: &rusqlite::Row<'_>) -> rusqlite::Result<Pieza> {
    Ok(Pieza {
        id: fila.get(0)?,
        titulo: fila.get(1)?,
        contenido: fila.get(2)?,
        nivel: fila.get(3)?,
        fuente: fila.get(4)?,
    })
}

fn leer_origen(conn: &Connection, origen_id: &str) -> Result<Pieza> {
    conn.query_row(
        "SELECT id, titulo, contenido, nivel, fuente FROM corpus WHERE origen_id = ?1",
        [origen_id],
        fila_pieza,
    )
    .map_err(|_| Error(format!("No encontré la pieza de origen {origen_id}.")))
}

fn es_markdown(nombre: &str) -> bool {
    let nombre = nombre.to_lowercase();
    nombre.ends_with(".md") || nombre.ends_with(".markdown")
}

fn titulo_archivo(nombre: &str) -> String {
    let nombre = std::path::Path::new(nombre)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(nombre);
    let lower = nombre.to_lowercase();
    let corte = [".markdown", ".txt", ".md"]
        .iter()
        .find(|ext| lower.ends_with(*ext))
        .map(|ext| nombre.len() - ext.len());
    match corte {
        Some(n) if n > 0 => nombre[..n].to_string(),
        _ => nombre.to_string(),
    }
}

fn secciones(md: &str) -> Vec<(String, String)> {
    let mut partes = Vec::new();
    let mut actual: Option<(String, String)> = None;
    for linea in md.split('\n') {
        if let Some(titulo) = titulo_seccion(linea) {
            if let Some((titulo, cuerpo)) = actual.take() {
                if !cuerpo.trim().is_empty() {
                    partes.push((titulo, cuerpo));
                }
            }
            actual = Some((titulo, String::new()));
        } else if let Some((_, cuerpo)) = actual.as_mut() {
            cuerpo.push_str(linea);
            cuerpo.push('\n');
        }
    }
    if let Some((titulo, cuerpo)) = actual {
        if !cuerpo.trim().is_empty() {
            partes.push((titulo, cuerpo));
        }
    }
    partes
}

fn titulo_seccion(linea: &str) -> Option<String> {
    let hashes = linea.bytes().take_while(|b| *b == b'#').count();
    if !(1..=2).contains(&hashes) {
        return None;
    }
    let resto = &linea[hashes..];
    if !resto.starts_with(char::is_whitespace) {
        return None;
    }
    let titulo = resto.trim();
    if titulo.is_empty() {
        None
    } else {
        Some(titulo.to_string())
    }
}

pub fn buscar(conn: &Connection, consulta: &str, limite: i64) -> Result<Vec<Pieza>> {
    let Some(q) = consulta_fts(consulta) else {
        return Ok(Vec::new());
    };
    let limite = limite.clamp(1, 20);
    let mut stmt = conn.prepare(
        "SELECT c.id, c.titulo, c.contenido, c.nivel, c.fuente
         FROM corpus_fts JOIN corpus c ON c.id = corpus_fts.rowid
         WHERE corpus_fts MATCH ?1 AND c.estado != 'retirada'
         ORDER BY c.nivel = 'generada', c.peso IS 0, c.estado = 'disponible' DESC,
                  bm25(corpus_fts, 3.0, 1.0, 2.0, 1.0) - COALESCE(c.peso, 0) * 0.15
         LIMIT ?2",
    )?;
    let filas = stmt.query_map(params![q, limite], |fila| {
        Ok(Pieza {
            id: fila.get(0)?,
            titulo: fila.get(1)?,
            contenido: fila.get(2)?,
            nivel: fila.get(3)?,
            fuente: fila.get(4)?,
        })
    })?;
    let mut piezas = Vec::new();
    for fila in filas {
        piezas.push(fila?);
    }
    Ok(piezas)
}

pub fn citar(piezas: &[Pieza]) -> String {
    let mut texto = String::new();
    for pieza in piezas {
        let extracto: String = pieza.contenido.chars().take(400).collect();
        texto.push_str(&format!("{} [#{}]\n{extracto}\n\n", pieza.titulo, pieza.id));
    }
    texto
}

fn titulo_de(titulo: &str, contenido: &str) -> String {
    let titulo = titulo.trim();
    if !titulo.is_empty() {
        return titulo.chars().take(120).collect();
    }
    let linea = contenido
        .lines()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("Nota");
    let corto: String = linea.trim().chars().take(80).collect();
    if corto.is_empty() {
        "Nota".into()
    } else {
        corto
    }
}

fn consulta_fts(texto: &str) -> Option<String> {
    let mut vistas = std::collections::BTreeSet::new();
    let mut consulta = String::new();
    for palabra in palabras(texto) {
        if !vistas.insert(palabra.clone()) {
            continue;
        }
        if vistas.len() > 24 {
            break;
        }
        if !consulta.is_empty() {
            consulta.push_str(" OR ");
        }
        consulta.push('"');
        consulta.push_str(&palabra);
        consulta.push_str("\"*");
    }
    if consulta.is_empty() {
        None
    } else {
        Some(consulta)
    }
}

fn palabras(s: &str) -> Vec<String> {
    let mut salida = Vec::new();
    let mut actual = String::new();
    for c in s.to_lowercase().chars().map(sin_tilde) {
        if c.is_ascii_alphanumeric() || c == 'ñ' {
            actual.push(c);
        } else if !actual.is_empty() {
            guardar(&mut salida, &mut actual);
        }
    }
    if !actual.is_empty() {
        guardar(&mut salida, &mut actual);
    }
    salida
}

fn guardar(salida: &mut Vec<String>, actual: &mut String) {
    if actual.chars().count() >= 3 && !VACIAS.contains(&actual.as_str()) {
        salida.push(std::mem::take(actual));
    } else {
        actual.clear();
    }
}

fn normalizar_nivel(nivel: &str) -> &str {
    match nivel.trim() {
        "" | "propia" => "propia",
        "mia" | "mía" => "mia",
        "primaria" => "primaria",
        "investigacion" | "investigación" => "investigacion",
        "generada" => "generada",
        otro => otro,
    }
}

fn sin_tilde(c: char) -> char {
    match c {
        'á' | 'à' | 'ä' | 'â' => 'a',
        'é' | 'è' | 'ë' | 'ê' => 'e',
        'í' | 'ì' | 'ï' | 'î' => 'i',
        'ó' | 'ò' | 'ö' | 'ô' => 'o',
        'ú' | 'ù' | 'ü' | 'û' => 'u',
        otro => otro,
    }
}
