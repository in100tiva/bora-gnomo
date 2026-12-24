//! Pedra das runas: laje em pé de 1,7 × 2,9 u, tombada 4 graus, com um altar de seixos no pé.
//! Materiais: pedra, musgo, cera e um esmalte verde-água nos sulcos.
//! História: as cinco runas contam a lenda da vila. Um dedo desce do céu e cutuca um olho que dorme.
use crate::achados::botaozinho;
use crate::oficina::*;
use forja::prelude::*;
use std::sync::Arc;

const TOMBO: f32 = 4.0;

/// Quinas da laje vista de frente, em sentido anti-horário, e a grossura no pé e no topo.
const LAJE: [(f32, f32); 7] = [(-0.80, -0.30), (0.86, -0.30), (0.84, 1.20), (0.66, 2.42), (0.18, 2.92), (-0.46, 2.70), (-0.78, 1.62)];

/// Traços das cinco runas no plano da face, já na posição final.
fn runas() -> Vec<Vec<Vec2>> {
    let mut r: Vec<Vec<Vec2>> = vec![];
    let mut risca = |o: Vec2, p: Vec<Vec2>| r.push(p.into_iter().map(|q| q + o).collect());
    // O dedo que desce do céu: unha, duas dobras e os riscos da cutucada.
    let o = vec2(-0.06, 1.82);
    risca(o, [vec![vec2(-0.15, 0.66), vec2(-0.13, 0.36)], arco(vec2(0.0, 0.13), vec2(0.125, 0.14), 180.0, 360.0, 8), vec![vec2(0.13, 0.36), vec2(0.16, 0.66)]].concat());
    risca(o, arco(vec2(0.0, 0.15), vec2(0.05, 0.06), 200.0, -20.0, 5));
    risca(o, vec![vec2(-0.05, 0.40), vec2(0.06, 0.39)]);
    for g in [218.0f32, 270.0, 322.0] {
        let d = Vec2::from_angle(g.to_radians());
        risca(o + vec2(0.0, 0.10), vec![d * 0.20, d * 0.30]);
    }
    // O olho fechado, com três cílios.
    let o = vec2(-0.02, 1.36);
    risca(o, arco(vec2(0.0, 0.16), vec2(0.36, 0.24), 200.0, 340.0, 10));
    for (x, y, dx) in [(-0.20, -0.04, -0.07), (0.0, -0.08, 0.0), (0.20, -0.04, 0.07)] {
        risca(o, vec![vec2(x, y - 0.06), vec2(x + dx, y - 0.19)]);
    }
    // O chapéu de gnomo: aba larga, ponta caída e pompom.
    let o = vec2(-0.40, 0.58);
    risca(o, arco(vec2(0.0, 0.10), vec2(0.25, 0.12), 205.0, 335.0, 6));
    risca(o, vec![vec2(-0.15, 0.09), vec2(-0.07, 0.33), vec2(0.03, 0.44), vec2(0.15, 0.42), vec2(0.21, 0.32)]);
    risca(o, vec![vec2(0.09, 0.32), vec2(0.15, 0.09)]);
    risca(o, vec![vec2(0.235, 0.245), vec2(0.245, 0.235)]);
    // A lua.
    risca(vec2(0.50, 1.88), [arco(Vec2::ZERO, vec2(0.16, 0.19), 70.0, 290.0, 10), arco(vec2(0.095, 0.0), vec2(0.112, 0.148), 262.0, 98.0, 8), vec![vec2(0.055, 0.179)]].concat());
    // O vaga-lume visto de cima: corpo oval, antenas, asas abertas e o rabo que brilha.
    let o = vec2(0.40, 0.76);
    risca(o, arco(Vec2::ZERO, vec2(0.075, 0.115), 90.0, 450.0, 12));
    for lado in [-1.0f32, 1.0] {
        risca(o, vec![vec2(0.03 * lado, 0.15), vec2(0.10 * lado, 0.24)]);
        risca(o, vec![vec2(0.10 * lado, 0.07), vec2(0.22 * lado, 0.08), vec2(0.27 * lado, -0.01), vec2(0.22 * lado, -0.09)]);
    }
    for g in [225.0f32, 270.0, 315.0] {
        let d = Vec2::from_angle(g.to_radians());
        risca(o - vec2(0.0, 0.04), vec![d * 0.15, d * 0.24]);
    }
    r
}

/// Distância de um ponto do plano até o traço mais perto.
fn ate_traco(p: Vec2, riscos: &[Vec<Vec2>]) -> f32 {
    riscos
        .iter()
        .flat_map(|r| r.windows(2))
        .map(|w| {
            let (a, b) = (w[0], w[1] - w[0]);
            (p - a - b * ((p - a).dot(b) / b.length_squared().max(1e-6)).clamp(0.0, 1.0)).length()
        })
        .fold(f32::MAX, f32::min)
}

