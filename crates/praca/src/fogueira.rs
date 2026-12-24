//! Fogueira da clareira. Roda de pedra de 2,9 u, tripé de 2,7 u e um dedal de sopa numa corrente.
//! Materiais: pedra, casca, latão, corda e carvão.
//! História: a colher esquecida na sopa, a meia secando ao lado do jantar e a pedra que o calor rachou.
use crate::achados::*;
use crate::oficina::*;
use forja::prelude::*;

/// Onde os três galhos se cruzam.
const NO: Vec3 = vec3(0.02, 2.40, 0.0);
/// Para que lado cada galho pisa, em graus. O vão da frente fica entre dois deles.
const PES: [f32; 3] = [62.0, 181.0, 299.0];
/// Fundo e boca do dedal.
const FUNDO: f32 = 1.17;
const BOCA: f32 = 1.68;

pub fn fogueira() -> Modelo {
    let pedras = pedras();
    // Três ou quatro tufos cheios, longe do calor, e não uma bolinha em cada pedra.
    let musgo = musgo_em(&pedras, 18, 0.11, 5, |p, n| {
        let fora = vec2(p.x, p.z);
        fora.length() > 1.22 && vec2(n.x, n.z).dot(fora) > -0.2 && ruido3(p * 1.3, 4) > 0.30
    });
    let malha = juntar([pedras, musgo, cinzas(), brasas(), lenha(), tripe(), caldeirao()]);
    let mut m = Modelo::novo("fogueira", malha)
        .ponto("fumaca", vec3(0.0, 0.75, 0.0), 0.0)
        .ponto("panela", vec3(0.0, BOCA + 0.15, 0.0), 0.0)
        .luz(vec3(0.0, 0.9, 0.0), cor::hex(0xFF8A3A), 11.0, 4.5, 1.0)
        .ocupa(0.0, 0.0, 1.62);
    for (k, nome) in ["roda1", "roda2", "roda3", "roda4", "roda5"].into_iter().enumerate() {
        // A frente fica livre, para a câmera ver o fogo.
        let a = 36.0 + 72.0 * k as f32;
        let (s, c) = a.to_radians().sin_cos();
        m = m.ponto(nome, vec3(s, 0.0, c) * 2.4, (a + 180.0) % 360.0);
    }
    m.acabar(0.25, 0.9)
}

pub fn fogueira_acesa() -> Modelo {
    let mut m = fogueira();
    m.malha.somar(chama(&CHAMAS[0]));
    m
}

/// Preto de fumaça: quanto mais a face olha para o fogo, mais escura.
fn fuligem(v: &Vert) -> Vec3 {
    let r = vec2(v.p.x, v.p.z);
    let para_dentro = degrau(0.45, -0.25, vec2(v.n.x, v.n.z).dot(r.normalize_or_zero()));
    let k = para_dentro * degrau(1.42, 1.12, r.length() + 0.10 * ruido3(v.p * 4.0, 9));
    Vec3::ONE.lerp(vec3(0.20, 0.18, 0.17), k * 0.95)
}

fn pedras() -> Malha {
    let mut d = Dado::novo(31);
    let mut m = Malha::nova();
    let na_roda = |p: Malha, a: f32, r: f32| p.girar_y(a.to_degrees()).mover(a.sin() * r, 0.0, a.cos() * r);
    for (setor, pe) in PES.iter().enumerate() {
        // Quatro pedras entre um galho e outro; a perna do tripé desce pela fresta.
        let fresta = 0.10;
        let vao = ((PES[(setor + 1) % 3] - pe).rem_euclid(360.0)).to_radians() - 2.0 * fresta;
        let larg: Vec<f32> = (0..4).map(|_| d.entre(0.72, 1.35)).collect();
        let soma: f32 = larg.iter().sum();
        let mut a = pe.to_radians() + fresta;
        for (k, l) in larg.iter().enumerate() {
            let semente = (setor * 4 + k) as u64;
            let passo = vao * l / soma;
            let r = 1.16 + d.mm(0.05);
            let tam = vec3(passo * r * 1.10, d.entre(0.38, 0.68), d.entre(0.48, 0.62));
            let (meio, tomba) = (a + passo * 0.5, d.mm(9.0));
            if semente == 9 {
                // A pedra que o calor rachou: duas metades que se afastam em cima.
                let metade = vec3(tam.x * 0.52, 0.62, tam.z);
                m.somar(na_roda(calhau(metade, 120).girar_z(8.0), meio - passo * 0.25, r));
                m.somar(na_roda(calhau(metade * vec3(1.0, 0.9, 1.0), 121).girar_z(-9.0), meio + passo * 0.25, r));
            } else {
                m.somar(na_roda(calhau(tam, 100 + semente).girar_z(tomba), meio, r));
            }
            // Calço na fresta entre duas pedras.
            m.somar(na_roda(seixo(vec3(d.entre(0.14, 0.26), d.entre(0.10, 0.18), d.entre(0.14, 0.22)), 200 + semente), a, d.entre(1.36, 1.46)));
            a += passo;
        }
    }
    m.tingir(fuligem)
}

