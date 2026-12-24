//! O telhado remendado e tudo que mora em cima dele: lata, carta, régua, pedras, musgo e a luva-colchão.
use crate::oficina::*;
use forja::prelude::*;

pub const TINTA_CREME: Vec3 = cor::hex(0xE6DABD);
pub const GRAFITE: Vec3 = cor::hex(0x3B3A3C);
pub const Z_FRENTE: f32 = 1.38;
pub const Z_TRAS: f32 = -1.25;
pub const R_VIGA: f32 = 0.11;

/// Topo da viga da frente em x: sobe para a direita e tem barriga no meio.
pub fn viga_da_frente(x: f32) -> f32 {
    3.34 + 0.08 * x - 0.13 * (1.0 - (x / 2.6).powi(2))
}
fn viga_de_tras(x: f32) -> f32 {
    2.89 + 0.045 * x - 0.03 * (1.0 - (x / 2.6).powi(2))
}
/// Altura em que uma tábua do telhado descansa sobre as duas vigas.
fn apoio(x: f32, z: f32) -> f32 {
    mistura(viga_de_tras(x), viga_da_frente(x), (z - Z_TRAS) / (Z_FRENTE - Z_TRAS))
}
fn de_cima(x: f32) -> Vec3 {
    vec3(-0.06 - 0.03 * x, 1.0, -(viga_da_frente(x) - viga_de_tras(x)) / (Z_FRENTE - Z_TRAS))
}

/// Uma tábua do telhado: esquerda, largura, de trás, até a frente, torção em planta, sobe no vizinho,
/// material, cor, quebra.
type Ripa = (f32, f32, f32, f32, f32, bool, Mat, u32, f32);

pub fn telhado() -> Malha {
    use Mat::{Madeira as Nova, MadeiraVelha as Velha};
    let ripas: [Ripa; 10] = [
        (-2.68, 0.58, -1.62, 1.34, 0.05, false, Velha, 0x9A8F80, 0.0),
        (-2.16, 0.68, -2.02, 1.92, 0.03, true, Velha, 0x7C6047, 0.0),
        (-1.56, 0.50, -1.60, 1.52, 0.06, true, Nova, 0xB08A5C, 0.0),
        (-1.12, 0.60, -1.96, 0.50, 0.03, true, Velha, 0xA99B87, 0.0),
        (-0.60, 0.62, -1.66, 0.62, -0.03, true, Nova, 0x8A6844, 0.0),
        (-0.05, 0.48, -2.05, 2.06, 0.05, false, Velha, 0x6F5A47, 0.0),
        (0.40, 0.80, -1.55, 1.55, 0.0, false, Velha, 0x7B7066, 0.0),
        (1.12, 0.60, -1.98, 1.86, -0.07, false, Velha, 0xA08C72, 0.0),
        (1.60, 0.52, -1.58, 1.70, 0.04, true, Nova, 0x9C7449, 0.48),
        (2.03, 0.62, -1.92, 1.22, -0.05, true, Velha, 0x8D8478, 0.0),
    ];
    let mut m = Malha::nova();
    for (k, (x, larg, a, b, torto, sobe, mat, c, quebra)) in ripas.into_iter().enumerate() {
        let esp = [0.11, 0.09, 0.12][k % 3];
        let xc = x + larg * 0.5;
        let (alto, tomba) = if sobe { (esp, 0.18) } else { (esp * 0.5, 0.0) };
        let p = |z: f32, dx: f32| vec3(xc + dx, apoio(xc, z) + alto - 0.01, z);
        let t = prancha(b - a, larg, esp, mat, cor::hex(c), quebra, 80 + k as u64);
        m.somar(deitar(t, p(a, -torto), p(b, torto), de_cima(xc) + Vec3::X * tomba));
    }
    // Remendos pregados por cima, atravessados.
    let arv = Arvore::nova(&m);
    let remendo = |a: Vec2, b: Vec2, larg: f32, c: u32, s: u64| {
        let em = |q: Vec2| vec3(q.x, topo(&arv, q.x, q.y) + 0.035, q.y);
        deitar(prancha(a.distance(b), larg, 0.07, Nova, cor::hex(c), 0.0, s), em(a), em(b), de_cima(a.x))
    };
    m.somar(remendo(vec2(-1.98, 0.46), vec2(-1.46, 1.42), 0.32, 0xC29A66, 90));
    m.somar(remendo(vec2(1.42, -1.48), vec2(1.80, -0.50), 0.30, 0xB4905F, 91));
    let arv = Arvore::nova(&m);
    let prego = |x: f32, z: f32| cabeca_de_prego(0.038).apontar_y(de_cima(x)).mover(x, topo(&arv, x, z), z);
    m.somar(juntar([-2.50, -2.28, -1.98, -1.66, -1.36, 0.06, 0.32, 1.24, 1.55, 1.78, 1.98, 2.22, 2.48].map(|x| prego(x, 1.13 + 0.03 * (x * 9.0).sin()))));
    m.somar(juntar([-2.42, -1.90, -1.40, -0.82, -0.30, 0.22, 1.40, 1.88, 2.36].map(|x| prego(x, -1.42 + 0.04 * (x * 7.0).sin()))));
    let viga = |z: f32, f: fn(f32) -> f32, s: u64| tora(vec3(-2.62, 0.0, z), vec3(2.62, 0.0, z), R_VIGA, s).deformar(|p| p + Vec3::Y * (f(p.x) - R_VIGA));
    m.com(lata()).com(carta()).com(viga(Z_FRENTE, viga_da_frente, 3)).com(viga(Z_TRAS, viga_de_tras, 5))
}

