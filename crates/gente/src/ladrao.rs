//! A Turma da Meia-Noite: meias perdidas que criaram vida e roubam de madrugada. Cada uma está de cabeça para
//! baixo: a barra virou saia, o cano virou corpo e o pé, com calcanhar e biqueira, virou capuz.
use crate::bancada::*;
use crate::boneco::par;
use crate::corpo::mao;
use crate::rosto::{casca, conta};
use crate::tralha::gravata;
use forja::esqueleto::{Medidas, Osso, PAI, Repouso};
use forja::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Meia {
    /// Meia de seda listrada, alta e metida a elegante.
    Fina,
    /// Meião de lã de jogar bola, largo e pesado.
    Meiao,
    /// Meia de inverno esquecida no varal: congelou e está resfriada.
    PeFrio,
    /// Meia que nunca foi lavada: furo no dedão e moscas.
    Chule,
}

const SOMBRA: Vec3 = cor::hex(0x3E3745);
const FUNDO: Vec3 = cor::hex(0x2B2433);
const BRASA: Vec3 = cor::hex(0xFFC43A);
const GELO: Vec3 = cor::hex(0xCFEAF3);

/// Tamanho das dobras da meia e largura das listras da fina, em u.
const DOBRA: f32 = 0.050;
const LISTRA: f32 = 0.060;

/// O molde de cada meia.
struct Molde {
    m: Medidas,
    /// Raio do corpo, em u: barra, barriga, ombro, pescoço, rosto e alto da cabeça.
    corpo: [f32; 6],
    /// O pé da meia: posição a partir do alto da cabeça, em alturas de gorro, e raio em u.
    pe: [[f32; 4]; 5],
    /// Lado do calcanhar em graus (0 = frente, 90 = esquerda).
    calcanhar: f32,
    /// Dobras do pano, como em `dobrar_pano`.
    dobras: &'static [[f32; 3]],
    fio: Vec3,
    contra: Vec3,
    /// Biqueira e calcanhar.
    reforco: Vec3,
    /// Tamanho do ponto do tricô: 1 = normal.
    ponto: f32,
    /// Meia largura e meia altura do buraco do rosto, em u.
    cara: Vec2,
    olho: f32,
    /// Altura da borda da pálpebra aberta e quanto ela cai para o lado do nariz, em graus.
    palpebra: [f32; 2],
    /// Para onde olha cada pupila, a esquerda primeiro: graus para a esquerda dele e para cima.
    mira: [Vec2; 2],
    /// Grossura de braço e perna.
    membro: f32,
}

impl Molde {
    fn de(q: Meia) -> Self {
        let m = |perna, tronco, cabeca, ombro, quadril, braco, gorro, x, y| Medidas { perna, tronco, cabeca, ombro, quadril, braco, gorro, olho: vec3(x, y, 0.0) };
        let mut f = match q {
            Meia::Fina => Molde {
                m: m(0.40, 0.40, 0.33, 0.094, 0.050, 0.43, 0.46, 0.053, 0.165),
                corpo: [0.150, 0.118, 0.106, 0.086, 0.136, 0.108],
                pe: [[0.0, 0.34, -0.04, 0.102], [0.0, 0.66, -0.34, 0.080], [0.0, 0.70, -0.86, 0.066], [0.0, 0.90, -1.32, 0.060], [0.0, 1.30, -1.42, 0.046]],
                calcanhar: 0.0,
                dobras: &[[0.29, 0.4, 200.0]],
                fio: cor::hex(0x6E3763),
                contra: cor::hex(0xEEDCBC),
                reforco: cor::hex(0x472B4F),
                ponto: 0.62,
                cara: vec2(0.112, 0.090),
                olho: 0.045,
                palpebra: [34.0, 13.0],
                mira: [vec2(26.0, -6.0), vec2(22.0, -6.0)],
                membro: 0.86,
            },
            Meia::Meiao => Molde {
                m: m(0.200, 0.40, 0.38, 0.188, 0.115, 0.350, 0.42, 0.084, 0.175),
                corpo: [0.240, 0.288, 0.252, 0.206, 0.246, 0.222],
                pe: [[0.02, 0.32, -0.03, 0.206], [0.16, 0.72, 0.03, 0.172], [0.52, 0.98, 0.16, 0.160], [0.96, 0.90, 0.32, 0.160], [1.26, 0.44, 0.42, 0.132]],
                calcanhar: 250.0,
                dobras: &[[0.280, 1.0, 40.0], [0.66, 0.8, 120.0]],
                fio: cor::hex(0xE6DCC6),
                contra: cor::hex(0xB23A32),
                reforco: cor::hex(0x7F8A96),
                ponto: 1.6,
                cara: vec2(0.168, 0.120),
                olho: 0.058,
                palpebra: [42.0, 17.0],
                mira: [vec2(-12.0, -4.0), vec2(12.0, -4.0)],
                membro: 1.45,
            },
            Meia::PeFrio => Molde {
                m: m(0.27, 0.35, 0.35, 0.128, 0.072, 0.36, 0.36, 0.068, 0.188),
                corpo: [0.172, 0.180, 0.150, 0.130, 0.178, 0.156],
                pe: [[0.0, 0.36, -0.02, 0.142], [0.0, 0.86, -0.16, 0.124], [0.0, 1.06, -0.62, 0.112], [0.0, 1.20, -1.10, 0.112], [0.0, 1.36, -1.56, 0.092]],
                calcanhar: 0.0,
                dobras: &[[0.31, 0.45, 160.0]],
                fio: cor::hex(0x82B0DC),
                contra: cor::hex(0xEEF4F5),
                reforco: cor::hex(0xEEF4F5),
                ponto: 1.0,
                cara: vec2(0.138, 0.116),
                olho: 0.052,
                palpebra: [46.0, -18.0],
                mira: [vec2(-4.0, 14.0), vec2(8.0, 14.0)],
                membro: 1.0,
            },
            Meia::Chule => Molde {
                m: m(0.24, 0.37, 0.34, 0.142, 0.082, 0.37, 0.36, 0.068, 0.170),
                corpo: [0.180, 0.214, 0.170, 0.138, 0.180, 0.158],
                pe: [[0.04, 0.34, -0.04, 0.146], [0.30, 0.74, -0.06, 0.120], [0.80, 0.84, 0.02, 0.112], [1.22, 0.54, 0.08, 0.114], [1.56, 0.52, 0.12, 0.092]],
                calcanhar: 270.0,
                dobras: &[[0.300, 0.65, 330.0], [0.67, 0.5, 90.0]],
                // Foi branca um dia. Clara e quente, porque amarelo-limão e musgo somem na relva sob a lua.
                fio: cor::hex(0xE4C684),
                contra: cor::hex(0x7A6A3A),
                reforco: cor::hex(0x8F8A48),
                ponto: 1.15,
                cara: vec2(0.140, 0.104),
                olho: 0.051,
                palpebra: [26.0, -8.0],
                mira: [vec2(24.0, -26.0), vec2(-10.0, -8.0)],
                membro: 1.05,
            },
        };
        // O olho encosta no fundo do buraco do rosto.
        let (r, x) = (f.corpo[4], f.m.olho.x);
        f.m.olho.z = CORCUNDA[4] + 0.95 * (r * r - x * x).sqrt() - COVA * f.cara.x * 0.8 + 0.010;
        f
    }
}

