//! O jeito do corpo: uma pose descrita pela intenção (tronco, onde estão as mãos e os pés, a cara)
//! e a conta que a transforma em ossos.
//!
//! Mãos e pés são resolvidos por último, a partir de pontos de apoio. Por isso o contato com o cabo, a
//! barriga, o gorro ou o chão se mantém também no meio do caminho entre duas poses-chave.
use crate::Ator;
use crate::ritmo::Ritmo;
use forja::esqueleto::{Membro, Osso, Pose, Repouso};
use glam::{EulerRot, Mat3, Quat, Vec2, Vec3, vec2, vec3};

/// Ponto onde a palma encosta, medido do centro de um osso.
#[derive(Clone, Copy)]
struct Ancora {
    osso: Osso,
    /// `x` positivo é para fora, nos dois lados do corpo. No osso `Item` vale o eixo da ferramenta.
    p: Vec3,
    /// Para onde o cotovelo aponta, nos eixos do peito (`x` para fora).
    cotovelo: Vec3,
}

/// Mão presa a um ponto, ou a caminho de outro.
#[derive(Clone, Copy)]
pub struct Mao {
    de: Ancora,
    para: Ancora,
    k: f32,
}

/// Palma a (x, y, z) do centro do osso. `Raiz` é o próprio chão do modelo.
pub const fn em(osso: Osso, x: f32, y: f32, z: f32) -> Mao {
    let a = Ancora { osso, p: vec3(x, y, z), cotovelo: vec3(0.7, -0.5, -0.5) };
    Mao { de: a, para: a, k: 0.0 }
}
/// Mão esquerda no cabo da ferramenta, a `y` u da pegada da direita.
pub const fn no_cabo(y: f32) -> Mao {
    em(Osso::Item, 0.0, y, 0.0)
}

impl Mao {
    pub const fn cotovelo(mut self, x: f32, y: f32, z: f32) -> Mao {
        self.de.cotovelo = vec3(x, y, z);
        self.para.cotovelo = vec3(x, y, z);
        self
    }
    /// Desloca o ponto de apoio, para somar um vaivém por cima das poses-chave.
    pub fn mais(mut self, x: f32, y: f32, z: f32) -> Mao {
        self.de.p += vec3(x, y, z);
        self.para.p += vec3(x, y, z);
        self
    }
}

#[derive(Clone, Copy)]
pub struct Pe {
    /// Deslocamento da sola a partir do repouso: x para fora, y para cima, z para a frente.
    pub p: Vec3,
    /// Inclinação em graus: positivo fica na ponta, negativo no calcanhar.
    pub ponta: f32,
    /// Quanto a ponta vira para fora, em graus. O joelho acompanha.
    pub abre: f32,
}

pub const fn pe(x: f32, y: f32, z: f32) -> Pe {
    Pe { p: vec3(x, y, z), ponta: 0.0, abre: 14.0 }
}

impl Pe {
    pub const fn ponta(mut self, graus: f32) -> Pe {
        self.ponta = graus;
        self
    }
    pub const fn abre(mut self, graus: f32) -> Pe {
        self.abre = graus;
        self
    }
}

/// Boca: largura e abertura. O osso em escala 1 é a boca escancarada.
pub const FECHADA: Vec2 = vec2(1.0, 0.05);
pub const SOLTA: Mao = em(Osso::Peito, 0.25, -0.29, 0.03);