/// Altura do monte de cinza a `r` do centro.
fn monte(r: f32) -> f32 {
    0.06 + 0.12 * (-(r / 0.55).powi(2)).exp()
}

fn cinzas() -> Malha {
    let cinza = cor::hex(0x7F7973);
    let carvao = cor::hex(0x35302E);
    let mut m = superficie(40, 11, |u, v| {
        let (s, c) = (u * TAU).sin_cos();
        let p = vec3(c, 0.0, s) * (v * 1.12);
        p + Vec3::Y * (monte(v * 1.12) + 0.035 * ruido3(p * 6.0, 3))
    })
    .pintar(Mat::Pedra, Vec3::ONE)
    .triplanar()
    .cada(|v| {
        let r = vec2(v.p.x, v.p.z).length() + 0.25 * ruido3(v.p * 3.5, 8);
        v.cor = carvao.lerp(cinza, degrau(0.45, 0.80, r)).lerp(carvao, degrau(0.05, 0.40, ruido3(v.p * 6.0, 6)) * 0.7);
    });
    // Migalhas de carvão espalhadas.
    let mut d = Dado::novo(8);
    for _ in 0..36 {
        let a = d.f() * TAU;
        let r = d.entre(0.45, 0.98);
        let t = d.entre(0.016, 0.042);
        m.somar(esfera(t, 1).normais(20.0).escalar(1.5, 0.9, 1.1).girar_z(d.mm(25.0)).girar_y(d.f() * 360.0).mover(a.sin() * r, monte(r) + t * 0.4, a.cos() * r).pintar(Mat::Pedra, carvao * d.entre(0.8, 1.6)));
    }
    m
}

/// Um caroço de brasa: casca de cinza em cima, fogo nos lados e nas rachas.
fn brasa(r: f32, d: &mut Dado) -> Malha {
    let s = d.u();
    esfera(r, 2)
        .deformar(|p| p * vec3(1.15, 0.85, 1.0) + ruido_vec(p * 1.1 / r + 5.0, s) * r * 0.45)
        .girar(Quat::from_rotation_y(d.f() * TAU) * Quat::from_rotation_x(d.mm(0.8)))
        .normais(38.0)
        .pintar(Mat::Barro, Vec3::ONE)
        .cada(|v| {
            let quente = degrau(0.95, 0.0, v.n.y + 0.9 * ruido3(v.p * 1.3 / r, s ^ 2));
            // A casca de cinza não acende; o fogo vai do vermelho fraco ao laranja forte.
            v.cor = cor::hex(0x3A322E).lerp(cor::hex(0xB23206), degrau(0.0, 0.40, quente)).lerp(cor::hex(0xE27E16), degrau(0.45, 1.0, quente));
            v.brilho = 0.40 * degrau(0.05, 0.45, quente) + 0.40 * degrau(0.45, 1.0, quente);
        })
}

fn brasas() -> Malha {
    let mut d = Dado::novo(12);
    juntar((0..48).map(|k| {
        // Montinhos nos vãos entre as achas, mais altos perto do meio.
        let p = d.disco(0.70);
        let r = d.entre(0.045, 0.085) * (1.45 - 0.9 * p.length());
        let alto = if k % 2 == 0 { 0.09 * (1.0 - p.length()) } else { 0.0 };
        brasa(r, &mut d).mover(p.x, monte(p.length()) + r * 0.3 + alto, p.y)
    }))
}

