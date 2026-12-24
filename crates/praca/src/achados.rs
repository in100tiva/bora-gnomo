//! Achados: objetos de gente grande que os gnomos catam e reaproveitam.
//! Cada um nasce em pose de catálogo, com a frente em +Z e, quando faz sentido, a base em y = 0.
use crate::oficina::*;
use forja::prelude::*;
use std::f32::consts::FRAC_PI_2;

pub const PRETO: Vec3 = cor::hex(0x35302E);
const MARFIM: Vec3 = cor::hex(0xE9DDBF);

/// Despertador de corda, de raio `r`, com o centro do mostrador na origem. Parou na hora do cochilo.
pub fn relogio(r: f32, lataria: Vec3) -> Malha {
    // A lataria passa da frente do latão, para a cor aparecer em volta do mostrador.
    let perfil = [(0.0, -0.52), (0.74, -0.52), (1.02, -0.38), (1.11, -0.08), (1.09, 0.10), (1.02, 0.17), (0.93, 0.16)].map(|(x, y)| vec2(x, y) * r);
    let aro = [(0.97, 0.12), (0.975, 0.19), (0.93, 0.225), (0.88, 0.19), (0.87, 0.08)].map(|(x, y)| vec2(x, y) * r);
    let corpo = torno(&arredondar(&perfil, r * 0.08, 2, false), 28, 60.0).pintar(Mat::Louca, lataria);
    let aro = torno(&aro, 28, 80.0).pintar(Mat::Metal, cor::LATAO);
    let rosto = torno(&[vec2(r * 0.90, r * 0.085), vec2(r * 0.45, r * 0.095), vec2(0.0, r * 0.10)], 26, 80.0).cada(|v| v.uv = vec2(v.p.x, v.p.z)).pintar(Mat::Papel, MARFIM);
    // Nas costas, as duas borboletas de dar corda.
    let corda = juntar([(-0.34f32, 20.0), (0.30, -50.0)].map(|(x, g)| {
        let asa = rosca(r * 0.10, r * 0.035, 12, 5).escalar(1.0, 1.0, 0.7);
        asa.clone().mover(r * 0.11, 0.0, 0.0).com(asa.mover(-r * 0.11, 0.0, 0.0)).girar_x(90.0).com(cilindro(r * 0.04, r * 0.16, r * 0.01, 7)).girar_y(g).mover(x * r, -r * 0.66, 0.1 * r)
    }));
    let mut m = corpo.com(aro).com(rosto).com(corda.pintar(Mat::Metal, cor::LATAO)).girar_x(90.0);
    // Tinta do mostrador, um fio acima do papel. Mais alta que isto, ela faz sombra no próprio mostrador.
    let z = r * 0.102;
    let mut tinta = Malha::nova();
    for k in 0..12 {
        let (l, g) = if k % 3 == 0 { (0.10, 0.055) } else { (0.10, 0.034) };
        tinta.somar(traco(&[vec2(0.0, r * 0.84), vec2(0.0, r * (0.84 - l))], r * g).girar_z(-30.0 * k as f32));
    }
    for (n, x, y) in [(12, 0.0, 0.40), (3, 0.53, -0.15), (6, 0.0, -0.70), (9, -0.53, -0.15)] {
        tinta.somar(numero(n, r * 0.30, r * 0.056).mover(x * r, y * r, 0.0));
    }
    m.somar(tinta.pintar(Mat::Barro, PRETO).mover(0.0, 0.0, z));
    let ponteiro = |l: f32, w: f32| chapa(&[vec2(-w * 0.5, -r * 0.12), vec2(w * 0.5, -r * 0.12), vec2(w * 0.8, l * 0.72), vec2(0.0, l), vec2(-w * 0.8, l * 0.72)], &[], r * 0.03, r * 0.008).pintar(Mat::Metal, cor::hex(0x3E3A3A));
    m.somar(ponteiro(r * 0.44, r * 0.085).girar_z(-68.0).mover(0.0, 0.0, z + r * 0.03));
    m.somar(ponteiro(r * 0.68, r * 0.055).girar_z(-198.0).mover(0.0, 0.0, z + r * 0.06));
    m.somar(elipsoide(r * 0.07, r * 0.07, r * 0.05, 3).mover(0.0, 0.0, z + r * 0.08).pintar(Mat::Metal, cor::LATAO));
    // Duas campainhas, uma empenada, e o martelo no meio.
    for (lado, torto) in [(-1.0f32, 34.0), (1.0, 24.0)] {
        let sino = [(0.0, 0.0), (0.36, 0.0), (0.38, 0.05), (0.33, 0.20), (0.18, 0.31), (0.05, 0.34), (0.05, 0.40), (0.0, 0.42)].map(|(x, y)| vec2(x, y) * r);
        let haste = tubo(&[vec3(0.0, -r * 0.30, 0.0), vec3(0.0, r * 0.05, 0.0)], |_| r * 0.05, 6, Ponta::Aberta);
        m.somar(torno(&sino, 16, 60.0).com(haste).pintar(Mat::Metal, cor::LATAO).mover(0.0, r * 1.20, -r * 0.14).girar_z(-lado * torto));
    }
    let martelo = tubo(&[vec3(0.0, r * 0.9, 0.0), vec3(0.0, r * 1.30, 0.0)], |_| r * 0.03, 5, Ponta::Aberta).com(capsula(vec3(-r * 0.10, r * 1.32, 0.0), vec3(r * 0.10, r * 1.32, 0.0), r * 0.07, 8));
    m.com(martelo.pintar(Mat::Metal, cor::LATA).mover(0.0, 0.0, -r * 0.14))
}

