//! A mão do céu: luva de trabalho gigante, de couro e feltro, com punho de tricô. É a mão direita vista pelas
//! costas (+Z), dedos para +Y e polegar em -X. Cada gesto é uma malha inteira, trocada como no stop motion.
use crate::bancada::*;
use crate::tralha::botaozinho;
use forja::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Dedos {
    /// Indicador apontando, polegar solto.
    Aponta,
    /// Indicador esticado até o fim, polegar recolhido.
    Cutuca,
    /// Mão aberta e descansada.
    Aberta,
    /// Polegar e indicador em pinça, prontos para a ponta de um gorro.
    Pinca,
    /// Mão fechada.
    Punho,
}

const COURO: Vec3 = cor::hex(0xDFA65A);
const FELTRO: Vec3 = cor::hex(0x3F7F8C);
const VERMELHO: Vec3 = cor::hex(0xC4452F);
const LA: Vec3 = cor::hex(0xEFE3CB);

/// Onde nascem indicador, médio e mindinho, e o comprimento de cada osso deles.
const NASCE: [Vec3; 3] = [vec3(-0.40, 1.84, 0.02), vec3(0.04, 1.92, 0.03), vec3(0.45, 1.78, 0.01)];
const OSSOS: [[f32; 3]; 3] = [[0.46, 0.36, 0.28], [0.46, 0.38, 0.28], [0.36, 0.30, 0.24]];
/// Raio de cada dedo; o último é o polegar.
const GORDO: [f32; 4] = [0.225, 0.225, 0.200, 0.235];

/// Dedo `k` com cada junta dobrada para a palma, em graus; `abre` inclina o dedo para o polegar, e a ponta
/// volta um pouco, como dedo de verdade.
fn dedo(k: usize, dobra: [f32; 3], abre: f32, estica: f32) -> Vec<Vec3> {
    let (mut p, mut g) = (NASCE[k], 0.0);
    let mut l = vec![p];
    for ((d, osso), volta) in dobra.iter().zip(OSSOS[k]).zip([1.15, 1.0, 0.55]) {
        g += d;
        let (s, c) = f32::to_radians(g).sin_cos();
        p += Quat::from_rotation_z((abre * volta).to_radians()) * vec3(0.0, c, -s) * osso * estica;
        l.push(p);
    }
    l
}

/// Juntas de indicador, médio, mindinho e polegar.
fn gesto(d: Dedos) -> [Vec<Vec3>; 4] {
    let polegar = |p: [[f32; 3]; 4]| p.map(Vec3::from).to_vec();
    match d {
        Dedos::Aponta => [
            dedo(0, [4.0, 4.0, 3.0], 3.0, 1.0),
            dedo(1, [62.0, 88.0, 50.0], -1.0, 1.0),
            dedo(2, [66.0, 88.0, 50.0], -5.0, 1.0),
            polegar([[-0.40, 1.22, -0.10], [-0.74, 1.46, -0.14], [-0.92, 1.78, -0.12], [-0.95, 2.08, -0.06]]),
        ],
        Dedos::Cutuca => [
            dedo(0, [0.0, -2.0, -2.0], 0.0, 1.20),
            dedo(1, [78.0, 92.0, 55.0], -1.0, 1.0),
            dedo(2, [80.0, 92.0, 55.0], -4.0, 1.0),
            polegar([[-0.40, 1.22, -0.12], [-0.66, 1.46, -0.30], [-0.50, 1.72, -0.52], [-0.16, 1.80, -0.62]]),
        ],
        Dedos::Aberta => [
            dedo(0, [6.0, 14.0, 12.0], 14.0, 1.0),
            dedo(1, [10.0, 16.0, 12.0], -2.0, 1.0),
            dedo(2, [14.0, 18.0, 14.0], -20.0, 1.0),
            polegar([[-0.40, 1.20, -0.08], [-0.80, 1.40, -0.10], [-1.10, 1.68, -0.08], [-1.30, 1.98, -0.04]]),
        ],
        Dedos::Pinca => [
            [[-0.40, 1.84, 0.02], [-0.13, 2.22, 0.10], [-0.08, 2.56, 0.08], [-0.29, 2.82, 0.0]].map(Vec3::from).to_vec(),
            dedo(1, [62.0, 88.0, 50.0], -4.0, 1.0),
            dedo(2, [66.0, 88.0, 50.0], -8.0, 1.0),
            polegar([[-0.42, 1.24, -0.10], [-0.90, 1.62, -0.08], [-1.00, 2.16, -0.04], [-0.68, 2.70, 0.0]]),
        ],
        Dedos::Punho => [
            dedo(0, [82.0, 96.0, 60.0], 2.0, 1.0),
            dedo(1, [80.0, 96.0, 60.0], -1.0, 1.0),
            dedo(2, [82.0, 96.0, 60.0], -4.0, 1.0),
            polegar([[-0.40, 1.22, -0.12], [-0.68, 1.48, -0.30], [-0.50, 1.74, -0.56], [-0.10, 1.76, -0.70]]),
        ],
    }
}

