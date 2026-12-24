//! Trono do ancião: dominó sobre rolhas, dados de braço e uma pedra de dama de degrau, à sombra de
//! um guarda-sol de coquetel.
use crate::oficina::*;
use forja::prelude::*;

/// Altura do tampo do assento.
const ASSENTO: f32 = 0.42;

const OSSO: Vec3 = cor::hex(0xEFE5CC);
const TINTA: Vec3 = cor::hex(0x33292A);

/// Lugares das pintas de 1 a 6, em frações da meia face.
fn pintas(n: usize) -> &'static [(f32, f32)] {
    const M: f32 = 0.56;
    match n {
        1 => &[(0.0, 0.0)],
        2 => &[(-M, M), (M, -M)],
        3 => &[(-M, M), (0.0, 0.0), (M, -M)],
        4 => &[(-M, M), (M, M), (-M, -M), (M, -M)],
        5 => &[(-M, M), (M, M), (0.0, 0.0), (-M, -M), (M, -M)],
        _ => &[(-M, M), (M, M), (-M, 0.0), (M, 0.0), (-M, -M), (M, -M)],
    }
}

/// Face pintada no plano XY olhando para +Z, para uma casa quadrada de meio lado `h`.
fn face(n: usize, h: f32) -> Malha {
    juntar(pintas(n).iter().map(|&(x, y)| pinta(h * 0.21, 10).girar_x(90.0).mover(x * h, y * h, 0.0))).pintar(Mat::Louca, TINTA)
}

/// Dominó de osso com costas de ébano, comprido em Y, cara para +Z.
fn domino(comp: f32, larg: f32, esp: f32, a: usize, b: usize) -> Malha {
    let (x, y) = (larg * 0.5, comp * 0.5);
    let borda = arredondar(&[vec2(-x, -y), vec2(x, -y), vec2(x, y), vec2(-x, y)], 0.055, 2, true);
    let z = esp * 0.5;
    let osso = chapa(&borda, &[], esp * 0.66, 0.026).mover(0.0, 0.0, esp * 0.17).pintar(Mat::Louca, OSSO).tingir(|v| Vec3::splat(0.90 + 0.12 * ruido3(v.p * 3.0, 4)));
    let costas = chapa(&borda, &[], esp * 0.40, 0.026).mover(0.0, 0.0, -esp * 0.30).pintar(Mat::Louca, TINTA);
    let risco = caixa(larg * 0.84, 0.030, 0.02, 0.006).mover(0.0, 0.0, z).pintar(Mat::Louca, TINTA);
    let pino = prego(0.045).girar_x(90.0).mover(0.0, 0.0, z + 0.008).cor(cor::LATAO * 1.7);
    juntar([osso, costas, risco, pino, face(a, x * 0.86).mover(0.0, y * 0.5, z + 0.008), face(b, x * 0.86).mover(0.0, -y * 0.5, z + 0.008)])
}

/// Dado de lado `l` centrado na origem, com as três faces que se veem: +Y, +Z e +X.
fn dado(l: f32, cima: usize, frente: usize, fora: usize) -> Malha {
    let em = |n: usize| face(n, l * 0.44).mover(0.0, 0.0, l * 0.5 + 0.006);
    juntar([caixa(l, l, l, l * 0.14).pintar(Mat::Louca, OSSO * 1.04), em(cima).girar_x(-90.0), em(frente), em(fora).girar_y(90.0)])
}

/// Almofada de tricô listrada, fofa no meio e com borla nos cantos.
fn almofada(larg: f32, fundo: f32, alt: f32) -> Malha {
    let quadra = |p: Vec3| {
        let r = p.x.hypot(p.z).max(1e-5);
        let k = r / (p.x.powi(4) + p.z.powi(4)).powf(0.25).max(1e-5);
        // Os cantos afinam e as beiradas entram um tico, como em almofada cheia.
        let beira = k * (1.0 - 0.10 * (1.0 - (k - 1.0) / 0.19) * r);
        vec3(p.x * beira * larg * 0.5, p.y * alt * 0.5, p.z * beira * fundo * 0.5)
    };
    let corpo = esfera(1.0, 7).escala_uv(0.42, 0.42).deformar(quadra).pintar(Mat::Trico, cor::FELTRO_MOSTARDA * 1.15).cada(|v| if (v.p.x / larg * 5.0 + 0.5).rem_euclid(2.0) < 1.0 { v.cor = cor::FELTRO_VERMELHO });
    let borla = |sx: f32, sz: f32| {
        let no = elipsoide(0.030, 0.026, 0.030, 2);
        let franja = torno(&[vec2(0.036, -0.12), vec2(0.018, 0.0)], 7, 80.0).com(pinta(0.036, 7).girar_x(180.0).mover(0.0, -0.12, 0.0));
        no.com(franja).girar_z(sx * 58.0).girar_y(-sx * sz * 40.0).mover(sx * larg * 0.485, 0.0, sz * fundo * 0.485).pintar(Mat::Trico, cor::LINHA)
    };
    juntar([corpo, borla(1.0, 1.0), borla(-1.0, 1.0), borla(1.0, -1.0), borla(-1.0, -1.0)])
}

