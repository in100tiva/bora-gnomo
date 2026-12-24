//! Ferramentas de mão. A origem é onde a mão fecha, o cabo corre em Y com a ponta de trabalho para
//! cima, e o fio ou a cara da ferramenta olha para +Z. Cada uma nasceu de um objeto perdido.
use crate::oficina::*;
use forja::prelude::*;

const ACO: Vec3 = cor::hex(0xD5DAD9);
const COBRE: Vec3 = cor::hex(0xD98B57);

fn ferramenta(nome: &'static str, m: Malha) -> Modelo {
    acabar_no_ar(Modelo::novo(nome, m), 0.4, 0.25)
}

/// Cabo de graveto descascado, torto de leve, de y = `y0` a `y1`.
fn cabo(y0: f32, y1: f32, r: f32, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let meio = vec3(d.mm(0.025), (y0 + y1) * 0.5, d.mm(0.025));
    galho(&[vec3(0.0, y0, 0.0), meio, vec3(0.0, y1, 0.0)], r * 1.10, r * 0.88, 0, semente).pintar(Mat::Madeira, cor::variar(cor::hex(0xBE8E5A), &mut d, 0.1))
}

/// Põe de lado uma peça desenhada no plano XY: o que apontava para +X passa a apontar para +Z.
fn de_lado(m: Malha) -> Malha {
    m.girar_y(-90.0)
}

/// Machado: moeda de cobre afiada em meia-lua, amarrada com linha vermelha.
pub fn machado() -> Modelo {
    let mut p = vec![vec2(-0.085, -0.075), vec2(0.03, -0.080), vec2(0.13, -0.125), vec2(0.215, -0.185)];
    p.extend((-3..=3).map(|k| Vec2::from_angle(k as f32 * 0.22) * 0.235 + vec2(0.045, 0.0)));
    p.extend([vec2(0.215, 0.185), vec2(0.13, 0.125), vec2(0.03, 0.080), vec2(-0.085, 0.075)]);
    let lamina = chapa(&p, &[], 0.075, 0.018)
        .refinar(0.12)
        .deformar(|q| vec3(q.x, q.y, q.z * (1.0 - 0.82 * degrau(0.06, 0.26, q.x))))
        .pintar(Mat::Metal, COBRE)
        .cada(|v| if v.p.x > 0.215 { v.cor = ACO });
    let amarra = |g: f32| enrolado(0.050, 2, 0.017, 9, cor::FELTRO_VERMELHO).girar_x(g).mover(0.0, 0.52, 0.0);
    ferramenta("machado", juntar([cabo(-0.345, 0.64, 0.042, 3), de_lado(lamina).mover(0.0, 0.52, 0.0), amarra(32.0), amarra(-32.0), enrolado(0.046, 4, 0.013, 9, cor::COURO_CLARO).mover(0.0, -0.02, 0.0)]))
}

/// Serrote: tira de lata de biscoito, ainda com o rótulo, dentes cortados à mão.
pub fn serrote() -> Modelo {
    let largura = |t: f32| 0.235 - 0.11 * t;
    let mut p = vec![vec2(-0.075, 0.06)];
    for k in 0..9 {
        let (t0, t1) = (k as f32 / 9.0, (k as f32 + 0.8) / 9.0);
        p.push(vec2(largura(t0) - 0.095, 0.10 + 0.64 * t0));
        p.push(vec2(largura(t1) - 0.050, 0.10 + 0.64 * t1));
    }
    p.extend([vec2(0.03, 0.75), vec2(-0.045, 0.70)]);
    // Rótulo vermelho com friso creme nas costas da lâmina; metal vivo nos dentes.
    let lamina = chapa(&p, &[], 0.024, 0.006).refinar(0.10).cada(|v| {
        let x = v.p.x + 0.05 * v.p.y;
        (v.mat, v.cor) = if x > 0.062 { (Mat::Metal, ACO) } else if x > 0.030 { (Mat::Louca, cor::LINHA) } else { (Mat::Louca, cor::hex(0xB8402F)) };
    });
    let punho = tubo(&curva(&[vec3(0.0, -0.17, 0.05), vec3(0.0, -0.06, -0.01), vec3(0.0, 0.06, 0.0), vec3(0.0, 0.17, 0.02)], 8), |t| 0.062 - 0.02 * (t * PI).sin(), 9, Ponta::Redonda).pintar(Mat::Madeira, cor::MADEIRA);
    let rebite = |y: f32| prego(0.026).girar_z(-90.0).mover(0.050, y, 0.02).com(prego(0.026).girar_z(90.0).mover(-0.050, y, 0.02));
    ferramenta("serrote", juntar([de_lado(lamina), punho, rebite(0.10), rebite(0.15), enrolado(0.050, 3, 0.014, 9, cor::LINHA).mover(0.0, -0.02, 0.0)]))
}

