//! O que a bota ganha: o beliche de xícara em cima da cama do bico, a torre de carretel no telhado e os enfeites que seguem o couro.
use super::{couro, telhado::Chapeu};
use crate::comum::*;
use forja::prelude::*;

// ---------- primeira melhoria ----------

/// Tablado do beliche: beiradas em X, meia largura em Z e altura. A cama do bico continua livre embaixo.
const TX: [f32; 2] = [0.66, 2.46];
const TZ: f32 = 0.66;
const TY: f32 = 3.06;

/// Uma xícara emborcada num tablado de fósforo, em cima do bico: cabem mais dois.
pub fn bota_n2() -> Modelo {
    let forma = couro::forma();
    let no_couro = |x: f32, z: f32| couro::encostar(&forma, vec3(x, 6.0, z), -Vec3::Y).0;
    let mut d = Dado::novo(61);
    let mut m = Malha::nova();
    // O palito fura o tablado e a cabeça sobra em cima: é nela que se amarra o parapeito.
    let topos = [(TX[0], TZ), (TX[1], TZ), (TX[1], -TZ), (TX[0], -TZ)].map(|(x, z)| vec3(x, TY + 0.42, z));
    for (k, t) in topos.into_iter().enumerate() {
        let pe = no_couro(mistura(1.56, t.x, 0.92), t.z * 1.04) - Vec3::Y * 0.12;
        m.somar(palitao(pe, t, k == 2));
        m.somar(amarrado(0.075, 3, 0.026, 5 + k as u64).mover(t.x, TY - 0.10, t.z));
    }
    // Duas travessas embaixo, cinco palitos de sorvete em cima, cada um cortado de um tamanho.
    for z in [-0.60, 0.60] {
        m.somar(palitao(vec3(TX[0] - 0.16, TY - 0.09, z), vec3(TX[1] + 0.14, TY - 0.09, z), false));
    }
    for k in 0..7 {
        let x = mistura(TX[0] - 0.04, TX[1] + 0.04, k as f32 / 6.0);
        let prancha = caixa(1.56 + d.mm(0.10), 0.06, 0.28, 0.0118).refinar(0.6).deslocar_uv(d.f() * 7.0, d.f() * 7.0).pintar(Mat::Madeira, cor::variar(cor::hex(0xD2B07C), &mut d, 0.12));
        m.somar(prancha.girar_y(90.0 + d.mm(1.6)).mover(x, TY + d.mm(0.008), d.mm(0.03)));
    }
    let chao = TY + 0.035;
    let (casa, luz) = xicara();
    let onde = vec3(1.62, chao, -0.06);
    m.somar(casa.mover_v(onde));
    // Parapeito de barbante, com um pano secando.
    for k in 0..3 {
        let (a, b) = (topos[k] - Vec3::Y * 0.07, topos[k + 1] - Vec3::Y * 0.07);
        m.somar(tubo(&pendurada(a, b, 0.06, 9), |_| 0.020, 5, Ponta::Aberta).pintar(Mat::Corda, cor::LINHO));
    }
    let pano = grosso(4, 5, 0.012, |u, v| vec3(0.84 + 0.36 * u, TY + 0.31 - 0.34 * v - 0.02 * (u * 6.0).sin(), TZ + 0.012 + 0.03 * (u * 8.0 + v * 3.0).sin() * v));
    m.somar(pano.pintar(Mat::Linho, cor::hex(0x9C4A3A)).cada(|v| if ((v.p.y - TY) * 11.0).rem_euclid(1.0) < 0.28 { v.cor = cor::hex(0xE4D8B8) }).vento(|p| (TY + 0.3 - p.y) * 0.7));
    // Da cama do bico para o tablado, pela ponta que dá no peito do pé.
    let (pe, alto) = (no_couro(0.30, 0.30) - Vec3::Y * 0.05, vec3(0.62, TY + 0.36, 0.30));
    for z in [-0.19, 0.19] {
        m.somar(fosforo(pe + Vec3::Z * z * 1.1, alto + Vec3::Z * z, z < 0.0));
    }
    for k in 0..5 {
        let q = pe.lerp(alto, (k as f32 + 0.6) / 5.7);
        m.somar(tubo(&[q - Vec3::Z * 0.27, q + vec3(0.0, d.mm(0.03), 0.27)], |_| 0.030, 5, Ponta::Plana).pintar(Mat::Madeira, cor::variar(cor::hex(0xA98058), &mut d, 0.14)));
    }
    let m = Modelo::novo("bota_n2", m).luz(onde + luz, cor::JANELA_ACESA, 3.0, 1.2, 0.0).acabar(0.9, 0.8);
    clarear_vidros(m)
}

