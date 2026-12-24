//! O que vai preso no couro: pesponto, ilhós, cadarço, gola dobrada, alça e remendos.
use super::couro::*;
use crate::comum::*;
use forja::prelude::*;

const LINHA_CLARA: Vec3 = cor::hex(0xE3CF9E);
const CADARCO: Vec3 = cor::hex(0xD9BE86);
/// Alturas das fileiras de ilhós. As duas de cima ninguém amarrou.
const FILEIRAS: [f32; 5] = [2.46, 2.70, 2.95, 3.22, 3.48];

/// Ponto do cano visto do eixo: `g` em graus (0 = bico, 90 = porta, 180 = calcanhar) e altura.
pub fn no_cano(w: &Parede, g: f32, y: f32) -> (Vec3, Vec3) {
    let d = vec3(g.to_radians().cos(), 0.0, g.to_radians().sin());
    w.tocar(vec3(eixo(y), y, 0.0) + d * 6.0, -d)
}
/// Ponto do peito do pé visto de cima.
pub fn no_peito(w: &Parede, x: f32, z: f32) -> (Vec3, Vec3) {
    w.tocar(vec3(x, 6.0, z), -Vec3::Y)
}
fn acima((p, n): (Vec3, Vec3), h: f32) -> Vec3 {
    p + n * h
}

// ---------- pesponto ----------

pub fn pespontos(w: &Parede, sola: &[Vec2]) -> Malha {
    let linha = |t: &Trilho, s: u64| pesponto(t, 0.235, 0.030, LINHA_CLARA, s);
    juntar([linha(&bico(w, 0.09), 1), linha(&bico(w, 0.23), 2), linha(&lateral(w, 1.0), 3), linha(&lateral(w, -1.0), 4), linha(&contraforte(w), 5), linha(&ilhargas(w), 6), da_vira(sola)])
}

/// Acompanha a emenda do bico, de um lado ao outro por cima do pé.
fn bico(w: &Parede, recuo: f32) -> Trilho {
    let em = |a: f32, x: f32| {
        let d = vec3(0.0, a.cos(), a.sin());
        w.tocar(vec3(x, 1.0, 0.05) + d * 4.0, -d)
    };
    (0..=44)
        .map(|k| (k as f32 / 22.0 - 1.0) * 1.72)
        .map(|a| {
            let x = (0..3).fold(1.6, |x, _| emenda_bico(em(a, x).0.z) + recuo);
            em(a, x)
        })
        .filter(|t| t.0.y > vira(t.0.x) + 0.08)
        .collect()
}
fn lateral(w: &Parede, lado: f32) -> Trilho {
    (0..=20)
        .map(|k| 2.04 - 0.07 * k as f32)
        .filter(|y| *y > vira(emenda_lateral(*y)) + 0.06)
        .map(|y| w.tocar(vec3(emenda_lateral(y) - 0.08, y, lado * 4.0), vec3(0.0, 0.0, -lado)))
        .collect()
}
/// Da porta, pela traseira, até o outro lado do pé.
fn contraforte(w: &Parede) -> Trilho {
    let m = CONTRAFORTE - 0.09;
    let altura = |x: f32| 0.55 + m.y * (1.0 - ((x + 3.25) / m.x).powi(2)).max(0.0).sqrt();
    (0..=40)
        .map(|k| 128.0 + 4.0 * k as f32)
        .map(|g| no_cano(w, g, (0..4).fold(1.6, |y, _| altura(no_cano(w, g, y).0.x).max(0.9))))
        .filter(|t| t.0.y > vira(t.0.x) + 0.12)
        .collect()
}
/// Contorna em U a tira dos ilhoses, olhando o dorso do pé de frente (na diagonal).
fn ilhargas(w: &Parede) -> Trilho {
    let fora = vec3(1.0, 1.0, 0.0).normalize();
    let em = |s: f32, z: f32| w.tocar(vec3(-s, s, 0.0) * std::f32::consts::FRAC_1_SQRT_2 + Vec3::Z * z + fora * 6.0, -fora);
    let desce = |lado: f32| (0..=11).map(move |k| 2.86 - 0.14 * k as f32).map(move |s| (s, lado * (abertura(2.0 + 0.55 * s) + 0.28)));
    let u = (1..12).map(|k| PI * k as f32 / 12.0).map(|a| (GARGANTA + 0.10 - a.sin() * 0.38, a.cos() * 0.47));
    let volta: Vec<(f32, f32)> = desce(-1.0).collect();
    desce(1.0).chain(u).chain(volta.into_iter().rev()).map(|(s, z)| em(s, z)).collect()
}
fn da_vira(sola: &[Vec2]) -> Malha {
    let meio = afastar(sola, -0.085);
    let t: Trilho = (0..=meio.len()).map(|k| meio[k % meio.len()]).map(|c| (vec3(c.x, vira(c.x) + 0.028, c.y), Vec3::Y)).collect();
    pesponto(&t, 0.27, 0.036, cor::LINHA, 8)
}

