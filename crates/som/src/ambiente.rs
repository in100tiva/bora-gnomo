//! As camadas contínuas do lugar, cada uma um laço que emenda sem costura: o que é ruído funde o fim com o
//! começo, e o que é acontecimento (pio, bolha, estalo) dá a volta.
use crate::base::*;
use crate::instrumentos::{Inst, Toque};
use crate::sala::Sala;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const CAMADAS: usize = 7;
/// Taxa em que os laços são guardados.
pub const TAXA_AMBIENTE: f32 = 32_000.0;
const FS: f32 = TAXA_AMBIENTE;

/// Um laço em construção.
struct Laco {
    s: Vec<f32>,
    d: Dado,
}

impl Laco {
    fn novo(seg: f32, semente: u64) -> Self {
        Laco { s: vec![0.0; (seg * FS) as usize], d: Dado::novo(semente) }
    }

    /// Soma ruído contínuo: `f` recebe o ruído branco e onde está no laço (0..1). A sobra depois do fim funde
    /// com o começo em força constante.
    fn ruido(&mut self, mut f: impl FnMut(f32, f32) -> f32) {
        let (n, x) = (self.s.len(), (0.6 * FS) as usize);
        for i in 0..n + x {
            let v = f(self.d.mm(1.0), (i % n) as f32 / n as f32);
            let t = |k: usize| k as f32 / x as f32 * FRAC_PI_2;
            if i < x {
                self.s[i] += v * t(i).sin();
            } else if i < n {
                self.s[i] += v;
            } else {
                self.s[i - n] += v * t(i - n).cos();
            }
        }
    }

    /// Cola um som em `t` segundos; o que passar do fim volta para o começo.
    fn cola(&mut self, t: f32, som: &[f32], v: f32) {
        let n = self.s.len();
        let ini = (t * FS) as usize;
        for (k, x) in som.iter().enumerate() {
            self.s[(ini + k) % n] += x * v;
        }
    }

    fn quando(&mut self) -> f32 {
        self.d.f() * self.s.len() as f32 / FS
    }

    /// Longe: o som passa pela sala e volta só com o eco misturado. Duas voltas, para o eco também dar a volta.
    fn longe(&mut self, t60: f32, eco: f32) {
        let mut sala = Sala::nova(t60, 3200.0, FS);
        for x in &self.s {
            sala.passo(*x);
        }
        self.s.iter_mut().for_each(|x| *x += sala.passo(*x)[0] * eco);
    }

    /// Fecha o laço no volume pedido (LUFS médio no laço todo). Estalo solto que passar de -7 dB amassa macio.
    fn fechar(self, lufs: f32) -> Vec<i16> {
        let e = energia_ouvida(&self.s, 0.4, FS);
        let media = e.iter().sum::<f32>() / e.len() as f32;
        let g = (10f32.powf((lufs + 0.691) / 10.0) / media.max(1e-12)).sqrt();
        self.s.iter().map(|v| (0.45 * (v * g / 0.45).tanh() * 32767.0) as i16).collect()
    }
}

/// Rajada: ondas lentas que dão voltas inteiras no laço, de 0 a 1.
fn rajada(x: f32, a: f32) -> f32 {
    let o = |k: f32, f: f32| (TAU * (k * x + f)).sin();
    (0.5 + 0.28 * o(1.0, a) + 0.17 * o(3.0, a * 2.7) + 0.11 * o(5.0, a * 5.1)).clamp(0.0, 1.0)
}

/// Pio: assobio curtinho que anda por estes pontos (fração do tempo, hertz).
fn pio(pontos: &[(f32, f32)], dur: f32, rouco: f32, d: &mut Dado) -> Vec<f32> {
    let n = (dur * FS) as usize;
    let mut fase = 0.0f32;
    (0..n)
        .map(|k| {
            let x = k as f32 / n as f32;
            fase = (fase + curva(pontos, x) * (1.0 + d.mm(rouco)) / FS).fract();
            let w = fase * TAU;
            (w.sin() + 0.10 * (2.0 * w).sin()) * (PI * x).sin().max(0.0).powf(0.7)
        })
        .collect()
}