/// Fósforo de cozinha, o dobro da grossura do comum, com a cabeça em `b`.
fn palitao(a: Vec3, b: Vec3, queimado: bool) -> Malha {
    let l = a.distance(b);
    let (pau, cabeca) = if queimado { (cor::hex(0xA58A5E), cor::hex(0x3A3230)) } else { (cor::hex(0xD9BC88), cor::FELTRO_VERMELHO) };
    let corpo = caixa(0.115, l, 0.115, 0.0118).mover(0.0, l * 0.5, 0.0).pintar(Mat::Madeira, pau);
    corpo.com(elipsoide(0.10, 0.145, 0.10, 4).mover(0.0, l, 0.0).pintar(Mat::Barro, cabeca)).apontar_y(b - a).mover_v(a)
}

/// Xícara de café de boca para baixo, com porta, janela e o saquinho de chá ainda pendurado. Devolve também a luz.
fn xicara() -> (Malha, Vec3) {
    let p = [(0.60, 0.02), (0.655, 0.0), (0.685, 0.03), (0.665, 0.09), (0.648, 0.150), (0.646, 0.160), (0.628, 0.245), (0.626, 0.255), (0.575, 0.48), (0.485, 0.68), (0.37, 0.80), (0.325, 0.83), (0.325, 0.925), (0.30, 0.95), (0.275, 0.93), (0.265, 0.875), (0.0, 0.86)].map(|(x, y)| vec2(x, y));
    let louca = torno(&p, 30, 44.0).pintar(Mat::Louca, cor::hex(0xEDE6D4)).cada(|v| {
        // Faixa azul na borda e o risco de café que ninguém lavou.
        let a = v.p.z.atan2(v.p.x);
        if (0.155..0.25).contains(&v.p.y) {
            v.cor = cor::hex(0x3F6E88);
        } else if v.p.y > 0.86 && v.p.y < 0.94 {
            v.cor = cor::hex(0x8A7458);
        } else {
            v.cor *= 1.0 - 0.10 * degrau(0.2, 0.7, (a * 2.0 + v.p.y * 4.0).sin());
        }
    });
    let parede = Parede::nova(&louca);
    let em = |g: f32, y: f32| {
        let e = vec3(g.to_radians().cos(), 0.0, g.to_radians().sin());
        parede.tocar(e * 3.0 + Vec3::Y * y, -e)
    };
    let asa = {
        let q = Quat::from_rotation_y(-24f32.to_radians());
        let l = [vec3(0.50, 0.60, 0.0), vec3(0.76, 0.63, 0.0), vec3(0.95, 0.50, 0.0), vec3(0.93, 0.30, 0.0), vec3(0.76, 0.18, 0.0), vec3(0.58, 0.20, 0.0)].map(|p| q * p);
        tubo(&curva(&l, 18), |t| 0.062 + 0.018 * (t - 0.5).abs(), 9, Ponta::Aberta).pintar(Mat::Louca, cor::hex(0xEDE6D4))
    };
    let (pj, nj) = em(66.0, 0.50);
    let janela = janelinha(0.155, Mat::Madeira, cor::hex(0xB98C58), 9).girar(olhar(nj, Vec3::Y)).mover_v(pj + nj * 0.02);
    // Porta em arco, com um botão de camisa de maçaneta.
    let (pp, np) = em(116.0, 0.02);
    let mut d = Dado::novo(8);
    let topo = |x: f32| 0.38 + (0.17f32.powi(2) - x * x).max(0.0).sqrt();
    let mut porta = Malha::nova();
    for w in [-0.17, -0.055, 0.06, 0.17].windows(2) {
        let (a, b) = (w[0] + 0.006, w[1] - 0.006);
        let q = [vec2(a, 0.0), vec2(b, 0.0), vec2(b, topo(b)), vec2((a + b) * 0.5, topo((a + b) * 0.5)), vec2(a, topo(a))];
        porta.somar(chapa(&q, &[], 0.06, 0.010).trocar_uv().deslocar_uv(d.f() * 5.0, d.f() * 5.0).pintar(Mat::MadeiraPintada, cor::variar(cor::hex(0xA8523A), &mut d, 0.12)));
    }
    let trinco = esfera(0.026, 3).mover(0.10, 0.27, 0.045).pintar(Mat::Metal, cor::LATAO);
    let porta = escurecer_frestas(porta).com(trinco).girar(olhar((np - Vec3::Y * np.y * 0.35).normalize(), Vec3::Y)).mover_v(pp + np * 0.015);
    // Barbante que sai de cima e desce pela louça até a etiqueta.
    let fio: Vec<Vec3> = [0.86, 0.74, 0.60, 0.46].iter().map(|y| em(30.0, *y)).map(|(p, n)| p + n * 0.012).collect();
    let (pe, ne) = em(30.0, 0.36);
    let barbante = tubo(&curva(&fio, 10), |_| 0.013, 4, Ponta::Aberta).pintar(Mat::Corda, cor::LINHO);
    let etiqueta = caixa(0.19, 0.21, 0.016, 0.006).pintar(Mat::Papel, cor::hex(0xD9A23E)).com(folha(0.12, 0.09, 0.0, 0.0, 4).girar_x(90.0).girar_z(60.0).mover(-0.03, -0.05, 0.012).pintar(Mat::Folha, cor::FOLHA));
    let etiqueta = etiqueta.girar_z(-9.0).girar(olhar(ne, Vec3::Y)).mover_v(pe + ne * 0.02);
    (juntar([louca, asa, janela, porta, barbante, etiqueta]), pj + nj * 0.3)
}

