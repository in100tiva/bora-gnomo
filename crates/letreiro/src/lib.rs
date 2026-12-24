//! Letreiro da tela de título: "Bora, Gnomo!" secando no varal.
//! 9 u de vara a vara (9,8 com folhas e pedras) e 5 de altura. Feltro, linha grossa, madeira e corda.
//! História: faltou feltro para um "o" e para a exclamação, então serviram um botão e um fósforo.
use forja::prelude::*;

mod letras;
mod varal;

use letras::{Recorte, remendo};
use varal::{Varal, fio, pregador, vara};

pub const CATALOGO: &[(&str, fn() -> Modelo)] = &[("letreiro", letreiro)];

/// Em ordem de leitura.
const NOMES: [&str; 11] = ["letra0", "letra1", "letra2", "letra3", "letra4", "letra5", "letra6", "letra7", "letra8", "letra9", "letra10"];

/// Raio do botão que faz as vezes de "o".
const BOTAO: f32 = 0.70;

struct Letra {
    /// '●' é o botão e '!' o fósforo; o resto é feltro.
    c: char,
    /// Altura da maiúscula nesse corte, em u.
    alt: f32,
    cor: Vec3,
    /// Onde os pregadores mordem, em u a partir do meio da letra.
    presas: &'static [f32],
    /// Graus a mais que a inclinação da corda.
    tomba: f32,
}

impl Letra {
    fn largura(&self) -> f32 {
        match self.c {
            '●' => BOTAO * 2.0,
            '!' => 0.46,
            c => {
                let (a, b) = Recorte::novo(c, self.alt).limites();
                b.x - a.x
            }
        }
    }
}

/// Pendura as letras lado a lado na corda, em volta de `meio`. Devolve também o x de cada uma.
fn enfileirar(letras: &[Letra], a: Vec3, b: Vec3, meio: f32) -> (Varal, Vec<f32>) {
    const VAO: f32 = 0.15;
    let total = letras.iter().map(|l| l.largura() + VAO).sum::<f32>() - VAO;
    let mut x = meio - total * 0.5;
    let pos: Vec<f32> = letras
        .iter()
        .map(|l| {
            x += l.largura() + VAO;
            x - VAO - l.largura() * 0.5
        })
        .collect();
    // Letra maior pesa mais e puxa mais a corda.
    let cargas = letras.iter().zip(&pos).flat_map(|(l, x)| l.presas.iter().map(move |g| (x + g, 0.24 * l.largura() * l.alt / l.presas.len() as f32))).collect();
    (Varal { a, b, cargas }, pos)
}

/// Letra de feltro pendurada em `presas`, com a corda passando pela origem.
fn feltro(l: &Letra, presas: &[Vec2], inclina: f32, linha: Vec3, semente: u64) -> Malha {
    let r = Recorte::novo(l.c, l.alt).levar(inclina + l.tomba, Vec2::ZERO);
    // A letra sobe até o primeiro pregador morder.
    let sobe = presas.iter().map(|g| g.y - r.topo(g.x)).fold(f32::MAX, f32::min) - 0.09;
    let r = r.levar(0.0, vec2(0.0, sobe));
    let k = l.alt / 2.1;
    let mut d = Dado::novo(semente);
    let corpo = r.almofada(0.21 * k, presas, semente as u32).cor(cor::variar(l.cor, &mut d, 0.06));
    let arv = Arvore::nova(&corpo);
    let mut m = corpo.com(r.casear(&arv, k.sqrt(), semente).cor(linha));
    let furado = match l.c {
        'a' => Some((vec2(0.42, -0.62), 0.30, cor::hex(0x5B7F96))),
        'm' => Some((vec2(-0.68, -1.10), 0.40, cor::FELTRO_MOSTARDA)),
        _ => None,
    };
    if let Some((p, lado, c)) = furado {
        m.somar(remendo(&arv, p, lado, c, linha, semente));
    }
    let (torce, enrola) = (d.mm(0.05), d.mm(0.03));
    m.deformar(|p| p + Vec3::Z * (torce * p.x + enrola * p.y) * p.y)
}

