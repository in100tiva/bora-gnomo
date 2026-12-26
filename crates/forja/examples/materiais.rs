//! Mostruário dos materiais, desenhado na CPU para julgar a olho.
//!
//! `cargo run -p forja --example materiais` escreve as folhas de contato: em cada par, à esquerda a
//! textura chapada em 2 × 2 repetições (emenda e repetição), à direita uma bola de 1 u de diâmetro,
//! do tamanho em que um gnomo aparece na tela. Com nomes (`-- Madeira Pedra`), escreve só esses, um
//! ladrilho por imagem de 1024 × 1024.
use forja::cor::{self, hex};
use forja::material::{Ficha, MATERIAIS, Mat, Textura, gerar};
use forja::ruido::mistura;
use glam::{Vec2, Vec3, Vec4, vec2, vec3};
use rayon::prelude::*;
use std::{f32::consts::PI, time::Instant};

/// Pontos da textura do jogo e lado de cada metade da folha de contato.
const T: usize = 512;
const Q: usize = 300;

/// Cor de peça em que cada material costuma aparecer.
fn cor_tipica(m: Mat) -> Vec3 {
    match m {
        Mat::Barro => hex(0xC4703C),
        Mat::Pele => cor::PELE,
        Mat::Feltro => cor::FELTRO_VERMELHO,
        Mat::Trico => cor::FELTRO_MOSTARDA,
        Mat::Couro => cor::COURO,
        Mat::Jeans => cor::JEANS,
        Mat::Linho => cor::LINHO,
        Mat::Madeira => cor::MADEIRA,
        Mat::MadeiraVelha => cor::MADEIRA_CINZA,
        Mat::MadeiraPintada => cor::AZUL_PETROLEO,
        Mat::Corte => cor::MADEIRA_CLARA,
        Mat::Casca => cor::CASCA,
        Mat::Pedra => cor::PEDRA,
        Mat::Musgo => cor::MUSGO,
        // Os quatro chãos com os tons de base do shader do terreno.
        Mat::Terra => vec3(0.205, 0.128, 0.072),
        Mat::Folhico => vec3(0.190, 0.088, 0.036),
        Mat::Relva => vec3(0.092, 0.106, 0.027),
        Mat::Lodo => vec3(0.120, 0.092, 0.060),
        Mat::Folha => cor::FOLHA,
        Mat::Metal => cor::LATAO,
        Mat::Ferrugem => cor::FERRUGEM,
        Mat::Papel => hex(0xE2D5B6),
        Mat::Corda => cor::LINHO,
        Mat::Palha => hex(0xBE9150),
        Mat::Cogumelo => cor::COGUMELO_VERMELHO,
        Mat::Barba => cor::BARBA_BRANCA,
        Mat::Louca => cor::COGUMELO_CREME,
        Mat::Cera => hex(0xEAD9B0),
    }
}

/// Textura já em números: cor linear com a tinta em `w`, e normal x, normal y, aspereza, fresta.
struct Mapa {
    cor: Vec<Vec4>,
    rel: Vec<Vec4>,
    ficha: Ficha,
    tom: Vec3,
}

