//! Beira de caminho: cerca de fósforos (2,4 u), placa de três setas (2,3 u) e poste de vela (1,5 u).
//! Materiais: fósforo, linha, graveto, tábua pintada, botão, tampinha de garrafa e cera.
//! História: alguém sentou na cerca e partiu um palito, um botão costurado no alto da placa faz par de sol
//! com a lua da tábua de baixo, e o botão de nácar atrás da vela faz de refletor.
//! Nada de chapéu nem vermelho no alto de um poste: de longe, é pelo gorro que se acha gnomo.
use crate::achados::{botaozinho, tampinha};
use crate::oficina::*;
use forja::prelude::*;

const GRAVETO: Vec3 = cor::hex(0x8A6A4A);

// ---------- cerca ----------

/// Fósforo sem cabeça, de `a` até `b`.
fn vareta(a: Vec3, b: Vec3, semente: u64) -> Malha {
    haste(0.080, a.distance(b), cor::hex(0xCDA874), semente).apontar_y(b - a).mover_v(a)
}

/// Linha em X que prende a estaca, em `p`, à travessa logo atrás.
fn linhada(p: Vec3) -> Malha {
    juntar([-0.75f32, 0.75].map(|tomba| {
        let volta: Vec<Vec3> = (0..=7).map(|k| (TAU * k as f32 / 7.0).sin_cos()).map(|(s, c)| p + vec3(c * 0.070, c * 0.070 * tomba, s * 0.102 - 0.040)).collect();
        tubo(&volta, |_| 0.015, 3, Ponta::Aberta)
    }))
    .pintar(Mat::Corda, cor::LINHA)
}

/// Lance de cerca. Nas duas pontas as travessas chegam a x = ±1,2 na mesma altura, para emendar no próximo.
pub fn cerca_fosforo() -> Modelo {
    const MEIA: f32 = 1.2;
    const TRAVESSAS: [f32; 2] = [0.30, 0.62];
    const Z: f32 = -0.080;
    let mut m = Malha::nova();
    for (k, (y, emenda, sobe)) in [(TRAVESSAS[0], 0.24, 0.025), (TRAVESSAS[1], -0.26, -0.035)].into_iter().enumerate() {
        let s = 20 + 2 * k as u64;
        m.somar(vareta(vec3(-MEIA, y, Z), vec3(emenda + 0.13, y + sobe, Z), s));
        m.somar(vareta(vec3(emenda - 0.13, y + sobe, Z - 0.075), vec3(MEIA, y, Z), s + 1));
    }
    // Onde pisa, altura, tombo e se está queimado.
    for (k, (x, h, tomba, queimado)) in [(-1.00f32, 0.84, 0.05, false), (-0.60, 0.95, -0.05, true), (-0.19, 0.80, 0.04, false), (0.21, 0.92, -0.06, false), (1.01, 0.88, 0.04, true)].into_iter().enumerate() {
        let (pe, topo) = (vec3(x, -0.14, 0.0), vec3(x + tomba, h, 0.02));
        m.somar(palito(pe, topo, queimado, 30 + k as u64));
        for y in TRAVESSAS {
            m.somar(linhada(pe.lerp(topo, (y + 0.14) / (h + 0.14))));
        }
    }
    // O que quebrou: o toco em pé, e a outra metade pendurada pela lasca.
    let (pe, quebra) = (vec3(0.63, -0.14, 0.0), vec3(0.60, 0.52, 0.0));
    m.somar(vareta(pe, quebra, 40)).somar(palito(quebra + vec3(0.0, 0.02, 0.03), vec3(0.83, 0.06, 0.20), false, 41)).somar(linhada(vec3(0.61, TRAVESSAS[0], 0.0)));
    for (dx, sobe) in [(-0.022, 0.09), (0.018, 0.06)] {
        m.somar(tubo(&[quebra + vec3(dx, -0.03, 0.0), quebra + vec3(dx * 1.4, sobe, 0.01)], |t| 0.020 * (1.0 - t * 0.9), 4, Ponta::Aberta).pintar(Mat::Madeira, cor::hex(0xEBD0A0)));
    }
    // A madeira empenou no sereno, menos nas emendas.
    let m = m.deformar(|p| p + ruido_vec(vec3(p.x * 1.6, p.y * 1.2, 0.0), 7) * vec3(0.03, 0.035, 0.05) * (1.0 - (p.x / MEIA).powi(2)).max(0.0));
    let m = sujar_pe(curtir(m, 0.40, 6), 0.16);
    Modelo::novo("cerca_fosforo", m).ocupa(-0.9, 0.0, 0.16).ocupa(-0.3, 0.0, 0.16).ocupa(0.3, 0.0, 0.16).ocupa(0.9, 0.0, 0.16).acabar(0.5, 0.4)
}

