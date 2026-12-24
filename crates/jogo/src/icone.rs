//! Ícone do programa: um morador saindo de um remendo de feltro costurado. Sai do próprio jogo, com
//! `bora-gnomo --foto x.png --icone crates/jogo/icone.ico --gnomo 104`. Grava também o `icone.png` do Linux.
use glam::{Vec2, Vec3, Vec4, vec2, vec3};
use std::f32::consts::TAU;
use std::path::Path;

/// Tamanhos que o Windows pede, da janela à lista de programas.
const TAMANHOS: [usize; 7] = [256, 128, 64, 48, 32, 24, 16];

/// `retrato`: quadrado de `l` pontos, com a cor já multiplicada pela opacidade.
pub fn gravar(arq: &str, retrato: &[u8], l: usize) -> std::io::Result<()> {
    let ponto = |k: usize| -> Vec4 {
        let p = vec2((k % l) as f32 + 0.5, (k / l) as f32 + 0.5) / l as f32;
        let quem = Vec4::from_slice(&[0, 1, 2, 3].map(|c| retrato[k * 4 + c] as f32 / 255.0));
        let (fundo, dentro) = remendo(p, l as f32);
        // Da metade para baixo o corpo termina na borda do remendo; o gorro pode sair dele.
        let quem = quem * if p.y > MEIO.y { dentro } else { 1.0 };
        quem + fundo * (1.0 - quem.w)
    };
    let cheio: Vec<Vec4> = (0..l * l).map(ponto).collect();
    // A cor do ponto no tamanho pedido, sem a opacidade multiplicada.
    let pronto = |x: usize, y: usize, t: usize| {
        let c = media(&cheio, l, x, y, t);
        let cor = (c.truncate() / c.w.max(1e-4)).min(Vec3::ONE) * 255.0;
        [cor.x as u8, cor.y as u8, cor.z as u8, (c.w * 255.0) as u8]
    };
    let png: Vec<u8> = (0..256 * 256).flat_map(|k| pronto(k % 256, k / 256, 256)).collect();
    motor::salvar_png(&Path::new(arq).with_extension("png"), 256, 256, &png)?;

    let mut lista = vec![0, 0, 1, 0, TAMANHOS.len() as u8, 0];
    let mut corpo: Vec<u8> = vec![];
    for t in TAMANHOS {
        let ini = corpo.len();
        // Cabeçalho de mapa de bits; a altura vai em dobro por causa da máscara, que fica vazia.
        for v in [40, t as u32, 2 * t as u32, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] {
            corpo.extend(v.to_le_bytes());
        }
        for y in (0..t).rev() {
            for x in 0..t {
                let [r, g, b, a] = pronto(x, y, t);
                corpo.extend([b, g, r, a]);
            }
        }
        corpo.extend(vec![0; t * t.div_ceil(32) * 4]);
        // No índice, 256 se escreve 0.
        lista.extend([t as u8, t as u8, 0, 0, 1, 0, 32, 0]);
        lista.extend(((corpo.len() - ini) as u32).to_le_bytes());
        lista.extend(((6 + 16 * TAMANHOS.len() + ini) as u32).to_le_bytes());
    }
    lista.extend(corpo);
    std::fs::write(arq, lista)
}

/// Média de 8 por 8 amostras dentro do ponto reduzido.
fn media(px: &[Vec4], l: usize, x: usize, y: usize, t: usize) -> Vec4 {
    let em = |a: usize, k: usize| ((a as f32 + (k as f32 + 0.5) / 8.0) * l as f32 / t as f32) as usize;
    (0..64).map(|k| px[em(y, k / 8) * l + em(x, k % 8)]).sum::<Vec4>() / 64.0
}

const MEIO: Vec2 = vec2(0.5, 0.545);

/// Rodela de feltro com costura. Devolve a cor e quanto do ponto está dentro dela.
fn remendo(p: Vec2, l: f32) -> (Vec4, f32) {
    let d = p - MEIO;
    let r = d.length();
    let cobre = |x: f32| (x * l + 0.5).clamp(0.0, 1.0);
    let dentro = cobre(0.415 - r);
    let ponto = (d.y.atan2(d.x) / TAU * 20.0).rem_euclid(1.0);
    let costura = cobre(0.011 - (r - 0.365).abs()) * cobre((0.30 - (ponto - 0.5).abs()) * r * TAU / 20.0);
    let feltro = vec3(0.17, 0.43, 0.37) * (1.10 - 0.9 * (p.y - 0.35)) * (1.0 - 0.35 * cobre(r - 0.395));
    (feltro.lerp(vec3(0.96, 0.90, 0.76), costura).extend(1.0) * dentro, dentro)
}