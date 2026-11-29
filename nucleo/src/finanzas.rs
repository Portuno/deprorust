//! Finanzas: tesorero, monedero, compras, reservas y el benchmark. Firmar no mueve plata.

use rusqlite::{params, Connection};

use crate::{ahora_ms, validar, Error, Result};

const TOPE_DEFECTO: f64 = 1000.0;

pub fn movimiento(conn: &Connection, fecha: &str, tipo: &str, monto: &str, detalle: &str, origen: &str) -> Result<i64> {
    let tipo = if tipo == "ingreso" { "ingreso" } else { "gasto" };
    if ya(conn, fecha, monto, detalle)? {
        return existente(conn, fecha, monto, detalle);
    }
    conn.execute(
        "INSERT INTO movimientos (fecha, tipo, monto, detalle, origen, creada_en) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![fecha, tipo, monto.trim(), detalle.trim(), origen, ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn importar_csv(conn: &Connection, csv: &str) -> Result<i64> {
    let mut n = 0i64;
    for linea in csv.lines().skip(1) {
        let cols: Vec<&str> = linea.split(',').map(str::trim).collect();
        if cols.len() < 3 {
            continue;
        }
        let antes = contar(conn)?;
        movimiento(conn, cols[0], "gasto", cols[1], cols[2], "csv")?;
        if contar(conn)? > antes {
            n += 1;
        }
    }
    Ok(n)
}

pub fn sugerir(conn: &Connection, monto: f64, descripcion: &str, dicho: &str) -> Result<Option<i64>> {
    if monto == 0.0 {
        return Ok(None);
    }
    let fecha = crate::fecha_local();
    let ya: i64 = conn.query_row(
        "SELECT COUNT(*) FROM movimientos_sugeridos WHERE ABS(monto - ?1) < 0.01 AND fecha = ?2 AND estado != 'descartado'",
        rusqlite::params![monto, fecha],
        |f| f.get(0),
    )?;
    if ya > 0 {
        return Ok(None);
    }
    conn.execute(
        "INSERT INTO movimientos_sugeridos (fecha, monto, moneda, descripcion, dicho, estado, creado_en)
         VALUES (?1, ?2, '', ?3, ?4, 'pendiente', ?5)",
        rusqlite::params![fecha, monto, descripcion.trim(), dicho.trim(), ahora_ms()],
    )?;
    Ok(Some(conn.last_insert_rowid()))
}

pub fn aceptar_sugerido(conn: &Connection, id: i64) -> Result<i64> {
    let (fecha, monto, descripcion, estado): (String, f64, String, String) = conn.query_row(
        "SELECT fecha, monto, descripcion, estado FROM movimientos_sugeridos WHERE id = ?1",
        [id],
        |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?, f.get(3)?)),
    )?;
    if estado != "pendiente" {
        return Err(Error(format!("El monto #{id} ya está {estado}.")));
    }
    let tipo = if monto < 0.0 { "gasto" } else { "ingreso" };
    let mov = movimiento(conn, &fecha, tipo, &format!("{:.2}", monto.abs()), &descripcion, "escriba")?;
    conn.execute(
        "UPDATE movimientos_sugeridos SET estado = 'aceptado', movimiento_id = ?1 WHERE id = ?2",
        rusqlite::params![mov, id],
    )?;
    Ok(mov)
}

pub fn descartar_sugerido(conn: &Connection, id: i64) -> Result<()> {
    conn.execute(
        "UPDATE movimientos_sugeridos SET estado = 'descartado' WHERE id = ?1 AND estado = 'pendiente'",
        [id],
    )?;
    Ok(())
}

pub fn resumen_mes(conn: &Connection, fecha: &str) -> Result<serde_json::Value> {
    let mes = fecha.chars().take(7).collect::<String>();
    let mut stmt = conn.prepare("SELECT tipo, monto FROM movimientos WHERE fecha LIKE ?1")?;
    let filas: Vec<(String, String)> = stmt
        .query_map([format!("{mes}%")], |f| Ok((f.get(0)?, f.get(1)?)))?
        .collect::<std::result::Result<_, _>>()?;
    let mut ingresos = 0.0;
    let mut gastos = 0.0;
    for (tipo, monto) in filas {
        let n: f64 = monto.replace(',', ".").parse().unwrap_or(0.0);
        if tipo == "ingreso" {
            ingresos += n;
        } else {
            gastos += n;
        }
    }
    let meta: Option<f64> = conn
        .query_row("SELECT valor FROM ajustes WHERE clave = 'meta_ingresos_mes'", [], |f| f.get::<_, String>(0))
        .ok()
        .and_then(|s| s.parse().ok());
    Ok(serde_json::json!({
        "mes": mes,
        "ingresos": ingresos,
        "gastos": gastos,
        "neto": ingresos - gastos,
        "meta": meta,
    }))
}

pub fn ritmo_meta(conn: &Connection, fecha: &str) -> Result<Option<serde_json::Value>> {
    let resumen = resumen_mes(conn, fecha)?;
    let Some(meta) = resumen.get("meta").and_then(|v| v.as_f64()) else {
        return Ok(None);
    };
    let entro = resumen.get("ingresos").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let dia: u32 = fecha.get(8..10).and_then(|d| d.parse().ok()).unwrap_or(1);
    let dias_quedan = (30u32.saturating_sub(dia)).max(1);
    let falta = (meta - entro).max(0.0);
    Ok(Some(serde_json::json!({
        "meta": meta,
        "entro": entro,
        "falta": falta,
        "diasQuedan": dias_quedan,
        "porDia": falta / dias_quedan as f64,
    })))
}

