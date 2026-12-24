//! Cesto de subir coisa: mastro de forquilha viva, roldana feita de ioiô e guincho de carretel.
use crate::oficina::*;
use forja::prelude::*;

/// Eixo do ioiô e raio do sulco por onde a corda passa.
const EIXO: Vec3 = vec3(0.0, 3.60, 0.12);
const SULCO: f32 = 0.27;
/// Ponta da corda, de onde o cesto pende.
const NO: Vec3 = vec3(0.0, 2.15, EIXO.z + SULCO);
/// Tambor do guincho, atrás do mastro.
const GUINCHO: Vec3 = vec3(0.0, 0.44, -1.46);
/// O mastro recua para o cesto descer na frente; isto recentra o conjunto.
const DESLOCA: Vec3 = vec3(0.0, 0.0, 0.42);

const VIVA: Vec3 = cor::hex(0xC4392B);

/// Tronco que se debruça para a frente e abre em dois dentes, um de cada lado do ioiô.
fn mastro() -> Malha {
    let tronco = ramo(&[vec3(0.02, -0.15, -0.60), vec3(-0.07, 0.80, -0.74), vec3(0.06, 1.75, -0.64), vec3(0.0, 2.48, -0.36), vec3(-0.24, 2.98, -0.10), vec3(-0.40, 3.45, 0.10), vec3(-0.46, 4.16, 0.20)], 0.205, 0.092, 5);
    let braco = ramo(&[vec3(0.0, 2.28, -0.44), vec3(0.04, 2.60, -0.29), vec3(0.28, 3.02, -0.06), vec3(0.41, 3.45, 0.11), vec3(0.45, 3.92, 0.16)], 0.160, 0.088, 8);
    let broto = ramo(&[vec3(-0.43, 3.80, 0.14), vec3(-0.60, 3.95, 0.24), vec3(-0.68, 4.14, 0.28)], 0.045, 0.028, 3);
    let verde = |g: f32, giro: f32, k: f32| folha(0.30 * k, 0.17 * k, 0.3, 40.0, 5).pintar(Mat::Folha, cor::hex(0x7DB346)).dois_lados().vento(|p| p.x * 1.5).girar_z(g).girar_y(giro).mover(-0.68, 4.12, 0.28);
    let volta = |y: f32, z: f32, r: f32, g: f32, c: Vec3| enrolado(r, 3, 0.024, 13, c).girar_x(g).mover(0.0, y, z);
    juntar([tronco, braco, broto, verde(45.0, 210.0, 1.0), verde(15.0, 110.0, 0.85), verde(30.0, -40.0, 0.7), volta(2.33, -0.43, 0.205, 22.0, cor::LINHA), volta(0.62, -0.72, 0.236, -6.0, VIVA)])
}

/// Ioiô girando em X: duas metades de madeira pintada com uma estrela, e a corda no vão.
fn ioio() -> Malha {
    let casca = [(0.0, 0.045), (0.37, 0.045), (0.42, 0.10), (0.405, 0.165), (0.31, 0.215), (0.0, 0.225)].map(|(x, y)| vec2(x, y));
    let anel = [(0.300, 0.205), (0.290, 0.235), (0.235, 0.240), (0.225, 0.215)].map(|(x, y)| vec2(x, y));
    let estrela: Vec<Vec2> = (0..10).map(|k| Vec2::from_angle(TAU * k as f32 / 10.0) * if k % 2 == 0 { 0.205 } else { 0.095 }).collect();
    let metade = juntar([
        torno(&casca, 22, 50.0).pintar(Mat::MadeiraPintada, VIVA),
        torno(&anel, 22, 50.0).pintar(Mat::MadeiraPintada, cor::hex(0xF1E4C8)),
        chapa(&estrela, &[], 0.05, 0.0115).girar_x(-90.0).mover(0.0, 0.232, 0.0).pintar(Mat::MadeiraPintada, cor::hex(0xEDB13A)),
    ]);
    let corda = torno(&[vec2(0.20, -0.05), vec2(SULCO, -0.045), vec2(SULCO + 0.02, 0.0), vec2(SULCO, 0.045), vec2(0.20, 0.05)], 20, 80.0).trocar_uv().pintar(Mat::Corda, cor::LINHO);
    juntar([metade.clone(), metade.girar_x(180.0), corda]).girar_z(-90.0)
}

/// Carretel deitado que recolhe a corda, com cavaletes de graveto e manivela de palito.
fn guincho() -> Malha {
    let rolo = carretel(0.31, 0.60, cor::hex(0xE0BE8A), cor::LINHO, 0.5).mover(0.0, -0.30, 0.0).girar_z(90.0);
    let eixo = capsula(Vec3::X * -0.68, Vec3::X * 0.60, 0.050, 8).pintar(Mat::Madeira, cor::hex(0xE6C592));
    let pau = |s: f32, z: f32, k: u64| graveto(vec3(s * (0.47 + 0.035 * z.signum()), -0.50, z), vec3(s * (0.47 - 0.02 * z.signum()), 0.24, -z * 0.55), 0.052, k);
    let no = |s: f32| enrolado(0.075, 2, 0.022, 9, VIVA).girar_z(90.0).mover(s * 0.47, 0.02, 0.0);
    let braco = palito(0.50, 0.13, 0.06, cor::hex(0xD9B27C), 5).mover(0.17, 0.0, 0.0).girar_z(90.0).girar_x(-38.0).mover(-0.63, 0.0, 0.0);
    let ponta = Quat::from_rotation_x(-38.0f32.to_radians()) * vec3(0.0, 0.35, 0.0) + Vec3::NEG_X * 0.63;
    let punho = capsula(ponta + Vec3::X * 0.06, ponta - Vec3::X * 0.24, 0.048, 8).pintar(Mat::MadeiraPintada, cor::hex(0x3F7FA8));
    juntar([rolo, eixo, pau(1.0, 0.30, 1), pau(1.0, -0.30, 2), pau(-1.0, 0.30, 3), pau(-1.0, -0.30, 4), no(1.0), no(-1.0), braco, punho]).mover_v(GUINCHO)
}