// ---------- placa ----------

/// Azul da tábua da lua e da linha do botão.
const NOITE: Vec3 = cor::hex(0x3B4468);

/// Tábua em seta apontando para +X, com o desenho pintado nos dois lados, longe do poste.
fn seta(comp: f32, alt: f32, (mat, cor_tabua): (Mat, Vec3), desenho: Malha, semente: u64) -> Malha {
    const ESP: f32 = 0.050;
    let mut d = Dado::novo(semente);
    let (x, y) = (comp * 0.5, alt * 0.5);
    let borda = [(-x, -y), (0.0, -y * 1.04), (x - alt * 0.62, -y * 0.96), (x, 0.0), (x - alt * 0.58, y * 1.02), (-0.05, y * 0.94), (-x, y), (-x + alt * 0.24, y * 0.25), (-x + alt * 0.10, -y * 0.2)].map(|(a, b)| vec2(a + d.mm(0.018), b + d.mm(0.014)));
    let onde = -x * 0.46;
    let frente = desenho.clone().mover(onde, 0.0, ESP * 0.5 + 0.009);
    let verso = desenho.mover(-onde, 0.0, ESP * 0.5 + 0.009).girar_y(180.0);
    // No corte da tábua não tem tinta.
    let madeira = chapa(&borda, &[], ESP, 0.011).pintar(mat, cor_tabua).cada(|v| if v.n.z.abs() < 0.5 { (v.mat, v.cor) = (Mat::Madeira, cor::MADEIRA) });
    juntar([curtir(madeira, 0.45, semente as u32), frente, verso])
}

fn cogumelo_pintado() -> Malha {
    let creme = cor::hex(0xE9DCBE);
    let pe = mancha(&[vec2(-0.032, -0.085), vec2(0.036, -0.088), vec2(0.026, 0.0), vec2(-0.024, 0.0)]).pintar(Mat::Barro, creme);
    let chapeu = mancha(&[arco(vec2(0.0, -0.008), vec2(0.105, 0.100), 0.0, 180.0, 9), vec![vec2(-0.05, -0.024), vec2(0.05, -0.024)]].concat()).mover(0.0, 0.0, 0.004).pintar(Mat::Barro, cor::FELTRO_VERMELHO);
    let pontos = juntar([(-0.052, 0.030, 0.018), (0.008, 0.056, 0.021), (0.060, 0.024, 0.015)].map(|(x, y, r)| pinta(r, 7).mover(x, y, 0.008))).pintar(Mat::Barro, creme);
    juntar([pe, chapeu, pontos])
}

fn machado_pintado() -> Malha {
    let cabo = traco(&[vec2(0.004, -0.115), vec2(-0.004, 0.0), vec2(0.004, 0.112)], 0.030).pintar(Mat::Barro, cor::hex(0xE0AC64));
    // Lâmina de barba: nasce fina no cabo e abre no fio.
    let lamina = mancha(&[vec2(0.026, 0.040), vec2(0.026, 0.092), vec2(-0.040, 0.092), vec2(-0.105, 0.128), vec2(-0.132, 0.070), vec2(-0.128, 0.008), vec2(-0.104, -0.042), vec2(-0.045, 0.040)]);
    cabo.com(lamina.mover(0.0, 0.0, 0.004).pintar(Mat::Barro, cor::hex(0xEDE8DA))).girar_z(-28.0).mover(0.030, -0.012, 0.0)
}

