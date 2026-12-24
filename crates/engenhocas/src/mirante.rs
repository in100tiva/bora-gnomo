//! Mirante: três carretéis empilhados tortos, um botão de casaco de assoalho, um dedal de telhado e
//! uma tampa de caneta de luneta.
use crate::oficina::*;
use forja::prelude::*;

/// Altura do assoalho (o prato do botão) e do beiral do dedal.
const PISO: f32 = 2.62;
const BEIRAL: f32 = 3.95;
/// Giro da luneta, no alto da haste dela.
const LUNETA: Vec3 = vec3(0.32, PISO + 0.70, 0.66);
/// Postes em volta do assoalho, em graus de +X para +Z. A escada chega no vão entre 110 e 200.
const POSTES: [f32; 4] = [20.0, 110.0, 200.0, 290.0];

const VIVA: Vec3 = cor::hex(0xC4392B);

/// Ponto na volta do assoalho: ângulo em graus, raio e altura.
fn em(graus: f32, r: f32, y: f32) -> Vec3 {
    let (s, c) = graus.to_radians().sin_cos();
    vec3(c * r, y, s * r)
}

/// A pilha, com uma borracha escolar de calço onde a conta não fechou.
fn torre() -> Malha {
    let pau = |k: f32| cor::hex(0xD2A468) * k;
    let baixo = carretel(0.82, 1.02, pau(0.92), cor::hex(0x6E4A78), 0.74);
    let meio = carretel(0.65, 0.86, pau(1.05), cor::hex(0xE0A233), 0.62).girar_y(40.0).girar_z(-6.0).mover(0.13, 1.03, -0.05);
    let alto = carretel(0.55, 0.68, pau(1.0), cor::hex(0x3F7FA8), 0.78).girar_y(15.0).girar_z(6.5).mover(-0.02, 1.88, 0.02);
    // Moeda debaixo do carretel do meio e borracha debaixo do de cima.
    let moeda = cilindro(0.20, 0.055, 0.011, 16).mover(-0.44, 1.02, 0.28).pintar(Mat::Metal, cor::hex(0xE0935A));
    let calco = caixa(0.36, 0.11, 0.24, 0.011).girar_y(-150.0).girar_z(3.0).mover(0.50, 1.875, 0.26).pintar(Mat::Barro, cor::BORRACHA_ROSA).com(moeda);
    // A ponta da linha do meio escapou e desce até o chão.
    let solta = fio(&[vec3(-0.30, 1.30, 0.46), vec3(-0.44, 1.10, 0.66), vec3(-0.62, 0.92, 0.66), vec3(-0.60, 0.45, 0.78), vec3(-0.66, 0.04, 0.86), vec3(-0.40, 0.02, 1.05)], 0.018, 18, 5, Mat::Corda, cor::hex(0xE0A233));
    juntar([baixo, meio, alto, calco, solta])
}

/// Dedal de boca para baixo; a origem é o meio do beiral.
fn dedal() -> Malha {
    let prata = cor::hex(0xF2F4F0);
    let fora = [(0.62, 0.03), (0.70, 0.0), (0.735, 0.045), (0.70, 0.09), (0.655, 0.10), (0.625, 0.27), (0.495, 0.80), (0.440, 0.885), (0.35, 0.925), (0.0, 0.94)].map(|(x, y)| vec2(x, y));
    let casca = torno(&fora, 26, 50.0).pintar(Mat::Metal, prata);
    let esmalte = torno(&[vec2(0.655, 0.105), vec2(0.668, 0.12), vec2(0.642, 0.26), vec2(0.625, 0.275)], 26, 50.0).pintar(Mat::Louca, cor::hex(0x2F7F78));
    let dentro = torno(&[vec2(0.63, 0.03), vec2(0.47, 0.80), vec2(0.0, 0.84)], 20, 50.0).virar().pintar(Mat::Metal, prata * 0.4);
    // As covinhas em volta e no tampo.
    let costado = (0..5).flat_map(|f| (0..18).map(move |k| (f as f32, k as f32 + 0.5 * (f % 2) as f32))).map(|(f, k)| {
        let y = 0.345 + 0.098 * f;
        pinta(0.032, 6).girar_x(76.0).mover(0.0, y, 0.627 - 0.245 * (y - 0.27)).girar_y(k * 20.0)
    });
    let tampo = [(1usize, 0.0), (6, 0.13), (12, 0.26)].into_iter().flat_map(|(n, r)| (0..n).map(move |k| em(360.0 * k as f32 / n as f32, r, 0.944 - 0.012 * r / 0.26))).map(|p| pinta(0.032, 6).mover_v(p));
    juntar([casca, esmalte, dentro, juntar(costado.chain(tampo)).pintar(Mat::Metal, prata * 0.33)])
}

