//! Canteiro de cogumelos numa lata de sardinha aberta com a chave.
//!
//! Ficha: lata de 3,8 × 2,5 × 0,75 u. Terra escura e a tinta da lata mandam; madeira clara, a caixa de
//! fósforos e os oito cogumelos temperam. Conta história: a tampa enrolada ainda tem a chave, o regador é
//! um dedal, a caixa de fósforos virou degrau e uma minhoca mora no canto. São três safras, para a vila
//! não ter lata repetida: em óleo, ao tomate e ao limão.
use crate::cogumelo::*;
use crate::oficina::*;
use forja::prelude::*;

mod arredores;
mod lata;
use arredores::DEGRAU;
use lata::Volta;

/// O que muda de uma lata para a outra. Lugares, pontos e nomes são os mesmos: o jogo troca à vontade.
struct Safra {
    nome: &'static str,
    /// Faixa da lata e avesso da tampa.
    tinta: Vec3,
    /// Receita e altura de cada muda, na ordem em que brotam.
    mudas: [(&'static Receita, f32); 8],
    /// Cogumelo da plaquinha e papel da caixa de fósforos.
    placa: Vec3,
    fosforos: Vec3,
}

const EM_OLEO: Safra = Safra {
    nome: "canteiro",
    tinta: cor::hex(0x3B7F7B),
    mudas: [(&SININHO, 0.50), (&AMANITA, 0.55), (&PORCINI, 0.48), (&CANTARELO, 0.42), (&PARASSOL, 0.60), (&BOTAO, 0.36), (&CAPUZ, 0.52), (&AMEIXA, 0.42)],
    placa: cor::hex(0xA3402C),
    fosforos: cor::hex(0xC28F33),
};
/// Só chapéu claro e capuz azul, que o vermelho da lata já grita sozinho.
const AO_TOMATE: Safra = Safra {
    nome: "canteiro_b",
    tinta: cor::hex(0xA2412E),
    mudas: [(&BOTAO, 0.42), (&PARASSOL, 0.60), (&CAPUZ, 0.54), (&BOTAO, 0.36), (&PARASSOL, 0.52), (&CAPUZ, 0.44), (&BOTAO, 0.46), (&CAPUZ, 0.48)],
    placa: cor::hex(0x3E506E),
    fosforos: cor::hex(0x3B7F7B),
};
/// Roxo, laranja e vermelho.
const AO_LIMAO: Safra = Safra {
    nome: "canteiro_c",
    tinta: cor::hex(0xBE8F30),
    mudas: [(&AMEIXA, 0.46), (&SININHO, 0.54), (&AMANITA, 0.55), (&AMEIXA, 0.40), (&AMEIXA, 0.52), (&SININHO, 0.42), (&AMANITA, 0.46), (&SININHO, 0.48)],
    placa: cor::hex(0x5B2C47),
    fosforos: cor::hex(0x3C628C),
};

/// Nomes das três safras no catálogo.
pub const CANTEIROS: [&str; 3] = [EM_OLEO.nome, AO_TOMATE.nome, AO_LIMAO.nome];

/// Nome e lugar (x, z) de cada muda, na ordem em que brotam.
const MUDAS: [(&str, f32, f32); 8] = [("muda1", -0.35, 0.50), ("muda2", 0.62, -0.38), ("muda3", -1.28, -0.46), ("muda4", 0.78, 0.50), ("muda5", -0.64, -0.42), ("muda6", 0.22, 0.38), ("muda7", 0.02, -0.52), ("muda8", -0.95, 0.38)];

pub fn canteiro() -> Modelo {
    plantar(&EM_OLEO)
}
pub fn canteiro_b() -> Modelo {
    plantar(&AO_TOMATE)
}
pub fn canteiro_c() -> Modelo {
    plantar(&AO_LIMAO)
}

fn plantar(safra: &Safra) -> Modelo {
    let volta = Volta::nova();
    let base = juntar([lata::lata(&volta, safra.tinta), terra(&volta), cerca(), placa(safra.placa), na_terra(), arredores::arredores(safra.fosforos)]);
    let mut m = Modelo::novo(safra.nome, base)
        .ponto("posto1", vec3(-0.45, DEGRAU, 1.68), 180.0)
        .ponto("posto2", vec3(0.35, DEGRAU, -1.70), 0.0)
        .ocupa(-0.65, 0.0, 1.22)
        .ocupa(0.65, 0.0, 1.22)
        .ocupa(-1.30, 0.62, 0.62)
        .ocupa(-1.30, -0.62, 0.62)
        .ocupa(1.30, 0.62, 0.62)
        .ocupa(1.30, -0.62, 0.62)
        .ocupa(-0.45, 1.70, 0.45)
        .ocupa(0.35, -1.72, 0.42);
    for (k, ((nome, x, z), (receita, alto))) in MUDAS.into_iter().zip(safra.mudas).enumerate() {
        m = m.parte(nome, brotar(receita, alto, 20, 40 + k as u64).girar_y(k as f32 * 67.0), no_chao(x, z), Vec3::Y);
    }
    m.acabar(0.6, 0.7)
}

/// Altura da terra, com um montinho em cada muda.
fn chao(x: f32, z: f32) -> f32 {
    let montes: f32 = MUDAS.iter().map(|m| 0.055 * (-vec2(x - m.1, z - m.2).length_squared() / 0.035).exp()).sum();
    0.545 + montes + 0.050 * ruido3(vec3(x * 1.7, 0.0, z * 1.7), 5) + 0.016 * ruido3(vec3(x * 6.0, 1.0, z * 6.0), 2)
}
fn no_chao(x: f32, z: f32) -> Vec3 {
    vec3(x, chao(x, z), z)
}

fn terra(volta: &Volta) -> Malha {
    superficie(volta.passos(), 12, |u, v| {
        let (p, n) = volta.em(u);
        let q = (p - n * 0.045) * (1.0 - v).max(0.004);
        no_chao(q.x, q.y)
    })
    .deformar(lata::amassar)
    .pintar(Mat::Terra, cor::hex(0x54402F))
    // Mais molhada em volta das mudas.
    .tingir(|v| Vec3::splat(1.0 + 0.25 * ruido3(v.p * 2.3, 3) - 0.30 * degrau(0.56, 0.61, v.p.y)))
    .triplanar()
}

/// Cerquinha de gravetos no canto de trás, com dois fios de galho amarrados.
fn cerca() -> Malha {
    let mut d = Dado::novo(17);
    let canto = curva(&[vec3(-0.90, 0.0, -1.03), vec3(-1.26, 0.0, -1.04), vec3(-1.54, 0.0, -0.93), vec3(-1.68, 0.0, -0.66), vec3(-1.70, 0.0, -0.32), vec3(-1.71, 0.0, 0.0)], 17);
    let mut m = Malha::nova();
    for (k, p) in canto.iter().step_by(4).enumerate() {
        let (alto, r) = (d.entre(0.36, 0.48), d.entre(0.032, 0.042));
        let pe = no_chao(p.x, p.z) - Vec3::Y * 0.08;
        let ponta = pe + vec3(d.mm(0.05), alto + 0.08, d.mm(0.05));
        m.somar(tubo(&[pe, pe.lerp(ponta, 0.5) + vec3(d.mm(0.02), 0.0, d.mm(0.02)), ponta], |t| r * (1.0 - 0.25 * t), 6, Ponta::Plana).pintar(Mat::Casca, cor::variar(cor::hex(0x7A6148), &mut d, 0.2)));
        m.somar(voltas(r * 0.95, 1, 0.017, cor::LINHA, k as u64).mover_v(pe.lerp(ponta, 0.72)));
    }
    for (alto, folga) in [(0.17, 0.02), (0.30, -0.015)] {
        let vara: Vec<Vec3> = canto.iter().enumerate().map(|(k, p)| no_chao(p.x * 0.985, p.z * 0.965) + Vec3::Y * (alto + folga * (k as f32 * 0.8).sin())).collect();
        m.somar(tubo(&vara, |t| 0.027 - 0.008 * t, 5, Ponta::Plana).pintar(Mat::Casca, cor::hex(0x8A7052)));
    }
    m
}

/// Plaquinha de madeira com o cogumelo pintado, fincada torta na frente.
fn placa(tinta: Vec3) -> Malha {
    let tabua = prancha(0.58, 0.40, 0.05, Mat::Madeira, cor::hex(0xC9A878), 0.0, 3).girar_x(90.0);
    let bicho = cogumelo_pintado(tinta, cor::hex(0x5A3B2A), Some(cor::hex(0xEADFC2))).escalar_t(0.33).mover(0.0, 0.0, 0.045);
    let pregos = juntar([-0.13f32, 0.14].map(|y| cabeca_de_prego(0.026).girar_x(90.0).mover(0.225, y, 0.03)));
    let estaca = prancha(0.86, 0.10, 0.05, Mat::Madeira, cor::MADEIRA_ESCURA, 0.12, 4).girar_x(90.0).girar_z(-91.0).mover(0.0, -0.21, -0.045);
    juntar([tabua, bicho, pregos, estaca]).girar_z(5.0).girar_x(-14.0).girar_y(-22.0).mover_v(no_chao(-1.50, 0.76) + Vec3::Y * 0.42)
}

/// Pedrinhas, trevos e a minhoca, que saiu para ver a chuva do regador.
fn na_terra() -> Malha {
    let mut m = Malha::nova();
    for (k, (x, z, r)) in [(-1.12, 0.95, 0.075), (-0.62, 0.05, 0.085), (0.30, -0.10, 0.07), (0.38, 0.96, 0.09), (0.98, 0.02, 0.10), (-0.30, -0.95, 0.09), (0.42, -0.96, 0.07), (-1.55, 0.18, 0.08)].into_iter().enumerate() {
        m.somar(seixo(r, cor::PEDRA, 20 + k as u64).mover_v(no_chao(x, z) - Vec3::Y * r * 0.15));
    }
    for (k, (x, z)) in [(-0.72, 0.94), (0.95, -0.86), (-0.02, 0.02)].into_iter().enumerate() {
        m.somar(trevo(k as u64 + 5).mover_v(no_chao(x, z)));
    }
    let corpo: Vec<Vec3> = [(-0.40, -0.06, 0.82), (-0.36, 0.08, 0.84), (-0.25, 0.14, 0.88), (-0.13, 0.09, 0.90), (-0.05, 0.025, 0.86), (0.05, 0.03, 0.84), (0.13, 0.07, 0.78)].iter().map(|&(x, y, z)| no_chao(x, z) + Vec3::Y * y).collect();
    let minhoca = tubo(&curva(&corpo, 18), |t| 0.036 * (1.0 + 0.28 * degrau(0.10, 0.03, (t - 0.72).abs())) * (1.0 - 0.45 * degrau(0.85, 1.0, t)), 7, Ponta::Redonda);
    m.com(minhoca.pintar(Mat::Barro, cor::hex(0xBE7A70)).tingir(|v| Vec3::splat(1.0 + 0.10 * (v.uv.x * 60.0).sin())))
}

/// Trevo de três folhas com o pé na origem.
fn trevo(semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let verde = cor::variar(cor::FOLHA, &mut d, 0.12);
    juntar((0..3).map(|k| {
        let (alto, r) = (d.entre(0.10, 0.17), d.entre(0.10, 0.13));
        let topo = vec3(d.mm(0.04), alto, d.mm(0.04));
        let pe = tubo(&[Vec3::ZERO - Vec3::Y * 0.02, topo], |_| 0.011, 4, Ponta::Aberta).pintar(Mat::Folha, verde * 0.8);
        pe.com(folha(r, r * 0.95, 0.12, 20.0, 3).girar_z(10.0).girar_y(120.0 * k as f32 + d.mm(18.0)).mover_v(topo).pintar(Mat::Folha, verde)).dois_lados()
    }))
}