/// Uma pose pela intenção. Giros em graus (X, depois Y, depois Z); medidas do adulto padrão, que a
/// conta ajusta a qualquer corpo. Pares são [esquerda, direita].
#[derive(Clone, Copy)]
pub struct Jeito {
    /// O corpo todo, já resolvido: pulo e volta em torno de si.
    pub raiz: Vec3,
    pub gira: f32,
    /// Quadril: deslocamento e giro. O tronco vai junto; os pés ficam.
    pub quadril: Vec3,
    pub quadril_g: Vec3,
    pub barriga: Vec3,
    pub peito: Vec3,
    /// Para onde a cabeça olha, no espaço do modelo: não herda a inclinação do tronco.
    pub cabeca: Vec3,
    /// Estica ou encolhe o pescoço.
    pub pescoco: Vec3,
    pub ombros: f32,
    pub mao: [Mao; 2],
    pub pe: [Pe; 2],
    /// Direção do cabo da ferramenta (+Y do osso `Item`). Zero = acompanha a mão.
    pub cabo: Vec3,
    /// Eixo X da ferramenta. Com o padrão, o fio corta no plano do corpo.
    pub cabo_x: Vec3,
    /// Quanto a mão direita sobe pelo cabo, em u.
    pub pegada: f32,
    /// Tamanho do que está na mão. Em 0, some.
    pub item: f32,
    /// Carga abraçada: o osso `Item` fica a esta distância do meio das duas palmas, de pé.
    pub carga: Option<Vec3>,
    /// Pendurado: a ponta do gorro fica na origem e o resto desce.
    pub preso: bool,
    pub gorro_t: Vec3,
    pub gorro: Vec3,
    /// Giro de cada um dos dois ossos de cima do gorro.
    pub ponta: Vec3,
    pub barba: f32,
    pub boca: Vec2,
    /// 0 = olho aberto, 1 = fechado.
    pub olho: [f32; 2],
    /// Sobrancelhas: altura, em u, e braveza, em graus.
    pub testa: Vec2,
    /// Ar na barriga, 0 a 1.
    pub ar: f32,
}

/// De pé, à toa: barriga para a frente, joelho mole, ponta do pé para fora.
pub const fn base() -> Jeito {
    Jeito {
        raiz: Vec3::ZERO,
        gira: 0.0,
        quadril: vec3(0.0, -0.008, 0.0),
        quadril_g: Vec3::ZERO,
        barriga: vec3(-5.0, 0.0, 0.0),
        peito: vec3(4.0, 0.0, 0.0),
        cabeca: Vec3::ZERO,
        pescoco: Vec3::ZERO,
        ombros: 0.0,
        mao: [SOLTA; 2],
        pe: [pe(0.012, 0.0, 0.0); 2],
        cabo: Vec3::ZERO,
        cabo_x: Vec3::X,
        pegada: 0.0,
        item: 1.0,
        carga: None,
        preso: false,
        gorro_t: Vec3::ZERO,
        gorro: Vec3::ZERO,
        ponta: Vec3::ZERO,
        barba: 0.0,
        boca: FECHADA,
        olho: [0.0; 2],
        testa: Vec2::ZERO,
        ar: 0.0,
    }
}

/// Uma pose-chave: em que quadro, com que ritmo se chega nela e qual é.
pub type Chave = (f32, Ritmo, Jeito);

/// O jeito no quadro `q`. Antes da primeira chave e depois da última, fica parado nela.
pub fn filme(q: f32, chaves: &[Chave]) -> Jeito {
    let k = chaves.partition_point(|c| c.0 <= q).clamp(1, chaves.len() - 1);
    let (a, b) = (&chaves[k - 1], &chaves[k]);
    a.2.entre(&b.2, b.1.em(((q - a.0) / (b.0 - a.0)).clamp(0.0, 1.0)))
}

impl Jeito {
    pub fn entre(&self, o: &Jeito, k: f32) -> Jeito {
        let v = |a: Vec3, b: Vec3| a.lerp(b, k);
        let f = |a: f32, b: f32| a + (b - a) * k;
        let mao = |a: Mao, b: Mao| Mao { de: if a.k < 0.5 { a.de } else { a.para }, para: if b.k < 0.5 { b.de } else { b.para }, k };
        let pe = |a: Pe, b: Pe| Pe { p: v(a.p, b.p), ponta: f(a.ponta, b.ponta), abre: f(a.abre, b.abre) };
        Jeito {
            raiz: v(self.raiz, o.raiz),
            gira: f(self.gira, o.gira),
            quadril: v(self.quadril, o.quadril),
            quadril_g: v(self.quadril_g, o.quadril_g),
            barriga: v(self.barriga, o.barriga),
            peito: v(self.peito, o.peito),
            cabeca: v(self.cabeca, o.cabeca),
            pescoco: v(self.pescoco, o.pescoco),
            ombros: f(self.ombros, o.ombros),
            mao: [mao(self.mao[0], o.mao[0]), mao(self.mao[1], o.mao[1])],
            pe: [pe(self.pe[0], o.pe[0]), pe(self.pe[1], o.pe[1])],
            cabo: v(self.cabo, o.cabo),
            cabo_x: v(self.cabo_x, o.cabo_x),
            pegada: f(self.pegada, o.pegada),
            item: f(self.item, o.item),
            carga: self.carga,
            preso: self.preso,
            gorro_t: v(self.gorro_t, o.gorro_t),
            gorro: v(self.gorro, o.gorro),
            ponta: v(self.ponta, o.ponta),
            barba: f(self.barba, o.barba),
            boca: self.boca.lerp(o.boca, k),
            olho: [f(self.olho[0], o.olho[0]), f(self.olho[1], o.olho[1])],
            testa: self.testa.lerp(o.testa, k),
            ar: f(self.ar, o.ar),
        }
    }