/// Fundura do buraco do rosto, em larguras dele.
const COVA: f32 = 0.30;
/// Quanto a linha do meio sai do prumo em cada altura de `Molde::corpo`: costas curvas de quem anda escondido.
const CORCUNDA: [f32; 6] = [0.0, -0.008, -0.022, 0.002, 0.016, 0.004];

struct Vulto {
    q: Meia,
    f: Molde,
    r: Repouso,
    eixo: Eixo,
    /// Pontos (fração do comprimento, raio).
    raio: Vec<Vec3>,
    comp: f32,
    /// Fração do comprimento em que ficam o rosto, o calcanhar, o começo da biqueira e o do arremate da ponta.
    cara: f32,
    salto: f32,
    biqueira: f32,
    bico: f32,
}

impl Vulto {
    fn novo(q: Meia) -> Self {
        let f = Molde::de(q);
        let (m, r) = (f.m, f.m.repouso());
        let (pescoco, topo) = (r[Osso::Cabeca as usize].y, r[Osso::Gorro1 as usize]);
        let alturas = [m.perna - 0.045, m.perna + 0.25 * m.tronco, m.perna + 0.80 * m.tronco, pescoco + 0.01, pescoco + m.olho.y, topo.y];
        let mut pts: Vec<Vec3> = alturas.iter().zip(CORCUNDA).map(|(&y, z)| vec3(0.0, y, z)).collect();
        pts.extend(f.pe.iter().map(|q| topo + vec3(q[0], q[1], q[2]) * m.gorro));
        let eixo = Eixo::novo(&pts, Vec3::Z);
        let comp = comprimento(&eixo.p);
        let raios = f.corpo.iter().copied().chain(f.pe.iter().map(|q| q[3]));
        let raio = curva(&pts.iter().zip(raios).map(|(p, r)| vec3(eixo.perto(*p), r, 0.0)).collect::<Vec<_>>(), 64);
        let ponta = f.pe[4][3];
        let (cara, salto) = (eixo.perto(pts[4]), eixo.perto(pts[6]));
        // A biqueira da fina começa onde acaba uma listra clara.
        let biqueira = comp - 1.5 * ponta - 0.045;
        let biqueira = if q == Meia::Fina { (biqueira / (2.0 * LISTRA)).round() * 2.0 * LISTRA } else { biqueira };
        Vulto { q, r, eixo, raio, comp, cara, salto, biqueira: biqueira / comp, bico: 1.0 - 0.85 * ponta / comp, f }
    }

