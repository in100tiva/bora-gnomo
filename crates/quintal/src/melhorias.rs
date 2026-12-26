//! O que o lenheiro e a lata de cogumelos ganham quando sobem de nível. Cada peça é desenhada por cima do posto
//! original, com a mesma origem: nada aqui pode depender da safra nem tapar lugar de gente trabalhando.
use casas::comum::{amarrado, fosforo};
use engenhocas::oficina::{cogu, enrolado, fio, graveto, lapis, palito, pinta, polia, roda, seixo};
use forja::prelude::*;

const CREME: Vec3 = cor::hex(0xEDE3C8);
const TINTO: Vec3 = cor::hex(0xA8362A);

// ---------- lenheiro ----------

/// Segundo nível: jirau em cima do telheiro, com mais lenha debaixo de um castelo de cartas.
pub fn lenheiro_n2() -> Modelo {
    let mut m = Malha::nova();
    let (x0, x1, za, zb, y) = (-0.55, 1.45, -1.42, -0.02, 3.02);
    for x in [x0 + 0.12, x1 - 0.12] {
        for z in [za + 0.08, zb - 0.06] {
            m.somar(fosforo(vec3(x, 1.95, z), vec3(x, y + 0.02, z), z > -0.5 && x > 0.0));
        }
        m.somar(fosforo(vec3(x, y - 0.06, za - 0.08), vec3(x, y - 0.06, zb + 0.16), false));
        m.somar(amarrado(0.06, 2, 0.020, 5).mover(x, y - 0.12, zb - 0.06));
    }
    for k in 0..5 {
        let z = mistura(za + 0.12, zb - 0.08, k as f32 / 4.0);
        m.somar(palito(x1 - x0 + 0.06 * (k % 2) as f32, 0.30, 0.045, cor::hex(if k % 2 == 0 { 0xC9A06A } else { 0xB98C58 }), 7 + k).mover((x0 + x1) * 0.5, y + 0.03, z));
    }
    // Rolos em pirâmide, com o corte claro virado para a frente.
    let meio = (x0 + x1) * 0.5;
    for (fila, n) in [3, 2, 1].into_iter().enumerate() {
        for k in 0..n {
            let r = 0.165;
            let x = meio + (k as f32 - (n - 1) as f32 * 0.5) * r * 2.02;
            let (yy, z) = (y + 0.055 + r + fila as f32 * r * 1.74, 0.04 - 0.05 * ((k + fila) % 2) as f32);
            m.somar(graveto(vec3(x, yy, za + 0.12), vec3(x, yy, z), r, 20 + (fila * 3 + k) as u64));
        }
    }
    // As duas cartas, encostadas uma na outra.
    let (meia, alto, z) = (0.86, 1.02, (za + zb) * 0.5 + 0.05);
    for s in [-1.0f32, 1.0] {
        let sobe = vec3(-s * meia, alto, 0.0);
        let n = vec3(s * alto, meia, 0.0).normalize();
        let q = Quat::from_mat3(&glam::Mat3::from_cols(sobe.normalize().cross(n), sobe.normalize(), n));
        let c = if s < 0.0 { as_de_copas() } else { verso() };
        m.somar(c.girar(q).mover_v(vec3(meio + s * meia * 0.5 - s * 0.01, y + 0.06 + alto * 0.5, z)));
    }
    // Braço de içar, com um rolo pendurado.
    let (de, ate) = (vec3(1.22, y + 0.10, -0.30), vec3(1.30, y + 0.24, 0.92));
    m.somar(fosforo(de, ate, false));
    m.somar(polia(0.10, 0.07, Mat::Madeira, cor::hex(0xB5533C)).girar_z(90.0).mover_v(ate - vec3(0.0, 0.13, 0.10)));
    let laco = ate - vec3(0.0, 0.95, 0.10);
    m.somar(fio(&[ate - vec3(0.0, 0.16, 0.10), laco], 0.016, 3, 4, Mat::Corda, cor::LINHO));
    m.somar(graveto(laco + vec3(-0.34, -0.10, 0.02), laco + vec3(0.34, -0.14, -0.02), 0.115, 44));
    m.somar(enrolado(0.125, 2, 0.022, 10, cor::LINHO).girar_z(90.0).mover_v(laco - Vec3::Y * 0.12));
    Modelo::novo("lenheiro_n2", m).acabar(0.8, 0.8)
}

