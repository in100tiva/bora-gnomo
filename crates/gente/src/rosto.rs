//! Rosto: crânio com nariz de batata e orelhas, olhos de conta, pálpebras que fecham, sobrancelhas de lã
//! e a boca que abre e fecha.
use crate::aparencia::{Fase, Jeito};
use crate::bancada::*;
use crate::boneco::{Boneco, par};
use forja::esqueleto::Osso;
use forja::prelude::*;

const BRASA: Vec3 = cor::hex(0xC9543F);

/// Cabeça de uma peça só: crânio, bochechas, queixo, nariz e orelhas.
pub fn cranio(b: &Boneco) -> Malha {
    let (h, f, pele) = (b.m.cabeca, &b.f, b.a.pele);
    let corado = |k: f32| pele.lerp(pele * vec3(1.05, 0.62, 0.52), k);
    let mut d = b.dado(1);
    let mut c = Barro::novo();
    c.amassar(0.012 * h, 2.6 / h, b.a.semente as u32 + 5);
    c.elipsoide(b.rosto(0.0, 0.5, 0.0), vec3(0.52, 0.515, 0.485) * h).cor(pele).osso(Osso::Cabeca as u8);
    for l in [1.0, -1.0] {
        c.elipsoide(b.rosto(l * 0.27, 0.315, 0.25), vec3(0.175, 0.150, 0.165) * h).fundir(0.09 * h);
        c.pinta(b.rosto(l * 0.33, 0.33, 0.38), 0.17 * h, corado(0.95), 0.75);
    }
    c.elipsoide(b.rosto(0.0, 0.13, 0.25), vec3(0.18, 0.125, 0.150) * h).fundir(0.08 * h);
    // Testa que faz aba por cima dos olhos.
    c.elipsoide(b.rosto(0.0, 0.70, 0.24), vec3(0.33, 0.13, 0.20) * h).fundir(0.09 * h);
    for o in [Osso::PalpebraE, Osso::PalpebraD] {
        c.esfera(b.em(o) + vec3(0.0, -0.01 * h, 0.075 * h), (f.olho + 0.050) * h).fundir(0.045 * h).cavar();
    }
    let torto = d.mm(0.02);
    let ponta = b.rosto(torto, 0.405, 0.47 + f.nariz.z * 0.45);
    c.elipsoide(ponta, f.nariz * h).fundir(0.035 * h).cor(corado(0.55));
    for l in [1.0, -1.0] {
        c.elipsoide(ponta + vec3(l * f.nariz.x * 0.66, -0.045, -0.055) * h, f.nariz * vec3(0.50, 0.58, 0.62) * h).fundir(0.030 * h);
        let (gy, gz) = (-l * d.entre(28.0, 40.0), -l * d.entre(6.0, 16.0));
        let q = Quat::from_rotation_y(gy.to_radians()) * Quat::from_rotation_z(gz.to_radians());
        let orelha = b.rosto(l * 0.555, 0.475, -0.03);
        c.elipsoide(orelha, vec3(0.060, 0.150, 0.110) * h).girar(q).cor(corado(0.25)).fundir(0.03 * h);
        c.toco(orelha + q * vec3(0.0, 0.08, 0.0) * h, orelha + q * vec3(l * 0.03, 0.19, -0.05) * h, 0.058 * h, 0.034 * h).fundir(0.05 * h);
        c.elipsoide(orelha + q * vec3(l * 0.052, 0.012, 0.006) * h, vec3(0.040, 0.095, 0.062) * h).girar(q).fundir(0.03 * h).cavar();
        c.pinta(orelha + q * vec3(0.0, 0.12, -0.03) * h, 0.13 * h, corado(0.8), 0.7);
    }
    c.pinta(ponta + Vec3::Z * 0.1 * h, 0.17 * h, corado(1.0), 0.55);
    lapidar(&c, 0.040 * h, 1500).mat(Mat::Pele)
}

/// Conta de vidro virada para +Z, com o centro da bola na origem.
pub fn conta(r: f32, lados: usize) -> Malha {
    let perfil: Vec<Vec2> = (0..=5).map(|k| (100.0 - 20.0 * k as f32).to_radians()).map(|g| vec2(g.sin(), g.cos()) * r).collect();
    torno(&perfil, lados, 90.0).girar_x(90.0).mat(Mat::Louca)
}

/// Casca de bola em volta da origem, polo em +Y, com a borda a `abre` graus do polo.
pub fn casca(r: f32, esp: f32, abre: f32, lados: usize, passos: usize) -> Malha {
    let em = |r: f32, g: f32| vec2(r * g.to_radians().sin(), r * g.to_radians().cos());
    let mut p = vec![em(r - esp, abre - 10.0), em(r - esp * 0.8, abre), em(r, abre + 1.0)];
    p.extend((0..=passos).map(|k| em(r, (abre - 7.0) * (1.0 - k as f32 / passos as f32))));
    torno(&p, lados, 70.0)
}