    /// Raio liso do tubo, sem dobra nem calcanhar.
    fn grossura(&self, s: f32) -> f32 {
        let k = self.raio.partition_point(|p| p.x < s).clamp(1, self.raio.len() - 1);
        let (a, b) = (self.raio[k - 1], self.raio[k]);
        mistura(a.y, b.y, ((s - a.x) / (b.x - a.x).max(1e-6)).clamp(0.0, 1.0))
    }
    /// Ponto do pano na volta `ang` (graus) e na fração `s` do comprimento, da barra à ponta.
    fn em(&self, ang: f32, s: f32) -> Vec3 {
        let (v, largo) = dobrar_pano(self.f.dobras, DOBRA / self.comp, ang, s);
        let v = v.clamp(0.0, 1.0);
        let morro = |a: f32, la: f32, v0: f32, lv: f32| {
            let volta = (ang - a + 180.0).rem_euclid(360.0) - 180.0;
            (-(volta / la).powi(2) - ((v - v0) * self.comp / lv).powi(2)).exp()
        };
        let g = self.grossura(v);
        let r = g * largo + 0.30 * g * morro(self.f.calcanhar, 48.0, self.salto, 0.10) - COVA * self.f.cara.x * morro(0.0, 46.0, self.cara, 0.095);
        let x = ((v - self.bico) / (1.0 - self.bico)).max(0.0);
        let (p, frente, lado) = self.eixo.em(v);
        let (sn, cs) = ang.to_radians().sin_cos();
        p + (frente * cs * 0.95 + lado * sn) * r * (1.0 - x * x).max(0.0).sqrt().max(0.02)
    }
    fn pele(&self, ang: f32, s: f32) -> (Vec3, Vec3) {
        pele(|a, s| self.em(a, s), ang, s)
    }

    /// Cor do fio na fração `s`: listras, faixas e biqueira.
    fn cor(&self, s: f32) -> Vec3 {
        let (f, u) = (&self.f, s * self.comp);
        let entre = |faixas: &[[f32; 2]]| faixas.iter().any(|q| (q[0]..q[1]).contains(&u));
        match self.q {
            _ if s > self.biqueira - 1e-4 => f.reforco,
            Meia::Fina if (u / LISTRA) as usize % 2 == 1 => f.contra,
            Meia::Meiao if entre(&[[0.105, 0.160]]) => f.contra,
            Meia::Meiao if entre(&[[0.185, 0.240]]) => cor::hex(0x35587E),
            Meia::PeFrio if entre(&[[0.100, 0.122], [0.145, 0.167], [0.190, 0.212]]) => f.contra,
            Meia::Chule if entre(&[[0.095, 0.150], [0.200, 0.230]]) => f.contra,
            _ => f.fio,
        }
    }
    /// Fileiras de pontos do tubo: altura e cor. Onde a cor muda há duas no mesmo lugar, e a emenda sai nítida.
    fn fileiras(&self) -> Vec<(f32, Vec3)> {
        const P: f32 = 1.0 / 900.0;
        let nos = (0..=22).map(|k| self.bico * k as f32 / 22.0).chain([0.5, 0.8, 0.95, 1.0].map(|x| mistura(self.bico, 1.0, x)));
        let nos = fileiras_das_dobras(nos.collect(), self.f.dobras, DOBRA / self.comp);
        let cortes: Vec<f32> = (1..900).map(|k| k as f32 * P).filter(|s| self.cor(*s) != self.cor(s - P)).collect();
        let longe = |s: &f32| cortes.iter().all(|c| (c - s).abs() * self.comp > 0.013);
        let mut l: Vec<(f32, Vec3)> = nos.into_iter().filter(longe).map(|s| (s, self.cor(s))).collect();
        l.extend(cortes.iter().flat_map(|&c| [(c, self.cor(c - P)), (c, self.cor(c))]));
        l.sort_by(|a, b| a.0.total_cmp(&b.0));
        l
    }
    /// O pano inteiro, com o tricô correndo da barra para a ponta e a emenda nas costas.
    fn meia(&self) -> Malha {
        const LADOS: usize = 24;
        use Osso::*;
        let l = self.fileiras();
        let altura = |t: f32| {
            let s = t.clamp(0.0, 1.0) * (l.len() - 1) as f32;
            let k = (s as usize).min(l.len() - 2);
            mistura(l[k].0, l[k + 1].0, s - k as f32)
        };
        let mut corrente = vec![(Quadril, 0.0)];
        for o in [Barriga, Peito, Cabeca, Gorro1, Gorro2, Gorro3] {
            let antes = corrente[corrente.len() - 1].1;
            corrente.push((o, self.eixo.perto(self.r[o as usize]).max(antes + 0.06)));
        }
        let m = superficie(LADOS, l.len() - 1, |u, t| self.em(180.0 + 360.0 * u, altura(t)));
        // Número inteiro de colunas na volta, para a emenda casar.
        let volta = m.v[LADOS].uv.x;
        let colunas = (volta / self.f.ponto / 0.05).round() * 0.05 / volta;
        let mut k = 0;
        m.escala_uv(colunas, 1.0 / self.f.ponto).trocar_uv().mat(Mat::Trico).cada(|v| {
            let (s, c) = l[k / (LADOS + 1)];
            v.cor = self.desgaste(c, v);
            (v.ossos, v.peso) = ossos_na_linha(s, &corrente, 0.065 / self.comp);
            self.saia(v);
            k += 1;
        })
    }
    /// Da virilha para baixo a meia é uma saia: cada lado acompanha metade do passo da coxa, e as pernas não
    /// furam o pano quando ele senta.
    fn saia(&self, v: &mut Vert) {
        let m = &self.f.m;
        let k = 0.5 * degrau(m.perna + 0.030, m.perna - 0.040, v.p.y) * degrau(-0.6 * m.quadril, m.quadril, v.p.x.abs());
        if k > 0.0 {
            let coxa = if v.p.x > 0.0 { Osso::CoxaE } else { Osso::CoxaD };
            (v.ossos, v.peso) = ([Osso::Quadril as u8, coxa as u8], k);
        }
    }
    /// Geada por cima, encardido, desbotado: o que a rua fez com cada meia.
    fn desgaste(&self, c: Vec3, v: &Vert) -> Vec3 {
        let mancha = fbm3(v.p * 6.0, 3, 17 + self.q as u32);
        let c = c * (0.96 + 0.16 * mancha);
        match self.q {
            // A neve pousou de cima: não entra nas dobras do pescoço.
            Meia::PeFrio => c.lerp(cor::hex(0xF4FAFB), 0.75 * degrau(0.15, 0.85, v.n.y + 0.5 * mancha) * degrau(0.90, 1.05, v.p.y)),
            Meia::Chule => c.lerp(cor::hex(0x8A7432), 0.75 * degrau(0.05, 0.16, mancha)),
            _ => c,
        }
    }