/// Colher de sobremesa em pé: a concha em cima, virada para +Z, e o cabo até y = 0.
pub fn colher(h: f32) -> Malha {
    const CONCHA: f32 = 1.12;
    let cabo = h - CONCHA;
    superficie(16, 30, |u, v| {
        let y = if v < 0.25 { cabo * v / 0.25 } else { cabo + CONCHA * ((v - 0.25) / 0.75 * FRAC_PI_2).sin() };
        // 0 na ponta da concha, 1 no pescoço.
        let s = ((h - y) / CONCHA).clamp(0.0, 1.0);
        let ovo = (1.0 - (2.0 * s.powf(0.82) - 1.0).powi(2)).max(0.0).sqrt();
        let haste = 0.055 + 0.045 * degrau(cabo * 0.9, 0.0, y);
        let w = smax(ovo * 0.40, haste, 0.07) * (s * 30.0).min(1.0);
        let (t, frente) = ((u * TAU).cos(), -(u * TAU).sin());
        let fundo = 0.17 * ovo.powf(1.3) * (1.0 - t * t);
        vec3(w * t, y, frente * 0.022 - fundo + 0.10 * degrau(0.0, 1.0, s) - 0.05)
    })
    .pintar(Mat::Metal, cor::hex(0xC4C6C0))
    .tingir(|v| Vec3::ONE.lerp(vec3(0.62, 0.52, 0.40), degrau(0.15, 0.6, ruido3(v.p * 2.3, 8)) * 0.6))
}

/// Chave antiga em pé, argola em cima, 1,3 u.
pub fn chave() -> Malha {
    let lobo = |r: f32, k: f32| move |a: f32| r + k * (3.0 * a + FRAC_PI_2).sin();
    let argola = chapa(&contorno(33, lobo(0.26, -0.045)), &[contorno(21, lobo(0.135, -0.035))], 0.08, 0.026).mover(0.0, 1.03, 0.0);
    let haste = tubo(&[vec3(0.0, 0.05, 0.0), vec3(0.0, 0.80, 0.0)], |_| 0.050, 8, Ponta::Redonda);
    let aneis = juntar([(0.78, 0.092), (0.70, 0.075), (0.42, 0.070)].map(|(y, r)| elipsoide(r, 0.032, r, 3).mover(0.0, y, 0.0)));
    let dente = [(0.0, 0.08), (0.28, 0.08), (0.28, 0.17), (0.20, 0.17), (0.20, 0.23), (0.28, 0.23), (0.28, 0.35), (0.10, 0.35), (0.10, 0.30), (0.0, 0.30)].map(|(x, y)| vec2(x, y));
    juntar([argola, haste, aneis, chapa(&dente, &[], 0.06, 0.011)])
        .pintar(Mat::Metal, cor::LATAO)
        .tingir(|v| Vec3::ONE.lerp(vec3(0.45, 0.52, 0.40), degrau(0.10, 0.55, ruido3(v.p * 4.0, 5))))
}

