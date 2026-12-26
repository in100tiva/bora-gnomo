//! Enfeites de chão: o que só deixa a vila bonita, e um pouco mais que isso. Todos pequenos, de sobra de gente grande.
use crate::adornos::com_pas;
use crate::icones::pimenta;
use casas::comum::{amarrado, bandeirola, dedal, fosforo, varal_de};
use engenhocas::oficina::{botao_gordo, capim, flor, fio, graveto, montinho, noz, pinta, retalho, saco, seixo};
use forja::prelude::*;

/// Sombrinha de papel de taça, fincada torta: faz sombra numa lata inteira.
pub fn sombrinha() -> Modelo {
    const VARETAS: usize = 12;
    let (r, topo, cai) = (1.52, 2.62, 0.74);
    // De cada vareta para a outra o papel afunda um pouco.
    let em = |a: f32, v: f32, e: f32| {
        let gomo = (a / TAU * VARETAS as f32 * PI).sin().abs();
        let q = r * v * (1.0 - 0.045 * gomo * v);
        vec3(a.cos() * q, topo - cai * v.powf(1.25) - 0.07 * gomo * v + e, a.sin() * q)
    };
    let tons = [cor::hex(0xB23A2C), cor::hex(0xE6D8B6), cor::hex(0xC9862A)];
    let papel = superficie(VARETAS * 4, 14, |u, v| em(u * TAU, v.max(0.012), 0.0)).normais(60.0).pintar(Mat::Papel, tons[0]).cada(|p| {
        // Anéis pintados à mão e uma roda de flores no meio do pano.
        let (v, a) = (vec2(p.p.x, p.p.z).length() / r, p.p.z.atan2(p.p.x));
        p.cor = if v > 0.93 { tons[2] } else if v > 0.80 { tons[1] } else if v > 0.36 { tons[0] } else if v > 0.24 { tons[1] } else { tons[2] };
        p.cor *= 1.0 + 0.10 * ruido3(p.p * 3.0, 4) - 0.10 * (a / TAU * VARETAS as f32 * PI).cos().abs().powi(6);
    });
    let forro = superficie(VARETAS * 2, 5, |u, v| em(u * TAU, v.max(0.012), -0.02)).virar().pintar(Mat::Papel, cor::hex(0xCDBB92));
    let mut copa = papel.com(forro);
    for k in 0..VARETAS {
        let a = TAU * k as f32 / VARETAS as f32;
        let p: Vec<Vec3> = [0.03, 0.35, 0.7, 1.02].iter().map(|v| em(a, *v, -0.035)).collect();
        copa.somar(tubo(&p, |_| 0.020, 4, Ponta::Plana).pintar(Mat::Madeira, cor::hex(0xD9BC88)));
        // Escora que vai do anel até a vareta.
        if k % 2 == 0 {
            copa.somar(tubo(&[vec3(0.0, topo - 0.72, 0.0), em(a, 0.46, -0.045)], |_| 0.016, 4, Ponta::Aberta).pintar(Mat::Madeira, cor::hex(0xC9A672)));
        }
        // Florzinhas pintadas, uma em cada gomo.
        let g = a + TAU * 0.5 / VARETAS as f32;
        let (q, w) = (em(g, 0.58, 0.012), em(g, 0.62, 0.012));
        let n = (em(g + 0.05, 0.58, 0.0) - em(g - 0.05, 0.58, 0.0)).cross(q - w).normalize();
        let n = if n.y < 0.0 { -n } else { n };
        copa.somar(flor(0.12, cor::hex(0xEDE4CC)).apontar_y(n).mover_v(q));
    }
    let bico = cone(0.07, 0.22, 10).mover(0.0, topo - 0.03, 0.0).pintar(Mat::Madeira, cor::hex(0xB98C58));
    let anel = torno(&[vec2(0.05, -0.05), vec2(0.10, -0.05), vec2(0.10, 0.05), vec2(0.05, 0.05)], 12, 40.0).mover(0.0, topo - 0.74, 0.0).pintar(Mat::Papel, cor::hex(0xB23A2C));
    let cabo = tubo(&[vec3(0.0, -0.30, 0.0), vec3(0.0, topo * 0.5, 0.0), vec3(0.0, topo, 0.0)], |_| 0.045, 8, Ponta::Plana).pintar(Mat::Madeira, cor::hex(0xD9BC88));
    let torta = juntar([copa, bico, anel, cabo]).girar_x(9.0).girar_z(-4.0);
    let m = Modelo::novo("sombrinha", torta.com(montinho(0.34, 0.16, 8))).ocupa(0.0, 0.0, 0.22);
    m.acabar(0.6, 0.6)
}

