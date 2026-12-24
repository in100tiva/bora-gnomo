//! Fotografia de modelo para virar ícone, retrato ou miniatura da interface.
use crate::Olhar;
use glam::{Affine3A, Vec2, Vec3, vec3};
use motor::{Camera, Cena, Clima, Corpo, Motor};

/// Lado da foto, de onde a figura sai encolhida, e lado da figura.
const FOTO: usize = 1024;
const LADO: usize = 256;
/// Respiro transparente em volta da figura.
const MARGEM: usize = 8;
/// Tamanho do modelo na foto, em u: a sombra do sol tem definição para isto, não para um ícone de 1 u.
const GRANDE: f32 = 10.0;
/// Campo da foto em volta da caixa: ponta de gorro e mosca do Chulé passam um pouco dela e saem inteiras.
const FOLGA: f32 = 1.15;

pub fn figura(mt: &mut Motor, corpos: &[Corpo], ossos: &[Affine3A], limites: (Vec3, Vec3), olhar: Olhar) -> Vec<u8> {
    let (meio, meia) = ((limites.0 + limites.1) * 0.5, (limites.1 - limites.0) * 0.5);
    let aumento = GRANDE * 0.5 / meia.max_element().max(1e-3);
    let (g, i) = (olhar.giro.to_radians(), olhar.inclina.to_radians());
    let frente = vec3(g.sin() * i.cos(), i.sin(), g.cos() * i.cos());
    let direita = Vec3::Y.cross(frente).normalize_or(Vec3::X);
    let cima = frente.cross(direita);
    let abre = (olhar.fov.to_radians() * 0.5).tan();

    // Os cantos da caixa vistos da câmera: a distância é a menor em que todos cabem na foto.
    let cantos: [Vec3; 8] = std::array::from_fn(|k| {
        let lado = |b: usize| if k & b == 0 { -1.0 } else { 1.0 };
        let p = meia * vec3(lado(1), lado(2), lado(4)) * aumento;
        vec3(p.dot(direita), p.dot(cima), p.dot(frente))
    });
    let (a, b) = cantos.iter().fold((Vec2::MAX, Vec2::MIN), |(a, b), p| (a.min(p.truncate()), b.max(p.truncate())));
    let centro = (a + b) * 0.5;
    let longe = cantos.iter().map(|p| p.z + (p.truncate() - centro).abs().max_element() * FOLGA / abre).fold(1.0, f32::max);
    let alvo = direita * centro.x + cima * centro.y;

    // Luz de janela, de cima e da esquerda de quem olha, com bastante claridade em volta.
    let clima = Clima {
        sol: (cima * 0.74 - direita * 0.52 + frente * 0.62).normalize(),
        sol_cor: vec3(3.1, 2.75, 2.25),
        ceu: Vec3::splat(0.78),
        chao: vec3(0.52, 0.47, 0.40),
        maciez: 2.0,
        contraste: 1.12,
        saturacao: 1.18,
        sombra_forca: 0.0,
        ..Clima::da_hora(11.0)
    };
    let mut cena = Cena::nova(Camera { olho: alvo + frente * longe, alvo, fov: olhar.fov, foco: None, desfoque: 0.0 }, clima);
    let aproxima = Affine3A::from_scale(Vec3::splat(aumento)) * Affine3A::from_translation(-meio);
    cena.corpos = corpos.iter().map(|c| Corpo { m: aproxima * c.m, ant: aproxima * c.m, ..*c }).collect();
    cena.ossos = ossos.to_vec();
    let foto = mt.retrato(&cena, FOTO as u32);

    // A caixa só corta a base, onde o busto acaba: serrar os lados ou o alto deixa a figura com beira reta.
    let base = cantos.iter().map(|p| (0.5 - 0.5 * (p.y - centro.y) / ((longe - p.z) * abre)) * FOTO as f32).fold(0.0, f32::max);
    encolher(&foto, FOTO, (base.round() as usize).min(FOTO))
}