/// Acha de lenha de `a` (ponta serrada, fora do fogo) até `b` (ponta de carvão, comida pelo fogo).
fn acha(a: Vec3, b: Vec3, r: f32, semente: u64) -> Malha {
    let s = semente as u32;
    let (eixo, l) = ((b - a).normalize(), a.distance(b));
    let caminho: Vec<Vec3> = (0..=13).map(|k| k as f32 / 13.0).map(|t| a.lerp(b, t) + ruido_vec(vec3(t * 2.4, semente as f32 * 1.7, 0.0), s) * r * 0.55).collect();
    let raio = |t: f32| r * (1.0 - 0.42 * degrau(0.40, 1.0, t) + 0.16 * ruido3(vec3(t * 8.0, semente as f32, 0.5), s));
    let (casca, carvao, cinza) = (cor::hex(0x7A5E45), cor::hex(0x302B29), cor::hex(0xA39D96));
    let mut m = tubo(&caminho, raio, 11, Ponta::Aberta)
        .deformar(|p| p + ruido_vec(p * 5.0, s ^ 7) * r * 0.16)
        .com(esfera(raio(1.0) * 1.02, 3).mover_v(caminho[13]))
        .pintar(Mat::Casca, casca)
        .cada(|v| {
            let t = (v.p - a).dot(eixo) / l + 0.10 * ruido3(v.p * 6.0, s ^ 3);
            // Cinza branca só na beirada do queimado e no lombo da ponta.
            let beira = degrau(0.30, 0.36, t) * degrau(0.46, 0.38, t) * 0.55;
            let lombo = degrau(0.15, 0.5, ruido3(v.p * 9.0, s ^ 4)) * degrau(0.55, 0.8, t) * v.n.y.max(0.0) * 0.7;
            v.cor = casca.lerp(carvao, degrau(0.26, 0.40, t)).lerp(cinza, beira.max(lombo));
        });
    m.somar(disco(raio(0.0), 11).pintar(Mat::Corte, cor::MADEIRA_CLARA).apontar_y(-eixo).mover_v(caminho[0] - eixo * 0.002));
    m
}

fn lenha() -> Malha {
    // Ângulo, raio de fora, quanto passa do centro, altura da ponta, desvio de lado, grossura.
    let achas = [(18.0f32, 0.92, 0.10, 0.36, 0.07, 0.115), (84.0, 0.98, 0.16, 0.44, -0.06, 0.095), (150.0, 0.90, 0.08, 0.40, 0.09, 0.120), (212.0, 0.97, 0.20, 0.50, -0.05, 0.090), (262.0, 0.88, 0.05, 0.33, 0.10, 0.110), (326.0, 0.99, 0.18, 0.52, 0.02, 0.085)];
    juntar(achas.iter().enumerate().map(|(k, &(g, fora, passa, alto, lado, r))| {
        let (s, c) = g.to_radians().sin_cos();
        let (e, l) = (vec3(s, 0.0, c), vec3(c, 0.0, -s) * lado);
        acha(e * fora + Vec3::Y * (0.08 + r), -e * passa + l + Vec3::Y * alto, r, 40 + k as u64)
    }))
}