/// Martelo: parafuso sextavado atravessado no cabo.
pub fn martelo() -> Modelo {
    let mut haste = vec![vec2(0.0, -0.21), vec2(0.070, -0.21)];
    haste.extend((0..4).flat_map(|k| [vec2(0.090, -0.185 + k as f32 * 0.045), vec2(0.070, -0.163 + k as f32 * 0.045)]));
    haste.extend([vec2(0.075, 0.12), vec2(0.0, 0.12)]);
    let cabeca = torno(&arredondar(&[vec2(0.0, 0.10), vec2(0.145, 0.10), vec2(0.145, 0.215), vec2(0.0, 0.225)], 0.022, 2, false), 6, 45.0).normais(30.0);
    let bloco = torno(&haste, 10, 40.0).com(cabeca).girar_x(90.0).pintar(Mat::Metal, ACO).cada(|v| if v.p.z < 0.10 { v.cor = cor::hex(0xA9927A) });
    let amarra = |g: f32| enrolado(0.052, 2, 0.017, 9, cor::LINHO).girar_x(g).mover(0.0, 0.50, 0.0);
    ferramenta("martelo", juntar([cabo(-0.345, 0.60, 0.044, 5), bloco.mover(0.0, 0.50, 0.0), amarra(40.0), amarra(-40.0), enrolado(0.048, 4, 0.013, 9, cor::FELTRO_AZUL).mover(0.0, -0.02, 0.0)]))
}

/// Regador: dedal com bico de pena de escrever. A mão segura a asa de trás, em pé.
pub fn regador() -> Modelo {
    let fora = [(0.0, -0.26), (0.125, -0.26), (0.150, 0.06), (0.172, 0.085), (0.172, 0.12), (0.148, 0.12), (0.140, 0.05), (0.0, 0.05)].map(|(x, y)| vec2(x, y));
    let lata = cor::hex(0xC9CEC8);
    // As covinhas do dedal: afunda um padrão de favo na faixa do meio.
    let corpo = torno(&arredondar(&fora, 0.012, 1, false), 18, 50.0).pintar(Mat::Metal, lata).cada(|v| if v.p.y > 0.049 && v.n.y > 0.9 && v.p.x.hypot(v.p.z) < 0.142 { (v.mat, v.cor) = (Mat::Louca, cor::hex(0x3E7F96)) });
    let covas = juntar((0..3).flat_map(|f| (0..9).map(move |k| (f, k))).map(|(f, k)| {
        let a = TAU * (k as f32 + 0.5 * (f % 2) as f32) / 9.0;
        let (r, y) = (0.131 + 0.008 * f as f32, -0.18 + 0.075 * f as f32);
        pinta(0.022, 6).girar_x(86.0).mover(0.0, y, r + 0.002).girar_y(a.to_degrees())
    }))
    .pintar(Mat::Metal, lata * 0.45);
    let meio = 0.245;
    let asa = tubo(&curva(&[vec3(0.0, 0.10, meio - 0.15), vec3(0.0, 0.135, 0.05), vec3(0.0, 0.06, -0.01), vec3(0.0, -0.08, 0.0), vec3(0.0, -0.17, meio - 0.13)], 11), |_| 0.034, 7, Ponta::Redonda).pintar(Mat::Madeira, cor::MADEIRA);
    let bico = tubo(&curva(&[vec3(0.0, -0.17, meio + 0.10), vec3(0.0, -0.09, meio + 0.24), vec3(0.0, 0.12, meio + 0.36)], 7), |t| 0.042 - 0.014 * t, 8, Ponta::Aberta).pintar(Mat::Metal, cor::LATAO * 1.5);
    let crivo = torno(&[vec2(0.026, -0.05), vec2(0.075, 0.02), vec2(0.070, 0.035), vec2(0.0, 0.045)], 12, 50.0).pintar(Mat::Metal, cor::LATAO * 1.5);
    let furos = juntar((0..5).map(|k| Vec2::from_angle(TAU * k as f32 / 5.0) * 0.036).map(|p| pinta(0.011, 5).mover(p.x, 0.044, p.y))).pintar(Mat::Barro, cor::hex(0x33291F));
    let crivo = crivo.com(furos).apontar_y(vec3(0.0, 0.75, 0.65)).mover(0.0, 0.145, meio + 0.375);
    ferramenta("regador", juntar([corpo.com(covas).mover(0.0, 0.0, meio), asa, bico, crivo, enrolado(0.038, 4, 0.011, 8, cor::FELTRO_MOSTARDA).mover(0.0, -0.01, -0.012)]))
}

