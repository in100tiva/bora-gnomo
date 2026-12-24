//! Folhas de poucos triângulos, de um lado só, deitadas no XZ com o cabo na origem e a ponta em +X.
use forja::prelude::*;
use glam::Mat3;

/// Monta a folha com a frente para +Y e as normais macias. A UV evita as mordidas da textura `Folha`,
/// que ficariam iguais em todas as folhas do pé.
fn montar(pts: Vec<(Vec3, f32, f32)>, i: Vec<u32>, c: Vec3) -> Malha {
    let v = pts.into_iter().map(|(p, u, lado)| Vert { p, uv: vec2(u, 0.5 - lado * 0.19), cor: c * (0.72 + 0.45 * u), mat: Mat::Folha, ..Default::default() }).collect();
    Malha { v, i }.normais(180.0)
}

/// Folha em V de 4 triângulos. `dobra` levanta as beiras; `queda` é quanto a ponta desce, em frações do
/// comprimento.
pub fn folha4(comp: f32, larg: f32, dobra: f32, queda: f32, c: Vec3) -> Malha {
    let p = |x: f32, lado: f32| (vec3(x, lado.abs() * dobra * larg * 0.5 / comp - queda * x * x, lado * larg * 0.5 / comp) * comp, x, lado);
    montar(vec![p(0.0, 0.0), p(0.42, 1.0), p(1.0, 0.0), p(0.42, -1.0), p(0.45, 0.0)], vec![4, 0, 1, 4, 1, 2, 4, 2, 3, 4, 3, 0], c)
}

/// Folha de contorno redondo com 6 triângulos.
pub fn folha6(comp: f32, larg: f32, dobra: f32, queda: f32, c: Vec3) -> Malha {
    let p = |x: f32, k: f32, lado: f32| (vec3(x, lado.abs() * k * dobra * larg * 0.5 / comp - queda * x * x, lado * k * larg * 0.5 / comp) * comp, x, lado);
    montar(vec![p(0.0, 0.0, 0.0), p(0.28, 0.9, 1.0), p(0.70, 0.78, 1.0), p(1.0, 0.0, 0.0), p(0.70, 0.78, -1.0), p(0.28, 0.9, -1.0), p(0.48, 0.0, 0.0)], vec![6, 0, 1, 6, 1, 2, 6, 2, 3, 6, 3, 4, 6, 4, 5, 6, 5, 0], c)
}

/// Folha de contorno curvo (40 triângulos), para as poucas que se veem de perto. `queda` em graus.
pub fn folha_fina(comp: f32, larg: f32, dobra: f32, queda: f32, c: Vec3) -> Malha {
    folha(comp, larg, dobra, queda, 5).pintar(Mat::Folha, c).cada(|v| {
        v.cor *= 0.72 + 0.45 * v.uv.x;
        v.uv.y = 0.5 + (v.uv.y - 0.5) * 0.38;
    })
}

/// Folha de carvalho seca, centrada na origem: beira em lóbulos redondos, lados e pontas levantando.
pub fn folha_lobada(comp: f32, larg: f32, c: Vec3) -> Malha {
    const NU: usize = 4;
    const NV: usize = 22;
    let mut k = 0;
    superficie(NU, NV, |u, v| {
        let q = u * 2.0 - 1.0;
        let corpo = (PI * v.powf(1.25)).sin().max(0.0) * 0.92 + 0.07;
        let lobos = 0.72 + 0.28 * (TAU * (4.2 * v + 0.10 * q.signum() + 0.35)).cos();
        let w = larg * 0.5 * corpo * lobos;
        // Rente ao chão no meio; só as pontas enrolam.
        let ponta = (v - 0.45).abs();
        vec3((v - 0.5) * comp, w * q * q * (0.10 + 1.4 * ponta) + 0.30 * comp * ponta.powf(2.4), q * w + 0.05 * comp * (v * 5.0).sin())
    })
    .mat(Mat::Folha)
    .cada(|x| {
        let (u, v) = ((k % (NU + 1)) as f32 / NU as f32, (k / (NU + 1)) as f32 / NV as f32);
        k += 1;
        x.uv = vec2(v, 0.5 + (u - 0.5) * 0.38);
        x.cor = c * (0.78 + 0.34 * (u * 2.0 - 1.0).abs());
    })
}

