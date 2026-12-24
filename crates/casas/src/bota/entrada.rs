//! A entrada: porta, tampinha de garrafa como marquise, lampião no prego torto e degraus.
use super::costuras::no_cano;
use crate::comum::*;
use forja::prelude::*;

/// Porta de tábuas em arco, soleira em y = 0, face olhando para +Z.
pub fn porta(larg: f32, alt: f32, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let r = larg * 0.5;
    let topo = |x: f32| alt - r + (r * r - x * x).max(0.0).sqrt();
    let n = 5;
    let mut m = Malha::nova();
    // Larguras a olho: cada tábua veio de um caixote.
    let mut corte: Vec<f32> = (0..=n).map(|k| -r + larg * k as f32 / n as f32).collect();
    corte[1..n].iter_mut().for_each(|x| *x += d.mm(larg * 0.03));
    for w in corte.windows(2) {
        let (a, b) = (w[0] + 0.008, w[1] - 0.008);
        let mut p = vec![vec2(a, d.mm(0.02)), vec2(b, d.mm(0.02))];
        p.extend((0..=3).map(|k| mistura(b, a, k as f32 / 3.0)).map(|x| vec2(x, topo(x * 0.985))));
        let c = cor::variar(cor::hex(0x3A827C), &mut d, 0.16);
        m.somar(chapa(&p, &[], 0.09, 0.0118).trocar_uv().escala_uv(2.4, 2.4).deslocar_uv(d.f() * 9.0, d.f() * 9.0).mover(0.0, 0.0, d.mm(0.012)).pintar(Mat::MadeiraPintada, c));
    }
    let mut m = escurecer_frestas(m);
    // Travessas por fora, pregadas.
    for y in [alt * 0.20, alt * 0.60] {
        let i = d.mm(2.5);
        m.somar(caixa(larg * 0.86, 0.12, 0.05, 0.0118).girar_z(i).mover(0.0, y, 0.06).pintar(Mat::MadeiraPintada, cor::hex(0x2C6864)));
        for x in [-0.36, 0.0, 0.36] {
            m.somar(prego(0.026).girar_x(90.0).mover(larg * x, y + x * larg * f32::to_radians(i), 0.088));
        }
    }
    // Argola de latão presa numa bolinha.
    let (x, y) = (r * 0.62, alt * 0.44);
    m.somar(rosca(0.085, 0.02, 14, 5).girar_x(82.0).mover(x, y - 0.06, 0.085).com(esfera(0.036, 3).mover(x, y + 0.02, 0.07)).pintar(Mat::Metal, cor::LATAO));
    m
}

/// Moldura de graveto dobrado em arco, amarrada nas ombreiras.
pub fn moldura(larg: f32, alt: f32) -> Malha {
    let r = larg * 0.5 + 0.075;
    let reto = alt - larg * 0.5;
    let mut p = vec![vec3(-r * 1.02, -0.04, 0.0), vec3(-r * 0.99, reto * 0.5, 0.01)];
    p.extend((0..=8).map(|k| PI - PI * k as f32 / 8.0).map(|a| vec3(a.cos() * r, reto + a.sin() * r, 0.0)));
    p.extend([vec3(r * 1.03, reto * 0.5, 0.0), vec3(r * 0.99, -0.04, 0.0)]);
    let pau = tubo(&curva(&p, 30), |t| 0.085 * (1.0 + 0.12 * (t * 23.0).sin() * (t * 9.0).cos()), 8, Ponta::Plana).tremer(0.02, 3.0, 5).pintar(Mat::Madeira, cor::hex(0xB98C58));
    let no = |s: f32, y: f32| amarrado(0.088, 2, 0.026, 7 + (y * 10.0) as u64).mover(s * r * 1.01, y, 0.0);
    pau.com(no(-1.0, reto * 0.42)).com(no(1.0, reto * 0.72))
}

