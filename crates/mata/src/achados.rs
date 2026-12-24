//! Achados no chão da mata: pinha, bolotas, pena de gaio e casca de ovo.
use crate::adorno::*;
use crate::folhas::*;
use forja::prelude::*;

/// Escama lenhosa saindo da origem para +X: haste escura que engrossa até um losango acinzentado com bico.
fn escama(comp: f32, larg: f32, c: Vec3) -> Malha {
    // (avanço, meia largura, meia grossura, claridade)
    const CORTES: [(f32, f32, f32, f32); 5] = [(0.0, 0.30, 0.10, 0.30), (0.50, 0.70, 0.13, 0.55), (0.88, 1.0, 0.24, 0.95), (1.0, 0.72, 0.17, 1.25), (1.07, 0.06, 0.03, 0.80)];
    const VOLTA: [(f32, f32); 5] = [(1.0, 0.0), (0.0, 1.0), (-0.7, 0.0), (0.0, -1.0), (1.0, 0.0)];
    let mut k = 0;
    superficie(4, 4, |u, v| {
        let ((x, w, g, _), (y, z)) = (CORTES[(v * 4.0).round() as usize], VOLTA[(u * 4.0).round() as usize]);
        // As pontas dos lados caem um pouco: a escama é uma colher virada.
        vec3(x, 0.16 * x * x, 0.0) * comp + vec3(0.0, y * g - z.abs() * w * 0.10, z * w * 0.5) * larg
    })
    .mat(Mat::Barro)
    .cada(|v| {
        v.cor = c.lerp(cor::hex(0x8A7A66), if k >= 15 { 0.55 } else { 0.0 }) * CORTES[k / 5].3;
        k += 1;
    })
    .normais(50.0)
}

/// Pinha aberta, caída de lado.
pub fn pinha() -> Modelo {
    let mut d = Dado::novo(201);
    const N: usize = 104;
    let comp = 1.16;
    let miolo = |t: f32| 0.21 * (PI * (0.22 + 0.70 * t)).sin();
    let mut m = tubo(&(0..=6).map(|k| Vec3::Y * comp * k as f32 / 6.0).collect::<Vec<_>>(), miolo, 7, Ponta::Redonda).pintar(Mat::Casca, cor::hex(0x24190F));
    for k in 0..N {
        let t = ((k as f32 + 0.5) / N as f32).powf(0.92);
        // Curtas no pé, compridas no bojo, fechadas em botão no alto.
        let bojo = (PI * (0.16 + 0.76 * t.powf(0.80))).sin();
        let l = 0.13 + 0.27 * bojo;
        let larg = (0.17 + 0.15 * bojo) * d.entre(0.93, 1.07);
        let abre = mistura(-14.0, 80.0, t.powf(1.05)) + d.mm(5.0);
        let tom = cor::variar(cor::hex(0x5C4230), &mut d, 0.14);
        m.somar(escama(l, larg, tom).girar_x(d.mm(6.0)).girar_z(abre).mover(miolo(t) * 0.75, t * comp, 0.0).girar_y(137.508 * k as f32));
    }
    let cabo = tubo(&[vec3(0.0, 0.05, 0.0), vec3(0.02, -0.12, 0.01), vec3(0.07, -0.22, 0.0)], |_| 0.055, 6, Ponta::Plana).pintar(Mat::Casca, cor::CASCA);
    // Deitada de verdade: o bojo e a ponta encostam no chão.
    let deitada = m.com(cabo).girar_z(-103.0).girar_x(8.0);
    let y = deitada.limites().0.y;
    Modelo::novo("pinha", desvirar(deitada.mover(-0.62, -y - 0.05, 0.0))).ocupa(-0.35, 0.0, 0.42).ocupa(0.30, 0.0, 0.34).acabar(0.6, 0.35)
}

/// Chapéu da bolota: cuia de escamas miúdas, com o cabinho no alto. Boca para baixo, em y = 0.
pub fn chapeu_de_bolota(r: f32, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let c = cor::variar(cor::hex(0x78644A), &mut d, 0.12);
    // Escamas em fileiras desencontradas: cada uma sobe até a beira e cai para a de baixo.
    let escama = |u: f32, v: f32| {
        let fila = v * 6.0;
        (fila.fract() * 0.8 + 0.2) * (0.5 + 0.5 * ((u * 11.0 + fila.floor() * 0.5) * TAU).cos())
    };
    const NU: usize = 22;
    const NV: usize = 12;
    let cuia = |u: f32, v: f32, q: f32, alto: f32| {
        let (a, g) = ((0.02 + 0.98 * v) * PI * 0.5, u * TAU);
        vec3(g.cos() * a.sin() * q, a.cos() * alto, g.sin() * a.sin() * q)
    };
    let mut k = 0;
    let fora = superficie(NU, NV, |u, v| cuia(-u, v, r * (1.0 + 0.09 * escama(-u, v)), r * (0.72 + 0.06 * escama(-u, v)))).virar().cada(|x| {
        let (u, v) = ((k % (NU + 1)) as f32 / NU as f32, (k / (NU + 1)) as f32 / NV as f32);
        k += 1;
        x.cor = c * (0.50 + 0.75 * escama(-u, v));
    });
    let dentro = superficie(12, 3, |u, v| cuia(u, v, r * 0.98, r * 0.60)).virar().cor(c * 0.55);
    let cabo = tubo(&[vec3(0.0, r * 0.66, 0.0), vec3(r * 0.05, r * 0.95, 0.0), vec3(r * 0.24, r * 1.18, r * 0.05)], |t| r * (0.11 + 0.03 * t), 5, Ponta::Plana).cor(c * 0.8);
    juntar([fora, dentro, cabo]).mat(Mat::Barro).triplanar()
}

