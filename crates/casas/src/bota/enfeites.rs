//! A vida em volta da bota: cama do bico, escada, varal com uma meia só, botinhas na soleira, musgo.
use super::costuras::no_peito;
use crate::comum::*;
use forja::prelude::*;

/// Meio do colchão, em X e Z.
const CAMA: Vec2 = vec2(1.62, 0.04);

/// Colchão de retalhos moldado no bico, com travesseiro de rolha. Devolve também onde encosta as costas.
pub fn cama(w: &Parede) -> (Malha, Vec3) {
    const MEIO: Vec2 = vec2(0.80, 0.47);
    const ALTO: f32 = 0.17;
    let mut d = Dado::novo(15);
    let couro = |q: Vec2| no_peito(w, CAMA.x + q.x, CAMA.y + q.y).0.y;
    let plano = couro(Vec2::ZERO);
    // Cantos redondos; o pano acompanha metade da curva do couro.
    let no_pano = |u: f32, v: f32| vec2(u * (1.0 - 0.07 * v.powi(4)), v * (1.0 - 0.10 * u.powi(6))) * MEIO;
    let em = |q: Vec2, alto: f32| vec3(CAMA.x + q.x, mistura(plano, couro(q), 0.55).max(couro(q)) + alto, CAMA.y + q.y);
    let cores = [0xA35A45, 0xC09B56, 0x5F7C7E, 0xBFB498, 0x7B5F6E, 0x76835A].map(cor::hex);
    let corte = |n: usize, d: &mut Dado| -> Vec<f32> { (0..=n).map(|k| 2.0 * k as f32 / n as f32 - 1.0 + if k == 0 || k == n { 0.0 } else { d.mm(0.07) }).collect() };
    let (us, vs) = (corte(5, &mut d), corte(3, &mut d));
    let mut m = Malha::nova();
    for i in 0..5 {
        for j in 0..3 {
            let retalho = superficie(4, 3, |s, t| {
                let (u, v) = (mistura(us[i], us[i + 1], s), mistura(vs[j], vs[j + 1], 1.0 - t));
                let fofo = 0.055 * ((s * PI).sin() * (t * PI).sin()).max(0.0).powf(0.6);
                em(no_pano(u, v), ALTO + fofo - 0.05 * u.abs().max(v.abs()).powi(8))
            });
            let mat = *d.escolhe(&[Mat::Feltro, Mat::Linho, Mat::Linho]);
            m.somar(retalho.pintar(mat, cor::variar(cores[(i * 2 + j * 3 + (i * j) % 2) % 6], &mut d, 0.08)));
        }
    }
    let lado = superficie(36, 3, |u, v| {
        let e = Vec2::from_angle(u * TAU);
        let e = e / e.abs().max_element();
        let q = no_pano(e.x, e.y) * (1.0 + 0.035 * (v * PI).sin());
        let (cima, baixo) = (em(q, ALTO - 0.05), em(q, 0.0).with_y(couro(q) - 0.04));
        cima.lerp(baixo, v)
    });
    m.somar(lado.pintar(Mat::Linho, cor::hex(0xBFA57A)));
    // Rolha de vinho, funda no meio de tanto cochilo e ainda manchada na ponta.
    const R: f32 = 0.155;
    let miolo = |z: f32| vec3(0.0, 0.32 * z * z - 0.04, z);
    let mut rolha = tubo(&[-0.36, -0.20, 0.0, 0.17, 0.27, 0.36].map(miolo), |_| R, 14, Ponta::Plana).pintar(Mat::Barro, cor::hex(0xCFA06C)).triplanar().cada(|v| {
        v.cor = (v.cor * (1.0 + 0.30 * ruido3(v.p * 8.0, 3))).lerp(cor::hex(0x7A3040), 0.8 * degrau(0.22, 0.34, v.p.z));
    });
    for k in 0..14 {
        let (s, c) = (d.mm(0.25) + 0.62 * (k % 5) as f32 - 1.24).sin_cos();
        let n = vec3(s, c, 0.0);
        let furo = rodela(d.entre(0.016, 0.030), 5).escalar(0.5, 1.0, 1.0).girar(olhar(n, Vec3::Z)).mover_v(miolo(d.entre(-0.31, 0.26)) + n * (R + 0.002));
        rolha.somar(furo.pintar(Mat::Barro, cor::hex(0x6A4A30)));
    }
    m.somar(rolha.girar_y(5.0).girar_z(-7.0).mover_v(em(vec2(-0.58, 0.0), ALTO + 0.05)));
    // Dali a cabeça, 0,34 u adiante, cai na rolha.
    (m, em(vec2(-0.18, 0.0), ALTO + 0.05))
}