    /// Barra canelada, mais larga que o cano, e o escuro lá dentro.
    fn barra(&self) -> Malha {
        const P: [Vec2; 6] = [vec2(-0.014, 0.016), vec2(0.004, -0.006), vec2(0.020, 0.000), vec2(0.021, 0.052), vec2(0.014, 0.070), vec2(-0.010, 0.074)];
        const DENTES: usize = 40;
        let (c, r) = (self.eixo.p[0], self.grossura(0.0));
        let em = |u: f32, v: f32| {
            let s = v * (P.len() - 1) as f32;
            let k = (s as usize).min(P.len() - 2);
            let q = P[k].lerp(P[k + 1], s - k as f32);
            let dente = 0.0055 * (0.5 * DENTES as f32 * u * TAU).cos() * degrau(-0.012, 0.012, q.x);
            c + rumo(180.0 + 360.0 * u) * (r + q.x + dente) * vec3(1.0, 1.0, 0.95) + Vec3::Y * q.y
        };
        let cor = if self.q == Meia::Meiao { self.f.fio } else { self.f.contra };
        let barra = superficie(DENTES, P.len() - 1, em).normais(28.0).trocar_uv().pintar(Mat::Trico, cor).osso(Osso::Quadril as u8);
        let miolo = self.grossura(0.09 / self.comp) * 0.95;
        let dentro = elipsoide(miolo, 0.062, miolo * 0.95, 3).mover_v(c + Vec3::Y * 0.064).pintar(Mat::Feltro, FUNDO);
        barra.cada(|v| self.saia(v)).com(dentro.osso(Osso::Quadril as u8))
    }

    /// Buraco do rosto: o fundo escuro e a beira enrolada, costurada à mão.
    fn rosto(&self, pano: &Pano) -> Malha {
        let (w, h) = self.f.cara.into();
        let centro = self.r[Osso::Cabeca as usize] + Vec3::Y * (self.f.m.olho.y - 0.08 * h);
        let na_meia = |q: Vec2, alto: f32| {
            let (p, n) = pano.tocar(centro + q.extend(1.0), Vec3::NEG_Z).unwrap_or((centro + q.extend(0.1), Vec3::Z));
            p + n * alto
        };
        let oval = |g: f32| vec2(g.cos() * w, g.sin() * h) * (1.0 + 0.045 * (2.0 * g + 1.0).sin() + 0.02 * (5.0 * g).cos());
        let fundo = superficie(18, 4, |u, v| na_meia(oval(-u * TAU) * mistura(0.001, 1.05, v), 0.008)).normais(75.0).pintar(Mat::Feltro, FUNDO);
        let volta: Vec<Vec3> = (0..=30).map(|k| na_meia(oval(TAU * (k % 30) as f32 / 30.0), 0.010)).collect();
        let (larg, esp) = (0.040, 0.034);
        let cor = if self.q == Meia::Fina { self.f.reforco } else { self.f.contra };
        let beira = fita(&volta, |_, p| vec3(p.x, 0.0, p.z + 0.06), |t| (larg, esp * (1.0 + 0.12 * (TAU * 3.0 * t).sin())), 6, 26).trocar_uv().pintar(Mat::Trico, cor);
        let linha = if self.q == Meia::PeFrio { cor::hex(0x4C7CA8) } else { cor::LINHA };
        let mut d = Dado::novo(self.q as u64 + 40);
        let pontos = juntar((0..11).map(|k| {
            let t = (k as f32 + 0.5 + d.mm(0.25)) / 11.0;
            let p = na_linha(&volta, t);
            let n = vec3(p.x, 0.0, p.z + 0.06).normalize();
            let fora = ((p - centro) * vec3(1.0, 1.0, 0.0)).normalize_or(Vec3::Y);
            let fora = (fora - n * fora.dot(n)).normalize();
            let arco = [(-0.52, -0.05), (-0.26, 0.58), (0.30, 0.56), (0.74, -0.20)].map(|(x, y)| p + fora * x * larg + n * y * esp);
            tubo(&arco, |_| 0.0068, 3, Ponta::Aberta)
        }));
        pano.vestir(juntar([fundo, beira, pontos.pintar(Mat::Corda, linha)]))
    }

