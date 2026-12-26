//! Lenho: tronco, raízes e galhos esculpidos num corpo só.
//!
//! Cada membro é um caminho com raio. A soma deles vira um campo de distância com sulcos de casca que
//! acompanham o membro; o `Barro` transforma o campo em malha e a UV é refeita membro por membro, para
//! o veio da casca correr sempre no comprimento.
use crate::adorno::lascas;
use forja::barro::Peca;
use forja::prelude::*;
use glam::{Mat3, Vec4, vec4};
use std::collections::HashMap;
use std::sync::Arc;

/// Lado do ladrilho da casca e da madeira velha, em u: a volta de cada membro fecha num múltiplo dele.
const LADRILHO: f32 = 2.0;
/// A casca é esticada: sulcos compridos de árvore gigante, e menos repetição à vista.
const ESTICA: Vec2 = Vec2::new(0.55, 0.72);

/// Caminho com raio: um tronco, uma raiz, um galho.
pub struct Membro {
    p: Vec<Vec3>,
    r: Vec<f32>,
    /// Distância percorrida até cada ponto.
    s: Vec<f32>,
    /// De onde o ângulo em volta começa a contar.
    lado: Vec<Vec3>,
    /// Largura da emenda com o resto do corpo.
    emenda: f32,
    caixa: (Vec3, Vec3),
    /// Quanto V anda numa volta inteira.
    volta_uv: f32,
}

/// Onde um ponto está em relação a um membro.
struct Local {
    /// Distância até a pele lisa.
    d: f32,
    /// Posição no comprimento e raio ali.
    s: f32,
    r: f32,
    /// Ângulo em volta, em voltas, já com a torção da casca.
    volta: f32,
}

impl Membro {
    /// `pts`: posição e raio; a linha passa macia por todos.
    pub fn novo(pts: &[Vec4], emenda: f32) -> Self {
        let g = |k: isize| pts[k.clamp(0, pts.len() as isize - 1) as usize];
        let mut l = vec![];
        for k in 0..pts.len() as isize - 1 {
            let [a, b, c, d] = [g(k - 1), g(k), g(k + 1), g(k + 2)];
            let n = ((c - b).truncate().length() / 0.55).ceil().clamp(2.0, 5.0) as usize;
            for i in 0..n {
                let t = i as f32 / n as f32;
                l.push(0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t));
            }
        }
        l.push(*pts.last().unwrap());
        let p: Vec<Vec3> = l.iter().map(|q| q.truncate()).collect();
        let r: Vec<f32> = l.iter().map(|q| q.w.max(0.02)).collect();
        let mut s = vec![0.0f32];
        let tang: Vec<Vec3> = (0..p.len()).map(|k| (p[(k + 1).min(p.len() - 1)] - p[k.saturating_sub(1)]).normalize_or(Vec3::Y)).collect();
        let mut lado = vec![(Vec3::X - tang[0] * tang[0].x).normalize_or(tang[0].any_orthonormal_vector())];
        for k in 1..p.len() {
            s.push(s[k - 1] + p[k].distance(p[k - 1]));
            let q = Quat::from_rotation_arc(tang[k - 1], tang[k]) * lado[k - 1];
            lado.push((q - tang[k] * q.dot(tang[k])).normalize_or(tang[k].any_orthonormal_vector()));
        }
        let caixa = p.iter().zip(&r).fold((Vec3::MAX, Vec3::MIN), |(a, b), (q, r)| (a.min(*q - *r), b.max(*q + *r)));
        let medio = r.iter().sum::<f32>() / r.len() as f32;
        let volta_uv = (TAU * medio * ESTICA.y / LADRILHO).round().max(1.0) * LADRILHO;
        Membro { p, r, s, lado, emenda, caixa, volta_uv }
    }

    /// Pontos escritos como (x, y, z, raio).
    pub fn de(pts: &[(f32, f32, f32, f32)], emenda: f32) -> Self {
        Self::novo(&pts.iter().map(|&(x, y, z, r)| vec4(x, y, z, r)).collect::<Vec<_>>(), emenda)
    }

    /// Ponto do caminho a `t` (0..1) do começo, com o raio dali: de onde brota uma raiz mais fina.
    pub fn em(&self, t: f32) -> (Vec3, f32) {
        let s = self.s.last().unwrap() * t;
        let k = self.s.partition_point(|&x| x < s).clamp(1, self.s.len() - 1);
        let t = ((s - self.s[k - 1]) / (self.s[k] - self.s[k - 1]).max(1e-6)).clamp(0.0, 1.0);
        (self.p[k - 1].lerp(self.p[k], t), mistura(self.r[k - 1], self.r[k], t))
    }

    fn local(&self, p: Vec3, torce: f32) -> Local {
        let mut m = (f32::MAX, 0, 0.0f32);
        for k in 0..self.p.len() - 1 {
            let (a, ab) = (self.p[k], self.p[k + 1] - self.p[k]);
            let t = ((p - a).dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0);
            let d = p.distance(a + ab * t) - mistura(self.r[k], self.r[k + 1], t);
            if d < m.0 {
                m = (d, k, t);
            }
        }
        let (d, k, t) = m;
        let eixo = (self.p[k + 1] - self.p[k]).normalize_or(Vec3::Y);
        let v = p - self.p[k].lerp(self.p[k + 1], t);
        let x = self.lado[k].lerp(self.lado[k + 1], t);
        let x = (x - eixo * x.dot(eixo)).normalize_or(eixo.any_orthonormal_vector());
        let s = mistura(self.s[k], self.s[k + 1], t);
        Local { d, s, r: mistura(self.r[k], self.r[k + 1], t), volta: v.dot(eixo.cross(x)).atan2(v.dot(x)) / TAU + s * torce }
    }

    /// Ponto do eixo e raio na altura `y` (para membros que sobem).
    fn na_altura(&self, y: f32) -> (Vec3, f32) {
        let k = self.p.windows(2).position(|w| w[0].y <= y && w[1].y > y).unwrap_or(self.p.len() - 2);
        let t = ((y - self.p[k].y) / (self.p[k + 1].y - self.p[k].y).max(1e-6)).clamp(0.0, 1.0);
        (self.p[k].lerp(self.p[k + 1], t), mistura(self.r[k], self.r[k + 1], t))
    }
}

