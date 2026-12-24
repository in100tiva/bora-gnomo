//! Varal de 3,6 u entre duas forquilhas, com a roupa da semana.
//! Materiais: galho, barbante, linho, feltro e tricô.
//! História: as meias não têm par, e a portinhola da ceroula perdeu um botão.
use crate::achados::meia;
use crate::oficina::*;
use forja::prelude::*;

/// Meia distância entre as forquilhas.
const MEIO: f32 = 1.8;
/// Altura das forquilhas. A corda e a roupa balançam em volta da reta que liga as duas.
const ALTO: f32 = 1.66;
const ESP: f32 = 0.034;

/// Altura da corda em `x`, contada da forquilha.
fn corda(x: f32) -> f32 {
    0.13 * ((x / MEIO).powi(2) - 1.0)
}

pub fn varal() -> Modelo {
    let mut m = forquilha(-MEIO, 3).com(forquilha(MEIO, 8));
    let pedras = juntar([(-1.95, 0.12, 0.24, 51), (-1.70, 0.13, 0.17, 52), (1.72, 0.13, 0.25, 53), (1.97, 0.07, 0.18, 54), (1.84, -0.15, 0.16, 55)].map(|(x, z, t, s)| seixo(vec3(t, t * 0.75, t * 0.85), s).mover(x, 0.0, z)));
    let musgo = musgo_em(&pedras, 4, 0.08, 4, |_, _| true);
    m.somar(pedras).somar(musgo);
    Modelo::novo("varal", m).parte("roupa", roupa(), vec3(0.0, ALTO, 0.0), Vec3::X).ocupa(-MEIO, 0.0, 0.22).ocupa(MEIO, 0.0, 0.22).acabar(0.35, 0.7)
}

/// Galho em Y com a corda amarrada logo abaixo do garfo.
fn forquilha(x: f32, semente: u64) -> Malha {
    let (s, tinta) = (x.signum(), cor::hex(0x8A6A4A));
    let no = vec3(x, ALTO - 0.05, 0.0);
    let mut m = sujar_pe(galho(&[vec3(x + 0.05 * s, -0.20, 0.05), vec3(x + 0.06 * s, 0.75, -0.04), no], 0.074, 0.054, 1, semente).cor(tinta), 0.35);
    for (z, sobe) in [(-0.13, 0.31), (0.12, 0.24)] {
        let ponta = no + vec3(0.03 * s, sobe, z);
        m.somar(tubo(&curva(&[no - Vec3::Y * 0.05, no + vec3(0.0, sobe * 0.35, z * 0.75), ponta], 6), |t| 0.050 - 0.018 * t, 7, Ponta::Plana).pintar(Mat::Casca, tinta));
    }
    m.somar(enrolado(no - Vec3::Y * 0.21, no - Vec3::Y * 0.09, 0.062, 3.0, 0.018));
    m.com(fio(&[no + vec3(0.0, -0.20, 0.07), no + vec3(0.05 * s, -0.30, 0.10), no + vec3(0.04 * s, -0.48, 0.09)], 0.018, 6, 5))
}

/// Tudo que balança: a corda, a roupa e os pregadores, com a origem no meio da reta entre as forquilhas.
fn roupa() -> Malha {
    let linha: Vec<Vec3> = (0..=18).map(|k| MEIO * (k as f32 / 9.0 - 1.0)).map(|x| vec3(x, corda(x), 0.0)).collect();
    let mut m = tubo(&linha, |_| 0.018, 5, Ponta::Redonda).pintar(Mat::Corda, cor::LINHO);
    let (mostarda, ameixa, creme) = (cor::FELTRO_MOSTARDA, cor::FELTRO_AMEIXA, cor::LINHA);
    // Onde fica, o pano e a que distância do meio vão os pregadores.
    let pecas = [
        (-1.44, meia(0.50, [mostarda, ameixa, ameixa], 3, 11).girar_y(-62.0), vec![0.0]),
        (-0.70, camisa(), vec![-0.24, 0.24]),
        (0.20, ceroula(), vec![-0.17, 0.0, 0.17]),
        (0.90, meia(0.42, [cor::FELTRO_VERDE, creme, cor::FELTRO_LARANJA], 1, 12).girar_y(-150.0), vec![0.0]),
        (1.26, meia(0.56, [creme, cor::FELTRO_AZUL, cor::FELTRO_AZUL], 4, 13).girar_y(-12.0), vec![0.0]),
    ];
    for (x, pano, pregadores) in pecas {
        // O pano acompanha a barriga da corda.
        let pano = pano.deformar(|p| p + Vec3::Y * (corda(x + p.x) - 0.004));
        m.somar(pano.vento(|p| 0.85 * degrau(-0.15, -0.95, p.y)).mover(x, 0.0, 0.0));
        for (k, dx) in pregadores.into_iter().enumerate() {
            m.somar(pregador(k as u64 + 5).mover(x + dx, corda(x + dx), 0.0));
        }
    }
    m
}