// ---------- segunda melhoria ----------

/// Uma torre de carretel que sai do telhado, com gorro de feltro e uma janela para a frente.
pub fn bota_n3() -> Modelo {
    let c = Chapeu::novo();
    let (g, sobe) = (141.0, 0.66);
    let furo = c.em(g, sobe, 0.0, 0.03);
    let n = c.normal(g, sobe);
    let pe = furo - Vec3::Y * 0.50;
    const R: f32 = 0.45;
    let madeira = cor::hex(0xCFA771);
    let aba = |y: f32, r: f32| torno(&[vec2(0.0, 0.0), vec2(r - 0.03, 0.0), vec2(r, 0.03), vec2(r, 0.09), vec2(r - 0.03, 0.12), vec2(0.0, 0.12)], 22, 40.0).refinar(0.35).mover(0.0, y, 0.0).pintar(Mat::Madeira, madeira);
    // A linha enrolada é a parede: gomos de verdade, que pegam a luz de lado.
    let (voltas, alto) = (13, 1.02);
    let perfil: Vec<Vec2> = (0..=voltas * 4).map(|k| k as f32 / (voltas * 4) as f32).map(|t| vec2(R + 0.030 * (t * PI * voltas as f32).sin().abs().powf(0.7) + 0.05 * (t * PI).sin(), 0.10 + t * (alto - 0.10))).collect();
    let linha = torno(&perfil, 26, 62.0).trocar_uv().pintar(Mat::Corda, cor::hex(0x3E7378)).tingir(|v| Vec3::splat(1.0 + 0.14 * ruido3(v.p * vec3(2.0, 9.0, 2.0), 5)));
    let parede = Parede::nova(&linha);
    let e = Vec3::from_array([102f32.to_radians().cos(), 0.0, 102f32.to_radians().sin()]);
    let (pj, nj) = parede.tocar(e * 3.0 + Vec3::Y * 0.66, -e);
    let nj = nj.with_y(0.10).normalize();
    let janela = janelinha(0.19, Mat::Madeira, cor::hex(0xD2AE78), 15).girar(olhar(nj, Vec3::Y)).mover_v(pj + nj * 0.03);
    // Ponta solta da linha, que desceu e se enroscou na telha.
    let solta = tubo(&curva(&[vec3(-0.30, 0.94, 0.40), vec3(-0.40, 0.70, 0.46), vec3(-0.50, 0.48, 0.42), vec3(-0.62, 0.34, 0.50)], 14), |_| 0.026, 5, Ponta::Redonda).pintar(Mat::Corda, cor::hex(0x3E7378) * 1.1);
    let gorro = {
        let topo = |t: f32| vec3(-0.40 * t.powf(2.2), alto + 0.16 + 1.12 * t - 0.22 * t.powi(4), 0.06 * t);
        let pano = superficie(28, 14, |u, v| {
            let (t, a) = (1.0 - v, u * TAU);
            let r = (0.74 * v.powf(0.86) + 0.035).max(0.03) * (1.0 + 0.03 * (a * 5.0 + v * 3.0).sin() * v);
            topo(t) + vec3(a.cos() * r, -0.05 * v * v * (1.0 + 0.5 * (a * 3.0).sin()) + 0.022 * (v * 21.0).sin() * (1.0 - v), a.sin() * r)
        });
        let barra = rosca(0.755, 0.062, 28, 7).deformar(|p| p + Vec3::Y * 0.025 * (p.z.atan2(p.x) * 3.0).sin()).mover(0.0, alto + 0.115, 0.0);
        let pele = pano.com(barra).normais(70.0).pintar(Mat::Feltro, cor::hex(0xA8502F)).triplanar().osso(1);
        let forro = disco(0.72, 20).girar_x(180.0).mover(0.0, alto + 0.10, 0.0).pintar(Mat::Madeira, cor::hex(0x5A4433));
        let bola = esfera(0.085, 4).mover_v(topo(1.0) + vec3(-0.05, -0.03, 0.0)).pintar(Mat::Feltro, cor::hex(0xE3D3AE));
        pele.com(forro).com(bola)
    };
    let torre = juntar([aba(0.0, R + 0.10), linha, aba(alto - 0.02, R + 0.13), janela, solta, gorro]).girar_z(3.0).mover_v(pe);
    // Barro e musgo em volta do furo: não chove dentro.
    let mut d = Dado::novo(19);
    let gola = rosca(R + 0.10, 0.095, 20, 6).escalar(1.0, 1.0, 1.22).deformar(|p| p + ruido_vec(p * 4.0, 6) * 0.05).pintar(Mat::Barro, cor::hex(0x8E5B3E)).apontar_y(n).mover_v(furo);
    let musgo = juntar((0..6).map(|k| {
        let a = k as f32 * 1.05 + d.mm(0.3);
        tufo(d.entre(0.10, 0.17), d.f()).mover(a.cos() * 0.62, 0.05, a.sin() * 0.72).apontar_y(n).mover_v(furo)
    }));
    let q = Quat::from_rotation_z(3f32.to_radians());
    let m = Modelo::novo("bota_n3", juntar([torre, gola, musgo])).luz(pe + q * (pj + nj * 0.3), cor::JANELA_ACESA, 3.0, 1.2, 0.0).acabar(0.35, 0.8);
    clarear_vidros(m).repartir(&["telhado"])
}