fn carta() -> Malha {
    let (l, a) = (1.62, 1.33);
    let q = [vec2(-l, -a), vec2(l, -a), vec2(l, a), vec2(-l, a)].map(|p| p * 0.5);
    chapa(&arredondar(&q, 0.10, 3, true), &[], 0.024, 0.007).refinar(0.5).pintar(Mat::Papel, CREME)
}
fn coracao(t: f32) -> Vec<Vec2> {
    (0..20).map(|k| TAU * k as f32 / 20.0).map(|a| vec2(a.sin().powi(3) * 0.5, (13.0 * a.cos() - 5.0 * (2.0 * a).cos() - 2.0 * (3.0 * a).cos() - (4.0 * a).cos()) / 32.0) * t).collect()
}
fn naipe(p: &[Vec2], c: Vec3) -> Malha {
    chapa(p, &[], 0.012, 0.003).mover(0.0, 0.0, 0.014).pintar(Mat::Papel, c)
}
/// Carta deitada: o desenho fica em pé para quem olha da frente da vila.
fn as_de_copas() -> Malha {
    let mut m = carta().com(naipe(&coracao(0.58), TINTO).girar_z(-90.0));
    for s in [1.0f32, -1.0] {
        let canto = naipe(&coracao(0.17), TINTO).com(letra_a(0.24).mover(0.0, 0.22, 0.0)).mover(-0.50, 0.42, 0.0);
        m.somar(canto.girar_z(if s > 0.0 { 0.0 } else { 180.0 }).girar_z(-90.0));
    }
    m
}
fn letra_a(t: f32) -> Malha {
    let p = [(-0.5, -0.5), (-0.28, -0.5), (-0.17, -0.18), (0.17, -0.18), (0.28, -0.5), (0.5, -0.5), (0.12, 0.5), (-0.12, 0.5)].map(|(x, y)| vec2(x, y) * t);
    naipe(&p, TINTO)
}
fn verso() -> Malha {
    let azul = cor::hex(0x3E5A7E);
    let q = [vec2(-0.72, -0.575), vec2(0.72, -0.575), vec2(0.72, 0.575), vec2(-0.72, 0.575)];
    let mut m = carta().com(naipe(&arredondar(&q, 0.06, 2, true), azul));
    for i in 0..7 {
        for j in 0..5 {
            let p = vec2(-0.60 + 0.20 * i as f32, -0.44 + 0.22 * j as f32);
            let r = if (i + j) % 2 == 0 { 0.075 } else { 0.045 };
            let l = [vec2(r, 0.0), vec2(0.0, r), vec2(-r, 0.0), vec2(0.0, -r)].map(|q| (q + p).extend(0.024));
            m.somar(superficie(1, 1, |u, v| l[0].lerp(l[1], u).lerp(l[3].lerp(l[2], u), v)).dois_lados().pintar(Mat::Papel, CREME));
        }
    }
    m
}

/// Guindaste de faz de conta: um cabide na ponta de um lápis, com lenha de um lado e uma porca do outro. É por ele que se
/// sabe, de longe, que este lenheiro é dos grandes.
fn guindaste() -> Malha {
    let alto = 4.62;
    // Meio do cabide, e até onde vão os braços.
    let (y, braco) = (alto - 0.34, 1.12);
    let mut m = lapis(alto, 0.12, cor::hex(0xE0A92E), false, true);
    let pau = |l: &[Vec3], r: f32| tubo(&curva(l, 9), |_| r, 8, Ponta::Redonda).pintar(Mat::MadeiraPintada, cor::hex(0xB8432F));
    for s in [-1.0f32, 1.0] {
        m.somar(pau(&[vec3(0.0, y + 0.42, 0.0), vec3(s * 0.34, y + 0.36, 0.0), vec3(s * 0.84, y + 0.10, 0.0), vec3(s * (braco + 0.08), y - 0.11, 0.0)], 0.085));
    }
    m.somar(pau(&[vec3(-braco, y - 0.06, 0.0), vec3(braco, y - 0.06, 0.0)], 0.05));
    m.somar(amarrado(0.125, 3, 0.024, 9).mover(0.0, y - 0.12, 0.0));
    let gancho = [vec3(0.0, y + 0.40, 0.0), vec3(0.0, y + 0.68, 0.0), vec3(0.20, y + 0.84, 0.0), vec3(0.16, y + 1.08, 0.0), vec3(-0.08, y + 1.12, 0.0), vec3(-0.22, y + 0.94, 0.0)];
    m.somar(tubo(&curva(&gancho, 18), |_| 0.032, 6, Ponta::Redonda).pintar(Mat::Metal, cor::hex(0xD5D9D7)));
    // De um lado o feixe que sobe; do outro a porca que faz o peso.
    let feixe = vec3(braco, y - 1.42, 0.0);
    m.somar(fio(&[vec3(braco, y - 0.05, 0.0), feixe + Vec3::Y * 0.16], 0.018, 3, 5, Mat::Corda, cor::LINHO));
    for (k, (x, sobe)) in [(-0.125, -0.07), (0.125, -0.07), (0.0, 0.145)].into_iter().enumerate() {
        m.somar(graveto(feixe + vec3(x, sobe, -0.46), feixe + vec3(x, sobe, 0.46), 0.125, 81 + k as u64));
    }
    m.somar(enrolado(0.245, 2, 0.024, 12, cor::LINHO).girar_x(90.0).mover_v(feixe));
    let porca = vec3(-braco, y - 0.50, 0.0);
    m.somar(fio(&[vec3(-braco, y - 0.05, 0.0), porca + Vec3::Y * 0.12], 0.018, 3, 5, Mat::Corda, cor::LINHO));
    m.somar(roda(0.20, 6, 0.13, 0.08, Mat::Metal, cor::hex(0x9AA09E), 6).mover_v(porca));
    m.girar_y(-35.0).mover(1.72, -0.03, -0.72)
}