fn tripe() -> Malha {
    let mut d = Dado::novo(77);
    let mut m = Malha::nova();
    for (k, (g, sobra)) in PES.into_iter().zip([0.34, 0.27, 0.42]).enumerate() {
        let (s, c) = g.to_radians().sin_cos();
        let (fora, lado) = (vec3(s, 0.0, c), vec3(c, 0.0, -s));
        let (pe, no) = (fora * 1.57 - Vec3::Y * 0.08, NO + lado * 0.058);
        let joelho = pe.lerp(no, 0.42) + lado * d.mm(0.10) + fora * 0.05;
        let ponta = no + (no - joelho).normalize() * sobra;
        let eixo = [pe, joelho, no, ponta];
        m.somar(galho(&eixo, 0.070, 0.045, 3, 60 + k as u64).cor(cor::variar(cor::hex(0x8A6A4A), &mut d, 0.14)));
        // Corte claro na ponta de cima.
        m.somar(disco(0.043, 8).pintar(Mat::Corte, cor::MADEIRA_CLARA).apontar_y(ponta - no).mover_v(ponta + (ponta - no).normalize() * 0.040));
        if k == 2 {
            m.somar(meia_molhada(curva(&eixo, 21)[10], fora));
        }
    }
    // Amarração: um feixe de voltas deitadas, duas cruzadas e as pontas caindo.
    m.somar(enrolado(NO - Vec3::Y * 0.11, NO + Vec3::Y * 0.10, 0.112, 6.0, 0.021));
    for (g, y) in [(38.0, 0.02), (-34.0, -0.03)] {
        m.somar(tubo(&circulo(0.142, 14), |_| 0.021, 5, Ponta::Aberta).pintar(Mat::Corda, cor::LINHO).girar_x(g).girar_y(g * 2.0).mover_v(NO + Vec3::Y * y));
    }
    m.somar(fio(&[NO + vec3(0.09, -0.06, 0.09), NO + vec3(0.17, -0.16, 0.15), NO + vec3(0.16, -0.34, 0.16)], 0.018, 7, 5));
    m.somar(fio(&[NO + vec3(0.09, -0.06, 0.09), NO + vec3(0.12, -0.12, 0.19), NO + vec3(0.09, -0.23, 0.23)], 0.018, 6, 5));
    m
}

/// Meia secando num toco de galho espetado em `p`, do lado de fora do tripé.
fn meia_molhada(p: Vec3, fora: Vec3) -> Malha {
    let ponta = p + fora * 0.20 + Vec3::Y * 0.09;
    let toco = tubo(&[p, ponta], |t| 0.030 - 0.010 * t, 6, Ponta::Redonda).pintar(Mat::Casca, cor::hex(0x8A6A4A));
    let boca = p + fora * 0.145 - Vec3::Y * 0.02;
    toco.com(meia(0.46, [cor::FELTRO_MOSTARDA, cor::LINHA, cor::FELTRO_VERMELHO], 2, 5).girar(olhar(vec3(fora.z, 0.0, -fora.x), Vec3::Y)).mover_v(boca))
}

/// Elo de corrente em pé no plano XY, com `r` de raio e `estica` a mais de cada lado.
fn elo(r: f32, estica: f32, g: f32) -> Malha {
    let volta: Vec<Vec3> = (0..=12)
        .map(|k| {
            let (s, c) = (TAU * k as f32 / 12.0).sin_cos();
            vec3(c * r, s * r + estica * s.signum() * f32::from(s.abs() > 0.01), 0.0)
        })
        .collect();
    tubo(&volta, |_| g, 5, Ponta::Aberta)
}

fn caldeirao() -> Malha {
    let ferro = cor::FERRO * 1.3;
    let mut m = Malha::nova();
    for k in 0..5 {
        m.somar(elo(0.032, 0.026, 0.0135).girar_y(90.0 * (k % 2) as f32 + 12.0).mover(0.02, NO.y - 0.05 - 0.088 * k as f32, 0.0).pintar(Mat::Metal, ferro));
    }
    let orelha = BOCA - 0.05;
    let alca: Vec<Vec3> = (0..=12).map(|k| PI * k as f32 / 12.0).map(|a| vec3(a.cos() * 0.335, orelha + a.sin().max(0.0).powf(0.8) * (2.0 - orelha), 0.0)).collect();
    m.somar(tubo(&alca, |_| 0.018, 6, Ponta::Redonda).pintar(Mat::Metal, ferro));
    for x in [-0.335, 0.335] {
        m.somar(esfera(0.035, 2).mover(x, orelha, 0.0).pintar(Mat::Metal, ferro));
    }
    // O fundo queimado de tanto fogo.
    let queima = |v: &Vert| Vec3::ONE.lerp(vec3(0.24, 0.21, 0.20), degrau(0.24, 0.02, v.p.y + 0.10 * ruido3(v.p * 6.0, 2)));
    m.somar(dedal(0.31, BOCA - FUNDO, cor::hex(0xC9A55A)).tingir(queima).girar_y(20.0).mover(0.0, FUNDO, 0.0));
    m.com(sopa().mover(0.0, BOCA - 0.075, 0.0)).girar_y(-24.0)
}

