//! Estilingue fincado no chão: forquilha, elástico de escritório e a etiqueta de couro de uma calça.
use crate::oficina::*;
use forja::prelude::*;

const BORRACHA: Vec3 = cor::hex(0xD98A5E);
/// Onde o elástico prende em cada ponta e o meio entre elas, que é o pivô da parte móvel.
const PONTA: Vec3 = vec3(0.535, 1.70, 0.0);
const PIVO: Vec3 = vec3(0.0, 1.70, 0.0);

fn forquilha() -> Malha {
    let tronco = ramo(&[vec3(0.03, -0.12, 0.0), vec3(-0.03, 0.45, 0.02), vec3(-0.02, 0.92, 0.0), vec3(-0.30, 1.28, 0.0), vec3(-0.535, 1.62, 0.0), vec3(-0.60, 2.02, 0.01)], 0.190, 0.100, 4);
    // Nasce por dentro do tronco e sobe rente a ele antes de abrir, para a emenda não virar uma manga.
    let braco = ramo(&[vec3(-0.01, 0.28, 0.01), vec3(0.02, 0.62, 0.01), vec3(0.06, 0.88, 0.0), vec3(0.17, 1.09, 0.0), vec3(0.36, 1.32, -0.01), vec3(0.52, 1.60, 0.0), vec3(0.58, 1.94, 0.0)], 0.138, 0.110, 7);
    // Descascado a canivete do pé até as amarras; `uv.x` é a distância ao longo do galho, igual no anel todo.
    let descascar = |m: Malha, de: f32, ate: f32| m.cada(|v| if (de..ate).contains(&v.uv.x) && v.mat == Mat::Casca { (v.mat, v.cor) = (Mat::Madeira, cor::hex(0xD0A468)) });
    let broto = ramo(&[vec3(-0.50, 1.60, 0.0), vec3(-0.70, 1.72, 0.08), vec3(-0.80, 1.92, 0.12)], 0.045, 0.028, 3);
    let folha_viva = |g: f32, giro: f32, c: f32| folha(0.27 * c, 0.15 * c, 0.3, 40.0, 6).pintar(Mat::Folha, cor::hex(0x7DB346)).dois_lados().vento(|p| p.x * 1.5).girar_z(g).girar_y(giro).mover(-0.80, 1.90, 0.12);
    juntar([descascar(tronco, 0.45, 1.95), descascar(braco, 0.0, 1.55), broto, folha_viva(48.0, 200.0, 1.0), folha_viva(20.0, 100.0, 0.85), folha_viva(35.0, -40.0, 0.7)])
}

/// Elástico, couro e a bolota já no ponto. Em repouso está meio esticado para trás.
fn elastico() -> Malha {
    let bolsa = vec3(0.0, -0.40, -0.86);
    let recuo = bolsa.normalize();
    // Tira chata de borracha de cada ponta até o ilhós do couro.
    let tira = |s: f32| {
        let (a, b) = (vec3(s * PONTA.x, 0.0, 0.0), bolsa + vec3(s * 0.165, 0.0, 0.0) - recuo * 0.02);
        let d = b - a;
        caixa(d.length() + 0.06, 0.115, 0.030, 0.012).refinar(0.4).girar(Quat::from_rotation_arc(Vec3::X, d.normalize())).mover_v((a + b) * 0.5).pintar(Mat::Barro, BORRACHA)
    };
    // Etiqueta de calça, com o pespunte de fábrica, abraçando a bolota.
    let borda = arredondar(&[vec2(-0.20, -0.145), vec2(0.20, -0.145), vec2(0.20, 0.145), vec2(-0.20, 0.145)], 0.05, 3, true);
    let couro = chapa(&borda, &[], 0.040, 0.014).pintar(Mat::Couro, cor::hex(0xB8743C)).refinar(0.09);
    let mut volta: Vec<Vec3> = arredondar(&[vec2(-0.165, -0.110), vec2(0.165, -0.110), vec2(0.165, 0.110), vec2(-0.165, 0.110)], 0.035, 2, true).iter().map(|p| p.extend(0.020)).collect();
    volta.push(volta[0]);
    let p = reamostrar(&volta, 33);
    let pontos = juntar((0..16).map(|k| pontinho(p[k * 2], p[k * 2].lerp(p[k * 2 + 1], 1.3), Vec3::Z, 0.011))).cor(cor::hex(0xF1D9A0));
    let ilhos = |s: f32| rosca(0.034, 0.012, 12, 5).girar_x(90.0).mover(s * 0.165, 0.0, 0.022).pintar(Mat::Metal, cor::hex(0xE0935A));
    let concha = juntar([couro, pontos, ilhos(1.0), ilhos(-1.0)]).deformar(|p| p + Vec3::NEG_Z * 3.4 * p.x * p.x);
    let bala = noz(0.125, 14, cor::hex(0xA9713A)).girar_z(90.0).mover(0.0, 0.0, -0.095);
    // O lado bordado do couro fica para trás, virado para quem puxa.
    let olha = olhar(recuo, Vec3::Y);
    juntar([tira(1.0), tira(-1.0), concha.com(bala).girar(olha).mover_v(bolsa + recuo * 0.055)])
}