/// A laje lisa, antes das runas.
fn laje() -> Barro {
    let mut d = Dado::novo(5);
    let mut faces: Vec<(Vec3, f32)> = vec![];
    for k in 0..LAJE.len() {
        let (a, b) = (Vec2::from(LAJE[k]), Vec2::from(LAJE[(k + 1) % LAJE.len()]));
        let n = -(b - a).perp().normalize();
        faces.push((vec3(n.x, n.y, d.mm(0.16)).normalize(), n.dot(a)));
    }
    // Frente quase chata, costas em duas águas e as lascas das quinas.
    faces.push((vec3(0.02, 0.05, 1.0).normalize(), 0.36));
    faces.push((vec3(0.30, 0.08, -1.0).normalize(), 0.40));
    faces.push((vec3(-0.38, 0.10, -1.0).normalize(), 0.42));
    faces.push((vec3(-0.9, 0.25, 0.8).normalize(), 0.94));
    faces.push((vec3(0.75, 0.75, 0.75).normalize(), 1.72));
    faces.push((vec3(-0.45, 1.0, 0.65).normalize(), 2.42));
    faces.push((vec3(0.9, -0.1, 0.9).normalize(), 0.76));
    let mut b = Barro::novo();
    b.livre(vec3(0.0, 1.3, 0.0), 2.1, move |q| {
        let p = q + vec3(0.0, 1.3, 0.0);
        faces.iter().fold(f32::MIN, |a, &(n, o)| smax(a, p.dot(n) - o, 0.075))
    });
    // Mordidas do tempo.
    for (c, r) in [(vec3(0.86, 1.52, 0.30), 0.24), (vec3(-0.80, 2.20, 0.22), 0.28), (vec3(0.52, 2.74, 0.28), 0.22), (vec3(-0.84, 0.62, 0.34), 0.20), (vec3(0.80, 2.05, -0.30), 0.26), (vec3(-0.30, 2.86, -0.20), 0.20)] {
        b.elipsoide(c, vec3(r, r * 1.3, r)).fundir(0.05).cavar();
    }
    b.amassar(0.035, 2.2, 9).amassar(0.014, 7.0, 10);
    b
}

/// A laje com os sulcos abertos onde vai o esmalte.
fn riscada(lisa: &Arc<Barro>, riscos: &[Vec<Vec2>]) -> Malha {
    let mut b = laje();
    let (dono, riscos) = (lisa.clone(), riscos.to_vec());
    b.livre(Vec3::ZERO, 4.0, move |p| {
        let perto = ate_traco(p.truncate(), &riscos) - 0.048;
        if perto > 0.1 || p.z < 0.0 { 0.1 } else { smax(perto, dono.distancia(p).abs() - 0.070, 0.02) }
    })
    .fundir(0.03)
    .cavar();
    let fundo = |p: Vec3| degrau(-0.012, -0.050, lisa.distancia(p));
    b.esculpir(0.030).manter(|p| p.y > -0.24).simplificar(10500, 0.006).pintar(Mat::Pedra, cor::hex(0x99948A)).tingir(|v| {
        // Fundo do sulco sujo, topo lavado de chuva, pé úmido e manchas de líquen.
        let pedra = Vec3::splat((0.84 + 0.22 * v.n.y.max(0.0)) * (1.0 - 0.60 * fundo(v.p)) * (1.0 - 0.25 * degrau(0.7, 0.0, v.p.y)));
        let liquen = degrau(0.34, 0.46, ruido3(v.p * 3.2, 17) + 0.25 * ruido3(v.p * 11.0, 18));
        pedra * Vec3::ONE.lerp(vec3(1.18, 1.16, 0.72), liquen * 0.8)
    })
}

/// O esmalte das runas: cordões finos assentados no fundo dos sulcos.
fn esmalte(lisa: &Barro, riscos: &[Vec<Vec2>]) -> Malha {
    juntar(riscos.iter().map(|r| {
        let plano: Vec<Vec3> = r.iter().map(|p| p.extend(2.0)).collect();
        let n = ((comprimento(&plano) / 0.065).ceil() as usize).max(2);
        let fundo: Vec<Vec3> = reamostrar(&plano, n + 1).iter().map(|p| bate(lisa, *p, Vec3::NEG_Z) - Vec3::Z * 0.042).collect();
        tubo(&fundo, |_| 0.031, 6, Ponta::Redonda)
    }))
    .pintar(Mat::Cera, cor::hex(0x3E9C89))
    .brilhar(1.0)
}