/// Vírgula de feltro na ponta de uma linha, para descer até o pé das outras letras.
fn virgula(l: &Letra, linha: Vec3) -> Malha {
    const DESCE: f32 = 0.95;
    let r = Recorte::novo(l.c, l.alt).levar(l.tomba, vec2(0.10, -DESCE));
    let corpo = r.almofada(0.12, &[], 5).cor(l.cor);
    let pontos = r.casear(&Arvore::nova(&corpo), 0.86, 5).cor(linha);
    // Aberta em V, fina e escura: dois fios juntos e vermelhos faziam a vírgula parecer um "!" de longe.
    let laco = fio(&[vec3(0.26, -DESCE - 0.10, 0.0), vec3(0.14, -DESCE * 0.55, 0.02), vec3(0.02, -0.10, 0.05), vec3(0.0, 0.06, 0.0), vec3(-0.02, -0.10, -0.05), vec3(-0.05, -DESCE * 0.55, -0.02), vec3(-0.07, -DESCE - 0.06, 0.0)], 0.013, 20, cor::COURO_ESCURO);
    juntar([corpo, pontos, laco])
}

/// Botão de quatro furos: a beirada clara é o "o" e o prato fundo é o buraco da letra.
fn botao(c: Vec3, linha: Vec3) -> Malha {
    let r = BOTAO;
    let y = -0.29 - r;
    let aro = [(0.55, -0.10), (0.86, -0.10), (1.0, -0.02), (0.99, 0.06), (0.90, 0.14), (0.74, 0.16), (0.62, 0.10), (0.55, -0.02)].map(|(x, z)| vec2(x, z) * r);
    let mut perfil = arredondar(&aro, 0.035, 1, true);
    perfil.push(perfil[0]);
    let furo = |k: usize| Vec2::from_angle(TAU * (k as f32 + 0.5) / 4.0) * r * 0.25;
    let furos: Vec<Vec<Vec2>> = (0..4).map(|k| contorno(12, |_| r * 0.115).iter().map(|p| *p + furo(k)).collect()).collect();
    let prato = chapa(&contorno(28, |_| r * 0.60), &furos, r * 0.11, 0.0115).mover(0.0, 0.0, -0.045 * r);
    let disco = torno(&perfil, 36, 60.0).girar_x(90.0).cor(c).com(prato.cor(c * 0.55)).mat(Mat::Louca).mover(0.0, y, 0.0);
    // A linha sai de um furo, sobe pela frente, dá a volta na corda, desce por trás e volta ao furo.
    let alca = |k: usize| {
        let f = furo(k);
        let em = |t: f32, y: f32, z: f32| vec3(f.x * t, y, z);
        fio(&[em(1.0, y + f.y, -0.05), em(1.05, y + f.y + 0.06, 0.05), em(0.80, y + r * 0.80, 0.14), em(0.35, -0.22, 0.06), em(0.15, 0.0, 0.065), em(0.1, 0.065, 0.0), em(0.15, 0.0, -0.065), em(0.35, -0.22, -0.05), em(0.80, y + r * 0.80, -0.10), em(1.05, y + f.y + 0.06, -0.11), em(1.0, y + f.y, -0.03)], 0.022, 22, linha)
    };
    juntar([disco, alca(0), alca(1)])
}