/// Bolha de água: nota curta que sobe enquanto some.
fn bolha(f: f32, dur: f32) -> Vec<f32> {
    let n = (dur * 3.0 * FS) as usize;
    let mut fase = 0.0f32;
    (0..n)
        .map(|k| {
            let x = k as f32 / FS;
            fase += f * (1.0 + 0.9 * x / dur * 0.3) / FS;
            (fase * TAU).sin() * degrau(0.0, 0.002, x) * (-x / dur * 2.2).exp()
        })
        .collect()
}

/// A camada `k`, na ordem dos campos de `Ambiente`.
pub fn camada(k: usize) -> Vec<i16> {
    match k {
        0 => vento(),
        1 => passaros(),
        2 => grilos(),
        3 => riacho(),
        4 => fogo(),
        5 => ronco_da_colina(),
        _ => chuva(),
    }
}

fn vento() -> Vec<i16> {
    let mut l = Laco::novo(17.0, 1);
    let (mut corpo, mut uivo, mut folha) = (Filtro::novo(200.0, 0.6, FS), Filtro::novo(500.0, 2.2, FS), Filtro::novo(3600.0, 0.6, FS));
    let mut k = 0u32;
    let mut g = 0.0;
    l.ruido(|r, x| {
        if k & 31 == 0 {
            g = rajada(x, 0.13);
            corpo.afinar(150.0 + 210.0 * g, 0.6, FS);
            uivo.afinar(330.0 + 420.0 * rajada(x, 0.41), 2.6, FS);
        }
        k += 1;
        corpo.faixa(r) * (0.35 + 1.1 * g) + uivo.faixa(r) * 0.55 * g * g + folha.faixa(r) * 0.05 * g * g
    });
    l.fechar(-28.0)
}

fn passaros() -> Vec<i16> {
    let mut l = Laco::novo(26.0, 2);
    // Sabiá: frases redondas de flauta, cada nota entortando para um lado.
    for ini in [0.8, 9.3, 17.2] {
        let mut t = ini;
        for _ in 0..5 + l.d.indice(4) {
            let (f, dur, vira) = (l.d.entre(1850.0, 2750.0), l.d.entre(0.11, 0.25), l.d.entre(0.86, 1.22));
            let s = pio(&[(0.0, f), (0.45, f * vira), (1.0, f * mistura(vira, 1.0, l.d.f()))], dur, 0.0, &mut l.d);
            let v = l.d.entre(0.35, 0.6);
            l.cola(t, &s, v);
            t += dur + l.d.entre(0.02, 0.13);
        }
    }
    // Bem-te-vi, duas vezes, no galho de sempre.
    for ini in [6.4, 7.5, 22.6] {
        for (t, dur, p) in [(0.0, 0.11, [(0.0, 2350.0), (0.5, 2950.0), (1.0, 2800.0)]), (0.15, 0.09, [(0.0, 2250.0), (0.5, 2600.0), (1.0, 2450.0)]), (0.27, 0.36, [(0.0, 2700.0), (0.35, 3650.0), (1.0, 2500.0)])] {
            let s = pio(&p, dur, 0.09, &mut l.d);
            l.cola(ini + t, &s, 0.42);
        }
    }
    // Tico-tico: dois assobios e um trinado.
    for ini in [4.1, 14.2, 20.4] {
        for (t, f) in [(0.0, 3550.0), (0.30, 3200.0)] {
            let s = pio(&[(0.0, f * 1.04), (1.0, f * 0.97)], 0.22, 0.0, &mut l.d);
            l.cola(ini + t, &s, 0.22);
        }
        for i in 0..8 {
            let s = pio(&[(0.0, 2900.0), (1.0, 2350.0)], 0.055, 0.0, &mut l.d);
            l.cola(ini + 0.60 + 0.072 * i as f32, &s, 0.18);
        }
    }
    // Gente miúda conversando no mato, longe.
    for _ in 0..34 {
        let (t, f, v) = (l.quando(), l.d.entre(3000.0, 5200.0), l.d.entre(0.03, 0.10));
        let s = pio(&[(0.0, f), (0.5, f * 1.15), (1.0, f * 0.9)], 0.05, 0.0, &mut l.d);
        l.cola(t, &s, v);
        l.cola(t + 0.09, &s, v * 0.7);
    }
    l.longe(1.4, 0.5);
    l.fechar(-32.0)
}