    /// O mesmo gesto com esquerda e direita trocadas.
    pub fn espelho(mut self) -> Jeito {
        for p in [&mut self.raiz, &mut self.quadril, &mut self.pescoco, &mut self.gorro_t, &mut self.cabo] {
            p.x = -p.x;
        }
        for g in [&mut self.quadril_g, &mut self.barriga, &mut self.peito, &mut self.cabeca, &mut self.gorro, &mut self.ponta] {
            *g *= vec3(1.0, -1.0, -1.0);
        }
        self.gira = -self.gira;
        self.mao.swap(0, 1);
        self.pe.swap(0, 1);
        self.olho.swap(0, 1);
        self
    }

    /// Idade, cansaço e peso entortam a postura de quem está de pé ou sentado; deitado, não.
    pub fn postura(mut self, a: &Ator) -> Jeito {
        let k = self.quadril_g.x.to_radians().cos().max(0.0);
        let (c, v, p) = (a.cansaco * k, a.velho * k, (a.peso - 1.0) * k);
        self.quadril.y -= 0.012 * v + 0.012 * c;
        self.barriga.x += 10.0 * v + 4.0 * c - 10.0 * p;
        self.peito.x += 20.0 * v + 10.0 * c - 6.0 * p;
        self.pescoco += vec3(0.0, -0.02, 0.045) * v + vec3(0.0, -0.015, 0.025) * c;
        self.cabeca.x += 3.0 * v + 12.0 * c;
        self.ombros -= 0.022 * c;
        // De cima, quem conta que ele está nas últimas é o gorro murcho.
        self.ponta.x += 16.0 * c;
        for l in 0..2 {
            self.pe[l].p.x += 0.05 * p;
            self.olho[l] = self.olho[l].max(0.45 * a.cansaco);
            // Barriga maior: a mão que descansa nela vai mais para a frente.
            for m in [&mut self.mao[l].de, &mut self.mao[l].para] {
                if m.osso == Osso::Barriga {
                    m.p.z *= 1.0 + 0.9 * (a.peso - 1.0);
                }
            }
        }
        self
    }

    /// Resolve o jeito num corpo de verdade.
    pub fn montar(&self, rep: &Repouso) -> Pose {
        let porte = Porte::de(rep);
        let mut p = Pose::nova();
        // De pé, a altura do quadril vem da perna; sentado ou deitado (-0,14), da largura da bacia.
        let desce = if self.quadril.y < 0.0 { 2.0 * porte.perna - porte.tronco } else { porte.perna };
        p.t[Osso::Quadril as usize] = self.quadril * vec3(porte.perna, desce, porte.perna);
        for (o, g) in [(Osso::Quadril, self.quadril_g), (Osso::Barriga, self.barriga), (Osso::Peito, self.peito), (Osso::Gorro1, self.gorro), (Osso::Gorro2, self.ponta), (Osso::Gorro3, self.ponta)] {
            p.girar(o, g.x, g.y, g.z);
        }
        respirar(&mut p, rep, self.ar);
        p.t[Osso::Cabeca as usize] = self.pescoco * porte.tronco;
        p.orientar(rep, Osso::Cabeca, giro(self.cabeca));
        self.rosto(&mut p, &porte);
        self.pernas(&mut p, rep, &porte);
        self.bracos(&mut p, rep, &porte);
        // Nunca zero de verdade: quem recebe a matriz pode precisar da inversa.
        p.s[Osso::Item as usize] = Vec3::splat(self.item.max(0.001));
        p.girar(Osso::Raiz, 0.0, self.gira, 0.0);
        p.t[0] = if self.preso { -p.ponto(rep, Osso::Gorro3, Vec3::ZERO) } else { self.raiz * porte.perna };
        p
    }

