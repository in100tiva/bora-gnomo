//! Cinco bancos para a roda da fogueira, todos com assento entre 0,32 e 0,38 u.
//! Materiais: tora, botão de casaco, rolha, carretel, feltro, lápis e dominó.
//! História: cada um trouxe de casa o que tinha. O lápis veio roído, e o dono do toco conta os cochilos
//! riscando a casca.
use crate::achados::{PRETO, carretel, domino, rolha};
use crate::oficina::*;
use forja::prelude::*;

/// Toco de árvore de raiz aberta. Na frente, sem casca, cinco riscos de contagem.
pub fn banco_toco() -> Modelo {
    const ALT: f32 = 0.36;
    let mut d = Dado::novo(4);
    let raizes: Vec<(f32, f32)> = (0..5).map(|k| (TAU * (k as f32 + d.mm(0.18)) / 5.0, d.entre(0.10, 0.18))).collect();
    let raio = |a: f32, y: f32| {
        let pe = (1.0 - y / ALT).max(0.0).powf(2.4);
        let abre: f32 = raizes.iter().map(|(g, l)| l * (((a - g).cos() - 0.62) / 0.38).max(0.0).powf(1.3)).sum();
        0.315 + 0.018 * (a * 3.0 + 0.7).sin() + 0.012 * (a * 7.0).sin() + abre * pe
    };
    let em = |a: f32, y: f32, r: f32| vec3(a.sin() * r, y, a.cos() * r);
    let casca = superficie(30, 9, |u, v| {
        let (a, y) = (u * TAU, ALT * v - 0.02 * (1.0 - v));
        em(a, y, raio(a, y))
    });
    let casca = casca.trocar_uv().pintar(Mat::Casca, cor::hex(0x7A5F47));
    // Tampo serrado, um degrau acima da casca, com os anéis fora do centro.
    let tampo = superficie(30, 3, |u, v| {
        let (a, k) = (u * TAU, (v * 3.0).round() as usize);
        em(a, ALT + [-0.02, 0.008, 0.010, 0.010][k], raio(a, ALT) * [0.97, 0.955, 0.5, 0.0][k])
    });
    let tampo = tampo.normais(50.0).cada(|v| v.uv = vec2(v.p.x, v.p.z) * 1.35 + vec2(0.54, 0.47)).pintar(Mat::Corte, cor::MADEIRA_CLARA).tingir(|v| Vec3::splat(1.0 - 0.25 * degrau(0.20, 0.31, vec2(v.p.x, v.p.z).length())));
    let mut m = sujar_pe(casca, 0.16).com(tampo);
    // Leva um desenho plano para a casca: X anda em volta do toco e Z é a folga até a casca.
    let colar = |p: Vec3| {
        let a = 0.42 + p.x / 0.33;
        em(a, p.y, raio(a, p.y) + p.z)
    };
    let borda = |a: f32| Vec2::from_angle(a) * vec2(0.165, 0.092) * (1.0 + 0.13 * ruido3(vec3(a.cos() * 1.9, a.sin() * 1.9, 0.0), 5)) + vec2(0.0, 0.195);
    let pelado = superficie(20, 3, |u, v| borda(u * TAU).lerp(vec2(0.0, 0.195), v).extend(0.006));
    m.somar(pelado.cada(|v| v.uv = vec2(v.p.y, v.p.x)).pintar(Mat::Madeira, cor::hex(0xD9B988)).deformar(colar));
    let beira: Vec<Vec3> = (0..=20).map(|k| borda(TAU * k as f32 / 20.0).extend(0.004)).collect();
    m.somar(tubo(&beira, |_| 0.013, 4, Ponta::Aberta).pintar(Mat::Casca, cor::CASCA).deformar(colar));
    let riscos = (0..4).map(|k| k as f32 * 0.043 - 0.075).map(|x| vec![vec2(x + 0.004, 0.245), vec2(x - 0.003, 0.20), vec2(x + 0.002, 0.145)]);
    let riscos = juntar(riscos.chain([vec![vec2(-0.105, 0.165), vec2(-0.01, 0.192), vec2(0.085, 0.232)]]).map(|l| traco(&l, 0.016)));
    m.somar(riscos.refinar(0.04).mover(0.0, 0.0, 0.011).pintar(Mat::Barro, PRETO).deformar(colar));
    // A rachadura que o sol abriu no tampo.
    let racha = [vec2(0.05, 0.02), vec2(0.13, 0.05), vec2(0.20, 0.045), vec2(0.30, 0.09)];
    m.somar(traco(&racha, 0.020).girar_x(-90.0).mover(0.0, ALT + 0.014, 0.0).pintar(Mat::Madeira, cor::hex(0x4A3527)));
    let musgo = musgo_em(&m, 4, 0.085, 6, |p, _| p.y < 0.16 && p.x < 0.0);
    m.somar(musgo);
    // Um cogumelinho de lado, que já se acha parte do banco.
    m.somar(cogumelo(0.17, 0.075, 0.5, cor::COGUMELO_LARANJA, false, 2).mover(0.36, 0.03, -0.18));
    Modelo::novo("banco_toco", m).ponto("senta1", vec3(0.0, ALT + 0.01, 0.0), 0.0).ocupa(0.0, 0.0, 0.42).acabar(0.4, 0.4)
}