/// Pregador de uma madeira só, rachada no meio: as duas pernas abraçam a corda e o pano.
fn pregador(semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let tom = cor::variar(cor::MADEIRA_CLARA, &mut d, 0.15);
    let perfil = [(-0.056, -0.115), (-0.034, -0.115), (-0.020, 0.028), (0.020, 0.028), (0.034, -0.115), (0.056, -0.115), (0.040, 0.048), (-0.040, 0.048)].map(|(z, y)| vec2(z, y));
    let pernas = chapa(&perfil, &[], 0.056, 0.005).trocar_uv().girar_y(90.0);
    pernas.com(elipsoide(0.032, 0.022, 0.040, 2).mover(0.0, 0.050, 0.0)).pintar(Mat::Madeira, tom).girar_z(d.mm(8.0))
}

/// Pano recortado, com as dobras que nascem nos pregadores e abrem na barra.
fn pano(borda: &[Vec2], fase: f32) -> Malha {
    chapa(borda, &[], ESP, 0.011).refinar(0.15).deformar(|p| {
        let k = degrau(0.05, -0.75, p.y);
        let dobra = 0.040 * (p.x * 15.0 + fase + p.y * 1.5).sin() + 0.032 * (p.x * 7.0 - fase).sin();
        vec3(p.x, p.y + 0.014 * (p.x * 9.0 + fase).sin() * k, p.z + dobra * k + 0.05 * k * k)
    })
}

/// Encosta um desenho chapado no pano: na frente e, se `verso`, no mesmo lugar das costas.
fn estampar(desenho: Malha, pano: &Arvore, folga: f32, verso: bool) -> Malha {
    let d = desenho.refinar(0.07);
    let em = |m: Malha, z: f32| m.mover(0.0, 0.0, z * 0.3).grudar_em(pano, Vec3::NEG_Z * z, 1.2, folga).normais(60.0);
    let mut m = if verso { em(d.clone().espelhada_x().girar_y(180.0), -1.0) } else { Malha::nova() };
    m.somar(em(d, 1.0));
    // Quem não acha o pano fica parado em z = ±0,3.
    assert!(m.v.iter().all(|v| v.p.z.abs() < 0.25), "o desenho passa da beira do pano");
    m
}

/// Camisa de marinheiro, pendurada pelos ombros.
fn camisa() -> Malha {
    let metade = [(0.29, -0.76), (0.28, -0.32), (0.39, -0.60), (0.53, -0.54), (0.36, -0.08), (0.24, 0.0), (0.13, 0.005), (0.105, -0.045), (0.045, -0.075)].map(|(x, y)| vec2(x, y));
    let borda: Vec<Vec2> = metade.iter().copied().chain(metade.iter().rev().map(|p| vec2(-p.x, p.y))).collect();
    let corpo = pano(&borda, 0.7);
    let alvo = Arvore::nova(&corpo);
    let listras = (0..5).map(|k| -0.19 - 0.12 * k as f32).map(|y| {
        let l = 0.262 + 0.014 * degrau(-0.3, -0.7, y);
        mancha(&[vec2(-l, y - 0.05), vec2(l, y - 0.05), vec2(l, y), vec2(-l, y)])
    });
    let punhos = [-1.0, 1.0].map(|s| mancha(&[vec2(-0.066, -0.026), vec2(0.066, -0.026), vec2(0.064, 0.030), vec2(-0.064, 0.030)]).girar_z(23.0 * s).mover(0.446 * s, -0.520, 0.0));
    let gola = traco(&[(-0.158, -0.022), (-0.128, -0.070), (-0.054, -0.107), (0.054, -0.107), (0.128, -0.070), (0.158, -0.022)].map(|(x, y)| vec2(x, y)), 0.036);
    let tinta = estampar(juntar(listras.chain(punhos)).com(gola), &alvo, 0.009, true);
    corpo.pintar(Mat::Linho, cor::hex(0xD8CDB2)).com(tinta.pintar(Mat::Linho, cor::FELTRO_AZUL)).escala_uv(1.7, 1.7)
}