/// Manta de tricô jogada por cima do encosto, no referencial do dominó: barra curta na frente e o
/// resto caído nas costas, com franja.
fn manta() -> Malha {
    const LISTRAS: usize = 7;
    let n = LISTRAS * 2;
    let p = curva(&[(0.42, 0.075), (0.52, 0.077), (0.552, 0.040), (0.552, -0.040), (0.52, -0.077), (0.20, -0.077), (-0.27, -0.077)].map(|(y, z)| vec3(0.0, y, z)), n + 1);
    let em = |t: f32| {
        let k = ((t * n as f32) as usize).min(n - 1);
        p[k].lerp(p[k + 1], t * n as f32 - k as f32)
    };
    let pano = |u: f32, v: f32| {
        let d = (em((v + 0.01).min(1.0)) - em((v - 0.01).max(0.0))).normalize();
        // As beiradas entram no osso; no meio a lã faz volume e, para baixo, umas pregas.
        let alto = 0.040 * boleado(u, 0.10) * boleado(v, 0.03) - 0.008 + 0.012 * v * (u * 17.0).sin();
        em(v) + vec3((u - 0.5) * (0.50 + 0.05 * v) - 0.05 * v, -d.z * alto, d.y * alto)
    };
    let cores = [cor::FELTRO_AZUL, cor::LINHA, cor::FELTRO_LARANJA];
    let la = juntar((0..LISTRAS).map(|k| superficie(10, 2, |u, v| pano(u, (k as f32 + v) / LISTRAS as f32)).pintar(Mat::Trico, cores[k % 3] * 1.15)));
    let mut d = Dado::novo(5);
    let franja = juntar((0..13).map(|k| {
        let a = pano(0.05 + 0.075 * k as f32, 0.97) + Vec3::NEG_Z * 0.010;
        tubo(&[a, a + vec3(d.mm(0.030), -d.entre(0.09, 0.14), -0.004)], |t| 0.013 - 0.005 * t, 4, Ponta::Aberta)
    }));
    la.com(franja.pintar(Mat::Corda, cor::LINHA))
}

/// Guarda-sol de papel. A origem é o bico; o palito desce em −Y por `cabo` u.
fn guarda_sol(cabo: f32) -> Malha {
    const R: f32 = 0.84;
    let gomo = |a: f32| 1.0 - (4.0 * a).cos().abs();
    let forma = move |u: f32, v: f32| {
        // Entre as varetas o papel entra e cai um pouco.
        let a = -TAU * u;
        let r = R * v * (1.0 - 0.06 * gomo(a) * v);
        vec3(a.cos() * r, -0.10 * v - 0.23 * v * v - 0.035 * gomo(a) * v, a.sin() * r)
    };
    let (rosa, creme) = (cor::hex(0xC8486A), cor::hex(0xF6DFAE));
    let papel = superficie(48, 6, forma).pintar(Mat::Papel, rosa).cada(|v| {
        let q = v.p.x.hypot(v.p.z) / R;
        v.cor = if q > 0.90 { creme } else { rosa * (0.80 + 0.30 * q) };
    });
    let alvo = Arvore::nova(&papel);
    let flores = juntar((0..8).map(|k| {
        let (a, q, r) = ((k as f32 + 0.5) * 45.0, if k % 2 == 0 { 0.52 } else { 0.40 }, if k % 2 == 0 { 0.105 } else { 0.080 });
        flor(r, if k % 2 == 0 { cor::hex(0xFFF3E2) } else { cor::hex(0xF7C9C0) }).girar_y(k as f32 * 31.0).mat(Mat::Papel).mover(q, 0.6, 0.0).girar_y(a).grudar_em(&alvo, Vec3::NEG_Y, 2.0, 0.010)
    }));
    let madeira = cor::hex(0xE6C592);
    let vareta = |k: usize| tubo(&[vec3(0.05, -0.17, 0.0), vec3(R * 0.55, -0.155, 0.0), vec3(R * 0.985, -0.335, 0.0)], |_| 0.014, 4, Ponta::Aberta).girar_y(k as f32 * 45.0);
    let palito = tubo(&[Vec3::Y * -cabo, Vec3::Y * 0.02, Vec3::Y * 0.17], |t| if t > 0.9 { 0.006 } else { 0.036 }, 8, Ponta::Aberta);
    let gola = cilindro(0.075, 0.15, 0.01, 10).mover(0.0, -0.27, 0.0).pintar(Mat::Papel, creme);
    juntar([papel.dois_lados(), flores, juntar((0..8).map(vareta)).com(palito).pintar(Mat::Madeira, madeira), gola])
}

