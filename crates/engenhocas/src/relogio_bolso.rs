//! Relógio de bolso pendurado num galho que envergou com o peso. A chavinha de dar corda virou
//! pêndulo: relógio que se preza tem pêndulo.
use crate::oficina::*;
use forja::prelude::*;

/// Meio do mostrador e raio da caixa. O mostrador olha para +Z.
const MEIO: Vec3 = vec3(-0.26, 1.24, 0.12);
const R: f32 = 0.57;
/// Onde a corrente passa por cima do galho.
const GALHO: Vec3 = vec3(-0.24, 2.30, 0.04);

const OURO: Vec3 = cor::hex(0xF0BE4E);
const ACO_AZUL: Vec3 = cor::hex(0x2B3F63);

/// Ponteiro em folha, apontado para +Y a partir da origem, com contrapeso curto.
fn ponteiro(comp: f32, larg: f32) -> Malha {
    let p = [(0.26, -0.16), (0.30, 0.10), (0.24, 0.45), (1.0, 0.62), (0.45, 0.82), (0.0, 1.0)];
    let borda: Vec<Vec2> = p.iter().map(|&(x, y)| vec2(x * larg, y * comp)).chain(p.iter().rev().skip(1).map(|&(x, y)| vec2(-x * larg, y * comp))).collect();
    chapa(&borda, &[], 0.022, 0.006).com(cilindro(larg * 0.75, 0.03, 0.006, 10).girar_x(90.0).mover(0.0, 0.0, -0.012)).pintar(Mat::Metal, ACO_AZUL * 1.6)
}

/// Mostrador: horas em traço, com as quatro principais dobradas, e a janelinha da lua.
fn mostrador() -> Malha {
    // Os anéis do meio pegam luz: só o centro e a borda, à sombra dos ponteiros e da caixa, assariam
    // o mostrador inteiro de cinza.
    let fundo = torno(&[0.475, 0.415, 0.26, 0.10, 0.0].map(|r| vec2(r, 0.0)), 28, 50.0).girar_x(90.0).pintar(Mat::Louca, cor::hex(0xF8F0DC));
    let traco = |x: f32, r0: f32, r1: f32, meia: f32, h: usize| superficie(1, 1, |u, v| vec3(x + (u - 0.5) * 2.0 * meia, r0 + (r1 - r0) * v, 0.008)).girar_z(-30.0 * h as f32);
    let horas = juntar((0..12).flat_map(|h| if h % 3 == 0 { vec![traco(0.024, 0.320, 0.425, 0.013, h), traco(-0.024, 0.320, 0.425, 0.013, h)] } else { vec![traco(0.0, 0.350, 0.425, 0.013, h)] })).pintar(Mat::Louca, cor::hex(0x33292A));
    let aro = |r: f32, g: f32, c: Vec3| torno(&[vec2(r + g, 0.004), vec2(r + g * 0.7, 0.012), vec2(r - g * 0.7, 0.012), vec2(r - g, 0.004)], 26, 80.0).girar_x(90.0).pintar(Mat::Louca, c);
    // A janela da lua marca a única hora que interessa: a de dormir.
    let y = -0.175;
    let ceu = pinta(0.105, 18).girar_x(90.0).mover(0.0, y, 0.009).pintar(Mat::Louca, cor::hex(0x274B7A));
    let lua = chapa(&crescente(0.062, vec2(0.034, 0.022), 0.050), &[], 0.016, 0.004).mover(-0.012, y, 0.012).pintar(Mat::Louca, cor::hex(0xF3D27A));
    juntar([fundo, horas, aro(0.300, 0.007, cor::hex(0xA8874A)), ceu, lua, aro(0.112, 0.010, OURO).mover(0.0, y, 0.0)])
}