/// Cesto pendurado por quatro cordas. A origem é o nó.
fn cesto_cheio() -> Malha {
    let (r, alt, fundo) = (0.45, 0.42, -1.20);
    let boca = fundo + alt;
    let corda = |k: usize| {
        let d = Vec2::from_angle(TAU * (k as f32 + 0.5) / 4.0);
        let em = |q: f32, y: f32| vec3(d.x * q, y, d.y * q);
        tubo(&[Vec3::ZERO, em(0.20, boca * 0.48), em(r - 0.02, boca + 0.03), em(r + 0.04, boca - 0.08)], |_| 0.022, 5, Ponta::Aberta).pintar(Mat::Corda, cor::LINHO)
    };
    let argola = rosca(0.075, 0.020, 12, 6).girar_x(90.0).mover(0.0, 0.05, 0.0).pintar(Mat::Metal, cor::hex(0xE4E8E8));
    let no = enrolado(0.030, 3, 0.022, 9, cor::LINHO).mover(0.0, -0.07, 0.0);
    let dentro = juntar([
        cogu(0.215, cor::COGUMELO_VERMELHO * 1.1, 6, [14.0, 20.0, 16.0], vec3(-0.16, boca + 0.13, 0.06)),
        cogu(0.170, cor::hex(0xD9702B), 0, [-100.0, 40.0, 0.0], vec3(0.15, boca + 0.09, 0.0)),
        noz(0.125, 12, cor::hex(0xA9713A)).girar_x(74.0).girar_y(30.0).mover(0.04, boca + 0.06, -0.21),
        noz(0.115, 12, cor::hex(0xB57A3E)).girar_x(100.0).girar_y(-50.0).mover(0.13, boca + 0.05, 0.24),
    ]);
    juntar((0..4).map(corda)).com(juntar([argola, no, dentro, cesto(r, alt, 20, cor::hex(0xC99A55)).mover(0.0, fundo, 0.0)]))
}

/// Rodela de tronco onde o cesto pousa.
fn pouso() -> Malha {
    let r = 0.68;
    let casca = tubo(&[Vec3::Y * -0.08, Vec3::Y * 0.11], |_| r, 22, Ponta::Aberta).tremer(0.03, 3.0, 2).pintar(Mat::Casca, cor::CASCA * 1.3);
    let topo = rodela(r * 1.01, 22, cor::hex(0xD9B27C)).mover(0.0, 0.11, 0.0).tremer(0.03, 3.0, 2);
    let beira = cilindro(r + 0.10, 0.04, 0.01, 18).mover(0.0, -0.03, 0.0);
    juntar([casca, topo, musgo_em(&beira, 6, 0.17, 4, |p, _| p.x.hypot(p.z) > r)]).mover(NO.x, 0.0, NO.z)
}

pub fn cesto_roldana() -> Modelo {
    // A corda desce reta para o cesto e, por trás, tangencia o ioiô e o tambor.
    let n = (GUINCHO - EIXO).normalize().cross(Vec3::X);
    let corda = |a: Vec3, b: Vec3| tubo(&[a, b], |_| 0.032, 6, Ponta::Aberta).pintar(Mat::Corda, cor::LINHO);
    let cordas = juntar([corda(EIXO + Vec3::Z * SULCO, NO + Vec3::Y * 0.10), corda(EIXO + n * SULCO, GUINCHO + n * 0.23)]);
    let pino = capsula(EIXO - Vec3::X * 0.66, EIXO + Vec3::X * 0.62, 0.042, 8).pintar(Mat::Metal, cor::hex(0xE4E8E8)).com(esfera(0.095, 4).mover_v(EIXO - Vec3::X * 0.66).pintar(Mat::Louca, cor::hex(0xEDB13A)));
    // Dois estais de barbante seguram o mastro de lado.
    let estai = |s: f32| {
        let (a, b) = (vec3(s * 0.12, 2.36, -0.42), vec3(s * 1.18, 0.10, -0.98));
        let estaca = graveto(b + vec3(-s * 0.06, -0.16, 0.03), b + vec3(s * 0.07, 0.17, -0.03), 0.045, 9);
        juntar([tubo(&pendurada(a, b, 0.05, 6), |_| 0.020, 5, Ponta::Aberta).pintar(Mat::Corda, cor::LINHO), estaca, enrolado(0.050, 2, 0.017, 8, cor::LINHO).mover_v(b)])
    };
    let m = juntar([mastro(), montinho(0.56, 0.20, 11).mover(0.02, 0.0, -0.62), cordas, pino, estai(1.0), estai(-1.0), guincho(), pouso()]);
    Modelo::novo("cesto_roldana", m.mover_v(DESLOCA))
        .parte("roldana", ioio(), EIXO + DESLOCA, Vec3::X)
        .parte("cesto", cesto_cheio(), NO + DESLOCA, Vec3::Z)
        .ponto("entrega", vec3(NO.x, 0.0, NO.z + 1.15) + DESLOCA, 180.0)
        .ocupa(0.0, -0.62 + DESLOCA.z, 0.50)
        .ocupa(NO.x, NO.z + DESLOCA.z, 0.70)
        .ocupa(0.0, GUINCHO.z + DESLOCA.z, 0.55)
        .acabar(0.8, 0.5)
}