/// Ceroula de flanela, vista de costas: portinhola com um botão só e joelho remendado.
fn ceroula() -> Malha {
    let vermelho = cor::hex(0xAE3B30);
    let v = |l: &[(f32, f32)]| l.iter().map(|&(x, y)| vec2(x, y)).collect::<Vec<_>>();
    let corpo = pano(&v(&[(0.21, 0.0), (-0.21, 0.0), (-0.255, -0.30), (-0.250, -0.90), (-0.085, -0.92), (-0.012, -0.44), (0.012, -0.44), (0.080, -0.94), (0.245, -0.93), (0.255, -0.30)]), 2.9);
    let alvo = Arvore::nova(&corpo);
    // Cós e punhos de tricô, cada um dando a volta na perna.
    let barra = |larg: f32, alt: f32, x: f32, y: f32| estampar(mancha(&v(&[(x - larg, y - alt), (x + larg, y - alt), (x + larg, y + alt), (x - larg, y + alt)])), &alvo, 0.014, true).pintar(Mat::Trico, cor::LINHA).escala_uv(1.5, 1.5);
    let barras = juntar([barra(0.205, 0.030, 0.0, -0.034), barra(0.072, 0.034, -0.166, -0.846), barra(0.072, 0.034, 0.162, -0.868)]);
    // A portinhola caiu do lado sem botão e mostra o forro.
    let na_frente = |m: Malha, folga: f32| estampar(m, &alvo, folga, false);
    let forro = na_frente(mancha(&v(&[(-0.155, -0.345), (0.158, -0.345), (0.158, -0.100), (-0.155, -0.100)])), 0.008).pintar(Mat::Linho, cor::LINHA);
    let aba = na_frente(mancha(&v(&[(-0.145, -0.335), (0.148, -0.335), (0.140, -0.225), (0.060, -0.160), (-0.030, -0.108), (-0.145, -0.108)])), 0.016).pintar(Mat::Feltro, vermelho * 0.80);
    let dobra = na_frente(mancha(&v(&[(0.140, -0.225), (0.060, -0.160), (-0.030, -0.108), (0.020, -0.205)])), 0.024).pintar(Mat::Feltro, vermelho * 1.25);
    let toque = alvo.acertar(vec3(-0.115, -0.138, 1.0), Vec3::NEG_Z, 2.0).map_or(0.0, |t| 1.0 - t.t);
    let botao = elipsoide(0.030, 0.030, 0.016, 2).mover(-0.115, -0.138, toque + 0.022).pintar(Mat::Louca, cor::LINHA);
    // Remendo no joelho, com quatro pontos.
    let remendo = na_frente(mancha(&v(&[(0.100, -0.70), (0.225, -0.685), (0.215, -0.56), (0.110, -0.575)])), 0.010).pintar(Mat::Jeans, cor::JEANS);
    let pontos = juntar([(0.105, -0.64, 0.0f32), (0.220, -0.62, 0.0), (0.160, -0.695, 90.0), (0.165, -0.565, 90.0)].map(|(x, y, g)| traco(&[vec2(-0.024, 0.0), vec2(0.024, 0.0)], 0.015).girar_z(g).mover(x, y, 0.0)));
    let pontos = na_frente(pontos, 0.017).pintar(Mat::Corda, cor::LINHA);
    juntar([corpo.pintar(Mat::Feltro, vermelho), barras, forro, aba, dobra, botao, remendo, pontos])
}