/// Onde a mão toca o mundo: a ponta do indicador, o meio da pinça ou a palma.
pub fn toque(d: Dedos) -> Vec3 {
    let [indicador, _, _, polegar] = gesto(d);
    let (a, b) = (indicador[2], indicador[3]);
    match d {
        Dedos::Aponta | Dedos::Cutuca => b + (b - a).normalize() * GORDO[0],
        Dedos::Pinca => (b + polegar[3]) * 0.5,
        Dedos::Aberta | Dedos::Punho => vec3(0.0, 1.45, -0.32),
    }
}

/// Raio do dedo `k` na fração `t`: cintura no meio e ponta bojuda.
fn gordura(k: usize, t: f32) -> f32 {
    GORDO[k] * (1.04 - 0.11 * (PI * t).sin())
}

/// O couro da luva: palma, nós dos dedos e os quatro dedos numa massa só.
fn couro(dedos: &[Vec<Vec3>; 4]) -> Malha {
    const PASSOS: usize = 9;
    let mut c = Barro::novo();
    c.amassar(0.010, 1.6, 21);
    c.elipsoide(vec3(0.02, 1.42, 0.0), vec3(0.62, 0.60, 0.29));
    c.elipsoide(vec3(0.14, 1.08, -0.03), vec3(0.42, 0.34, 0.27)).fundir(0.10);
    c.toco(vec3(0.0, 0.66, 0.0), vec3(0.0, 1.10, 0.0), 0.34, 0.32).fundir(0.12);
    for (p, r) in NASCE.into_iter().zip([0.25, 0.26, 0.23]) {
        c.esfera(p - Vec3::Y * 0.05, r).fundir(0.10);
    }
    for (k, l) in dedos.iter().enumerate() {
        let l: Vec<(Vec3, f32)> = curva(l, PASSOS).into_iter().enumerate().map(|(i, p)| (p, gordura(k, i as f32 / (PASSOS - 1) as f32))).collect();
        rolico(&mut c, &l, if k == 3 { 0.16 } else { 0.05 });
    }
    lapidar(&c, 0.034, 3400).mat(Mat::Couro).cada(|v| v.cor = COURO * (0.90 + 0.24 * fbm3(v.p * 1.8, 3, 8)))
}

/// Punho de tricô canelado: barra enrolada embaixo, duas listras e a borda que abraça o couro.
fn punho() -> Malha {
    const P: [(f32, f32); 20] = [
        (0.42, 0.12), (0.47, 0.02), (0.545, 0.0), (0.595, 0.05), (0.605, 0.14), (0.575, 0.22), (0.535, 0.27), (0.520, 0.32), (0.520, 0.32), (0.512, 0.43),
        (0.512, 0.43), (0.506, 0.51), (0.506, 0.51), (0.506, 0.62), (0.506, 0.62), (0.520, 0.76), (0.550, 0.84), (0.555, 0.91), (0.520, 0.955), (0.40, 0.965),
    ];
    const CANELAS: usize = 18;
    const LADOS: usize = 4 * CANELAS;
    let m = superficie(LADOS, P.len() - 1, |u, v| {
        let s = v * (P.len() - 1) as f32;
        let k = (s as usize).min(P.len() - 2);
        let (a, b) = (P[k], P[k + 1]);
        let (r, y) = (mistura(a.0, b.0, s - k as f32), mistura(a.1, b.1, s - k as f32));
        let canela = 0.022 * (CANELAS as f32 * u * TAU).cos();
        rumo(180.0 + 360.0 * u) * (r + canela) * vec3(1.0, 1.0, 0.76) + Vec3::Y * y
    });
    // Uma coluna de pontos por canela.
    let escala = CANELAS as f32 * 0.05 / m.v[LADOS].uv.x;
    let mut k = 0;
    let m = m.cada(|v| {
        let fileira = k / (LADOS + 1);
        v.cor = if (8..10).contains(&fileira) || (12..14).contains(&fileira) { VERMELHO } else { LA };
        k += 1;
    });
    let dentro = elipsoide(0.45, 0.12, 0.34, 3).mover(0.0, 0.17, 0.0).pintar(Mat::Feltro, cor::hex(0x4A3A34));
    m.escala_uv(escala, escala).trocar_uv().mat(Mat::Trico).com(dentro)
}

