//! Cogumelo de luz: nasce onde um gnomo velho tirou a última soneca. Ao pé, numa roda de seixos,
//! alguém pousou o gorro dele numa pedra, com a etiqueta bordada para a frente.
use crate::oficina::*;
use forja::prelude::*;

const LUZ: Vec3 = cor::hex(0xA6FFE4);

/// Cogumelo esguio com lamelas acesas. `r` é o raio do chapéu e `topo` o alto do pé, que se curva da
/// origem até lá. `voltas` são as rodas de pintas, da ponta para a aba.
fn cogumelo_aceso(r: f32, topo: Vec3, lados: usize, voltas: usize, semente: u64) -> Malha {
    let s = semente as u32;
    let onda = |a: f32| 1.0 + 0.035 * (a * 3.0 + semente as f32).sin() + 0.02 * (a * 7.0).sin();
    let ondular = |p: Vec3| {
        let k = degrau(0.55 * r, r, p.x.hypot(p.z)) * (onda(p.z.atan2(p.x)) - 1.0);
        vec3(p.x * (1.0 + k), p.y - k * r * 0.6, p.z * (1.0 + k))
    };
    let perfil = [(0.96, -0.20), (1.02, -0.17), (0.97, -0.02), (0.80, 0.20), (0.55, 0.42), (0.30, 0.60), (0.13, 0.72), (0.0, 0.78)].map(|(x, y)| vec2(x, y) * r);
    let (fundo, beira) = (cor::hex(0x2E7F88), cor::hex(0xCFF5E6));
    let chapeu = torno(&perfil, lados, 80.0).deformar(ondular).pintar(Mat::Cera, Vec3::ONE).brilhar(0.30).cada(|v| v.cor = beira.lerp(fundo, degrau(0.95 * r, 0.10 * r, v.p.x.hypot(v.p.z))));
    // Lamelas em ziguezague; as pontas passam da aba e desenham uma renda acesa vista de cima.
    let lamelas = superficie(lados * 2, 3, |u, v| {
        let (a, dobra) = (TAU * u, (u * lados as f32 * TAU).cos());
        let q = r * (0.14 + (0.90 + 0.05 * dobra) * v);
        vec3(a.cos() * q, r * (0.02 - 0.215 * v * v + 0.045 * dobra * (1.0 - v * 0.6)), a.sin() * q)
    })
    .deformar(ondular)
    .pintar(Mat::Cera, LUZ)
    .brilhar(1.0);
    let mut d = Dado::novo(semente);
    let pinta_em = |q: f32, t: f32, giro: f32| {
        // Altura e inclinação da pinta saem do próprio perfil do chapéu.
        let k = perfil.windows(2).rposition(|w| w[0].x >= q * r).unwrap_or(1).max(1);
        let (p0, p1) = (perfil[k], perfil[k + 1]);
        let y = mistura(p0.y, p1.y, (p0.x - q * r) / (p0.x - p1.x));
        torno(&[vec2(t, -t * 0.25), vec2(t * 0.86, t * 0.22), vec2(0.0, t * 0.42)], 8, 80.0).apontar_y(vec3(p1.y - p0.y, p0.x - p1.x, 0.0).normalize()).mover(q * r, y, 0.0).girar_y(giro)
    };
    let pintas = juntar([(4usize, 0.34, 0.095), (7, 0.62, 0.070), (11, 0.86, 0.042)].into_iter().take(voltas).flat_map(|(n, q, t)| (0..n).map(move |k| (q, t, 360.0 * (k as f32 + q * 1.7) / n as f32))).map(|(q, t, g)| pinta_em(q + d.mm(0.03), t * r * d.entre(0.8, 1.15), g + d.mm(9.0))).collect::<Vec<_>>());
    let cabeca = juntar([chapeu, lamelas, pintas.pintar(Mat::Cera, cor::hex(0xE6FFF3)).brilhar(1.0)]);

    let grosso = r * 0.17;
    let caule = curva(&[vec3(0.0, -0.06, 0.0), vec3(-topo.x * 0.55, topo.y * 0.35, -topo.z * 0.4), vec3(topo.x * 0.35, topo.y * 0.72, topo.z * 0.5), topo], 11);
    let pe = tubo(&caule, |t| grosso * (1.55 - 0.75 * degrau(0.0, 0.30, t) - 0.10 * t), 9, Ponta::Aberta).tremer(grosso * 0.10, 3.0, s).pintar(Mat::Cogumelo, cor::hex(0xEDF1E2)).cada(|v| v.cor = v.cor.lerp(LUZ * 0.9, 0.7 * degrau(0.55, 1.0, v.p.y / topo.y)));
    // Véu curto e rasgado, no alto do pé.
    let anel = torno(&[vec2(grosso * 2.0, -r * 0.24), vec2(grosso * 1.35, -r * 0.08), vec2(grosso * 0.8, r * 0.02)], 14, 80.0).deformar(|p| p + Vec3::Y * r * 0.05 * (p.z.atan2(p.x) * 5.0).sin() * degrau(grosso, grosso * 2.0, p.x.hypot(p.z))).dois_lados().pintar(Mat::Cera, cor::hex(0xF1FFF6)).brilhar(0.35).mover_v(caule[8]);
    let eixo = (topo - caule[9]).normalize().lerp(Vec3::Y, 0.5);
    juntar([cabeca.apontar_y(eixo.normalize()).mover_v(topo + Vec3::Y * r * 0.10), pe, anel])
}

