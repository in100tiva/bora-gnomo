//! Primeira abertura: o céu e o chão são dois panos que a agulha vai unindo, e a vila riscada a giz vira
//! recorte de feltro por onde ela passa. Tudo aqui é pano e linha: ainda não há figura nenhuma pronta.
use crate::pecas::*;
use forja::material::Mat;
use std::f32::consts::{FRAC_PI_2, PI};
use tela::*;

const CEU: Cor = cor(0x2E3A62, 1.0);
const CHAO: Cor = cor(0x4C6440, 1.0);
const CREME: u32 = 0xEADFC4;
const LUZ: u32 = 0xF2C558;
/// Distância entre os pontos vermelhos.
const PONTO: f32 = 27.0;

/// Um recorte: `f` vai de 0, só o risco de giz, a 1, o feltro no lugar.
fn recorte(t: &mut Tela, r: Ret, p: Pano, f: f32) {
    if f < 0.99 {
        t.pano(r, &Pano { cor: NADA, mat: None, sombra: 0.0, bisel: 0.0, ..p }.costurado(alfa(GIZ, 0.55 * (1.0 - f)), 1.5, 8.0, 1.8));
    }
    if f > 0.01 {
        t.grupo(f, vec2(0.0, -16.0 * (1.0 - f)), |t| t.pano(r, &p));
    }
}
fn de(c: u32, forma: Forma, raio: f32) -> Pano {
    feltro(cor(c, 1.0)).com(forma, raio)
}
/// Com a borda pespontada, para as peças grandes. Feltro claro leva linha de cor.
fn pesponto(p: Pano, u: f32) -> Pano {
    p.costurado(if p.cor[1] > 0.8 { LATAO } else { LINHA }, 8.0 * u.max(0.7), 9.0, 1.9)
}
/// Linhas curtas cruzadas no mesmo ponto: duas fazem uma estrela, três uma flor.
fn cruz(t: &mut Tela, p: Vec2, raio: f32, n: u32, c: Cor) {
    for k in 0..n {
        let a = PI * (0.25 + k as f32 / n as f32);
        let d = vec2(a.cos(), a.sin()) * raio;
        t.cordao(p - d, p, p + d, raio * 0.46, c);
    }
}

fn pinheiro(t: &mut Tela, p: Vec2, u: f32, f: f32, c: u32) {
    recorte(t, ret(p.x - 11.0 * u, p.y - 44.0 * u, 22.0 * u, 52.0 * u), de(0x6B4A2E, Forma::Ponta(16.0 * u), 3.0), f);
    for (larg, y, alto) in [(156.0, 34.0, 122.0), (122.0, 100.0, 110.0), (86.0, 164.0, 98.0)] {
        recorte(t, ret(p.x - larg * 0.5 * u, p.y - (y + alto) * u, larg * u, alto * u), pesponto(de(c, Forma::Ponta(0.0), 7.0 * u), u), f);
    }
}