/// Pires com água e um barquinho de papel. A lata que mora perto agradece.
pub fn pires() -> Modelo {
    let p = [(0.0, 0.03), (0.42, 0.03), (0.44, -0.01), (0.50, -0.01), (0.53, 0.05), (0.80, 0.12), (1.00, 0.225), (1.05, 0.245), (1.06, 0.262), (1.03, 0.275), (0.985, 0.262), (0.90, 0.20), (0.885, 0.19), (0.83, 0.165), (0.60, 0.10), (0.0, 0.09)].map(|(x, y)| vec2(x, y));
    let louca = torno(&p, 44, 40.0).pintar(Mat::Louca, cor::hex(0xEBE4D2)).cada(|v| {
        let (q, a) = (v.p.x.hypot(v.p.z), v.p.z.atan2(v.p.x));
        if v.n.y > 0.2 && (0.895..1.02).contains(&q) {
            // Ramagem azul na aba, como nas louças da avó.
            v.cor = if (a * 16.0).sin() > -0.1 { cor::hex(0x3E6590) } else { cor::hex(0xDFD9C8) };
        }
    });
    let agua = pinta(0.905, 40).mover(0.0, 0.195, 0.0).pintar(Mat::Louca, cor::hex(0x4F8E9A)).tingir(|v| Vec3::splat(0.92 + 0.14 * ruido3(v.p * 4.0, 2)));
    let mut m = louca.com(agua);
    m.somar(barquinho(0.62).girar_y(34.0).girar_z(3.0).mover(-0.16, 0.19, 0.10));
    // Uma folha boiando, com uma gota em cima, e duas ondinhas.
    m.somar(folha(0.44, 0.24, 0.10, 0.0, 6).dois_lados().girar_y(-30.0).mover(0.22, 0.205, -0.30).pintar(Mat::Folha, cor::hex(0x7C9440)));
    m.somar(esfera(0.035, 4).mover(0.42, 0.245, -0.20).pintar(Mat::Cera, cor::hex(0xBFE0E2)));
    for r in [0.44, 0.60] {
        m.somar(rosca(r, 0.007, 34, 4).escalar(1.0, 0.6, 0.72).girar_y(34.0).mover(-0.16, 0.197, 0.10).pintar(Mat::Louca, cor::hex(0x8FBCC0)));
    }
    // Escada de molho: tem sempre um que quer nadar.
    let (a, b) = (vec3(0.70, -0.03, 1.10), vec3(0.50, 0.36, 0.84));
    for s in [-1.0, 1.0] {
        let lado = vec3(0.12, 0.0, -0.10) * s;
        m.somar(tubo(&[a + lado, b + lado], |_| 0.022, 5, Ponta::Plana).pintar(Mat::Madeira, cor::hex(0xC9A672)));
    }
    for k in 0..3 {
        let q = a.lerp(b, 0.25 + 0.28 * k as f32);
        m.somar(tubo(&[q - vec3(0.16, 0.0, -0.13), q + vec3(0.16, 0.0, -0.13)], |_| 0.018, 4, Ponta::Plana).pintar(Mat::Madeira, cor::hex(0xB98C58)));
    }
    for (k, (x, z)) in [(-0.92, 0.62), (0.98, -0.52), (-0.30, -1.08)].into_iter().enumerate() {
        m.somar(seixo(vec3(0.20, 0.12, 0.16), 30 + k as u64).mover(x, 0.03, z));
        m.somar(capim(6, 0.28, 40 + k as u64).mover(x * 1.10, 0.0, z * 1.10));
    }
    Modelo::novo("pires", m).ocupa(0.0, 0.0, 0.98).acabar(0.7, 0.5)
}

