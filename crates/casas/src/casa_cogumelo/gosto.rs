//! O que muda de uma casa-cogumelo para a outra: chapéu, botões, remendo, cores e chaminé.
//! Planta, portas, luzes e pontos são os mesmos: o jogo troca uma pela outra sem mexer em mais nada.
use super::Aba;
use crate::comum::*;
use forja::prelude::*;

pub struct Gosto {
    pub nome: &'static str,
    /// Altura do chapéu, bico no alto (parte da altura, 0 = redondo) e tombo em volta de X e de Z.
    pub alt: f32,
    pub bico: f32,
    pub tombo: (f32, f32),
    pub sorte: f32,
    /// Cor do topo, do meio e da beira, no chapéu e no depósito.
    pub tons: [u32; 3],
    pub tons_anexo: [u32; 3],
    pub botoes: &'static [Botao],
    /// Janela do chapéu, na mesma medida dos botões, e quanto a pálpebra desce sobre o vidro.
    pub olho: (f32, f32),
    pub sono: f32,
    pub palpebra: u32,
    pub remendo: (f32, f32, Remendo),
    pub chamine: fn(&Aba) -> (Malha, Vec3),
    pub porta: u32,
    /// Tamanho bordado no capacho, num risco só (x para a direita, y para baixo).
    pub letra: &'static [(f32, f32)],
    pub filhotes: [u32; 2],
    /// Manchas de musgo: ângulo, descida, raio e em qual chapéu (0 = casa, 1 = depósito).
    pub musgo: [(f32, f32, f32, usize); 4],
}

impl Gosto {
    pub fn chapeu(&self) -> Aba {
        let giro = Quat::from_rotation_x(self.tombo.0) * Quat::from_rotation_z(self.tombo.1);
        Aba { centro: vec3(0.02, 2.36, 0.0), giro, r: 1.80, alt: self.alt, bico: self.bico, sorte: self.sorte, botoes: self.botoes }
    }
}

/// Botão costurado no chapéu: ângulo (0 = +X, 90 = frente), descida (0 = topo, 1 = beira) e raio.
pub struct Botao {
    pub g: f32,
    pub v: f32,
    pub r: f32,
    pub cor: u32,
    pub linha: u32,
}
const fn botao_em(g: f32, v: f32, r: f32, cor: u32, linha: u32) -> Botao {
    Botao { g, v, r, cor, linha }
}

const OSSO: u32 = 0xE3D6B8;
const PETROLEO: u32 = 0x3F6E74;
const VINHO: u32 = 0x8A3A2E;
const PAU: u32 = 0x6B4630;
const MOSTARDA: u32 = 0xC99A3E;
const CRUA: u32 = 0xEADFC4;

/// Vermelha, com botões de osso e um dedal fumegando.
pub const TERRACOTA: Gosto = Gosto {
    nome: "casa_cogumelo",
    alt: 1.74,
    bico: 0.0,
    tombo: (-0.10, 0.045),
    sorte: 1.0,
    tons: [0x86402E, 0xA0523A, 0xBD8258],
    tons_anexo: [0x8A5A32, 0xB07F48, 0xCDA873],
    botoes: &[
        botao_em(75.0, 0.40, 0.36, OSSO, 0xB5342B),
        botao_em(172.0, 0.52, 0.29, PAU, CRUA),
        botao_em(38.0, 0.68, 0.25, 0xD8C7A0, 0x6B432A),
        botao_em(232.0, 0.42, 0.33, 0xDDD0B4, 0x3C628C),
        botao_em(297.0, 0.50, 0.28, OSSO, 0xB5342B),
        botao_em(345.0, 0.30, 0.22, PETROLEO, CRUA),
        botao_em(82.0, 0.78, 0.20, MOSTARDA, 0x6B432A),
        botao_em(152.0, 0.80, 0.19, OSSO, 0x3E6B45),
        botao_em(203.0, 0.80, 0.23, 0xD8C7A0, 0xB5342B),
        botao_em(262.0, 0.78, 0.21, 0x7A4E31, CRUA),
        botao_em(330.0, 0.80, 0.24, 0xE0D2B0, 0x3C628C),
    ],
    olho: (122.0, 0.56),
    sono: 0.16,
    palpebra: 0x954A35,
    remendo: (12.0, 0.60, Remendo { larg: 0.66, alt: 0.56, mat: Mat::Feltro, cor: cor::FELTRO_MOSTARDA, linha: cor::LINHA, semente: 21 }),
    chamine: chamine_de_dedal,
    porta: 0x507489,
    letra: &[(0.115, -0.115), (0.0, -0.17), (-0.125, -0.10), (-0.155, 0.02), (-0.10, 0.135), (0.02, 0.17), (0.125, 0.12), (0.13, 0.03), (0.02, 0.025)],
    filhotes: [0x9A4E38, 0xA9654A],
    musgo: [(217.0, 0.66, 0.24, 0), (283.0, 0.68, 0.19, 0), (294.0, 0.50, 0.17, 1), (322.0, 0.66, 0.11, 1)],
};