/// A sopa de cogumelo, com a colher de pau esquecida dentro; superfície em y = 0.
fn sopa() -> Malha {
    let mut m = disco(0.285, 18).tremer(0.012, 7.0, 4).pintar(Mat::Cera, cor::hex(0xCF8F3C)).tingir(|v| Vec3::splat(1.0 - 0.35 * degrau(0.2, 0.29, vec2(v.p.x, v.p.z).length())));
    let fatia = |x: f32, z: f32, g: f32| {
        // Lâmina de cogumelo: chapéu e pé de perfil.
        let p = [arco(vec2(0.0, 0.0), vec2(0.085, 0.075), 0.0, 180.0, 8), vec![vec2(-0.03, -0.015), vec2(-0.035, -0.075), vec2(0.035, -0.075), vec2(0.03, -0.015)]].concat();
        chapa(&p, &[], 0.03, 0.009).girar_x(-82.0).girar_y(g).mover(x, 0.012, z).pintar(Mat::Cogumelo, cor::hex(0xEBD9B4))
    };
    m.somar(fatia(0.10, 0.10, 20.0)).somar(fatia(-0.12, -0.10, 140.0)).somar(fatia(0.08, -0.14, 250.0));
    for (x, z) in [(-0.05, 0.16), (0.19, -0.02), (-0.18, 0.05)] {
        m.somar(cilindro(0.040, 0.03, 0.008, 9).mover(x, -0.005, z).pintar(Mat::Barro, cor::hex(0xD9642A)));
    }
    m.somar(folha(0.13, 0.07, 0.3, 30.0, 4).girar_y(70.0).mover(-0.02, 0.02, -0.02).pintar(Mat::Folha, cor::FOLHA));
    let cabo = [vec3(-0.02, -0.12, -0.06), vec3(0.10, 0.09, 0.28), vec3(0.18, 0.36, 0.48)];
    m.com(tubo(&curva(&cabo, 8), |t| 0.026 + 0.014 * degrau(0.75, 1.0, t), 8, Ponta::Redonda).pintar(Mat::Madeira, cor::MADEIRA_CLARA))
}

// ---------- fogo ----------

/// Língua de fogo: ângulo na roda da base, raio, altura, largura e quanto a ponta serpenteia de lado.
type Lingua = (f32, f32, f32, f32, f32);

/// Uma chama de troca: para onde o vento leva as pontas e as línguas. A primeira é o miolo claro.
struct Chama {
    vento: Vec2,
    linguas: &'static [Lingua],
}

const CHAMAS: [Chama; 6] = [
    // Uma labareda alta à esquerda do dedal.
    Chama { vento: vec2(0.04, 0.02), linguas: &[(0.0, 0.0, 0.92, 0.56, 0.06), (100.0, 0.12, 0.98, 0.50, -0.14), (230.0, 0.13, 0.84, 0.50, 0.12), (285.0, 0.22, 1.30, 0.46, 0.14), (20.0, 0.24, 0.66, 0.48, 0.12), (75.0, 0.25, 0.80, 0.42, -0.10), (165.0, 0.24, 0.74, 0.48, 0.14)] },
    // Dois chifres abraçando a panela.
    Chama { vento: vec2(-0.04, 0.05), linguas: &[(0.0, 0.0, 0.80, 0.58, -0.08), (70.0, 0.22, 1.27, 0.46, 0.16), (245.0, 0.23, 1.12, 0.46, -0.16), (0.0, 0.22, 0.72, 0.52, -0.14), (130.0, 0.24, 0.60, 0.46, -0.12), (190.0, 0.22, 0.88, 0.50, 0.12), (310.0, 0.25, 0.56, 0.44, 0.12)] },
    // Rajada para a direita.
    Chama { vento: vec2(0.28, 0.02), linguas: &[(0.0, 0.0, 0.90, 0.56, 0.10), (40.0, 0.14, 1.04, 0.50, 0.14), (95.0, 0.22, 0.88, 0.46, 0.16), (165.0, 0.20, 1.18, 0.48, -0.12), (250.0, 0.24, 0.62, 0.46, 0.10), (330.0, 0.22, 0.78, 0.50, 0.14)] },
    // Baixa e larga, tomando fôlego.
    Chama { vento: vec2(-0.02, -0.04), linguas: &[(0.0, 0.0, 0.70, 0.62, 0.08), (15.0, 0.22, 0.76, 0.50, 0.18), (70.0, 0.25, 0.58, 0.44, -0.18), (125.0, 0.22, 0.84, 0.48, 0.16), (185.0, 0.25, 0.60, 0.46, -0.16), (245.0, 0.23, 0.90, 0.48, 0.16), (305.0, 0.25, 0.64, 0.46, -0.18)] },
    // Coluna que sai pela frente e se torce.
    Chama { vento: vec2(0.02, 0.10), linguas: &[(0.0, 0.0, 0.86, 0.56, -0.12), (25.0, 0.22, 1.30, 0.50, -0.20), (190.0, 0.14, 0.94, 0.50, 0.18), (110.0, 0.24, 0.66, 0.46, 0.18), (255.0, 0.24, 0.54, 0.46, -0.12), (320.0, 0.24, 0.92, 0.46, 0.20)] },
    // Rajada para a esquerda, com a ponta rasgada.
    Chama { vento: vec2(-0.28, 0.03), linguas: &[(0.0, 0.0, 0.84, 0.56, -0.12), (330.0, 0.16, 1.06, 0.48, -0.16), (265.0, 0.20, 1.24, 0.46, -0.12), (50.0, 0.22, 0.78, 0.48, -0.14), (120.0, 0.24, 0.60, 0.46, -0.16), (200.0, 0.23, 0.92, 0.48, 0.10), (300.0, 0.27, 0.52, 0.42, 0.14)] },
];