/// Barquinho de papel dobrado, com a linha d'água em y = 0 e a proa em +X.
fn barquinho(c: f32) -> Malha {
    let papel = cor::hex(0xEFE9D8);
    let casco = |s: f32| superficie(10, 3, move |u, v| {
        let x = u * 2.0 - 1.0;
        let bojo = (1.0 - x * x).max(0.0).powf(0.7);
        // A borda sobe nas duas pontas, onde o papel fecha.
        let y = mistura(-0.06, 0.15 + 0.17 * x.abs().powf(1.8), v);
        vec3(x * 0.5 * mistura(0.78, 1.0, v), y, s * bojo * mistura(0.05, 0.19, v)) * c
    });
    let vela = superficie(6, 4, |u, v| {
        let x = (u * 2.0 - 1.0) * (1.0 - v);
        vec3(x * 0.27, 0.05 + v * 0.44, 0.035 * (1.0 - v) * (1.0 - x * x)) * c
    });
    let lado = |m: Malha| m.dois_lados().pintar(Mat::Papel, papel);
    let fora = lado(casco(1.0).com(casco(-1.0).virar()));
    let listra = |v: &mut Vert| if ((v.p.y / c) * 9.0).rem_euclid(1.0) < 0.24 { v.cor = papel * 0.80 };
    fora.com(lado(vela.clone())).com(lado(vela.girar_y(180.0))).cada(listra).com(superficie(2, 2, |u, v| vec3((u - 0.5) * 0.16, 0.46 - 0.12 * v, 0.0) * c + Vec3::Z * 0.012).dois_lados().pintar(Mat::Papel, cor::hex(0xB23A2C)))
}

/// Dedal de boca para cima com terra e uma margarida do tamanho do dono.
pub fn dedal_flor() -> Modelo {
    let mut m = dedal(0.36, 0.62, cor::hex(0xD6AE5C)).girar_x(180.0).mover(0.0, 0.62, 0.0);
    m.somar(pinta(0.31, 14).mover(0.0, 0.565, 0.0).pintar(Mat::Terra, cor::hex(0x54402F)));
    let topo = vec3(0.10, 1.42, 0.16);
    m.somar(tubo(&curva(&[vec3(0.0, 0.50, 0.0), vec3(-0.05, 0.86, 0.02), vec3(0.0, 1.20, 0.08), topo], 10), |t| 0.032 - 0.010 * t, 6, Ponta::Aberta).pintar(Mat::Folha, cor::hex(0x5E8038)));
    for (g, y, l) in [(20.0, 0.74, 0.46), (195.0, 0.86, 0.40), (300.0, 0.68, 0.34)] {
        m.somar(folha(l, l * 0.42, 0.25, 55.0, 6).dois_lados().girar_z(38.0).girar_y(g).mover(-0.03, y, 0.02).pintar(Mat::Folha, cor::FOLHA));
    }
    m.somar(margarida(0.36, 15, cor::hex(0xEFE8D6), cor::hex(0xDDA02E)).girar_x(38.0).girar_z(-8.0).mover_v(topo));
    m.somar(margarida(0.17, 10, cor::hex(0xD98AA0), cor::hex(0xE2B848)).girar_x(24.0).girar_z(22.0).mover(-0.26, 1.00, 0.06));
    m.somar(tubo(&curva(&[vec3(-0.08, 0.54, 0.0), vec3(-0.20, 0.78, 0.0), vec3(-0.26, 0.99, 0.05)], 6), |_| 0.018, 5, Ponta::Aberta).pintar(Mat::Folha, cor::hex(0x5E8038)));
    m.somar(retalho(0.26, 0.22, Mat::Feltro, cor::FELTRO_VERMELHO, cor::LINHA, 4).mover(0.0, 0.28, 0.375));
    m.somar(capim(6, 0.24, 3).mover(-0.30, 0.0, 0.22));
    m.somar(seixo(vec3(0.18, 0.12, 0.15), 6).mover(0.34, 0.03, 0.18));
    Modelo::novo("dedal_flor", m).ocupa(0.0, 0.0, 0.36).acabar(0.4, 0.5)
}