impl Mapa {
    fn novo(m: Mat, x: &Textura) -> Self {
        let lin: Vec<f32> = (0..256).map(|k| hex(k).z * 2.0).collect();
        let f = |b: u8| b as f32 / 255.0;
        Mapa {
            cor: x.cor.as_chunks::<4>().0.iter().map(|c| Vec4::new(lin[c[0] as usize], lin[c[1] as usize], lin[c[2] as usize], f(c[3]))).collect(),
            rel: x.rel.as_chunks::<4>().0.iter().map(|c| Vec4::new(f(c[0]) * 2.0 - 1.0, f(c[1]) * 2.0 - 1.0, f(c[2]), if m.de_chao() { 1.0 } else { f(c[3]) })).collect(),
            ficha: m.ficha(),
            tom: cor_tipica(m),
        }
    }
    fn ler(&self, uv: Vec2) -> (Vec4, Vec4) {
        let p = uv * T as f32 - 0.5;
        let (b, f) = (p.floor(), p - p.floor());
        let i = |x: f32| (x as i32).rem_euclid(T as i32) as usize;
        let (x, y) = ([i(b.x), i(b.x + 1.0)], [i(b.y) * T, i(b.y + 1.0) * T]);
        let l = |v: &[Vec4]| v[y[0] + x[0]].lerp(v[y[0] + x[1]], f.x).lerp(v[y[1] + x[0]].lerp(v[y[1] + x[1]], f.x), f.y);
        (l(&self.cor), l(&self.rel))
    }
    /// Luz de fim de tarde: sol quente de lado a 35 graus, céu frio, reflexo do ambiente e penugem.
    /// `n` é a normal lisa; `t` e `b`, para onde U e V crescem. A câmera olha de +Z.
    fn acender(&self, uv: Vec2, n: Vec3, t: Vec3, b: Vec3) -> Vec3 {
        let (c, r) = self.ler(uv);
        self.banho(c, r, (n * (1.0 - r.x * r.x - r.y * r.y).max(0.04).sqrt() + t * r.x + b * r.y).normalize())
    }
    fn banho(&self, c: Vec4, r: Vec4, n: Vec3) -> Vec3 {
        let (rug, fresta, f) = (r.z.clamp(0.05, 1.0), r.w, &self.ficha);
        let cor = c.truncate() * Vec3::ONE.lerp(self.tom, c.w);
        let (sol, l) = (vec3(1.0, 0.80, 0.56) * 1.6, vec3(-0.66, 0.49, 0.574));
        let ceu = |y: f32| vec3(0.20, 0.15, 0.11).lerp(vec3(0.42, 0.49, 0.60), (y * 0.5 + 0.5).clamp(0.0, 1.0));
        let (nl, nv) = (n.dot(l), n.z.max(1e-3));
        let sol_nl = nl.max(0.0);
        let h = (l + Vec3::Z).normalize();
        let f0 = Vec3::splat(0.04).lerp(cor, f.metal);
        let a = rug * rug;
        let d = n.dot(h).max(0.0).powi(2) * (a * a - 1.0) + 1.0;
        let brilho = a * a / (d * d) * 0.5 / mistura(2.0 * sol_nl * nv, sol_nl + nv, a).max(1e-3) * sol_nl;
        // Reflexo do ambiente (aproximação de Karis para a tabela da BRDF).
        let q = Vec4::new(1.0 - rug, 0.0425 - 0.0275 * rug, 1.04 - 0.572 * rug, 0.022 * rug - 0.04);
        let w = (q.x * q.x).min((-9.28 * nv).exp2()) * q.x + q.y;
        let reflexo = (f0 * (q.z - 1.04 * w) + Vec3::splat((q.w + 1.04 * w).max(0.0))) * ceu(2.0 * nv * n.y);
        let difusa = cor * (1.0 - f.metal) * (sol * sol_nl + ceu(n.y) * fresta);
        let pelo = cor.map(f32::sqrt) * f.penugem * (1.0 - nv).powi(3) * (sol * (nl * 0.5 + 0.5) * 0.7 + ceu(n.y) * 0.5);
        let passa = cor * f.translucido * sol * (0.5 - nl * 0.5).max(0.0) * 0.6;
        difusa + sol * f0 * brilho * fresta + reflexo * fresta + pelo + passa
    }
    /// Bola de raio 0,5 u. Material com veio usa a UV de uma peça de torno (U sobe, V dá a volta).
    fn bola(&self, m: Mat, p: Vec2) -> Option<Vec3> {
        let k = 0.5 / self.ficha.ladrilho;
        match m {
            Mat::Corte => (p.length() < 1.0).then(|| self.acender(p * 0.45 + 0.5, Vec3::Z, Vec3::X, Vec3::Y)),
            Mat::Folha => {
                let u = p.x * 0.5 + 0.5;
                let w = 0.62 * (PI * u.clamp(0.0, 1.0).powf(0.75)).sin().max(0.0).powf(0.8);
                (p.y.abs() < w).then(|| self.acender(vec2(u, p.y / w * 0.5 + 0.5), vec3(0.0, -p.y * 0.5, 1.0).normalize(), Vec3::X, Vec3::Y))
            }
            _ if p.length_squared() >= 0.999 => None,
            Mat::Trico | Mat::Jeans | Mat::Linho | Mat::Madeira | Mat::MadeiraVelha | Mat::MadeiraPintada | Mat::Casca | Mat::Corda | Mat::Palha | Mat::Barba | Mat::Cera => {
                let n = p.extend((1.0 - p.length_squared()).sqrt());
                let b = vec3(n.z, 0.0, -n.x).normalize_or(Vec3::X);
                Some(self.acender(vec2(n.y.asin(), n.x.atan2(n.z)) * k, n, n.cross(b), b))
            }
            _ => {
                let n = p.extend((1.0 - p.length_squared()).sqrt());
                let w = n.abs().powf(4.0);
                let w = w / w.element_sum();
                let (mut c, mut r, mut g) = (Vec4::ZERO, Vec4::ZERO, n);
                for (peso, uv, t, b) in [(w.x, vec2(n.z, n.y), Vec3::Z, Vec3::Y), (w.y, vec2(n.x, n.z), Vec3::X, Vec3::Z), (w.z, vec2(n.x, n.y), Vec3::X, Vec3::Y)] {
                    let (ci, ri) = self.ler(uv * k);
                    c += ci * peso;
                    r += ri * peso;
                    g += (t * ri.x + b * ri.y) * peso;
                }
                Some(self.banho(c, r, g.normalize()))
            }
        }
    }
}