    fn rosto(&self, p: &mut Pose, porte: &Porte) {
        p.t[Osso::Gorro1 as usize] = self.gorro_t * porte.cabeca;
        p.girar(Osso::Barba, self.barba, 0.0, 0.0);
        p.escalar(Osso::Boca, self.boca.x, self.boca.y, 1.0);
        p.girar(Osso::PalpebraE, 95.0 * self.olho[0], 0.0, 0.0).girar(Osso::PalpebraD, 95.0 * self.olho[1], 0.0, 0.0);
        p.girar_par(Osso::SobrancelhaE, Osso::SobrancelhaD, 0.0, 0.0, self.testa.y);
        for o in [Osso::SobrancelhaE, Osso::SobrancelhaD] {
            p.mover(o, 0.0, self.testa.x * porte.cabeca, 0.0);
        }
        for o in [Osso::BracoE, Osso::BracoD] {
            p.mover(o, 0.0, self.ombros * porte.tronco, 0.0);
        }
    }

    /// Pés no lugar marcado, girando na ponta ou no calcanhar; joelho para onde o pé aponta.
    fn pernas(&self, p: &mut Pose, rep: &Repouso, porte: &Porte) {
        let bacia = p.g[Osso::Quadril as usize];
        for (l, (membro, osso)) in [(Membro::PernaE, Osso::PeE), (Membro::PernaD, Osso::PeD)].into_iter().enumerate() {
            let (s, f, r) = (LADO[l], &self.pe[l], rep[osso as usize]);
            let vira = Quat::from_rotation_y((f.abre * s).to_radians());
            let sola = vira * Quat::from_rotation_x(f.ponta.to_radians());
            let pivo = vec3(0.0, 0.0, if f.ponta > 0.0 { PONTA } else { CALCANHAR }) * porte.perna;
            let chao = vec3(r.x, 0.0, r.z) + f.p * vec3(s, 1.0, 1.0) * porte.perna;
            let tornozelo = chao + vira * pivo + sola * (vec3(0.0, r.y, 0.0) - pivo);
            let joelho = bacia * vira * vec3(0.2 * s, 0.4, 1.0);
            p.alcancar(rep, membro, tornozelo, joelho).orientar(rep, osso, sola);
        }
    }