/// Alvo de treino: rodela de galho pintada, já com duas marcas.
fn alvo() -> Malha {
    let r = 0.33;
    let casca = tubo(&[Vec3::ZERO, Vec3::Y * 0.10], |_| r, 22, Ponta::Aberta).tremer(0.018, 5.0, 2).pintar(Mat::Casca, cor::CASCA * 1.3);
    let faixa = |q: f32, y: f32, m: Mat, c: Vec3| pinta(r * q, 22).mover(0.0, y, 0.0).tremer(0.010, 9.0, 5).pintar(m, c).cada(|v| v.uv = vec2(v.p.x, v.p.z) / r * 0.445 + 0.5);
    let cara = juntar([faixa(1.0, 0.10, Mat::Corte, cor::hex(0xE3BE8A)), faixa(0.80, 0.108, Mat::MadeiraPintada, cor::hex(0xC23B2C)), faixa(0.55, 0.116, Mat::MadeiraPintada, cor::hex(0xF1E4C8)), faixa(0.28, 0.124, Mat::MadeiraPintada, cor::hex(0xC23B2C))]);
    let marca = |x: f32, z: f32| pinta(0.032, 7).mover(x, 0.130, z).pintar(Mat::Barro, cor::hex(0x3D2A20));
    juntar([casca, rodela(r, 22, cor::hex(0xC9A06C)).girar_x(180.0), cara, marca(0.12, 0.05), marca(-0.03, -0.17)]).girar_x(90.0)
}

pub fn estilingue() -> Modelo {
    let amarra = |s: f32| {
        let volta = |g: f32, y: f32| enrolado(0.128, 2, 0.021, 13, cor::FELTRO_VERMELHO).girar_z(g).mover(0.0, y, 0.0);
        juntar([volta(5.0, 0.07), volta(-6.0, -0.075), caixa(0.10, 0.20, 0.034, 0.012).mover(0.0, 0.0, -0.118).pintar(Mat::Barro, BORRACHA)]).girar_z(s * -10.0).mover(s * (PONTA.x + 0.012), PONTA.y, 0.0)
    };
    // Munição do lado de quem atira.
    let mut d = Dado::novo(3);
    let monte = juntar([(0.0, 0.0, 0.0), (0.25, 0.0, 0.06), (0.10, 0.0, 0.24), (-0.18, 0.0, 0.20), (0.02, 0.18, 0.12), (0.42, 0.0, 0.26)].map(|(x, y, z)| noz(0.115 * d.entre(0.92, 1.08), 12, cor::variar(cor::hex(0xA9713A), &mut d, 0.12)).girar_x(d.entre(60.0, 115.0)).girar_y(d.f() * 360.0).mover(x, y + 0.115, z))).mover(-0.98, 0.0, -0.66);
    let base = montinho(0.52, 0.17, 5);
    // A rodela pisa no montinho e encosta a beirada no tronco.
    let alvo = alvo().girar_z(8.0).girar_x(-22.0).mover(0.0, 0.33, 0.29).girar_y(16.0);
    let m = juntar([forquilha(), amarra(1.0), amarra(-1.0), base, monte, alvo]);
    Modelo::novo("estilingue", m)
        .parte("elastico", elastico(), PIVO, Vec3::X)
        .ponto("posto1", vec3(0.0, 0.0, -1.55), 0.0)
        .ocupa(0.0, 0.0, 0.62)
        .ocupa(-0.90, -0.50, 0.35)
        .acabar(0.35, 0.5)
}
