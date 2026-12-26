//! O castigo de quem é pego roubando: a estaca, as cordas que prendem cada meia nela e o galão de gasolina.
use crate::oficina::*;
use forja::prelude::*;

/// Raio da estaca na altura das cordas.
const PAU: f32 = 0.085;

/// Estaca: galho descascado a canivete e fincado às pressas. A origem é o pé, no chão.
pub fn estaca() -> Modelo {
    // Metade dos anéis fica na ponta.
    let altura = |v: f32| if v < 0.5 { mistura(-0.12, 1.17, v * 2.0) } else { mistura(1.17, 1.55, v * 2.0 - 1.0) };
    let grosso = |a: f32, y: f32| (0.088 - 0.006 * y) * (1.0 + 0.07 * ruido3(vec3(a.cos(), y * 2.2, a.sin()), 5));
    // Seis golpes de canivete fazem a ponta, como a de um lápis.
    let corte = |a: f32, y: f32| (0.004 + 0.23 * (1.55 - y)) / (a.rem_euclid(TAU / 6.0) - TAU / 12.0).cos();
    let em = |a: f32, y: f32, r: f32| vec3(0.010 * (y * 4.0).sin() + a.cos() * r, y, a.sin() * r);
    let pau = superficie(12, 10, |u, v| {
        let (a, y) = (-TAU * u, altura(v));
        em(a, y, grosso(a, y).min(corte(a, y)))
    })
    .normais(24.0)
    .trocar_uv()
    .pintar(Mat::Madeira, cor::hex(0xD0A468))
    .cada(|v| if v.p.y > 1.2 { v.cor = cor::hex(0xF2D6A6) });
    // Restos de casca, com a beirada mergulhada na madeira. O maior ficou em volta do nó, onde o canivete não entra.
    let lasca = |(giro, abre, y0, y1): (f32, f32, f32, f32)| {
        superficie(5, 4, |u, v| {
            let (a, y) = ((giro - abre * (u - 0.5)).to_radians(), mistura(y0, y1, v));
            let fora = if u.min(1.0 - u).min(v).min(1.0 - v) < 0.1 { -0.012 } else { 0.013 };
            em(a, y + 0.022 * (u * 19.0).sin(), grosso(a, y) + fora)
        })
        .normais(50.0)
    };
    let cascas = juntar([(40.0, 95.0, 0.82, 1.12), (215.0, 80.0, 0.55, 0.85), (20.0, 80.0, 0.02, 0.24), (160.0, 70.0, 0.02, 0.20)].map(lasca))
        .trocar_uv()
        .pintar(Mat::Casca, cor::CASCA * 1.4);
    let no = tubo(&[Vec3::ZERO, Vec3::Y * 0.155], |t| 0.040 - 0.006 * t, 8, Ponta::Aberta)
        .pintar(Mat::Casca, cor::CASCA * 1.4)
        .com(rodela(0.034, 8, cor::hex(0xE3BE8A)).mover(0.0, 0.155, 0.0))
        .apontar_y(vec3(0.85, 0.42, 0.30))
        .mover(0.0, 1.0, 0.0);
    // Um preguinho torto segura o laço de barbante.
    let fora = vec3(-0.80, 0.0, 0.60);
    let torto = fio(&[fora * 0.05, fora * 0.125, fora * 0.165 + Vec3::Y * 0.04], 0.013, 5, 5, Mat::Ferrugem, cor::FERRO)
        .com(prego(0.032).apontar_y(fora * 0.6 + Vec3::Y * 0.8).mover_v(fora * 0.168 + Vec3::Y * 0.045))
        .mover(0.0, 1.16, 0.0);
    let laco = lacinho(0.22, 0.013, cor::LINHA).girar_y(-30.0).mover_v(fora * 0.13 + vec3(0.0, 1.142, 0.012));
    // O montinho é curto na frente, onde ficam os calcanhares do preso.
    let terra = torno(&[(0.25, -0.04), (0.215, 0.035), (0.15, 0.085), (0.055, 0.115)].map(|(x, y)| vec2(x, y)), 14, 80.0)
        .deformar(|p| p * vec3(1.0, 1.0, if p.z > 0.0 { 0.65 } else { 1.0 }) + ruido_vec(p * 9.0, 3) * 0.022)
        .pintar(Mat::Terra, cor::hex(0x6B4E3A));
    let pedras = [(-0.17, -0.13, 0.11, 2), (0.06, -0.235, 0.13, 3), (0.20, -0.07, 0.09, 4), (-0.205, 0.03, 0.08, 5)]
        .map(|(x, z, t, s)| seixo(vec3(t, t * 0.7, t * 0.85), s).mover(x, t * 0.22, z));
    Modelo::novo("estaca", juntar([pau, cascas, no, torto, laco, terra, juntar(pedras)])).acabar(0.3, 0.4)
}

