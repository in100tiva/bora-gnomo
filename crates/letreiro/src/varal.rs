//! O varal: corda frouxa, varas tortas e pregadores de roupa.
use forja::prelude::*;

/// Raio da corda.
const CORDA: f32 = 0.055;

/// Corda entre duas varas. Cada carga (x, peso) faz um bico onde está presa.
pub struct Varal {
    pub a: Vec3,
    pub b: Vec3,
    pub cargas: Vec<(f32, f32)>,
}

impl Varal {
    /// Por onde a corda passa em `x`.
    pub fn em(&self, x: f32) -> Vec3 {
        let t = |x: f32| (x - self.a.x) / (self.b.x - self.a.x);
        // Corda com cargas desenha o diagrama de momento de uma viga apoiada nas duas pontas.
        let desce: f32 = self.cargas.iter().map(|&(c, peso)| peso * t(x.min(c)) * (1.0 - t(x.max(c)))).sum();
        self.a.lerp(self.b, t(x)) - Vec3::Y * (desce + 0.35 * t(x) * (1.0 - t(x)))
    }
    pub fn malha(&self) -> Malha {
        let l: Vec<Vec3> = (0..=120).map(|k| self.em(mistura(self.a.x, self.b.x, k as f32 / 120.0))).collect();
        corda(&l, CORDA, cor::LINHO)
    }
}

/// Pregador de roupa na corda, que passa pela origem ao longo de X. As garras descem para -Y.
pub fn pregador(semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let c = cor::variar(cor::MADEIRA_CLARA, &mut d, 0.12);
    // Metade da frente vista de lado: x é a distância do meio, y a altura.
    let perfil = [(0.040, -0.27), (0.085, -0.28), (0.120, -0.14), (0.124, 0.055), (0.108, 0.07), (0.108, 0.10), (0.126, 0.115), (0.180, 0.36), (0.158, 0.385), (0.122, 0.355), (0.048, 0.13), (0.045, 0.06), (0.070, 0.0), (0.045, -0.06)].map(|(x, y)| vec2(x, y));
    let metade = chapa(&perfil, &[], 0.15, 0.0115).cada(|v| if v.n.z.abs() > 0.8 { v.uv = vec2(v.p.y, v.p.x) }).girar_y(-90.0).pintar(Mat::Madeira, c);
    let (x, z) = (0.086, 0.118);
    let mut volta: Vec<Vec3> = arredondar(&[vec2(-x, z), vec2(x, z), vec2(x, -z), vec2(-x, -z)], 0.03, 1, true).iter().map(|p| vec3(p.x, 0.085, p.y)).collect();
    volta.push(volta[0]);
    let mola = tubo(&volta, |_| 0.016, 5, Ponta::Aberta).com(capsula(vec3(-0.085, 0.085, 0.0), vec3(0.085, 0.085, 0.0), 0.036, 6)).pintar(Mat::Metal, cor::LATA);
    juntar([metade.clone(), metade.girar_y(180.0), mola]).deslocar_uv(d.f(), d.f()).girar_z(d.mm(6.0))
}

/// Barbante ou linha por vários pontos.
pub fn fio(pts: &[Vec3], r: f32, n: usize, c: Vec3) -> Malha {
    tubo(&curva(pts, n), |_| r, 5, Ponta::Redonda).pintar(Mat::Corda, c)
}

/// Vara torta fincada no chão, que passa pelos pontos, com uma forquilha brotando no alto, do lado `s`.
/// Em cada ponto de `nos` uma corda dá três voltas nela e sobra uma ponta.
pub fn vara(pts: &[Vec3], nos: &[Vec3], s: f32, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let broto = nos[0] + vec3(s * 0.24, 0.24, 0.05);
    let mut m = galho(pts, 0.15, 0.085, 2, semente).com(galho(&[nos[0] - Vec3::Y * 0.42, nos[0] + vec3(s * 0.13, -0.04, 0.02), broto], 0.075, 0.045, 0, semente + 1));
    for p in nos {
        let voltas: Vec<Vec3> = (0..=30).map(|k| k as f32 / 10.0).map(|t| Quat::from_rotation_y(t * TAU) * Vec3::X * 0.139 + Vec3::Y * (t - 1.5) * 0.076).collect();
        m.somar(tubo(&voltas, |_| 0.04, 6, Ponta::Redonda).pintar(Mat::Corda, cor::LINHO).girar_z(d.mm(8.0)).mover_v(*p));
        m.somar(fio(&[*p + vec3(0.0, -0.05, 0.13), *p + vec3(-s * 0.05, -0.20, 0.19), *p + vec3(-s * 0.02, -0.42, 0.16)], 0.035, 6, cor::LINHO));
    }
    for (g, t) in [(15.0, 0.28), (70.0, 0.24), (130.0, 0.29)] {
        let g = if s > 0.0 { g } else { 180.0 - g };
        m.somar(folha(t, t * 0.6, 0.3, 40.0, 5).pintar(Mat::Folha, cor::variar(cor::FOLHA, &mut d, 0.15)).dois_lados().vento(|p| p.x * 1.5).girar_x(60.0).girar_z(g).mover_v(broto));
    }
    m.com(pe(semente).mover(pts[0].x, 0.0, pts[0].z))
}

/// Terra, pedras, musgo e capim que firmam a vara no chão.
fn pe(semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let mut m = elipsoide(0.38, 0.11, 0.33, 4).tremer(0.04, 2.5, semente as u32).pintar(Mat::Terra, cor::TERRA);
    for k in 0..8 {
        let (a, t) = (TAU * (k as f32 + d.mm(0.3)) / 8.0, d.entre(0.09, 0.16));
        let (mat, c) = if k % 3 == 1 { (Mat::Musgo, cor::hex(0x4A5430)) } else { (Mat::Pedra, cor::PEDRA) };
        let torrao = elipsoide(t, t * 0.65, t * 0.85, 3).tremer(t * 0.2, 0.6 / t, d.u() % 99).girar_y(d.f() * 90.0).pintar(mat, cor::variar(c, &mut d, 0.2)).triplanar();
        m.somar(torrao.mover(a.cos() * 0.33, 0.04, a.sin() * 0.29));
    }
    for _ in 0..14 {
        let (a, h) = (d.f() * TAU, d.entre(0.22, 0.40));
        let e = vec3(a.cos(), 0.0, a.sin());
        let o = e * d.entre(0.16, 0.36) * vec3(1.0, 0.0, 0.86);
        m.somar(tubo(&[o, o + e * h * 0.08 + Vec3::Y * h * 0.5, o + e * h * 0.24 + Vec3::Y * h * 0.85, o + e * h * 0.5 + Vec3::Y * h], |t| 0.022 * (1.0 - t * 0.92), 3, Ponta::Aberta).pintar(Mat::Folha, cor::variar(cor::FOLHA, &mut d, 0.22)).vento(|p| p.y));
    }
    m
}
