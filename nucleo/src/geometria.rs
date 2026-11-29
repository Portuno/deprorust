//! La Matriz 72: 8 dominios × 9 oficios. El nombre de una página lo pone el operador.

use crate::{Error, Result};

pub const DOMINIOS: &[&str] = &[
    "Captura", "Criba", "Biblioteca", "Memoria", "Territorio", "Finanzas", "Derecho", "Vitalidad",
];

const IPO: &[&str] = &["Input", "Procesamiento", "Output"];
const CMA: &[&str] = &["Cuerpo", "Mente", "Alma"];

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Celda {
    pub numero: i64,
    pub etiqueta: String,
    pub dominio: String,
    pub oficio: i64,
    pub ipo: String,
    pub cma: String,
}

pub fn celda(numero: i64) -> Result<Celda> {
    if !(1..=72).contains(&numero) {
        return Err(Error(format!("Celda fuera de la matriz: {numero}")));
    }
    let indice = numero - 1;
    let oficio = indice % 9;
    Ok(Celda {
        numero,
        etiqueta: format!("{numero:02}"),
        dominio: DOMINIOS[(indice / 9) as usize].to_string(),
        oficio,
        ipo: IPO[(oficio / 3) as usize].to_string(),
        cma: CMA[(oficio % 3) as usize].to_string(),
    })
}

pub fn describir(numero: i64) -> Result<String> {
    let c = celda(numero)?;
    Ok(format!("{} · {} · {}·{}", c.etiqueta, c.dominio, c.ipo, c.cma))
}