/// Fósforo de cabeça para baixo: o pau é o traço da exclamação e a cabeça é o ponto.
fn fosforo(c: Vec3, linha: Vec3) -> Malha {
    let (topo, pe) = (-0.30, -1.44);
    // O pedaço queimado separa o traço do ponto quando se olha de longe.
    let meio_lado = [(0.19, topo), (0.18, pe + 0.14), (0.135, pe - 0.02), (0.13, pe - 0.26)];
    let borda: Vec<Vec2> = meio_lado.iter().map(|&(x, y)| vec2(-x, y)).chain(meio_lado.iter().rev().map(|&(x, y)| vec2(x, y))).collect();
    let pau = chapa(&arredondar(&borda, 0.03, 1, true), &[], 0.30, 0.03).refinar(0.2).cada(|v| if v.n.y.abs() < 0.8 { v.uv = vec2(v.p.y, v.p.x + v.p.z) }).pintar(Mat::Madeira, cor::hex(0xE8C894));
    let pau = pau.tingir(|v| Vec3::ONE.lerp(vec3(0.10, 0.075, 0.07), degrau(pe + 0.26, pe + 0.04, v.p.y + 0.06 * ruido3(v.p * 9.0, 2)))).tremer(0.02, 2.2, 7);
    let cabeca = elipsoide(0.25, 0.30, 0.24, 6).tremer(0.03, 3.0, 4).mover(0.0, pe - 0.40, 0.0).pintar(Mat::Barro, c).tingir(|v| Vec3::splat(0.80 + 0.4 * ruido3(v.p * 13.0, 3)));
    let volta = |y: f32| {
        let mut p: Vec<Vec3> = arredondar(&[vec2(-0.215, 0.17), vec2(0.215, 0.17), vec2(0.215, -0.17), vec2(-0.215, -0.17)], 0.06, 1, true).iter().map(|p| vec3(p.x, y + p.x * 0.06, p.y)).collect();
        p.push(p[0]);
        tubo(&p, |_| 0.022, 5, Ponta::Aberta).pintar(Mat::Corda, linha)
    };
    let alca = fio(&[vec3(0.02, topo - 0.22, 0.17), vec3(0.02, topo + 0.01, 0.14), vec3(0.0, -0.15, 0.055), vec3(0.0, 0.0, 0.07), vec3(0.0, 0.07, 0.0), vec3(0.0, 0.0, -0.07), vec3(0.0, -0.15, -0.055), vec3(-0.02, topo + 0.01, -0.14), vec3(-0.02, topo - 0.22, -0.17)], 0.022, 20, linha);
    juntar([pau, cabeca, volta(topo - 0.13), volta(topo - 0.175), volta(topo - 0.22), alca])
}

/// Gorro de gnomo com a boca em volta da origem, de `r` u de raio, e a ponta caída para -X.
fn gorro(r: f32, c: Vec3) -> Malha {
    let eixo = [vec3(0.0, 0.0, 0.0), vec3(0.02, 0.70, 0.0), vec3(-0.10, 1.35, 0.0), vec3(-0.55, 1.75, 0.05), vec3(-1.05, 1.50, 0.12)].map(|p| p * r);
    let cone = tubo(&curva(&eixo, 16), |t| r * mistura(1.0, 0.16, t.powf(1.25)) * (1.0 + 0.05 * (t * 19.0).sin()), 14, Ponta::Plana).cor(c);
    let barra = rosca(r * 1.02, r * 0.17, 20, 7).escalar(1.0, 1.7, 1.0).mover(0.0, r * 0.12, 0.0).cor(c * 1.12);
    let pontos = (0..12).map(|k| {
        let em = |a: f32, s: f32| Quat::from_rotation_y(TAU * (k as f32 + a) / 12.0) * vec3(r * s, r * 0.14, 0.0);
        tubo(&[em(0.0, 1.14), em(0.12, 1.24), em(0.44, 1.24), em(0.56, 1.14)], |_| 0.018, 5, Ponta::Aberta)
    });
    let pompom = esfera(r * 0.30, 4).tremer(r * 0.06, 3.0 / r, 3).mover_v(eixo[4]).pintar(Mat::Trico, cor::FELTRO_MOSTARDA);
    juntar([cone.com(barra).mat(Mat::Feltro).triplanar(), juntar(pontos).pintar(Mat::Corda, cor::LINHA), pompom.triplanar()])
}

