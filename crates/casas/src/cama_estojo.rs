//! Cama num estojo de óculos velho, com a tampa aberta de dossel.
//! Medidas: caixa de 3,4 x 1,4 u, beira a 0,57 u, tampa em pé até 2 u.
//! Materiais: couro gasto, forro de veludo, feltro, algodão e um tico de latão.
//! Contam história: os óculos dourados da ótica ainda aparecem no forro; a cordinha com botão fecha a
//! tampa quando alguém fala em serviço; um fósforo riscado não deixa ela cair no meio do cochilo; e o
//! selo nas costas é do correio dos gnomos.
use crate::comum::*;
use forja::prelude::*;

/// Altura da beira da caixa e do eixo da dobradiça.
const BEIRA: f32 = 0.57;
const DOBRADICA: Vec3 = vec3(0.0, 0.585, -0.70);
const FORRO: Vec3 = cor::hex(0x3E8480);
const COURO: Vec3 = cor::hex(0x35424E);
const COURO_CRU: Vec3 = cor::hex(0x9A7658);

pub fn cama_estojo() -> Modelo {
    let abrir = |m: Malha| m.mover_v(-DOBRADICA).girar_x(-101.0).girar_y(1.0).mover_v(DOBRADICA);
    let mut m = juntar([caixa_do_estojo(), abrir(tampa()), dobradicas(), coberta(), travesseiro(), cordinha(), fosforo(vec3(-1.36, 0.50, 0.02), vec3(-1.43, 1.42, -0.78), true)]);
    let mut d = Dado::novo(4);
    for (x, z, r) in [(-1.62, 0.32, 0.17), (-1.70, 0.12, 0.11), (1.30, -0.66, 0.20), (1.05, -0.74, 0.13), (-0.6, -0.72, 0.16)] {
        m.somar(tufo(r, d.f()).mover(x, 0.0, z));
    }
    Modelo::novo("cama_estojo", m.mover(0.0, 0.0, 0.18))
        .ponto("cama1", vec3(0.60, 0.42, 0.18), 90.0)
        .ocupa(-0.95, 0.10, 0.74)
        .ocupa(0.0, 0.10, 0.80)
        .ocupa(0.95, 0.10, 0.74)
        .acabar(0.4, 0.8)
}

// ---------- estojo ----------

/// Ponto do estojo visto de cima, `d` para dentro da beira. `a` em radianos, 0 = +X, 90 graus = frente.
fn planta(a: f32, d: f32) -> Vec2 {
    let (s, c) = a.sin_cos();
    let quina = (c.abs().powi(3) + s.abs().powi(3)).powf(-1.0 / 3.0);
    vec2((1.70 - d) * c, (0.70 - d) * s) * quina
}

/// Casca que segue a planta. Cada ponto do perfil é (quanto para dentro, altura); de cima para baixo o
/// lado de fora aponta para fora, de baixo para cima aponta para dentro.
fn casca(perfil: &[(f32, f32)], nv: usize) -> Malha {
    let n = (perfil.len() - 1) as f32;
    let em = |k: fn(&(f32, f32)) -> f32| perfil.iter().enumerate().map(|(i, p)| (i as f32 / n, k(p))).collect::<Vec<_>>();
    let (dentro, alto) = (em(|p| p.0), em(|p| p.1));
    superficie(44, nv, |u, v| {
        let p = planta(u * TAU, chaves(v, &dentro));
        vec3(p.x, chaves(v, &alto), p.y)
    })
    .normais(60.0)
}

/// Couro tingido e gasto: a tinta saiu na quina e nas pontas, e embaixo ficou encardido.
fn couro(m: Malha) -> Malha {
    m.mat(Mat::Couro).triplanar().cada(|v| {
        let n = fbm3(v.p * 2.2, 3, 6);
        let gasto = degrau(1.15, 1.75, v.p.x.abs() + n * 0.5).max(degrau(0.25, 0.60, fbm3(v.p * vec3(1.1, 1.1, 2.6), 3, 21)));
        v.cor = (COURO * (1.0 + 0.45 * n)).lerp(COURO_CRU, 0.42 * gasto) * (0.55 + 0.45 * degrau(-0.05, 0.40, v.p.y));
    })
}