/// Contas de vidro preto com um ponto de luz.
pub fn olhos(b: &Boneco) -> Malha {
    let r = b.f.olho * b.m.cabeca;
    juntar([Osso::PalpebraE, Osso::PalpebraD].map(|o| {
        let luz = esfera(r * 0.25, 2).mover_v(vec3(0.34, 0.46, 0.80).normalize() * r * 0.97).pintar(Mat::Louca, Vec3::splat(1.0));
        conta(r, 12).cor(cor::hex(0x17120F)).com(luz).mover_v(b.em(o))
    }))
    .osso(Osso::Cabeca as u8)
}

/// Pálpebras de massa. As de cima moram nos ossos `PalpebraE/D`: em repouso ficam guardadas sob a testa
/// e fecham ao girar 95 graus em X. As de baixo são fixas e escondem o fim do curso.
pub fn palpebras(b: &Boneco) -> Malha {
    let r = b.f.olho * b.m.cabeca;
    let (fora, esp) = (r * 1.22, r * 0.16);
    let cor = b.a.pele * vec3(0.97, 0.84, 0.80);
    // Risco dos cílios na beira: desenha o olho aberto e mostra de longe que ele fechou.
    let cilios: Vec<Vec3> = (0..=8).map(|k| rumo(-72.0 + 18.0 * k as f32) * fora * 0.985 + Vec3::Y * r * 0.03).collect();
    let cilios = tubo(&cilios, |t| r * 0.135 * (0.45 + 0.55 * (PI * t).sin()), 4, Ponta::Aberta).cor(cor::hex(0x3A241A));
    let cima = casca(fora, esp, 90.0, 12, 4).cor(cor).com(cilios);
    let baixo = casca(fora * 0.985, esp, 58.0, 10, 2).girar_x(180.0 - 4.0).cor(cor).osso(Osso::Cabeca as u8);
    juntar([(1.0, Osso::PalpebraE), (-1.0, Osso::PalpebraD)].map(|(l, o)| {
        let caida = -l * (30.0 - b.f.palpebra).clamp(0.0, 16.0) * 0.5;
        let cima = cima.clone().girar_x(-b.f.palpebra).girar_z(caida).osso(o as u8);
        cima.com(baixo.clone()).mover_v(b.em(o))
    }))
    .mat(Mat::Pele)
}

/// Sobrancelhas grossas de lã, cada uma no próprio osso.
pub fn sobrancelhas(b: &Boneco, rosto: &Pano) -> Malha {
    let h = b.m.cabeca;
    let grossa: f32 = if b.f.quadrado { 1.35 } else { 1.0 };
    let mut d = b.dado(2);
    juntar([(1.0, Osso::SobrancelhaE, b.f.cenho[0]), (-1.0, Osso::SobrancelhaD, b.f.cenho[1])].map(|(l, o, cenho)| {
        let c = b.em(o);
        let g = (cenho + d.mm(3.0)).to_radians();
        let pts = [(-0.135, -0.018), (-0.045, 0.020), (0.055, 0.020), (0.150, -0.030)].map(|(x, y)| {
            let p = vec2(x * grossa.sqrt(), y).rotate(Vec2::from_angle(g)) * h;
            let p = vec3(c.x + l * p.x, c.y + p.y, 0.0);
            let z = rosto.tocar(p + Vec3::Z, Vec3::NEG_Z).map_or(c.z, |t| t.0.z);
            p + Vec3::Z * (z + 0.018 * h * grossa)
        });
        mecha(&pts, |_| vec3(l * 0.25, 0.25, 1.0), 0.088 * h * grossa, 0.080 * h * grossa, 7, 7).osso(o as u8)
    }))
    .cor(b.a.pelo_cor * 0.94)
}

