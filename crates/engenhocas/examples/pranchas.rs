//! Pranchas de conferência: várias miudezas na mesma foto, contra um painel escuro como o da
//! interface. Ex.: `cargo run -p engenhocas --example pranchas -- icones --giro 0 --inclina 6`.
use engenhocas::CATALOGO;
use forja::prelude::*;

/// Todas as peças da lista, em grade de `col` colunas a cada `passo` u, giradas em `giro` graus.
fn prancha(nome: &'static str, col: usize, passo: f32, giro: f32, aceita: impl Fn(&str) -> bool) -> Modelo {
    let l: Vec<_> = CATALOGO.iter().filter(|c| aceita(c.0)).collect();
    let lin = l.len().div_ceil(col);
    let (larg, alt) = (col as f32 * passo, lin as f32 * passo);
    let mut m = caixa(larg + 0.4, alt + 0.2, 0.1, 0.02).mover(0.0, alt * 0.5 + 0.1, -0.9).pintar(Mat::Barro, cor::hex(0x23233A));
    for (k, (nome, f)) in l.into_iter().enumerate() {
        let peca = f();
        let (a, b) = peca.montada(0.0).limites();
        println!("{nome}: {} tri, {:.2}x{:.2}x{:.2}, base {:.2}, solto a 0,03: {:?}", peca.triangulos(), b.x - a.x, b.y - a.y, b.z - a.z, a.y, peca.montada(0.0).mover(0.0, 9.0, 0.0).inspecionar(0.03).problemas());
        let meio = vec3((k % col) as f32 * passo + (passo - larg) * 0.5, alt - (k / col) as f32 * passo - passo * 0.5 + 0.1, 0.0);
        m.somar(peca.montada(0.0).mover(0.0, -(a.y + b.y) * 0.5, 0.0).girar_y(giro).mover_v(meio));
    }
    Modelo::novo(nome, m)
}

const FERRAMENTAS: [&str; 10] = ["machado", "serrote", "martelo", "regador", "enxada", "concha", "vassoura", "agulha", "luneta_mao", "galao"];
const CARGAS: [&str; 8] = ["feixe_lenha", "cesto_cogumelo", "saco_tralha", "saco_ladrao", "bola_algodao", "vagalume", "bolota", "carta"];

fn icones() -> Modelo {
    prancha("icones", 4, 1.15, 0.0, |n| n.starts_with("ico_"))
}
fn ferramentas() -> Modelo {
    prancha("ferramentas", 5, 1.25, 55.0, |n| FERRAMENTAS.contains(&n))
}
fn ferramentas_costas() -> Modelo {
    prancha("ferramentas_costas", 5, 1.25, 215.0, |n| FERRAMENTAS.contains(&n))
}
fn cargas() -> Modelo {
    prancha("cargas", 4, 0.9, 0.0, |n| CARGAS.contains(&n))
}
fn cargas_costas() -> Modelo {
    prancha("cargas_costas", 4, 0.9, 150.0, |n| CARGAS.contains(&n))
}

fn main() {
    vitrine::rodar(&[("icones", icones), ("ferramentas", ferramentas), ("ferramentas_costas", ferramentas_costas), ("cargas", cargas), ("cargas_costas", cargas_costas)]);
}