fn veludo(m: Malha) -> Malha {
    m.pintar(Mat::Feltro, FORRO).tingir(|v| Vec3::splat(1.0 + 0.30 * fbm3(v.p * vec3(1.2, 2.4, 2.4), 3, 2)))
}

/// Aro de latão da beira, aberto onde a dobradiça pega.
fn aro(y: f32) -> Malha {
    let p: Vec<Vec3> = (0..=44).map(|k| planta(TAU * k as f32 / 44.0, 0.02)).map(|q| vec3(q.x, y, q.y)).collect();
    tubo(&p, |_| 0.037, 5, Ponta::Aberta).pintar(Mat::Metal, cor::LATAO)
}

fn caixa_do_estojo() -> Malha {
    let fora = couro(casca(&[(0.0, BEIRA), (-0.015, 0.44), (-0.005, 0.24), (0.07, 0.07), (0.22, -0.01), (0.40, -0.03)], 8));
    let dentro = veludo(casca(&[(0.70, 0.40), (0.42, 0.39), (0.20, 0.38), (0.10, 0.44), (0.06, 0.52), (0.02, BEIRA)], 7));
    juntar([fora, dentro, aro(BEIRA), costura(BEIRA - 0.10, 0.19, 8)])
}

/// Pesponto na metade da frente da beira, que é a que se vê com o estojo aberto.
fn costura(y: f32, passo: f32, semente: u64) -> Malha {
    let em = |a: f32, d: f32| {
        let p = planta(a, d);
        vec3(p.x, y, p.y)
    };
    let linha: Trilho = (0..=40).map(|k| mistura(-0.15, PI + 0.15, k as f32 / 40.0)).map(|a| (em(a, -0.012), (em(a, -1.0) - em(a, 0.0)).normalize())).collect();
    pesponto(&linha, passo, 0.021, cor::LINHA, semente)
}

/// Tampa fechada em cima da caixa, com os óculos dourados no forro.
fn tampa() -> Malha {
    let fora = couro(casca(&[(0.70, 0.97), (0.45, 0.96), (0.22, 0.93), (0.06, 0.84), (-0.01, 0.72), (0.0, 0.60)], 8));
    let dentro = veludo(casca(&[(0.02, 0.60), (0.06, 0.66), (0.10, 0.74), (0.20, 0.82), (0.42, 0.85), (0.70, 0.86)], 7));
    let lente = |x: f32| rosca(0.21, 0.026, 20, 5).escalar(1.12, 1.0, 0.86).mover(x, 0.852, 0.02);
    let fio = |p: &[(f32, f32)]| tubo(&curva(&p.iter().map(|&(x, z)| vec3(x, 0.852, z)).collect::<Vec<_>>(), 7), |_| 0.024, 5, Ponta::Redonda);
    let oculos = juntar([lente(-0.33), lente(0.33), fio(&[(-0.10, 0.05), (0.0, 0.10), (0.10, 0.05)]), fio(&[(-0.565, 0.07), (-0.70, 0.12), (-0.78, 0.02)]), fio(&[(0.565, 0.07), (0.70, 0.12), (0.78, 0.02)])]);
    // Remendo nas costas: o couro rachou de tanto abrir e fechar.
    let costas = Parede::nova(&fora);
    let remendo = Remendo { larg: 0.74, alt: 0.62, mat: Mat::Feltro, cor: cor::hex(0xA8402F), linha: cor::LINHA, semente: 6 }.em(&costas, vec3(0.62, 3.0, 0.12), Vec3::NEG_Y, vec3(0.25, 0.0, -1.0));
    juntar([fora, dentro, aro(0.60), costura(0.71, 0.25, 5), oculos.pintar(Mat::Corda, cor::hex(0xEBC873)), remendo, selo(&costas)])
}