fn lua_pintada() -> Malha {
    let lua = [arco(Vec2::ZERO, Vec2::splat(0.105), 50.0, 310.0, 12), arco(vec2(0.052, 0.0), Vec2::splat(0.082), 290.0, 70.0, 8)].concat();
    let estrela = |r: f32| mancha(&contorno(10, |a| r * if (a / TAU * 10.0).round() as i32 % 2 == 0 { 1.0 } else { 0.42 })).girar_z(18.0);
    juntar([mancha(&lua).mover(-0.02, 0.0, 0.0), estrela(0.036).mover(0.070, 0.036, 0.0), estrela(0.026).mover(0.105, -0.052, 0.0)]).pintar(Mat::Barro, cor::hex(0xEBC765))
}

/// Botão de quatro furos no plano XY, costurado num poste de 0,06 u de raio que passa em pé, encostado atrás dele.
fn botao_costurado(r: f32, c: Vec3) -> Malha {
    let f = r * 0.20;
    // Um fio só: cruza na frente, de furo a furo, e abraça o poste em cima e embaixo.
    let volta = |y: f32| [(f, 0.020), (0.085, -0.045), (0.062, -0.135), (-0.062, -0.135), (-0.085, -0.045), (-f, 0.020)].map(|(x, z)| vec3(x, y, z));
    let linha = [&volta(f)[..], &volta(-f), &[vec3(f, f, 0.028)]].concat();
    botaozinho(r, 4, c).com(tubo(&linha, |_| 0.013, 5, Ponta::Redonda).pintar(Mat::Corda, NOITE))
}

/// Placa: um graveto com três setas pintadas (cogumelo, machado e lua), cada uma torta para um lado.
pub fn placa() -> Modelo {
    // A ponta acaba atrás do botão.
    let poste = curva(&[vec3(0.02, -0.18, 0.0), vec3(0.06, 0.52, 0.02), vec3(-0.03, 1.20, -0.02), vec3(0.04, 2.13, 0.01)], 24);
    let eixo = |y: f32| *poste.iter().min_by(|a, b| (a.y - y).abs().total_cmp(&(b.y - y).abs())).unwrap();
    let mut m = sujar_pe(galho(&[poste[0], poste[8], poste[16], poste[23]], 0.085, 0.056, 2, 14).cor(GRAVETO), 0.35);
    let crua = (Mat::Madeira, cor::MADEIRA_CLARA);
    let azul = (Mat::MadeiraPintada, cor::hex(0x4F7A80));
    let noite = (Mat::MadeiraPintada, NOITE);
    // A tábua da lua perdeu o prego: três voltas de barbante abraçam a tábua e o poste atrás dela.
    let volta = [(-0.155, 0.036), (0.155, 0.036), (0.155, -0.036), (0.055, -0.175), (-0.055, -0.175), (-0.155, -0.036)];
    let laco: Vec<Vec3> = (0..=18).map(|k| (k as f32, volta[k % 6])).map(|(k, (y, z))| vec3(0.0065 * k - 0.028, y, z)).collect();
    let laco = tubo(&laco, |_| 0.015, 5, Ponta::Redonda).pintar(Mat::Corda, cor::LINHO);
    let pregada = |tabua: Malha, frente: f32| tabua.com(prego(0.026).girar_x(90.0 * frente).mover(-0.05, 0.02, 0.030 * frente)).mover(0.10, 0.0, 0.092 * frente);
    // Altura, para que lado aponta, tombo e tábua. A que aponta para trás também fica na frente do poste.
    let setas = [
        (1.58, 12.0, 5.0, pregada(seta(0.98, 0.29, crua, cogumelo_pintado(), 1), 1.0)),
        (1.20, 160.0, -4.0, pregada(seta(0.92, 0.29, azul, machado_pintado(), 2), -1.0)),
        (0.83, -32.0, -9.0, seta(0.88, 0.28, noite, lua_pintada(), 3).com(laco).mover(-0.03, 0.0, 0.092)),
    ];
    for (y, giro, tomba, tabua) in setas {
        m.somar(tabua.girar_z(tomba).girar_y(giro).mover_v(eixo(y)));
    }
    m.somar(botao_costurado(0.22, cor::hex(0xC9A25E)).girar_z(8.0).girar_x(-16.0).mover_v(eixo(2.0) + vec3(0.0, 0.04, 0.085)));
    let pedras = juntar([calhau(vec3(0.30, 0.22, 0.26), 61).mover(0.17, 0.0, 0.10), seixo(vec3(0.24, 0.18, 0.20), 62).mover(-0.13, 0.0, 0.13), seixo(vec3(0.20, 0.15, 0.22), 63).mover(-0.03, 0.0, -0.17)]);
    let musgo = musgo_em(&pedras, 4, 0.080, 4, |_, _| true);
    m.somar(pedras).somar(musgo);
    Modelo::novo("placa", m).ocupa(0.03, 0.0, 0.24).acabar(0.35, 0.6)
}