/// Seis chamas de troca, para revezar 12 vezes por segundo como em stop-motion. Já nascem no lugar:
/// mesma origem da fogueira, todas com a mesma roda de base sobre as brasas.
pub fn chamas() -> Vec<Malha> {
    CHAMAS.iter().map(chama).collect()
}

fn chama(c: &Chama) -> Malha {
    juntar(c.linguas.iter().enumerate().map(|(k, l)| lingua(c.vento, *l, k == 0))).mover(0.0, 0.14, 0.0)
}

/// Folha grossa de celofane: nasce larga, embarriga e termina numa ponta comprida que serpenteia.
fn lingua(vento: Vec2, (g, raio, alt, larg, vira): Lingua, miolo: bool) -> Malha {
    let (s, c) = g.to_radians().sin_cos();
    let (fora, lado) = (vec2(s, c), vec2(c, -s));
    // Quem passa da altura da panela abre para não atravessar o fundo dela.
    let abre = 0.30 * degrau(0.95, 1.2, alt);
    superficie(8, 8, |u, t| {
        let (s, c) = (u * TAU).sin_cos();
        let w = larg * 0.5 * (0.80 + 1.0 * t) * (1.0 - t).powf(1.1);
        let centro = fora * (raio + 0.10 * (t * PI).sin() * raio.min(0.2) * 5.0 + abre * degrau(0.45, 0.9, t)) + vento * t * t + lado * vira * (t * 4.4).sin() * t.sqrt();
        let p = centro + lado * w * c - fora * w * 0.5 * s;
        vec3(p.x, alt * t, p.y)
    })
    .pintar(Mat::Barro, Vec3::ONE)
    .cada({
        let mut k = 0;
        move |v| {
            // Nove vértices por anel; o do meio de cada face é o mais quente.
            let (u, t) = ((k % 9) as f32 / 8.0, (k / 9) as f32 / 8.0);
            k += 1;
            let beira = (u * TAU).cos().abs();
            let frio = (beira * 0.40 + t * 1.0 - if miolo { 0.32 } else { 0.0 }).clamp(0.0, 1.0);
            v.cor = cor::hex(0xEBC25C).lerp(cor::hex(0xE27E16), degrau(0.0, 0.50, frio)).lerp(cor::hex(0xC84A08), degrau(0.45, 1.0, frio));
            // Laranja com brilho cheio estoura no mapa de tons e vira rosa: a ponta esfria e apaga junto.
            v.brilho = mistura(1.0, 0.40, degrau(0.35, 0.95, frio));
            // Quase de lado para a lâmpada da fogueira, que mora dentro do fogo e o tingiria de rosa.
            let foge = (v.p - vec3(0.0, 0.76, 0.0)).normalize();
            let n = v.n + Vec3::Y * 0.4;
            v.n = (n - foge * n.dot(foge).min(0.0) + v.n * 0.2).normalize();
            v.ao = 0.0;
        }
    })
}