    /// Brasas acesas no escuro, com pálpebras de pano que fecham como as dos gnomos.
    fn olhos(&self) -> Malha {
        let (f, r) = (&self.f, self.f.olho);
        juntar([(1.0, Osso::PalpebraE, f.mira[0]), (-1.0, Osso::PalpebraD, f.mira[1])].map(|(l, o, mira)| {
            let ve = Quat::from_rotation_y(mira.x.to_radians()) * Quat::from_rotation_x(-mira.y.to_radians()) * Vec3::Z;
            let pupila = elipsoide(r * 0.25, r * 0.30, r * 0.09, 2).pintar(Mat::Louca, cor::hex(0x17120F));
            let luz = esfera(r * 0.10, 1).mover(r * 0.20, r * 0.24, -r * 0.02).pintar(Mat::Louca, Vec3::ONE);
            let pupila = pupila.com(luz).girar(olhar(ve, Vec3::Y)).mover_v(ve * r);
            let brasa = conta(r, 14).cor(BRASA).brilhar(1.0).com(pupila).osso(Osso::Cabeca as u8);
            let [abre, torta] = f.palpebra;
            let cima = casca(r * 1.17, r * 0.14, 100.0, 12, 4).girar_x(-abre - 10.0).girar_z(l * torta).osso(o as u8);
            // A de baixo é fixa e cobre o que a de cima não alcança ao fechar 95 graus.
            let baixo = casca(r * 1.155, r * 0.14, abre + 8.0, 8, 1).girar_x(180.0).girar_z(l * torta * 1.5).osso(Osso::Cabeca as u8);
            brasa.com(cima.com(baixo).pintar(Mat::Feltro, SOMBRA * 1.25)).mover_v(self.r[o as usize])
        }))
    }

    /// Braços e pernas finos de sombra, com mãos de ferramenta e pés de ponta empinada.
    fn membros(&self) -> Malha {
        use Osso::*;
        let g = self.f.membro;
        let em = |o: Osso| self.r[o as usize];
        let mut m = Malha::nova();
        for l in [1.0, -1.0] {
            let bracos = [par(l, BracoE, BracoD), par(l, AntebracoE, AntebracoD), par(l, MaoE, MaoD)];
            let pernas = [par(l, CoxaE, CoxaD), par(l, CanelaE, CanelaD), par(l, PeE, PeD)];
            for (o, r) in [(bracos, 0.024 * g), (pernas, 0.026 * g)] {
                let mut c = Barro::novo();
                c.articular(&PAI);
                c.toco(em(o[0]), em(o[1]), r * 1.12, r * 0.92).osso(o[0] as u8);
                c.toco(em(o[1]), em(o[2]), r * 1.10, r * 0.80).fundir(0.010).osso(o[1] as u8);
                m.somar(c.esculpir(0.0085).simplificar(150, 0.0025));
            }
            m.somar(mao(&self.r, 0.94, 0.62 + 0.22 * g, l));
            let (pe, k) = (em(pernas[2]), 0.96 + 0.32 * g);
            let v = |x: f32, y: f32, z: f32| vec3(pe.x, 0.0, 0.0) + vec3(x, y, z) * k;
            let mut c = Barro::novo();
            c.articular(&PAI);
            c.toco(v(0.0, 0.030, -0.018), v(0.0, 0.026, 0.070), 0.030 * k, 0.027 * k).osso(pernas[2] as u8);
            c.elipsoide(v(0.0, 0.026, 0.105), vec3(0.036, 0.028, 0.044) * k).fundir(0.02 * k);
            c.toco(v(0.0, 0.035, -0.012), vec3(pe.x, pe.y + 0.02, 0.0), 0.027 * k, 0.021 * g).fundir(0.015).osso(pernas[1] as u8);
            c.caixa(vec3(pe.x, -0.1, 0.0), vec3(0.2, 0.1, 0.4), 0.004).fundir(0.010).cavar();
            let pe = lapidar(&c, 0.011, 190);
            m.somar(pe.deformar(|p| p + Vec3::Y * (p.z / k - 0.04).max(0.0).powi(2) * 3.2 * k));
        }
        m.pintar(Mat::Feltro, SOMBRA).triplanar()
    }