/// Flor de pétalas compridas, virada para +Y.
fn margarida(r: f32, n: usize, c: Vec3, miolo: Vec3) -> Malha {
    let mut d = Dado::novo((r * 1e4) as u64);
    let mut m = Malha::nova();
    for k in 0..n {
        let g = 360.0 * (k as f32 + d.mm(0.15)) / n as f32;
        m.somar(folha(r * d.entre(0.88, 1.04), r * 0.36, 0.18, d.entre(4.0, 26.0), 5).girar_y(g).mover(0.0, 0.006 * (k % 2) as f32, 0.0).pintar(Mat::Folha, cor::variar(c, &mut d, 0.05)));
    }
    let olho = elipsoide(r * 0.27, r * 0.13, r * 0.27, 6).mover(0.0, r * 0.05, 0.0).tremer(r * 0.03, 14.0 / r * 0.2, 7).pintar(Mat::Feltro, miolo);
    m.dois_lados().com(olho).vento(|_| 0.25)
}

/// Dois fósforos e um varal de bandeirolas em cada lado.
pub fn bandeirinhas() -> Modelo {
    let (a, b) = (vec3(-0.96, 1.92, 0.0), vec3(0.96, 1.80, 0.0));
    let mut m = Malha::nova();
    for (k, t) in [a, b].into_iter().enumerate() {
        m.somar(fosforo(vec3(t.x * 1.04, -0.12, 0.0), t + Vec3::Y * 0.10, k == 1));
        m.somar(amarrado(0.055, 2, 0.020, 3 + k as u64).mover_v(t));
        m.somar(montinho(0.24, 0.10, 11 + k as u64).mover(t.x * 1.04, 0.0, 0.0));
    }
    m.somar(varal_de(&[b, a], 0.30, 7, bandeirola));
    let baixo = [a - Vec3::Y * 0.52, b - Vec3::Y * 0.50];
    m.somar(varal_de(&[baixo[1], baixo[0]], 0.24, 6, |k| bandeirola(k + 3)));
    Modelo::novo("bandeirinhas", m).ocupa(-1.0, 0.0, 0.16).ocupa(1.0, 0.0, 0.16).acabar(0.5, 0.4)
}

/// Cata-vento de chão, da altura de um gnomo e meio. A parte `pas` gira.
pub fn catavento() -> Modelo {
    let topo = vec3(0.0, 1.78, 0.0);
    let mut m = fosforo(vec3(0.0, -0.12, -0.10), topo + vec3(0.0, 0.0, -0.10), false).escalar(1.35, 1.0, 1.35);
    m.somar(montinho(0.30, 0.15, 21));
    m.somar(amarrado(0.07, 3, 0.022, 9).mover(0.0, 1.02, -0.135));
    // Fita que mostra para onde o vento vai.
    let fita = superficie(12, 1, |u, v| vec3(0.02 + 0.62 * u, 1.03 - 0.05 * v - 0.20 * u * u + 0.05 * (u * 8.0).sin(), -0.10 + 0.05 * (u * 6.0).cos()));
    m.somar(fita.dois_lados().pintar(Mat::Feltro, cor::hex(0xC9862A)).vento(|p| p.x.max(0.0)));
    com_pas(Modelo::novo("catavento", m), topo, 0.66).ocupa(0.0, 0.0, 0.24).acabar(0.5, 0.5)
}