/// Terceiro nível: uma engrenagem de relógio virou serra de mesa, com um guindaste atrás. A parte `serra` gira em volta
/// de Z.
pub fn lenheiro_n3() -> Modelo {
    let eixo = vec3(2.10, 0.50, 1.06);
    let mut m = guindaste();
    // Dois cavaletes em A seguram o eixo, um de cada lado da tora.
    for z in [eixo.z - 0.27, eixo.z + 0.27] {
        for s in [-1.0f32, 1.0] {
            m.somar(fosforo(vec3(eixo.x + s * 0.30, -0.03, z), vec3(eixo.x - s * 0.05, eixo.y + 0.12, z + 0.03 * s), s < 0.0));
        }
        m.somar(amarrado(0.065, 2, 0.020, 8).girar_x(90.0).mover(eixo.x, eixo.y + 0.03, z));
    }
    // Serragem, e as tábuas que saem prontas.
    let monte = torno(&[vec2(0.44, -0.02), vec2(0.30, 0.05), vec2(0.13, 0.13), vec2(0.0, 0.16)], 18, 70.0).tremer(0.03, 3.4, 5).pintar(Mat::Terra, cor::hex(0xF2CE96));
    m.somar(monte.mover(eixo.x + 0.12, 0.0, eixo.z + 0.02));
    for k in 0..6 {
        let torto = [2.0, -5.0, 4.0, -2.0, 7.0, -4.0][k];
        m.somar(palito(0.98, 0.24, 0.055, cor::hex(if k % 2 == 0 { 0xE0BE8A } else { 0xCFA670 }), 60 + k as u64).girar_y(90.0 + torto).mover(2.72 + 0.27 * (k % 2) as f32 - 0.13, 0.03 + 0.056 * (k / 2) as f32, 0.62));
    }
    m.somar(palito(0.90, 0.22, 0.05, cor::hex(0xE0BE8A), 70).girar_y(90.0).girar_x(-62.0).mover(2.44, 0.40, 0.02));
    let latao = cor::hex(0xC79A4E);
    let mut serra = roda(0.50, 24, 0.055, 0.05, Mat::Metal, latao, 3);
    for k in 0..5 {
        let p = Vec2::from_angle(TAU * k as f32 / 5.0) * 0.27;
        for z in [0.030, -0.030] {
            serra.somar(pinta(0.085, 12).girar_x(if z > 0.0 { 90.0 } else { -90.0 }).mover(p.x, p.y, z).pintar(Mat::Metal, cor::hex(0x4A3A28)));
        }
    }
    serra.somar(roda(0.17, 10, 0.05, 0.04, Mat::Metal, cor::hex(0xC9CDCB), 4).mover(0.0, 0.0, 0.055));
    serra.somar(tubo(&[vec3(0.0, 0.0, -0.36), vec3(0.0, 0.0, 0.42)], |_| 0.032, 8, Ponta::Plana).pintar(Mat::Metal, cor::FERRO));
    // Manivela, que roda junto.
    serra.somar(tubo(&[vec3(0.0, 0.0, 0.40), vec3(0.20, 0.0, 0.40)], |_| 0.026, 6, Ponta::Redonda).pintar(Mat::Metal, cor::FERRO));
    serra.somar(tubo(&[vec3(0.20, 0.0, 0.38), vec3(0.20, 0.0, 0.58)], |_| 0.042, 7, Ponta::Redonda).pintar(Mat::MadeiraPintada, cor::hex(0xB23A2C)));
    Modelo::novo("lenheiro_n3", m).parte("serra", serra, eixo, Vec3::Z).acabar(0.8, 0.6)
}