// ---------- cadarço ----------

fn ilhos(w: &Parede, fileira: usize, lado: f32) -> (Vec3, Vec3) {
    let y = FILEIRAS[fileira];
    w.tocar(vec3(5.0, y, lado * (abertura(y) + 0.17)), -Vec3::X)
}

pub fn ilhoses(w: &Parede) -> Malha {
    juntar((0..FILEIRAS.len()).flat_map(|k| [(k, 1.0), (k, -1.0)]).map(|(k, s)| {
        let (p, n) = ilhos(w, k, s);
        let aro = rosca(0.078, 0.028, 11, 5).pintar(Mat::Metal, cor::LATAO);
        let furo = disco(0.07, 8).mover(0.0, 0.006, 0.0).pintar(Mat::Couro, cor::hex(0x2A1B14));
        aro.com(furo).apontar_y(n).mover_v(p + n * 0.012)
    }))
}

fn fio(p: &[Vec3], n: usize) -> Malha {
    tubo(&curva(p, n), |_| 0.058, 6, Ponta::Redonda)
}

/// Cadarço grosso cruzado até a quarta fileira e amarrado num laço frouxo e enorme.
pub fn cadarco(w: &Parede) -> Malha {
    let ponte = |a: (Vec3, Vec3), b: (Vec3, Vec3), h: f32| {
        let n = (a.1 + b.1).normalize();
        fio(&[acima(a, -0.05), acima(a, 0.05), (a.0 + b.0) * 0.5 + n * h, acima(b, 0.05), acima(b, -0.05)], 10)
    };
    let mut m = ponte(ilhos(w, 0, -1.0), ilhos(w, 0, 1.0), 0.09);
    for k in 0..3 {
        for (s, h) in [(1.0, 0.10), (-1.0, 0.18)] {
            m.somar(ponte(ilhos(w, k, s), ilhos(w, k + 1, -s), h));
        }
    }
    let em = |g: f32, y: f32, h: f32| acima(no_cano(w, g, y), h);
    let no = em(0.0, 3.26, 0.20);
    for s in [1.0, -1.0] {
        let i = ilhos(w, 3, s);
        m.somar(fio(&[acima(i, -0.05), acima(i, 0.07), no], 6));
    }
    m.somar(elipsoide(0.12, 0.11, 0.13, 5).mover_v(no));
    // Alças caídas para os lados, deitadas no couro.
    let alca = |l: &[(f32, f32, f32)]| {
        let p: Vec<Vec3> = std::iter::once(no).chain(l.iter().map(|&(g, y, h)| em(g, y, h))).chain([no]).collect();
        fio(&p, 26)
    };
    m.somar(alca(&[(14.0, 3.40, 0.22), (33.0, 3.30, 0.20), (50.0, 2.98, 0.12), (55.0, 2.66, 0.085), (43.0, 2.52, 0.085), (25.0, 2.80, 0.12)]));
    m.somar(alca(&[(-16.0, 3.42, 0.24), (-39.0, 3.24, 0.20), (-58.0, 2.86, 0.11), (-57.0, 2.55, 0.085), (-40.0, 2.48, 0.085), (-20.0, 2.80, 0.13)]));
    // Pontas soltas: uma desce até a cama do bico, a outra escorrega para trás.
    let mut ponta = |l: Vec<Vec3>| {
        let (a, b) = (l[l.len() - 2], l[l.len() - 1]);
        m.somar(fio(&l, 18));
        capsula(b, b + (b - a).normalize() * 0.24, 0.064, 7).pintar(Mat::Metal, cor::LATAO)
    };
    let no_pe = |x: f32, z: f32, h: f32| acima(no_peito(w, x, z), h);
    let a = ponta(vec![no, em(9.0, 3.0, 0.17), em(15.0, 2.66, 0.12), no_pe(0.36, 0.50, 0.10), no_pe(0.46, 0.76, 0.07), no_pe(0.44, 0.94, 0.07)]);
    let b = ponta(vec![no, em(-9.0, 2.98, 0.19), em(-13.0, 2.62, 0.13), no_pe(0.40, -0.52, 0.09), no_pe(0.50, -0.80, 0.07), no_pe(0.42, -0.98, 0.07)]);
    m.pintar(Mat::Corda, CADARCO).com(a).com(b)
}