/// Escada de gravetos encostada no bico, com um degrau que já quebrou.
pub fn escada_do_bico() -> Malha {
    let (pe, topo) = (vec3(1.02, -0.05, 1.90), vec3(1.10, 2.32, 0.60));
    let mut d = Dado::novo(41);
    let pau = |a: Vec3, b: Vec3, r: f32, d: &mut Dado| {
        let p = [a, a.lerp(b, 0.35) + d.vec3(r * 0.7), a.lerp(b, 0.7) + d.vec3(r * 0.7), b];
        tubo(&curva(&p, 6), |t| r * (1.0 - 0.18 * t), 6, Ponta::Redonda).pintar(Mat::Madeira, cor::variar(cor::hex(0x9C7447), d, 0.12))
    };
    let lado = |s: f32| Vec3::X * s * 0.27;
    let mut m = pau(pe - lado(1.12), topo - lado(0.9), 0.058, &mut d).com(pau(pe + lado(1.12), topo + lado(0.92), 0.054, &mut d));
    let sai = (topo - pe).cross(Vec3::X).normalize() * -0.055;
    for k in 0..7 {
        let t = 0.13 + 0.128 * k as f32;
        let c = pe.lerp(topo, t) + sai;
        let torto = Vec3::Y * d.mm(0.035);
        let (a, b) = (c - lado(1.35) - torto, c + lado(if k == 4 { 0.25 } else { 1.35 }) + torto - if k == 4 { Vec3::Y * 0.10 } else { Vec3::ZERO });
        m.somar(pau(a, b, 0.042, &mut d));
        for s in [-1.0, 1.0] {
            if k == 4 && s > 0.0 {
                continue;
            }
            // Nó em X de barbante.
            let q = c + lado(s * mistura(1.12, 0.91, t)) + torto * s;
            for x in [-1.0, 1.0] {
                let v = vec3(0.06 * x, 0.06, 0.0);
                m.somar(tubo(&[q - v - sai * 1.1, q - v * 0.6 + sai, q + v * 0.6 + sai, q + v - sai * 1.1], |_| 0.02, 4, Ponta::Aberta).pintar(Mat::Corda, cor::LINHO));
            }
        }
    }
    m
}

/// Varal da alça da bota até um galho fincado, com uma meia sozinha.
pub fn varal(de: Vec3) -> Malha {
    let (pe, topo) = (vec3(-4.32, -0.15, 0.62), vec3(-4.50, 2.72, 0.74));
    let pau = galho(&[pe, vec3(-4.36, 1.0, 0.58), vec3(-4.47, 1.9, 0.72), topo], 0.085, 0.055, 0, 19).com(galho(&[vec3(-4.47, 1.95, 0.72), vec3(-4.62, 2.30, 0.84), vec3(-4.68, 2.62, 0.86)], 0.05, 0.03, 0, 20)).cor(cor::hex(0x8A6B4C));
    let ate = topo - Vec3::Y * 0.16;
    let corda = pendurada(de, ate, 0.13, 15);
    let fio = tubo(&corda, |_| 0.024, 5, Ponta::Aberta).pintar(Mat::Corda, cor::LINHO);
    let no = amarrado(0.055, 2, 0.026, 3).mover_v(ate).com(tubo(&curva(&[ate, ate + vec3(-0.07, -0.10, 0.06), ate + vec3(-0.06, -0.30, 0.09)], 5), |_| 0.022, 5, Ponta::Redonda).pintar(Mat::Corda, cor::LINHO));
    let volta = rosca(0.045, 0.024, 9, 5).pintar(Mat::Corda, cor::LINHO).apontar_y(ate - de).mover_v(de);
    let (p, rumo) = (corda[7], corda[8] - corda[6]);
    juntar([pau, fio, no, volta, meia().escalar_t(1.35).girar(olhar(rumo.cross(Vec3::Y), Vec3::Y)).mover_v(p)])
}

