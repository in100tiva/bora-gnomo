//! `ver_mata -- <nome>` fotografa um modelo; `ver_mata -- miudo` mostra as plantas miúdas lado a lado;
//! `ver_mata -- gramado` semeia o mato miúdo num campo de teste.
use forja::prelude::*;

/// As plantas miúdas em ordem de catálogo, quatro por fileira, a 1,4 u uma da outra: a inspeção vai
/// reclamar de pedaço solto, e aqui é isso mesmo.
fn cartela() -> Modelo {
    Modelo::novo("miudo", juntar(mata::MIUDO.iter().enumerate().map(|(k, m)| (m.1)().dois_lados().mover((k % 4) as f32 * 1.4 - 2.1, 0.0, (k / 4) as f32 * 1.4 - 2.1))))
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("gramado") => {
            let miudos: Vec<_> = mata::MIUDO.iter().map(|m| (m.0, (m.1)(), m.2)).collect();
            for m in &miudos {
                println!("{}: {} tri", m.0, m.1.triangulos());
            }
            vitrine::gramado("mata", &miudos, 10.0);
        }
        Some("miudo") => vitrine::rodar(&[("miudo", cartela)]),
        _ => vitrine::rodar(mata::CATALOGO),
    }
}