// ---------- gola, alça e remendos ----------

/// Gola de lã dobrada para fora, aberta na frente, com barra caída e pesponto.
pub fn gola(w: &Parede) -> Malha {
    const ABRE: f32 = 24.0;
    let barra = |g: f32| 3.60 + 0.05 * (g * 0.05).sin() + 0.05 * ruido3(vec3(g * 0.04, 0.0, 0.0), 6) - 0.10 * degrau(60.0, 0.0, (g - 215.0).abs());
    let perfil = [(0.02, 3.94), (0.03, 4.04), (0.11, 4.09), (0.185, 4.02), (0.20, 3.88)];
    let em = |u: f32, v: f32| {
        let g = ABRE + (360.0 - 2.0 * ABRE) * u;
        // As duas pontas da frente viram para fora, como colarinho.
        let ponta = 0.12 * degrau(0.06, 0.0, u.min(1.0 - u));
        let f = v * 9.0;
        let (h, y) = if f <= 4.0 {
            let i = (f as usize).min(3);
            let (a, b) = (perfil[i], perfil[i + 1]);
            (mistura(a.0, b.0, f - i as f32), mistura(a.1, b.1, f - i as f32))
        } else {
            let q = barra(g);
            let l = [(0.20, 3.88), (0.175, 3.75), (0.17, mistura(3.75, q, 0.6)), (0.185, q + 0.03), (0.13, q - 0.015), (0.01, q + 0.04)];
            let i = ((f - 4.0) as usize).min(4);
            (mistura(l[i].0, l[i + 1].0, f - 4.0 - i as f32), mistura(l[i].1, l[i + 1].1, f - 4.0 - i as f32))
        };
        let (p, n) = no_cano(w, g, y.min(3.98));
        let fora = vec3(n.x, 0.0, n.z).normalize();
        vec3(p.x, y, p.z) + fora * (h + ponta * degrau(0.1, 0.2, h))
    };
    let pano = superficie(60, 9, em).normais(65.0).pintar(Mat::Feltro, cor::hex(0xCDB081)).triplanar();
    let t: Trilho = (0..=70).map(|k| k as f32 / 70.0).map(|u| (em(u, 0.70), (em(u, 0.70) - vec3(eixo(3.7), 3.7, 0.0)).normalize())).collect();
    pano.com(pesponto(&t, 0.27, 0.032, cor::hex(0x9C4A2C), 9))
}

/// Alça de puxar a bota, de cadarço chato. Devolve também onde se amarra o varal.
pub fn alca(w: &Parede) -> (Malha, Vec3) {
    let p: Vec<Vec3> = [(3.02, 0.02), (3.10, 0.16), (3.32, 0.33), (3.58, 0.40), (3.78, 0.34), (3.84, 0.22), (3.70, 0.215)].iter().map(|&(y, h)| acima(no_cano(w, 180.0, y), h)).collect();
    let tira = fita(&curva(&p, 16), Vec3::Z * 0.17, 0.028).pintar(Mat::Linho, cor::FELTRO_MOSTARDA);
    (tira, p[3])
}

pub fn remendos(w: &Parede) -> Malha {
    let r = |larg: f32, alt: f32, mat: Mat, c: Vec3, linha: Vec3, semente: u64| Remendo { larg, alt, mat, cor: c, linha, semente };
    let fora = |g: f32| vec3(g.to_radians().cos(), 0.0, g.to_radians().sin());
    let no_cano = |g: f32, y: f32| (vec3(eixo(y), y, 0.0) + fora(g) * 6.0, -fora(g));
    let jeans = r(0.76, 0.72, Mat::Jeans, cor::JEANS, cor::hex(0xD98B3A), 11).em(w, vec3(-0.70, 1.46, 5.0), -Vec3::Z, vec3(0.18, 1.0, 0.0));
    let bico = r(0.62, 0.52, Mat::Couro, cor::hex(0xB9824E), cor::LINHA, 12).em(w, vec3(5.0, 3.6, -0.9), vec3(-1.0, -0.95, 0.10), Vec3::Y);
    let (o, d) = no_cano(-104.0, 2.75);
    let claro = r(0.98, 0.84, Mat::Couro, cor::hex(0xBE9058), cor::LINHA, 13).em(w, o, d, vec3(-0.12, 1.0, 0.0));
    let (o, d) = no_cano(212.0, 1.55);
    let calcanhar = r(0.62, 0.58, Mat::Jeans, cor::hex(0x34506F), cor::hex(0xD9A441), 14).em(w, o, d, vec3(0.2, 1.0, 0.1));
    juntar([jeans, bico, claro, calcanhar])
}
