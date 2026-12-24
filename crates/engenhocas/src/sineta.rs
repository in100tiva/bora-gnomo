//! Sineta: campainha velha de bicicleta pendurada num arco de galhos, com corda de puxar.
use crate::oficina::*;
use forja::prelude::*;

/// Gancho onde o sino balança.
const GANCHO: Vec3 = vec3(0.0, 1.86, 0.0);

/// Dois galhos vergados que se cruzam no alto, com escoras para não tombar. O vão fica livre: sino e
/// corda balançam por ele, para a frente e para trás.
fn arco() -> Malha {
    let perna = |s: f32, z: f32, semente: u64| ramo(&[vec3(s * 0.80, -0.10, z * 0.4), vec3(s * 0.84, 0.55, z * 0.5), vec3(s * 0.72, 1.25, z), vec3(s * 0.36, 1.83, z), vec3(s * -0.12, 2.06, z), vec3(s * -0.52, 2.13, z * 1.2)], 0.105, 0.058, semente);
    let escora = |s: f32, z: f32, semente: u64| ramo(&[vec3(s * 0.90, -0.08, z), vec3(s * 0.80, 0.55, z * 0.45), vec3(s * 0.76, 1.12, z * 0.10)], 0.060, 0.045, semente);
    // Toco de galho na perna esquerda, onde o aviso pendura.
    let toco = ramo(&[vec3(-0.74, 1.19, -0.03), vec3(-0.71, 1.22, 0.12), vec3(-0.69, 1.29, 0.28)], 0.036, 0.028, 11);
    let linha = cor::LINHA;
    // Laço que segura a argola: fica no arco, quem balança é o sino.
    let laco = fio(&[vec3(-0.02, 0.19, 0.14), vec3(0.0, 0.29, 0.02), vec3(0.02, 0.18, -0.14), vec3(0.0, 0.0, -0.12), vec3(0.0, -0.09, 0.0), vec3(0.0, 0.0, 0.12), vec3(-0.02, 0.19, 0.14)], 0.024, 22, 6, Mat::Corda, linha).mover_v(GANCHO);
    let no = |p: Vec3, r: f32, eixo: Vec3| enrolado(r, 3, 0.024, 12, linha).apontar_y(eixo).mover_v(p);
    let folha_viva = |p: Vec3, giro: f32, g: f32, c: f32| folha(0.26 * c, 0.14 * c, 0.3, 45.0, 6).pintar(Mat::Folha, cor::hex(0x86B84A)).dois_lados().vento(|p| p.x * 1.5).girar_z(g).girar_y(giro).mover_v(p);
    juntar([
        perna(1.0, 0.055, 3),
        perna(-1.0, -0.055, 8),
        escora(1.0, 0.42, 5),
        escora(-1.0, 0.40, 6),
        escora(1.0, -0.40, 7),
        escora(-1.0, -0.42, 9),
        toco,
        laco,
        no(vec3(0.10, 2.02, 0.0), 0.125, vec3(1.0, 0.0, 0.10)),
        no(vec3(-0.12, 2.02, 0.0), 0.120, vec3(1.0, 0.05, -0.10)),
        no(vec3(0.77, 1.01, 0.012), 0.112, vec3(-0.08, 1.0, 0.14)),
        no(vec3(-0.77, 0.97, -0.008), 0.112, vec3(0.28, 1.0, 0.10)),
        folha_viva(vec3(-0.52, 2.13, 0.06), 170.0, 24.0, 1.0),
        folha_viva(vec3(-0.50, 2.14, 0.06), 120.0, 50.0, 0.8),
        folha_viva(vec3(0.52, 2.13, -0.06), -20.0, 30.0, 0.95),
    ])
}