pub fn letreiro() -> Modelo {
    let (creme, mostarda, vermelho) = (cor::LINHA, cor::FELTRO_MOSTARDA, cor::FELTRO_VERMELHO.lerp(cor::FELTRO_LARANJA, 0.3) * 1.15);
    let l = |c, alt, cor, presas, tomba| Letra { c, alt, cor, presas, tomba };
    let cima = [l('B', 1.55, creme, &[0.0, 0.34], 1.0), l('o', 1.75, mostarda, &[0.02], -4.0), l('r', 1.75, creme, &[-0.22, 0.22], 2.0), l('a', 1.75, mostarda, &[-0.05], 3.0), l(',', 2.0, creme, &[0.0], -14.0)];
    let baixo = [l('G', 1.95, vermelho, &[-0.3, 0.3], 1.0), l('n', 2.1, vermelho, &[-0.36, 0.28], -1.0), l('●', 2.1, mostarda, &[0.0], 0.0), l('m', 2.1, vermelho, &[-0.62, 0.55], 0.0), l('o', 2.1, vermelho, &[0.02], -3.0), l('!', 2.0, vermelho, &[0.0], 0.0)];

    // As cordas saem do terceiro e do quinto ponto de cada vara.
    let esq = [vec3(-4.35, 0.05, 0.0), vec3(-4.53, 1.15, 0.06), vec3(-4.40, 2.55, 0.0), vec3(-4.49, 3.6, -0.03), vec3(-4.36, 4.50, 0.0), vec3(-4.41, 4.74, 0.0)];
    let dir = [vec3(4.47, 0.05, 0.0), vec3(4.36, 1.05, 0.05), vec3(4.49, 2.50, 0.0), vec3(4.34, 3.5, -0.04), vec3(4.44, 4.45, 0.0), vec3(4.39, 4.69, 0.0)];
    let (vc, pc) = enfileirar(&cima, esq[4], dir[4], 0.05);
    let (vb, pb) = enfileirar(&baixo, esq[2], dir[2], 0.02);
    let sobra = |x: f32, g: f32, s: u64| pregador(s).girar_z(g).mover_v(vc.em(x));
    let fixo = juntar([vara(&esq, &[esq[4], esq[2]], -1.0, 3), vara(&dir, &[dir[4], dir[2]], 1.0, 8), vc.malha(), vb.malha(), sobra(-3.5, 9.0, 1), sobra(3.6, -6.0, 2)]);

    let mut m = Modelo::novo("letreiro", fixo);
    let mut nomes = NOMES.into_iter();
    for (letras, varal, pos, linha) in [(&cima[..], &vc, pc, cor::FELTRO_VERMELHO), (&baixo[..], &vb, pb, cor::LINHA)] {
        for (l, x) in letras.iter().zip(pos) {
            let pivo = varal.em(x);
            let presas: Vec<Vec2> = l.presas.iter().map(|g| (varal.em(x + g) - pivo).truncate()).collect();
            let inclina = (varal.em(x + 0.2).y - varal.em(x - 0.2).y).atan2(0.4).to_degrees();
            let s = l.c as u64 + (x * 10.0 + 100.0) as u64;
            let mut peca = match l.c {
                '●' => botao(l.cor, cor::FELTRO_VERMELHO),
                '!' => fosforo(l.cor, linha),
                ',' => virgula(l, linha),
                _ => feltro(l, &presas, inclina, linha, s),
            };
            if l.c == 'B' {
                peca.somar(gorro(0.28, vermelho).girar_z(22.0).mover(-0.46, -0.10, 0.0));
            }
            peca.somar(juntar(presas.iter().zip(s..).map(|(g, s)| pregador(s).mover_v(g.extend(0.0)))));
            // shortcut: um pivô por letra; os pregadores do G ficam 0,06 u fora dele e largam a corda perto
            // dos 60 graus. Se um dia balançar tanto, cada pregador vira uma parte.
            m = m.parte(nomes.next().expect("um nome por letra"), peca, pivo, Vec3::X);
        }
    }
    m.ocupa(-4.35, 0.0, 0.45).ocupa(4.47, 0.0, 0.45).acabar(0.4, 0.8)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn letras_em_ordem_e_nada_solto() {
        let m = letreiro();
        assert!(m.triangulos() <= 60_000, "{} triângulos", m.triangulos());
        assert_eq!(m.partes.iter().map(|p| p.nome).collect::<Vec<_>>(), NOMES);
        assert!(m.partes.iter().all(|p| p.malha.triangulos() > 0 && p.eixo == Vec3::X));
        assert!(m.partes[..5].is_sorted_by_key(|p| p.pivo.x) && m.partes[5..].is_sorted_by_key(|p| p.pivo.x));
        for graus in [0.0, 25.0, -25.0] {
            let problemas = m.montada(graus).inspecionar(0.03).problemas();
            assert!(problemas.is_empty(), "balançando {graus} graus: {problemas:?}");
        }
    }
}