/// Espantalho de saco de linho: a lata pendurada no braço (parte `lata`) balança e faz o susto.
pub fn espantalho() -> Modelo {
    let mut d = Dado::novo(52);
    let mut m = Malha::nova();
    m.somar(graveto(vec3(0.0, -0.15, 0.0), vec3(0.02, 1.62, 0.0), 0.055, 3));
    m.somar(graveto(vec3(-0.86, 1.30, 0.03), vec3(0.88, 1.22, 0.03), 0.046, 4));
    m.somar(amarrado(0.085, 3, 0.024, 5).girar_z(90.0).mover(0.0, 1.26, 0.03));
    m.somar(montinho(0.36, 0.17, 31));
    // Casaco: um saco de boca larga, com a barra desfiada.
    let azul = cor::hex(0x3F5F78);
    let casaco = superficie(28, 9, |u, v| {
        let a = -u * TAU;
        let r = mistura(0.21, 0.46, v.powf(0.8)) * (1.0 + 0.07 * (a * 6.0).sin() * v);
        vec3(a.cos() * r * 1.08, 1.34 - 0.80 * v - 0.05 * (a * 5.0 + 1.0).sin() * v.powi(3), a.sin() * r * 0.78 + 0.02)
    });
    m.somar(casaco.normais(70.0).pintar(Mat::Jeans, azul).tingir(|v| Vec3::splat(0.88 + 0.16 * ruido3(v.p * 4.0, 3))).dois_lados().vento(|p| (1.3 - p.y) * 0.35));
    for s in [-1.0f32, 1.0] {
        let y = |x: f32| 1.26 - 0.046 * x;
        let manga = superficie(14, 5, |u, v| {
            let (a, x) = (u * TAU * s, s * mistura(0.10, 0.66, v));
            let r = mistura(0.15, 0.20, v) * (1.0 + 0.06 * (a * 4.0).sin() * v);
            vec3(x, y(x) + a.sin() * r - 0.07 * v, a.cos() * r * 0.85 + 0.03)
        });
        m.somar(manga.normais(70.0).pintar(Mat::Jeans, azul * 0.92).dois_lados().vento(|p| (p.x.abs() - 0.2) * 0.35));
        // Mão de palha.
        for k in 0..7 {
            let para = vec3(s, d.mm(0.75) - 0.15, d.mm(0.75)).normalize();
            let de = vec3(s * 0.60, y(s * 0.60) - 0.05, 0.03);
            m.somar(tubo(&[de, de + para * d.entre(0.24, 0.36) - Vec3::Y * 0.02 * k as f32], |t| 0.016 * (1.0 - 0.6 * t), 4, Ponta::Aberta).pintar(Mat::Palha, cor::hex(0xD2AE62)));
        }
    }
    // Palha saindo por baixo do casaco.
    for k in 0..12 {
        let a = TAU * k as f32 / 12.0 + d.mm(0.2);
        let e = vec3(a.cos() * 0.36, 0.0, a.sin() * 0.28);
        m.somar(tubo(&[e + Vec3::Y * 0.66, e * 1.15 + Vec3::Y * d.entre(0.36, 0.46)], |t| 0.018 * (1.0 - 0.5 * t), 4, Ponta::Aberta).pintar(Mat::Palha, cor::hex(0xC9A256)));
    }
    m.somar(retalho(0.24, 0.22, Mat::Feltro, cor::FELTRO_MOSTARDA, cor::LINHA, 8).girar_x(-14.0).mover(-0.14, 0.88, 0.335));
    m.somar(retalho(0.20, 0.20, Mat::Linho, cor::hex(0xB8574A), cor::LINHA, 9).girar_x(-14.0).girar_y(16.0).mover(0.17, 0.72, 0.350));
    // Cachecol, cabeça de saco com olho de botão e um chapéu de palha furado.
    m.somar(rosca(0.17, 0.065, 18, 7).escalar(1.0, 1.0, 0.9).girar_x(6.0).mover(0.0, 1.40, 0.02).pintar(Mat::Trico, cor::hex(0xB23A2C)));
    m.somar(superficie(3, 5, |u, v| vec3(0.10 + 0.13 * u + 0.04 * v, 1.40 - 0.42 * v, 0.20 + 0.03 * (v * 5.0).sin())).dois_lados().pintar(Mat::Trico, cor::hex(0xB23A2C)).vento(|p| (1.4 - p.y).max(0.0)));
    let cabeca = saco(0.27, 0.62, Mat::Linho, cor::hex(0xD9C79C), 6).girar_x(180.0).mover(0.0, 1.98, 0.02);
    m.somar(cabeca);
    m.somar(botao_gordo(0.072, 4, cor::hex(0x2F2A28), cor::LINHA).mover(-0.10, 1.72, 0.285));
    m.somar(botao_gordo(0.056, 2, cor::hex(0x7A3A2E), cor::LINHA).mover(0.105, 1.73, 0.285));
    m.somar(fio(&[vec3(-0.12, 1.60, 0.275), vec3(-0.03, 1.565, 0.29), vec3(0.06, 1.575, 0.29), vec3(0.13, 1.62, 0.27)], 0.013, 9, 4, Mat::Corda, cor::hex(0x3A2A22)));
    for x in [-0.07, 0.0, 0.07] {
        m.somar(fio(&[vec3(x, 1.605, 0.285), vec3(x + 0.005, 1.54, 0.285)], 0.010, 3, 4, Mat::Corda, cor::hex(0x3A2A22)));
    }
    let aba = torno(&[vec2(0.24, 0.02), vec2(0.36, 0.0), vec2(0.46, -0.03), vec2(0.47, -0.01), vec2(0.36, 0.03), vec2(0.25, 0.06), vec2(0.21, 0.24), vec2(0.13, 0.33), vec2(0.0, 0.35)], 22, 60.0).tremer(0.03, 2.4, 9).pintar(Mat::Palha, cor::hex(0xCFA95C));
    let fita = rosca(0.245, 0.026, 18, 5).mover(0.0, 0.085, 0.0).pintar(Mat::Feltro, cor::hex(0x5D7A45));
    m.somar(aba.com(fita).com(flor(0.09, cor::hex(0xD98AA0)).girar_x(70.0).mover(0.10, 0.11, 0.25)).girar_z(-7.0).girar_x(-24.0).mover(0.0, 1.90, -0.05));
    // A lata: tampinha de refrigerante num barbante.
    let prego = vec3(0.76, 1.225, 0.03);
    let disco = torno(&[vec2(0.0, -0.02), vec2(0.15, -0.02), vec2(0.17, 0.0), vec2(0.15, 0.02), vec2(0.0, 0.02)], 16, 40.0).girar_x(90.0).pintar(Mat::Metal, cor::hex(0xC9C6BC));
    let lata = juntar([tubo(&[Vec3::ZERO, -Vec3::Y * 0.30], |_| 0.011, 4, Ponta::Aberta).pintar(Mat::Corda, cor::LINHO), disco.mover(0.0, -0.45, 0.0)]);
    Modelo::novo("espantalho", m).parte("lata", lata, prego, Vec3::Y).ocupa(0.0, 0.0, 0.34).acabar(0.4, 0.5)
}