fn grilos() -> Vec<i16> {
    let mut l = Laco::novo(13.0, 3);
    // (hertz, cantos por volta, volume): cada grilo no seu compasso, que fecha certo no laço.
    for (f, cantos, v) in [(4310.0, 25, 0.5), (4630.0, 21, 0.32), (4080.0, 31, 0.2)] {
        let volta = l.s.len() as f32 / FS;
        for c in 0..cantos {
            // De vez em quando ele descansa.
            if l.d.chance(0.12) {
                continue;
            }
            let forca = v * l.d.entre(0.7, 1.0);
            for p in 0..3 {
                let s = pio(&[(0.0, f * 0.985), (0.4, f), (1.0, f * 0.97)], 0.021, 0.02, &mut l.d);
                l.cola(volta * (c as f32 + 0.3) / cantos as f32 + p as f32 * 0.030, &s, forca * [0.55, 0.85, 1.0][p]);
            }
        }
    }
    // O coro lá no fundo do mato.
    let mut f = Filtro::novo(3900.0, 14.0, FS);
    l.ruido(|r, x| f.faixa(r) * 0.16 * (0.6 + 0.4 * (TAU * x * 13.0 * 31.0).sin()) * (0.6 + 0.4 * rajada(x, 0.3)));
    l.longe(1.2, 0.35);
    l.fechar(-36.0)
}

fn riacho() -> Vec<i16> {
    let mut l = Laco::novo(15.0, 4);
    let (mut fundo, mut meio, mut treme) = (Filtro::novo(420.0, 0.7, FS), Filtro::novo(1350.0, 0.8, FS), Polo::novo(5.0, FS));
    let mut outro = Dado::novo(44);
    l.ruido(|r, x| {
        let t = 1.0 + 22.0 * treme.baixa(outro.mm(1.0));
        fundo.faixa(r) * 0.30 * (0.7 + 0.3 * rajada(x, 0.7)) + meio.faixa(r) * 0.11 * t
    });
    for _ in 0..520 {
        let (t, f, v) = (l.quando(), 380.0 * 4.2f32.powf(l.d.f()), l.d.f().powi(2) * 0.48 + 0.04);
        let s = bolha(f, (l.d.entre(7.0, 16.0) / f).max(0.008));
        l.cola(t, &s, v);
    }
    l.fechar(-31.0)
}

fn fogo() -> Vec<i16> {
    let mut l = Laco::novo(16.0, 5);
    for i in 0..8 {
        let s = Inst::Fogo.tocar(Toque { alt: 1.0, dur: 4.0, forca: 0.9, de: 0.0 }, &mut l.d, FS);
        l.cola(i as f32 * 2.0, &s, 0.32);
    }
    let mut chia = Filtro::novo(5200.0, 0.7, FS);
    l.ruido(|r, x| chia.faixa(r) * 0.010 * (0.4 + rajada(x, 0.2)));
    for _ in 0..130 {
        // Muitos estalinhos, poucos estalos.
        let (t, forca) = (l.quando(), 0.12 + 0.5 * l.d.f().powi(3));
        let s = Inst::Fogo.tocar(Toque { alt: 0.0, dur: 0.2, forca, de: 0.0 }, &mut l.d, FS);
        l.cola(t, &s, 0.9);
    }
    l.fechar(-30.0)
}

