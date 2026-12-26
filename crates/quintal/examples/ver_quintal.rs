//! Fotos das peças do quintal. Ex.: `cargo run -p quintal --example ver_quintal -- vila_predio`.
//! Além do catálogo, monta o que o jogo desenha junto: o prédio de quatro andares e cada casa com os enfeites dela.
use forja::prelude::*;

fn achar(nome: &str) -> Modelo {
    casas::CATALOGO.iter().chain(quintal::CATALOGO).chain(postos_de_apoio()).find(|v| v.0 == nome).map(|v| v.1()).unwrap_or_else(|| panic!("não achei {nome}"))
}
fn postos_de_apoio() -> &'static [Verbete] {
    postos::CATALOGO
}
/// Junta peças inteiras, cada uma com a sua altura.
fn montar(nome: &'static str, l: &[(&str, f32)]) -> Modelo {
    let mut m = Modelo::novo(nome, Malha::nova());
    for (n, y) in l {
        let p = achar(n);
        m.malha.somar(p.montada(0.0).mover(0.0, *y, 0.0));
        m.luzes.extend(p.luzes.iter().map(|q| Luz { p: q.p + Vec3::Y * *y, ..*q }));
    }
    m
}

/// A casa com os oito enfeites ao mesmo tempo, cada um no ponto dele.
fn vestir(nome: &'static str, casa: &str, alto: f32) -> Modelo {
    let c = achar(casa);
    let mut m = Modelo::novo(nome, c.montada(0.0));
    m.luzes = c.luzes.clone();
    if casa == "predio" {
        let t = achar("predio_teto");
        m.malha.somar(t.montada(0.0).mover(0.0, alto, 0.0));
        for p in t.pontos.iter().filter(|p| p.nome.starts_with("adorno_")) {
            m.malha.somar(achar(p.nome).montada(0.0).girar_y(p.giro).mover_v(p.p + Vec3::Y * alto));
        }
    }
    for p in c.pontos.iter().filter(|p| p.nome.starts_with("adorno_")) {
        m.malha.somar(achar(p.nome).montada(0.0).girar_y(p.giro).mover_v(p.p));
    }
    for a in ["lanternas", "bandeirinhas", "trepadeira"] {
        let a = achar(&format!("adorno_{a}_{casa}"));
        m.malha.somar(a.montada(0.0));
        m.luzes.extend(a.luzes);
    }
    m
}

/// Todos os ícones numa parede só, no tamanho em que se comparam.
fn icones() -> Modelo {
    const COL: usize = 7;
    let l: Vec<&Verbete> = quintal::CATALOGO.iter().filter(|v| v.0.starts_with("ico_")).collect();
    let mut m = caixa(COL as f32 * 1.04, l.len().div_ceil(COL) as f32 * 0.88, 0.1, 0.02).mover(0.0, l.len().div_ceil(COL) as f32 * 0.44, -0.5).pintar(Mat::Linho, cor::hex(0xBCA886));
    for (k, v) in l.iter().enumerate() {
        let (x, y) = ((k % COL) as f32 - (COL - 1) as f32 * 0.5, (l.len().div_ceil(COL) - k / COL) as f32 - 0.5);
        m.somar(v.1().montada(0.0).mover(x * 1.04, y * 0.88, 0.0));
    }
    Modelo::novo("icones", m)
}

const A: f32 = quintal::ANDAR;

const JUNTOS: &[Verbete] = &[
    ("icones", icones),
    ("vila_predio1", || montar("vila_predio1", &[("predio", 0.0), ("predio_teto", A)])),
    ("vila_predio", || montar("vila_predio", &[("predio", 0.0), ("predio_2", A), ("predio_3", 2.0 * A), ("predio_4", 3.0 * A), ("predio_teto", 4.0 * A)])),
    ("vila_lenheiro", || montar("vila_lenheiro", &[("lenheiro", 0.0), ("lenheiro_n2", 0.0), ("lenheiro_n3", 0.0)])),
    ("vila_canteiro", || montar("vila_canteiro", &[("canteiro", 0.0), ("canteiro_n2", 0.0), ("canteiro_n3", 0.0)])),
    ("vila_casa", || montar("vila_casa", &[("casa_cogumelo", 0.0), ("casa_n2", 0.0), ("casa_n3", 0.0)])),
    ("vila_casa_b", || montar("vila_casa_b", &[("casa_cogumelo_b", 0.0), ("casa_n2_b", 0.0), ("casa_n3_b", 0.0)])),
    ("vila_casa_c", || montar("vila_casa_c", &[("casa_cogumelo_c", 0.0), ("casa_n2_c", 0.0), ("casa_n3_c", 0.0)])),
    ("festa_casa", || vestir("festa_casa", "casa_cogumelo", 0.0)),
    ("festa_casa_b", || vestir("festa_casa_b", "casa_cogumelo_b", 0.0)),
    ("festa_casa_c", || vestir("festa_casa_c", "casa_cogumelo_c", 0.0)),
    ("festa_bota", || vestir("festa_bota", "bota", 0.0)),
    ("festa_predio", || vestir("festa_predio", "predio", A)),
    ("vila_bota", || montar("vila_bota", &[("bota", 0.0), ("bota_n2", 0.0), ("bota_n3", 0.0)])),
];

fn main() {
    let tudo: Vec<Verbete> = quintal::CATALOGO.iter().chain(JUNTOS).copied().collect();
    vitrine::rodar(&tudo);
}