/// Mola em pé, base em y = 0.
pub fn mola(r: f32, h: f32, voltas: f32, g: f32) -> Malha {
    let n = (voltas * 12.0) as usize;
    let p: Vec<Vec3> = (0..=n)
        .map(|k| {
            let t = k as f32 / n as f32;
            let (s, c) = (t * voltas * TAU).sin_cos();
            // As voltas das pontas ficam deitadas, como em mola de caneta.
            vec3(c * r, g + (h - 2.0 * g) * degrau(0.02, 0.98, t), s * r)
        })
        .collect();
    tubo(&p, |_| g, 6, Ponta::Redonda).pintar(Mat::Metal, cor::LATA)
}

/// Lâmpada leitosa em pé na própria rosca, altura `h`.
pub fn lampada(h: f32) -> Malha {
    let mut rosca = vec![vec2(0.0, 0.0), vec2(0.05, 0.0), vec2(0.075, 0.04)];
    rosca.extend((0..9).map(|k| vec2(if k % 2 == 0 { 0.128 } else { 0.110 }, 0.06 + k as f32 * 0.026)));
    let vidro = [(0.115, 0.26), (0.125, 0.30), (0.18, 0.42), (0.275, 0.56), (0.315, 0.70), (0.275, 0.86), (0.15, 0.97), (0.0, 1.0)].map(|(x, y)| vec2(x, y) * h);
    let rosca: Vec<Vec2> = rosca.iter().map(|p| *p * h).collect();
    torno(&rosca, 14, 40.0)
        .pintar(Mat::Metal, cor::LATAO)
        .com(torno(&arredondar(&vidro, h * 0.10, 2, false), 18, 90.0).pintar(Mat::Louca, cor::hex(0xE4E2D2)).tingir(|v| Vec3::splat(0.70 + 0.30 * degrau(0.26, 0.5, v.p.y / h))))
}

/// Carretel em pé com a linha enrolada em gomos, base em y = 0.
pub fn carretel(r: f32, h: f32, linha: Vec3, semente: u64) -> Malha {
    let a = h * 0.17;
    let q = |x: f32, y: f32| vec2(x, y);
    let aba = arredondar(&[q(0.0, 0.0), q(r, 0.0), q(r, a), q(r * 0.62, a * 1.25)], a * 0.42, 2, false);
    let tampo = arredondar(&[q(r * 0.62, h - a * 1.25), q(r, h - a), q(r, h), q(r * 0.19, h), q(r * 0.16, h - a * 0.6)], a * 0.38, 2, false);
    let madeira = cor::variar(cor::MADEIRA_CLARA, &mut Dado::novo(semente), 0.08);
    let mut m = Malha::nova();
    for p in [aba, tampo] {
        // Veio reto nas faces deitadas, como carretel serrado de uma tábua.
        m.somar(torno(&p, 22, 50.0).pintar(Mat::Madeira, madeira).cada(|v| if v.n.y.abs() > 0.6 { v.uv = vec2(v.p.x, v.p.z) + 0.3 }));
    }
    m.somar(disco(r * 0.17, 8).mover(0.0, h - a * 0.6, 0.0).pintar(Mat::Madeira, PRETO));
    let gomos = ((h - 2.0 * a) / 0.032) as usize * 2;
    let fios: Vec<Vec2> = (0..=gomos)
        .map(|k| {
            let t = k as f32 / gomos as f32;
            q(r * (0.76 + 0.05 * (t * PI).sin()) + if k % 2 == 0 { 0.0 } else { 0.012 }, a + (h - 2.0 * a) * t)
        })
        .collect();
    m.com(torno(&fios, 20, 80.0).trocar_uv().pintar(Mat::Barba, linha))
}