    /// Reforço costurado por cima do pano, em volta de (`ang`, `s`); `meia` é a meia medida em u.
    fn remendo(&self, pano: &Pano, ang: f32, s: f32, meia: Vec2, c: Vec3, linha: Vec3) -> Malha {
        const N: usize = 6;
        const ESP: f32 = 0.012;
        let r = self.grossura(s);
        // A fórmula diz para onde ir; quem manda na altura é a malha, que é mais facetada.
        let em = |x: f32, y: f32| {
            let canto = 1.0 - 0.24 * x * x * y * y;
            let (p, n) = self.pele(ang + (x * canto * meia.x / r).to_degrees(), s + y * canto * meia.y / self.comp);
            pano.tocar(p + n * 0.05, -n).unwrap_or((p, n))
        };
        let lin = |t: f32| ((t * (N + 2) as f32 - 1.0) / N as f32 * 2.0 - 1.0).clamp(-1.0, 1.0);
        let trapo = superficie(N + 2, N + 2, |u, v| {
            let k = (u.min(1.0 - u).min(v.min(1.0 - v)) * (N + 2) as f32).clamp(0.0, 1.0);
            let (p, n) = em(lin(u), lin(v));
            p + n * ESP * (1.8 * k - 0.8)
        });
        let pontos = juntar((0..10).map(|k| {
            let q = Vec2::from_angle(TAU * (k as f32 + 0.5) / 10.0);
            let q = q / q.abs().max_element();
            let ((a, n), (b, _)) = (em(q.x * 0.80, q.y * 0.80), em(q.x * 1.18, q.y * 1.18));
            pontinho(a + n * ESP, b, n, 0.0062)
        }));
        pano.vestir(trapo.normais(75.0).pintar(Mat::Feltro, c).triplanar().com(pontos.cor(linha)))
    }

    /// Calcanhar, casas dos braços e o que é só de cada uma.
    fn enfeites(&self, pano: &Pano) -> Malha {
        let f = &self.f;
        let claro = f.reforco.element_sum() > 1.2;
        let linha = if claro { cor::hex(0x5D83A0) } else { cor::LINHA };
        let mut m = self.remendo(pano, f.calcanhar, self.salto, vec2(0.62 * self.grossura(self.salto), 0.080), f.reforco, linha);
        for (o, a) in [(Osso::BracoE, Osso::AntebracoE), (Osso::BracoD, Osso::AntebracoD)] {
            // O braço sai enviesado, então a casa é mais alta que larga.
            let ombro = self.r[o as usize];
            let d = (self.r[a as usize] - ombro).normalize();
            let Some((p, n)) = pano.tocar(ombro + d * 0.4, -d) else { continue };
            let (deitado, em_pe) = (Vec3::Y.cross(n).normalize() * 0.036 * f.membro.max(0.95), n.cross(Vec3::Z * n.x.signum()).normalize() * 0.052 * f.membro.max(0.95));
            let na_casa = |volta: f32, raio: f32| {
                let q = Vec2::from_angle(volta * TAU) * raio;
                pano.tocar(p + deitado * q.x + em_pe * q.y + n * 0.1, -n).map_or(p, |(p, n)| p + n * 0.005)
            };
            let furo = superficie(10, 2, |u, v| na_casa(u, v.max(0.001))).pintar(Mat::Feltro, FUNDO);
            let volta: Vec<Vec3> = (0..=14).map(|k| na_casa((k % 14) as f32 / 14.0, 1.0)).collect();
            let casa = fita(&volta, |_, _| n, |_| (0.024, 0.022), 5, 14).trocar_uv();
            let casa = casa.pintar(Mat::Trico, if self.q == Meia::Fina { f.reforco } else { f.contra });
            m.somar(pano.vestir(furo.com(casa)));
        }
        m.somar(match self.q {
            Meia::Fina => self.elegancia(pano),
            Meia::Meiao => self.la_velha(pano),
            Meia::PeFrio => self.geada(pano),
            Meia::Chule => self.fedor(pano),
        });
        m
    }

    /// Fina: renda na barra e liga vermelha com laço.
    fn elegancia(&self, pano: &Pano) -> Malha {
        let (c, r) = (self.eixo.p[0], self.grossura(0.0));
        let renda = superficie(36, 2, |u, v| {
            let bico = 0.030 + 0.026 * (6.0 * u * TAU + PI / 6.0).cos().abs();
            c + rumo(360.0 * u) * (r + 0.010 + 0.022 * v) - Vec3::Y * (v * bico - 0.010)
        });
        let renda = renda.virar().dois_lados().pintar(Mat::Papel, cor::hex(0xF1E7D2)).osso(Osso::Quadril as u8).cada(|v| self.saia(v));
        let y = self.f.m.perna + 0.34 * self.f.m.tronco;
        let volta: Vec<Vec3> = pano.volta(24, |a| y + 0.014 * a.to_radians().sin()).into_iter().map(|t| t.0).collect();
        let liga = fita(&volta, |_, p| vec3(p.x, 0.0, p.z), |_| (0.044, 0.024), 5, 22).pintar(Mat::Feltro, cor::hex(0xC4412F));
        let laco = pano.em_volta(28.0, y + 0.006).map_or(Malha::nova(), |(p, n)| pano.pregar(pousar(gravata(0.150, cor::hex(0xD4503A)), (p + n * 0.020, n), Vec3::Y), p));
        juntar([renda, pano.vestir(liga), laco])
    }