/// Desenho dos sulcos na geometria. A textura cuida do que é menor.
#[derive(Clone, Copy)]
pub struct Sulcos {
    pub fundura: f32,
    /// Distância entre um sulco e outro, em u.
    pub largura: f32,
    /// Quanto o sulco se quebra no comprimento: 0,1 = comprido, 0,5 = placas.
    pub quebra: f32,
    /// Fundura das calhas largas do tronco, em fração do raio.
    pub gomos: f32,
    /// Voltas por u: a casca sobe em espiral.
    pub torce: f32,
    pub semente: u32,
}

pub struct Lenho {
    pub membros: Vec<Membro>,
    pub sulcos: Sulcos,
}

fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k.max(1e-5);
    a.min(b) - h * h * k * 0.25
}

impl Lenho {
    /// Quanto o ponto está no fundo de um sulco (0 = crista, 1 = fundo) e a saliência do gomo, em u.
    fn sulco(&self, l: &Local) -> (f32, f32) {
        let k = &self.sulcos;
        let (sn, cs) = (l.volta * TAU).sin_cos();
        let v = vec2(cs, sn) * l.r;
        let torto = ruido3(vec3(v.x, v.y, l.s * 0.6) * 0.55, k.semente + 1) * 0.8;
        let q = vec3(v.x / k.largura + torto, v.y / k.largura - torto, l.s * k.quebra / k.largura);
        let fundo = degrau(0.36, 0.0, ruido3(q, k.semente).abs());
        let risca = degrau(0.24, 0.0, ruido3(q * vec3(2.2, 2.2, 1.7) + 9.0, k.semente + 2).abs());
        // Gomo: calha estreita onde o ruído passa por zero, lombo largo entre uma e outra.
        let gomo = ruido3(vec3(cs * 1.15, sn * 1.15, l.s * 0.075), k.semente + 3).abs().min(0.42) * 2.4 - 0.45;
        (fundo + 0.4 * risca * (1.0 - fundo), gomo * l.r * k.gomos)
    }