/// Dado de aresta `l`, centrado na origem.
pub fn dado(l: f32) -> Malha {
    let mut m = caixa(l, l, l, l * 0.14).pintar(Mat::Louca, MARFIM);
    let faces = [(Vec3::Y, Vec3::Z, 5), (Vec3::Z, Vec3::Y, 3), (Vec3::X, Vec3::Y, 6), (Vec3::NEG_Z, Vec3::Y, 4), (Vec3::NEG_X, Vec3::Y, 1), (Vec3::NEG_Y, Vec3::Z, 2)];
    for (n, cima, quantos) in faces {
        m.somar(pintas(quantos, l * 0.27, l * 0.095).girar(olhar(n, cima)).mover_v(n * (l * 0.5 + 0.003)));
    }
    m
}

/// As pintas de uma face de dado ou de meia pedra de dominó, no plano XY olhando para +Z.
fn pintas(n: usize, d: f32, r: f32) -> Malha {
    let onde: &[(f32, f32)] = match n {
        1 => &[(0.0, 0.0)],
        2 => &[(-1.0, 1.0), (1.0, -1.0)],
        3 => &[(-1.0, 1.0), (0.0, 0.0), (1.0, -1.0)],
        4 => &[(-1.0, 1.0), (1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)],
        5 => &[(-1.0, 1.0), (1.0, 1.0), (0.0, 0.0), (-1.0, -1.0), (1.0, -1.0)],
        _ => &[(-1.0, 1.0), (1.0, 1.0), (-1.0, 0.0), (1.0, 0.0), (-1.0, -1.0), (1.0, -1.0)],
    };
    juntar(onde.iter().map(|&(x, y)| pinta(r, 9).mover(x * d, y * d, 0.0))).pintar(Mat::Barro, PRETO)
}

/// Pedra de dominó deitada, comprida em Z, base em y = 0.
pub fn domino(larg: f32, comp: f32, alt: f32, a: usize, b: usize) -> Malha {
    let face = juntar([pintas(a, larg * 0.25, larg * 0.085).mover(0.0, comp * 0.25, 0.0), pintas(b, larg * 0.25, larg * 0.085).mover(0.0, -comp * 0.25, 0.0), traco(&[vec2(-larg * 0.38, 0.0), vec2(larg * 0.38, 0.0)], larg * 0.05).pintar(Mat::Barro, PRETO)]);
    caixa(larg, alt, comp, alt * 0.24).pintar(Mat::Louca, MARFIM).com(face.girar_x(-90.0).mover(0.0, alt * 0.5 + 0.004, 0.0)).mover(0.0, alt * 0.5, 0.0)
}

/// Botão miúdo no plano XY olhando para +Z, com os furos pintados (o `botao` da Forja tem 1,9 mil triângulos).
pub fn botaozinho(r: f32, furos: usize, c: Vec3) -> Malha {
    let perfil = [(0.0, -0.10), (0.88, -0.10), (1.0, 0.0), (0.95, 0.12), (0.80, 0.14), (0.70, 0.05), (0.0, 0.04)].map(|(x, y)| vec2(x, y) * r);
    let mut m = torno(&perfil, 18, 60.0).girar_x(90.0).pintar(Mat::Louca, c);
    for k in 0..furos {
        let q = Vec2::from_angle(TAU * (k as f32 + 0.5) / furos as f32) * r * 0.28;
        let furo = pinta(r * 0.12, 7).pintar(Mat::Barro, PRETO);
        m.somar(furo.clone().mover(q.x, q.y, r * 0.052)).somar(furo.girar_y(180.0).mover(q.x, q.y, r * -0.112));
    }
    m
}