    /// Palmas nos pontos de apoio. A direita vem antes: a esquerda pode segurar o cabo que está nela.
    fn bracos(&self, p: &mut Pose, rep: &Repouso, porte: &Porte) {
        let (item, mao_d) = (Osso::Item as usize, Osso::MaoD as usize);
        // Do punho ao meio da palma, que é onde o `Item` nasce.
        let palma = |l: usize| (rep[item] - rep[mao_d]) * vec3(-LADO[l], 1.0, 1.0);
        for (l, membro, braco, mao) in [(1, Membro::BracoD, Osso::BracoD, Osso::MaoD), (0, Membro::BracoE, Osso::BracoE, Osso::MaoE)] {
            let w = p.mundo(rep);
            let lado = vec3(LADO[l], 1.0, 1.0);
            let onde = |a: &Ancora| {
                let eixo = if a.osso == Osso::Item { Vec3::ONE } else { lado };
                w[a.osso as usize].transform_point3(a.p * eixo * porte.no_osso(a.osso))
            };
            let no_peito = |v: Vec3| w[Osso::Peito as usize].transform_vector3(v * lado);
            let m = &self.mao[l];
            let mut alvo = onde(&m.de).lerp(onde(&m.para), m.k);
            // No caminho entre dois apoios a mão não atravessa o ombro: passa pela frente.
            let dentro = 0.16 * 0.16 - alvo.distance_squared(w[braco as usize].translation.into());
            alvo += no_peito(vec3(0.45, 0.0, 0.9)) * dentro.max(0.0).sqrt();
            let cotovelo = no_peito(m.de.cotovelo.lerp(m.para.cotovelo, m.k));
            // Primeiro com o punho reto: é o mesmo esqueleto com a mão crescida até o meio da palma.
            let mut reto = *rep;
            reto[mao as usize] += palma(l);
            p.alcancar(&reto, membro, alvo, cotovelo);
            let na_mao = |a: &Ancora| f32::from(a.osso == Osso::Item);
            let (cabo, firme) = if l == 1 { (self.cabo, 1.0) } else { (w[item].transform_vector3(Vec3::Y), na_mao(&m.de) * (1.0 - m.k) + na_mao(&m.para) * m.k) };
            let Some(y) = cabo.try_normalize().filter(|_| firme > 0.0) else { continue };
            // Depois o punho dobra até o cabo passar ao comprido pela mão fechada, sem tirar a palma do
            // lugar. Com o cabo atravessado não dobra: é onde ele troca de ponta.
            let q = Quat::from_mat3a(&p.mundo(rep)[mao as usize].matrix3).normalize();
            let c = (q * Vec3::Y).dot(y);
            let dobra = Quat::from_rotation_arc(q * Vec3::Y, y * c.signum());
            let q = Quat::IDENTITY.slerp(dobra, firme * (2.0 * c.abs()).min(1.0)) * q;
            p.alcancar(rep, membro, alvo - q * palma(l), cotovelo).orientar(rep, mao, q);
            if l == 1 {
                let x = self.cabo_x.reject_from_normalized(y).normalize_or(y.any_orthonormal_vector());
                p.orientar(rep, Osso::Item, Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y))));
                p.t[item] = p.g[item] * Vec3::NEG_Y * self.pegada;
            }
        }
        if let Some(folga) = self.carga {
            let w = p.mundo(rep);
            let bacia = p.g[Osso::Quadril as usize];
            let palmas = w[mao_d].transform_point3(palma(1)) + w[Osso::MaoE as usize].transform_point3(palma(0));
            p.t[item] = w[mao_d].inverse().transform_point3(palmas * 0.5 + bacia * folga * porte.tronco) - palma(1);
            p.orientar(rep, Osso::Item, bacia);
        }
    }
}

const LADO: [f32; 2] = [1.0, -1.0];
/// Onde o pé gira ao ficar na ponta e ao apoiar o calcanhar, a partir do tornozelo.
const PONTA: f32 = 0.085;
const CALCANHAR: f32 = -0.035;

/// Quanto este corpo é maior que o adulto padrão, parte por parte.
struct Porte {
    perna: f32,
    tronco: f32,
    ombro: f32,
    cabeca: f32,
    altura: f32,
}

impl Porte {
    fn de(r: &Repouso) -> Porte {
        let y = |o: Osso| r[o as usize].y;
        let (quadril, pescoco) = (y(Osso::Quadril), y(Osso::Cabeca));
        Porte { perna: quadril / 0.28, tronco: (pescoco - quadril) / 0.40, ombro: r[Osso::BracoE as usize].x / 0.175, cabeca: (y(Osso::Gorro1) - pescoco) / 0.256, altura: pescoco / 0.68 }
    }
    fn no_osso(&self, o: Osso) -> Vec3 {
        match o {
            Osso::Raiz => Vec3::splat(self.altura),
            Osso::Quadril | Osso::Barriga | Osso::Peito => vec3(self.ombro, self.tronco, self.ombro),
            Osso::CanelaE | Osso::CanelaD => Vec3::splat(self.perna),
            Osso::Item => Vec3::ONE,
            _ => Vec3::splat(self.cabeca),
        }
    }
}

fn giro(g: Vec3) -> Quat {
    Quat::from_euler(EulerRot::ZYX, g.z.to_radians(), g.y.to_radians(), g.x.to_radians())
}

/// Enche a barriga para a frente e para os lados, sem mexer nas costas, no peito e no resto.
fn respirar(p: &mut Pose, rep: &Repouso, ar: f32) {
    let (barriga, peito) = (Osso::Barriga as usize, Osso::Peito as usize);
    let cheia = vec3(1.0 + 0.09 * ar, 1.0 + 0.05 * ar, 1.0 + 0.24 * ar);
    let avanco = Vec3::Z * 0.15 * (cheia.z - 1.0);
    p.t[barriga] += avanco;
    p.s[barriga] = cheia;
    let d = rep[peito] - rep[barriga];
    p.t[peito] = (d - p.g[barriga].inverse() * avanco) / cheia - d;
    p.s[peito] = cheia.recip();
}
