//! O que segura o telhado e o que pende dele: lápis, amarras, talha, lampião e escada.
use super::telhado::{viga_da_frente, GRAFITE, R_VIGA, Z_FRENTE};
use crate::oficina::*;
use forja::prelude::*;

pub const LAMPIAO: Vec3 = vec3(-0.94, 2.50, Z_FRENTE);

/// Os dois lápis de pé e o barbante que prende neles a viga da frente.
pub fn lapis_do_telhado() -> Malha {
    let amarras = [(-2.41, 1), (2.30, 2)].map(|(x, s)| cruzada(vec3(x, viga_da_frente(x) - R_VIGA, Z_FRENTE + R_VIGA + 0.02), Vec3::X, Vec3::Y, 0.135, 0.032, cor::LINHO, s));
    juntar(amarras)
        .com(lapis(4.45, 0.17, 0.045, 1).girar_z(1.6).girar_x(-1.0).mover(-2.32, -0.02, 1.67))
        .com(lapis(4.12, 0.17, 0.0, 4).com(ponteira()).girar_z(-2.4).girar_x(1.6).mover(2.16, -0.02, 1.53))
}

/// Lápis em pé, ponta feita para cima. `r` = raio até o canto do sextavado; `mordida` = fundura dos dentes.
fn lapis(comp: f32, r: f32, mordida: f32, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let sexta = |a: f32| (r * 0.866 / (((a * 3.0 / PI).rem_euclid(1.0) - 0.5) * PI / 3.0).cos()).min(r * 0.97);
    // A tinta sobe em bico no meio de cada face, do jeito que o apontador deixa.
    let tinta = |a: f32| comp - r * 5.6 + (r - sexta(a)) * 7.5 + 0.03 * (a * 2.0 + semente as f32).sin();
    let mina = |a: f32| comp - r * 1.7 + 0.02 * (a * 3.0).sin();
    let dentes: Vec<(f32, f32)> = (0..14).map(|_| (d.f() * TAU, d.entre(0.42, 1.30))).collect();
    let dente = |a: f32, y: f32| {
        let soma: f32 = dentes.iter().map(|&(g, h)| (((a - g + PI).rem_euclid(TAU) - PI) * r / 0.09, (y - h) / 0.05)).map(|(p, q)| (-p * p - q * q).exp()).sum();
        soma.min(1.0)
    };
    let em = |q: f32, y: f32, a: f32| vec3(q * a.cos(), y, q * a.sin());
    // Lápis mordido ganha carreiras, e dois terços delas ficam na zona dos dentes.
    let corpo = superficie(18, if mordida > 0.0 { 26 } else { 9 }, |u, v| {
        let a = -u * TAU;
        let y = match v {
            _ if mordida == 0.0 => tinta(a) * v,
            _ if v < 0.7 => 1.45 * v / 0.7,
            _ => mistura(1.45, tinta(a), (v - 0.7) / 0.3),
        };
        em(sexta(a) - mordida * dente(a, y), y, a)
    })
    .trocar_uv()
    .pintar(Mat::MadeiraPintada, cor::AMARELO_LAPIS)
    .cada(|v| {
        let k = dente(v.p.z.atan2(v.p.x), v.p.y) * (mordida / 0.03).min(1.0);
        v.cor = v.cor.lerp(cor::hex(0xA67B52), k) * (0.72 + 0.28 * degrau(0.0, 0.7, v.p.y));
    });
    let bico = superficie(18, 4, |u, v| {
        let a = -u * TAU;
        em(mistura(sexta(a), r * 0.30, v), mistura(tinta(a), mina(a), v), a)
    });
    let ponta = superficie(12, 3, |u, v| {
        let a = -u * TAU;
        em(r * 0.30 * (1.0 - v * 0.93), mistura(mina(a), comp, v), a)
    });
    corpo.com(bico.trocar_uv().pintar(Mat::Madeira, cor::MADEIRA_CLARA)).com(ponta.pintar(Mat::Barro, GRAFITE))
}

/// Virola de lata e borracha gasta: o pé de um dos lápis.
fn ponteira() -> Malha {
    let perfil = [(0.165, 0.14), (0.185, 0.16), (0.185, 0.22), (0.172, 0.25), (0.185, 0.28), (0.185, 0.34), (0.172, 0.37), (0.185, 0.40), (0.180, 0.47), (0.15, 0.48)];
    let virola = torno(&perfil.map(|(x, y)| vec2(x, y)), 14, 60.0).pintar(Mat::Metal, cor::LATAO);
    cilindro(0.172, 0.2, 0.03, 14).pintar(Mat::Barro, cor::BORRACHA_ROSA * 0.8).com(virola)
}