/// Selo do correio dos gnomos colado nas costas da tampa: o estojo veio de longe.
fn selo(costas: &Parede) -> Malha {
    // Recorte de papel com a tampa em pé: x para a direita e y para cima de quem olha por trás.
    let papel = |p: &[Vec2], h: f32, c: Vec3| {
        let (p, t) = triangular(p, &[]);
        let mut m = Malha::nova();
        m.v = p.iter().map(|p| Vert { p: p.extend(0.0), n: Vec3::Z, uv: *p, ..Default::default() }).collect();
        m.i = t.iter().flatten().map(|k| *k as u32).collect();
        m.refinar(0.2).pintar(Mat::Papel, c).cada(|v| {
            let q = Vec2::from_angle(0.14).rotate(v.p.truncate());
            let (p, n) = costas.tocar(vec3(-0.76 - q.x, 3.0, 0.02 + q.y), Vec3::NEG_Y);
            (v.p, v.n) = (p + n * h, n);
        })
    };
    let (x, y) = (0.30, 0.37);
    let lado = |a: Vec2, b: Vec2, n: usize| (0..n * 2).map(move |k| a.lerp(b, k as f32 / (n * 2) as f32) * if k % 2 == 1 { 0.93 } else { 1.0 });
    let picote: Vec<Vec2> = lado(vec2(-x, -y), vec2(x, -y), 6).chain(lado(vec2(x, -y), vec2(x, y), 7)).chain(lado(vec2(x, y), vec2(-x, y), 6)).chain(lado(vec2(-x, y), vec2(-x, -y), 7)).collect();
    let bola = |r: Vec2, y: f32| (0..9).map(|k| Vec2::from_angle(TAU * k as f32 / 9.0) * r + Vec2::Y * y).collect::<Vec<_>>();
    let (x, y) = (0.215, 0.275);
    juntar([
        papel(&picote, 0.018, cor::hex(0xEFE6D2)),
        papel(&[vec2(-x, -y), vec2(x, -y), vec2(x, y), vec2(-x, y)], 0.026, cor::FELTRO_MOSTARDA),
        papel(&bola(vec2(0.14, 0.17), -0.09), 0.034, cor::BARBA_BRANCA),
        papel(&[vec2(-0.17, -0.02), vec2(0.17, -0.02), vec2(0.11, 0.10), vec2(0.03, 0.24), vec2(-0.07, 0.11)], 0.042, cor::FELTRO_VERMELHO),
        papel(&bola(vec2(0.045, 0.04), -0.045), 0.050, cor::PELE_ROSADA),
    ])
}

fn dobradicas() -> Malha {
    let pino = |x: f32| tubo(&[vec3(x - 0.17, 0.0, 0.0), vec3(x + 0.17, 0.0, 0.0)], |_| 0.055, 8, Ponta::Plana).com(rosca(0.05, 0.016, 10, 4).girar_z(90.0).mover(x, 0.0, 0.0));
    pino(-0.80).com(pino(0.80)).mover_v(DOBRADICA).pintar(Mat::Metal, cor::LATAO * 0.85)
}

// ---------- roupa de cama ----------

/// Folha da coberta: `x` ao longo da cama; `v` sai de trás, cruza o colchão, passa a beira e cai fora.
fn pano(x: f32, v: f32) -> Vec3 {
    let em = |k: [f32; 7]| chaves(v, &[(0.0, k[0]), (0.14, k[1]), (0.40, k[2]), (0.62, k[3]), (0.75, k[4]), (0.82, k[5]), (1.0, k[6])]);
    let largo = (1.0 - (x / 1.70).abs().powi(3)).powf(1.0 / 3.0);
    let z = em([-0.60, -0.50, -0.02, 0.44, 0.66, 0.75, 0.82]) * largo;
    let y = em([0.50, 0.44, 0.47, 0.47, 0.635, 0.62, 0.27]);
    let cai = degrau(0.80, 1.0, v);
    let ruga = 0.045 * ruido3(vec3(x * 2.6, 0.0, z * 2.0 + x), 9) + 0.018 * (x * 9.0 + z * 6.0).sin();
    vec3(x, y + ruga * (1.0 - cai), z + cai * 0.030 * (x * 8.0).sin())
}