    /// Meião: remendo no peito e um furo cerzido no alto, trama de linha vermelha passada por cima e por baixo.
    fn la_velha(&self, pano: &Pano) -> Malha {
        let remendo = self.remendo(pano, 326.0, 0.200, vec2(0.056, 0.052), cor::hex(0xD9A441), cor::hex(0x5C4632));
        let (ang, s) = self.alto();
        let raio = self.grossura(s);
        let fio = |k: i32, em_pe: bool| {
            let pts: Vec<Vec3> = (-3..=3)
                .map(|j| {
                    let (x, y) = if em_pe { (k, j) } else { (j, k) };
                    let (p, n) = self.pele(ang + (x as f32 * 0.021 / raio).to_degrees(), s + y as f32 * 0.021 / self.comp);
                    let sobe = if (j + k).rem_euclid(2) == i32::from(em_pe) { 0.011 } else { 0.004 };
                    p + n * if j.abs() == 3 { -0.004 } else { sobe }
                })
                .collect();
            tubo(&pts, |_| 0.0085, 3, Ponta::Aberta)
        };
        let cerzido = juntar((-2..=2).flat_map(|k| [fio(k, true), fio(k, false)])).pintar(Mat::Corda, self.f.contra);
        remendo.com(pano.vestir(cerzido))
    }
    /// O ponto da meia que mais aparece para quem olha do céu: volta em graus e fração do comprimento.
    fn alto(&self) -> (f32, f32) {
        let cantos = (0..24).flat_map(|a| (0..12).map(move |s| (15.0 * a as f32, 0.60 + 0.025 * s as f32)));
        cantos.max_by(|a, b| self.em(a.0, a.1).y.total_cmp(&self.em(b.0, b.1).y)).unwrap_or_default()
    }

    /// Pé Frio: pingentes de gelo, cristais nas costas, o nariz escorrendo e o prendedor do varal na ponta.
    fn geada(&self, pano: &Pano) -> Malha {
        let mut d = Dado::novo(77);
        let pingente = |r: f32, l: f32| torno(&[vec2(0.0, -l), vec2(r * 0.45, -l * 0.50), vec2(r, -l * 0.04), vec2(r * 0.5, r * 0.8)], 5, 60.0).pintar(Mat::Louca, GELO);
        let mut m = Malha::nova();
        let (c, r) = (self.eixo.p[0], self.grossura(0.0) + 0.012);
        for a in [12.0, 55.0, 80.0, 128.0, 172.0, 221.0, 262.0, 310.0, 338.0] {
            m.somar(pingente(d.entre(0.013, 0.019), d.entre(0.045, 0.100)).mover_v(c + rumo(a) * r).osso(Osso::Quadril as u8).cada(|v| self.saia(v)));
        }
        // No pé duro de gelo eles pendem do lado de baixo.
        for s in [0.70, 0.76, 0.82, 0.88, 0.95] {
            let p = (0..24).map(|k| self.em(15.0 * k as f32, s)).min_by(|a, b| a.y.total_cmp(&b.y)).unwrap_or(c);
            m.somar(pano.pregar(pingente(d.entre(0.016, 0.024), d.entre(0.075, 0.150)).mover_v(p + Vec3::Y * 0.006), p));
        }
        let (ponta, cima) = (self.em(0.0, 0.985), self.eixo.rumo(1.0));
        let mola = rosca(0.024, 0.008, 8, 3).girar_z(90.0).pintar(Mat::Metal, cor::LATA);
        let ripa = |l: f32| {
            let pts = [vec3(0.0, -0.100, l * 0.008), vec3(0.0, -0.028, l * 0.022), vec3(0.0, 0.115, l * 0.048)];
            fita(&pts, |_, _| Vec3::Z, |_| (0.054, 0.027), 4, 3).normais(40.0).pintar(Mat::Madeira, cor::hex(0xE8C188))
        };
        let prendedor = juntar([ripa(1.0), ripa(-1.0), mola.mover(0.0, 0.006, 0.0)]).girar_y(90.0).girar(Quat::from_rotation_arc(Vec3::Y, (cima + Vec3::Y * 0.8).normalize()));
        m.somar(prendedor.mover_v(ponta + cima * 0.075).osso(Osso::Gorro3 as u8));
        for (ang, s) in [(170.0, 0.67), (150.0, 0.78), (205.0, 0.73), (185.0, 0.86), (60.0, 0.44), (290.0, 0.43), (225.0, 0.47)] {
            let (p, n) = self.pele(ang, s);
            for _ in 0..2 {
                let (r, h) = (d.entre(0.011, 0.016), d.entre(0.035, 0.060));
                let cristal = torno(&[vec2(r * 0.7, -0.01), vec2(r, h * 0.55), vec2(0.0, h)], 5, 10.0).pintar(Mat::Louca, GELO.lerp(Vec3::ONE, d.f() * 0.5));
                let para = (n + d.vec3(0.55)).normalize();
                m.somar(pano.pregar(cristal.girar(Quat::from_rotation_arc(Vec3::Y, para)).mover_v(p + d.vec3(0.012)), p));
            }
        }
        let olho = self.r[Osso::PalpebraE as usize];
        let nariz = vec3(0.0, olho.y - 0.052, olho.z + 0.030);
        let gota = torno(&[vec2(0.0, -0.105), vec2(0.0135, -0.092), vec2(0.0125, -0.072), vec2(0.0065, -0.045), vec2(0.0085, 0.0)], 7, 80.0).pintar(Mat::Louca, cor::hex(0xBFE6C9));
        m.somar(elipsoide(0.046, 0.040, 0.044, 4).mover_v(nariz).pintar(Mat::Pele, cor::hex(0xD8604F)).osso(Osso::Cabeca as u8));
        m.com(gota.mover_v(nariz + vec3(-0.012, -0.022, 0.030)).osso(Osso::Cabeca as u8))
    }