/// Agulha espetada no tampo do dedal, com uma tira de feltro no lugar da linha.
fn galhardete() -> Malha {
    let haste = tubo(&[Vec3::Y * -0.10, Vec3::Y * 0.34], |t| 0.020 + 0.012 * t, 7, Ponta::Aberta).com(rosca(0.034, 0.017, 12, 5).girar_x(90.0).escalar(1.0, 2.1, 0.9).mover(0.0, 0.40, 0.0)).pintar(Mat::Metal, cor::hex(0xEDF0EE));
    // Sai pelo furo da agulha e abre no vento, com a ponta em rabo de andorinha.
    let tira = superficie(9, 4, |u, v| {
        let meia = 0.030 + 0.075 * degrau(0.0, 0.35, u);
        let x = u * (0.62 - 0.13 * (1.0 - (2.0 * v - 1.0).abs()) * degrau(0.6, 1.0, u));
        vec3(x, 0.40 - 0.10 * u * u + (0.5 - v) * 2.0 * meia, 0.055 * (u * 7.0).sin() * u.sqrt())
    });
    haste.com(tira.dois_lados().pintar(Mat::Feltro, VIVA).vento(|p| p.x * 1.4).girar_y(28.0))
}

/// Botão de casaco costurado no carretel, postes de fósforo e o corrimão de barbante.
fn cesto_da_gavea() -> Malha {
    let piso = botao_gordo(1.0, 4, cor::hex(0xEADBB8), VIVA).escalar(1.0, 1.0, 0.7).girar_x(-90.0).girar_y(20.0).mover(0.0, PISO - 0.05, 0.0);
    let mut m = piso;
    for (k, g) in POSTES.into_iter().enumerate() {
        m.somar(fosforo(em(g, 0.84, PISO), em(g, 0.765, BEIRAL + 0.24), 0.052, k as u64));
        m.somar(enrolado(0.066, 2, 0.019, 8, VIVA).mover_v(em(g, 0.812, PISO + 0.60)));
    }
    // O vão da escada fica sem corrimão.
    for (a, b, s) in [(200.0, 290.0, 1u64), (290.0, 380.0, 2), (20.0, 110.0, 3)] {
        for y in [0.32, 0.60] {
            m.somar(tubo(&pendurada(em(a, 0.835 - 0.02 * y, PISO + y), em(b, 0.835 - 0.02 * y, PISO + y), 0.035, 6), |_| 0.020, 5, Ponta::Aberta).pintar(Mat::Corda, cor::LINHO));
        }
        for t in [0.35, 0.67] {
            let g = mistura(a, b, t);
            // Os balaústres seguem a corda, que corre por dentro da volta do botão.
            let r = 0.83 * 45.0f32.to_radians().cos() / (g - (a + b) * 0.5).to_radians().cos();
            m.somar(graveto(em(g, r + 0.02, PISO + 0.02), em(g, r, PISO + 0.66), 0.030, s * 10 + (t * 10.0) as u64));
        }
    }
    // A linha que amarra o dedal nas quatro cabeças de fósforo.
    let cinta = enrolado(0.765, 2, 0.022, 26, VIVA).mover(0.0, BEIRAL + 0.05, 0.0);
    juntar([m, cinta, dedal().mover(0.0, BEIRAL, 0.0), galhardete().girar_z(-4.0).mover(0.0, BEIRAL + 0.94, 0.0)])
}