/// Enxada: meia tampinha de garrafa achatada, com a beirada pregueada virando fio.
pub fn enxada() -> Modelo {
    let mut p = vec![vec2(-0.055, 0.03), vec2(-0.135, -0.16)];
    p.extend((0..=8).map(|k| k as f32 / 8.0).map(|t| vec2(-0.145 + 0.29 * t, -0.235 - 0.022 * (t * PI).sin() - if (t * 8.0) as i32 % 2 == 0 { 0.0 } else { 0.020 })));
    p.extend([vec2(0.135, -0.16), vec2(0.055, 0.03)]);
    let lamina = chapa(&p, &[], 0.032, 0.010)
        .refinar(0.12)
        .dobrar(Vec3::Y, Vec3::NEG_Z, 26.0)
        .pintar(Mat::Louca, cor::hex(0x3F7F77))
        .cada(|v| if v.p.y < v.p.x * 0.05 + 0.045 { (v.mat, v.cor) = (Mat::Metal, ACO) });
    let (a, b) = lamina.limites();
    // Presa no alto do cabo, desce para a frente.
    let lamina = lamina.mover(0.0, -b.y, -(a.z + b.z) * 0.5).girar_x(-34.0).mover(0.0, 0.62, 0.045);
    let amarra = |g: f32| enrolado(0.050, 2, 0.017, 9, cor::LINHO).girar_x(g).mover(0.0, 0.57, 0.005);
    ferramenta("enxada", juntar([cabo(-0.345, 0.66, 0.042, 9), lamina, amarra(24.0), amarra(-28.0), enrolado(0.046, 4, 0.013, 9, cor::FELTRO_VERDE).mover(0.0, -0.02, 0.0)]))
}

/// Concha: chapéu de bolota espetado num graveto, com um resto de sopa.
pub fn concha() -> Modelo {
    let r = 0.165;
    let fora = [(0.0, -0.92), (0.45, -0.84), (0.82, -0.52), (1.02, -0.06), (1.05, 0.06), (0.95, 0.08), (0.88, -0.06)].map(|(x, y)| vec2(x, y) * r);
    let copo = torno(&fora, 16, 60.0).pintar(Mat::Palha, cor::hex(0x9A7448)).com(torno(&[vec2(0.90 * r, -0.10 * r), vec2(0.4 * r, -0.06 * r), vec2(0.0, -0.05 * r)], 16, 60.0).pintar(Mat::Louca, cor::hex(0xD98A35)));
    let boia = juntar([(0.05, 0.04, 0.032), (-0.05, -0.02, 0.026), (0.02, -0.07, 0.022)].map(|(x, z, q)| elipsoide(q, q * 0.6, q, 2).mover(x, -0.002, z))).pintar(Mat::Cogumelo, cor::COGUMELO_CREME);
    let copo = copo.com(boia).apontar_y(vec3(0.0, 0.62, 0.78)).mover(0.0, 0.55, 0.10);
    let haste = galho(&[vec3(0.0, -0.345, 0.0), vec3(0.012, 0.0, -0.01), vec3(0.0, 0.36, 0.0), vec3(0.0, 0.50, 0.035)], 0.045, 0.036, 0, 4).pintar(Mat::Madeira, cor::hex(0xA87C50));
    ferramenta("concha", juntar([haste, copo, enrolado(0.046, 3, 0.015, 9, cor::FELTRO_VERMELHO).girar_x(10.0).mover(0.0, 0.38, 0.004)]))
}