    /// Distância até a madeira, com emendas macias e sulcos.
    fn distancia(&self, p: Vec3) -> f32 {
        let mut d = f32::MAX;
        let (mut soma, mut peso) = (0.0, 0.0);
        // Lá em cima, na neblina, a textura basta: os triângulos ficam para o pé.
        let fundura = self.sulcos.fundura * mistura(1.0, 0.25, degrau(8.0, 15.0, p.y));
        for m in &self.membros {
            if p.clamp(m.caixa.0, m.caixa.1).distance(p) > d + m.emenda {
                continue;
            }
            let l = m.local(p, self.sulcos.torce);
            if l.d.abs() < 1.1 {
                let (fundo, gomo) = self.sulco(&l);
                let w = (-6.0 * l.d).exp();
                soma += w * (fundura * (l.r / 1.3).clamp(0.3, 1.0) * fundo - gomo);
                peso += w;
            }
            d = if d == f32::MAX { l.d } else { smin(d, l.d, m.emenda) };
        }
        if peso > 0.0 { d + soma / peso } else { d }
    }

    /// Fundo do sulco (0..1) no membro mais próximo: serve para sujar a casca.
    pub fn fundo(&self, p: Vec3) -> f32 {
        self.sulco(&self.membros[self.dono(p)].local(p, self.sulcos.torce)).0
    }

    fn dono(&self, p: Vec3) -> usize {
        let d = |m: &Membro| m.local(p, 0.0).d;
        (0..self.membros.len()).min_by(|&a, &b| d(&self.membros[a]).total_cmp(&d(&self.membros[b]))).unwrap()
    }

    /// Ponto e normal da pele do membro `m` na altura `y`, no rumo `g` (graus; 0 = +Z, 90 = +X).
    pub fn pele(&self, m: usize, y: f32, g: f32) -> (Vec3, Vec3) {
        let (c, r) = self.membros[m].na_altura(y);
        let fora = rumo(g);
        let mut p = c + fora * (r + 0.8);
        for _ in 0..40 {
            p -= fora * self.distancia(p).clamp(-0.2, 0.2) * 0.8;
        }
        let e = 0.25;
        let n = [Vec3::X, Vec3::Y, Vec3::Z].map(|u| self.distancia(p + u * e) - self.distancia(p - u * e));
        (p, Vec3::from(n).normalize_or(fora))
    }

    /// Esculpe entre as alturas `de` e `ate` e reduz a `tri` triângulos. `mais` acrescenta peças e
    /// cortes ao barro; `mat` diz o material de cada ponto da pele (ponto e normal).
    pub fn esculpir(self: &Arc<Self>, celula: f32, de: f32, ate: f32, tri: usize, mais: impl FnOnce(&mut Barro), mat: impl Fn(Vec3, Vec3) -> Mat) -> Malha {
        let (a, b) = self.membros.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), m| (a.min(m.caixa.0), b.max(m.caixa.1)));
        let (a, b) = (a - 0.15, b + 0.15);
        let meia = (b.x - a.x).max(b.z - a.z) * 0.5;
        let (meio, eu) = ((a + b) * 0.5, self.clone());
        let mut barro = Barro::novo();
        let c = vec3(meio.x, de + meia, meio.z);
        barro.livre(c, meia, move |q| {
            let p = q + c;
            eu.distancia(p).max(de - p.y).max(p.y - ate)
        });
        // Só estica a caixa da escultura até o alto, sem encher o espaço dos lados.
        if ate > de + 2.0 * meia {
            barro.livre(vec3(meio.x, ate - meia, meio.z), meia, |_| 1e6);
        }
        mais(&mut barro);
        let m = barro.esculpir(celula).cada(|v| v.mat = mat(v.p, v.n)).simplificar(tri, 0.06);
        // O fundo chato fica dentro da terra e o topo, na neblina.
        self.vestir(alinhar(m.manter(|p| p.y > de + 0.03)))
    }

    /// Refaz a UV: U corre no comprimento do membro mais próximo e V dá a volta nele; o corte serrado
    /// ganha os anéis. Onde membros ou materiais se encontram o vértice é repetido, para nada borrar.
    fn vestir(&self, m: Malha) -> Malha {
        let mut s = Malha::nova();
        let mut feito: HashMap<(u32, usize, i32, Mat), u32> = HashMap::new();
        for t in m.i.as_chunks::<3>().0 {
            let v = [0, 1, 2].map(|k| m.v[t[k] as usize]);
            let meio = (v[0].p + v[1].p + v[2].p) / 3.0;
            let d = self.dono(meio);
            let mb = &self.membros[d];
            let centro = mb.local(meio, self.sulcos.torce).volta;
            // O motor lê um material por triângulo: vale o da maioria.
            let mat = if v[1].mat == v[2].mat { v[1].mat } else { v[0].mat };
            for (&k, v) in t.iter().zip(v) {
                let l = mb.local(v.p, self.sulcos.torce);
                let volta = (centro - l.volta).round();
                let novo = *feito.entry((k, d, volta as i32, mat)).or_insert_with(|| {
                    // Um empurrão largo tira os liquens da textura da formação de soldado.
                    let solto = (ruido_vec(v.p * 0.33, 5) * vec3(0.9, 0.55, 0.0)).truncate();
                    // Na parede partida só a fundura anda: sem ela na conta a textura viraria risco.
                    let fundura = if mat == Mat::Casca { 0.0 } else { l.d };
                    let uv = match mat {
                        Mat::Corte => Vec2::from_angle(l.volta * TAU) * ((l.d + l.r) / l.r / 1.05).min(1.0) * 0.45 + 0.5,
                        _ => vec2(l.s, fundura * 1.4) * ESTICA + vec2(d as f32 * 0.37 + fundura * 0.8, (l.volta + volta) * mb.volta_uv) + solto,
                    };
                    s.v.push(Vert { uv, mat, tri: false, ..v });
                    s.v.len() as u32 - 1
                });
                s.i.push(novo);
            }
        }
        s
    }
}