/// Três bolotas de chapéu, encostadas umas nas outras.
pub fn bolotas() -> Modelo {
    let bolota = |r: f32, s: u64| {
        let mut d = Dado::novo(s);
        let c = cor::variar(cor::hex(0x5F3C1E), &mut d, 0.14);
        let perfil: Vec<Vec2> = [(0.0, -1.62), (0.05, -1.56), (0.13, -1.45), (0.42, -1.28), (0.72, -0.98), (0.88, -0.58), (0.92, -0.10), (0.88, 0.12)].iter().map(|&(x, y)| vec2(x, y) * r).collect();
        // Castanha na ponta, verdeada perto do chapéu, com riscos no comprimento.
        let noz = torno(&perfil, 16, 80.0).pintar(Mat::Cera, c).cada(|v| {
            let t = degrau(-1.3, 0.0, v.p.y / r);
            v.cor = c.lerp(cor::hex(0x5E5A2E), t * 0.55) * (1.0 + 0.30 * ruido3(vec3(v.p.x, 0.0, v.p.z) * 9.0 / r, s as u32));
        });
        noz.com(chapeu_de_bolota(r * 1.06, s))
    };
    let deitar = |m: Malha, tomba: f32, gira: f32, x: f32, z: f32| {
        let m = m.girar_z(tomba).girar_y(gira);
        let y = m.limites().0.y;
        m.mover(x, -y - 0.02, z)
    };
    let m = juntar([deitar(bolota(0.24, 211), 98.0, 20.0, -0.10, 0.22), deitar(bolota(0.22, 212), 76.0, 140.0, 0.22, -0.20), deitar(bolota(0.20, 213), 118.0, 255.0, -0.28, -0.26)]);
    // Duas folhas secas do mesmo carvalho, com as pontas aparecendo debaixo das bolotas.
    let folha = |comp: f32, c: u32, g: f32, x: f32, z: f32| folha_lobada(comp, comp * 0.60, cor::hex(c)).dois_lados().girar_y(g).mover(x, 0.012, z);
    Modelo::novo("bolotas", desvirar(juntar([m, folha(1.35, 0x74502C, -24.0, 0.34, 0.24), folha(1.10, 0x5C3C26, 74.0, -0.34, -0.30)]))).ocupa(0.0, 0.0, 0.45).acabar(0.5, 0.3)
}