/// Alfinete de segurança fechado, no plano XY, comprido em X e centrado.
pub fn alfinete(comp: f32) -> Malha {
    let (x, r) = (comp * 0.5, comp * 0.075);
    let mut p = vec![vec3(x * 0.86, -r, 0.0), vec3(0.0, -r * 1.15, 0.0)];
    p.extend((0..=13).map(|k| {
        let a = (-90.0 - 41.5 * k as f32).to_radians();
        vec3(-x + r + a.cos() * r, a.sin() * r, comp * 0.004 * k as f32)
    }));
    p.extend([vec3(0.0, r * 1.5, comp * 0.03), vec3(x * 0.86, r * 1.2, 0.0)]);
    let touca = arredondar(&[vec2(-0.09, -0.11), vec2(0.07, -0.13), vec2(0.10, 0.0), vec2(0.07, 0.15), vec2(-0.09, 0.13)].map(|p| p * comp), comp * 0.05, 3, true);
    tubo(&p, |_| comp * 0.022, 6, Ponta::Redonda).com(chapa(&touca, &[], comp * 0.085, comp * 0.030).mover(x * 0.90, 0.0, 0.0)).pintar(Mat::Metal, cor::LATA)
}

/// Pente quebrado no plano XY: a espinha corre em Y a partir de 0 e os dentes apontam para +X.
pub fn pente(comp: f32, dentes: usize, c: Vec3, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let passo = comp / dentes as f32;
    let mut p = vec![vec2(-0.13, 0.0)];
    for k in 0..dentes {
        let y = passo * (k as f32 + 0.25);
        let l = if d.chance(0.22) { d.entre(0.03, 0.14) } else { 0.40 + d.mm(0.012) };
        p.extend([vec2(0.0, y), vec2(l, y + passo * 0.08), vec2(l, y + passo * 0.52), vec2(0.0, y + passo * 0.6)]);
    }
    // A ponta partida.
    p.extend([vec2(0.0, comp + 0.03), vec2(-0.05, comp - 0.03), vec2(-0.09, comp + 0.07), vec2(-0.13, comp + 0.02)]);
    chapa(&p, &[], 0.075, 0.011).pintar(Mat::Louca, c)
}

/// Tampinha de garrafa com a boca para baixo, base em y = 0; `c` é a tinta de fora e `forro` a cor de dentro.
pub fn tampinha(r: f32, c: Vec3, forro: Vec3) -> Malha {
    // (raio, altura, quanto os dentes abrem), do meio até a beira.
    const PERFIL: [(f32, f32, f32); 5] = [(0.0, 1.0, 0.0), (0.84, 1.0, 0.0), (0.96, 0.82, 0.012), (1.0, 0.40, 0.040), (1.03, 0.0, 0.060)];
    let casca = superficie(42, 4, |u, v| {
        let (raio, alto, dente) = PERFIL[(v * 4.0).round() as usize];
        // 21 dentes, como as de verdade.
        let raio = r * (raio + dente * (u * 21.0 * TAU).cos());
        let (s, co) = (u * TAU).sin_cos();
        vec3(co * raio, r * 0.42 * alto, s * raio)
    })
    .normais(50.0);
    let dentro = casca.clone().virar().escalar(0.97, 0.96, 0.97).pintar(Mat::Metal, forro);
    casca.pintar(Mat::Metal, c).com(dentro)
}

/// Rolha em pé, base em y = 0, com os riscos escuros da cortiça.
pub fn rolha(r: f32, h: f32, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let mut m = cilindro(r, h, r * 0.12, 16).refinar(r).triplanar().pintar(Mat::Pedra, cor::hex(0xC79C66));
    for k in 0..18 {
        let (n, y) = (Vec2::from_angle(TAU * (k as f32 * 0.382 + d.mm(0.05))), h * d.entre(0.14, 0.86));
        let risco = pinta(r * d.entre(0.07, 0.16), 6).escalar(1.0, 0.38, 1.0).girar_z(d.mm(20.0)).pintar(Mat::Barro, cor::hex(0x5E3F28));
        m.somar(risco.girar(olhar(vec3(n.x, 0.0, n.y), Vec3::Y)).mover(n.x * r * 1.004, y, n.y * r * 1.004));
    }
    m.afinar(Vec3::Y, |t| 1.0 - 0.07 * t).tremer(r * 0.05, 1.8 / r, semente as u32)
}