/// Cinco voltas de barbante que prendem à estaca o corpo e os braços de uma meia, com o nó na frente. A origem é o chão debaixo dela,
/// que olha para +Z, e a estaca entra no ponto "estaca". As medidas são do `Molde`, em `gente/src/ladrao.rs`: perna, tronco, raio do
/// corpo na barra, na barriga e no ombro, e grossura do braço. `braco` é onde ficam ombro, cotovelo e mão dela em `Gesto::Amarrado`.
fn cordas(nome: &'static str, perna: f32, tronco: f32, corpo: [f32; 3], membro: f32, braco: [Vec3; 3]) -> Modelo {
    const G: f32 = 0.019;
    const VOLTAS: usize = 5;
    const PASSOS: usize = 18;
    // Onde cada raio foi medido e quanto a linha do meio do corpo sai do prumo ali.
    let alturas = [perna - 0.045, perna + 0.25 * tronco, perna + 0.80 * tronco];
    let recuo = [0.0, -0.008, -0.022];
    let na_altura = |l: [f32; 3], y: f32| {
        let k = usize::from(y > alturas[1]);
        mistura(l[k], l[k + 1], (y - alturas[k]) / (alturas[k + 1] - alturas[k]))
    };
    let costas = (0..3).map(|k| 0.95 * corpo[k] - recuo[k]).fold(0.0, f32::max);
    let (poste, grosso) = (-costas - 0.08, 0.024 * membro);
    // Meio do braço na altura `y`. Preso, o cotovelo aponta para trás.
    let no_braco = |y: f32| {
        let k = usize::from(y < braco[1].y);
        braco[k].lerp(braco[k + 1], (braco[k].y - y) / (braco[k].y - braco[k + 1].y))
    };
    // Onde o barbante esticado encosta para o lado `a` (0 = frente): no pano, no braço ou na estaca.
    let encosta = |a: f32, y: f32| {
        let (d, r, b) = (vec2(a.sin(), a.cos()), na_altura(corpo, y), no_braco(y));
        let pano = vec2(r, 0.95 * r) + G;
        let barriga = vec2(0.0, na_altura(recuo, y)) + pano * pano * d / (pano * d).length();
        let lado = vec2(b.x * d.x.signum(), b.z) + d * (grosso + G);
        let atras = vec2(0.0, poste) + d * (PAU + G);
        [lado, atras].into_iter().fold(barriga, |p, q| if q.dot(d) > p.dot(d) { q } else { p })
    };
    let (baixo, alto, n) = (perna + 0.065, perna + 0.80 * tronco - 0.01, VOLTAS * PASSOS);
    let mut volta: Vec<Vec3> = (0..=n)
        .map(|k| {
            let a = TAU * k as f32 / PASSOS as f32;
            // Cada volta tomba para um lado e cruza a vizinha: retas, pareceriam mais uma listra da meia.
            let y = mistura(baixo, alto, k as f32 / n as f32) + 0.030 * (2.4 * (k / PASSOS) as f32 + 0.6).sin() * a.sin();
            // A primeira ponta fica enfiada por baixo das outras.
            let p = encosta(a, y) * if k == 0 { 0.88 } else { 1.0 };
            vec3(p.x, y, p.y)
        })
        .collect();
    // Na quina do braço os pontos ficam mais juntos que a grossura do barbante, e o tubo sairia do avesso.
    volta.dedup_by(|p, q| p.distance(*q) < 0.025);
    // Do nó sai uma ponta curta e outra que desce por cima da barra e se arrasta no chão.
    let z = |y: f32| encosta(0.0, y).y + G * 1.6;
    let (nasce, saia) = (vec3(0.0, alto, z(alto)), 0.95 * corpo[0] + 0.05);
    let curta = [nasce, nasce + vec3(-0.060, -0.015, 0.03), nasce + vec3(-0.095, -0.10, 0.01)];
    let comprida = [
        nasce,
        vec3(0.045, alto - 0.09, z(alto - 0.09)),
        vec3(0.030, perna, saia),
        vec3(0.050, 0.10, saia + 0.03),
        vec3(0.080, G, saia + 0.10),
        vec3(0.0, G, saia + 0.17),
        vec3(-0.07, G, saia + 0.12),
    ];
    let m = juntar([
        tubo(&volta, |_| G, 5, Ponta::Redonda),
        elipsoide(G * 2.4, G * 2.0, G * 1.9, 3).mover_v(nasce - Vec3::Z * G * 0.6),
        tubo(&curva(&curta, 6), |_| G * 0.9, 5, Ponta::Redonda),
        tubo(&curva(&comprida, 16), |_| G * 0.9, 5, Ponta::Redonda),
    ])
    .pintar(Mat::Corda, cor::hex(0xB98545));
    Modelo::novo(nome, m).ponto("estaca", vec3(0.0, 0.0, poste), 0.0).acabar(0.6, 0.2)
}
pub fn corda_fina() -> Modelo {
    cordas("corda_fina", 0.40, 0.40, [0.150, 0.118, 0.106], 0.86, [vec3(0.09, 0.74, -0.01), vec3(0.15, 0.58, -0.14), vec3(0.14, 0.40, -0.02)])
}
pub fn corda_meiao() -> Modelo {
    cordas("corda_meiao", 0.200, 0.40, [0.240, 0.288, 0.252], 1.45, [vec3(0.19, 0.55, -0.02), vec3(0.24, 0.39, -0.04), vec3(0.27, 0.22, 0.02)])
}
pub fn corda_pefrio() -> Modelo {
    cordas("corda_pefrio", 0.27, 0.35, [0.172, 0.180, 0.150], 1.0, [vec3(0.13, 0.57, -0.01), vec3(0.18, 0.44, -0.11), vec3(0.19, 0.28, -0.02)])
}
pub fn corda_chule() -> Modelo {
    cordas("corda_chule", 0.24, 0.37, [0.180, 0.214, 0.170], 1.05, [vec3(0.14, 0.56, -0.01), vec3(0.19, 0.42, -0.11), vec3(0.21, 0.26, -0.01)])
}

