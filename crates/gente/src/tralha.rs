//! Miudezas que os gnomos carregam: achados do tamanho de um polegar. `l` é a maior medida, em u.
use crate::bancada::*;
use forja::prelude::*;

/// Clipe de papel deitado, de frente para +Z. Faz as vezes de fivela.
pub fn clipe(l: f32) -> Malha {
    let p = [(0.24, 0.09), (-0.28, 0.09), (-0.36, -0.02), (-0.28, -0.13), (0.36, -0.13), (0.49, 0.05), (0.36, 0.23), (-0.40, 0.23), (-0.52, 0.0), (-0.40, -0.23), (0.28, -0.23)];
    let p = p.map(|(x, y)| vec3(x, y, 0.0) * l);
    tubo(&curva(&p, 26), |_| l * 0.045, 3, Ponta::Aberta).pintar(Mat::Metal, cor::LATA)
}

/// Alfinete de segurança fechado, de frente para +Z.
pub fn alfinete(l: f32) -> Malha {
    let p = [(-0.44, 0.10), (0.0, 0.13), (0.36, 0.10), (0.48, 0.0), (0.36, -0.10), (0.0, -0.12), (-0.42, -0.08)];
    let fio = tubo(&curva(&p.map(|(x, y)| vec3(x, y, 0.0) * l), 14), |_| l * 0.035, 4, Ponta::Aberta);
    fio.com(elipsoide(0.09, 0.17, 0.07, 2).escalar_t(l).mover(-0.44 * l, 0.01 * l, 0.0)).pintar(Mat::Metal, cor::hex(0xD5D3C8))
}

/// Chave velha: argola em cima, dentes embaixo, de frente para +Z.
pub fn chave(l: f32) -> Malha {
    let pau = |a: Vec2, b: Vec2, r: f32| tubo(&[a.extend(0.0) * l, b.extend(0.0) * l], |_| r * l, 4, Ponta::Plana);
    let argola = rosca(0.16 * l, 0.05 * l, 10, 4).girar_x(90.0).mover(0.0, 0.32 * l, 0.0);
    let dentes = [-0.44, -0.30].map(|y| pau(vec2(0.0, y), vec2(0.17, y), 0.045));
    argola.com(pau(vec2(0.0, 0.18), vec2(0.0, -0.5), 0.05)).com(juntar(dentes)).pintar(Mat::Metal, cor::LATAO)
}

/// Bolota de carvalho pendurada pelo cabinho, que fica na origem.
pub fn bolota(l: f32) -> Malha {
    let noz = torno(&[vec2(0.02, -1.0), vec2(0.13, -0.92), vec2(0.27, -0.68), vec2(0.29, -0.42)], 8, 80.0).pintar(Mat::Louca, cor::hex(0xB07A3C));
    let capuz = torno(&[vec2(0.24, -0.50), vec2(0.35, -0.42), vec2(0.30, -0.22), vec2(0.06, -0.12), vec2(0.05, 0.02)], 8, 60.0).pintar(Mat::Casca, cor::hex(0x7A5636));
    noz.com(capuz).escalar_t(l)
}

/// Pena espetada na origem, subindo em +Y e caindo para trás (-Z). O lado chato olha para +X.
pub fn pena(l: f32, c: Vec3) -> Malha {
    let caminho = [vec3(0.0, -0.10, 0.0), vec3(0.0, 0.30, 0.03), vec3(0.0, 0.70, -0.04), vec3(0.0, 0.95, -0.22)].map(|p| p * l);
    let larga = |t: f32| 0.004 + 0.21 * l * degrau(0.10, 0.36, t) * (1.0 - degrau(0.62, 1.0, t)).powf(0.7);
    let barbas = fita(&curva(&caminho, 30), |_, _| Vec3::X, |t| (larga(t), 0.030 * l), 6, 10);
    let mut k = 0;
    let barbas = barbas.pintar(Mat::Papel, c).cada(|v| {
        // Pontas escuras, como pena de perdiz.
        let t = (k % 11) as f32 / 10.0;
        v.cor *= if t > 0.72 { 0.42 } else { 1.0 };
        k += 1;
    });
    barbas.com(tubo(&curva(&caminho, 8), |t| l * 0.022 * (1.0 - 0.7 * t), 4, Ponta::Aberta).pintar(Mat::Papel, cor::hex(0xEDE3CC)))
}

/// Margarida de oito pétalas, de frente para +Z.
pub fn margarida(r: f32) -> Malha {
    let petalas = superficie(24, 2, |u, v| {
        let (s, c) = (-u * TAU).sin_cos();
        let v = mistura(0.12, 1.0, v);
        // Dois vértices na ponta de cada pétala e um no fundo do vão.
        let raio = r * v * mistura(1.0, 0.52 + 0.55 * (4.0 * u * TAU + PI / 6.0).cos().abs(), v);
        vec3(c * raio, s * raio, r * (0.10 + 0.26 * v * v))
    });
    petalas.pintar(Mat::Papel, cor::hex(0xF3EDDC)).com(elipsoide(r * 0.30, r * 0.30, r * 0.20, 2).mover(0.0, 0.0, r * 0.16).pintar(Mat::Barba, cor::hex(0xE0A02C)))
}

