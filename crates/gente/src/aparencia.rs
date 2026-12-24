//! Quem é cada gnomo: a mania, a idade, o pelo, as cores e as medidas que saem disso.
use forja::esqueleto::Medidas;
use forja::prelude::*;

/// As oito manias. Cada uma tem de ser reconhecida só pela silhueta.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Jeito {
    Dorminhoco,
    Teimoso,
    Fingido,
    Fujao,
    Tagarela,
    Caprichoso,
    DoContra,
    Medroso,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Fase {
    Crianca,
    Adulto,
    Velho,
}

/// Barba, ou trança para quem não tem barba.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Pelo {
    Nenhum,
    Curta,
    Longa,
    Bigode,
    Tranca,
}

/// Tudo que diferencia um gnomo do outro. A mesma ficha dá sempre a mesma malha.
#[derive(Clone, Copy, Debug)]
pub struct Aparencia {
    pub jeito: Jeito,
    pub fase: Fase,
    pub pelo: Pelo,
    pub pele: Vec3,
    pub pelo_cor: Vec3,
    pub gorro_cor: Vec3,
    pub roupa_cor: Vec3,
    pub calca_cor: Vec3,
    pub semente: u64,
}

/// A cor do gorro de cada mania, na ordem de `Jeito`, e as roupas (blusa e calça) que combinam com ela. Do céu
/// é pelo gorro que se sabe quem é quem: as oito cores são bem diferentes, e a vila só repete mania depois de ter
/// as oito. Nenhum é verde, para não sumir na relva.
const TRAJES: [(Vec3, [[Vec3; 2]; 3]); 8] = [
    (cor::hex(0x6E4878), [[cor::hex(0x47706A), cor::hex(0x7A5236)], [cor::hex(0xCDB890), cor::hex(0x5A6B4C)], [cor::FELTRO_MOSTARDA, cor::hex(0x6B4A3C)]]),
    (cor::hex(0xD29A2E), [[cor::FELTRO_AMEIXA, cor::JEANS], [cor::hex(0xA83A30), cor::hex(0x62503E)], [cor::FELTRO_AZUL, cor::hex(0x6B4A3C)]]),
    (cor::FELTRO_VERMELHO, [[cor::AZUL_PETROLEO, cor::hex(0x6B4F3A)], [cor::hex(0x6A8494), cor::hex(0x6E4C36)], [cor::hex(0xCDB890), cor::hex(0x62503E)]]),
    (cor::FELTRO_LARANJA, [[cor::hex(0x7C979A), cor::hex(0x65493A)], [cor::FELTRO_AZUL, cor::hex(0x75583F)], [cor::hex(0x47706A), cor::hex(0x7A5236)]]),
    (cor::hex(0x3B8480), [[cor::FELTRO_MOSTARDA, cor::hex(0x6B4A3C)], [cor::hex(0xB2592F), cor::hex(0x62503E)], [cor::hex(0x9C3F58), cor::hex(0x65493A)]]),
    (cor::hex(0xDCCFB2), [[cor::AZUL_PETROLEO, cor::hex(0x6B4F3A)], [cor::FELTRO_AMEIXA, cor::hex(0x65493A)], [cor::hex(0xA83A30), cor::JEANS]]),
    (cor::hex(0xB85574), [[cor::hex(0xCDB890), cor::JEANS], [cor::hex(0x47706A), cor::hex(0x7A5236)], [cor::hex(0x7C979A), cor::hex(0x65493A)]]),
    (cor::hex(0x375A94), [[cor::FELTRO_MOSTARDA, cor::hex(0x6B4A3C)], [cor::hex(0xB2592F), cor::hex(0x6B4F3A)], [cor::hex(0xCDB890), cor::hex(0x62503E)]]),
];

const PELES: [Vec3; 6] = [cor::PELE, cor::hex(0xE4AE86), cor::hex(0xD98F6C), cor::hex(0xBB7D55), cor::PELE_ESCURA, cor::hex(0x7E4E35)];