/// Galão de gasolina: latinha de fluido de isqueiro com alça de arame. A origem é a alça. Desenhado de perfil, com o bico para +X.
pub fn galao() -> Modelo {
    let (vermelho, preto, amarelo) = (cor::hex(0xD8291B), cor::hex(0x2B2422), cor::hex(0xF4C52E));
    let quina = [(-0.14, -0.36), (0.14, -0.36), (0.14, -0.135), (0.06, -0.05), (-0.14, -0.05)].map(|(x, y)| vec2(x, y));
    // A tinta gastou nas quinas e mostra a lata.
    let lata = chapa(&arredondar(&quina, 0.050, 3, true), &[], 0.15, 0.028).refinar(0.12).tremer(0.006, 5.0, 3).pintar(Mat::Louca, vermelho);
    let lata = lata.cada(|v| {
        if (0.3..0.95).contains(&v.n.z.abs()) && ruido3(v.p * 16.0, 4) > 0.10 {
            (v.mat, v.cor) = (Mat::Metal, cor::hex(0xC8C6BE));
        }
    });
    // O xis, o rótulo e a gota atravessam a lata e saem dos dois lados.
    let retangulo = |x: f32, y: f32| [vec2(-x, -y), vec2(x, -y), vec2(x, y), vec2(-x, y)];
    let risco = |g: f32| chapa(&retangulo(0.140, 0.017), &[], 0.178, 0.010).girar_z(g).pintar(Mat::Louca, vermelho * 0.55);
    let rotulo = chapa(&arredondar(&retangulo(0.060, 0.056), 0.020, 2, true), &[], 0.188, 0.004).pintar(Mat::Louca, amarelo);
    let pingo = contorno(12, |a| 0.028 + 0.030 * (0.5 + 0.5 * a.sin()).powi(14));
    let gota = chapa(&pingo, &[], 0.198, 0.003).mover(0.0, -0.012, 0.0).pintar(Mat::Louca, preto);
    let emblema = juntar([risco(47.0), risco(-47.0), rotulo, gota]).mover(-0.005, -0.215, 0.0);
    let arco = [(-0.115, -0.060), (-0.095, -0.012), (-0.045, 0.0), (0.0, 0.0), (0.035, -0.010), (0.050, -0.062)].map(|(x, y)| vec3(x, y, 0.0));
    let alca = fio(&arco, 0.017, 10, 6, Mat::Metal, cor::hex(0xCBD0CE));
    let tampa = torno(&arredondar(&[vec2(0.042, -0.015), vec2(0.042, 0.032), vec2(0.0, 0.032)], 0.008, 1, false), 10, 40.0);
    let bico = tubo(&[Vec3::Y * 0.02, Vec3::Y * 0.145], |t| 0.028 - 0.009 * t, 8, Ponta::Aberta).pintar(Mat::Louca, amarelo);
    let boca = pinta(0.019, 8).mover(0.0, 0.145, 0.0);
    let bico = juntar([tampa, boca]).pintar(Mat::Louca, preto).com(bico).apontar_y(vec3(0.73, 0.684, 0.0)).mover(0.100, -0.0925, 0.0);
    acabar_no_ar(Modelo::novo("galao", juntar([lata, emblema, alca, bico]).girar_y(-90.0)).ponto("bico", vec3(0.0, 0.007, 0.206), 0.0), 0.4, 0.25)
}

/// Ponta da corda na mão de quem puxa: reta de z = 0 (as mãos) a z = 1 (o laço), com a sobra caída nos pés. O jogo estica em Z.
pub fn puxada() -> Modelo {
    let sobra = [(0.0, 0.46, 0.0), (0.035, 0.40, -0.05), (0.085, 0.20, 0.0), (0.110, 0.03, 0.04), (0.16, 0.019, 0.16), (0.07, 0.019, 0.24), (-0.03, 0.019, 0.17)];
    let m = juntar([
        tubo(&[vec3(0.0, 0.46, 1.0), vec3(0.0, 0.445, 0.5), vec3(0.0, 0.46, 0.0)], |_| 0.019, 5, Ponta::Redonda),
        tubo(&curva(&sobra.map(|(x, y, z)| vec3(x, y, z)), 14), |_| 0.019, 5, Ponta::Redonda),
    ]);
    Modelo::novo("puxada", m.pintar(Mat::Corda, cor::hex(0xB98545))).acabar(0.6, 0.2)
}