/// Folha de lata de conserva batida: frisos atravessados, beira enrolada, cantos levantados, ferrugem.
fn lata() -> Malha {
    let (comp, larg) = (3.06, 0.96);
    // U anda em Z e V em X: o lado de fora é o de cima.
    let folha = superficie(8, 44, |u, v| {
        let (x, z) = ((v - 0.5) * comp, (u - 0.5) * larg);
        let meio = degrau(1.22, 1.0, x.abs()) * degrau(0.06, 0.18, (x + 0.12).abs());
        let canto = (x.abs() / comp * 2.0).powi(6) * (z.abs() / larg * 2.0).powi(2);
        let y = 0.040 * (x * TAU / 0.35).sin() * meio + 0.13 * canto + 0.045 * ruido3(vec3(x * 1.3, 0.0, z * 1.7), 9);
        vec3(x, y, z + 0.03 * ruido3(vec3(x * 1.5, z.signum(), 3.0), 5))
    })
    .pintar(Mat::Metal, cor::hex(0xF1F0E6))
    .tingir(|v| Vec3::ONE.lerp(vec3(0.62, 0.42, 0.28), 0.8 * degrau(0.34, 0.52, v.p.z.abs() + 0.12 * ruido3(v.p * 3.0, 4))));
    let beira = tubo(&reamostrar(&[vec3(1.52, 0.05, -0.47), vec3(1.53, 0.03, 0.0), vec3(1.50, 0.07, 0.47)], 7), |_| 0.035, 6, Ponta::Redonda).pintar(Mat::Metal, cor::hex(0xD8D7CC));
    let chapa = Arvore::nova(&folha);
    // Manchas de ferrugem coladas na lata, com o contorno roído.
    let manchas = [(-1.18, -0.10, 0.24, 1), (0.98, 0.14, 0.20, 2), (0.10, 0.24, 0.15, 3)].map(|(x, z, r, s)| {
        pintura(&contorno(18, |a| r * (1.0 + 0.5 * ruido3(vec3(a.cos() * 1.3, a.sin() * 1.3, 0.0), s))), Mat::Ferrugem, cor::hex(0x8A5A3C))
            .refinar(0.12)
            .girar_x(-90.0)
            .escalar(1.0, 1.0, 1.3)
            .mover(x, 0.4, z)
            .deformar(|p| vec3(p.x, p.y, p.z.clamp(-0.44, 0.44)))
            .grudar_em(&chapa, Vec3::NEG_Y, 1.0, 0.008)
    });
    let pregos = [(-1.40, -0.34), (-1.42, 0.30), (1.36, -0.36), (1.38, 0.34)].map(|(x, z)| cabeca_de_prego(0.045).mover(x, topo(&chapa, x, z) + 0.01, z));
    let p = |z: f32| vec3(0.80, apoio(0.80, z) + 0.165, z);
    deitar(folha.com(beira).com(juntar(manchas)).com(juntar(pregos)), p(-1.42), p(1.62), de_cima(0.8))
}

