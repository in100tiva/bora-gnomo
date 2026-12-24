//! Esqueleto comum dos gnomos e dos ladrões: ossos, medidas, pose e as matrizes que o motor recebe.
//!
//! Frente = +Z, cima = +Y e a ESQUERDA do personagem = +X. Em repouso os braços abrem 35° para baixo e
//! para fora, e todo osso tem os eixos alinhados com os do modelo. Assim, girar em X positivo inclina
//! para a frente o que está acima do osso e joga para trás o que pende dele (braço, perna).
use crate::cor;
use crate::formas::{capsula, esfera};
use crate::malha::{Malha, juntar};
use crate::material::Mat;
use glam::{Affine3A, EulerRot, Quat, Vec3, vec3};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Osso {
    Raiz,
    Quadril,
    Barriga,
    Peito,
    /// Gira no pescoço.
    Cabeca,
    Gorro1,
    Gorro2,
    Gorro3,
    Barba,
    /// Boca aberta = escala 1; fechada = escala Y perto de 0.
    Boca,
    /// Girar em X fecha: 0 = aberta, 95 = fechada.
    PalpebraE,
    PalpebraD,
    SobrancelhaE,
    SobrancelhaD,
    BracoE,
    AntebracoE,
    MaoE,
    BracoD,
    AntebracoD,
    MaoD,
    CoxaE,
    CanelaE,
    PeE,
    CoxaD,
    CanelaD,
    PeD,
    Cachecol,
    /// Ferramenta ou carga na mão direita.
    Item,
}

pub const N: usize = 28;
pub const PAI: [u8; N] = [0, 0, 1, 2, 3, 4, 5, 6, 4, 4, 4, 4, 4, 4, 3, 14, 15, 3, 17, 18, 1, 20, 21, 1, 23, 24, 3, 19];

/// Proporções em u. O padrão é um adulto de 1 u sem gorro.
#[derive(Clone, Copy, Debug)]
pub struct Medidas {
    /// Chão até o quadril.
    pub perna: f32,
    /// Quadril até o pescoço.
    pub tronco: f32,
    /// Pescoço até o topo do crânio.
    pub cabeca: f32,
    /// Meia largura dos ombros e meia distância entre as pernas.
    pub ombro: f32,
    pub quadril: f32,
    /// Ombro até o punho.
    pub braco: f32,
    /// Altura do gorro acima do crânio.
    pub gorro: f32,
    /// Olho esquerdo, a partir do pescoço.
    pub olho: Vec3,
}

impl Default for Medidas {
    fn default() -> Self {
        Medidas { perna: 0.28, tronco: 0.40, cabeca: 0.32, ombro: 0.175, quadril: 0.085, braco: 0.36, gorro: 0.44, olho: vec3(0.062, 0.15, 0.155) }
    }
}

pub type Repouso = [Vec3; N];