/// Botão de frente para +Z, preso com um xis de linha. Com 9 lados são 120 triângulos (o da Forja tem 1500).
pub fn botaozinho(r: f32, lados: usize, c: Vec3, linha: Vec3) -> Malha {
    let perfil = [vec2(r * 0.8, -r * 0.25), vec2(r, 0.0), vec2(r * 0.94, r * 0.26), vec2(r * 0.70, r * 0.30), vec2(r * 0.58, r * 0.16), vec2(0.0, r * 0.18)];
    let corpo = torno(&perfil, lados, 40.0).girar_x(90.0).pintar(Mat::Louca, c);
    let k = r * 0.34;
    let xis = [1.0, -1.0].map(|x| pontinho(vec3(-k * x, -k, r * 0.22), vec3(k * x, k, r * 0.22), Vec3::Z, r * 0.14));
    corpo.com(juntar(xis).cor(linha))
}

/// Gravata-borboleta de frente para +Z.
pub fn gravata(l: f32, c: Vec3) -> Malha {
    let asa = |s: f32| fita(&[vec3(0.0, 0.0, 0.0), vec3(s * 0.25, 0.01, 0.03), vec3(s * 0.5, -0.01, 0.0)].map(|p| p * l), |_, _| Vec3::Z, |t| (l * (0.16 + 0.40 * t.powf(0.8)) * if t > 0.99 { 0.5 } else { 1.0 }, l * (0.16 - 0.06 * t) * if t > 0.99 { 0.1 } else { 1.0 }), 6, 5);
    asa(1.0).com(asa(-1.0)).com(elipsoide(0.09, 0.12, 0.11, 2).escalar_t(l)).pintar(Mat::Feltro, c)
}

/// Lápis curto apontado para +Y, centrado.
pub fn lapis(l: f32) -> Malha {
    let r = 0.075 * l;
    let corpo = torno(&[vec2(r, -0.36 * l), vec2(r, 0.26 * l)], 6, 20.0).pintar(Mat::MadeiraPintada, cor::AMARELO_LAPIS);
    let ponta = torno(&[vec2(r, 0.26 * l), vec2(r * 0.2, 0.46 * l), vec2(0.0, 0.5 * l)], 6, 20.0).pintar(Mat::Madeira, cor::MADEIRA_CLARA);
    let borracha = torno(&[vec2(0.0, -0.5 * l), vec2(r * 0.9, -0.48 * l), vec2(r * 1.05, -0.36 * l)], 6, 40.0).pintar(Mat::Barro, cor::BORRACHA_ROSA);
    corpo.com(ponta).com(borracha)
}

/// Travesseiro de linho com quatro orelhas, de frente para +Z.
pub fn travesseiro(larg: f32, alt: f32, c: Vec3, semente: u32) -> Malha {
    let g = alt * 0.24;
    let mut b = Barro::novo();
    b.amassar(g * 0.22, 1.3 / alt, semente);
    b.elipsoide(Vec3::ZERO, vec3(larg * 0.52, alt * 0.54, g * 1.15));
    b.caixa(Vec3::ZERO, vec3(larg * 0.46, alt * 0.44, g * 0.55), g * 0.5).fundir(g);
    for (x, y) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        b.toco(vec3(x * larg * 0.36, y * alt * 0.32, 0.0), vec3(x * larg * 0.52, y * alt * 0.54, 0.0), g * 0.5, g * 0.22).fundir(g * 0.6);
    }
    lapidar(&b, alt * 0.09, 260).pintar(Mat::Feltro, c)
}

/// Trouxa de pano amarrada em cima, com a boca na origem e o peso pendurado para baixo.
pub fn trouxa(l: f32, c: Vec3, semente: u32) -> Malha {
    let mut b = Barro::novo();
    b.amassar(l * 0.035, 3.2 / l, semente);
    b.elipsoide(vec3(0.0, -0.46, 0.0) * l, vec3(0.43, 0.38, 0.40) * l);
    b.toco(vec3(0.0, -0.22, 0.0) * l, vec3(0.0, 0.0, 0.0), 0.20 * l, 0.10 * l).fundir(0.16 * l);
    for (x, z) in [(1.0, 0.25), (-1.0, -0.2)] {
        rolico(&mut b, &[(vec3(0.0, 0.03, 0.0) * l, 0.085 * l), (vec3(x * 0.17, 0.17, z * 0.2) * l, 0.095 * l), (vec3(x * 0.33, 0.12, z * 0.3) * l, 0.05 * l)], 0.05 * l);
    }
    lapidar(&b, 0.065 * l, 420).pintar(Mat::Feltro, c)
}
