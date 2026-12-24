//! Cogumelos gordos de colheita, do canteiro e do cesto. Cada um sai de uma receita.
use crate::oficina::no_perfil;
use forja::prelude::*;

/// O que cobre o chapéu.
#[derive(Clone, Copy)]
pub enum Pinta {
    Lisa,
    /// Bolotas claras em alto-relevo.
    Bolotas(usize),
    /// Escamas escuras em anéis, mais juntas no topo.
    Escamas,
}

/// Medidas em fração da altura.
pub struct Receita {
    /// Da beira até o topo: (raio, altura).
    pub copa: &'static [(f32, f32)],
    /// Altura em que as lamelas encontram o pé.
    pub ventre: f32,
    /// Raio do pé embaixo e em cima.
    pub pe: (f32, f32),
    pub cor: u32,
    pub beira: u32,
    pub talo: u32,
    /// Onda da beira.
    pub onda: f32,
    /// Saiote no pé.
    pub anel: bool,
    pub pinta: Pinta,
}

/// Champignon fechado, quase uma bola.
pub const BOTAO: Receita = Receita {
    copa: &[(0.33, 0.42), (0.47, 0.44), (0.53, 0.60), (0.46, 0.83), (0.25, 0.97), (0.0, 1.0)],
    ventre: 0.52,
    pe: (0.27, 0.22),
    cor: 0xDCCBAC,
    beira: 0xC9B08A,
    talo: 0xE6DAC2,
    onda: 0.02,
    anel: false,
    pinta: Pinta::Lisa,
};
pub const AMANITA: Receita = Receita {
    copa: &[(0.50, 0.50), (0.545, 0.57), (0.53, 0.68), (0.43, 0.84), (0.24, 0.96), (0.0, 1.0)],
    ventre: 0.60,
    pe: (0.21, 0.13),
    cor: 0xA3271A,
    beira: 0xC24A28,
    onda: 0.012,
    anel: true,
    pinta: Pinta::Bolotas(11),
    ..BOTAO
};
/// Porcini: pé de barrica e copa de pão assado.
pub const PORCINI: Receita = Receita {
    copa: &[(0.44, 0.52), (0.52, 0.56), (0.55, 0.66), (0.47, 0.84), (0.27, 0.97), (0.0, 1.0)],
    ventre: 0.60,
    pe: (0.29, 0.19),
    cor: 0x643B1E,
    beira: 0xA06C3A,
    talo: 0xD9C294,
    ..BOTAO
};
/// Capuz pontudo que lembra gorro.
pub const CAPUZ: Receita = Receita {
    copa: &[(0.40, 0.30), (0.45, 0.35), (0.41, 0.48), (0.25, 0.70), (0.11, 0.90), (0.0, 1.0)],
    ventre: 0.42,
    pe: (0.17, 0.11),
    cor: 0x3E506E,
    beira: 0x76899C,
    onda: 0.03,
    ..BOTAO
};
/// Funil dourado de beira ondulada.
pub const CANTARELO: Receita = Receita {
    copa: &[(0.50, 0.84), (0.565, 0.92), (0.53, 1.0), (0.34, 0.94), (0.16, 0.80), (0.0, 0.72)],
    ventre: 0.40,
    pe: (0.13, 0.17),
    cor: 0xC47A16,
    beira: 0xE0A033,
    talo: 0xD9A552,
    onda: 0.075,
    ..BOTAO
};
/// Guarda-sol creme de escamas pardas.
pub const PARASSOL: Receita = Receita {
    copa: &[(0.52, 0.66), (0.575, 0.70), (0.52, 0.79), (0.34, 0.89), (0.17, 0.96), (0.0, 1.0)],
    ventre: 0.74,
    pe: (0.14, 0.085),
    cor: 0x8A5C38,
    beira: 0xD8C096,
    talo: 0xCDB58C,
    anel: true,
    pinta: Pinta::Escamas,
    ..BOTAO
};
/// Roxo de almofada, com o miolo afundado.
pub const AMEIXA: Receita = Receita {
    copa: &[(0.46, 0.60), (0.56, 0.64), (0.58, 0.76), (0.47, 0.93), (0.25, 0.99), (0.0, 0.93)],
    ventre: 0.70,
    pe: (0.22, 0.16),
    cor: 0x5B2C47,
    beira: 0x8C5670,
    talo: 0xCDB6BC,
    onda: 0.03,
    ..BOTAO
};
/// Sininho laranja, alto e estreito.
pub const SININHO: Receita = Receita {
    copa: &[(0.30, 0.40), (0.36, 0.42), (0.355, 0.55), (0.30, 0.78), (0.17, 0.95), (0.0, 1.0)],
    ventre: 0.50,
    pe: (0.135, 0.095),
    cor: 0xB9561F,
    beira: 0xD98A45,
    pinta: Pinta::Bolotas(6),
    ..BOTAO
};