impl Medidas {
    /// Centro de cada osso em repouso, no espaço do modelo.
    pub fn repouso(&self) -> Repouso {
        let m = self;
        let pescoco = m.perna + m.tronco;
        let topo = pescoco + m.cabeca * 0.80;
        let (s, c) = 35f32.to_radians().sin_cos();
        let ombro = |l: f32| vec3(l * m.ombro, m.perna + m.tronco * 0.86, 0.0);
        let braco = |l: f32, t: f32| ombro(l) + vec3(l * s, -c, 0.0) * m.braco * t;
        let olho = |l: f32| vec3(l * m.olho.x, pescoco + m.olho.y, m.olho.z - 0.02);
        let perna = |l: f32, t: f32| vec3(l * m.quadril, m.perna * t, 0.0);
        let y = |y: f32, z: f32| vec3(0.0, y, z);
        [
            Vec3::ZERO,
            y(m.perna, 0.0),
            y(m.perna + m.tronco * 0.28, 0.0),
            y(m.perna + m.tronco * 0.62, 0.0),
            y(pescoco, 0.0),
            y(topo, -0.01),
            y(topo + m.gorro * 0.45, -0.02),
            y(topo + m.gorro * 0.78, -0.03),
            y(pescoco + m.cabeca * 0.24, m.olho.z * 0.75),
            y(pescoco + m.cabeca * 0.24, m.olho.z),
            olho(1.0),
            olho(-1.0),
            olho(1.0) + Vec3::Y * 0.055,
            olho(-1.0) + Vec3::Y * 0.055,
            braco(1.0, 0.0),
            braco(1.0, 0.5),
            braco(1.0, 1.0),
            braco(-1.0, 0.0),
            braco(-1.0, 0.5),
            braco(-1.0, 1.0),
            perna(1.0, 1.0),
            perna(1.0, 0.55),
            perna(1.0, 0.16),
            perna(-1.0, 1.0),
            perna(-1.0, 0.55),
            perna(-1.0, 0.16),
            vec3(0.05, m.perna + m.tronco * 0.95, 0.12),
            braco(-1.0, 1.0) + vec3(-s, -c, 0.0) * 0.06,
        ]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Membro {
    BracoE,
    BracoD,
    PernaE,
    PernaD,
}

/// Giro, deslocamento e escala de cada osso em relação ao pai. `Pose::nova()` é o repouso.
#[derive(Clone, Debug)]
pub struct Pose {
    pub g: [Quat; N],
    pub t: [Vec3; N],
    pub s: [Vec3; N],
}

impl Default for Pose {
    fn default() -> Self {
        Self::nova()
    }
}

impl Pose {
    pub fn nova() -> Self {
        Pose { g: [Quat::IDENTITY; N], t: [Vec3::ZERO; N], s: [Vec3::ONE; N] }
    }
    /// Soma um giro em graus (X, depois Y, depois Z, nos eixos do modelo) ao que o osso já tem.
    pub fn girar(&mut self, o: Osso, x: f32, y: f32, z: f32) -> &mut Self {
        let q = Quat::from_euler(EulerRot::ZYX, z.to_radians(), y.to_radians(), x.to_radians());
        self.g[o as usize] = q * self.g[o as usize];
        self
    }
    /// Gira o braço direito como espelho do esquerdo: escreva os graus do lado esquerdo.
    pub fn girar_par(&mut self, e: Osso, d: Osso, x: f32, y: f32, z: f32) -> &mut Self {
        self.girar(e, x, y, z).girar(d, x, -y, -z)
    }
    pub fn mover(&mut self, o: Osso, x: f32, y: f32, z: f32) -> &mut Self {
        self.t[o as usize] += vec3(x, y, z);
        self
    }
    pub fn escalar(&mut self, o: Osso, x: f32, y: f32, z: f32) -> &mut Self {
        self.s[o as usize] *= vec3(x, y, z);
        self
    }
    /// 0 = olho aberto, 1 = fechado.
    pub fn palpebras(&mut self, k: f32) -> &mut Self {
        self.girar(Osso::PalpebraE, 95.0 * k, 0.0, 0.0).girar(Osso::PalpebraD, 95.0 * k, 0.0, 0.0)
    }

    /// Posição e giro de cada osso no espaço do modelo.
    pub fn mundo(&self, rep: &Repouso) -> [Affine3A; N] {
        let mut w = [Affine3A::IDENTITY; N];
        for i in 0..N {
            let pai = PAI[i] as usize;
            let d = if i == 0 { rep[0] } else { rep[i] - rep[pai] };
            let l = Affine3A::from_scale_rotation_translation(self.s[i], self.g[i], d + self.t[i]);
            w[i] = if i == 0 { l } else { w[pai] * l };
        }
        w
    }
    /// Matrizes que levam cada vértice do repouso para a pose. É o que vai para `Cena::ossos`.
    pub fn matrizes(&self, rep: &Repouso) -> [Affine3A; N] {
        let w = self.mundo(rep);
        std::array::from_fn(|i| w[i] * Affine3A::from_translation(-rep[i]))
    }
    /// Onde fica um ponto preso ao osso. `p` é relativo ao centro do osso.
    pub fn ponto(&self, rep: &Repouso, o: Osso, p: Vec3) -> Vec3 {
        self.mundo(rep)[o as usize].transform_point3(p)
    }

    /// Mistura duas poses: 0 = esta, 1 = a outra.
    pub fn misturar(&self, o: &Pose, k: f32) -> Pose {
        Pose { g: std::array::from_fn(|i| self.g[i].lerp(o.g[i], k)), t: std::array::from_fn(|i| self.t[i].lerp(o.t[i], k)), s: std::array::from_fn(|i| self.s[i].lerp(o.s[i], k)) }
    }

    /// Leva a mão (ou o pé) até `alvo`, no espaço do modelo, dobrando o cotovelo (ou joelho) para o
    /// lado de `dobra`. Chame depois de acertar tronco e raiz. Longe demais, o membro só estica.
    pub fn alcancar(&mut self, rep: &Repouso, m: Membro, alvo: Vec3, dobra: Vec3) -> &mut Self {
        let a = match m {
            Membro::BracoE => 14,
            Membro::BracoD => 17,
            Membro::PernaE => 20,
            Membro::PernaD => 23,
        };
        let w = self.mundo(rep);
        let rp = Quat::from_mat3a(&w[PAI[a] as usize].matrix3).normalize();
        let o = Vec3::from(w[a].translation);
        let (v1, v2) = (rep[a + 1] - rep[a], rep[a + 2] - rep[a + 1]);
        let (l1, l2) = (v1.length(), v2.length());
        let u = (alvo - o).normalize_or(-Vec3::Y);
        let d = (alvo - o).length().clamp((l1 - l2).abs() + 1e-3, (l1 + l2) * 0.999);
        let ca = ((l1 * l1 + d * d - l2 * l2) / (2.0 * l1 * d)).clamp(-1.0, 1.0);
        let lado = (dobra - u * dobra.dot(u)).normalize_or(u.any_orthonormal_vector());
        let cotovelo = o + (u * ca + lado * (1.0 - ca * ca).sqrt()) * l1;
        let (d1, d2) = ((cotovelo - o) / l1, (o + u * d - cotovelo).normalize());
        let r1 = Quat::from_rotation_arc(rp * (v1 / l1), d1) * rp;
        let r2 = Quat::from_rotation_arc(r1 * (v2 / l2), d2) * r1;
        self.g[a] = (rp.inverse() * r1).normalize();
        self.g[a + 1] = (r1.inverse() * r2).normalize();
        self
    }
    /// Faz o osso apontar para uma direção fixa do modelo, não importa como estão os pais.
    pub fn orientar(&mut self, rep: &Repouso, o: Osso, q: Quat) -> &mut Self {
        let w = self.mundo(rep);
        let rp = Quat::from_mat3a(&w[PAI[o as usize] as usize].matrix3).normalize();
        self.g[o as usize] = (rp.inverse() * q).normalize();
        self
    }
}

/// Prende uma peça comprida (gorro, barba, cachecol) a uma fila de ossos. `macio` é a largura da junta
/// em u. Passe os ossos do mais perto do corpo para a ponta.
pub fn prender(m: Malha, rep: &Repouso, fila: &[Osso], macio: f32) -> Malha {
    let p: Vec<Vec3> = fila.iter().map(|o| rep[*o as usize]).collect();
    m.cada(|v| {
        // Último osso cujo centro o vértice já passou, medido na direção do osso anterior.
        let mut k = 0;
        for i in 1..p.len() {
            if (v.p - p[i]).dot((p[i] - p[i - 1]).normalize_or(Vec3::Y)) > 0.0 {
                k = i;
            }
        }
        let junta = |i: usize| (v.p - p[i]).dot((p[i] - p[i - 1]).normalize_or(Vec3::Y));
        let (mut b, mut peso) = (k, 0.0);
        if k > 0 && junta(k) < macio {
            (b, peso) = (k - 1, 0.5 - 0.5 * junta(k) / macio);
        } else if k + 1 < p.len() && -junta(k + 1) < macio {
            (b, peso) = (k + 1, 0.5 + 0.5 * junta(k + 1) / macio);
        }
        v.ossos = [fila[k] as u8, fila[b] as u8];
        v.peso = peso;
    })
}

/// Boneco de palitos preso ao esqueleto, para testar gestos antes de existir o gnomo.
pub fn boneco(m: &Medidas) -> Malha {
    let r = m.repouso();
    let liga = |a: usize, b: usize, g: f32, c: Vec3| capsula(r[a], r[b], g, 8).pintar(Mat::Barro, c).osso(a as u8);
    let bola = |o: usize, d: Vec3, g: f32, c: Vec3| esfera(g, 5).mover_v(r[o] + d).pintar(Mat::Barro, c).osso(o as u8);
    let (azul, pele, gorro) = (cor::FELTRO_AZUL, cor::PELE, cor::FELTRO_VERMELHO);
    juntar([
        bola(1, Vec3::ZERO, 0.15, cor::COURO),
        bola(2, Vec3::ZERO, 0.17, azul),
        bola(3, Vec3::ZERO, 0.15, azul),
        bola(4, vec3(0.0, m.cabeca * 0.5, 0.0), m.cabeca * 0.5, pele),
        bola(4, vec3(0.0, m.cabeca * 0.42, m.cabeca * 0.52), 0.05, cor::PELE_ROSADA),
        liga(5, 6, 0.11, gorro),
        liga(6, 7, 0.07, gorro),
        capsula(r[7], r[7] + Vec3::Y * m.gorro * 0.22, 0.04, 8).pintar(Mat::Barro, gorro).osso(7),
        bola(10, vec3(0.0, 0.0, 0.02), 0.022, Vec3::splat(0.02)),
        bola(11, vec3(0.0, 0.0, 0.02), 0.022, Vec3::splat(0.02)),
        liga(14, 15, 0.055, azul),
        liga(15, 16, 0.05, azul),
        bola(16, vec3(0.03, -0.045, 0.0), 0.06, pele),
        liga(17, 18, 0.055, azul),
        liga(18, 19, 0.05, azul),
        bola(19, vec3(-0.03, -0.045, 0.0), 0.06, pele),
        liga(20, 21, 0.07, cor::JEANS),
        liga(21, 22, 0.065, cor::JEANS),
        bola(22, vec3(0.0, 0.0, 0.05), 0.065, cor::COURO_ESCURO),
        liga(23, 24, 0.07, cor::JEANS),
        liga(24, 25, 0.065, cor::JEANS),
        bola(25, vec3(0.0, 0.0, 0.05), 0.065, cor::COURO_ESCURO),
    ])
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn repouso_nao_mexe_e_o_adulto_mede_um() {
        let r = Medidas::default().repouso();
        for m in Pose::nova().matrizes(&r) {
            assert!(m.abs_diff_eq(Affine3A::IDENTITY, 1e-5));
        }
        let m = Medidas::default();
        assert!((m.perna + m.tronco + m.cabeca - 1.0).abs() < 1e-5);
        assert!(PAI.iter().enumerate().skip(1).all(|(i, &p)| (p as usize) < i));
    }

    #[test]
    fn mao_chega_no_alvo_com_o_tronco_torto() {
        let r = Medidas::default().repouso();
        let mut p = Pose::nova();
        p.girar(Osso::Peito, 20.0, 15.0, 0.0).girar(Osso::Quadril, 10.0, 0.0, 5.0);
        let alvo = vec3(0.10, 0.62, 0.26);
        p.alcancar(&r, Membro::BracoE, alvo, -Vec3::Y);
        assert!(p.ponto(&r, Osso::MaoE, Vec3::ZERO).distance(alvo) < 1e-3);
        // Fora de alcance: estica na direção certa, sem quebrar.
        p.alcancar(&r, Membro::BracoD, vec3(-3.0, 0.6, 0.0), Vec3::Z);
        assert!(p.g.iter().all(|q| q.is_finite()) && p.ponto(&r, Osso::MaoD, Vec3::ZERO).x < -0.4);
        p.orientar(&r, Osso::MaoE, Quat::IDENTITY);
        let q = Quat::from_mat3a(&p.mundo(&r)[Osso::MaoE as usize].matrix3);
        assert!(q.angle_between(Quat::IDENTITY) < 1e-2);
    }

    #[test]
    fn prender_da_peso_so_perto_da_junta() {
        let r = Medidas::default().repouso();
        let g = capsula(r[5], r[7] + Vec3::Y * 0.1, 0.05, 8).refinar(0.03);
        let g = prender(g, &r, &[Osso::Gorro1, Osso::Gorro2, Osso::Gorro3], 0.06);
        assert!(g.v.iter().all(|v| (0.0..=0.5).contains(&v.peso)));
        assert!(g.v.iter().any(|v| v.ossos[0] == Osso::Gorro3 as u8) && g.v.iter().any(|v| v.ossos[0] == Osso::Gorro1 as u8 && v.peso == 0.0));
    }
}