/// Baixa e cor de mel, com botões grandes de cor, remendo de calça e canudo de dobrar.
pub const MEL: Gosto = Gosto {
    nome: "casa_cogumelo_b",
    alt: 1.46,
    bico: 0.0,
    tombo: (0.05, -0.06),
    sorte: 2.6,
    tons: [0x87602A, 0xB58540, 0xD5B983],
    tons_anexo: [0x7A3A2A, 0x96493A, 0xBB8062],
    botoes: &[
        botao_em(118.0, 0.38, 0.36, PETROLEO, CRUA),
        botao_em(10.0, 0.48, 0.31, OSSO, 0xB5342B),
        botao_em(303.0, 0.50, 0.35, VINHO, CRUA),
        botao_em(180.0, 0.46, 0.28, OSSO, 0x3C628C),
        botao_em(88.0, 0.79, 0.21, PAU, CRUA),
        botao_em(150.0, 0.73, 0.26, VINHO, CRUA),
        botao_em(207.0, 0.80, 0.21, PETROLEO, CRUA),
        botao_em(268.0, 0.76, 0.27, OSSO, 0x3F6E74),
        botao_em(334.0, 0.75, 0.25, PETROLEO, CRUA),
    ],
    olho: (60.0, 0.57),
    sono: 0.52,
    palpebra: 0xA2763A,
    remendo: (226.0, 0.58, Remendo { larg: 0.74, alt: 0.62, mat: Mat::Jeans, cor: cor::JEANS, linha: cor::FELTRO_LARANJA, semente: 8 }),
    chamine: chamine_de_canudo,
    porta: 0x9A4A38,
    letra: &[(-0.155, 0.165), (-0.135, -0.165), (-0.105, -0.15), (0.0, 0.07), (0.105, -0.15), (0.135, -0.165), (0.155, 0.165)],
    filhotes: [0xB58540, 0xC79A58],
    musgo: [(192.0, 0.64, 0.17, 0), (356.0, 0.72, 0.18, 0), (250.0, 0.62, 0.17, 1), (330.0, 0.40, 0.12, 1)],
};

/// Bicuda e cor de ameixa, salpicada de botõezinhos de camisa, com um funil de latão emborcado.
pub const AMEIXA: Gosto = Gosto {
    nome: "casa_cogumelo_c",
    alt: 1.58,
    bico: 0.27,
    tombo: (-0.05, 0.08),
    sorte: 5.2,
    tons: [0x46323A, 0x664653, 0xA88C80],
    tons_anexo: [0x87602A, 0xB58540, 0xD5B983],
    botoes: &[
        botao_em(150.0, 0.36, 0.24, MOSTARDA, 0x6B432A),
        botao_em(30.0, 0.44, 0.19, OSSO, 0x3C628C),
        botao_em(62.0, 0.34, 0.15, CRUA, 0xB5342B),
        botao_em(355.0, 0.62, 0.23, MOSTARDA, 0x6B432A),
        botao_em(322.0, 0.42, 0.17, OSSO, 0xB5342B),
        botao_em(306.0, 0.66, 0.15, CRUA, 0x3C628C),
        botao_em(262.0, 0.56, 0.25, MOSTARDA, 0x6B432A),
        botao_em(236.0, 0.34, 0.18, OSSO, 0xB5342B),
        botao_em(240.0, 0.80, 0.16, OSSO, 0x3E6B45),
        botao_em(286.0, 0.82, 0.18, OSSO, 0xB5342B),
        botao_em(335.0, 0.84, 0.15, CRUA, 0x3E6B45),
        botao_em(134.0, 0.66, 0.17, OSSO, 0xB5342B),
        botao_em(160.0, 0.82, 0.15, CRUA, 0x3C628C),
        botao_em(58.0, 0.80, 0.18, OSSO, 0x3E6B45),
        botao_em(20.0, 0.82, 0.14, CRUA, 0xB5342B),
    ],
    olho: (95.0, 0.58),
    sono: 0.0,
    palpebra: 0x583C47,
    remendo: (198.0, 0.56, Remendo { larg: 0.60, alt: 0.66, mat: Mat::Feltro, cor: cor::hex(0x6F8A58), linha: cor::LINHA, semente: 33 }),
    chamine: chamine_de_funil,
    porta: 0xB88C40,
    letra: &[(-0.095, 0.17), (-0.10, 0.0), (-0.10, -0.155), (0.03, -0.17), (0.12, -0.085), (0.03, 0.0), (-0.085, 0.01)],
    filhotes: [0x664653, 0xB58540],
    musgo: [(218.0, 0.74, 0.15, 0), (312.0, 0.80, 0.18, 0), (300.0, 0.62, 0.18, 1), (215.0, 0.66, 0.12, 1)],
};

// ---------- chaminés ----------
// Cada uma devolve também a boca, sempre no mesmo canto: é dali que o jogo solta a fumaça.