/// Pena de gaio, arqueada, apoiada no meio e na ponta.
pub fn pena() -> Modelo {
    let mut d = Dado::novo(221);
    let n = 46;
    let eixo = |t: f32| vec3(-1.2 + 2.4 * t, 0.04 + 0.30 * (t * PI * 0.95).sin().max(0.0) * t, 0.26 * (t * PI).sin() - 0.10);
    let mut m = Malha::nova();
    // (lado, largura): a barba de fora é mais estreita, e é nela que ficam as faixas azuis.
    for (s, larga) in [(1.0f32, 0.20f32), (-1.0, 0.34)] {
        let mut desvio = 0.0;
        for k in 0..n {
            let (t0, t1) = (mistura(0.16, 1.0, k as f32 / n as f32), mistura(0.16, 1.0, (k + 1) as f32 / n as f32));
            // De vez em quando a barba se desgruda e abre uma fenda.
            if d.chance(0.09) {
                desvio = d.entre(0.02, 0.06);
            }
            desvio *= 0.55;
            let w = |t: f32| larga * (degrau(0.12, 0.34, t) * (1.0 - degrau(0.72, 1.03, t) * 0.90) + 0.02);
            let fio = |t: f32, q: f32| {
                let dir = (eixo((t + 0.02).min(1.0)) - eixo(t - 0.02)).normalize();
                let lado = dir.cross(Vec3::Y).normalize() * s;
                // As barbas saem inclinadas para a ponta e caem até quase o chão.
                eixo(t) + (lado * q + dir * q * 0.75) * w(t) + Vec3::Y * (0.035 * q - 0.16 * q * q) * w(t) / 0.3 + dir * desvio * q
            };
            let faixa = (k / 2) % 2 == 0;
            let (azul, preto) = (cor::hex(0x3F78B0), cor::hex(0x1B2230));
            let mut tira = superficie(3, 1, |u, v| fio(mistura(t0, t1, v), u));
            if s > 0.0 {
                tira = tira.virar();
            }
            let base = degrau(0.30, 0.16, t0);
            m.somar(tira.cada(|v| {
                let q = (v.p - eixo(t0)).length() / w(t0).max(0.02);
                let c = if s > 0.0 { if faixa { azul.lerp(cor::hex(0xA9CBE2), degrau(0.35, 0.0, q) * 0.7) } else { preto } } else { cor::hex(0x3B3A3C).lerp(cor::hex(0x6E6A68), degrau(0.3, 1.2, q) * 0.6) };
                v.cor = c.lerp(cor::hex(0xC9C4BA), base);
                v.mat = Mat::Barba;
                v.uv = vec2(q * 0.35, t0 * 2.4);
            }));
        }
    }
    let raque = tubo(&(0..=14).map(|k| eixo(k as f32 / 14.0) + Vec3::Y * 0.012).collect::<Vec<_>>(), |t| 0.032 * (1.0 - t * 0.85), 6, Ponta::Redonda).pintar(Mat::Cera, cor::hex(0xCDBFA2)).tingir(|v| Vec3::splat(mistura(1.0, 0.30, degrau(-0.6, 0.7, v.p.x))));
    // Penugem solta no pé.
    let penugem = juntar((0..14).map(|k| {
        let t = 0.13 + 0.11 * d.f();
        let s = if k % 2 == 0 { 1.0 } else { -1.0 };
        let o = eixo(t);
        tubo(&curva(&[o, o + vec3(0.05, 0.03, s * 0.08), o + vec3(d.entre(0.06, 0.16), d.entre(0.0, 0.10), s * d.entre(0.14, 0.24))], 4), |t| 0.012 * (1.0 - t * 0.8), 3, Ponta::Aberta)
    }))
    .pintar(Mat::Barba, cor::hex(0xD6D0C4));
    Modelo::novo("pena", desvirar(juntar([m.dois_lados(), raque, penugem]))).acabar(0.6, 0.25)
}

