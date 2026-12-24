//! Barris onde um gnomo de 1 u se esconde agachado: um em pé, de 1,25 u, e um caído com a boca para +Z.
//! Materiais: ripas de madeira, fita de ferro, rolha e palha.
//! História: a tampa não fecha direito, a ripa que quebrou no tombo ganhou um remendo de tábua torta, e a boca
//! do caído lascou de tanto gorro entrar com pressa.
use crate::achados::rolha;
use crate::oficina::*;
use forja::prelude::*;

const GROSSO: f32 = 0.055;

/// Barril de ripas em pé, com a base em y = 0.
struct Barril {
    alt: f32,
    /// Raio nas bocas e na barriga.
    boca: f32,
    barriga: f32,
    ripas: usize,
    semente: u64,
}

impl Barril {
    /// Raio de fora na altura `y`.
    fn raio(&self, y: f32) -> f32 {
        let t = y / self.alt * 2.0 - 1.0;
        self.barriga - (self.barriga - self.boca) * t.abs().powf(2.2)
    }

    fn passo(&self) -> f32 {
        TAU / self.ripas as f32
    }

    /// Uma ripa vergada, da base até `fim` (1 = inteira), com o lado de fora curvo e as quinas quebradas.
    /// A que não chega à boca acaba em lascas.
    fn ripa(&self, k: usize, fim: f32) -> Malha {
        // (fração da largura, profundidade) em volta da ripa; o lado de dentro é chato.
        const INTEIRA: [(f32, f32); 8] = [(-0.5, GROSSO), (-0.5, 0.012), (-0.44, 0.0), (0.0, -0.006), (0.44, 0.0), (0.5, 0.012), (0.5, GROSSO), (-0.5, GROSSO)];
        // A partida repete por dentro as dobras de fora, para cada lasca ter espessura.
        const FORA: [(f32, f32); 8] = [(-0.5, 0.012), (-0.44, 0.0), (-0.24, -0.004), (-0.07, -0.006), (0.09, -0.006), (0.27, -0.004), (0.44, 0.0), (0.5, 0.012)];
        let mut d = Dado::novo(self.semente * 100 + k as u64);
        let (a0, sai, larg) = (self.passo() * k as f32, d.mm(0.010), 1.0 - 0.05 * d.f());
        let (y0, y1) = (d.entre(0.0, 0.012), self.alt * fim + d.mm(0.025));
        let tom = cor::variar(cor::MADEIRA, &mut d, 0.22);
        let uv = d.f() * 5.0;
        let em = |(f, fundo): (f32, f32), y: f32| {
            let (s, c) = (a0 + f * self.passo() * larg).sin_cos();
            let r = self.raio(y) + sai - fundo;
            vec3(s * r, y, c * r)
        };
        let veio = |m: Malha, c: Vec3| m.cada(|v| v.uv = vec2(v.p.y + uv, v.uv.x)).pintar(Mat::Madeira, c);
        let base = |c: &[(f32, f32)]| ponta_serrada(&c.iter().map(|q| em(*q, y0)).collect::<Vec<_>>(), false).pintar(Mat::Corte, tom * 1.15);
        if fim < 1.0 {
            let lascas = FORA.map(|(f, _)| (f * 11.0).sin().abs() * d.entre(0.05, 0.16));
            let n = FORA.len();
            let volta: Vec<_> = (0..n).map(|i| (FORA[i], lascas[i])).chain((0..n).rev().map(|i| ((FORA[i].0, GROSSO), lascas[i] * 0.6))).chain([(FORA[0], lascas[0])]).collect();
            let lados = superficie(2 * n, 6, |u, v| {
                let (q, sobe) = volta[(u * 2.0 * n as f32).round() as usize];
                em(q, y0 + (y1 - y0) * v + if v > 0.99 { sobe } else { 0.0 })
            });
            let ponta = superficie(n - 1, 1, |u, v| {
                let i = (u * (n - 1) as f32).round() as usize;
                let (q, sobe) = volta[if v > 0.5 { 2 * n - 1 - i } else { i }];
                em(q, y1 + sobe)
            });
            return veio(lados.normais(35.0), tom).com(veio(ponta.normais(30.0), tom * 1.3)).com(base(&INTEIRA[..7]));
        }
        let n = INTEIRA.len() - 1;
        let lados = superficie(n, 9, |u, v| em(INTEIRA[(u * n as f32).round() as usize], y0 + (y1 - y0) * v));
        let ponta = ponta_serrada(&INTEIRA[..n].iter().map(|q| em(*q, y1)).collect::<Vec<_>>(), true).pintar(Mat::Corte, tom * 1.15);
        veio(lados.normais(35.0), tom).com(base(&INTEIRA[..n])).com(ponta)
    }