// ---------- lata de cogumelos ----------

/// Altura da terra dentro da lata.
const TERRA: f32 = 0.54;

/// Segundo nível: vidro de remédio que pinga água por um canudo furado.
pub fn canteiro_n2() -> Modelo {
    let pe = vec3(1.02, TERRA - 0.03, -0.86);
    let vidro = cor::hex(0x9A5420);
    let p = [(0.0, 0.0), (0.29, 0.0), (0.33, 0.04), (0.33, 0.74), (0.28, 0.86), (0.14, 0.95), (0.13, 1.05), (0.0, 1.05)].map(|(x, y)| vec2(x, y));
    let corpo = torno(&arredondar(&p, 0.03, 2, false), 24, 50.0).pintar(Mat::Louca, vidro).tingir(|v| Vec3::splat(if v.p.y < 0.52 { 0.80 } else { 1.25 }));
    let rotulo = superficie(12, 1, |u, v| {
        let a = -1.25 + 2.5 * u;
        vec3(a.sin() * 0.337, 0.16 + 0.44 * v, a.cos() * 0.337)
    }).pintar(Mat::Papel, CREME);
    let gota = chapa(&gota(0.24), &[], 0.02, 0.006).mover(0.0, 0.37, 0.345).pintar(Mat::Papel, cor::hex(0x3E7E96));
    let tampa = torno(&[vec2(0.0, 0.0), vec2(0.175, 0.0), vec2(0.185, 0.02), vec2(0.185, 0.16), vec2(0.16, 0.18), vec2(0.0, 0.18)], 18, 40.0).pintar(Mat::Louca, cor::hex(0xE8E2D2)).mover(0.0, 1.02, 0.0);
    let pera = torno(&[vec2(0.0, 0.0), vec2(0.115, 0.0), vec2(0.115, 0.06), vec2(0.15, 0.16), vec2(0.135, 0.30), vec2(0.07, 0.38), vec2(0.0, 0.40)], 16, 70.0).pintar(Mat::Louca, cor::hex(0xB23A2C)).mover(0.0, 1.19, 0.0);
    let mut m = juntar([corpo, rotulo, gota, tampa, pera]).girar_y(8.0).girar_z(-3.0).mover_v(pe);
    // O canudo sai da tampa, dobra na sanfona e corre por cima da terra, com a ponta tampada.
    let y = TERRA + 0.90;
    let cano = curva(&[pe + vec3(-0.12, 1.11, 0.02), vec3(0.62, TERRA + 1.06, -0.84), vec3(0.36, y + 0.04, -0.80), vec3(-0.40, y - 0.02, -0.78), vec3(-1.36, y - 0.08, -0.74)], 34);
    let canudo = tubo(&cano, |t| if (0.10..0.24).contains(&t) { 0.062 + 0.012 * (t * 260.0).sin() } else { 0.062 }, 9, Ponta::Plana);
    m.somar(canudo.pintar(Mat::Papel, CREME).cada(|v| {
        if (v.p.x * 5.2 + 0.16 * v.n.y).rem_euclid(1.0) < 0.42 {
            v.cor = cor::hex(0xB8432F);
        }
    }));
    for (k, x) in [-0.18f32, -1.18].into_iter().enumerate() {
        let c = no_perfil_x(&cano, x);
        let base = vec3(x, TERRA - 0.06, c.z - 0.02);
        m.somar(graveto(base, c - Vec3::Y * 0.03, 0.034, 30 + k as u64));
        for s in [-1.0, 1.0] {
            m.somar(graveto(c - Vec3::Y * 0.10, c + vec3(0.0, 0.10, 0.095 * s), 0.022, 33 + k as u64));
        }
    }
    // Gotas penduradas nos furos, e a terra molhada embaixo de cada uma.
    for (k, x) in [0.16f32, -0.44, -0.72, -0.98].into_iter().enumerate() {
        let c = no_perfil_x(&cano, x);
        let cai = 0.04 + 0.13 * (k % 3) as f32;
        m.somar(esfera(0.040, 4).escalar(0.85, 1.35, 0.85).mover_v(c - Vec3::Y * (0.075 + cai)).pintar(Mat::Cera, cor::hex(0x9FD6E2)));
        m.somar(pinta(0.13, 12).mover(c.x, TERRA + 0.075, c.z + 0.02).pintar(Mat::Louca, cor::hex(0x3A2C22)));
    }
    Modelo::novo("canteiro_n2", m).acabar(0.6, 0.6)
}
fn gota(t: f32) -> Vec<Vec2> {
    (0..16).map(|k| TAU * k as f32 / 16.0).map(|a| vec2(a.sin() * 0.36 * (1.0 - 0.5 * (1.0 + a.cos()) * 0.92), a.cos() * 0.5 - 0.02) * t * vec2(1.6, 1.0)).collect()
}
/// O ponto do cano mais perto de `x`.
fn no_perfil_x(c: &[Vec3], x: f32) -> Vec3 {
    *c.iter().min_by(|a, b| (a.x - x).abs().total_cmp(&(b.x - x).abs())).unwrap()
}