/// Caixa de ouro com o mostrador no fundo, coroa e argola.
fn caixa_ouro() -> Malha {
    let perfil = [(0.0, -0.175), (0.30, -0.160), (0.49, -0.095), (0.555, -0.03), (R, 0.015), (0.555, 0.065), (0.52, 0.105), (0.485, 0.110), (0.470, 0.050)].map(|(x, y)| vec2(x, y));
    let corpo = torno(&perfil, 30, 50.0).girar_x(90.0);
    let friso = rosca(R - 0.006, 0.016, 30, 5).girar_x(90.0).mover(0.0, 0.0, -0.035);
    let gomos = torno(&[vec2(0.0, 0.0), vec2(0.075, 0.0), vec2(0.082, 0.025), vec2(0.082, 0.085), vec2(0.055, 0.115), vec2(0.0, 0.12)], 20, 50.0).deformar(|p| p * Vec3::ONE.lerp(vec3(0.88, 1.0, 0.88), 0.5 + 0.5 * (p.z.atan2(p.x) * 10.0).cos()));
    let coroa = cilindro(0.045, 0.10, 0.01, 10).com(gomos.mover(0.0, 0.07, 0.0)).mover(0.0, R - 0.025, 0.0);
    let argola = rosca(0.125, 0.024, 18, 6).girar_x(90.0).mover(0.0, R + 0.145, 0.0);
    let ouro = juntar([corpo, friso, coroa, argola]).pintar(Mat::Metal, OURO);
    // Nas costas, o brasão da família dentro de um aro: um cogumelo.
    let contorno_ = (0..=8).map(|k| Vec2::from_angle(PI * k as f32 / 8.0) * vec2(0.19, 0.16)).chain([(-0.055, -0.02), (-0.075, -0.17), (0.075, -0.17), (0.055, -0.02)].map(|(x, y)| vec2(x, y)));
    let brasao = chapa(&contorno_.collect::<Vec<_>>(), &[], 0.05, 0.0115).girar_y(180.0).mover(0.0, 0.0, -0.172);
    let costas = brasao.com(rosca(0.33, 0.014, 28, 4).girar_x(90.0).mover(0.0, 0.0, -0.152)).pintar(Mat::Metal, cor::hex(0xFFDE8A));
    // Reflexo do vidro: dois arcos finos no alto, à esquerda, por cima dos ponteiros.
    let brilho = |r: f32, g: f32, a0: f32, a1: f32| superficie(8, 1, |u, v| (Vec2::from_angle((a0 + (a1 - a0) * u).to_radians()) * (r + g * (v - 0.5) * (PI * u).sin().max(0.05))).extend(0.115)).pintar(Mat::Cera, cor::hex(0xFFFDF2));
    juntar([ouro, costas, mostrador().mover(0.0, 0.0, 0.052), ponteiro(0.235, 0.040).girar_z(62.0).mover(0.0, 0.0, 0.072), brilho(0.425, 0.045, 172.0, 112.0), brilho(0.365, 0.020, 158.0, 124.0)])
}

/// Corrente por um caminho: elos ovais, um deitado e um em pé.
fn corrente(pts: &[Vec3], elo: f32) -> Malha {
    let caminho = curva(pts, 40);
    let n = (comprimento(&caminho) / (elo * 1.25)).round() as usize;
    let p = reamostrar(&caminho, n + 1);
    // O elo nasce comprido em Z; gira em volta do próprio comprimento e só então aponta para o próximo.
    juntar((0..n).map(|k| rosca(elo * 0.42, elo * 0.125, 10, 4).escalar(1.0, 1.0, 1.75).girar_z(90.0 * (k % 2) as f32 + 20.0).girar_x(90.0).apontar_y((p[k + 1] - p[k]).normalize()).mover_v((p[k] + p[k + 1]) * 0.5))).pintar(Mat::Metal, OURO)
}

/// Chavinha de dar corda pendurada pelo olhal. A origem é a presilha, embaixo da caixa.
fn pendulo() -> Malha {
    let fio_ = tubo(&[Vec3::Y * 0.02, Vec3::Y * -0.17], |_| 0.014, 5, Ponta::Aberta).pintar(Mat::Corda, cor::FELTRO_VERMELHO);
    let olhal = |x: f32| rosca(0.060, 0.020, 14, 5).girar_x(90.0).mover(x, -0.235, 0.0);
    let haste = torno(&[(0.030, -0.60), (0.046, -0.59), (0.046, -0.53), (0.026, -0.51), (0.026, -0.36), (0.045, -0.345), (0.045, -0.315), (0.026, -0.30), (0.0, -0.29)].map(|(x, y)| vec2(x, y)), 10, 50.0).com(pinta(0.032, 10).girar_x(180.0).mover(0.0, -0.60, 0.0));
    fio_.com(juntar([olhal(0.052), olhal(-0.052), haste]).pintar(Mat::Metal, cor::hex(0xE4E8E8)))
}

