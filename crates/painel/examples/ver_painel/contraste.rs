//! Contraste de cada letra contra o pano dela, medido no pano já pintado e não na cor escolhida.
use crate::pecas::*;
use forja::material::Mat;
use motor::Motor;
use tela::*;

/// Claridade relativa de um ponto sRGB, como manda a WCAG.
fn clara(c: [f32; 3]) -> f32 {
    let l = |v: f32| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    0.2126 * l(c[0]) + 0.7152 * l(c[1]) + 0.0722 * l(c[2])
}
fn razao(a: f32, b: f32) -> f32 {
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

pub fn medir(mt: &mut Motor, t: &mut Tela) {
    let kraft = Pano { ladrilho: 420.0, semente: 3.0, ..Pano::novo(cor(0xCDA36B, 1.0), Some(Mat::Papel)) };
    let fita = Pano { ladrilho: 340.0, relevo: 0.35, ..Pano::novo(FITA, Some(Mat::Cera)) };
    let malha = Pano { ladrilho: 46.0, relevo: 0.8, ..Pano::novo(cor(0x43293C, 1.0), Some(Mat::Trico)) };
    let f = |c: u32| feltro(cor(c, 1.0));
    type Caso = (&'static str, Pano, &'static [(&'static str, Cor)]);
    // "linha" é costura: medida, ou a que acende debaixo da mão.
    let casos: [Caso; 19] = [
        ("linho", linho(), &[("tinta", TINTA), ("tinta2", TINTA2), ("brasa", BRASA_NO_CLARO), ("linha", VERMELHA)]),
        ("humor no linho", linho(), &[("linha", MUSGO), ("linha", OCRE), ("linha", BRASA)]),
        ("botão desligado", Pano { cor: misto(LINHO, cor(0x8D8B78, 1.0), 0.26), ..linho() }, &[("tinta2", TINTA2)]),
        ("papel", papel(), &[("tinta", TINTA), ("tinta2", TINTA2), ("brasa", BRASA_NO_CLARO)]),
        ("morador em foco", Pano { cor: FITA, ..papel() }, &[("tinta2", TINTA2)]),
        ("papelão", kraft, &[("tinta", TINTA)]),
        ("fita métrica", fita, &[("tinta", TINTA)]),
        ("feltro pinho", feltro(PINHO), &[("giz", GIZ), ("giz2", GIZ2), ("brasa", BRASA_NO_ESCURO), ("linha", ACESA)]),
        ("capa do livro", feltro(CAPA), &[("linha", ACESA)]),
        ("dica e marca", f(0x1E2B25), &[("giz", GIZ), ("giz2", GIZ2), ("linha", FITA), ("linha", LINHA)]),
        ("bolso livre", f(0x2F6049), &[("giz", GIZ)]),
        ("bolso caro", f(0x2A4338), &[("giz", GIZ), ("brasa", BRASA_NO_ESCURO)]),
        ("bolso completo", f(0x38443E), &[("giz2", GIZ2)]),
        ("bolso trancado", f(0x33443B), &[("giz", GIZ), ("giz2", GIZ2)]),
        ("feltro brasa", feltro(BRASA), &[("giz", GIZ), ("linha", ACESA)]),
        ("feltro musgo", feltro(MUSGO), &[("giz", GIZ)]),
        ("faixa calma", f(0x35506F), &[("giz", GIZ)]),
        ("selo ameixa", f(0x5B4A6B), &[("giz", GIZ)]),
        ("malha do bando", malha, &[("giz", GIZ)]),
    ];
    println!("{:>16}  {:>10}  pano no meio, 5% mais perto da letra", "pano", "letra");
    for (nome, pano, letras) in casos {
        // Janela de verdade: um ponto por pixel, com o pano passando das bordas.
        let (w, h) = (1920, 1080);
        t.comecar(w, h, 1.0, 0.016, Rato::default());
        t.pano(ret(-60.0, -60.0, t.w + 120.0, t.h + 120.0), &Pano { sombra: 0.0, bisel: 0.0, ..pano });
        let a = mt.gpu.alvo("contraste", w, h, wgpu::TextureFormat::Rgba8Unorm);
        let mut e = mt.gpu.dev.create_command_encoder(&Default::default());
        t.pintar(&mt.gpu, &mut e, &a.v);
        mt.gpu.fila.submit([e.finish()]);
        let px = mt.gpu.ler_pixels(&a);
        assert!(px.chunks(4).all(|p| p[3] == 255), "sobrou tela sem pano: a conta sairia errada");
        // Média de 3 × 3: a letra tem traço de uns 2 pontos, o fio solto da trama não conta.
        let p = |x: usize, y: usize| -> f32 {
            let mut s = [0.0f32; 3];
            for k in 0..9 {
                let i = ((y + k / 3) * w as usize + x + k % 3) * 4;
                (0..3).for_each(|c| s[c] += px[i + c] as f32 / 255.0 / 9.0);
            }
            clara(s)
        };
        let mut l: Vec<f32> = (0..(w as usize / 3 - 1) * (h as usize / 3 - 1)).map(|k| p(k % (w as usize / 3 - 1) * 3, k / (w as usize / 3 - 1) * 3)).collect();
        l.sort_by(f32::total_cmp);
        for (qual, c) in letras {
            let tinta = clara([c[0], c[1], c[2]]);
            let meio = l[l.len() / 2];
            // O pedaço do pano mais parecido com a letra é o pior lugar para ela.
            let pior = if tinta < meio { l[l.len() / 20] } else { l[l.len() * 19 / 20] };
            let (a, b) = (razao(tinta, meio), razao(tinta, pior));
            // Costura não é letra: a WCAG pede 3 para desenho e 4,5 para texto.
            let piso = if *qual == "linha" { 3.0 } else { 4.5 };
            println!("{nome:>16}  {qual:>10}  {a:5.2}  {b:5.2} {}", if b < piso { "POUCO" } else { "" });
        }
    }
}
