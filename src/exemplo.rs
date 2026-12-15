//! Dados da demo = o arquivo de `exemplo/` (embutido na compilação),
//! para a demonstração ser determinística e 100% offline.

use crate::json;
use crate::nucleo::{analisar_turno, turno_do_json, Turno, HOJE_DEMO};

pub const PORTARIA_JSON: &str = include_str!("../exemplo/portaria.json");

pub fn turno_demo() -> Turno {
    turno_do_json(&json::analisar(PORTARIA_JSON).expect("exemplo/portaria.json válido"))
        .expect("turno da demo")
}

/// JSON completo da demo: registros do turno + resumo conferido.
pub fn demo_json() -> String {
    let turno = turno_demo();
    let resumo = analisar_turno(&turno, HOJE_DEMO).expect("resumo da demo");
    format!(
        "{{\"hoje\":{},\"turno\":{},\"resumo\":{}}}",
        json::escapar(HOJE_DEMO),
        turno.json(),
        resumo.json()
    )
}

pub fn demo_texto() -> String {
    let turno = turno_demo();
    let resumo = analisar_turno(&turno, HOJE_DEMO).expect("resumo da demo");
    let mut s = String::from("ARA 584 — Portaria & Recepção (demo local, dados fictícios)\n");
    s.push_str(&resumo.texto());
    s.push_str("Passagem de turno: avisar o próximo porteiro das ocorrências abertas e das encomendas antigas.\n");
    s
}