    /// Fita de ferro com as pontas rebitadas uma sobre a outra.
    fn aro(&self, y: f32, giro: f32) -> Malha {
        let (h, e) = (0.040, 0.012);
        let fita = |de: f32, ate: f32, sobe: f32| {
            let secao = [(-h, 0.0), (-h, e), (h, e), (h, 0.0), (-h, 0.0)];
            superficie(4, ((ate - de) * 4.2) as usize, |u, v| {
                let (dy, dr) = secao[(u * 4.0).round() as usize];
                let (s, c) = (de + (ate - de) * v).sin_cos();
                let r = self.raio(y + dy) + 0.017 + sobe + dr;
                vec3(s * r, y + dy, c * r)
            })
            .normais(35.0)
        };
        let mut m = fita(0.0, TAU + 0.05, 0.0).com(fita(-0.20, 0.10, e));
        for a in [-0.12f32, 0.02] {
            let r = self.raio(y) + 0.017 + 2.0 * e;
            m.somar(elipsoide(0.022, 0.022, 0.012, 3).girar_y(a.to_degrees()).mover(a.sin() * r, y, a.cos() * r));
        }
        m.girar_y(giro).pintar(Mat::Ferrugem, cor::FERRO).tingir(|v| Vec3::ONE.lerp(vec3(1.25, 0.72, 0.48), degrau(0.0, 0.5, ruido3(v.p * 5.0, 3))))
    }

    /// Tampo do fundo na altura `y`, no escuro.
    fn fundo(&self, y: f32) -> Malha {
        disco(self.raio(y) - GROSSO * 0.7, 18).mover(0.0, y, 0.0).pintar(Mat::Madeira, cor::MADEIRA_ESCURA)
    }

    /// Do lado de dentro, o escuro cresce da altura `claro` até `breu`.
    fn escurecer(&self, m: Malha, claro: f32, breu: f32) -> Malha {
        m.tingir(|v| {
            let dentro = vec2(v.p.x, v.p.z).length() < self.raio(v.p.y) - GROSSO * 0.6;
            Vec3::splat(1.0 - if dentro { 0.84 * degrau(claro, breu, v.p.y) } else { 0.0 })
        })
    }
}

/// Fecha a ponta serrada de uma ripa a partir dos pontos da seção.
fn ponta_serrada(volta: &[Vec3], cima: bool) -> Malha {
    let n = if cima { Vec3::Y } else { Vec3::NEG_Y };
    let v = volta.iter().map(|p| Vert { p: *p, n, uv: vec2(p.x, p.z), ..Default::default() }).collect();
    let i = (1..volta.len() as u32 - 1).flat_map(|k| if cima { [0, k, k + 1] } else { [0, k + 1, k] }).collect();
    Malha { v, i }
}

pub fn barril() -> Modelo {
    let b = Barril { alt: 1.16, boca: 0.44, barriga: 0.545, ripas: 13, semente: 3 };
    let corpo = b.escurecer(juntar((0..b.ripas).map(|k| b.ripa(k, 1.0))).com(b.fundo(0.07)), 1.1, 0.5);
    let mut m = sujar_pe(curtir(corpo, 0.55, 4), 0.30).com(b.aro(0.25, 118.0)).com(b.aro(0.91, -60.0));
    // A rolha tapa um furo na barriga, virada para a frente.
    m.somar(rolha(0.075, 0.13, 4).girar_x(90.0).mover(0.10, 0.56, b.raio(0.56) - 0.04));
    for (g, t) in [(70.0f32, 0.17), (92.0, 0.11), (215.0, 0.14)] {
        let (s, c) = g.to_radians().sin_cos();
        m.somar(seixo(vec3(t, t * 0.7, t * 0.8), g as u64).mover(s * 0.53, 0.0, c * 0.53));
    }
    Modelo::novo("barril", m).parte("tampa", tampa(&b), vec3(0.0, b.alt + 0.035, 0.02 - b.boca), Vec3::NEG_X).ponto("esconde", vec3(0.0, 0.08, 0.0), 0.0).ocupa(0.0, 0.0, 0.58).acabar(0.4, 0.5)
}