/// Canteirinho redondo de pedra com três tipos de flor.
pub fn flores() -> Modelo {
    let mut d = Dado::novo(71);
    let mut m = Malha::nova();
    m.somar(torno(&[vec2(0.74, -0.06), vec2(0.70, 0.06), vec2(0.45, 0.12), vec2(0.0, 0.15)], 20, 70.0).tremer(0.03, 3.0, 2).pintar(Mat::Terra, cor::hex(0x54402F)));
    for k in 0..15 {
        let a = TAU * (k as f32 + d.mm(0.2)) / 15.0;
        let t = d.entre(0.17, 0.27);
        m.somar(seixo(vec3(t, t * 0.72, t * 0.8), 80 + k).girar_y(d.f() * 360.0).mover(a.cos() * 0.76, 0.04, a.sin() * 0.76));
    }
    let tons = [cor::hex(0xEDE6D2), cor::hex(0xC8483A), cor::hex(0xD9A23E), cor::hex(0xD98AA0), cor::hex(0x7A68A8)];
    for k in 0..12 {
        let (a, q) = (k as f32 * 2.4, 0.60 * ((k as f32 + 0.6) / 12.0).sqrt());
        let pe = vec3(a.cos() * q, 0.10, a.sin() * q);
        let alto = d.entre(0.34, 0.62) - q * 0.12;
        let topo = pe + vec3(a.cos() * 0.08 + d.mm(0.05), alto, a.sin() * 0.08 + d.mm(0.05));
        m.somar(tubo(&[pe, pe.lerp(topo, 0.55) + d.vec3(0.03), topo], |_| 0.017, 4, Ponta::Aberta).pintar(Mat::Folha, cor::FOLHA));
        let c = tons[k % 5];
        let cabeca = if k % 3 == 0 { margarida(0.17, 9, c, cor::hex(0xDDA02E)) } else { flor(0.14, cor::variar(c, &mut d, 0.06)) };
        m.somar(cabeca.girar_x(d.mm(16.0) + 8.0).girar_z(d.mm(16.0)).mover_v(topo + Vec3::Y * 0.01));
        if k % 2 == 0 {
            m.somar(folha(0.26, 0.11, 0.25, 40.0, 4).dois_lados().girar_z(30.0).girar_y(d.f() * 360.0).mover_v(pe).pintar(Mat::Folha, cor::variar(cor::FOLHA, &mut d, 0.15)));
        }
    }
    for k in 0..5 {
        let a = k as f32 * 1.27 + 0.4;
        m.somar(capim(6, 0.30, 90 + k).mover(a.cos() * 0.50, 0.08, a.sin() * 0.50));
    }
    Modelo::novo("flores", m).acabar(0.4, 0.4)
}