/// Cogumelo em pé, base um pouco abaixo de y = 0 para sumir na terra. `lados` = capricho da volta.
pub fn brotar(r: &Receita, alto: f32, lados: usize, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let s = semente as u32;
    let (fase, tomba) = (d.f() * TAU, d.disco(0.10));
    let (rb, yb) = r.copa[0];
    let (pe0, pe1) = r.pe;
    // Perfil fechado num traço só: das lamelas junto do pé, pela beira, até o topo.
    let ventre = [(pe1 * 0.7, r.ventre), (mistura(pe1, rb, 0.5), mistura(r.ventre, yb, 0.4))];
    let linhas = lados * 2 / 3;
    let copa = curva(&ventre.iter().chain(r.copa).map(|&(x, y)| vec3(x, y, 0.0)).collect::<Vec<_>>(), linhas + 1);
    let volta = move |q: Vec3, a: f32| {
        let beira = (q.x / 0.5).powi(2).min(1.3);
        let onda = r.onda * (a * 3.0 + fase).sin() + r.onda * 0.6 * (a * 5.0 - fase * 2.0).sin();
        let torto = 1.0 + 0.07 * ruido3(vec3(a.cos(), a.sin(), q.y * 1.5), s);
        // A copa cede um pouco para um lado.
        let y = q.y + onda * beira + q.x * (a.cos() * tomba.x + a.sin() * tomba.y) * 1.2;
        vec3(q.x * torto * a.cos() + tomba.x * 0.5, y, q.x * torto * a.sin() + tomba.y * 0.5)
    };
    let f = |u: f32, v: f32| volta(no_perfil(&copa, v), -u * TAU);
    let topo = r.copa.iter().map(|c| c.1).fold(0.0, f32::max);
    let (cor, beira, talo) = (cor::variar(cor::hex(r.cor), &mut d, 0.08), cor::hex(r.beira), cor::hex(r.talo));
    // Quantas linhas do traço são lamelas.
    let lamela = copa.iter().position(|q| q.x >= rb * 0.97).unwrap_or(1);
    let w = lados + 1;
    let mut k = 0;
    let chapeu = superficie(lados, linhas, f).trocar_uv().cada(|v| {
        let j = k / w;
        k += 1;
        let q = copa[j];
        if j < lamela {
            (v.mat, v.cor) = (Mat::Barba, talo * 0.92);
        } else {
            let miolo = degrau(0.95, 0.45, q.x / r.copa[1].0.max(rb)) * degrau(yb, topo, q.y).max(0.6);
            let mancha = 1.0 + 0.14 * ruido3(v.p * 5.0, s ^ 3);
            (v.mat, v.cor) = (Mat::Cogumelo, beira.lerp(cor, miolo) * mancha);
        }
    });
    // O pé engorda embaixo e entra na copa.
    let meio = mistura(pe0, pe1, 0.45);
    let talo_p = curva(&[(pe0 * 0.80, -0.07), (pe0, 0.06), (meio, 0.5 * r.ventre), (pe1, r.ventre - 0.06), (pe1 * 0.7, r.ventre + 0.03)].map(|(x, y)| vec3(x, y, 0.0)), 6);
    let segue = |y: f32| tomba * 0.5 * degrau(0.0, r.ventre, y);
    let pe = superficie(lados * 2 / 3, 5, |u, v| {
        let (q, a) = (no_perfil(&talo_p, v), -u * TAU);
        let g = q.x * (1.0 + 0.10 * ruido3(vec3(a.cos() * 1.2, a.sin() * 1.2, q.y * 2.0), s ^ 9));
        vec3(g * a.cos() + segue(q.y).x, q.y, g * a.sin() + segue(q.y).y)
    })
    .trocar_uv()
    .pintar(Mat::Cogumelo, talo)
    .tingir(|v| vec3(1.0, 0.95, 0.88).lerp(Vec3::ONE, degrau(0.0, 0.30, v.p.y)) * mistura(0.68, 1.0, degrau(-0.02, 0.22, v.p.y)));
    let mut m = chapeu.com(pe);
    if r.anel {
        let (y, q) = (yb * 0.80, mistura(pe0, pe1, 0.7));
        let o = segue(y);
        let saiote = [(0.9, 0.05), (1.75, -0.055), (1.6, -0.03), (0.95, 0.09)].map(|(x, h)| vec3(x * q, h, 0.0));
        let volta = superficie(lados * 2 / 3, 3, |u, v| {
            let (p, a) = (no_perfil(&saiote, v), -u * TAU);
            vec3(p.x * a.cos() + o.x, y + p.y + 0.02 * (a * 4.0).sin() * p.x / q, p.x * a.sin() + o.y)
        });
        m.somar(volta.pintar(Mat::Cogumelo, talo));
    }
    m.somar(pintas(r.pinta, &f, lamela as f32 / linhas as f32, lados, talo, cor, &mut d));
    m.escalar_t(alto)
}