/// Viga que sai para a frente com roldana, corda e gancho, e a trouxa que ninguém acabou de subir.
pub fn talha() -> Malha {
    let (pe, bico) = (vec3(1.27, 2.68, 0.22), vec3(1.16, 3.31, 2.28));
    let em = |z: f32| pe.lerp(bico, (z - pe.z) / (bico.z - pe.z));
    let viga = tora(pe, bico, 0.085, 12);
    let amarra = cruzada(em(Z_FRENTE) + Vec3::Y * 0.09, Vec3::X, (bico - pe).normalize(), 0.10, 0.032, cor::LINHO, 3);
    let roda = em(2.08) - Vec3::Y * 0.42;
    let polia = torno(&[(0.03, -0.055), (0.185, -0.06), (0.19, -0.045), (0.13, 0.0), (0.19, 0.045), (0.185, 0.06), (0.03, 0.055)].map(|(a, b)| vec2(a, b)), 16, 40.0).girar_z(90.0).mover_v(roda).pintar(Mat::Madeira, cor::MADEIRA_CLARA);
    let estribo: Vec<Vec3> = [(-0.085, -0.03), (-0.10, 0.20), (-0.085, 0.47), (0.0, 0.53), (0.085, 0.47), (0.10, 0.20), (0.085, -0.03)].iter().map(|&(dx, dy)| roda + vec3(dx, dy, 0.0)).collect();
    let ferro = tubo(&curva(&estribo, 15), |_| 0.024, 6, Ponta::Plana).com(capsula(roda - Vec3::X * 0.12, roda + Vec3::X * 0.12, 0.03, 6)).pintar(Mat::Ferrugem, cor::FERRO);
    // Corda: do gancho, por cima da roda, até o lápis da direita.
    let gancho = roda + vec3(0.0, -0.62, 0.145);
    let mut l = vec![gancho, roda + vec3(0.0, -0.3, 0.145)];
    l.extend((0..=6).map(|k| PI * k as f32 / 6.0).map(|a| roda + vec3(0.0, a.sin(), a.cos()) * 0.145));
    l.extend([vec3(1.55, 1.95, 1.72), vec3(2.10, 1.20, 1.48)]);
    let corda = barbante(&curva(&l, 26), 0.032, cor::LINHO);
    let cunho = voltas(0.168, 4, 0.03, cor::LINHO, 8).mover(2.21, 1.16, 1.56);
    let j: Vec<Vec3> = [(0.0, 0.02), (0.0, -0.10), (0.03, -0.20), (0.11, -0.27), (0.17, -0.20), (0.16, -0.12)].iter().map(|&(a, b)| gancho + vec3(a, b, 0.0)).collect();
    let anzol = tubo(&curva(&j, 13), |t| 0.032 - 0.012 * t, 6, Ponta::Redonda).com(rosca(0.05, 0.02, 10, 5).girar_x(90.0).mover_v(gancho + Vec3::Y * 0.03)).pintar(Mat::Ferrugem, cor::FERRO);
    let trouxa = saco(0.25, 0.55, Mat::Feltro, cor::FELTRO_MOSTARDA, 9).mover_v(gancho + vec3(0.10, -0.76, 0.0));
    juntar([viga, amarra, polia, ferro, corda, cunho, anzol, trouxa])
}

/// Lampiãozinho de lata pendurado num prego da viga da frente.
pub fn lampiao() -> Malha {
    let ferro = |perfil: &[(f32, f32)]| torno(&perfil.iter().map(|&(a, b)| vec2(a, b)).collect::<Vec<_>>(), 12, 50.0).pintar(Mat::Ferrugem, cor::FERRO * 1.3);
    let tampa = ferro(&[(0.17, 0.13), (0.175, 0.15), (0.10, 0.22), (0.045, 0.27), (0.03, 0.31), (0.0, 0.32)]);
    let fundo = ferro(&[(0.0, -0.17), (0.14, -0.17), (0.15, -0.14), (0.12, -0.11), (0.0, -0.10)]);
    let vidro = superficie(12, 4, |u, v| {
        let (a, q) = (-u * TAU, 0.085 + 0.035 * (PI * v).sin());
        vec3(q * a.cos(), -0.12 + 0.26 * v, q * a.sin())
    })
    .pintar(Mat::Cera, cor::JANELA_ACESA)
    .brilhar(1.0);
    let grade = juntar((0..4).map(|k| TAU * (k as f32 + 0.5) / 4.0).map(|a| capsula(vec3(a.cos() * 0.13, -0.14, a.sin() * 0.13), vec3(a.cos() * 0.14, 0.15, a.sin() * 0.14), 0.011, 4)));
    let alca: Vec<Vec3> = [(0.0, 0.31), (0.05, 0.36), (0.0, 0.42), (-0.05, 0.36), (0.0, 0.31)].iter().map(|&(x, y)| vec3(x, y, 0.0)).collect();
    let fio = tubo(&curva(&alca, 9), |_| 0.013, 5, Ponta::Redonda).com(capsula(vec3(0.0, 0.39, 0.03), vec3(0.0, 0.52, 0.0), 0.016, 5));
    juntar([tampa, fundo, vidro, grade.com(fio).pintar(Mat::Ferrugem, cor::FERRO)]).mover_v(LAMPIAO)
}

/// Escada de gravetos amarrados, em pé no plano XY, base em y = 0. Mais leve que a da Forja.
pub fn escadinha(alt: f32, larg: f32, degraus: usize, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let r = 0.05;
    let mut m = Malha::nova();
    for s in [-1.0f32, 1.0] {
        let x = s * larg * 0.5;
        let p = curva(&[vec3(x * 1.12, 0.0, 0.0), vec3(x + d.mm(0.05), alt * 0.5, d.mm(0.05)), vec3(x * 0.90, alt + d.mm(0.12), 0.0)], 9);
        m.somar(tubo(&p, |t| r * (1.1 - 0.25 * t), 7, Ponta::Plana).pintar(Mat::Casca, cor::hex(0x6E543C)));
    }
    for k in 0..degraus {
        let y = alt * (k as f32 + 0.6) / degraus as f32 + d.mm(0.03);
        let (i, l) = (d.mm(0.05), larg * d.entre(0.58, 0.68));
        m.somar(tubo(&[vec3(-l, y - i, r), vec3(0.0, y + d.mm(0.02), r), vec3(l, y + i, r)], |_| r * 0.8, 6, Ponta::Plana).pintar(Mat::Madeira, cor::variar(cor::MADEIRA, &mut d, 0.14)));
        for s in [-1.0, 1.0] {
            m.somar(rosca(r * 1.35, r * 0.42, 7, 3).girar_x(38.0 * s).mover(s * larg * 0.5, y + s * i, r * 0.5).pintar(Mat::Corda, cor::LINHO));
        }
    }
    m
}