/// Três tábuas serradas em roda de raio `r`, deitadas, com o meio da espessura em y = 0.
fn roda_de_tabuas(r: f32, c: Vec3, semente: u64) -> Malha {
    let m = juntar([(-r, -0.17), (-0.17, 0.14), (0.14, r)].into_iter().enumerate().map(|(k, (x0, x1))| {
        let (x0, x1) = (x0 + 0.006, x1 - 0.006);
        let lado = |s: f32| (0..=6).map(move |i| x0 + (x1 - x0) * i as f32 / 6.0).map(move |x| vec2(x, s * (r * r - x * x).max(0.0009).sqrt()));
        let volta: Vec<Vec2> = lado(-1.0).chain(lado(1.0).rev()).collect();
        let tom = cor::variar(c, &mut Dado::novo(semente + k as u64), 0.18);
        chapa(&volta, &[], 0.05, 0.010).girar_x(-90.0).trocar_uv().pintar(Mat::Madeira, tom).mover(0.0, 0.006 * k as f32, 0.0)
    }));
    curtir(m, 0.55, semente as u32)
}

/// Tampa com uma travessa, de pivô na beira de trás. Está um pouco fora de esquadro.
fn tampa(b: &Barril) -> Malha {
    let r = b.boca + 0.035;
    let mut m = roda_de_tabuas(r, cor::MADEIRA_CLARA * 0.8, 50);
    m.somar(tabua(r * 1.55, 0.12, 0.045, cor::MADEIRA, 8).girar_y(8.0).mover(0.0, 0.050, 0.03));
    for x in [-0.24, 0.02, 0.26] {
        m.somar(prego(0.022).mover(x, 0.076, 0.03 - x * 0.14));
    }
    // Folha que caiu e ninguém varreu.
    m.somar(folha(0.26, 0.15, 0.25, 22.0, 5).girar_y(150.0).mover(0.22, 0.045, 0.30).dois_lados().pintar(Mat::Folha, cor::FOLHA_SECA));
    m.girar_y(5.0).mover(0.0, 0.0, b.boca)
}

pub fn barril_deitado() -> Modelo {
    const QUEBRADA: usize = 9;
    let b = Barril { alt: 1.42, boca: 0.50, barriga: 0.60, ripas: 14, semente: 9 };
    // As três de cima perderam a ponta: é por ali que o gorro de quem se esconde sai.
    let fim = |k| match k {
        QUEBRADA => 0.42,
        6 => 0.84,
        7 => 0.80,
        8 => 0.82,
        _ => 1.0,
    };
    let ripas = juntar((0..b.ripas).map(|k| b.ripa(k, fim(k))));
    let ripas = curtir(ripas, 0.60, 8).com(roda_de_tabuas(b.raio(0.07) - 0.045, cor::MADEIRA, 30).mover(0.0, 0.07, 0.0));
    let mut m = b.escurecer(ripas, 1.42, 0.75).com(b.aro(0.30, 100.0)).com(b.aro(1.10, 20.0));
    // O remendo: tábua torta pregada por cima do buraco.
    let a = b.passo() * QUEBRADA as f32;
    let pregos = juntar([(-0.36, -0.05), (-0.33, 0.06), (0.35, -0.05), (0.33, 0.05)].map(|(x, z)| prego(0.022).mover(x, 0.024, z)));
    let remendo = tabua(0.86, 0.21, 0.040, cor::MADEIRA_CINZA, 21).com(pregos).dobrar(Vec3::X, Vec3::NEG_Y, 16.0);
    m.somar(remendo.girar_y(11.0).girar_x(90.0).girar_z(90.0).mover(0.0, 0.80, b.barriga + 0.034).girar_y(a.to_degrees()));
    // Deita com a boca em +Z e o fundo em -Z, afundado até o piso de dentro ficar no nível do chão: quem entra
    // pisa ali, e a bota não fura a ripa de baixo.
    let alto = b.barriga - 0.07;
    let mut m = m.girar_x(90.0).mover(0.0, alto, -b.alt * 0.5);
    // Uma mancha só, no lado de cima que não pega sol.
    let musgo = musgo_em(&m, 3, 0.11, 6, |p, _| p.distance(vec3(0.20, 1.01, -0.42)) < 0.24);
    m.somar(musgo).somar(calcos()).somar(palha(&b, alto));
    Modelo::novo("barril_deitado", m).ponto("esconde", vec3(0.0, 0.0, 0.38), 0.0).ocupa(0.0, 0.0, 0.75).acabar(0.4, 0.6)
}