/// Dedal de boca para cima, base em y = 0, com as covinhas batidas e a boca virada.
pub fn dedal(r: f32, h: f32, c: Vec3) -> Malha {
    let raio = move |y: f32| r * (0.80 + 0.20 * (y / h));
    let perfil = [(0.0, 0.0), (0.55, 0.006), (0.88, 0.03), (1.0, 0.12), (1.0, 0.40), (1.0, 0.68), (1.04, 0.705), (1.0, 0.74), (1.0, 0.90), (1.07, 0.935), (1.07, 0.985), (0.98, 1.0), (0.93, 0.96), (0.90, 0.60)];
    let mut m = torno(&perfil.map(|(k, y)| vec2(raio(y * h) * k, y * h)), 26, 50.0).pintar(Mat::Metal, c);
    // Covinha pintada: sombra na beira de cima, luz na de baixo, como dedo na massa.
    let covinha = pinta(r * 0.062, 7).pintar(Mat::Metal, c).tingir(|v| Vec3::splat(if v.p.y > 0.0 { 0.42 } else { 1.10 }));
    for lin in 0..5 {
        let y = h * (0.15 + 0.115 * lin as f32);
        for k in 0..15 {
            let a = (k as f32 + 0.5 * (lin % 2) as f32) / 15.0 * TAU;
            let n = vec3(a.sin(), -0.10, a.cos()).normalize();
            m.somar(covinha.clone().girar(olhar(n, Vec3::Y)).mover(a.sin() * raio(y), y, a.cos() * raio(y)));
        }
    }
    m
}

/// Meia de lã vista de lado, pendurada pelo cano em y = 0, pé para +X. As cores são cano, listra e ponta.
pub fn meia(alt: f32, cores: [Vec3; 3], listras: usize, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let (r, pe) = (alt * 0.20, alt * 0.62);
    // Cano, calcanhar e pé, com um anel dobrado em cada troca de cor.
    let eixo = curva(&[Vec3::ZERO, vec3(d.mm(0.03), -alt * 0.42, 0.0), vec3(0.0, -alt * 0.78, 0.0), vec3(r * 0.9, -alt * 0.98, 0.0), vec3(pe, -alt * 1.02 + d.mm(0.04) * alt, 0.0)], 200);
    let total = comprimento(&eixo);
    let punho = 0.13;
    let faixas = listras * 2 + 1;
    let mut cortes = vec![0.0, punho];
    cortes.extend((1..=faixas).map(|k| punho + (0.80 - punho) * k as f32 / faixas as f32));
    cortes.push(1.0);
    let em = |t: f32| eixo[((t * 199.0) as usize).min(198)].lerp(eixo[((t * 199.0) as usize).min(198) + 1], (t * 199.0).fract());
    let raio = |t: f32| r * (1.0 + 0.16 * degrau(punho, 0.0, t) + 0.14 * (1.0 - ((t - 0.62) / 0.12).powi(2)).max(0.0)) * (1.0 - degrau(0.88, 1.02, t) * 0.45);
    let mut m = Malha::nova();
    for (k, w) in cortes.windows(2).enumerate() {
        let n = (((w[1] - w[0]) * total / (r * 0.75)).ceil() as usize).max(2);
        let trecho: Vec<Vec3> = (0..=n).map(|i| em(w[0] + (w[1] - w[0]) * i as f32 / n as f32)).collect();
        let c = if k == 0 || k == cortes.len() - 2 { cores[2] } else { cores[(k - 1) % 2] };
        m.somar(tubo(&trecho, |t| raio(w[0] + (w[1] - w[0]) * t), 10, Ponta::Aberta).pintar(Mat::Trico, c));
    }
    let bico = em(1.0);
    m.somar(elipsoide(raio(1.0) * 0.9, raio(1.0), raio(1.0), 3).mover_v(bico).pintar(Mat::Trico, cores[2]));
    // O pano murcho achata, e o escuro de dentro aparece na boca.
    let boca = disco(raio(0.0) * 0.98, 10).mover(0.0, -0.015, 0.0).pintar(Mat::Trico, cores[2] * 0.35);
    m.com(boca).escalar(1.0, 1.0, 0.55).tremer(r * 0.12, 1.2 / r, semente as u32)
}