/// O gorro que ficou: feltro desbotado, de ponta caída, pousado numa pedra. A etiqueta olha para +Z.
fn gorro() -> Malha {
    let feltro = cor::hex(0xB04A3C);
    let p = curva(&[vec3(0.0, 0.24, 0.0), vec3(0.0, 0.40, 0.0), vec3(-0.02, 0.60, -0.01), vec3(0.05, 0.78, 0.0), vec3(0.19, 0.84, 0.03), vec3(0.30, 0.75, 0.06)], 13);
    let cone_ = tubo(&p, |t| 0.215 * (1.0 - t).powf(0.85) + 0.028, 14, Ponta::Redonda).tremer(0.008, 5.0, 3).pintar(Mat::Feltro, feltro);
    let barra = rosca(0.215, 0.042, 18, 6).mover(0.0, 0.265, 0.0).tremer(0.008, 5.0, 3).pintar(Mat::Feltro, feltro * 0.70);
    let pedra_ = seixo(vec3(0.62, 0.40, 0.54), 12).mover(0.0, 0.09, 0.0);
    let lua = chapa(&crescente(0.062, vec2(0.036, 0.022), 0.050), &[], 0.024, 0.006).mover(-0.075, 0.0, 0.016).pintar(Mat::Corda, cor::hex(0xD9A02E));
    let nome = fio(&[vec3(0.0, -0.010, 0.014), vec3(0.030, 0.034, 0.018), vec3(0.055, -0.030, 0.018), vec3(0.085, 0.028, 0.018), vec3(0.120, -0.008, 0.014)], 0.0105, 12, 4, Mat::Corda, cor::hex(0x2F5D8C));
    // O pano só tem vértice na borda: sem refinar, o meio dele cortaria o cone em linha reta.
    let etiqueta = juntar([retalho(0.31, 0.19, Mat::Linho, cor::hex(0xF1E4C8), cor::hex(0xF3B73C), 5).refinar(0.09), lua, nome]);
    // Enrola a etiqueta no cone, que afina para cima.
    let etiqueta = etiqueta.deformar(|q| {
        let r = 0.226 - 0.22 * q.y;
        let (s, c) = (q.x / r).sin_cos();
        vec3(s * (r + q.z), q.y, c * (r + q.z))
    });
    let etiqueta = etiqueta.mover(0.0, 0.430, 0.0);
    juntar([cone_, barra, pedra_, etiqueta])
}