// ---------- enfeites que seguem a bota ----------

pub fn lanternas() -> Modelo {
    let c = Chapeu::novo();
    let pregos: Vec<Vec3> = [10.0, 34.0, 58.0, 82.0, 106.0, 130.0, 154.0].map(|g| c.em(g, 0.02, 0.0, 0.02) - Vec3::Y * 0.02).to_vec();
    luzes_do_varal(Modelo::novo("adorno_lanternas_bota", varal_de(&pregos, 0.14, 1, |k| lanterninha(20 + k as u64))), &pregos).acabar(0.3, 0.4)
}

pub fn bandeirinhas() -> Modelo {
    let c = Chapeu::novo();
    let bico = c.em(0.0, c.total, 0.0, 0.0);
    let mut m = Malha::nova();
    for (pe, n) in [(vec3(2.62, 0.0, 1.98), 14), (vec3(-3.92, 0.0, 1.88), 13)] {
        let topo = pe + Vec3::Y * 1.72;
        m.somar(palitao(pe - Vec3::Y * 0.10, topo + Vec3::Y * 0.08, false));
        m.somar(varal_de(&[bico, topo], 0.42, n, bandeirola));
    }
    Modelo::novo("adorno_bandeirinhas_bota", m).acabar(0.3, 0.3)
}

pub fn trepadeira() -> Modelo {
    let forma = couro::forma();
    // Sobe pelo cano, um pouco para o lado a cada palmo, sem entrar na janela nem no lampião.
    let sobe = |g0: f32, g1: f32, y0: f32, y1: f32| -> Trilho {
        (0..=16).map(|k| k as f32 / 16.0).map(|t| (mistura(g0, g1, t) + 5.0 * (t * 7.0).sin(), mistura(y0, y1, t))).map(|(g, y)| {
            let e = vec3(g.to_radians().cos(), 0.0, g.to_radians().sin());
            let (p, n) = couro::encostar(&forma, vec3(couro::eixo(y), y, 0.0) + e * 5.0, -e);
            (p + n * 0.05, n)
        }).collect()
    };
    let rente = |a: Vec2, b: Vec2| -> Trilho {
        // Do chão pela sola e dali pelo couro do bico.
        (0..=12).map(|k| k as f32 / 12.0).map(|t| a.lerp(b, t)).map(|q| couro::encostar(&forma, vec3(q.x, q.y, 5.0), -Vec3::Z)).map(|(p, n)| (p + n * 0.05, n)).collect()
    };
    let m = juntar([
        cipo(&sobe(163.0, 172.0, 0.92, 3.52), cor::hex(0xD98AA0), 21),
        cipo(&sobe(172.0, 156.0, 0.92, 2.55), cor::hex(0xE9E1F0), 22),
        cipo(&sobe(70.0, 63.0, 1.95, 3.50), cor::hex(0xD98AA0), 23),
        cipo(&rente(vec2(1.62, 0.62), vec2(1.86, 1.72)), cor::hex(0xE9E1F0), 24),
    ]);
    Modelo::novo("adorno_trepadeira_bota", m).acabar(0.4, 0.3)
}