/// Flor aberta no XZ olhando para +Y: `n` pétalas de ponta redonda e um botão no meio.
pub fn flor(r: f32, n: usize, c: Vec3, miolo: Vec3) -> Malha {
    let l = (PI / n as f32).tan() * 0.50;
    let petala = |k: usize| {
        let p = |x: f32, y: f32, z: f32| Vert { p: vec3(x, y, z) * r, uv: vec2(0.2 + x * 0.6, 0.5 + z * 0.3), cor: c * (0.62 + 0.42 * x), mat: Mat::Cera, ..Default::default() };
        Malha { v: vec![p(0.08, 0.0, 0.0), p(0.60, 0.13, l), p(0.96, 0.05, l * 0.66), p(0.96, 0.05, -l * 0.66), p(0.60, 0.13, -l)], i: vec![0, 1, 2, 0, 2, 3, 0, 3, 4] }.normais(180.0).girar_y(360.0 * k as f32 / n as f32)
    };
    let botao = |a: f32, q: f32, y: f32| Vert { p: vec3(a.cos() * q, y, a.sin() * q) * r, n: vec3(a.cos() * q * 2.0, 1.0, a.sin() * q * 2.0).normalize(), cor: miolo, mat: Mat::Cogumelo, ..Default::default() };
    let mut v = vec![botao(0.0, 0.0, 0.20)];
    v.extend((0..5).map(|k| botao(TAU * k as f32 / 5.0, 0.24, 0.04)));
    let i = (0..5).flat_map(|k| [0, 1 + (k + 1) % 5, 1 + k]).collect();
    juntar((0..n).map(petala)).com(Malha { v, i })
}

/// Nervura em arco: sai da origem subindo `sobe` graus para +X, anda `comp` u e curva `cai` graus até a
/// ponta. Devolve `n` + 1 pontos.
pub fn nervura(comp: f32, sobe: f32, cai: f32, n: usize) -> Vec<Vec3> {
    let mut p = vec![Vec3::ZERO];
    for k in 0..n {
        let a = (sobe - cai * ((k as f32 + 0.5) / n as f32).powf(1.3)).to_radians();
        p.push(p[k] + vec3(a.cos(), a.sin(), 0.0) * comp / n as f32);
    }
    p
}

/// Fronde de samambaia já com os dois lados: `pares` de penas em V, compridas a um terço do caminho.
pub fn fronde(comp: f32, larg: f32, sobe: f32, cai: f32, pares: usize, c: Vec3, d: &mut Dado) -> Malha {
    const N: usize = 9;
    let p = nervura(comp, sobe, cai, N);
    let talo = tubo(&p, |t| comp * 0.012 * (1.0 - t * 0.8), 3, Ponta::Aberta).pintar(Mat::Folha, c * vec3(1.0, 0.75, 0.6)).cada(|v| v.uv = vec2(0.5, 0.40));
    let mut penas = Malha::nova();
    for k in 0..pares {
        let t = 0.09 + 0.90 * (k as f32 + 0.5) / pares as f32;
        let x = t * N as f32;
        let (a, b) = (p[x as usize], p[x as usize + 1]);
        let (o, dir) = (a.lerp(b, x.fract()), (b - a).normalize());
        let cima = Vec3::Z.cross(dir);
        let l = larg * 0.5 * mistura(0.35, 1.0, degrau(0.0, 0.34, t)) * ((1.0 - t) / 0.62).min(1.0).powf(0.8);
        for s in [1.0, -1.0] {
            // As da ponta deitam cada vez mais para a frente.
            let fora = (Vec3::Z * s + dir * (0.30 + 0.9 * t * t + d.mm(0.10))).normalize();
            let q = Quat::from_mat3(&Mat3::from_cols(fora, cima, fora.cross(cima)));
            penas.somar(folha4(l * d.entre(0.92, 1.06), comp / pares as f32 * 1.02, 0.45, 0.30, cor::variar(c, d, 0.10) * (0.78 + 0.40 * t)).girar_x(d.mm(10.0)).girar(q).mover_v(o));
        }
    }
    talo.com(penas.dois_lados())
}