/// Duas cunhas de madeira e uma pedra, para o barril não rolar.
fn calcos() -> Malha {
    let cunha = |x: f32, z: f32, g: f32, s: u64| {
        let perfil = [vec2(-0.20, 0.0), vec2(0.17, 0.0), vec2(0.16, 0.22), vec2(0.11, 0.23)];
        let tom = cor::variar(cor::MADEIRA_CLARA, &mut Dado::novo(s), 0.2);
        chapa(&perfil, &[], 0.20, 0.010).girar_y(g).mover(x, 0.0, z).pintar(Mat::Madeira, tom)
    };
    juntar([cunha(0.42, 0.30, 0.0, 1), cunha(-0.42, 0.26, 180.0, 2), calhau(vec3(0.34, 0.28, 0.30), 5).mover(0.47, 0.0, -0.32), seixo(vec3(0.22, 0.17, 0.19), 6).mover(-0.44, 0.0, -0.36)])
}

/// Cama de palha amassada, com fiapos soltos que escapam pela boca.
fn palha(b: &Barril, alto: f32) -> Malha {
    // Altura do piso: dentro, a ripa de baixo; fora, o chão.
    let piso = |x: f32, z: f32| {
        let r = b.raio((z + b.alt * 0.5).clamp(0.0, b.alt)) - GROSSO;
        let dentro = alto - (r * r - x * x).max(0.0).sqrt();
        dentro + (0.004 - dentro) * degrau(0.66, 0.76, z)
    };
    let cama = superficie(9, 12, |u, v| {
        let (a, z) = (u * 2.0 - 1.0, -0.62 + 1.46 * v);
        let x = a * (0.33 + 0.05 * ruido3(vec3(z * 6.0, a.signum(), 0.0), 3)) * degrau(1.12, 0.86, v);
        let alta = 0.075 * (1.0 - a.powi(4)) * degrau(0.0, 0.06, v) * degrau(1.0, 0.72, v);
        vec3(x, piso(x, z) - 0.012 + alta * (1.0 + 0.6 * ruido3(vec3(x, 0.0, z) * 9.0, 4)), z)
    });
    let cama = cama.virar().trocar_uv().pintar(Mat::Barba, cor::hex(0xB98A3C)).tingir(|v| Vec3::splat(0.80 + 0.5 * ruido3(v.p * 11.0, 8)));
    let mut d = Dado::novo(17);
    cama.com(juntar((0..104).map(|_| {
        let z = d.entre(-0.45, 0.95);
        let x = d.mm(if z > 0.6 { 0.34 } else { 0.28 });
        let (g, l) = (d.mm(1.4), d.entre(0.07, 0.17));
        let e = vec3(g.sin() * l, 0.0, g.cos() * l);
        let p = vec3(x, 0.0, z);
        // Cada ponta assenta no próprio piso, e o meio arqueia.
        let em = |q: Vec3, sobe: f32| vec3(q.x, piso(q.x, q.z) + 0.05 * degrau(0.95, 0.55, q.z) + sobe, q.z);
        let tom = cor::variar(cor::CABELO_PALHA, &mut d, 0.30) * 0.80;
        tubo(&[em(p - e, d.f() * 0.03), em(p, d.entre(0.01, 0.05)), em(p + e, d.f() * 0.05)], |_| 0.0075, 3, Ponta::Aberta).pintar(Mat::Barba, tom)
    })))
}