/// Vassoura de capim seco amarrado com lã.
pub fn vassoura() -> Modelo {
    let mut d = Dado::novo(6);
    let palha = cor::hex(0xD9B25C);
    let feixe = torno(&[(0.050, 0.26), (0.085, 0.34), (0.080, 0.42), (0.125, 0.58), (0.165, 0.74), (0.0, 0.79)].map(|(x, y)| vec2(x, y)), 14, 80.0).pintar(Mat::Barba, palha).tingir(|v| Vec3::splat(0.75 + 0.3 * degrau(0.3, 0.75, v.p.y)));
    let soltas = juntar((0..15).map(|k| {
        let a = TAU * (k as f32 + d.mm(0.35)) / 15.0;
        let (e, r) = (vec3(a.cos(), 0.0, a.sin()), d.entre(0.17, 0.235));
        let c = cor::variar(palha, &mut d, 0.18);
        tubo(&[e * 0.066 + Vec3::Y * 0.40, e * 0.13 + Vec3::Y * 0.60, e * r + Vec3::Y * d.entre(0.74, 0.85)], |t| 0.015 - 0.007 * t, 4, Ponta::Aberta).pintar(Mat::Palha, c)
    }));
    ferramenta("vassoura", juntar([cabo(-0.345, 0.40, 0.040, 2), feixe, soltas, enrolado(0.084, 3, 0.017, 12, cor::FELTRO_VERMELHO).mover(0.0, 0.385, 0.0), enrolado(0.066, 2, 0.013, 10, cor::FELTRO_VERMELHO).mover(0.0, 0.295, 0.0)]))
}

/// Agulha de costura com linha vermelha: espada de gnomo.
pub fn agulha() -> Modelo {
    let haste = tubo(&[-0.20, -0.05, 0.25, 0.55, 0.72, 0.80].map(|y| vec3(0.0, y, 0.0)), |t| if t > 0.9 { 0.004 } else { 0.026 - 0.010 * (t - 0.4).max(0.0) }, 8, Ponta::Redonda);
    let fundo = rosca(0.034, 0.016, 14, 6).girar_x(90.0).escalar(1.0, 2.5, 0.9).mover(0.0, -0.27, 0.0);
    let metal = haste.com(fundo).pintar(Mat::Metal, cor::hex(0xEDF0EE));
    // A linha entra no furo, dá o punho e sobra solta.
    let sobra = fio(&[vec3(0.0, -0.06, 0.034), vec3(0.03, -0.17, 0.06), vec3(0.0, -0.27, 0.0), vec3(-0.05, -0.30, -0.08), vec3(-0.02, -0.22, -0.20), vec3(0.06, -0.30, -0.30), vec3(0.03, -0.38, -0.40)], 0.014, 20, 5, Mat::Corda, cor::FELTRO_VERMELHO);
    ferramenta("agulha", juntar([metal, sobra, enrolado(0.029, 6, 0.0145, 9, cor::FELTRO_VERMELHO), botao_gordo(0.085, 2, cor::AMARELO_LAPIS, cor::LINHA).girar_x(-90.0).mover(0.0, 0.095, 0.0)]))
}

/// Luneta de mão: tampa de caneta, ilhós e uma gota de vidro.
pub fn luneta_mao() -> Modelo {
    let azul = cor::hex(0x355F9C);
    let peca = |l: &[(f32, f32)], lados: usize| torno(&arredondar(&l.iter().map(|&(x, y)| vec2(x, y)).collect::<Vec<_>>(), 0.012, 1, false), lados, 50.0);
    let tampa = peca(&[(0.075, 0.03), (0.100, 0.05), (0.122, 0.40), (0.135, 0.41), (0.135, 0.47), (0.112, 0.47), (0.106, 0.43)], 16).pintar(Mat::Louca, azul);
    let lente = torno(&[vec2(0.108, 0.435), vec2(0.07, 0.455), vec2(0.0, 0.465)], 14, 80.0).pintar(Mat::Louca, cor::hex(0xA9DCE6));
    // A presilha entrega que isto era uma tampa de caneta.
    let presilha = caixa(0.045, 0.27, 0.022, 0.009).girar_x(-4.0).mover(0.0, 0.27, -0.150).com(caixa(0.045, 0.045, 0.05, 0.009).mover(0.0, 0.385, -0.130)).pintar(Mat::Metal, ACO);
    let tubo_menor = peca(&[(0.0, -0.27), (0.072, -0.27), (0.072, 0.06), (0.0, 0.06)], 14).pintar(Mat::Couro, cor::COURO);
    let anel = |y: f32, r: f32| peca(&[(r - 0.02, y - 0.03), (r, y - 0.03), (r, y + 0.03), (r - 0.02, y + 0.03)], 14).pintar(Mat::Metal, cor::LATAO * 1.6);
    let ocular = peca(&[(0.0, -0.335), (0.060, -0.335), (0.098, -0.32), (0.080, -0.25), (0.0, -0.25)], 14).pintar(Mat::Madeira, cor::MADEIRA_ESCURA);
    ferramenta("luneta_mao", juntar([tampa, lente, presilha, tubo_menor, anel(0.05, 0.112), anel(-0.225, 0.088), ocular]))
}