pub fn mes(conn: &Connection, fecha: &str) -> Result<f64> {
    let mes = &fecha.chars().take(7).collect::<String>();
    let mut stmt = conn.prepare("SELECT tipo, monto FROM movimientos WHERE fecha LIKE ?1")?;
    let filas: Vec<(String, String)> = stmt
        .query_map([format!("{mes}%")], |f| Ok((f.get(0)?, f.get(1)?)))?
        .collect::<std::result::Result<_, _>>()?;
    let mut total = 0.0;
    for (tipo, monto) in filas {
        let n: f64 = monto.replace(',', ".").parse().unwrap_or(0.0);
        if tipo == "ingreso" {
            total += n;
        } else {
            total -= n;
        }
    }
    Ok(total)
}

pub fn cuenta(conn: &Connection, nombre: &str, tipo: &str) -> Result<i64> {
    let tipo = match tipo {
        "banco" | "reserva" | "inversion" | "arca" | "caja" => tipo,
        _ => "caja",
    };
    if let Ok(id) = conn.query_row(
        "SELECT id FROM tesoro_cuentas WHERE nombre = ?1",
        [nombre.trim()],
        |f| f.get(0),
    ) {
        return Ok(id);
    }
    conn.execute(
        "INSERT INTO tesoro_cuentas (nombre, tipo, creada_en) VALUES (?1, ?2, ?3)",
        params![nombre.trim(), tipo, ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn proponer(conn: &Connection, nombre: &str, monto: &str, detalle: &str) -> Result<i64> {
    let valor: f64 = monto.replace(',', ".").parse().unwrap_or(0.0);
    let tope = tope(conn)?;
    if valor.abs() > tope {
        return Err(Error(format!("El asiento pasa el tope de {tope}.")));
    }
    let cuenta = cuenta(conn, nombre, "caja")?;
    conn.execute(
        "INSERT INTO tesoro_asientos (cuenta_id, monto, detalle, estado, creada_en) VALUES (?1, ?2, ?3, 'propuesta', ?4)",
        params![cuenta, monto.trim(), detalle.trim(), ahora_ms()],
    )?;
    let id = conn.last_insert_rowid();
    validar::anotar(
        conn,
        "tesoro_firmar",
        &format!("Firmar {monto} en {nombre}"),
        &serde_json::json!({ "id": id, "texto": detalle, "confirmado": true }),
    )?;
    Ok(id)
}

pub fn firmar(conn: &Connection, id: i64, args: &serde_json::Value) -> Result<()> {
    validar::exigir(conn, "tesoro_firmar", args)?;
    let n = conn.execute(
        "UPDATE tesoro_asientos SET estado = 'firmado' WHERE id = ?1 AND estado = 'propuesta'",
        [id],
    )?;
    if n == 0 {
        return Err(Error(format!("No hay un asiento propuesto #{id}.")));
    }
    Ok(())
}

pub fn compra(conn: &Connection, texto: &str) -> Result<i64> {
    conn.execute(
        "INSERT INTO compras (texto, creada_en) VALUES (?1, ?2)",
        params![texto.trim(), ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn reserva(conn: &Connection, texto: &str, cuando: &str) -> Result<i64> {
    conn.execute(
        "INSERT INTO reservas (texto, cuando, creada_en) VALUES (?1, ?2, ?3)",
        params![texto.trim(), cuando.trim(), ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn aviso(conn: &Connection, texto: &str, vence: &str) -> Result<i64> {
    conn.execute(
        "INSERT INTO avisos_pago (texto, vence, creada_en) VALUES (?1, ?2, ?3)",
        params![texto.trim(), vence.trim(), ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn benchmark(conn: &Connection, modelo: &str, puntaje: f64) -> Result<i64> {
    conn.execute(
        "INSERT INTO benchmark (modelo, puntaje, creada_en) VALUES (?1, ?2, ?3)",
        params![modelo.trim(), puntaje, ahora_ms()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn recomendar(conn: &Connection) -> Result<Option<String>> {
    Ok(conn
        .query_row(
            "SELECT modelo FROM benchmark ORDER BY puntaje DESC, id DESC LIMIT 1",
            [],
            |f| f.get(0),
        )
        .ok())
}

fn ya(conn: &Connection, fecha: &str, monto: &str, detalle: &str) -> Result<bool> {
    let n: i64 = conn.query_row(
        "SELECT COUNT(*) FROM movimientos WHERE fecha = ?1 AND monto = ?2 AND detalle = ?3",
        params![fecha, monto.trim(), detalle.trim()],
        |f| f.get(0),
    )?;
    Ok(n > 0)
}

fn existente(conn: &Connection, fecha: &str, monto: &str, detalle: &str) -> Result<i64> {
    Ok(conn.query_row(
        "SELECT id FROM movimientos WHERE fecha = ?1 AND monto = ?2 AND detalle = ?3 ORDER BY id LIMIT 1",
        params![fecha, monto.trim(), detalle.trim()],
        |f| f.get(0),
    )?)
}

fn contar(conn: &Connection) -> Result<i64> {
    Ok(conn.query_row("SELECT COUNT(*) FROM movimientos", [], |f| f.get(0))?)
}

fn tope(conn: &Connection) -> Result<f64> {
    let crudo: Option<String> = conn
        .query_row("SELECT valor FROM ajustes WHERE clave = 'tesoro_tope'", [], |f| f.get(0))
        .ok();
    Ok(crudo.and_then(|s| s.parse().ok()).unwrap_or(TOPE_DEFECTO))
}