/// Boca aberta com lábio, língua e, às vezes, dente. Escalar o osso `Boca` em Y até 0,05 deixa só o risco
/// dela fechada, logo abaixo do nariz.
pub fn boca(b: &Boneco, rosto: &Pano) -> Malha {
    let h = b.m.cabeca;
    let c = b.em(Osso::Boca) - Vec3::Y * 0.022 * h;
    let (w, a) = (b.f.boca.x * 0.5 * h, b.f.boca.y * h);
    let frente = rosto.tocar(vec3(0.0, c.y - a * 0.4, 1.0), Vec3::NEG_Z).map_or(c.z, |t| t.0.z);
    let labio = b.a.pele * vec3(0.92, 0.50, 0.44);
    let fundo = cor::hex(0x3B1210);
    // Anéis do meio para fora: raio, relevo e cor.
    let aneis = [(0.02, -0.004, fundo * 0.6), (0.60, -0.002, fundo), (0.86, 0.004, fundo), (0.97, 0.011, labio), (1.12, 0.010, labio), (1.26, -0.012, labio)];
    let curva = |x: f32| -x * x / (0.9 * h);
    let ponto = |ang: f32, k: f32| {
        let (s, co) = ang.sin_cos();
        vec2(co * w * k, s * if s > 0.0 { a * 0.22 } else { a * 0.86 } * k)
    };
    let n = 14;
    let mut k = 0;
    let boca = superficie(n, aneis.len() - 1, |u, v| {
        let t = v * (aneis.len() - 1) as f32;
        let i = (t as usize).min(aneis.len() - 2);
        let (p, q, f) = (aneis[i], aneis[i + 1], t - i as f32);
        let xy = ponto(-u * TAU, mistura(p.0, q.0, f));
        // Sorriso: os cantos sobem (ou caem, no emburrado).
        let canto = b.f.sorriso * a * (xy.x / w).powi(2);
        vec3(xy.x, xy.y + canto, mistura(p.1, q.1, f) * h * 3.0 + curva(xy.x))
    })
    .cada(|v| {
        v.cor = aneis[k / (n + 1)].2;
        k += 1;
    });
    let mut boca = boca.com(elipsoide(w * 0.60, a * 0.20, 0.024 * h, 3).mover(0.0, -a * 0.62, 0.0).cor(BRASA));
    let mut d = b.dado(9);
    let dentes: &[(f32, f32)] = if b.f.boca.x > 0.3 { &[(-0.33, 0.30), (0.35, 0.33)] } else if d.chance(0.4) { &[(0.22, 0.26)] } else { &[] };
    for &(x, l) in dentes {
        boca.somar(elipsoide(w * l, a * 0.17, 0.020 * h, 2).mover(w * x, a * (0.02 + b.f.sorriso * x * x), 0.012 * h).pintar(Mat::Louca, cor::hex(0xF0E6D0)));
    }
    boca.v.iter_mut().filter(|v| v.mat != Mat::Louca).for_each(|v| v.mat = Mat::Pele);
    boca.mover(0.0, c.y, frente + 0.006 * h).osso(Osso::Boca as u8)
}

/// Esparadrapo em xis na bochecha do fingido, que nunca se machucou.
pub fn esparadrapo(b: &Boneco, rosto: &Pano) -> Malha {
    if b.a.jeito != Jeito::Fingido {
        return Malha::nova();
    }
    let h = b.m.cabeca;
    let c = b.rosto(-0.31, 0.375, 0.0);
    juntar([-38.0f32, 47.0].map(|g| {
        let d = Vec2::from_angle(g.to_radians()).extend(0.0) * 0.105 * h;
        let l: Vec<Vec3> = (0..=6).map(|i| c + d * (i as f32 / 3.0 - 1.0)).filter_map(|p| rosto.tocar(p + Vec3::Z, Vec3::NEG_Z)).map(|(p, n)| p + n * 0.006 * h).collect();
        fita(&l, |_, _| vec3(-0.45, 0.0, 1.0), |_| (0.066 * h, 0.020 * h), 4, 4)
    }))
    .pintar(Mat::Papel, cor::hex(0xF2E3C6))
    .osso(Osso::Cabeca as u8)
}

/// Óculos de arame, tortos, na ponta do nariz de parte dos velhos.
pub fn oculos(b: &Boneco) -> Malha {
    let mut d = b.dado(9);
    if b.a.fase != Fase::Velho || d.chance(0.35) {
        return Malha::nova();
    }
    let (h, r) = (b.m.cabeca, 0.0050 * b.k);
    let aro = 0.128 * h;
    let mut m = Malha::nova();
    for l in [1.0, -1.0] {
        let c = b.em(par(l, Osso::PalpebraE, Osso::PalpebraD)) + vec3(l * 0.022, -0.060, 0.165) * h;
        let volta: Vec<Vec3> = (0..=12).map(|k| Vec2::from_angle(TAU * k as f32 / 12.0) * aro).map(|q| c + vec3(q.x, q.y * 0.92, -l * q.x * 0.30)).collect();
        m.somar(tubo(&volta, |_| r, 3, Ponta::Aberta));
        let haste = [c + vec3(l * aro, 0.02 * h, -aro * 0.30), b.rosto(l * 0.545, 0.55, 0.16), b.rosto(l * 0.575, 0.58, -0.04)];
        m.somar(tubo(&haste, |_| r, 3, Ponta::Aberta));
    }
    let y = b.em(Osso::PalpebraE).y - 0.035 * h;
    let ponte: Vec<Vec3> = [-1.0, -0.4, 0.4, 1.0].map(|x: f32| vec3(x * (b.m.olho.x + 0.022 * h - aro * 0.96), y + (1.0 - x * x) * 0.030 * h, b.em(Osso::PalpebraE).z + (0.180 + 0.10 * (1.0 - x * x)) * h)).to_vec();
    m.somar(tubo(&ponte, |_| r, 3, Ponta::Aberta));
    m.pintar(Mat::Metal, cor::LATAO).osso(Osso::Cabeca as u8)
}