/// Ponto das costas da mão, furando de frente até o couro.
fn costas(pano: &Pano, q: Vec2) -> (Vec3, Vec3) {
    pano.tocar(q.extend(2.0), Vec3::NEG_Z).unwrap_or((q.extend(0.2), Vec3::Z))
}

/// Chapa de feltro costurada nas costas da mão, com as três nervuras de toda luva.
fn chapa(pano: &Pano) -> Malha {
    const N: usize = 8;
    const ESP: f32 = 0.045;
    let onde = |x: f32, y: f32| {
        let canto = 1.0 - 0.17 * x * x * y * y;
        vec2(0.05 + x * canto * (0.44 + 0.09 * y), 1.50 + y * canto * 0.35)
    };
    let alto = |x: f32, y: f32| {
        let (p, n) = costas(pano, onde(x, y));
        (p + n * ESP, n)
    };
    let lin = |t: f32| ((t * (N + 2) as f32 - 1.0) / N as f32 * 2.0 - 1.0).clamp(-1.0, 1.0);
    let feltro = superficie(N + 2, N + 2, |u, v| {
        let k = (u.min(1.0 - u).min(v.min(1.0 - v)) * (N + 2) as f32).clamp(0.0, 1.0);
        let (p, n) = costas(pano, onde(lin(u), lin(v)));
        p + n * ESP * (1.5 * k - 0.5)
    });
    let borda: Vec<(Vec3, Vec3)> = (0..=48)
        .map(|k| {
            let q = Vec2::from_angle(TAU * k as f32 / 48.0);
            let q = q / q.abs().max_element() * 0.80;
            alto(q.x, q.y)
        })
        .collect();
    let nervura = |x: f32| {
        let pts = [0.52, 0.22, -0.10, -0.42].map(|y| {
            let (p, n) = alto(x * (0.48 + 0.16 * y), y);
            p + n * 0.008
        });
        tubo(&curva(&pts, 7), |t| 0.036 * (0.30 + 0.70 * (PI * t).sin()), 5, Ponta::Aberta)
    };
    juntar([
        feltro.normais(75.0).pintar(Mat::Feltro, FELTRO).triplanar(),
        pespunte(&borda, 0.14, 0.09, 0.022, cor::LINHA),
        juntar([-1.0, 0.0, 1.0].map(nervura)).pintar(Mat::Corda, cor::LINHA),
    ])
}

/// Dedal de feltro costurado na ponta do dedo `k`, da fração `s0` até o fim.
fn dedal(k: usize, l: &[Vec3], s0: f32) -> Malha {
    const ESP: f32 = 0.034;
    let eixo = Eixo::novo(l, Vec3::Z);
    let roda = |s: f32, g: f32| {
        let (p, frente, lado) = eixo.em(s);
        (p, frente * g.cos() + lado * g.sin())
    };
    // (fração do dedo, folga sobre o couro, subida da cúpula em graus). Quatro fileiras no reto: no dedo dobrado,
    // com menos, a corda da curva deixa o couro furar o feltro.
    const FILEIRAS: [(f32, f32, f32); 10] = [
        (0.0, -0.5, 0.0), (0.0, 1.0, 0.0), (0.25, 1.0, 0.0), (0.5, 1.0, 0.0), (0.75, 1.0, 0.0),
        (1.0, 1.0, 0.0), (1.0, 1.0, 28.0), (1.0, 1.0, 54.0), (1.0, 1.0, 76.0), (1.0, 1.0, 89.5),
    ];
    let capa = superficie(20, FILEIRAS.len() - 1, |u, v| {
        let x = v * (FILEIRAS.len() - 1) as f32;
        let i = (x as usize).min(FILEIRAS.len() - 2);
        let (a, b, x) = (FILEIRAS[i], FILEIRAS[i + 1], x - i as f32);
        let s = mistura(s0, 1.0, mistura(a.0, b.0, x));
        let r = gordura(k, s) + ESP * mistura(a.1, b.1, x);
        let (sobe, abre) = mistura(a.2, b.2, x).to_radians().sin_cos();
        let (p, fora) = roda(s, u * TAU);
        p + (fora * abre + eixo.rumo(1.0) * sobe) * r
    });
    let s1 = s0 + 0.045;
    let costura: Vec<(Vec3, Vec3)> = (0..=24)
        .map(|j| {
            let (p, fora) = roda(s1, TAU * j as f32 / 24.0);
            (p + fora * (gordura(k, s1) + ESP), fora)
        })
        .collect();
    capa.normais(60.0).pintar(Mat::Feltro, VERMELHO).triplanar().com(pespunte(&costura, 0.12, 0.08, 0.020, cor::LINHA))
}