/// Seta de feltro que mostra, no chão, para onde vai ficar a frente do que se está pondo. Aponta para +Z.
pub fn seta_frente() -> Modelo {
    let c = [(-0.13, -0.42), (0.13, -0.42), (0.13, 0.04), (0.36, 0.04), (0.0, 0.50), (-0.36, 0.04), (-0.13, 0.04)].map(|(x, y)| vec2(x, y));
    let feltro = chapa(&c, &[], 0.05, 0.016).refinar(0.12).pintar(Mat::Feltro, cor::hex(0xE8B04A));
    let ponto = |a: Vec2, b: Vec2| capsula(a.extend(0.03), b.extend(0.03), 0.011, 5).pintar(Mat::Linho, cor::hex(0xFFF3D6));
    let linha = juntar((0..4).map(|k| k as f32 * 0.12 - 0.33).map(|y| ponto(vec2(0.0, y), vec2(0.0, y + 0.07))));
    Modelo::novo("seta_frente", feltro.com(linha).girar_x(-90.0).girar_y(180.0).mover(0.0, 0.05, 0.0))
}

/// Neve amontoada em cima de um posto. Feita para raio 1; o jogo encolhe conforme varrem.
pub fn monte_neve() -> Modelo {
    let monte = |r: f32, h: f32, s: u32| elipsoide(r, h, r, 9).deformar(move |p| p + ruido_vec(p * 2.1, s) * 0.09).manter(|p| p.y > -0.06);
    let m = juntar([monte(0.92, 0.46, 1), monte(0.52, 0.36, 2).mover(0.42, 0.10, 0.22), monte(0.44, 0.30, 3).mover(-0.46, 0.06, -0.20), monte(0.30, 0.20, 4).mover(-0.30, 0.02, 0.62)]);
    Modelo::novo("monte_neve", m.pintar(Mat::Cera, cor::hex(0xE9EEF1)).tingir(|v| Vec3::splat(0.94 + 0.08 * ruido3(v.p * 6.0, 5)))).acabar(0.5, 0.5)
}