/// Tampa de caneta num ilhós de latão. A origem é o alto da haste, onde ela gira.
fn luneta() -> Malha {
    let caneta = crate::ferramentas::luneta_mao().malha.escalar_t(1.32).girar_x(97.0).mover(0.0, 0.10, 0.02);
    let ilhos = rosca(0.115, 0.026, 14, 6).girar_x(97.0).mover(0.0, 0.10, 0.0).com(cilindro(0.040, 0.05, 0.01, 8).mover(0.0, -0.05, 0.0)).pintar(Mat::Metal, cor::LATAO * 1.6);
    caneta.com(ilhos)
}

pub fn mirante() -> Modelo {
    let haste = graveto(vec3(LUNETA.x, PISO - 0.02, LUNETA.z), LUNETA - Vec3::Y * 0.02, 0.042, 8).com(enrolado(0.050, 2, 0.017, 8, VIVA).mover_v(LUNETA - Vec3::Y * 0.10));
    // A escada passa do assoalho, para ter onde segurar. Dois degraus são uma volta de `gestos::Escalar`.
    let (pe, alto) = (em(155.0, 2.0, -0.03), em(155.0, 0.86, PISO + 0.52));
    let subida = escadinha(pe, alto, em(65.0, 0.23, 0.0), 0.22, 12);
    let r = 0.82;
    let volta = cilindro(r + 0.16, 0.04, 0.01, 18).mover(0.0, -0.03, 0.0);
    let pedras = juntar([(40.0, 0.92, 0.40), (75.0, 0.98, 0.26), (250.0, 0.95, 0.44), (300.0, 0.92, 0.30), (185.0, 0.95, 0.28)].iter().zip(1..).map(|(&(g, q, t), s)| seixo(vec3(t, t * 0.6, t * 0.8), s).girar_y(g).mover_v(em(g, q, 0.03))));
    let vivos = juntar([
        cogu(0.17, cor::COGUMELO_VERMELHO * 1.1, 6, [10.0, 0.0, -8.0], em(95.0, 1.06, 0.24)),
        cogu(0.11, cor::COGUMELO_VERMELHO * 1.15, 5, [16.0, 50.0, 10.0], em(108.0, 1.14, 0.15)),
        capim(8, 0.50, 4).mover_v(em(60.0, 0.98, 0.0)),
        capim(7, 0.42, 9).mover_v(em(225.0, 1.0, 0.0)),
        capim(7, 0.46, 14).mover_v(em(330.0, 0.98, 0.0)),
    ]);
    let m = juntar([torre(), cesto_da_gavea(), subida, haste, musgo_em(&volta, 9, 0.20, 7, |p, _| p.x.hypot(p.z) > r + 0.02), pedras, vivos]);
    Modelo::novo("mirante", m)
        .parte("luneta", luneta(), LUNETA, Vec3::Y)
        .ponto("posto1", vec3(0.24, PISO, 0.10), 0.0)
        // O pé da escada e para onde olha quem sobe.
        .ponto("escada", em(155.0, 2.0, 0.0), 115.0)
        // O primeiro degrau e o que fica na altura do assoalho.
        .ponto("sobe", pe.lerp(alto, 0.033), 115.0)
        .ponto("chega", pe.lerp(alto, (PISO + 0.03) / (PISO + 0.55)), 115.0)
        .ocupa(0.0, 0.0, 0.95)
        .ocupa(-1.45, 0.68, 0.50)
        .acabar(0.8, 0.5)
}
