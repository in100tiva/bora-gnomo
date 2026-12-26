//! De que peças se faz um lugar: o modelo com que nasceu, os andares e melhorias que ganhou, a pintura e o que o
//! jogador pendurou nele.
use crate::acervo::{Acervo, Parte, Peca};
use forja::cor;
use glam::{Affine3A, Quat, Vec3};
use quintal::ANDAR;
use simula::{Adorno, Lugar, Pintura, TINTAS, Tipo};

pub struct Pedaco<'a> {
    pub peca: &'a Peca,
    /// Do modelo da peça para o chão do lugar.
    pub m: Affine3A,
    /// Até que altura dela já se ergueu, em u. `f32::MAX` = inteira.
    pub erguido: f32,
    /// É enfeite pendurado: tem luz própria e não conta no tamanho da casa.
    pub adorno: bool,
}

/// Quanto do que quebrou continua de pé.
const RUINA: f32 = 0.45;

/// Tudo o que se desenha de um lugar, do jeito em que ele está agora.
pub fn montar<'a>(a: &'a Acervo, l: &Lugar) -> Vec<Pedaco<'a>> {
    let mut v: Vec<Pedaco<'a>> = Vec::with_capacity(4);
    let mut por = |nome: &str, y: f32, erguido: f32| {
        if let Some(peca) = a.acha(nome) {
            v.push(Pedaco { peca, m: Affine3A::from_translation(Vec3::Y * y), erguido, adorno: false });
        }
    };
    por(l.modelo(), 0.0, f32::MAX);
    // A melhoria em andamento cresce de baixo para cima, por cima do que já está pronto.
    let feitas = l.nivel + u8::from(l.reforma.is_some());
    for k in 1..=feitas {
        let f = if k > l.nivel { l.reforma.unwrap_or(1.0) } else { 1.0 };
        match l.tipo {
            Tipo::Predio => por(&format!("predio_{}", k + 1), ANDAR * f32::from(k), if f < 1.0 { f * ANDAR } else { f32::MAX }),
            _ => {
                let nome = match l.modelo().strip_prefix("casa_cogumelo") {
                    Some(irma) => format!("casa_n{}{irma}", k + 1),
                    None => format!("{}_n{}", l.tipo.modelo(), k + 1),
                };
                let corte = a.acha(&nome).map_or(0.0, |p| p.limites.0.y + f * (p.limites.1.y - p.limites.0.y));
                por(&nome, 0.0, if f < 1.0 { corte } else { f32::MAX });
            }
        }
    }
    if l.tipo == Tipo::Predio {
        por("predio_teto", ANDAR * (f32::from(l.nivel) + 1.0 + l.reforma.unwrap_or(0.0)), f32::MAX);
    }
    let ate = match (l.obra < 1.0, l.quebrado()) {
        (true, _) => l.obra,
        (_, true) => RUINA + (1.0 - RUINA) * l.conserto.unwrap_or(0.0),
        _ => {
            pendurar(&mut v, a, l);
            return v;
        }
    };
    let corte = (ate * (altura(&v) + 0.35)).max(0.05);
    v.iter_mut().for_each(|p| p.erguido = corte - p.m.translation.y);
    v
}

/// Os enfeites que o jogador pôs na casa. Três foram feitos sob medida para cada casa; os outros têm um ponto nela.
fn pendurar<'a>(v: &mut Vec<Pedaco<'a>>, a: &'a Acervo, l: &Lugar) {
    for q in Adorno::TODOS.into_iter().filter(|q| l.cara.tem(*q)) {
        let achado = if matches!(q, Adorno::Lanternas | Adorno::Bandeirinhas | Adorno::Trepadeira) {
            a.acha(&format!("{}_{}", q.modelo(), l.modelo())).map(|p| (p, Affine3A::IDENTITY))
        } else {
            let ponto = v.iter().find_map(|p| p.peca.pontos.iter().find(|x| x.0 == q.modelo()).map(|x| p.m * Affine3A::from_rotation_translation(Quat::from_rotation_y(x.2.to_radians()), x.1)));
            a.acha(q.modelo()).zip(ponto)
        };
        v.extend(achado.map(|(peca, m)| Pedaco { peca, m, erguido: f32::MAX, adorno: true }));
    }
}

/// Altura do que está de pé, sem os enfeites.
fn altura(v: &[Pedaco]) -> f32 {
    v.iter().filter(|p| !p.adorno).map(|p| p.m.translation.y + p.peca.limites.1.y.min(p.erguido)).fold(0.0, f32::max)
}

/// Canto menor e canto maior do lugar inteiro, no chão dele. O modelo com que ele nasceu conta sempre por inteiro: é do
/// tamanho dele o andaime.
pub fn limites(v: &[Pedaco]) -> Option<(Vec3, Vec3)> {
    let base = v.first()?.peca.limites;
    Some(v.iter().filter(|p| !p.adorno).fold(base, |(x, y), p| {
        let (d, (a, b)) = (Vec3::from(p.m.translation), p.peca.limites);
        (x.min(a + d), y.max(b.with_y(b.y.min(p.erguido)) + d))
    }))
}

/// A tinta que o jogador escolheu para esta parte, na conta de multiplicar do motor.
pub fn tinta(l: &Lugar, p: &Parte) -> Vec3 {
    let k = Pintura::TODAS.iter().position(|q| q.parte() == p.nome).map_or(0, |k| usize::from(l.cara.cores[k]));
    if k == 0 { Vec3::ONE } else { cor::hex(TINTAS[k].1) / p.tom.max(Vec3::splat(0.02)) }
}