/// Traz as normais da escultura para perto das faces que sobraram depois de simplificar.
fn alinhar(mut m: Malha) -> Malha {
    let mut soma = vec![Vec3::ZERO; m.v.len()];
    for t in m.i.as_chunks::<3>().0 {
        let [a, b, c] = [0, 1, 2].map(|k| m.v[t[k] as usize].p);
        let n = (b - a).cross(c - a);
        t.iter().for_each(|&k| soma[k as usize] += n);
    }
    for (v, s) in m.v.iter_mut().zip(soma) {
        let g = s.normalize_or(v.n);
        v.n = (v.n * degrau(0.0, 0.7, v.n.dot(g)) + g).normalize_or(g);
    }
    m
}

/// Direção no chão a partir de graus: 0 = +Z, 90 = +X, como nos pontos do modelo.
pub fn rumo(graus: f32) -> Vec3 {
    let (s, c) = graus.to_radians().sin_cos();
    vec3(s, 0.0, c)
}

/// Casca de crista clara e sulco escuro, madeira nua clara, oco escuro. Até `alto` u do chão tudo fica
/// encardido, e o que raspa no chão tem cor de terra úmida.
pub fn encardir(l: &Lenho, m: Malha, base: Vec3, semente: u32, alto: f32) -> Malha {
    m.cada(|v| {
        let mancha = fbm3(v.p * vec3(0.45, 0.25, 0.45) * (1.5 / alto).sqrt(), 3, semente);
        let terra = Vec3::ONE.lerp(vec3(0.60, 0.58, 0.52), degrau(alto, -0.1, v.p.y)) * mistura(1.0, 0.55, degrau(alto * 0.3, 0.05, v.p.y));
        v.cor = match v.mat {
            Mat::Casca => {
                let c = base.lerp(cor::hex(0x857A6C), (0.30 + mancha * 0.9).clamp(0.0, 0.75));
                c * (1.18 - 0.50 * l.fundo(v.p) + 0.25 * mancha) * terra
            }
            Mat::Madeira | Mat::Corte => cor::MADEIRA_CLARA * (0.80 + 0.3 * mancha),
            Mat::MadeiraVelha => cor::hex(0x9C8A72) * (0.85 + 0.4 * mancha),
            // Dentro do oco quase não chega luz.
            _ => cor::hex(0x2E2118),
        };
    })
}

/// Distância até uma linha grossa. O `Barro::tubo` da forja devolve 0 longe dele, então serve só para somar
/// de perto, nunca para cavar.
pub fn ate_linha(p: Vec3, l: &[(Vec3, f32)]) -> f32 {
    l.windows(2)
        .map(|w| {
            let e = w[1].0 - w[0].0;
            let t = ((p - w[0].0).dot(e) / e.length_squared()).clamp(0.0, 1.0);
            p.distance(w[0].0 + e * t) - mistura(w[0].1, w[1].1, t)
        })
        .fold(f32::MAX, f32::min)
}