/// Bolotas ou escamas presas na pele da copa. `de` = onde a copa começa no traço.
fn pintas(p: Pinta, f: &impl Fn(f32, f32) -> Vec3, de: f32, lados: usize, clara: Vec3, escura: Vec3, d: &mut Dado) -> Malha {
    let (nu, nv) = if lados > 16 { (12, 3) } else { (9, 2) };
    // Gota achatada e irregular, deitada na pele no ponto (u, v).
    let gota = |u: f32, v: f32, r: f32, alto: f32, s: u32| {
        let (u, e) = (u.rem_euclid(1.0).clamp(0.02, 0.98), 0.01);
        let n = (f(u + e, v) - f(u - e, v)).cross(f(u, (v + e).min(1.0)) - f(u, v - e)).normalize_or(Vec3::Y);
        superficie(nu, nv, |u, v| {
            let a = -u * TAU;
            let q = r * (1.0 - v).max(0.01).sqrt() * (1.0 + 0.3 * ruido3(vec3(a.cos(), a.sin(), s as f32) * 1.2, s));
            vec3(q * a.cos(), alto * (v * 1.4 - 0.4), q * a.sin())
        })
        .apontar_y(n)
        .mover_v(f(u, v))
    };
    match p {
        Pinta::Lisa => Malha::nova(),
        Pinta::Bolotas(n) => juntar((0..n).map(|k| {
            // Espiral de girassol: espalha por igual sem alinhar.
            let t = (k as f32 + 0.6) / n as f32;
            let v = mistura(0.97, de + (1.0 - de) * 0.22, t.sqrt()) + d.mm(0.02);
            gota(k as f32 * 0.618 + d.mm(0.03), v, d.entre(0.05, 0.095), 0.026, k as u32)
        }))
        .pintar(Mat::Cogumelo, clara),
        Pinta::Escamas => juntar([(0.95, 1usize), (0.80, 5), (0.62, 8), (0.44, 10)].into_iter().flat_map(|(t, n)| (0..n).map(move |k| (t, n, k))).map(|(t, n, k)| {
            let r = if n == 1 { 0.13 } else { d.entre(0.045, 0.070) };
            gota((k as f32 + d.f() * 0.4 + t * 3.0) / n as f32, mistura(de, 1.0, t), r, 0.014, (n * 20 + k) as u32)
        }))
        .pintar(Mat::Cogumelo, escura * 0.85),
    }
}