/// Tampinha de garrafa deitada: disco com borda franzida, topo para +Y.
fn tampinha(r: f32, c: Vec3, topo: Vec3) -> Malha {
    const DENTES: usize = 19;
    let perfil = [(0.02, 0.0), (0.70, 0.004), (0.88, -0.02), (0.97, -0.09), (1.03, -0.20), (1.12, -0.33)];
    let n = perfil.len() - 1;
    let chapinha = superficie(DENTES * 4, n, |u, v| {
        let f = v * n as f32;
        let i = (f as usize).min(n - 1);
        let (x, y) = (mistura(perfil[i].0, perfil[i + 1].0, f - i as f32), mistura(perfil[i].1, perfil[i + 1].1, f - i as f32));
        // Gomo redondo para fora e vinco fundo entre um e outro.
        let franze = degrau(0.84, 1.08, x) * 0.13 * ((u * PI * DENTES as f32).cos().abs() - 0.6);
        let a = u * TAU;
        vec3(a.cos() * (x + franze), y, a.sin() * (x + franze)) * r
    })
    .normais(50.0);
    // A tinta saiu na crista dos dentes, onde o abridor pegou.
    let gastar = |v: &mut Vert| {
        let x = vec2(v.p.x, v.p.z).length() / r + fbm3(v.p * 5.0, 2, 3) * 0.16;
        v.cor = (c * (1.0 + 0.15 * ruido3(v.p * 3.0, 4))).lerp(cor::hex(0x97866F), 0.9 * degrau(1.05, 1.15, x));
    };
    let rotulo = rodela(r * 0.72, 26).girar_x(-90.0).mover(0.0, 0.016 * r, 0.0).pintar(Mat::Louca, topo);
    let estrela: Vec<Vec2> = (0..10).map(|k| Vec2::from_angle(TAU * k as f32 / 10.0 + 0.3) * r * if k % 2 == 0 { 0.50 } else { 0.22 }).collect();
    let (p, t) = triangular(&estrela, &[]);
    let mut selo = Malha::nova();
    selo.v = p.iter().map(|p| Vert { p: vec3(p.x, 0.062 * r, -p.y), uv: *p, ..Default::default() }).collect();
    selo.i = t.iter().flatten().map(|k| *k as u32).collect();
    let avesso = disco(r * 0.98, 20).girar_x(180.0).mover(0.0, -0.10 * r, 0.0).pintar(Mat::Metal, cor::LATA * 0.7);
    juntar([chapinha.mat(Mat::Louca).cada(gastar), rotulo, selo.pintar(Mat::Louca, c), avesso])
}

/// Marquise: a tampinha fincada na parede, escorada por dois fósforos.
pub fn marquise(x: f32, y: f32, z: f32) -> Malha {
    let tampa = tampinha(0.50, cor::hex(0xB23A2C), cor::hex(0xE4D6B4)).girar_y(20.0).girar_x(22.0).girar_z(-3.0).mover(x, y, z);
    let escora = |s: f32, queimado: bool| fosforo(vec3(x + s * 0.62, y - 0.72, z - 0.02), vec3(x + s * 0.42, y - 0.20, z + 0.32), queimado);
    tampa.com(escora(-1.0, false)).com(escora(1.0, true))
}

/// Lampião de vidro pendurado num prego torto. Devolve também o centro da chama.
pub fn lampiao(w: &Parede, g: f32, y: f32) -> (Malha, Vec3) {
    let (p, n) = no_cano(w, g, y);
    let n = vec3(n.x, 0.0, n.z).normalize();
    let ponta = p + n * 0.36 + Vec3::Y * 0.15;
    let haste = tubo(&curva(&[p - n * 0.1, p + n * 0.20, p + n * 0.31 + Vec3::Y * 0.03, ponta + Vec3::Y * 0.03], 10), |_| 0.032, 6, Ponta::Aberta).pintar(Mat::Ferrugem, cor::FERRO);
    let cabeca = prego(0.085).apontar_y(n * 0.35 + Vec3::Y).mover_v(ponta);
    let gancho = p + n * 0.29 + Vec3::Y * 0.03;
    let corpo = lampiao_de_vidro().girar_z(-5.0).girar_x(4.0).mover_v(gancho);
    (haste.com(cabeca).com(corpo), gancho - Vec3::Y * 0.42)
}