/// Bengala de galho com o punho em gancho, encostada na quina do dado da esquerda.
fn bengala() -> Malha {
    let p = [vec3(-1.14, -0.03, 0.34), vec3(-0.95, 0.36, 0.26), vec3(-0.775, 0.735, 0.19), vec3(-0.64, 1.05, 0.13), vec3(-0.62, 1.23, 0.11), vec3(-0.72, 1.33, 0.12), vec3(-0.84, 1.27, 0.15), vec3(-0.86, 1.15, 0.17)];
    let pau = ramo(&p, 0.050, 0.046, 6).cada(|v| if v.mat == Mat::Casca { (v.mat, v.cor) = (Mat::Madeira, cor::hex(0x9A6236)) });
    let dir = (p[3] - p[2]).normalize();
    pau.com(enrolado(0.056, 4, 0.015, 9, cor::FELTRO_VERMELHO).apontar_y(dir).mover_v(p[2].lerp(p[3], 0.5)))
}

pub fn banquinho() -> Modelo {
    let pe = |x: f32, s: u64| rolha(0.235, 0.32, s).girar_y(x * 70.0).mover(x, -0.045, -0.02);
    let assento = domino(1.46, 0.74, 0.16, 4, 5).girar_z(90.0).girar_x(-90.0).mover(0.0, ASSENTO - 0.08, 0.0);
    let encosto = domino(1.10, 0.72, 0.15, 5, 3).com(manta()).mover(0.0, 0.55, 0.0).girar_x(-9.0).girar_z(1.5).mover(0.0, ASSENTO - 0.015, -0.265);
    let braco = |s: f32, m: Malha| m.girar_y(s * 7.0).mover(s * 0.565, ASSENTO + 0.145, 0.13);
    let bracos = braco(1.0, dado(0.30, 5, 2, 4)).com(braco(-1.0, dado(0.30, 6, 3, 2).girar_y(-90.0).com(face(3, 0.132).mover(0.0, 0.0, 0.156))));
    // Pedra de dama: disco com frisos, meio enterrado.
    let dama = torno(&[(0.0, 0.0), (0.33, 0.0), (0.345, 0.03), (0.345, 0.10), (0.325, 0.13), (0.27, 0.13), (0.25, 0.11), (0.22, 0.11), (0.20, 0.13), (0.13, 0.13), (0.11, 0.11), (0.0, 0.11)].map(|(x, y)| vec2(x, y)), 24, 45.0).pintar(Mat::MadeiraPintada, cor::hex(0xB23A2C)).girar_y(20.0).girar_z(2.0).mover(0.05, -0.015, 0.76);
    let sombra = guarda_sol(2.02).girar_x(11.0).girar_z(7.0).mover(0.33, 1.98, -0.42);
    let chao = cilindro(1.0, 0.04, 0.01, 18).mover(0.0, -0.03, 0.0);
    let verde = musgo_em(&chao, 8, 0.19, 12, |p, _| p.x.hypot(p.z) > 0.72 && p.z < 0.45);
    let mato = juntar([
        capim(8, 0.48, 3).mover(0.70, 0.0, -0.46),
        capim(7, 0.40, 5).mover(-0.64, 0.0, -0.42),
        seixo(vec3(0.30, 0.18, 0.24), 4).mover(0.52, 0.03, -0.72),
        seixo(vec3(0.22, 0.14, 0.18), 6).mover(0.20, 0.03, -0.78),
        seixo(vec3(0.18, 0.11, 0.15), 8).mover(0.60, 0.02, 0.52),
        cogu(0.115, cor::hex(0xD9702B), 0, [8.0, 0.0, -10.0], vec3(-0.78, 0.17, -0.20)),
        cogu(0.080, cor::hex(0xD9702B) * 1.1, 0, [12.0, 90.0, 6.0], vec3(-0.86, 0.11, -0.05)),
    ]);
    let m = juntar([pe(-0.47, 3), pe(0.47, 5), assento, encosto, bracos, almofada(0.74, 0.56, 0.17).girar_y(-3.0).mover(0.0, ASSENTO + 0.055, 0.09), dama, sombra, bengala(), verde, mato]);
    Modelo::novo("banquinho", m).ponto("senta1", vec3(0.0, ASSENTO + 0.10, 0.06), 0.0).ocupa(0.0, -0.05, 0.80).ocupa(0.05, 0.76, 0.32).acabar(0.8, 0.45)
}