/// As duas emendas de um dedo esticado: vivo de couro escuro e pontos de linha atravessados por cima dele.
fn emendas(pano: &Pano, k: usize, l: &[Vec3]) -> Malha {
    let (de, ate) = [(0.38, 0.63), (0.26, 0.90), (0.28, 0.88), (0.46, 0.92)][k];
    let eixo = Eixo::novo(l, Vec3::Z);
    // Ponto do couro na fração `s` do dedo, a `g` radianos da emenda. Se a mão de verdade está na frente, não há ponto.
    let na = |lado: f32, s: f32, g: f32, alto: f32| {
        let (p, frente, esq) = eixo.em(s);
        let d = esq * lado * (0.62 + g).cos() + frente * (0.62 + g).sin();
        let (q, _) = pano.tocar(p + d * (gordura(k, s) + 0.12), -d)?;
        (q.distance(p) < gordura(k, s) + 0.035).then_some(q + d * alto)
    };
    const PONTOS: usize = 5;
    juntar([1.0, -1.0].map(|lado| {
        let pontos: Vec<Malha> = (0..PONTOS)
            .filter_map(|i| {
                let s = mistura(de, ate, i as f32 / (PONTOS - 1) as f32);
                let arco: Option<Vec<Vec3>> = [(-0.42, -0.018), (-0.17, 0.014), (0.17, 0.014), (0.42, -0.018)].into_iter().map(|(g, alto)| na(lado, s + 0.05 * g, g, alto)).collect();
                Some(tubo(&arco?, |_| 0.021, 3, Ponta::Aberta))
            })
            .collect();
        // Emenda pela metade, com ponto perdido entre dois dedos, é pior que nenhuma.
        if pontos.len() + 1 < PONTOS {
            return Malha::nova();
        }
        let vivo: Vec<Vec3> = (0..8).filter_map(|i| na(lado, mistura(de - 0.06, ate + 0.05, i as f32 / 7.0), 0.0, 0.0)).collect();
        tubo(&vivo, |_| 0.016, 3, Ponta::Aberta).pintar(Mat::Couro, cor::COURO).com(juntar(pontos).pintar(Mat::Corda, cor::LINHA))
    }))
}

/// Costura em arco na raiz do polegar, onde ele é emendado na palma.
fn raiz_do_polegar(pano: &Pano) -> Malha {
    let arco = curva(&[vec3(-0.34, 1.16, 0.0), vec3(-0.47, 1.30, 0.0), vec3(-0.55, 1.48, 0.0), vec3(-0.55, 1.66, 0.0)], 14);
    let linha: Vec<(Vec3, Vec3)> = arco.into_iter().map(|p| costas(pano, p.truncate())).collect();
    pespunte(&linha, 0.12, 0.08, 0.020, cor::LINHA)
}

/// Correia de couro escuro em volta do pulso, fechada com um botão.
fn correia(pano: &Pano) -> Malha {
    let volta: Vec<Vec3> = pano.volta(30, |a| 1.04 + 0.03 * a.to_radians().sin()).into_iter().map(|t| t.0).collect();
    let tira = fita(&volta, |_, p| vec3(p.x, 0.0, p.z * 1.6), |_| (0.17, 0.085), 6, 30).pintar(Mat::Couro, cor::COURO);
    let botao = pano.em_volta(26.0, 1.055).map_or(Malha::nova(), |(p, n)| pousar(botaozinho(0.130, 18, cor::hex(0xF0D9A8), VERMELHO), (p + n * 0.055, n), vec3(0.2, 1.0, 0.0)));
    tira.com(botao)
}

/// A mão no gesto pedido, com a base do punho em y = 0.
pub fn mao(d: Dedos) -> Malha {
    let dedos = gesto(d);
    let couro = couro(&dedos);
    let pano = Pano::novo(&couro);
    let mut m = juntar([punho(), chapa(&pano), correia(&pano), raiz_do_polegar(&pano), dedal(0, &dedos[0], 0.70)]);
    for (k, l) in dedos.iter().enumerate() {
        // Dedo dobrado esconde a emenda.
        if l[0].distance(l[3]) > 0.8 * comprimento(l) {
            m.somar(emendas(&pano, k, l));
        }
    }
    m.com(couro).refinar(0.2).assar_ao(0.5, 0.8, false)
}