    /// Chulé: dedão saindo pelo furo da ponta, fio puxado, remendo e moscas.
    fn fedor(&self, pano: &Pano) -> Malha {
        let (fim, sai) = (self.em(0.0, 1.0), self.eixo.rumo(1.0));
        let q = olhar(sai, Vec3::Y);
        let unha = elipsoide(0.030, 0.012, 0.034, 2).girar_x(-24.0).mover(0.0, 0.040, 0.040).pintar(Mat::Louca, cor::hex(0xF3E0B8));
        let dedao = elipsoide(0.056, 0.052, 0.082, 4).pintar(Mat::Pele, cor::hex(0xE59A7C)).com(unha).girar(q).mover_v(fim + sai * 0.022);
        let na_beira = |k: usize| self.em(15.0 * k as f32, mistura(self.bico, 1.0, 0.72 + 0.10 * ((k * 7 % 5) as f32 / 4.0 - 0.5)));
        let volta: Vec<Vec3> = (0..=24).map(|k| na_beira(k % 24)).collect();
        let furo = fita(&volta, |_, p| p - (fim - sai * 0.06), |t| (0.024, 0.020 + 0.008 * (TAU * 5.0 * t).sin()), 4, 20).pintar(Mat::Trico, self.f.contra);
        let mut d = Dado::novo(91);
        let fiapos = juntar([1usize, 6, 11, 15, 20].map(|k| {
            let (a, fora) = (na_beira(k), (na_beira(k) - fim).normalize());
            tubo(&[a, a + (fora + sai * 0.8) * 0.028, a + (fora * 1.3 + sai + d.vec3(0.8)) * 0.046], |t| 0.0055 * (1.0 - 0.5 * t), 3, Ponta::Aberta)
        }));
        let g3 = Osso::Gorro3 as u8;
        let mut m = juntar([dedao, furo, fiapos.pintar(Mat::Corda, self.f.fio)]).osso(g3);
        for (o, giro) in [(vec3(0.05, 0.16, 0.10), 20.0), (vec3(-0.12, 0.21, -0.03), 130.0), (vec3(0.13, 0.10, -0.10), 250.0)] {
            m.somar(mosca().girar_y(giro).girar_z(d.mm(15.0)).mover_v(fim + o).osso(g3));
        }
        m.somar(self.remendo(pano, 38.0, 0.215, vec2(0.056, 0.052), cor::hex(0x9A5B3C), cor::LINHA));
        m.com(self.remendo(pano, 168.0, 0.43, vec2(0.060, 0.055), cor::hex(0x5F7E8C), cor::LINHA))
    }
}

/// Mosca gorducha do tamanho de uma unha de gnomo, olhando para +Z.
fn mosca() -> Malha {
    let corpo = elipsoide(0.015, 0.014, 0.022, 2).pintar(Mat::Louca, cor::hex(0x3A3F4C)).com(elipsoide(0.014, 0.013, 0.012, 1).mover(0.0, 0.002, 0.024).pintar(Mat::Louca, cor::hex(0x8E3B34)));
    let asa = |l: f32| {
        superficie(3, 2, |u, v| vec3(l * (0.004 + 0.046 * u), 0.014 + 0.026 * u, -0.004 - 0.030 * u + (v - 0.5) * 0.036 * (PI * (0.15 + 0.80 * u)).sin())).dois_lados().pintar(Mat::Papel, cor::hex(0xE4EEF0))
    };
    juntar([corpo, asa(1.0), asa(-1.0)])
}

impl Meia {
    /// Medidas do esqueleto dela, sem costurar a malha.
    pub fn medidas(self) -> Medidas {
        Molde::de(self).m
    }
}

/// Ladrão de meia pronto para o jogo.
pub fn ladrao(q: Meia) -> Malha {
    let v = Vulto::novo(q);
    let meia = v.meia();
    let pano = Pano::novo(&meia);
    let roupa = juntar([v.barra(), v.rosto(&pano), v.enfeites(&pano), meia]).tremer(0.006, 4.5, q as u32 + 3);
    assar(juntar([roupa, v.olhos(), v.membros()]).refinar(0.2))
}