pub fn linha(b: &mut Barro, l: Vec<(Vec3, f32)>) -> &mut Peca {
    let c = l[l.len() / 2].0;
    let env = l.iter().map(|(p, r)| p.distance(c) + r).fold(0.0, f32::max);
    b.livre(c, env, move |q| ate_linha(q + c, &l))
}

/// Oco de nó: beiço de casca em volta de um buraco escuro.
pub struct Oco {
    p: Vec3,
    /// Colunas: lado, para fora, para cima.
    eixos: Mat3,
    larg: f32,
    alt: f32,
}

impl Oco {
    pub fn em((p, n): (Vec3, Vec3), larg: f32, alt: f32) -> Self {
        let cima = (Vec3::Y - n * n.y).normalize_or(Vec3::Y);
        Oco { p, eixos: Mat3::from_cols(n.cross(cima), n, cima), larg, alt }
    }
    pub fn cavar(&self, b: &mut Barro) {
        let beico: Vec<(Vec3, f32)> = (0..=12)
            .map(|k| {
                let a = TAU * k as f32 / 12.0;
                (self.p + self.eixos * vec3(a.cos() * self.larg * 1.12, 0.02, a.sin() * self.alt * 1.10), self.larg * (0.40 + 0.08 * (a * 2.0 + 1.0).sin()))
            })
            .collect();
        linha(b, beico).fundir(0.35);
        b.elipsoide(self.p - self.eixos.y_axis * self.larg * 0.35, vec3(self.larg, self.larg * 1.9, self.alt)).girar(Quat::from_mat3(&self.eixos)).cavar().fundir(0.10);
    }
    pub fn dentro(&self, p: Vec3) -> bool {
        let q = self.eixos.transpose() * (p - self.p);
        vec2(q.x / self.larg, q.z / self.alt).length() < 1.02 && q.y < 0.12
    }
}

/// Galho que o vento levou: sobrou o toco, com a madeira clara e lascada à mostra.
pub struct Quebrado {
    ponta: Vec3,
    dir: Vec3,
    r: f32,
}

impl Quebrado {
    /// Nasce na pele `(p, n)` do tronco e sobe `comp` u.
    pub fn novo((p, n): (Vec3, Vec3), comp: f32, r: f32, l: &mut Vec<Membro>) -> Self {
        let dir = (n + Vec3::Y * 0.75).normalize();
        let ponta = p + dir * comp;
        l.push(Membro::novo(&[(p - n * r * 1.2 - Vec3::Y * r).extend(r * 1.35), (p + n * r * 0.4).extend(r * 1.15), (p + dir * comp * 0.55 + n * 0.08).extend(r * 1.02), (ponta + dir * r).extend(r * 0.95)], r * 1.1));
        Quebrado { ponta, dir, r }
    }
    /// Distância até o que o vento levou, contada da ponta: negativa do lado de lá.
    fn falta(dir: Vec3, r: f32, q: Vec3) -> f32 {
        let (x, _) = dir.any_orthonormal_pair();
        (-q.dot(dir) + q.dot(x) * 0.55 + ruido3(q * 2.6 / r, 8) * r * 0.35).max(q.length() - r * 2.6)
    }
    pub fn cortar(&self, b: &mut Barro) {
        let (dir, r) = (self.dir, self.r);
        b.livre(self.ponta, r * 3.0, move |q| Self::falta(dir, r, q)).cavar().fundir(0.04);
    }
    pub fn no_corte(&self, p: Vec3) -> bool {
        Self::falta(self.dir, self.r, p - self.ponta) < self.r * 0.12
    }
    /// 1 no meio do corte e 0 na beirada dele: a madeira clareia aos poucos, sem dente contra a casca.
    pub fn cerne(&self, p: Vec3) -> f32 {
        if self.no_corte(p) { degrau(1.10, 0.50, (p - self.ponta).reject_from_normalized(self.dir).length() / self.r) } else { 0.0 }
    }
    pub fn lascas(&self, semente: u64) -> Malha {
        lascas(self.ponta - self.dir * self.r * 0.35, self.dir, self.r * 0.82, self.r * 1.5, 9, semente)
    }
}