/// Terceiro nível: uma latinha redonda de bala por cima, com mais uma safra.
pub fn canteiro_n3() -> Modelo {
    let (c, y, r, alto) = (vec3(-0.98, 0.0, -0.66), 1.62, 0.70, 0.30);
    let mut m = Malha::nova();
    for (k, a) in [35.0f32, 160.0, 275.0].into_iter().enumerate() {
        let d = Vec2::from_angle(a.to_radians()) * 0.42;
        let cores = [0xC28F33, 0x3B7F7B, 0xA3402C];
        let l = engenhocas::oficina::lapis(y - TERRA + 0.10, 0.065, cor::hex(cores[k]), false, false);
        m.somar(l.mover(c.x + d.x, TERRA - 0.06, c.z + d.y));
    }
    let p = [(0.0, 0.0), (r - 0.03, 0.0), (r, 0.03), (r, alto), (r + 0.025, alto + 0.012), (r + 0.012, alto + 0.035), (r - 0.022, alto + 0.022), (r - 0.022, alto - 0.10)].map(|(x, y)| vec2(x, y));
    let lata = torno(&p, 40, 40.0).pintar(Mat::Louca, cor::hex(0xC58A2C)).cada(|v| {
        let q = v.p.x.hypot(v.p.z);
        if v.p.y > alto - 0.005 {
            (v.mat, v.cor) = (Mat::Metal, cor::hex(0xCFCDC4));
        } else if q > r - 0.01 && (0.08..0.23).contains(&v.p.y) {
            v.cor = cor::hex(0xE8DDC0);
        }
    });
    let mut em = lata;
    // Bolinhas pintadas em volta.
    for k in 0..16 {
        let a = TAU * k as f32 / 16.0;
        let n = vec3(a.sin(), 0.0, a.cos());
        em.somar(pinta(0.045, 8).apontar_y(n).mover_v(n * (r + 0.004) + Vec3::Y * 0.155).pintar(Mat::Louca, if k % 2 == 0 { TINTO } else { cor::hex(0x3E6E88) }));
    }
    let chao = alto - 0.075;
    em.somar(pinta(r - 0.03, 26).refinar(0.2).tremer(0.03, 4.0, 3).mover(0.0, chao, 0.0).pintar(Mat::Terra, cor::hex(0x54402F)));
    let mudas: [(f32, f32, f32, u32, usize); 6] = [(-0.34, 0.12, 0.20, 0xD9702B, 4), (0.08, 0.30, 0.23, 0xB8402E, 6), (0.40, 0.02, 0.18, 0x7A4A78, 0), (-0.06, -0.22, 0.25, 0xDDB05C, 5), (0.30, -0.38, 0.17, 0xD9702B, 3), (-0.42, -0.30, 0.17, 0x6C7FA8, 0)];
    for (k, (x, z, q, tom, pintas)) in mudas.into_iter().enumerate() {
        em.somar(cogu(q, cor::hex(tom), pintas, [(k as f32 * 2.1).sin() * 9.0, k as f32 * 50.0, (k as f32 * 1.3).cos() * 8.0], vec3(x, chao + q * 1.48, z)));
    }
    for (k, (x, z)) in [(-0.12, 0.52), (0.52, 0.28), (-0.55, -0.02)].into_iter().enumerate() {
        em.somar(seixo(vec3(0.12, 0.08, 0.10), 80 + k as u64).mover(x, chao + 0.01, z));
    }
    m.somar(em.girar_z(-2.5).girar_x(3.0).mover(c.x, y, c.z));
    Modelo::novo("canteiro_n3", m).acabar(0.6, 0.6)
}
