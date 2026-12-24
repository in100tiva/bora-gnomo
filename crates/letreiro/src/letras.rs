//! Letras de feltro: o contorno da fonte vira uma almofada chata, costurada na beirada.
use forja::prelude::*;
use ttf_parser::{Face, OutlineBuilder};

const FONTE: &[u8] = include_bytes!("../../tela/fontes/LondrinaSolid-Black.ttf");

/// Meia largura do pregador e quanto a garra dele desce abaixo da corda.
const GARRA: Vec2 = vec2(0.075, 0.26);

#[derive(Default)]
struct Tracado(Vec<Vec<Vec2>>);

impl OutlineBuilder for Tracado {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.push(vec![vec2(x, y)]);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.0.last_mut().expect("todo traço começa com move_to").push(vec2(x, y));
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let l = self.0.last_mut().expect("todo traço começa com move_to");
        let (a, b, c) = (l[l.len() - 1], vec2(x1, y1), vec2(x, y));
        l.extend((1..=6).map(|k| k as f32 / 6.0).map(|t| a.lerp(b, t).lerp(b.lerp(c, t), t)));
    }
    fn curve_to(&mut self, _: f32, _: f32, _: f32, _: f32, _: f32, _: f32) {
        unreachable!("fonte TrueType só tem curva de segundo grau");
    }
    fn close(&mut self) {}
}

/// Direção que sai do feltro no ponto `k` de uma linha fechada.
fn fora(l: &[Vec2], k: usize) -> Vec2 {
    let n = l.len();
    (l[(k + 1) % n] - l[(k + n - 1) % n]).normalize_or(Vec2::X).perp()
}

/// Ponto na face da frente (`s` = 1) ou de trás (`s` = -1) de uma peça chata, a `sobe` u do pano.
fn na_face(corpo: &Arvore, p: Vec2, s: f32, sobe: f32) -> Vec3 {
    p.extend(s * (corpo.acertar(p.extend(s), Vec3::Z * -s, 1.0).map_or(0.0, |t| 1.0 - t.t) + sobe))
}

/// Letra recortada no plano XY: a linha de fora e a de cada buraco. O feltro fica à direita de quem
/// anda pela linha, como na fonte.
#[derive(Clone)]
pub struct Recorte(Vec<Vec<Vec2>>);

impl Recorte {
    /// `alt` é a altura da maiúscula em u. A letra nasce centrada em x = 0, com o alto em y = 0.
    pub fn novo(c: char, alt: f32) -> Self {
        let f = Face::parse(FONTE, 0).expect("fonte embutida");
        let mut t = Tracado::default();
        let b = f.glyph_index(c).and_then(|g| f.outline_glyph(g, &mut t)).expect("letra que a fonte tem");
        let k = alt / f.capital_height().expect("fonte com altura de maiúscula") as f32;
        let meio = vec2((b.x_min + b.x_max) as f32 * 0.5, b.y_max as f32);
        let linhas = t.0.into_iter().enumerate().map(|(i, l)| {
            let mut l: Vec<Vec3> = l.into_iter().map(|p| ((p - meio) * k).extend(0.0)).collect();
            l.push(l[0]);
            let n = (comprimento(&l) / 0.055).round() as usize;
            let mut l: Vec<Vec2> = reamostrar(&l, n + 1)[..n].iter().map(|p| p.truncate()).collect();
            // Tesoura não faz canto vivo em feltro grosso.
            for _ in 0..2 {
                l = (0..n).map(|k| (l[(k + n - 1) % n] + l[k] * 2.0 + l[(k + 1) % n]) * 0.25).collect();
            }
            // A linha da costura come o buraco da letra: ele nasce mais largo.
            if i > 0 { (0..n).map(|k| l[k] - fora(&l, k) * 0.045).collect() } else { l }
        });
        Recorte(linhas.collect())
    }
    pub fn levar(mut self, graus: f32, d: Vec2) -> Self {
        let g = Vec2::from_angle(graus.to_radians());
        self.0.iter_mut().flatten().for_each(|p| *p = g.rotate(*p) + d);
        self
    }
    pub fn limites(&self) -> (Vec2, Vec2) {
        self.0[0].iter().fold((Vec2::MAX, Vec2::MIN), |(a, b), p| (a.min(*p), b.max(*p)))
    }
    /// Altura da beirada de cima da letra em `x`.
    pub fn topo(&self, x: f32) -> f32 {
        let l = &self.0[0];
        (0..l.len()).map(|k| (l[k], l[(k + 1) % l.len()])).filter(|(a, b)| (a.x <= x) != (b.x <= x)).map(|(a, b)| a.y + (b.y - a.y) * (x - a.x) / (b.x - a.x)).fold(f32::MIN, f32::max)
    }
    /// Distância até a beirada; negativa em cima do feltro.
    fn distancia(&self, p: Vec2) -> f32 {
        let (mut d, mut fora) = (f32::MAX, true);
        for l in &self.0 {
            let mut a = l[l.len() - 1];
            for &b in l {
                let (e, w) = (b - a, p - a);
                d = d.min(w.distance_squared(e * (w.dot(e) / e.length_squared()).clamp(0.0, 1.0)));
                if (a.y <= p.y) != (b.y <= p.y) && a.x + (p.y - a.y) / e.y * e.x > p.x {
                    fora = !fora;
                }
                a = b;
            }
        }
        if fora { d.sqrt() } else { -d.sqrt() }
    }