/// Tábua pintada como carta de baralho, com o ás virado para quem olha da frente.
fn carta() -> Malha {
    let (x, y) = (0.56, 0.80);
    let tabuleiro = chapa(&arredondar(&[vec2(-x, -y), vec2(x, -y), vec2(x, y), vec2(-x, y)], 0.13, 4, true), &[], 0.08, 0.022).refinar(0.45).pintar(Mat::MadeiraPintada, TINTA_CREME);
    let naipe = |t: f32| {
        let c: Vec<Vec2> = (0..26)
            .map(|k| TAU * k as f32 / 26.0)
            .map(|a| vec2(-16.0 * a.sin().powi(3), 13.0 * a.cos() - 5.0 * (2.0 * a).cos() - 2.0 * (3.0 * a).cos() - (4.0 * a).cos()) * t / 32.0)
            .collect();
        pintura(&c, Mat::MadeiraPintada, cor::hex(0xB8291F))
    };
    let canto = juntar([naipe(0.17).mover(-0.40, 0.60, 0.0), naipe(0.17).girar_z(180.0).mover(0.40, -0.60, 0.0)]);
    let m = tabuleiro
        .com(naipe(0.66).mover(0.0, 0.02, 0.048))
        .com(canto.mover(0.0, 0.0, 0.048))
        .com(juntar([(-0.45, 0.70), (0.46, 0.71), (0.45, -0.71), (-0.46, -0.70)].map(|(x, y)| cabeca_de_prego(0.04).girar_x(90.0).mover(x, y, 0.045))))
        .deformar(|p| p + Vec3::Z * 0.06 * p.x * p.x)
        .tingir(|v| Vec3::splat(1.0 - 0.30 * degrau(0.50, 0.95, (v.p.x / 0.56).abs().max((v.p.y / 0.80).abs()) + 0.12 * ruido3(v.p * 4.0, 2) - 0.12)));
    let cima = de_cima(-0.56);
    m.girar_z(3.5).girar(olhar(cima, vec3(0.0, cima.z, -1.0))).mover(-0.56, apoio(-0.56, 1.04) + 0.17, 1.04)
}

/// O que segura e o que mora em cima do telhado: régua, vara, pedras e musgo.
pub fn em_cima(arv: &Arvore) -> Malha {
    let alto = |x: f32, z: f32, f: f32| vec3(x, topo(arv, x, z) + f, z);
    let vara: Vec<Vec3> = [(-2.52, -1.52), (-1.3, -1.50), (0.1, -1.54), (1.3, -1.46), (2.5, -1.52)].iter().map(|&(x, z)| alto(x, z, 0.05)).collect();
    let mut m = galho(&vara, 0.07, 0.055, 2, 6);
    for (k, x) in [-2.05, 0.02, 2.02].into_iter().enumerate() {
        m.somar(voltas(0.075, 3, 0.022, cor::LINHA, k as u64).girar_z(90.0).mover_v(alto(x, -1.51, 0.05)));
    }
    // A régua descansa nos dois pontos mais altos que acha.
    let em = |x: f32| (-3..=3).map(|k| topo(arv, x + 0.12 * k as f32, 0.02)).fold(0.0, f32::max) + 0.03;
    m.somar(deitar(regua(), vec3(-2.24, em(-1.9), 0.10), vec3(2.42, em(2.1), -0.06), de_cima(0.0)));
    for (x, z, r, s) in [(0.62, -1.08, 0.21, 3), (1.02, -0.98, 0.12, 5), (2.32, 0.42, 0.16, 6)] {
        m.somar(seixo(r, cor::PEDRA, s).mover_v(alto(x, z, -0.03)));
    }
    for (k, (x, z, r)) in [(-2.34, -1.24, 0.24), (-2.06, -1.32, 0.15), (-2.48, -0.92, 0.13), (0.14, -1.26, 0.17), (0.36, -1.14, 0.12), (1.90, -1.2, 0.22), (2.16, -1.05, 0.13), (2.38, 0.72, 0.14)].into_iter().enumerate() {
        m.somar(musgo(alto(x, z, 0.0), de_cima(x), r, 20 + k as u64));
    }
    m
}

