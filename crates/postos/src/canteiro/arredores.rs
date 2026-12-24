//! Em volta da lata: os dois degraus de quem cuida da horta, o regador de dedal e um pouco de mato.
use crate::oficina::*;
use forja::prelude::*;

/// Altura dos degraus: com ela o regador passa por cima da borda da lata.
pub const DEGRAU: f32 = 0.30;

pub fn arredores(fosforos: Vec3) -> Malha {
    let mut m = juntar([
        caixa_de_fosforos(fosforos).girar_y(-5.0).mover(-0.45, 0.0, 1.70),
        // Atrás, uma fatia de tora.
        lenha(DEGRAU + 0.03, 0.46, 360.0, 9).girar_z(90.0).mover(0.35, DEGRAU * 0.5 - 0.015, -1.72),
        regador().girar_y(-28.0).mover(0.92, 0.0, 1.66),
    ]);
    for (k, (x, z, r)) in [(-1.72, 1.12, 0.17), (-1.98, 0.62, 0.12), (1.80, -1.02, 0.18), (-0.62, -1.34, 0.14), (0.86, -1.70, 0.11), (1.98, 0.40, 0.12)].into_iter().enumerate() {
        m.somar(musgo(vec3(x, 0.0, z), Vec3::Y, r, 60 + k as u64));
    }
    for (x, z, r, s) in [(-1.52, 1.34, 0.12, 1), (1.96, -0.66, 0.14, 2), (-1.0, -1.38, 0.10, 3), (0.42, 1.42, 0.09, 4)] {
        m.somar(seixo(r, cor::PEDRA, s).mover(x, -0.02, z));
    }
    m
}

/// Caixa de fósforos deitada, com a gaveta meio aberta para -X e o topo em y = `DEGRAU`.
fn caixa_de_fosforos(papel: Vec3) -> Malha {
    let (x, y, z) = (1.04, DEGRAU, 0.72);
    let (mostarda, creme, tijolo) = (cor::hex(0xC28F33), cor::hex(0xE6D8B4), cor::hex(0xA3402C));
    let capa = caixa(x, y, z, 0.022).refinar(0.5).pintar(Mat::Papel, papel).tingir(|v| Vec3::splat(1.0 - 0.22 * degrau(0.42, 0.53, v.p.x.abs()) - 0.18 * degrau(-0.05, -0.15, v.p.y)));
    // Rótulo com uma chama, do lado que se vê de cima.
    let rotulo = pintura(&arredondar(&[vec2(-0.42, -0.26), vec2(0.42, -0.27), vec2(0.42, 0.26), vec2(-0.42, 0.27)], 0.05, 2, true), Mat::Papel, creme);
    let chama = |k: f32| curva(&[vec3(0.0, -0.19, 0.0), vec3(0.14, -0.08, 0.0), vec3(0.09, 0.07, 0.0), vec3(0.02, 0.22, 0.0), vec3(-0.06, 0.06, 0.0), vec3(-0.13, -0.07, 0.0), vec3(0.0, -0.19, 0.0)], 15)[1..].iter().map(|p| p.truncate() * k).collect::<Vec<_>>();
    let desenho = juntar([rotulo, pintura(&chama(1.0), Mat::Papel, tijolo).mover(0.0, 0.0, 0.004), pintura(&chama(0.55), Mat::Papel, mostarda).mover(0.0, -0.06, 0.008)]);
    // Lixa de riscar nos dois lados compridos.
    let lixa = juntar([0.0f32, 180.0].map(|g| pintura(&[vec2(-0.48, -0.09), vec2(0.48, -0.09), vec2(0.48, 0.09), vec2(-0.48, 0.09)], Mat::Barro, cor::hex(0x4A342B)).mover(0.0, 0.0, z * 0.5 + 0.004).girar_y(g)));
    let gaveta = juntar([
        caixa(0.30, 0.03, z - 0.06, 0.008).mover(0.0, -0.11, 0.0),
        caixa(0.03, 0.22, z - 0.06, 0.008).mover(-0.14, -0.01, 0.0),
        caixa(0.30, 0.22, 0.03, 0.008).mover(0.0, -0.01, z * 0.5 - 0.045),
        caixa(0.30, 0.22, 0.03, 0.008).mover(0.0, -0.01, 0.045 - z * 0.5),
    ])
    .pintar(Mat::Papel, creme * 0.92)
    .mover(-x * 0.5 - 0.05, 0.0, 0.0);
    let mut d = Dado::novo(31);
    let fosforos = juntar((0..5).map(|k| {
        let p = vec3(-x * 0.5 - 0.10 + d.mm(0.03), -0.03 + d.mm(0.02), -0.22 + 0.11 * k as f32);
        let palito = tubo(&[p, p + vec3(0.30, d.mm(0.03), d.mm(0.03))], |_| 0.026, 4, Ponta::Plana).pintar(Mat::Madeira, cor::MADEIRA_CLARA * 1.15);
        palito.com(elipsoide(0.055, 0.042, 0.042, 2).mover_v(p).pintar(Mat::Barro, tijolo))
    }));
    juntar([capa, desenho.girar_x(-90.0).girar_y(4.0).mover(0.03, y * 0.5 + 0.004, 0.0), lixa, gaveta, fosforos]).mover(0.0, y * 0.5, 0.0)
}

/// Regador: dedal de boca para cima, bico de alfinete torto com crivo e alça de arame.
fn regador() -> Malha {
    let agua = disco(0.196, 14).mover(0.0, 0.345, 0.0).pintar(Mat::Louca, cor::hex(0x3E6F7E));
    let cobre = cor::hex(0xC58A55);
    let bico = curva(&[vec3(0.15, 0.11, 0.0), vec3(0.27, 0.17, 0.0), vec3(0.37, 0.34, 0.0), vec3(0.50, 0.44, 0.0)], 7);
    let furos = (0..6).map(|k| if k == 0 { Vec2::ZERO } else { Vec2::from_angle(k as f32 * TAU / 5.0) * 0.050 }).map(|q| pintura(&contorno(5, |_| 0.013), Mat::Barro, cor::hex(0x3A2A20)).girar_x(-90.0).mover(q.x, 0.104 - q.length() * 0.13, q.y));
    let crivo = torno(&[vec2(0.026, 0.0), vec2(0.085, 0.07), vec2(0.088, 0.088), vec2(0.0, 0.10)], 12, 40.0).pintar(Mat::Metal, cobre).com(juntar(furos)).apontar_y((bico[6] - bico[5]).normalize()).mover_v(bico[6]);
    let alca = curva(&[vec3(0.20, 0.40, 0.0), vec3(0.13, 0.60, 0.0), vec3(-0.06, 0.69, 0.0), vec3(-0.26, 0.60, 0.0), vec3(-0.33, 0.38, 0.0), vec3(-0.17, 0.13, 0.0)], 15);
    let pega: Vec<Vec3> = alca[4..9].to_vec();
    juntar([
        dedal(),
        agua,
        tubo(&bico, |t| 0.040 - 0.012 * t, 7, Ponta::Aberta).pintar(Mat::Metal, cobre),
        crivo,
        tubo(&alca, |_| 0.019, 5, Ponta::Redonda).pintar(Mat::Metal, cobre),
        // Lã enrolada na pega, para não gelar a mão.
        tubo(&pega, |t| 0.034 + 0.004 * (t * 40.0).sin(), 6, Ponta::Plana).pintar(Mat::Trico, cor::FELTRO_VERMELHO),
    ])
}