    /// Duas folhas de feltro com recheio no meio. `gordo` é a meia espessura do recheio; em cada ponto de
    /// `presas` um pregador desce da corda e espreme o pano.
    pub fn almofada(&self, gordo: f32, presas: &[Vec2], semente: u32) -> Malha {
        /// Meia espessura das duas folhas juntas, e a largura da beirada sem recheio.
        const FOLHA: f32 = 0.045;
        const BEIRA: f32 = 0.05;
        let (letra, presas) = (self.clone(), presas.to_vec());
        let (a, b) = self.limites();
        let meio = ((a + b) * 0.5).extend(0.0);
        let mut barro = Barro::novo();
        barro.livre(meio, a.distance(b) * 0.5 + 0.1, move |q| {
            let p = q + meio;
            let (d, z) = (letra.distancia(p.truncate()), p.z.abs());
            let folhas = vec2((d + FOLHA).max(0.0), z).length() - FOLHA;
            // Um quarto de volta que sobe depois da beirada, chato no meio do traço.
            let recheio = vec2((d + BEIRA + gordo).max(0.0), z).length() - gordo;
            let aperto = presas.iter().map(|g| p.truncate() - *g).map(|v| vec2(v.x, v.y - v.y.clamp(-GARRA.y, 0.0)).length()).fold(9.0, f32::min);
            let recheio = recheio.max((z - FOLHA - (aperto - GARRA.x).max(0.0)) * 0.7);
            let h = (0.5 + 0.5 * (folhas - recheio) / 0.04).clamp(0.0, 1.0);
            mistura(folhas, recheio, h) - 0.04 * h * (1.0 - h)
        });
        barro.amassar(0.014, 2.6, semente);
        let m = barro.esculpir(0.05).mat(Mat::Feltro);
        let alvo = m.triangulos() / 3;
        m.simplificar(alvo, 0.008)
    }

    /// Ponto caseado: um fio corre pela beirada e, a cada passo, abraça o pano e morde para dentro.
    /// `k` é o tamanho do ponto; 1 serve para uma letra de 2 u.
    pub fn casear(&self, corpo: &Arvore, k: f32, semente: u64) -> Malha {
        let mut d = Dado::novo(semente);
        let (r, mut m) = (0.022 * k, Malha::nova());
        for (i, l) in self.0.iter().enumerate() {
            // Em volta do buraco os pontos são curtos e poucos, para ele continuar aberto.
            let (passo, alc) = if i == 0 { (0.225 * k, 0.12 * k) } else { (0.26 * k, 0.07 * k) };
            let mut volta: Vec<Vec3> = l.iter().map(|p| p.extend(0.0)).collect();
            volta.push(volta[0]);
            let n = (comprimento(&volta) / passo).round() as usize * 3;
            let p: Vec<Vec2> = reamostrar(&volta, n + 1)[..n].iter().map(|p| p.truncate()).collect();
            // Entre um ponto e outro o fio da beirada faz barriga.
            let fio: Vec<Vec3> = (0..=n).map(|j| (p[j % n] + fora(&p, j % n) * r * [0.0, 0.3, 0.3][j % 3]).extend(0.0)).collect();
            m.somar(tubo(&fio, |_| r, 4, Ponta::Aberta));
            for j in (0..n).step_by(3) {
                let f = fora(&p, j).rotate(Vec2::from_angle(d.mm(0.16)));
                let a = alc * d.entre(0.85, 1.15);
                let em = |t: f32, s: f32, sobe: f32| na_face(corpo, p[j] - f * a * t, s, r * sobe);
                m.somar(tubo(&[em(1.0, 1.0, -1.0), em(0.8, 1.0, 0.6), em(0.15, 1.0, 0.8), (p[j] + f * r * 0.8).extend(0.0), em(0.15, -1.0, 0.8), em(1.0, -1.0, -0.5)], |_| r, 4, Ponta::Aberta));
            }
        }
        m.mat(Mat::Corda)
    }
}

/// Remendo quase quadrado de `lado` u, assentado na frente de uma letra e preso com pontos largos.
pub fn remendo(corpo: &Arvore, meio: Vec2, lado: f32, c: Vec3, linha: Vec3, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let g = Vec2::from_angle(d.entre(0.1, 0.25));
    let quinas = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, y)| meio + g.rotate(vec2(x * d.entre(0.44, 0.54), y * d.entre(0.44, 0.54)) * lado));
    let pano = chapa(&arredondar(&quinas, lado * 0.18, 2, true), &[], 0.05, 0.02).refinar(0.13).deformar(|p| na_face(corpo, p.truncate(), 1.0, p.z)).pintar(Mat::Feltro, c);
    let pontos = (0..8).map(|k| {
        let (a, b) = (quinas[k / 2], quinas[(k / 2 + 1) % 4]);
        let (p, f) = (a.lerp(b, [0.31, 0.69][k % 2]), -(b - a).normalize().perp().rotate(Vec2::from_angle(d.mm(0.2))));
        let em = |t: f32, sobe: f32| na_face(corpo, p + f * t, 1.0, sobe);
        tubo(&[em(-0.06, 0.01), em(-0.045, 0.048), em(0.01, 0.048), em(0.065, 0.0)], |_| 0.02, 5, Ponta::Aberta)
    });
    pano.com(juntar(pontos).pintar(Mat::Corda, linha))
}