/// Coberta de feltro cortada com tesoura de picotar, com a dobra para baixo perto do travesseiro.
fn coberta() -> Malha {
    const DENTES: f32 = 30.0;
    let picote = |u: f32, v: f32| if v > 0.99 { 0.055 * ((u * DENTES).round() % 2.0) } else { 0.0 };
    let mancha = |m: Malha, c: Vec3| m.pintar(Mat::Feltro, c).tingir(|v| Vec3::splat(1.0 + 0.22 * fbm3(v.p * 2.0, 3, 12)));
    let folha = mancha(grosso(DENTES as usize, 12, 0.032, |u, v| pano(mistura(-1.34, 0.42, u), v) - Vec3::Y * picote(u, v)), cor::hex(0xC98A35));
    // Listra tecida: uma tira só de face, um fio acima do feltro.
    let faixa = |de: f32, ate: f32, c: Vec3| {
        let em = |u: f32, w: f32| pano(mistura(de, ate, w), mistura(0.02, 0.985, u));
        let h = 0.01;
        mancha(superficie(24, 2, |u, w| em(u, w) + (em(u + h, w) - em(u - h, w)).cross(em(u, w + h) - em(u, w - h)).normalize_or(Vec3::Y) * 0.052), c)
    };
    let vermelho = cor::hex(0xA8402F);
    let dobra = mancha(grosso(5, 15, 0.034, |u, v| pano(mistura(0.08, 0.47, u), v * 0.955) + vec3(0.0, 0.060, 0.012)), cor::hex(0xE3D3B0));
    let trilho: Trilho = (0..=24).map(|k| mistura(-1.26, 0.04, k as f32 / 24.0)).map(|x| (pano(x, 0.93) + Vec3::Z * 0.040, Vec3::Z)).collect();
    juntar([folha, faixa(-1.18, -1.04, vermelho), faixa(-0.95, -0.89, cor::hex(0xE3D3B0)), faixa(-0.80, -0.66, vermelho), dobra, pesponto(&trilho, 0.18, 0.022, cor::LINHA, 3)])
}

/// Chumaço de algodão, com o buraco da cabeça, que cai 0,34 u adiante do ponto `cama1`.
fn travesseiro() -> Malha {
    let mut b = Barro::novo();
    for (x, z, r) in [(1.02, -0.27, 0.20), (1.04, 0.24, 0.21), (1.24, 0.02, 0.23), (0.88, -0.02, 0.17), (1.25, -0.22, 0.18), (1.24, 0.25, 0.17), (0.86, 0.27, 0.13), (0.87, -0.27, 0.12)] {
        b.elipsoide(vec3(x, 0.54, z), vec3(r, r * 0.92, r)).fundir(0.05);
    }
    b.elipsoide(vec3(0.98, 0.84, 0.0), vec3(0.20, 0.18, 0.22)).fundir(0.10).cavar();
    b.amassar(0.030, 6.0, 3).amassar(0.018, 15.0, 8);
    b.esculpir(0.040).simplificar(800, 0.02).mover(-0.06, -0.02, 0.0).pintar(Mat::Feltro, cor::hex(0xF3EFE6)).triplanar().tingir(|v| Vec3::splat(0.92 + 0.12 * v.n.y))
}

/// Cordinha com botão para fechar a tampa sem levantar.
fn cordinha() -> Malha {
    let topo = vec3(0.72, 1.90, -0.93);
    let fio = tubo(&curva(&[topo + vec3(0.0, 0.02, -0.06), topo + vec3(0.0, 0.03, 0.05), topo + vec3(0.02, -0.25, 0.07), topo + vec3(0.0, -0.66, 0.08)], 9), |_| 0.018, 5, Ponta::Aberta).pintar(Mat::Corda, cor::LINHO);
    let botao = torno(&[vec2(0.0, -0.022), vec2(0.125, -0.02), vec2(0.135, 0.012), vec2(0.11, 0.032), vec2(0.085, 0.016), vec2(0.0, 0.014)], 16, 40.0).girar_x(90.0).pintar(Mat::Louca, cor::FELTRO_VERMELHO);
    let furo = |x: f32| rodela(0.022, 6).mover(x, 0.0, 0.017).pintar(Mat::Barro, cor::hex(0x3A2E28));
    fio.com(juntar([botao, furo(-0.036), furo(0.036)]).girar_y(14.0).mover_v(topo + vec3(0.0, -0.75, 0.085))).vento(|p| 0.5 * degrau(1.8, 1.1, p.y))
}