/// Régua escolar quebrada: um traço por centímetro (0,22 u), mais comprido de cinco em cinco.
fn regua() -> Malha {
    let pau = prancha(4.72, 0.44, 0.06, Mat::Madeira, cor::hex(0xD6AE62), 0.34, 71);
    let arv = Arvore::nova(&pau);
    let tracos = juntar((0..20).map(|k| {
        let l = if k % 5 == 0 { 0.26 } else { 0.14 };
        let (x, z) = (-2.22 + 0.222 * k as f32, 0.20);
        pintura(&[vec2(-0.021, 0.0), vec2(0.021, 0.0), vec2(0.021, l), vec2(-0.021, l)], Mat::Barro, GRAFITE).girar_x(-90.0).mover(x, 0.3, z)
    }));
    pau.com(tracos.grudar_em(&arv, Vec3::NEG_Y, 1.0, 0.007)).com(cabeca_de_prego(0.05).mover(-2.12, topo(&arv, -2.12, -0.06), -0.06))
}

/// Luva de lã de criança: ponta em -X, punho canelado (o travesseiro) em +X, dedão para trás.
pub fn luva() -> Malha {
    let la = cor::hex(0x3E7C78);
    // Cada ponto do perfil: x, meia largura, meia altura. O x cai com V, então a volta é +U.
    let bolsa = |perfil: &[Vec3], lados: usize, linhas: usize| {
        let p = curva(perfil, linhas + 1);
        superficie(lados, linhas, |u, v| {
            let q = no_perfil(&p, v);
            let (sn, cs) = (u * TAU).sin_cos();
            vec3(q.x, q.z * (1.0 + sn.signum() * sn.abs().powf(0.75)), q.y * cs.signum() * cs.abs().powf(0.85))
        })
        .trocar_uv()
    };
    let palma = bolsa(&[vec3(0.42, 0.30, 0.09), vec3(0.10, 0.36, 0.12), vec3(-0.30, 0.43, 0.13), vec3(-0.68, 0.41, 0.12), vec3(-0.94, 0.27, 0.095), vec3(-1.04, 0.02, 0.03)], 20, 21);
    let dedao = bolsa(&[vec3(0.10, 0.10, 0.07), vec3(-0.10, 0.155, 0.10), vec3(-0.34, 0.15, 0.10), vec3(-0.50, 0.09, 0.07), vec3(-0.55, 0.01, 0.03)], 12, 8);
    let mao = palma
        .pintar(Mat::Trico, la)
        .cada(|v| {
            // Barra de duas listras cor de lã crua atravessando a palma.
            if (v.p.x + 0.30).abs() < 0.05 || (v.p.x + 0.54).abs() < 0.05 {
                v.cor = TINTA_CREME;
            }
        })
        .deformar(|p| p - Vec3::Y * 0.07 * degrau(0.1, 0.24, p.y) * (-(p.x + 0.35).powi(2) / 0.22 - p.z * p.z / 0.05).exp())
        .com(dedao.pintar(Mat::Trico, la * 0.95).girar_y(-52.0).mover(0.02, 0.01, -0.30));
    let perfil = [vec3(0.30, 0.28, 0.08), vec3(0.32, 0.37, 0.15), vec3(0.46, 0.40, 0.17), vec3(0.62, 0.395, 0.165), vec3(0.74, 0.36, 0.14), vec3(0.755, 0.28, 0.07), vec3(0.66, 0.20, 0.01)];
    let punho = superficie(48, 6, |u, v| {
        let q = no_perfil(&perfil, v);
        let a = -u * TAU;
        let nervo = 1.0 + 0.05 * (a * 16.0).cos();
        vec3(q.x, 0.17 + q.z * nervo * a.sin(), q.y * nervo * a.cos())
    });
    mao.tremer(0.016, 2.6, 4).com(punho.trocar_uv().pintar(Mat::Trico, cor::FELTRO_MOSTARDA).tremer(0.02, 1.6, 8))
}