/// O lampião em si, pendurado pela origem.
fn lampiao_de_vidro() -> Malha {
    let p = |v: &[(f32, f32)]| v.iter().map(|&(x, y)| vec2(x, y)).collect::<Vec<_>>();
    let latao = |m: Malha| m.pintar(Mat::Metal, cor::LATAO);
    let tampa = latao(torno(&p(&[(0.19, -0.27), (0.20, -0.245), (0.16, -0.205), (0.08, -0.17), (0.055, -0.12), (0.0, -0.11)]), 12, 40.0));
    let base = latao(torno(&p(&[(0.0, -0.62), (0.17, -0.62), (0.185, -0.595), (0.17, -0.555), (0.12, -0.545)]), 12, 40.0));
    let vidro = torno(&p(&[(0.115, -0.56), (0.155, -0.50), (0.165, -0.42), (0.15, -0.33), (0.12, -0.26)]), 12, 60.0).pintar(Mat::Cera, cor::hex(0xFFC766)).brilhar(1.0);
    let arame = |a: f32| {
        let d = vec3(a.cos(), 0.0, a.sin());
        tubo(&[d * 0.17 - Vec3::Y * 0.59, d * 0.195 - Vec3::Y * 0.42, d * 0.18 - Vec3::Y * 0.25], |_| 0.014, 4, Ponta::Aberta)
    };
    let aro = rosca(0.075, 0.016, 12, 5).girar_x(90.0).mover(0.0, -0.06, 0.0);
    juntar([tampa, base, vidro, latao(juntar((0..4).map(|k| arame(0.4 + k as f32 * PI / 2.0)))), latao(aro)])
}

/// Degraus: laje de pedra e uma pedra de dominó por cima. `z` é a beira da sola.
pub fn degraus(x: f32, z: f32) -> Malha {
    let baixa = laje(1.62, 0.98, 0.27, 5).girar_y(5.0).mover(x - 0.10, 0.0, z + 0.56);
    let calco = laje(1.05, 0.52, 0.18, 9).tingir(|_| Vec3::splat(0.75)).mover(x - 0.04, 0.22, z + 0.27);
    juntar([baixa, calco, domino().girar_y(-7.0).mover(x + 0.03, 0.47, z + 0.33)])
}

/// Laje de rio: contorno rolado, topo levemente abaulado e beirada gasta.
fn laje(x: f32, z: f32, alt: f32, semente: u32) -> Malha {
    const VOLTA: usize = 22;
    // (quanto do contorno, quanto da altura), do pé ao meio do topo.
    let perfil = [(0.97, -0.05), (1.02, 0.35), (0.985, 0.80), (0.92, 0.97), (0.62, 1.03), (0.02, 1.06)];
    superficie(VOLTA, perfil.len() - 1, |u, v| {
        let e = Vec2::from_angle(-u * TAU);
        let quina = (e.x.abs().powf(3.4) + e.y.abs().powf(3.4)).powf(-1.0 / 3.4);
        let f = v * (perfil.len() - 1) as f32;
        let i = (f as usize).min(perfil.len() - 2);
        let (r, y) = (mistura(perfil[i].0, perfil[i + 1].0, f - i as f32), mistura(perfil[i].1, perfil[i + 1].1, f - i as f32));
        let torto = 1.0 + 0.13 * ruido3((e * 1.4).extend(y * 0.4), semente);
        let q = e * quina * torto * r * vec2(x, z) * 0.5;
        vec3(q.x, y * alt + 0.05 * ruido3(vec3(q.x, y, q.y) * 1.7, semente + 1), q.y)
    })
    .normais(50.0)
    .pintar(Mat::Pedra, cor::hex(0x9A9488))
    .triplanar()
}

/// Pedra de dominó deitada, 6 e 3: seis moradores, três janelas.
fn domino() -> Malha {
    let (l, w, h) = (1.18, 0.60, 0.19);
    let marfim = caixa(l, h, w, 0.048).pintar(Mat::Louca, cor::hex(0xE6DBBE));
    let ponto = |x: f32, z: f32| rodela(0.055, 9).girar_x(-90.0).mover(x, h * 0.5 + 0.003, z).pintar(Mat::Barro, cor::hex(0x3B3330));
    let mut m = marfim.com(caixa(0.03, 0.02, w * 0.82, 0.006).mover(0.0, h * 0.5 - 0.004, 0.0).pintar(Mat::Barro, cor::hex(0x3B3330)));
    m.somar(esfera(0.04, 3).escalar(1.0, 0.5, 1.0).mover(0.0, h * 0.5 + 0.004, 0.0).pintar(Mat::Metal, cor::LATAO));
    for (x, z) in [(-0.44, -0.18), (-0.295, -0.18), (-0.15, -0.18), (-0.44, 0.18), (-0.295, 0.18), (-0.15, 0.18), (0.15, -0.18), (0.295, 0.0), (0.44, 0.18)] {
        m.somar(ponto(x, z));
    }
    m
}
