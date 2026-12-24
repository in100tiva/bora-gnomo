//! Cores. Escreva em hexadecimal como no editor de imagem; a conta da luz recebe linear.
use glam::Vec3;

/// `hex(0xC8523B)` devolve a cor em espaço linear.
pub const fn hex(c: u32) -> Vec3 {
    Vec3::new(lin((c >> 16) & 255), lin((c >> 8) & 255), lin(c & 255))
}

// Curva sRGB exata. `powf` não roda em `const`, então x^2.4 = x² · raiz quinta de x² (Newton).
const fn lin(c: u32) -> f32 {
    let x = c as f64 / 255.0;
    if x <= 0.04045 {
        return (x / 12.92) as f32;
    }
    let b = (x + 0.055) / 1.055;
    let (a, mut y, mut k) = (b * b, 1.0, 0);
    while k < 24 {
        y = (4.0 * y + a / (y * y * y * y)) / 5.0;
        k += 1;
    }
    (a * y) as f32
}

pub fn para_srgb(c: Vec3) -> [u8; 3] {
    let f = |x: f32| {
        let x = x.clamp(0.0, 1.0);
        let y = if x <= 0.003_130_8 { x * 12.92 } else { 1.055 * x.powf(1.0 / 2.4) - 0.055 };
        (y * 255.0 + 0.5) as u8
    };
    [f(c.x), f(c.y), f(c.z)]
}

/// Clareia (k > 1) ou escurece (k < 1).
pub fn luz(c: Vec3, k: f32) -> Vec3 {
    c * k
}

/// Tira ou põe saturação: 0 = cinza, 1 = igual, > 1 = mais viva.
pub fn saturar(c: Vec3, k: f32) -> Vec3 {
    let g = Vec3::splat(c.dot(Vec3::new(0.2126, 0.7152, 0.0722)));
    (g + (c - g) * k).max(Vec3::ZERO)
}

/// Variação pequena e natural entre peças iguais: brilho e temperatura.
pub fn variar(c: Vec3, d: &mut crate::ruido::Dado, forca: f32) -> Vec3 {
    let (b, t) = (1.0 + d.mm(forca), d.mm(forca * 0.5));
    (c * b * Vec3::new(1.0 + t, 1.0, 1.0 - t)).max(Vec3::ZERO)
}

// Paleta da vila: terrosa, levemente apagada, com poucos acentos vivos.
pub const PELE: Vec3 = hex(0xD9996F);
pub const PELE_ROSADA: Vec3 = hex(0xD67F63);
pub const PELE_ESCURA: Vec3 = hex(0x9A6242);
pub const BARBA_BRANCA: Vec3 = hex(0xE6DFD0);
pub const BARBA_CINZA: Vec3 = hex(0xA39B8E);
pub const BARBA_RUIVA: Vec3 = hex(0xB65A24);
pub const BARBA_CASTANHA: Vec3 = hex(0x6B432A);
pub const CABELO_PALHA: Vec3 = hex(0xD9A441);
pub const FELTRO_VERMELHO: Vec3 = hex(0xB5342B);
pub const FELTRO_AZUL: Vec3 = hex(0x3C628C);
pub const FELTRO_VERDE: Vec3 = hex(0x3E6B45);
pub const FELTRO_MOSTARDA: Vec3 = hex(0xC98F2B);
pub const FELTRO_AMEIXA: Vec3 = hex(0x6A3F5B);
pub const FELTRO_LARANJA: Vec3 = hex(0xCB6A2E);
pub const COURO: Vec3 = hex(0x8A5230);
pub const COURO_CLARO: Vec3 = hex(0xB37844);
pub const COURO_ESCURO: Vec3 = hex(0x4F3020);
pub const LINHA: Vec3 = hex(0xEADFC4);
pub const LINHO: Vec3 = hex(0xC4AE86);
pub const JEANS: Vec3 = hex(0x46658A);
pub const MADEIRA: Vec3 = hex(0xA9794C);
pub const MADEIRA_CLARA: Vec3 = hex(0xC9A06C);
pub const MADEIRA_ESCURA: Vec3 = hex(0x6B4A30);
pub const MADEIRA_CINZA: Vec3 = hex(0x8C8071);
pub const CASCA: Vec3 = hex(0x5E4A38);
pub const PEDRA: Vec3 = hex(0x8E8A82);
pub const PEDRA_ESCURA: Vec3 = hex(0x5F5D5A);
pub const MUSGO: Vec3 = hex(0x6C8A35);
pub const FOLHA: Vec3 = hex(0x5C8A3C);
pub const FOLHA_ESCURA: Vec3 = hex(0x3C5F33);
pub const FOLHA_SECA: Vec3 = hex(0xA0592F);
pub const TERRA: Vec3 = hex(0x6E5340);
pub const COGUMELO_VERMELHO: Vec3 = hex(0xB03A24);
pub const COGUMELO_LARANJA: Vec3 = hex(0xD0702F);
pub const COGUMELO_CREME: Vec3 = hex(0xD9BE95);
pub const LATAO: Vec3 = hex(0xB58B3E);
pub const FERRO: Vec3 = hex(0x5A5753);
pub const FERRUGEM: Vec3 = hex(0x8F4A28);
pub const LATA: Vec3 = hex(0xA9AAA5);
pub const AZUL_PETROLEO: Vec3 = hex(0x2F6E6B);
pub const AMARELO_LAPIS: Vec3 = hex(0xD79A24);
pub const BORRACHA_ROSA: Vec3 = hex(0xC9706B);
pub const JANELA_ACESA: Vec3 = hex(0xFFD98A);

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn hex_vai_e_volta() {
        for c in [0x000000u32, 0xFFFFFF, 0xC8523B, 0x123456, 0x7F7F7F] {
            let s = para_srgb(hex(c));
            for (k, v) in s.iter().enumerate() {
                let o = ((c >> (16 - 8 * k)) & 255) as i32;
                assert!((*v as i32 - o).abs() <= 1, "{c:06X} canal {k}: {v} x {o}");
            }
        }
    }
}