/// Boneco de neve com chapéu de bolota e nariz de pimenta: é ela que sobra quando ele derrete.
pub fn boneco_neve() -> Modelo {
    let neve = cor::hex(0xE9EEF1);
    let bola = |r: f32, y: f32, s: u32| esfera(r, 9).deformar(move |p| p + ruido_vec(p * 1.6 / r, s) * r * 0.07).escalar(1.0, 0.92, 1.0).mover(0.0, y, 0.0).pintar(Mat::Cera, neve).tingir(|v| Vec3::splat(0.94 + 0.08 * ruido3(v.p * 7.0, 5)));
    let mut m = juntar([bola(0.52, 0.42, 3), bola(0.37, 1.06, 4).mover(0.02, 0.0, 0.0), bola(0.27, 1.52, 5).mover(-0.01, 0.0, 0.03)]);
    // A neve que sobrou de fazer o boneco.
    for (k, (x, z, r)) in [(0.50, 0.26, 0.16), (-0.52, 0.18, 0.20), (0.10, 0.54, 0.13), (-0.20, -0.52, 0.18)].into_iter().enumerate() {
        m.somar(elipsoide(r, r * 0.5, r, 4).tremer(0.02, 4.0, k as u32).mover(x, 0.01, z).pintar(Mat::Cera, neve));
    }
    m.somar(noz(0.20, 14, cor::hex(0x9A6A3C)).mover(0.0, 0.10, 0.0).manter(|p| p.y > 0.06).escalar(1.25, 1.1, 1.25).girar_z(8.0).mover(-0.03, 1.66, 0.02));
    for x in [-0.095, 0.095] {
        m.somar(esfera(0.034, 3).mover(x - 0.01, 1.58, 0.285).pintar(Mat::Louca, cor::hex(0x26221F)));
    }
    m.somar(pimenta(&[vec3(-0.01, 1.53, 0.26), vec3(-0.01, 1.54, 0.38), vec3(0.0, 1.51, 0.51), vec3(0.03, 1.55, 0.64)], 0.056, cor::hex(0xC92A1E)));
    m.somar(elipsoide(0.066, 0.036, 0.066, 3).girar_x(90.0).mover(-0.01, 1.53, 0.285).pintar(Mat::Folha, cor::hex(0x5E8A34)));
    for k in 0..5 {
        let a = -0.5 + 0.25 * k as f32;
        m.somar(esfera(0.018, 2).mover(a.sin() * 0.16 - 0.01, 1.435 - 0.028 * (a * 4.0).cos().abs(), 0.275).pintar(Mat::Louca, cor::hex(0x26221F)));
    }
    m.somar(rosca(0.245, 0.062, 22, 7).escalar(1.0, 1.0, 0.96).girar_x(7.0).mover(0.0, 1.30, 0.02).pintar(Mat::Trico, cor::hex(0xB23A2C)));
    m.somar(superficie(3, 6, |u, v| vec3(0.10 + 0.14 * u, 1.29 - 0.42 * v, 0.27 + 0.10 * (v * 1.8).sin())).dois_lados().pintar(Mat::Trico, cor::hex(0xB23A2C)).cada(|v| if (v.p.y * 12.0).rem_euclid(1.0) < 0.3 { v.cor = cor::hex(0xE3D3AE) }).vento(|p| (1.3 - p.y).max(0.0) * 0.6));
    for (y, z) in [(1.12, 0.375), (0.96, 0.372)] {
        m.somar(botao_gordo(0.055, 4, cor::hex(0x3F6E88), cor::LINHA).mover(0.02, y, z));
    }
    for s in [-1.0f32, 1.0] {
        let ombro = vec3(s * 0.32, 1.12, 0.04);
        let mao = ombro + vec3(s * 0.48, 0.30 + 0.10 * s, 0.10);
        m.somar(tubo(&curva(&[ombro - vec3(s * 0.08, 0.02, 0.0), ombro + vec3(s * 0.22, 0.10, 0.06), mao], 6), |t| 0.028 - 0.008 * t, 5, Ponta::Plana).pintar(Mat::Casca, cor::hex(0x6A4E38)));
        for g in [-0.5f32, 0.5] {
            m.somar(tubo(&[mao - vec3(s * 0.06, 0.03, 0.0), mao + vec3(s * 0.10, 0.10 * g + 0.06, 0.08 * g)], |_| 0.014, 4, Ponta::Aberta).pintar(Mat::Casca, cor::hex(0x6A4E38)));
        }
    }
    Modelo::novo("boneco_neve", m).ocupa(0.0, 0.0, 0.52).acabar(0.4, 0.5)
}