/// Desenha `larg` × `alt` pontos com `n` × `n` amostras cada e grava em PNG.
fn gravar(nome: &str, larg: usize, alt: usize, n: usize, f: impl Fn(Vec2) -> Vec3 + Sync) {
    let mut rgb = vec![0u8; larg * alt * 3];
    rgb.par_chunks_exact_mut(3).enumerate().for_each(|(k, s)| {
        let c: Vec3 = (0..n * n).map(|a| f(vec2((k % larg) as f32 + ((a % n) as f32 + 0.5) / n as f32, (k / larg) as f32 + ((a / n) as f32 + 0.5) / n as f32))).sum();
        s.copy_from_slice(&cor::para_srgb((c / (n * n) as f32).map(|x| 1.0 - (-1.25 * x).exp())));
    });
    // O exemplo sai em `<compilação>/debug/examples`; as fotos vão para `<compilação>/fotos`, junto das da vitrine.
    let pasta = std::env::current_exe().unwrap().ancestors().nth(3).unwrap().join("fotos");
    std::fs::create_dir_all(&pasta).unwrap();
    let caminho = pasta.join(format!("{nome}.png"));
    let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(&caminho).unwrap()), larg as u32, alt as u32);
    e.set_color(png::ColorType::Rgb);
    e.set_depth(png::BitDepth::Eight);
    e.write_header().unwrap().write_image_data(&rgb).unwrap();
    println!("{}", caminho.display());
}

fn main() {
    let pedidos: Vec<String> = std::env::args().skip(1).collect();
    let lista: Vec<Mat> = MATERIAIS.into_iter().filter(|m| pedidos.is_empty() || pedidos.contains(&format!("{m:?}"))).collect();
    let mut total = 0.0;
    let mapas: Vec<Mapa> = lista
        .iter()
        .map(|&m| {
            let t0 = Instant::now();
            let x = gerar(m, T);
            let ms = t0.elapsed().as_secs_f64() * 1e3;
            total += ms;
            println!("{:<16} {ms:>6.1} ms", format!("{m:?}"));
            Mapa::novo(m, &x)
        })
        .collect();
    println!("{:<16} {total:>6.1} ms", "total");
    if !pedidos.is_empty() {
        for (m, x) in lista.iter().zip(&mapas) {
            gravar(&format!("mat_{m:?}"), 1024, 1024, 2, |p| x.acender(p / 1024.0, Vec3::Z, Vec3::X, Vec3::NEG_Y));
        }
        return;
    }
    // Seis materiais por folha, em 2 colunas; cada um com a metade chapada e a metade em volume.
    for (k, (ms, xs)) in lista.chunks(6).zip(mapas.chunks(6)).enumerate() {
        gravar(&format!("materiais_{}", k + 1), Q * 4, Q * 3, 4, |p| {
            let c = (p / vec2(Q as f32 * 2.0, Q as f32)).floor();
            let i = (c.y * 2.0 + c.x) as usize;
            let q = (p - c * vec2(Q as f32 * 2.0, Q as f32)) / Q as f32;
            let Some(x) = xs.get(i) else { return Vec3::splat(0.05) };
            if q.x < 1.0 {
                x.acender(q * 2.0, Vec3::Z, Vec3::X, Vec3::NEG_Y)
            } else {
                x.bola(ms[i], vec2(q.x * 2.0 - 3.0, 1.0 - q.y * 2.0) * 1.08).unwrap_or(vec3(0.085, 0.08, 0.075))
            }
        });
    }
}