pub fn cogumelo_luz() -> Modelo {
    let chao = torno(&[(1.0, -0.20), (0.92, 0.10), (0.62, 0.72), (0.25, 0.97), (0.0, 1.0)].map(|(x, y)| vec2(x * 0.90, y * 0.13)), 22, 80.0).deformar(|p| p + ruido_vec(p * 2.4, 4) * vec3(0.22, 0.03, 0.22) * p.x.hypot(p.z)).pintar(Mat::Musgo, cor::MUSGO * 0.80);
    // A roda de seixos foi posta à mão: quase regular, com um lugar vazio na frente.
    let mut d = Dado::novo(21);
    let roda_ = juntar((0..13u64).filter(|k| *k != 3).map(|k| {
        let a = TAU * k as f32 / 13.0 + 0.12;
        let t = d.entre(0.16, 0.24);
        seixo(vec3(t, t * 0.7, t * 0.85), k + 2).girar_y(d.f() * 360.0).mover(a.cos() * 0.94, 0.045, a.sin() * 0.90)
    }));
    // Fios de micélio que correm acesos pelo musgo.
    let fios = juntar((0..7).map(|k| {
        let a = TAU * (k as f32 + d.mm(0.3)) / 7.0;
        let em = |q: f32, torto: f32| vec3((a + torto).cos() * q, 0.145 - 0.13 * (q / 0.92).powi(2) + 0.004, (a + torto).sin() * q);
        // Cada fio se curva para um lado só e desvia na ponta, como raiz procurando água.
        let (l, g) = (d.entre(0.62, 0.86), if d.f() < 0.5 { -1.0 } else { 1.0 } * d.entre(0.25, 0.55));
        tubo(&curva(&[em(0.05, 0.0), em(l * 0.35, g * 0.35), em(l * 0.70, g), em(l, g * 0.6)], 13), |t| 0.016 * (1.0 - 0.8 * t), 4, Ponta::Aberta)
    }))
    .pintar(Mat::Cera, LUZ)
    .brilhar(0.9);
    let flores = juntar([(-0.62, 0.30, 0.060), (0.60, 0.42, 0.055), (0.72, -0.18, 0.060), (-0.70, -0.24, 0.050)].map(|(x, z, r)| flor(r, cor::hex(0xF4F1FF)).girar_z(-x * 25.0).girar_x(z * 25.0).mover(x, 0.115, z).com(capsula(vec3(x, 0.0, z), vec3(x, 0.11, z), 0.010, 4).pintar(Mat::Folha, cor::FOLHA))));
    let mato = juntar([samambaia(0.62, 7, 4).girar_y(140.0).mover(-0.46, 0.02, -0.62), samambaia(0.52, 7, 9).girar_y(48.0).mover(0.52, 0.02, -0.62), capim(7, 0.34, 6).mover(0.80, 0.0, 0.62)]);
    let m = juntar([
        cogumelo_aceso(0.50, vec3(0.07, 1.16, 0.02), 26, 3, 3).mover(0.10, 0.10, -0.18),
        cogumelo_aceso(0.215, vec3(-0.09, 0.56, 0.04), 16, 2, 5).mover(-0.44, 0.08, -0.24),
        cogumelo_aceso(0.165, vec3(0.08, 0.40, 0.02), 14, 2, 8).mover(0.54, 0.08, 0.16),
        cogumelo_aceso(0.120, vec3(0.02, 0.26, 0.05), 12, 2, 11).mover(0.38, 0.09, -0.54),
        gorro().girar_z(3.0).girar_y(-24.0).mover(-0.18, 0.06, 0.48),
        musgo_em(&chao, 3, 0.16, 3, |p, _| p.x.hypot(p.z) > 0.74).tingir(|_| Vec3::splat(1.15)),
        chao, roda_, fios, flores, mato,
    ]);
    Modelo::novo("cogumelo_luz", m).luz(vec3(0.08, 1.12, -0.12), cor::hex(0x9FFFE6), 6.0, 2.4, 0.1).ocupa(0.0, 0.0, 0.90).acabar(1.0, 0.45)
}