// ---------- poste de vela ----------

/// Vela num prato de tampinha, em cima de uma forquilha. O botão de trás reflete a luz para o caminho.
pub fn poste_vela() -> Modelo {
    const PRATO: f32 = 1.12;
    const R: f32 = 0.225;
    let no = vec3(0.03, 0.82, 0.0);
    let mut m = sujar_pe(galho(&[vec3(-0.03, -0.16, 0.02), vec3(0.05, 0.42, -0.02), no], 0.060, 0.046, 1, 9).cor(GRAVETO), 0.30);
    // Quatro pontas de galho sobem pelo lado de fora da tampinha.
    for (g, sobe) in [(35.0f32, 0.09), (128.0, 0.05), (222.0, 0.11), (310.0, 0.07)] {
        let (s, c) = g.to_radians().sin_cos();
        let fora = vec3(s, 0.0, c);
        m.somar(tubo(&curva(&[no, no + fora * 0.12 + Vec3::Y * 0.12, vec3(0.0, PRATO, 0.0) + fora * (R + 0.012), vec3(0.0, PRATO + sobe, 0.0) + fora * (R + 0.030)], 6), |t| 0.032 - 0.014 * t, 5, Ponta::Redonda).pintar(Mat::Casca, GRAVETO));
    }
    let h = R * 0.42;
    m.somar(tampinha(R, cor::hex(0x3F6E86), cor::hex(0xBFB79F)).girar_x(180.0).girar_z(-2.0).mover(0.0, PRATO + h, 0.0));
    m.somar(vela(0.078, 0.17, cor::hex(0xEFE2C0), None, 12).mover(0.02, PRATO + 0.008, 0.04));
    m.somar(botaozinho(0.160, 4, cor::hex(0xD9D2C4)).girar_x(-9.0).girar_y(8.0).mover(0.0, PRATO + 0.160, -0.105));
    m.somar(enrolado(no - Vec3::Y * 0.03, no + Vec3::Y * 0.05, 0.052, 3.0, 0.014));
    let pedras = juntar([seixo(vec3(0.20, 0.15, 0.18), 71).mover(0.10, 0.0, 0.08), seixo(vec3(0.17, 0.13, 0.15), 72).mover(-0.13, 0.0, 0.03)]);
    let musgo = musgo_em(&pedras, 1, 0.07, 4, |_, _| true);
    m.somar(pedras).somar(musgo);
    Modelo::novo("poste_vela", m).luz(vec3(0.02, PRATO + 0.29, 0.06), cor::hex(0xFFA850), 5.0, 2.0, 0.7).ocupa(0.0, 0.0, 0.20).acabar(0.4, 0.4)
}