/// Recorta o que há de opaco acima da linha `base` e encolhe por média para o meio de uma figura de
/// 256 × 256, sem passar da margem. O que a base serrou fica assentado embaixo.
fn encolher(foto: &[u8], lado: usize, base: usize) -> Vec<u8> {
    let mut saida = vec![0; LADO * LADO * 4];
    let (mut a, mut b) = ([usize::MAX; 2], [0; 2]);
    for y in 0..base {
        for x in 0..lado {
            if foto[(y * lado + x) * 4 + 3] > 0 {
                a = [a[0].min(x), a[1].min(y)];
                b = [b[0].max(x + 1), b[1].max(y + 1)];
            }
        }
    }
    if a[0] >= b[0] {
        return saida;
    }
    // Pontos da foto por ponto da figura, e quais entram em cada linha ou coluna com que peso.
    let passo = (b[0] - a[0]).max(b[1] - a[1]) as f32 / (LADO - 2 * MARGEM) as f32;
    let pesos = |eixo: usize| -> Vec<Vec<(usize, f32)>> {
        let meio = if eixo == 1 && b[1] == base { base as f32 - (LADO / 2 - MARGEM) as f32 * passo } else { (a[eixo] + b[eixo]) as f32 * 0.5 };
        (0..LADO)
            .map(|k| {
                let ini = meio + (k as f32 - LADO as f32 * 0.5) * passo;
                let fim = ini + passo;
                (ini.max(a[eixo] as f32) as usize..(fim.ceil().max(0.0) as usize).min(b[eixo])).map(|s| (s, (fim.min(s as f32 + 1.0) - ini.max(s as f32)).max(0.0) / passo)).collect()
            })
            .collect()
    };
    let (px, py) = (pesos(0), pesos(1));
    let deitada: Vec<Vec<[f32; 4]>> = (a[1]..b[1])
        .map(|y| {
            let linha = &foto[y * lado * 4..(y + 1) * lado * 4];
            px.iter().map(|p| p.iter().fold([0.0; 4], |s, (x, f)| std::array::from_fn(|c| s[c] + linha[x * 4 + c] as f32 * f))).collect()
        })
        .collect();
    for (j, p) in py.iter().enumerate() {
        for i in 0..LADO {
            let s: [f32; 4] = p.iter().fold([0.0; 4], |s, (y, f)| std::array::from_fn(|c| s[c] + deitada[y - a[1]][i][c] * f));
            saida[(j * LADO + i) * 4..][..4].copy_from_slice(&s.map(|v| (v + 0.5) as u8));
        }
    }
    saida
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn encolhe_so_o_que_esta_acima_da_base_e_respeita_a_margem() {
        // Um retângulo de 400 × 200 e uma sujeira debaixo da base.
        let mut foto = vec![0u8; 512 * 512 * 4];
        let mut pinta = |x0: usize, y0: usize, w: usize, h: usize, c: [u8; 4]| (0..w * h).for_each(|k| foto[((y0 + k / w) * 512 + x0 + k % w) * 4..][..4].copy_from_slice(&c));
        pinta(50, 100, 400, 200, [200, 100, 50, 255]);
        pinta(0, 480, 512, 20, [255; 4]);
        let ponto = |f: &[u8], x: usize, y: usize| -> [u8; 4] { f[(y * LADO + x) * 4..][..4].try_into().unwrap() };
        let f = encolher(&foto, 512, 400);
        assert_eq!(ponto(&f, 128, 128), [200, 100, 50, 255]);
        // Encosta na margem dos lados, fica no meio na altura, e nada passa dali.
        assert_eq!([(MARGEM + 1, 128), (MARGEM - 1, 128), (128, 60), (128, 250)].map(|(x, y)| ponto(&f, x, y)[3]), [255, 0, 0, 0]);
        assert!((0..LADO * LADO).all(|k| (0..3).all(|c| f[k * 4 + c] <= f[k * 4 + 3])), "cor não está multiplicada pela opacidade");
        // Serrada pela base, a figura assenta embaixo em vez de flutuar no meio.
        let f = encolher(&foto, 512, 250);
        assert_eq!([(128, LADO - MARGEM - 2), (128, LADO - MARGEM + 1), (128, 128)].map(|(x, y)| ponto(&f, x, y)[3]), [255, 0, 0]);
        // Foto vazia não quebra.
        assert!(encolher(&vec![0; 64 * 64 * 4], 64, 64).iter().all(|v| *v == 0));
    }
}