impl Aparencia {
    pub fn sortear(jeito: Jeito, fase: Fase, semente: u64) -> Self {
        use {Fase::*, Jeito::*, Pelo::*};
        let mut d = Dado::novo(semente ^ ((jeito as u64) << 40) ^ ((fase as u64) << 48));
        let pelos: &[Pelo] = match (fase, jeito) {
            (Crianca, _) => &[Nenhum, Tranca],
            (Velho, Caprichoso | Fingido) => &[Longa, Tranca, Bigode],
            (Velho, _) => &[Longa, Tranca],
            (_, Dorminhoco) => &[Longa, Curta, Tranca],
            (_, Teimoso) => &[Curta, Longa, Tranca],
            (_, Fingido) => &[Bigode, Curta, Tranca, Nenhum],
            (_, Fujao) => &[Curta, Nenhum, Tranca],
            (_, Tagarela) => &[Curta, Tranca],
            (_, Caprichoso) => &[Bigode, Bigode, Tranca],
            (_, DoContra) => &[Longa, Bigode, Tranca, Curta],
            (_, Medroso) => &[Nenhum, Bigode, Tranca],
        };
        let fios: &[Vec3] = match fase {
            Velho => &[cor::BARBA_BRANCA, cor::BARBA_BRANCA, cor::hex(0xCFC8BA)],
            Crianca => &[cor::BARBA_RUIVA, cor::CABELO_PALHA, cor::BARBA_CASTANHA],
            Adulto => &[cor::BARBA_RUIVA, cor::BARBA_CASTANHA, cor::CABELO_PALHA, cor::BARBA_CINZA, cor::hex(0x4A3428)],
        };
        let (gorro, roupas) = TRAJES[jeito as usize];
        let [roupa, calca] = *d.escolhe(&roupas);
        // Gorro de velho já tomou muito sol.
        let gorro = if fase == Velho { cor::saturar(gorro, 0.72) * 1.12 } else { gorro };
        Aparencia {
            jeito,
            fase,
            pelo: *d.escolhe(pelos),
            pele: cor::variar(*d.escolhe(&PELES), &mut d, 0.05),
            pelo_cor: cor::variar(*d.escolhe(fios), &mut d, 0.06),
            gorro_cor: cor::variar(gorro, &mut d, 0.07),
            roupa_cor: cor::variar(roupa, &mut d, 0.08),
            calca_cor: cor::variar(calca, &mut d, 0.08),
            semente,
        }
    }

    /// Quanto a barriga avança em relação ao molde: a animação afasta as mãos por isto.
    pub fn peso(&self) -> f32 {
        crate::boneco::Feitio::de(self).barriga.z / 0.186
    }
    pub fn medidas(&self) -> Medidas {
        // perna, tronco, cabeça, ombro, quadril, braço, gorro, olho x e y.
        let [perna, tronco, cabeca, ombro, quadril, braco, gorro, ox, oy] = match self.jeito {
            Jeito::Dorminhoco => [0.235, 0.415, 0.335, 0.158, 0.090, 0.350, 0.30, 0.070, 0.172],
            Jeito::Teimoso => [0.245, 0.400, 0.335, 0.208, 0.100, 0.340, 0.25, 0.070, 0.176],
            Jeito::Fingido => [0.335, 0.420, 0.310, 0.142, 0.070, 0.385, 0.48, 0.062, 0.166],
            Jeito::Fujao => [0.260, 0.325, 0.305, 0.146, 0.088, 0.315, 0.36, 0.066, 0.166],
            Jeito::Tagarela => [0.225, 0.395, 0.355, 0.178, 0.092, 0.335, 0.38, 0.074, 0.188],
            Jeito::Caprichoso => [0.295, 0.390, 0.315, 0.160, 0.080, 0.360, 0.44, 0.066, 0.170],
            Jeito::DoContra => [0.275, 0.390, 0.325, 0.172, 0.086, 0.360, 0.36, 0.068, 0.174],
            Jeito::Medroso => [0.280, 0.365, 0.325, 0.138, 0.074, 0.345, 0.36, 0.076, 0.172],
        };
        // Criança: 0,72 do tamanho com a cabeça quase inteira. Velho: encolheu um pouco.
        let [kp, kt, kc, ko, kb, kg] = match self.fase {
            Fase::Crianca => [0.64, 0.66, 0.84, 0.70, 0.68, 0.92],
            Fase::Adulto => [1.0; 6],
            Fase::Velho => [0.92, 0.93, 1.0, 0.96, 0.97, 1.0],
        };
        let cabeca = cabeca * kc;
        let (ox, oy) = (ox * kc, oy * kc);
        // O olho encosta na frente do crânio: a mesma elipse de `rosto::cranio`.
        let (nx, ny) = (ox / (0.52 * cabeca), (oy - 0.5 * cabeca) / (0.515 * cabeca));
        let oz = 0.485 * cabeca * f32::sqrt((1.0f32 - nx * nx - ny * ny).max(0.0)) + 0.014;
        Medidas { perna: perna * kp, tronco: tronco * kt, cabeca, ombro: ombro * ko, quadril: quadril * ko.max(0.8), braco: braco * kb, gorro: gorro * kg, olho: vec3(ox, oy, oz) }
    }
}