/// Casca de ovo de sabiá que virou vaso: juntou terra, e dela nasceu um broto. Os cacos ficaram do lado.
/// Fica quase em pé e fecha para dentro: o mapa a gira como quer, e de qualquer lado se vê o azul com pintas.
pub fn casca_ovo() -> Modelo {
    let mut d = Dado::novo(231);
    const NU: usize = 44;
    const TERRA: f32 = 0.40;
    // Beira quebrada: lascas de 1 a 4 colunas, uma alta e uma baixa.
    let mut lascas = vec![0.0];
    while lascas.len() < NU {
        let (de, n) = (lascas[lascas.len() - 1], 1 + d.indice(4));
        let para = if de > 0.0 { d.entre(-0.16, -0.03) } else { d.entre(0.03, 0.15) };
        lascas.extend((1..=n).map(|k| mistura(de, para, k as f32 / n as f32)));
    }
    // Ângulo em que a casca acaba, contado do fundo.
    let fim = |u: f32| PI * (0.63 + lascas[(u * NU as f32).round() as usize % NU]);
    // Ovo em pé na ponta fina; `r` encolhe para fazer o lado de dentro.
    let ponto = |u: f32, a: f32, r: f32| {
        let g = u * TAU;
        vec3(g.cos() * a.sin() * r, -a.cos() * (r + 0.06), g.sin() * a.sin() * r)
    };
    let (azul, creme) = (cor::hex(0x6FA3A8), cor::hex(0xCFC9B8));
    let fora = superficie(NU, 7, |u, v| ponto(u, v * fim(u), 0.50)).virar().cada(|v| v.cor = azul * (0.92 + 0.22 * ruido3(v.p * 3.0, 3)));
    // Dentro é escuro perto da terra; clara mesmo, só a beira quebrada.
    let dentro = superficie(NU, 3, |u, v| ponto(u, mistura(PI * (TERRA - 0.04), fim(u), v), 0.46)).cada(|v| v.cor = creme * mistura(0.30, 0.72, degrau(-0.15, 0.35, v.p.y)));
    let beira = superficie(NU, 1, |u, v| ponto(u, fim(u), mistura(0.50, 0.46, v))).normais(60.0).virar().cor(creme * 1.1);
    let terra = disco(0.455, 14).deformar(|p| p + Vec3::Y * (0.07 - 0.4 * p.length_squared() + 0.035 * ruido3(p * 7.0, 4)) * degrau(0.45, 0.30, p.length())).mover_v(ponto(0.0, PI * TERRA, 0.46) * Vec3::Y).pintar(Mat::Terra, cor::TERRA * 0.55).triplanar();
    let pinta = |p: Vec3, nn: Vec3, r: f32, d: &mut Dado| {
        let (x, y) = nn.any_orthonormal_pair();
        let mut v = vec![Vert { p: p + nn * 0.006, n: nn, ..Default::default() }];
        v.extend((0..7).map(|k| TAU * k as f32 / 7.0).map(|a| Vert { p: p + nn * 0.002 + (x * a.cos() + y * a.sin()) * r * d.entre(0.82, 1.18), n: nn, ..Default::default() }));
        let i = (0..7).flat_map(|k| [0, 1 + k, 1 + (k + 1) % 7]).collect();
        Malha { v, i }.pintar(Mat::Barro, cor::hex(0x4A3526))
    };
    // As pintas se juntam na ponta gorda, que é por onde o filhote sai.
    let longe_da_beira = |p: Vec3| (-p.y / 0.56).clamp(-1.0, 1.0).acos() < fim((p.z.atan2(p.x) / TAU).rem_euclid(1.0)) - 0.12;
    let pintas = espalhar(&fora, 72, 232, |p, _| p.y > -0.34 + 0.4 * ruido3(p * 6.0, 8) && longe_da_beira(p), |p, nn, d| {
        let r = 0.014 + 0.036 * d.f().powi(2);
        pinta(p, nn, r, d)
    });
    let talo = curva(&[vec3(0.05, -0.16, 0.02), vec3(0.02, 0.10, 0.03), vec3(0.09, 0.36, -0.02)], 6);
    let verde = cor::hex(0x5F8434);
    let folha = |f: Malha, k: usize, g: f32| f.dois_lados().girar_z(28.0).girar_y(g).mover_v(talo[k]);
    let grande = |comp: f32| folha_fina(comp, comp * 0.62, 0.30, 34.0, verde);
    let miuda = |comp: f32| folha6(comp, comp * 0.62, 0.35, 0.35, verde);
    let broto = tubo(&talo, |t| 0.022 - 0.010 * t, 5, Ponta::Aberta).pintar(Mat::Folha, verde * 0.8).cada(|v| v.uv = vec2(0.5, 0.40)).com(juntar([folha(grande(0.31), 5, 20.0), folha(grande(0.27), 5, 205.0), folha(miuda(0.17), 3, 110.0), folha(miuda(0.15), 3, 285.0)]));
    let ovo = juntar([fora, dentro, beira]).mat(Mat::Louca).triplanar().com(pintas).com(terra).com(broto).girar_x(13.0).girar_z(-9.0);
    let y = ovo.limites().0.y;
    // Caco: pedaço abaulado de cinco pontas, azul por fora e creme por dentro e na quebra.
    let caco = |x: f32, z: f32, t: f32, g: f32, s: u64| {
        let mut d = Dado::novo(s);
        let q = [0.0, 1.0, 2.0, 3.0, 4.0].map(|k| (TAU * (k + d.mm(0.25)) / 5.0, t * d.entre(0.7, 1.2))).map(|(a, r)| vec3(a.cos(), 0.0, a.sin()) * r);
        let em = |p: Vec3, y: f32| p + Vec3::Y * (y + 0.9 * (t * t - p.length_squared()));
        let face = |y: f32, c: Vec3| Malha {
            v: std::iter::once(&Vec3::ZERO).chain(&q).map(|&p| Vert { p: em(p, y), n: (p * 1.8 + Vec3::Y).normalize(), cor: c, mat: Mat::Louca, ..Default::default() }).collect(),
            i: (0..5).flat_map(|k| [0, 1 + (k + 1) % 5, 1 + k]).collect(),
        };
        let quebra = superficie(5, 1, |u, v| em(q[(u * 5.0).round() as usize % 5], 0.030 * v)).normais(30.0).virar().pintar(Mat::Louca, creme * 1.1);
        juntar([face(0.030, azul), face(0.0, creme).virar(), quebra, pinta(em(q[0] * 0.35, 0.028), Vec3::Y, t * 0.16, &mut d)]).girar_y(g).mover(x, 0.0, z)
    };
    let cacos = juntar([caco(0.53, 0.34, 0.17, 10.0, 233), caco(0.33, 0.58, 0.11, 80.0, 234), caco(-0.54, 0.45, 0.10, 40.0, 235)]);
    Modelo::novo("casca_ovo", desvirar(ovo.mover(0.0, -y - 0.05, -0.12).com(cacos))).ocupa(0.0, -0.1, 0.42).acabar(0.5, 0.35)
}