/// Botão de casaco em cima de uma rolha, preso com linha grossa em cruz.
pub fn banco_botao() -> Modelo {
    const TOPO: f32 = 0.35;
    const R: f32 = 0.36;
    let perfil = [(0.0, 0.0), (0.90, 0.0), (1.0, 0.045), (0.985, 0.095), (0.90, 0.115), (0.80, 0.085), (0.72, 0.065), (0.0, 0.062)].map(|(x, y)| vec2(x * R, y));
    let prato = torno(&arredondar(&perfil, 0.012, 2, false), 30, 70.0).cada(|v| {
        v.uv = vec2(v.p.x, v.p.z);
        // Uma lasca na beira, de quando o botão caiu do casaco.
        let lasca = degrau(0.30, 0.10, (v.p.x.atan2(v.p.z) + 0.75).abs()) * degrau(R * 0.86, R, vec2(v.p.x, v.p.z).length());
        v.p *= vec3(1.0 - 0.11 * lasca, 1.0 - 0.30 * lasca, 1.0 - 0.11 * lasca);
        v.cor = cor::FELTRO_VERMELHO.lerp(cor::hex(0xCF8272), lasca);
        v.mat = Mat::Louca;
    });
    let mut costura = Malha::nova();
    // Furos e a linha que atravessa em cruz.
    let furo = |g: f32| Vec2::from_angle(g.to_radians()) * 0.105;
    for g in [45.0f32, 135.0, 225.0, 315.0] {
        let q = furo(g);
        costura.somar(pinta(0.040, 10).girar_x(-90.0).mover(q.x, 0.066, q.y).pintar(Mat::Barro, PRETO));
    }
    for (a, b, alto) in [(45.0, 225.0, 0.085), (135.0, 315.0, 0.112)] {
        for lado in [-0.017f32, 0.017] {
            let (p, q) = (furo(a), furo(b));
            let desvio = (q - p).perp().normalize() * lado;
            let (p, q) = (p + desvio, q + desvio);
            let caminho = [vec3(p.x, 0.045, p.y), vec3(p.x * 0.75, alto, p.y * 0.75), vec3(0.0, alto + 0.006, 0.0), vec3(q.x * 0.75, alto, q.y * 0.75), vec3(q.x, 0.045, q.y)];
            costura.somar(tubo(&curva(&caminho, 9), |_| 0.017, 5, Ponta::Aberta).pintar(Mat::Corda, cor::LINHA));
        }
    }
    let assento = prato.com(costura).girar_z(3.0).girar_x(-2.0).mover(0.0, TOPO - 0.075, 0.0);
    let mut m = sujar_pe(rolha(0.215, 0.30, 8), 0.12).com(assento);
    // A ponta da linha sobrou embaixo do botão.
    m.somar(fio(&[vec3(0.10, 0.30, 0.17), vec3(0.17, 0.20, 0.24), vec3(0.15, 0.06, 0.25), vec3(0.24, 0.018, 0.30), vec3(0.36, 0.018, 0.24)], 0.015, 14, 5).cor(cor::LINHA));
    m.somar(seixo(vec3(0.14, 0.09, 0.12), 3).mover(-0.22, 0.0, 0.12)).somar(seixo(vec3(0.09, 0.07, 0.08), 4).mover(-0.17, 0.0, 0.22));
    Modelo::novo("banco_botao", m).ponto("senta1", vec3(0.0, TOPO, 0.0), 0.0).ocupa(0.0, 0.0, 0.38).acabar(0.4, 0.4)
}