/// A bota onde metade deles mora: uma meia em pé, com sola, cano dobrado, porta e janela acesa.
fn bota(t: &mut Tela, p: Vec2, u: f32, f: f32) {
    let r = |x: f32, y: f32, w: f32, h: f32| ret(p.x + x * u, p.y - (y + h) * u, w * u, h * u);
    recorte(t, r(48.0, 226.0, 26.0, 46.0), de(0x9A5B3C, Forma::Caixa, 4.0 * u), f);
    let corpo = Ret::em_volta(vec2(p.x, p.y - 128.0 * u), 232.0 * u, 208.0 * u);
    recorte(t, corpo, Pano { giro: FRAC_PI_2, ..pesponto(de(0x8A5230, Forma::Meia(104.0 * u, 92.0 * u), 16.0 * u), u) }, f);
    recorte(t, r(-108.0, -2.0, 216.0, 18.0), de(0x33241B, Forma::Caixa, 8.0 * u), f);
    recorte(t, r(-22.0, 216.0, 136.0, 38.0), pesponto(de(0xC98F2B, Forma::Caixa, 12.0 * u), u), f);
    recorte(t, r(30.0, 14.0, 48.0, 76.0), de(0x5E3850, Forma::Caixa, 20.0 * u), f);
    recorte(t, r(24.0, 126.0, 52.0, 52.0), de(LUZ, Forma::Redondo, 0.0), f);
    let linha = |t: &mut Tela, a: (f32, f32), b: (f32, f32), c: Cor| {
        let q = |a: (f32, f32)| p + vec2(a.0, -a.1) * u;
        t.cordao(q(a), q(((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5)), q(b), 4.0 * u, alfa(c, f));
    };
    linha(t, (50.0, 130.0), (50.0, 174.0), cor(0x6B4A2E, 1.0));
    linha(t, (28.0, 152.0), (72.0, 152.0), cor(0x6B4A2E, 1.0));
    for y in [112.0, 140.0, 168.0] {
        linha(t, (-14.0, y - 9.0), (12.0, y + 9.0), LINHA);
        linha(t, (-14.0, y + 9.0), (12.0, y - 9.0), LINHA);
    }
}

fn cogumelo(t: &mut Tela, p: Vec2, u: f32, f: f32) {
    let r = |x: f32, y: f32, w: f32, h: f32| ret(p.x + x * u, p.y - (y + h) * u, w * u, h * u);
    recorte(t, r(-56.0, -2.0, 112.0, 132.0), pesponto(de(CREME, Forma::Ponta(84.0 * u), 14.0 * u), u), f);
    recorte(t, r(-20.0, 0.0, 44.0, 74.0), de(0x6B4A2E, Forma::Caixa, 20.0 * u), f);
    recorte(t, r(-128.0, 108.0, 256.0, 140.0), pesponto(de(0xC2472C, Forma::Morro, 14.0 * u), u), f);
    for (x, y, d) in [(-78.0, 128.0, 38.0), (-22.0, 178.0, 46.0), (48.0, 134.0, 40.0), (8.0, 122.0, 22.0)] {
        recorte(t, r(x, y, d, d), de(CREME, Forma::Redondo, 0.0), f);
    }
}

/// Gorro por cima dos olhos, nariz de fora e barba.
fn gnomo(t: &mut Tela, p: Vec2, u: f32, f: f32, [gorro, roupa, barba]: [u32; 3]) {
    let r = |x: f32, y: f32, w: f32, h: f32| ret(p.x + x * u, p.y - (y + h) * u, w * u, h * u);
    recorte(t, r(-34.0, -2.0, 68.0, 70.0), de(roupa, Forma::Ponta(38.0 * u), 10.0 * u), f);
    recorte(t, r(-26.0, 28.0, 52.0, 46.0), Pano { giro: PI, ..de(barba, Forma::Morro, 5.0 * u) }, f);
    recorte(t, r(-36.0, 68.0, 72.0, 92.0), pesponto(de(gorro, Forma::Ponta(0.0), 7.0 * u), u), f);
    recorte(t, r(-11.0, 58.0, 22.0, 22.0), de(0xDE9A74, Forma::Redondo, 0.0), f);
}

fn fogueira(t: &mut Tela, p: Vec2, u: f32, f: f32) {
    t.halo(p - vec2(0.0, 40.0 * u), 190.0 * u, cor(0xF7A24A, 0.30 * f));
    let r = |x: f32, y: f32, w: f32, h: f32| ret(p.x + x * u, p.y - (y + h) * u, w * u, h * u);
    recorte(t, r(-32.0, 10.0, 64.0, 92.0), de(0xE0662C, Forma::Ponta(0.0), 15.0 * u), f);
    recorte(t, r(-17.0, 12.0, 34.0, 52.0), de(LUZ, Forma::Ponta(0.0), 9.0 * u), f);
    for giro in [0.24, -0.24] {
        recorte(t, r(-50.0, -1.0, 100.0, 20.0), Pano { giro, ..de(0x6B4A2E, Forma::Caixa, 8.0 * u) }, f);
    }
}

/// Lua de touca, dormindo.
fn lua(t: &mut Tela, p: Vec2, u: f32, f: f32) {
    recorte(t, Ret::em_volta(p, 150.0 * u, 150.0 * u), pesponto(de(0xF0DDA6, Forma::Redondo, 0.0), u), f);
    let tinta = alfa(TINTA2, f);
    for x in [-34.0, 10.0] {
        let q = p + vec2(x, 8.0) * u;
        t.cordao(q, q + vec2(12.0, 14.0) * u, q + vec2(24.0, 0.0) * u, 4.0 * u, tinta);
    }
    let q = p + vec2(-10.0, 36.0) * u;
    t.cordao(q, q + vec2(8.0, 7.0) * u, q + vec2(16.0, 0.0) * u, 3.6 * u, tinta);
    const GIRO: f32 = 0.42;
    let em = |x: f32, y: f32, w: f32, h: f32| Ret::em_volta(p + vec2(x * GIRO.cos() - y * GIRO.sin(), x * GIRO.sin() + y * GIRO.cos()) * u, w * u, h * u);
    recorte(t, em(0.0, -108.0, 130.0, 104.0), Pano { giro: GIRO, ..pesponto(de(0x9C3F54, Forma::Ponta(0.0), 9.0 * u), u) }, f);
    recorte(t, em(0.0, -56.0, 146.0, 28.0), Pano { giro: GIRO, ..de(CREME, Forma::Caixa, 13.0 * u) }, f);
    recorte(t, em(0.0, -160.0, 30.0, 30.0), de(CREME, Forma::Redondo, 0.0), f);
}

pub fn costurando(t: &mut Tela, f: f32, texto: &str) {
    let (w, h) = (t.w, t.h);
    let u = (h / 1080.0).min(w / 1920.0);
    let (meio, chao) = (w * 0.5, h * 0.62);
    // A agulha anda macio mesmo que o progresso venha aos saltos.
    let f = t.mola(id("costura"), f.clamp(0.0, 1.0), 2.5);
    let x = w * (0.03 + f);

    // Por baixo dos panos, a mesa. A fresta fecha junto com a costura. A semente deixa um nó só da madeira
    // à vista: dois na mesma altura parecem olhos.
    t.pano(ret(-20.0, -20.0, w + 40.0, h + 40.0), &Pano { ladrilho: 900.0, semente: -2.485, bisel: 0.0, sombra: 0.0, raio: 0.0, ..Pano::novo(cor(0x8A6242, 1.0), Some(Mat::Madeira)) });
    let panos = ret(-0.06 * w, chao - h, w * 1.12, 2.0 * h);
    let (ini, metade) = (x - meio, panos.w * 0.5);
    let abre = 170.0 * u * ((metade - ini) / metade).min(1.0);
    let fresta = |q: f32| {
        let f = ((q - x) / (metade - ini)).clamp(0.0, 1.0);
        abre * f * f * (1.6 - 0.6 * f)
    };
    let pano = |c| Pano { ladrilho: 300.0, bisel: 6.0, sombra: 0.0, ..feltro(c).com(Forma::Fresta(ini, abre), 0.0) };
    t.pano(panos, &Pano { sombra: 46.0, ..pano(CHAO) });
    t.recortado(ret(-60.0, -60.0, w + 120.0, chao + 60.0), |t| t.pano(panos, &pano(CEU)));

    // Estrelas e flores em ponto cruz.
    for (a, b, s) in [(0.05, 0.09, 1.0), (0.13, 0.25, 0.7), (0.20, 0.08, 0.8), (0.33, 0.17, 1.1), (0.41, 0.06, 0.7), (0.47, 0.28, 0.8), (0.54, 0.12, 0.9), (0.73, 0.08, 0.8), (0.80, 0.22, 0.7), (0.87, 0.07, 1.0), (0.95, 0.20, 0.8)] {
        let q = vec2(w * a, h * b - fresta(w * a));
        cruz(t, q, 15.0 * s * u, 2, if x > q.x { cor(0xFFF3C4, 1.0) } else { alfa(GIZ, 0.35) });
    }
    for (a, b, c) in [(0.035, 0.76, 0xE27A4A), (0.10, 0.93, 0xF6E3A8), (0.185, 0.74, 0xF6E3A8), (0.215, 0.87, 0xD98BA6), (0.315, 0.95, 0xE27A4A), (0.66, 0.95, 0xF6E3A8), (0.70, 0.75, 0xD98BA6), (0.80, 0.90, 0xE27A4A), (0.855, 0.75, 0xF6E3A8), (0.965, 0.88, 0xD98BA6)] {
        let q = vec2(w * a, h * b + fresta(w * a));
        let ja = x > q.x;
        t.cordao(q, q + vec2(3.0, 20.0) * u, q + vec2(-2.0, 38.0) * u, 4.0 * u, if ja { cor(0x8FB06A, 1.0) } else { alfa(GIZ, 0.25) });
        cruz(t, q, 13.0 * u, 3, if ja { cor(c, 1.0) } else { alfa(GIZ, 0.35) });
    }

    let feito = |t: &mut Tela, k: u32, onde: f32| t.mola(ident("recorte", k), f32::from(u8::from(x > onde)), 13.0);
    let onde = w * 0.655;
    let q = feito(t, 100, onde);
    lua(t, vec2(onde, h * 0.245 - fresta(onde)), u, q);
    // Botões de camisa pregados no chão, como pedras.
    for (k, (a, b, raio, c)) in [(0.115, 0.79, 30.0, 0xC98F2B), (0.148, 0.835, 20.0, 0xC2472C), (0.765, 0.80, 24.0, 0x5C7FA3), (0.905, 0.84, 34.0, 0xD9CDB0), (0.935, 0.785, 19.0, 0x9C5C7E)].into_iter().enumerate() {
        let p = vec2(w * a, h * b + fresta(w * a));
        let f = feito(t, 200 + k as u32, p.x);
        recorte(t, Ret::em_volta(p, raio * 2.0 * u, raio * 2.0 * u), Pano { sombra: 0.0, ..de(c, Forma::Redondo, 0.0) }, f);
        t.grupo(f, vec2(0.0, -16.0 * (1.0 - f)), |t| camisa(t, p, raio * u, cor(c, 1.0)));
    }

    type Desenho<'a> = &'a dyn Fn(&mut Tela, Vec2, f32);
    let vila: [(f32, Desenho); 10] = [
        (0.050, &|t, p, f| pinheiro(t, p, 1.35 * u, f, 0x35604A)),
        (0.122, &|t, p, f| pinheiro(t, p, 0.95 * u, f, 0x4F7F57)),
        (0.240, &|t, p, f| bota(t, p, 1.25 * u, f)),
        (0.365, &|t, p, f| gnomo(t, p, 1.15 * u, f, [0xC2472C, 0x46658A, 0xF1EADB])),
        (0.450, &|t, p, f| fogueira(t, p, 1.1 * u, f)),
        (0.530, &|t, p, f| gnomo(t, p, 1.0 * u, f, [0xD9A536, 0x5E3850, 0xC9C4B8])),
        (0.588, &|t, p, f| gnomo(t, p, 0.8 * u, f, [0x5C7FA3, 0x8A5230, 0xB87A4A])),
        (0.745, &|t, p, f| cogumelo(t, p, 1.25 * u, f)),
        (0.885, &|t, p, f| pinheiro(t, p, 1.0 * u, f, 0x4F7F57)),
        (0.955, &|t, p, f| pinheiro(t, p, 1.45 * u, f, 0x35604A)),
    ];
    for (k, (onde, desenha)) in vila.into_iter().enumerate() {
        let q = feito(t, k as u32, w * onde);
        desenha(t, vec2(w * onde, chao - fresta(w * onde)), q);
    }

    // Pontos já dados, cada um um pouco diferente do outro, como sai da mão.
    let n = (x / PONTO) as i32;
    for k in -1..n {
        let s = (k as f32 * 2.399).sin();
        let c = vec2((k as f32 + 0.5) * PONTO, chao + s * 1.5);
        let d = vec2(7.0 + s, -17.0 - 1.5 * s);
        t.cordao(c - d, c + vec2(3.0, 0.0), c + d, 5.0, VERMELHA);
    }
    // Penumbra nas beiras da mesa; a luz fica onde se trabalha.
    for r in [ret(-300.0, -300.0, w + 600.0, 250.0), ret(-300.0, h + 60.0, w + 600.0, 250.0), ret(-300.0, -100.0, 250.0, h + 200.0), ret(w + 50.0, -100.0, 250.0, h + 200.0)] {
        t.sombra(r, 60.0, 230.0, cor(0x0A0E1A, 0.75));
    }
    t.halo(vec2(x + 30.0, chao - 30.0), 300.0 * u, cor(0xFFE0A0, 0.16));

    // A linha frouxa vai do último ponto até o furo da agulha, que entra e sai do pano.
    let vai = (t.t * 3.4).sin();
    let ultimo = vec2((n as f32 - 0.5) * PONTO + 7.0, chao - 17.0);
    let furo = vec2(x + 34.0 + vai * 7.0, chao - 74.0 - vai * 6.0);
    let giro: f32 = 0.60 + vai * 0.05;
    let eixo = vec2(giro.cos(), giro.sin());
    t.pano(Ret::em_volta(furo + eixo * 92.0, 220.0, 14.0), &Pano { ladrilho: 260.0, trama: 0.35, relevo: 0.2, bisel: 5.0, sombra: 14.0, giro, ..Pano::novo(cor(0xD9DBD6, 1.0), Some(Mat::Metal)).com(Forma::Agulha, 0.0) });
    t.cordao(ultimo, vec2(ultimo.x + 4.0, chao - 130.0), furo + eixo * 4.0, 5.0, VERMELHA);

    let l = cabe(t, Letra { bordado: 0.10, ..titulo(56.0, GIZ).meio() }, texto, w - 200.0);
    t.texto(vec2(meio, h * 0.83), &l, texto);
}