/// Dedal de boca para cima, torto num colarinho de barro.
fn chamine_de_dedal(c: &Aba) -> (Malha, Vec3) {
    let (p, _) = c.em(285.0, 0.16);
    let q = Quat::from_rotation_z(-0.24) * Quat::from_rotation_x(-0.10);
    let dedal = dedal(0.29, 0.62, cor::hex(0xF0EADC)).girar_x(180.0).mover(0.0, 0.62, 0.0);
    let gola = rosca(0.24, 0.10, 14, 6).deformar(|p| p + ruido_vec(p * 5.0, 4) * 0.05).mover(0.0, 0.04, 0.0).pintar(Mat::Barro, cor::hex(0x8E5B3E));
    (juntar([dedal, gola, fuligem(0.24).mover(0.0, 0.52, 0.0)]).girar(q).mover_v(p), p + q * (Vec3::Y * 0.66))
}

fn fuligem(r: f32) -> Malha {
    disco(r, 14).pintar(Mat::Barro, cor::hex(0x33302E))
}

/// Canudo de papel fincado numa rolha: sobe listrado, faz a sanfona e vira a boca para o lado.
fn chamine_de_canudo(c: &Aba) -> (Malha, Vec3) {
    const LADOS: usize = 12;
    let (r, alto, boca, vira) = (0.15, 0.50, 0.21, 0.95);
    let branco = cor::hex(0xEFE6D2);
    // Quatro fitas que andam um lado a cada anel: a listra segue a diagonal dos quadros e não serrilha.
    let listrado = |h: f32, aneis: usize| {
        juntar((0..4).map(|k| {
            superficie(aneis, 3, |u, v| {
                let a = TAU * (u * aneis as f32 + (v + k as f32) * 3.0) / LADOS as f32;
                vec3(a.cos() * r, u * h, a.sin() * r)
            })
            .pintar(Mat::Papel, if k % 2 == 0 { cor::FELTRO_VERMELHO } else { branco })
        }))
    };
    let arco = |g: f32| vec3(1.0 - g.cos(), g.sin(), 0.0) * 0.34;
    let sanfona = superficie(10, LADOS, |u, v| {
        let (g, a) = (u * vira, v * TAU);
        let gomo = if (u * 10.0).round() % 2.0 == 1.0 { 1.24 } else { 1.0 };
        arco(g) + (vec3(g.cos(), -g.sin(), 0.0) * a.cos() + Vec3::Z * a.sin()) * r * gomo
    })
    .normais(40.0)
    .pintar(Mat::Papel, branco);
    let beira = rosca(r, 0.017, LADOS, 4).pintar(Mat::Papel, branco).com(fuligem(r)).mover(0.0, boca, 0.0);
    let ponta = listrado(boca, 3).com(beira).girar_z(-vira.to_degrees()).mover_v(arco(vira));
    let rolha = cilindro(0.25, 0.34, 0.03, 14).refinar(0.25).triplanar().pintar(Mat::Pedra, cor::hex(0xC79C66)).tremer(0.014, 7.0, 5).mover(0.0, -0.14, 0.0);
    let (p, _) = c.em(252.0, 0.28);
    let saida = arco(vira) + vec3(vira.sin(), vira.cos(), 0.0) * (boca + 0.04);
    (juntar([listrado(alto, 7), sanfona.com(ponta).mover(0.0, alto, 0.0), rolha]).mover_v(p), p + Vec3::Y * alto + saida)
}

/// Funil de latão emborcado, preso num colarinho de barro.
fn chamine_de_funil(c: &Aba) -> (Malha, Vec3) {
    let perfil = [(0.355, 0.0), (0.395, 0.012), (0.40, 0.045), (0.365, 0.065), (0.125, 0.43), (0.105, 0.50), (0.088, 0.88), (0.07, 0.88), (0.066, 0.80)].map(|(x, y)| vec2(x, y));
    let corpo = torno(&perfil, 20, 38.0).pintar(Mat::Metal, cor::LATAO).tingir(|v| Vec3::splat(1.0 - 0.55 * degrau(0.62, 0.88, v.p.y)));
    let alca = rosca(0.055, 0.014, 10, 4).girar_x(90.0).mover(0.0, -0.02, 0.44).pintar(Mat::Metal, cor::LATAO);
    let gola = rosca(0.30, 0.10, 14, 6).deformar(|p| p + ruido_vec(p * 5.0, 9) * 0.05).mover(0.0, -0.05, 0.0).pintar(Mat::Barro, cor::hex(0x7A5648));
    let (p, n) = c.em(284.0, 0.27);
    let q = Quat::from_rotation_arc(Vec3::Y, (Vec3::Y + n * 0.16).normalize());
    let p = p + q * (Vec3::Y * 0.06);
    (juntar([corpo, alca, gola, fuligem(0.07).mover(0.0, 0.82, 0.0)]).girar(q).mover_v(p), p + q * (Vec3::Y * 0.90))
}