/// Carretel em pé com uma almofada de feltro em cima e um alfinete esquecido na linha.
pub fn banco_carretel() -> Modelo {
    let mut m = sujar_pe(carretel(0.31, 0.27, cor::FELTRO_VERDE, 5), 0.08);
    m.somar(almofada(0.54, 0.50, 0.135, Mat::Feltro, cor::FELTRO_MOSTARDA, 7).girar_y(17.0).mover(0.0, 0.240, 0.0));
    // A linha solta dá uma volta no pé e vai embora.
    m.somar(fio(&[vec3(0.20, 0.10, 0.14), vec3(0.32, 0.07, 0.20), vec3(0.36, 0.018, 0.34), vec3(0.20, 0.018, 0.44), vec3(0.06, 0.018, 0.40), vec3(-0.10, 0.018, 0.50)], 0.014, 18, 5).pintar(Mat::Barba, cor::FELTRO_VERDE));
    let (ponta, cabeca) = (vec3(-0.12, 0.13, 0.17), vec3(-0.27, 0.20, 0.37));
    m.somar(tubo(&[ponta, cabeca], |_| 0.010, 5, Ponta::Aberta).pintar(Mat::Metal, cor::LATA)).somar(esfera(0.036, 3).mover_v(cabeca).pintar(Mat::Louca, cor::FELTRO_VERMELHO));
    Modelo::novo("banco_carretel", m).ponto("senta1", vec3(0.0, 0.34, 0.0), 0.0).ocupa(0.0, 0.0, 0.36).acabar(0.4, 0.4)
}