/// Meia de tricô listrada, pendurada pela origem, com o pé para +X.
fn meia() -> Malha {
    let p = curva(&[vec3(0.0, 0.02, 0.0), vec3(0.0, -0.20, 0.0), vec3(0.01, -0.36, 0.0), vec3(0.10, -0.47, 0.0), vec3(0.25, -0.50, 0.0), vec3(0.36, -0.46, 0.0)], 15);
    // Cano com barra larga, calcanhar bojudo e pé que afina.
    let raio = |t: f32| 0.112 * (1.0 + 0.16 * degrau(0.16, 0.10, t) + 0.20 * degrau(0.22, 0.0, (t - 0.58).abs()) - 0.12 * degrau(0.75, 1.0, t));
    let (mostarda, petroleo, creme) = (cor::hex(0xC58F35), cor::hex(0x3F6E74), cor::hex(0xDDD2B6));
    let tons = [mostarda, petroleo, creme, petroleo, mostarda, creme, mostarda];
    let faixas = tons.into_iter().enumerate().map(|(k, tom)| {
        let ponta = if k == 6 { Ponta::Redonda } else { Ponta::Aberta };
        tubo(&p[k * 2..=k * 2 + 2], |t| raio((k as f32 + t) / 7.0), 9, ponta).pintar(Mat::Trico, tom)
    });
    // Pregador: lasca de fósforo rachada no meio.
    let pregador = caixa(0.05, 0.17, 0.085, 0.011).mover(0.02, 0.05, 0.0).pintar(Mat::Madeira, cor::hex(0xD9BC88));
    juntar(faixas).escalar(1.0, 1.0, 0.55).vento(|p| -p.y * 0.9).com(pregador)
}

/// Par de botinhas de gnomo largado na pedra da entrada.
pub fn botinhas(p: Vec3) -> Malha {
    let uma = |c: Vec3| {
        let mut b = Barro::novo();
        b.toco(vec3(0.0, 0.13, 0.0), vec3(-0.01, 0.31, 0.0), 0.075, 0.088).cor(c);
        b.elipsoide(vec3(0.07, 0.075, 0.0), vec3(0.145, 0.08, 0.082)).fundir(0.05).cor(c);
        b.toco(vec3(-0.01, 0.28, 0.0), vec3(-0.01, 0.40, 0.0), 0.05, 0.055).fundir(0.01).cavar().cor(c * 0.4);
        b.elipsoide(vec3(0.05, 0.0, 0.0), vec3(0.17, 0.028, 0.095)).cor(cor::hex(0x4A3A30));
        b.esculpir(0.032).simplificar(230, 0.02).mat(Mat::Couro)
    };
    let par = uma(cor::hex(0x3E5F73)).girar_y(-62.0).com(uma(cor::hex(0x3E5F73)).girar_x(-82.0).girar_y(-20.0).mover(-0.28, 0.07, 0.10));
    par.mover_v(p)
}

/// Musgo que sobe pela sola do lado da sombra.
pub fn musgo_da_sola(sola: &[Vec2]) -> Malha {
    let mut d = Dado::novo(5);
    juntar((0..13).map(|_| {
        // No vão entre o salto e a sola da frente não há onde o musgo pegar.
        let q = loop {
            let q = *d.escolhe(sola);
            if q.y < -0.35 && !(-1.45..0.05).contains(&q.x) {
                break q;
            }
        };
        let r = d.entre(0.09, 0.20);
        tufo(r, d.f()).apontar_y(vec3(0.0, 1.0, -0.6)).mover(q.x, d.entre(0.02, 0.30), q.y - 0.02)
    }))
}