/// Campainha, badalo de porca e a corda com conta de madeira. A origem é o gancho.
fn sino() -> Malha {
    let latao = cor::hex(0xF0BE4E);
    let r = 0.44;
    // Casca com espessura: por fora de baixo para cima, por dentro na volta.
    let fora = [(1.02, -0.92), (1.06, -0.84), (0.99, -0.76), (0.95, -0.50), (0.80, -0.22), (0.52, -0.05), (0.20, 0.0), (0.0, 0.0)];
    let dentro = [(0.0, -0.08), (0.48, -0.13), (0.74, -0.29), (0.87, -0.54), (0.93, -0.92), (1.02, -0.92)];
    let perfil = |l: &[(f32, f32)]| l.iter().map(|&(x, y)| vec2(x * r, y * r)).collect::<Vec<_>>();
    let casca = torno(&arredondar(&perfil(&fora), 0.02, 2, false), 30, 55.0).com(torno(&perfil(&dentro).into_iter().rev().collect::<Vec<_>>(), 30, 70.0).virar().cor(Vec3::splat(0.55))).pintar(Mat::Metal, latao);
    let friso = rosca(r * 0.975, 0.014, 30, 5).mover(0.0, -0.60 * r, 0.0).pintar(Mat::Metal, latao * 0.6);
    // Porca serrilhada do topo e o gancho de arame.
    let porca = torno(&arredondar(&[vec2(0.0, -0.01), vec2(0.105, -0.01), vec2(0.105, 0.06), vec2(0.055, 0.09), vec2(0.0, 0.09)], 0.012, 2, false), 8, 40.0).normais(30.0).pintar(Mat::Metal, cor::hex(0xD4D6D0));
    let campainha = juntar([casca.mover(0.0, -0.26, 0.0), friso.mover(0.0, -0.26, 0.0), porca.mover(0.0, -0.26, 0.0)]);
    let argola = rosca(0.075, 0.019, 14, 6).girar_x(90.0).mover(0.0, -0.115, 0.0).pintar(Mat::Metal, cor::hex(0xA9AAA5));
    let corda_ate = -1.36;
    // Pontas abertas, escondidas no sino e na conta: o simplificador do motor trava bordas soltas, e com
    // elas fechadas a corda sumia de longe.
    let corda = tubo(&curva(&[vec3(0.0, -0.32, 0.0), vec3(0.01, -0.80, 0.02), vec3(-0.015, -1.05, 0.03), vec3(0.0, corda_ate, 0.03)], 14), |_| 0.026, 7, Ponta::Aberta).pintar(Mat::Corda, cor::FELTRO_VERMELHO);
    let badalo = chapa(&contorno(6, |_| 0.105), &[contorno(12, |_| 0.045)], 0.085, 0.018).girar_x(90.0).mover(0.0, -0.70, 0.01).pintar(Mat::Metal, cor::hex(0xB9BDBA));
    let conta = esfera(0.082, 5).escalar(1.0, 0.86, 1.0).mover(0.0, corda_ate + 0.02, 0.03).pintar(Mat::Madeira, cor::hex(0xE0A64A));
    let mut d = Dado::novo(2);
    let franja = juntar((0..7).map(|k| {
        let e = Quat::from_rotation_y(TAU * k as f32 / 7.0) * Vec3::X;
        fio(&[vec3(0.0, corda_ate - 0.04, 0.03), vec3(0.0, corda_ate - 0.12, 0.03) + e * 0.035, vec3(0.0, corda_ate - d.entre(0.20, 0.25), 0.03) + e * 0.055], 0.014, 4, 4, Mat::Corda, cor::FELTRO_VERMELHO)
    }));
    juntar([campainha, argola, corda, badalo, conta, franja])
}

/// Aviso de porta de hotel, com lua recortada: a vila inteira finge que não ouviu.
fn aviso() -> Malha {
    let borda = arredondar(&[vec2(-0.13, -0.36), vec2(0.13, -0.36), vec2(0.13, 0.02), vec2(-0.13, 0.02)], 0.05, 3, true);
    let placa = chapa(&borda, &[contorno(14, |_| 0.058).into_iter().map(|p| p - vec2(0.0, 0.075)).collect()], 0.022, 0.006).refinar(0.15).dobrar(Vec3::Y, Vec3::Z, 14.0).pintar(Mat::Papel, cor::hex(0x3F7F9A));
    let lua = chapa(&(0..=10).map(|k| Vec2::from_angle((70.0 + 22.0 * k as f32).to_radians()) * 0.075).chain((1..8).map(|k| vec2(0.045, 0.012) + Vec2::from_angle((262.0 - 21.0 * k as f32).to_radians()) * 0.062)).collect::<Vec<_>>(), &[], 0.02, 0.004).pintar(Mat::Papel, cor::hex(0xF7E3A0)).mover(0.0, -0.245, 0.020);
    placa.com(lua)
}

pub fn sineta() -> Modelo {
    let pes = montinho(0.36, 0.13, 4).mover(0.82, 0.0, 0.0).com(montinho(0.33, 0.12, 9).mover(-0.82, 0.0, 0.0));
    let aviso = aviso().girar_z(6.0).girar_y(8.0).mover(-0.705, 1.30, 0.19);
    Modelo::novo("sineta", juntar([arco(), pes, aviso]))
        .parte("sino", sino(), GANCHO, Vec3::X)
        .ponto("posto1", vec3(0.0, 0.0, 0.80), 180.0)
        .ocupa(0.80, 0.0, 0.36)
        .ocupa(-0.80, 0.0, 0.36)
        .acabar(0.35, 0.5)
}