/// Meia tora para dois, de 2,2 u, encaixada em duas achas atravessadas.
pub fn banco_tora() -> Modelo {
    const COMP: f32 = 2.12;
    const TOPO: f32 = 0.35;
    const R: f32 = 0.235;
    // Quanto a casca sobe acima do assento, em ângulo.
    const ABA: f32 = 0.17;
    // Casca: `s` 0..1 dá meia volta por baixo, de trás para a frente.
    let casca_em = |t: f32, s: f32| {
        let a = PI - ABA + (PI + 2.0 * ABA) * s;
        let (sn, cs) = a.sin_cos();
        let r = R * (1.0 + 0.10 * ruido3(vec3(t * 5.0, cs * 1.3, sn * 1.3), 3) + 0.06 * ruido3(vec3(t * 13.0, cs * 3.0, sn * 3.0), 4));
        vec3(COMP * (t - 0.5), sn * r, cs * r)
    };
    // Face rachada a cunha: chata, mas com as fibras repuxadas.
    let face_em = |t: f32, s: f32| {
        let (a, b) = (casca_em(t, 0.0), casca_em(t, 1.0));
        let z = a.z + 0.035 + (b.z - a.z - 0.07) * s;
        vec3(a.x, 0.022 * ruido3(vec3(t * 6.0, z * 5.0, 0.0), 9) + 0.014 * ruido3(vec3(t * 8.0, z * 24.0, 0.0), 10), z)
    };
    const NT: usize = 16;
    let casca = superficie(NT, 14, casca_em).pintar(Mat::Casca, cor::hex(0x6E563F));
    let abas = superficie(1, NT, |u, v| face_em(v, 1.0).lerp(casca_em(v, 1.0), u)).com(superficie(1, NT, |u, v| casca_em(v, 0.0).lerp(face_em(v, 0.0), u)));
    let face = superficie(9, NT, |u, v| face_em(v, u)).cada(|v| v.uv = vec2(v.p.x, v.p.z) + 0.4).pintar(Mat::Madeira, cor::MADEIRA_CLARA).tingir(|v| {
        // Dois lugares lustrados de tanto sentar; o resto acinzentou.
        let lustro = degrau(0.42, 0.12, (v.p.x.abs() - 0.52).abs());
        vec3(0.66, 0.66, 0.68).lerp(Vec3::splat(1.06), lustro) * (1.0 + 0.16 * ruido3(v.p * vec3(2.0, 0.0, 15.0), 6))
    });
    let pontas = juntar([0.0f32, 1.0].map(|t| {
        let mut volta: Vec<Vec2> = (0..=14).map(|k| casca_em(t, k as f32 / 14.0)).chain((0..=9).rev().map(|k| face_em(t, k as f32 / 9.0))).map(|p| vec2(p.z, p.y)).collect();
        let lado = t * 2.0 - 1.0;
        if t > 0.5 {
            volta = volta.iter().rev().map(|p| vec2(-p.x, p.y)).collect();
        }
        mancha(&volta).cada(|v| v.uv = vec2(v.p.x, v.p.y) * 1.9 + 0.5).girar_y(90.0 * lado).mover(COMP * 0.5 * lado, 0.0, 0.0)
    }));
    let tora = juntar([face, casca, abas.pintar(Mat::Casca, cor::hex(0x9A7650)), pontas.pintar(Mat::Corte, cor::MADEIRA_CLARA)]);
    // As pontas saíram do machado fora de esquadro, e a tora é torta de nascença.
    let mut m = tora.deformar(|p| {
        let k = degrau(0.62, 1.1, p.x.abs());
        vec3(p.x + k * (0.22 * p.z + 0.12 * p.y * p.x.signum()), p.y + 0.014 * (p.x * 1.9).sin(), p.z + 0.06 * (p.x * 1.35 + 0.6).cos())
    });
    // Rachadura aberta no sentido do veio.
    let racha = [vec2(-1.06, 0.02), vec2(-0.86, 0.035), vec2(-0.66, 0.02), vec2(-0.45, 0.028)];
    m.somar(traco(&racha, 0.022).refinar(0.10).girar_x(-90.0).cada(|v| v.p.y = 0.013 + 0.022 * ruido3(vec3((v.p.x / COMP + 0.5) * 6.0, v.p.z * 5.0, 0.0), 9)).pintar(Mat::Madeira, cor::hex(0x4A3527)));
    m = m.mover(0.0, TOPO, 0.0);
    for (x, g, s) in [(-0.68f32, 8.0f32, 11u64), (0.70, -6.0, 12)] {
        let e = vec3(g.to_radians().sin(), 0.0, g.to_radians().cos()) * 0.33;
        m.somar(acha(vec3(x, 0.075, 0.02) - e, vec3(x, 0.075, 0.02) + e, 0.090, s));
        // Calço para não rolar.
        m.somar(seixo(vec3(0.13, 0.10, 0.12), s).mover(x + 0.14 * x.signum(), 0.0, 0.17));
    }
    // Só na casca e nas achas: onde se senta, o musgo não vinga.
    let musgo = musgo_em(&m, 5, 0.09, 5, |p, _| p.y < 0.30 && p.x.abs() > 0.3);
    m.somar(musgo);
    Modelo::novo("banco_tora", m).ponto("senta1", vec3(-0.52, TOPO, 0.0), 0.0).ponto("senta2", vec3(0.52, TOPO, 0.0), 0.0).ocupa(-0.6, 0.0, 0.40).ocupa(0.6, 0.0, 0.40).acabar(0.4, 0.4)
}

/// Acha de lenha barata, com os dois topos serrados (a `tora` da Forja tem o triplo de lados).
fn acha(a: Vec3, b: Vec3, r: f32, semente: u64) -> Malha {
    let dir = (b - a).normalize();
    let mut m = tubo(&[a, a.lerp(b, 0.33), a.lerp(b, 0.66), b], |_| r, 11, Ponta::Aberta).tremer(r * 0.18, 4.0, semente as u32).pintar(Mat::Casca, cor::CASCA);
    for (p, n) in [(a, -dir), (b, dir)] {
        m.somar(disco(r * 1.02, 11).apontar_y(n).mover_v(p).pintar(Mat::Corte, cor::MADEIRA_CLARA));
    }
    m
}

