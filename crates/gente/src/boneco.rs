//! O molde de cada mania: volumes do corpo e do rosto que `Medidas` não guarda.
use crate::aparencia::{Aparencia, Fase, Jeito};
use forja::esqueleto::{Medidas, Osso, Repouso};
use forja::prelude::*;

/// Volumes de um adulto, em u.
pub struct Feitio {
    /// Meias medidas da barriga e a altura dela no tronco (0 = quadril, 1 = pescoço).
    pub barriga: Vec3,
    pub barriga_em: f32,
    pub peito: Vec3,
    /// Tronco de caixa em vez de pera.
    pub quadrado: bool,
    /// Quanto a roupa de cima desce abaixo do quadril.
    pub saia: f32,
    /// Grossura do braço e da perna, e tamanho da bota: 1 = normal.
    pub membro: f32,
    pub bota: f32,
    /// Meias medidas do nariz, em alturas de cabeça.
    pub nariz: Vec3,
    /// Raio da conta do olho, em alturas de cabeça.
    pub olho: f32,
    /// Altura da borda da pálpebra aberta, em graus acima do centro do olho. Baixo = cara de sono.
    pub palpebra: f32,
    /// Graus de cada sobrancelha (esquerda, direita): positivo = brava, negativo = aflita.
    pub cenho: [f32; 2],
    /// Largura e abertura da boca, em alturas de cabeça.
    pub boca: Vec2,
    /// Quanto os cantos da boca sobem; negativo = emburrado.
    pub sorriso: f32,
}

impl Feitio {
    const BASE: Feitio = Feitio {
        barriga: vec3(0.196, 0.160, 0.186),
        barriga_em: 0.34,
        peito: vec3(0.146, 0.135, 0.124),
        quadrado: false,
        saia: 0.022,
        membro: 1.0,
        bota: 1.0,
        nariz: vec3(0.188, 0.160, 0.185),
        olho: 0.084,
        palpebra: 40.0,
        cenho: [0.0, 0.0],
        boca: vec2(0.19, 0.12),
        sorriso: 0.25,
    };

    pub(crate) fn de(a: &Aparencia) -> Self {
        let b = Self::BASE;
        let mut f = match a.jeito {
            Jeito::Dorminhoco => Feitio { barriga: vec3(0.236, 0.165, 0.226), barriga_em: 0.17, peito: vec3(0.128, 0.150, 0.114), saia: 0.050, palpebra: 14.0, cenho: [-14.0, -10.0], boca: vec2(0.16, 0.15), sorriso: -0.1, ..b },
            Jeito::Teimoso => Feitio { barriga: vec3(0.222, 0.165, 0.172), barriga_em: 0.36, peito: vec3(0.226, 0.125, 0.150), quadrado: true, saia: 0.055, membro: 1.22, bota: 1.10, nariz: vec3(0.215, 0.170, 0.190), palpebra: 26.0, cenho: [24.0, 20.0], boca: vec2(0.22, 0.09), sorriso: -0.8, ..b },
            Jeito::Fingido => Feitio { barriga: vec3(0.146, 0.165, 0.142), barriga_em: 0.32, peito: vec3(0.116, 0.145, 0.102), saia: 0.090, membro: 0.88, nariz: vec3(0.155, 0.165, 0.225), palpebra: 28.0, cenho: [-16.0, 14.0], boca: vec2(0.20, 0.10), sorriso: 0.5, ..b },
            Jeito::Fujao => Feitio { barriga: vec3(0.176, 0.135, 0.164), barriga_em: 0.32, peito: vec3(0.126, 0.118, 0.110), membro: 0.95, bota: 1.28, cenho: [-6.0, -8.0], ..b },
            Jeito::Tagarela => Feitio { barriga: vec3(0.256, 0.195, 0.246), barriga_em: 0.42, peito: vec3(0.170, 0.130, 0.146), membro: 1.06, palpebra: 48.0, cenho: [-10.0, -12.0], boca: vec2(0.40, 0.22), sorriso: 0.45, ..b },
            Jeito::Caprichoso => Feitio { barriga: vec3(0.176, 0.150, 0.162), barriga_em: 0.30, peito: vec3(0.150, 0.140, 0.132), saia: 0.045, membro: 0.95, bota: 0.94, palpebra: 32.0, cenho: [-10.0, 4.0], boca: vec2(0.15, 0.08), ..b },
            Jeito::DoContra => Feitio { cenho: [22.0, -6.0], palpebra: 30.0, boca: vec2(0.20, 0.10), ..b },
            Jeito::Medroso => Feitio { barriga: vec3(0.142, 0.145, 0.134), barriga_em: 0.30, peito: vec3(0.110, 0.120, 0.100), membro: 0.86, bota: 0.96, nariz: vec3(0.165, 0.145, 0.165), olho: 0.112, palpebra: 60.0, cenho: [-24.0, -20.0], boca: vec2(0.15, 0.11), sorriso: -0.5, ..b },
        };
        match a.fase {
            Fase::Crianca => {
                f.nariz *= 0.86;
                f.olho *= 1.16;
                f.palpebra += 8.0;
            }
            Fase::Velho => {
                f.nariz *= vec3(1.12, 1.08, 1.10);
                f.palpebra -= 6.0;
            }
            Fase::Adulto => {}
        }
        f
    }
}

/// O que toda parte precisa saber: quem é, as medidas, os ossos em repouso e o molde.
pub struct Boneco {
    pub a: Aparencia,
    pub m: Medidas,
    pub r: Repouso,
    pub f: Feitio,
    /// Escala do corpo em relação ao adulto.
    pub k: f32,
}

impl Boneco {
    pub fn novo(a: &Aparencia) -> Self {
        let m = a.medidas();
        let k = match a.fase {
            Fase::Crianca => 0.74,
            Fase::Adulto => 1.0,
            Fase::Velho => 0.97,
        };
        Boneco { a: *a, m, r: m.repouso(), f: Feitio::de(a), k }
    }
    pub fn em(&self, o: Osso) -> Vec3 {
        self.r[o as usize]
    }
    /// Ponto da cabeça em alturas de cabeça, a partir do pescoço.
    pub fn rosto(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.em(Osso::Cabeca) + vec3(x, y, z) * self.m.cabeca
    }
    /// Altura no tronco: 0 = quadril, 1 = pescoço.
    pub fn tronco_y(&self, q: f32) -> f32 {
        self.m.perna + self.m.tronco * q
    }
    /// Dado próprio de cada parte: mexer numa não muda as outras.
    pub fn dado(&self, parte: u64) -> Dado {
        Dado::novo(self.a.semente.wrapping_mul(31).wrapping_add(parte * 7919 + self.a.jeito as u64))
    }
    /// Semente de relevo de uma parte. Esquerda e direita saem diferentes.
    pub fn grao(&self, parte: u64, lado: f32) -> u32 {
        self.dado(parte + if lado > 0.0 { 1000 } else { 0 }).u()
    }
}

/// O osso do lado esquerdo (`lado` > 0) ou o do direito.
pub fn par(lado: f32, e: Osso, d: Osso) -> Osso {
    if lado > 0.0 { e } else { d }
}