/// A colina respira: puxa o ar roncando fundo, segura, e solta um bafo comprido. Duas respirações por volta.
fn ronco_da_colina() -> Vec<i16> {
    let mut l = Laco::novo(15.0, 6);
    let mut f = [Filtro::novo(62.0, 1.8, FS), Filtro::novo(128.0, 2.4, FS), Filtro::novo(236.0, 2.6, FS)];
    let mut bafo = Filtro::novo(280.0, 0.8, FS);
    let (mut fase, mut erro) = (0.0f32, 1.0);
    let mut outro = Dado::novo(66);
    l.ruido(|r, x| {
        let y = (x * 2.0).fract() * 7.5;
        let puxa = degrau(0.2, 2.6, y) * degrau(3.2, 2.9, y);
        let solta = degrau(3.7, 4.6, y) * degrau(7.3, 5.2, y);
        // O céu da boca de uma colina bate devagar.
        fase += (9.0 + 5.0 * puxa) * erro / FS;
        if fase >= 1.0 {
            fase -= 1.0;
            erro = outro.entre(0.82, 1.2);
        }
        let bate = degrau(0.0, 0.12, fase) * (-fase * 2.6).exp();
        let g = r * puxa * (0.18 + 1.5 * bate);
        f[0].faixa(g) * 1.1 + f[1].faixa(g) * 1.7 + f[2].faixa(g) * 1.3 + bafo.faixa(r) * 0.32 * solta
    });
    l.fechar(-27.0)
}

fn chuva() -> Vec<i16> {
    let mut l = Laco::novo(14.0, 7);
    let (mut longe, mut perto, mut veu) = (Filtro::novo(700.0, 0.5, FS), Filtro::novo(2600.0, 0.6, FS), Polo::novo(6500.0, FS));
    l.ruido(|r, x| veu.baixa(longe.faixa(r) * 0.11 + perto.faixa(r) * 0.07 * (0.7 + 0.3 * rajada(x, 0.5))));
    // Pingos nas folhas: muitos de longe, uns poucos aqui do lado.
    for _ in 0..2600 {
        let (t, f, v) = (l.quando(), 900.0 * 5f32.powf(l.d.f()), 0.03 + 0.5 * l.d.f().powi(5));
        let s = bolha(f, 0.006);
        l.cola(t, &s, v);
    }
    // Goteira no telhado de casca.
    for _ in 0..16 {
        let (t, f) = (l.quando(), l.d.entre(420.0, 760.0));
        let mut s = vec![0.0; 2600];
        let g = golpe(1.0, 0.3, &mut l.d, FS);
        ressoar(&mut s, &g, &[(f, 0.30, 0.05), (f * 2.3, 0.14, 0.03)], FS);
        l.cola(t, &s, 0.7);
    }
    l.fechar(-27.0)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn todo_laco_emenda_e_e_limpo() {
        for k in 0..CAMADAS {
            let s: Vec<f32> = camada(k).iter().map(|v| *v as f32 / 32768.0).collect();
            let n = s.len();
            let pico = s.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            assert!((0.03..0.46).contains(&pico), "camada {k}: pico {pico}");
            assert!((s.iter().sum::<f32>() / n as f32).abs() < 0.002, "camada {k}: fora do centro");
            // O salto na emenda é do tamanho dos saltos de sempre.
            let salto = |i: usize| (s[(i + 1) % n] - s[i % n]).abs();
            let comum = (n - 4000..n + 4000).map(salto).fold(0.0f32, f32::max);
            assert!(salto(n - 1) <= comum, "camada {k}: estala na emenda");
            let e = |i: usize| (0..1600).map(|j| s[(i + j) % n].powi(2)).sum::<f32>();
            let (antes, meio) = (e(n - 1600), e(n - 800));
            assert!(meio < antes * 12.0 + 0.05 && meio > antes * 0.02 - 0.05, "camada {k}: degrau na emenda");
        }
    }
}