/// Lápis de duas cores deitado em dois dominós; 3,4 u, apontado a machado de um lado e roído do outro.
pub fn banco_lapis() -> Modelo {
    const COMP: f32 = 3.4;
    const R: f32 = 0.125;
    const ALT: f32 = 0.13;
    const CONE: f32 = 0.44;
    let (ini, fim) = (0.02 - COMP * 0.5, COMP * 0.5 - CONE);
    let (vermelho, azul, crua) = (cor::hex(0xB23A2C), cor::hex(0x35588A), cor::hex(0xDDB981));
    // Do eixo até a faceta, no ângulo `a`; vale R nas seis quinas.
    let faceta = |a: f32| R * 0.866 / (a.rem_euclid(PI / 3.0) - PI / 6.0).cos();
    let em = |x: f32, a: f32, r: f32| vec3(x, a.sin() * r, a.cos() * r);
    // Dentadas no lado azul: afundam a faceta e arrancam a tinta.
    let dentada = |x: f32, a: f32| degrau(0.0, 0.30, ruido3(vec3(x * 7.0, a.sin() * 1.7, a.cos() * 1.7), 5)) * degrau(ini + 0.62, ini + 0.30, x);
    let trecho = |x0: f32, x1: f32, lados: usize, n: usize, c: Vec3| {
        superficie(lados, n, |u, v| {
            let (x, a) = (x0 + (x1 - x0) * v, -u * TAU);
            em(x, a, faceta(a) * (1.0 - 0.20 * dentada(x, a)))
        })
        .normais(35.0)
        .trocar_uv()
        .pintar(Mat::MadeiraPintada, c)
    };
    let roido = trecho(ini, ini + 0.62, 18, 9, azul).cada(|v| {
        if dentada(v.p.x, v.p.y.atan2(v.p.z)) > 0.45 {
            (v.mat, v.cor) = (Mat::Madeira, crua * 0.85);
        }
    });
    // A tinta termina em onda, onde o cone corta cada faceta.
    let onda = |a: f32| fim + CONE * (1.0 - faceta(a) / R) + 0.004;
    let lingua = superficie(24, 1, |u, v| em(fim + (onda(-u * TAU) - fim) * v, -u * TAU, faceta(-u * TAU))).normais(35.0).trocar_uv().pintar(Mat::MadeiraPintada, vermelho);
    let cone = superficie(24, 4, |u, v| {
        let a = -u * TAU;
        let x = onda(a) + (fim + CONE * 0.74 - onda(a)) * v;
        let lasca = 0.10 * ruido3(vec3(x * 9.0, a.sin() * 2.4, a.cos() * 2.4), 6) * (v * 4.0).min(1.0);
        em(x, a, R * (1.0 - (x - fim) / CONE) * (1.0 + lasca))
    });
    let cone = cone.normais(24.0).trocar_uv().pintar(Mat::Madeira, crua);
    let grafite = tubo(&[vec3(fim + CONE * 0.70, 0.0, 0.0), vec3(fim + CONE * 0.97, 0.0, 0.0)], |t| R * (0.29 - 0.22 * t), 9, Ponta::Redonda).pintar(Mat::Cera, vermelho);
    // O topo azul nunca foi apontado: madeira chata com o miolo no meio.
    let fundo: Vec<Vec2> = (0..18).map(|k| TAU * k as f32 / 18.0).map(|a| Vec2::from_angle(a) * faceta(a) * (1.0 - 0.20 * dentada(ini, a))).collect();
    let topo = mancha(&fundo).pintar(Mat::Madeira, crua).com(pinta(R * 0.32, 9).mover(0.0, 0.0, 0.004).pintar(Mat::Cera, azul)).girar_y(-90.0).mover(ini, 0.0, 0.0);
    let corpo = juntar([trecho(ini + 0.62, -0.03, 6, 5, azul), trecho(-0.03, 0.03, 6, 1, cor::hex(0xD8B25A)), trecho(0.03, fim, 6, 5, vermelho)]);
    let apoio = juntar([(-1.02, 6.0, 2, 4), (0.98, -9.0, 6, 1)].map(|(x, g, a, b)| domino(0.36, 0.74, ALT, a, b).girar_y(g).mover(x, 0.0, 0.0)));
    let m = juntar([roido, corpo, lingua, cone, grafite, topo]).mover(0.0, ALT + R * 0.866, 0.0).com(sujar_pe(apoio, 0.10));
    Modelo::novo("banco_lapis", m).ponto("senta1", vec3(-0.62, 0.35, 0.0), 0.0).ponto("senta2", vec3(0.62, 0.35, 0.0), 0.0).ocupa(-1.0, 0.0, 0.42).ocupa(0.0, 0.0, 0.42).ocupa(1.0, 0.0, 0.42).acabar(0.4, 0.4)
}