pub fn relogio_bolso() -> Modelo {
    // O galho sai do chão à direita, sobe e verga por cima do relógio.
    let galho_ = ramo(&[vec3(0.60, -0.12, -0.10), vec3(0.72, 0.55, -0.14), vec3(0.66, 1.25, -0.12), vec3(0.46, 1.88, -0.06), vec3(0.10, 2.24, 0.01), GALHO - Vec3::Y * 0.06, vec3(-0.56, 2.08, 0.06), vec3(-0.72, 1.86, 0.08)], 0.125, 0.042, 9);
    let raminho = ramo(&[vec3(0.62, 1.42, -0.12), vec3(0.84, 1.62, -0.06), vec3(0.94, 1.88, -0.02)], 0.045, 0.026, 4);
    let verde = |p: Vec3, g: f32, giro: f32, k: f32| folha(0.30 * k, 0.17 * k, 0.3, 40.0, 5).pintar(Mat::Folha, cor::hex(0x7DB346)).dois_lados().vento(|p| p.x * 1.5).girar_z(g).girar_y(giro).mover_v(p);
    let folhas = juntar([
        verde(vec3(0.94, 1.86, -0.02), 40.0, -20.0, 1.0),
        verde(vec3(0.94, 1.86, -0.02), 25.0, 110.0, 0.85),
        verde(vec3(0.93, 1.84, -0.02), 30.0, 220.0, 0.75),
        verde(vec3(-0.72, 1.88, 0.08), -20.0, 200.0, 0.8),
        verde(vec3(-0.71, 1.89, 0.08), 5.0, 100.0, 0.7),
    ]);
    // Sobe da argola, passa por cima do galho e cai atrás, com a barrinha na ponta.
    let alto = MEIO + Vec3::Y * (R + 0.25);
    let fim = vec3(-0.06, 1.72, -0.16);
    let elos = corrente(&[alto, vec3(-0.25, 2.24, 0.14), GALHO + Vec3::Y * 0.05, vec3(-0.18, 2.24, -0.09), vec3(-0.10, 2.02, -0.15), fim], 0.095);
    let barrinha = capsula(vec3(-0.12, 0.0, 0.0), vec3(0.12, 0.0, 0.0), 0.022, 7).girar_z(12.0).mover_v(fim - Vec3::Y * 0.03).pintar(Mat::Metal, OURO);
    let mato = juntar([
        montinho(0.46, 0.18, 6).mover(0.60, 0.0, -0.10),
        samambaia(0.80, 8, 3).girar_y(-35.0).mover(0.86, 0.0, 0.0),
        samambaia(0.70, 8, 7).girar_y(95.0).mover(0.52, 0.0, -0.42),
        seixo(vec3(0.38, 0.24, 0.30), 5).mover(-0.60, 0.05, -0.16),
        seixo(vec3(0.24, 0.16, 0.20), 9).mover(-0.82, 0.04, 0.02),
        capim(8, 0.40, 3).mover(-0.70, 0.0, -0.32),
        cogu(0.125, cor::COGUMELO_VERMELHO * 1.1, 5, [8.0, 0.0, -10.0], vec3(0.28, 0.20, 0.26)),
        cogu(0.085, cor::COGUMELO_VERMELHO * 1.15, 4, [12.0, 60.0, 8.0], vec3(0.44, 0.13, 0.34)),
    ]);
    let presilha = MEIO - Vec3::Y * (R + 0.01);
    let alca = rosca(0.030, 0.012, 10, 5).girar_x(90.0).mover_v(presilha).pintar(Mat::Metal, OURO);
    Modelo::novo("relogio_bolso", juntar([galho_, raminho, folhas, elos, barrinha, mato, alca, caixa_ouro().mover_v(MEIO)]))
        .parte("ponteiro", ponteiro(0.385, 0.036).girar_z(-52.0), MEIO + Vec3::Z * 0.094, Vec3::Z)
        .parte("pendulo", pendulo(), presilha - Vec3::Y * 0.025, Vec3::Z)
        .ocupa(0.60, -0.10, 0.45)
        .ocupa(-0.26, 0.10, 0.45)
        .acabar(1.0, 0.4)
}