pub fn pedra_runa() -> Modelo {
    let lisa = Arc::new(laje());
    let riscos = runas();
    let limpo = riscos.clone();
    let musgo = tapete(&lisa, vec3(0.0, 1.35, 0.0), 1.95, 0.06, 0.055, move |p| {
        let v = 0.62 * ruido3(p * 1.5, 25) + 0.20 * ruido3(p * 4.5, 6);
        // No topo o musgo escorre pelas costas e por um lado; no pé, sobe pelos cantos.
        let topo = 2.58 - p.y + v - 0.55 * (-p.z).max(0.0) - 0.30 * p.x;
        let pe = p.y - 0.22 + v - 0.16 * (p.x.abs() - 0.4).max(0.0) - 0.25 * (-p.z).max(0.0);
        // A frente das runas o povo da vila mantém limpa.
        let limpa = if p.z > 0.0 { 0.10 - ate_traco(p.truncate(), &limpo) } else { -1.0 };
        topo.min(pe).max(limpa)
    })
    .manter(|p| p.y > -0.24);
    let deita = |m: Malha| m.girar_x(-1.5).girar_z(-TOMBO);
    let malha = deita(riscada(&lisa, &riscos).com(musgo.simplificar(3600, 0.012))).com(altar().mover(0.0, 0.0, -0.10));
    Modelo::novo("pedra_runa", malha)
        .parte("runas", deita(esmalte(&lisa, &riscos)), Vec3::ZERO, Vec3::Y)
        // Na reverência o gorro mais comprido avança 1,3 u: daqui a ponta para antes da laje do altar.
        .ponto("posto1", vec3(0.05, 0.0, 2.32), 180.0)
        .luz(vec3(0.0, 0.62, 0.92), cor::hex(0xFFB060), 4.0, 1.6, 0.8)
        .luz(vec3(0.05, 1.45, 0.80), cor::hex(0x4FD8BC), 4.0, 1.0, 0.0)
        .ocupa(0.0, 0.0, 0.90)
        .ocupa(0.0, 0.80, 0.55)
        .acabar(0.4, 0.8)
}

/// Uma laje baixa sobre seixos, três tocos de vela de bolo e a oferenda.
fn altar() -> Malha {
    let mut m = calhau(vec3(1.00, 0.17, 0.52), 31).girar_y(-5.0).mover(0.04, 0.13, 0.84);
    let mesa = Arvore::nova(&m);
    let em_cima = |x: f32, z: f32| mesa.acertar(vec3(x, 1.0, z), Vec3::NEG_Y, 1.0).map_or(Vec3::ZERO, |t| vec3(x, 1.0 - t.t, z));
    for (k, (x, z, t)) in [(-0.36f32, 0.78, 0.26), (0.40, 0.80, 0.28), (-0.18, 1.02, 0.24), (0.22, 1.04, 0.26), (-0.66, 0.98, 0.20), (0.74, 0.98, 0.17), (0.02, 1.16, 0.13), (-0.80, 0.66, 0.32)].into_iter().enumerate() {
        m.somar(seixo(vec3(t, t * 0.72, t * 0.85), 40 + k as u64).girar_y(x * 90.0).mover(x, 0.0, z));
    }
    let bolo = |r: f32, h: f32, listra: Vec3, s: u64| vela(r, h, cor::hex(0xE9E1D0), Some(listra), s);
    m.somar(bolo(0.075, 0.34, cor::FELTRO_VERMELHO, 1).girar_z(3.0).mover(-0.58, 0.0, 0.74));
    m.somar(bolo(0.070, 0.20, cor::FELTRO_AZUL, 2).girar_y(40.0).mover_v(em_cima(-0.24, 0.80) - Vec3::Y * 0.015));
    m.somar(bolo(0.075, 0.46, cor::FELTRO_MOSTARDA, 3).girar_z(-4.0).mover(0.66, 0.0, 0.68));
    // A oferenda: uma cumbuca de bolota com três frutinhas e um botão.
    m.somar(cumbuca(0.125).mover_v(em_cima(0.08, 0.86) - Vec3::Y * 0.012));
    m.com(botaozinho(0.12, 4, cor::BORRACHA_ROSA).girar_x(-76.0).girar_y(25.0).mover_v(em_cima(0.35, 0.90) + Vec3::Y * 0.022))
}

/// Cumbuca feita da touca de uma bolota, cheia de frutinha vermelha; base em y = 0.
fn cumbuca(r: f32) -> Malha {
    let perfil = [(0.0, 0.0), (0.45, 0.02), (0.82, 0.22), (1.0, 0.55), (1.0, 0.72), (0.86, 0.72), (0.70, 0.40), (0.0, 0.30)].map(|(x, y)| vec2(x, y) * r);
    let casca = torno(&arredondar(&perfil, r * 0.08, 2, false), 14, 60.0).tremer(r * 0.10, 5.0 / r, 3).pintar(Mat::Casca, cor::hex(0x8A6844));
    casca.com(juntar([(-0.34, 0.10), (0.32, 0.26), (0.06, -0.36)].map(|(x, z)| esfera(r * 0.36, 3).mover(x * r, r * 0.66, z * r))).pintar(Mat::Cera, cor::COGUMELO_VERMELHO))
}
