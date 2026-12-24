//! A banda da vila. Cada instrumento é uma função curta que devolve uma nota pronta em mono.
//!
//! Corda é linha de atraso (`corda`), madeira e metal são modos que ressoam (`ressoar`), flauta e assobio
//! são poucos harmônicos com sopro por cima, e o fole é palheta dupla levemente desafinada.
use crate::base::*;
use crate::voz::{Boca, VA, vocalizar};
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Inst {
    /// Viola caipira: cordas de aço aos pares, afinação rio abaixo (sol).
    Viola,
    Violao,
    Baixo,
    /// Cordas beliscadas e abafadas, passo de quem anda na ponta do pé.
    Pizz,
    Kalimba,
    Caixinha,
    Marimba,
    Pifano,
    Sanfona,
    Assobio,
    /// Gnomos cantando "lá".
    Coro,
    Zabumba,
    Triangulo,
    Ganza,
    Pandeiro,
    Palmas,
    Estalo,
    Tique,
    Catraca,
    Fogo,
    Ar,
}

/// Uma nota a tocar. Na percussão, `alt` é o tipo do toque: 0 = x, 1 = o, 2 = O.
#[derive(Clone, Copy, Debug)]
pub struct Toque {
    pub alt: f32,
    pub dur: f32,
    pub forca: f32,
    /// Altura de onde a nota escorrega, ligada na anterior; 0 = ataque novo.
    pub de: f32,
}

impl Inst {
    pub const TODOS: [Inst; 21] = [
        Inst::Viola,
        Inst::Violao,
        Inst::Baixo,
        Inst::Pizz,
        Inst::Kalimba,
        Inst::Caixinha,
        Inst::Marimba,
        Inst::Pifano,
        Inst::Sanfona,
        Inst::Assobio,
        Inst::Coro,
        Inst::Zabumba,
        Inst::Triangulo,
        Inst::Ganza,
        Inst::Pandeiro,
        Inst::Palmas,
        Inst::Estalo,
        Inst::Tique,
        Inst::Catraca,
        Inst::Fogo,
        Inst::Ar,
    ];

    /// Notas MIDI que o instrumento alcança de verdade. `None` = percussão, sem altura.
    pub fn faixa(self) -> Option<(f32, f32)> {
        Some(match self {
            Inst::Viola => (43.0, 86.0),
            Inst::Violao => (40.0, 83.0),
            Inst::Baixo => (28.0, 60.0),
            Inst::Pizz => (48.0, 88.0),
            Inst::Kalimba => (55.0, 88.0),
            Inst::Caixinha => (65.0, 98.0),
            Inst::Marimba => (48.0, 96.0),
            Inst::Pifano => (67.0, 98.0),
            Inst::Sanfona => (41.0, 91.0),
            Inst::Assobio => (69.0, 96.0),
            Inst::Coro => (57.0, 81.0),
            _ => return None,
        })
    }

    /// Volume em dB que deixa todo instrumento com a mesma força ouvida (medido com `exportar banda`).
    fn acerto(self) -> f32 {
        match self {
            Inst::Viola => -1.5,
            Inst::Pizz | Inst::Caixinha | Inst::Marimba => -1.0,
            Inst::Pifano => -6.0,
            Inst::Sanfona => -3.5,
            Inst::Assobio => -5.0,
            Inst::Coro => -12.0,
            Inst::Zabumba => -2.0,
            Inst::Triangulo | Inst::Pandeiro => 3.0,
            Inst::Palmas => 6.0,
            Inst::Tique => 8.0,
            Inst::Estalo | Inst::Catraca => 10.0,
            _ => 0.0,
        }
    }

    pub fn tocar(self, t: Toque, d: &mut Dado, fs: f32) -> Vec<f32> {
        let mut s = match self {
            Inst::Viola => viola(t, d, fs),
            Inst::Violao => {
                let f = hz(t.alt);
                let p = puxao(f, 1.7 - 0.8 * t.forca, d.entre(0.2, 0.3), 0.10, &[(98.0, 10.0, 1.6), (204.0, 12.0, 1.5), (390.0, 14.0, 0.9), (560.0, 10.0, 0.5)], d, fs);
                dedilhado(&[(f, 1.0, 0.0)], &p, 2.6 * (110.0 / f).powf(0.4), 0.30, t, 0.10, fs)
            }
            Inst::Baixo => {
                let f = hz(t.alt);
                let p = puxao(f, 2.8 - t.forca, d.entre(0.24, 0.32), 0.12, &[(64.0, 5.0, 0.8), (98.0, 7.0, 1.4), (170.0, 8.0, 1.0), (240.0, 8.0, 0.7)], d, fs);
                let mut s = dedilhado(&[(f, 1.0, 0.0)], &p, 1.5 * (55.0 / f).powf(0.3), 0.085, t, 0.08, fs);
                // Um pouco de calor: harmônicos que caixa de som pequena consegue mostrar.
                s.iter_mut().for_each(|v| *v = (*v * 2.2).tanh() / 1.7);
                s
            }
            Inst::Pizz => {
                let f = hz(t.alt);
                let p = puxao(f, 1.3 - 0.5 * t.forca, d.entre(0.15, 0.25), 0.2, &[(285.0, 8.0, 1.4), (460.0, 8.0, 1.2), (700.0, 7.0, 0.8), (1100.0, 5.0, 0.4)], d, fs);
                dedilhado(&[(f, 1.0, 0.0)], &p, 0.42 * (262.0 / f).powf(0.35), 0.12, Toque { dur: 0.5, ..t }, 0.15, fs)
            }
            Inst::Kalimba => {
                let (f, mut s) = (hz(t.alt), vazio(1.5 * 1.7, fs));
                let v = 1.5 * (330.0 / hz(t.alt)).powf(0.6);
                let g = golpe((2.0 - 0.7 * t.forca).min(620.0 / f), 0.3, d, fs);
                let torta = d.entre(5.6, 6.1);
                ressoar(&mut s, &g, &[(f, 0.5, v), (f * 2.003, 0.035, v * 0.5), (f * torta, 0.12, 0.13), (f * 9.3, 0.04, 0.05), (188.0, 0.16, 0.08), (341.0, 0.08, 0.06)], fs);
                nivelar(&mut s, fs);
                s
            }
            Inst::Caixinha => caixinha(t, d, fs),
            Inst::Marimba => {
                let (f, mut s) = (hz(t.alt), vazio(1.1, fs));
                let v = 0.62 * (262.0 / f).powf(0.6);
                let g = golpe((2.4 - 1.1 * t.forca).min(620.0 / f), 0.25, d, fs);
                ressoar(&mut s, &g, &[(f, 0.5, v), (f * 3.97, 0.13, v * 0.3), (f * 9.6, 0.05, 0.05), (640.0 * d.entre(0.95, 1.05), 0.10, 0.035)], fs);
                nivelar(&mut s, fs);
                s
            }
            Inst::Pifano => sopro(t, &PIFANO, d, fs),
            Inst::Assobio => sopro(t, &ASSOBIO, d, fs),
            Inst::Sanfona => sanfona(t, d, fs),
            Inst::Coro => coro(t, d, fs),
            Inst::Zabumba => zabumba(t, d, fs),
            Inst::Triangulo => triangulo(t, d, fs),
            Inst::Ganza => ganza(d, fs),
            Inst::Pandeiro => pandeiro(t, d, fs),
            Inst::Palmas => palmas(if t.alt > 1.0 { 5 } else { 3 }, d, fs),
            Inst::Estalo => {
                let mut s = vazio(0.12, fs);
                let mut f = Filtro::novo(d.entre(1700.0, 2300.0), 2.4, fs);
                for (k, v) in s.iter_mut().enumerate() {
                    let x = k as f32 / fs;
                    let e = degrau(0.0, 0.0008, x) * ((-x / 0.0022).exp() * 0.5 + if x > 0.009 { (-(x - 0.009) / 0.011).exp() } else { 0.0 });
                    *v = f.faixa(d.mm(1.0)) * e;
                }
                s
            }
            Inst::Tique => {
                let mut s = vazio(0.12, fs);
                let k = d.entre(0.97, 1.03) * if t.alt > 0.5 { 0.74 } else { 1.0 };
                ressoar(&mut s, &golpe(0.5, 0.2, d, fs), &[(1130.0 * k, 0.5, 0.05), (1790.0 * k, 0.3, 0.035), (2870.0 * k, 0.12, 0.02), (420.0 * k, 0.2, 0.03)], fs);
                s
            }
            Inst::Catraca => catraca(t, d, fs),
            Inst::Fogo => fogo(t, d, fs),
            Inst::Ar => {
                // Ar da noite: um fôlego largo que sobe e desce.
                let mut s = vazio(t.dur, fs);
                let (mut a, mut b) = (Filtro::novo(420.0, 0.8, fs), Filtro::novo(1500.0, 0.7, fs));
                let n = s.len() as f32;
                for (k, v) in s.iter_mut().enumerate() {
                    let x = k as f32 / n;
                    let r = d.mm(1.0);
                    *v = (a.faixa(r) + 0.25 * b.faixa(r) * x) * (x * std::f32::consts::PI).sin().powi(2);
                }
                s
            }
        };
        let g = db(self.acerto()) * t.forca.powf(1.3);
        s.iter_mut().for_each(|v| *v *= g);
        apagar(&mut s, 4.0, fs);
        s
    }
}

fn vazio(seg: f32, fs: f32) -> Vec<f32> {
    vec![0.0; (seg * fs) as usize]
}

/// Puxão de dedo ou unha: pulso curto menos o seu eco no cavalete (é a posição do dedo na corda), com o
/// corpo de madeira respondendo junto. O corpo entra aqui, e não depois da corda, porque dá no mesmo e
/// só custa os primeiros instantes. Corpo: (hertz, Q, volume).
fn puxao(f: f32, ms: f32, posicao: f32, aspero: f32, corpo: &[(f32, f32, f32)], d: &mut Dado, fs: f32) -> Vec<f32> {
    let g = golpe(ms, aspero, d, fs);
    let eco = (posicao * fs / f) as usize + 1;
    let mut seco = vec![0.0; g.len() + eco + (0.09 * fs) as usize];
    for (k, v) in g.iter().enumerate() {
        seco[k] += v;
        seco[k + eco] -= v;
    }
    let mut p = seco.clone();
    for &(hz, q, v) in corpo {
        let mut f = Filtro::novo(hz, q, fs);
        for (o, x) in p.iter_mut().zip(&seco) {
            *o += v * f.faixa(*x);
        }
    }
    apagar(&mut p, 40.0, fs);
    p
}

/// Uma ou mais cordas (hertz, volume, atraso em segundos) com o mesmo puxão, abafadas no fim da nota.
fn dedilhado(cordas: &[(f32, f32, f32)], p: &[f32], t60: f32, agudo: f32, t: Toque, abafa: f32, fs: f32) -> Vec<f32> {
    let mut s = vazio(t.dur.min(t60 * 1.2) + abafa, fs);
    for &(f, v, atraso) in cordas {
        let p: Vec<f32> = p.iter().map(|x| x * v).collect();
        corda(&mut s[(atraso * fs) as usize..], &p, f, t60, agudo, fs);
    }
    nivelar(&mut s, fs);
    apagar(&mut s, abafa * 1000.0, fs);
    s
}

/// Acerta a força pelo ataque, para o instrumento soar igual do grave ao agudo.
fn nivelar(s: &mut [f32], fs: f32) {
    let n = ((0.12 * fs) as usize).min(s.len());
    let rms = (s[..n].iter().map(|v| v * v).sum::<f32>() / n as f32).sqrt();
    s.iter_mut().for_each(|v| *v *= 0.18 / rms.max(1e-6));
}

fn viola(t: Toque, d: &mut Dado, fs: f32) -> Vec<f32> {
    let f = hz(t.alt);
    let p = puxao(f, 0.62 - 0.25 * t.forca, d.entre(0.13, 0.2), 0.3, &[(138.0, 10.0, 0.9), (262.0, 12.0, 1.0), (430.0, 12.0, 0.8), (790.0, 9.0, 0.5)], d, fs);
    // Do si para baixo cada par é nota + oitava; para cima, uníssono que nunca está igual.
    let (par, v) = if t.alt < 59.0 { (2.0, 0.55) } else { (1.0, 0.85) };
    let cordas = [(f * (1.0 - d.f() * 0.0012), 1.0, 0.0), (f * par * (1.0 + d.entre(0.0012, 0.0028)), v, d.entre(0.004, 0.009))];
    dedilhado(&cordas, &p, 2.3 * (196.0 / f).powf(0.4), 0.55, t, 0.09, fs)
}

fn caixinha(t: Toque, d: &mut Dado, fs: f32) -> Vec<f32> {
    let f = hz(t.alt);
    let v = 2.0 * (700.0 / f).powf(0.5);
    let mut s = vazio(v * 1.3, fs);
    // Dois modos quase iguais: o dente do pente nunca vibra num plano só, e o som respira.
    ressoar(
        &mut s,
        &golpe(0.5, 0.2, d, fs),
        &[
            (f * 0.9994, 0.34, v),
            (f * (1.0006 + d.f() * 0.0004), 0.18, v * 0.7),
            (f * 2.0 * 1.001, 0.05, v * 0.45),
            (f * 3.0 * 0.998, 0.045, v * 0.3),
            (f * 6.27, 0.09, 0.14),
            (f * 0.5 + 180.0, 0.05, 0.06),
        ],
        fs,
    );
    nivelar(&mut s, fs);
    // Tique do pino soltando o dente.
    let mut a = Filtro::novo(4200.0, 1.2, fs);
    for (k, o) in s.iter_mut().take((0.012 * fs) as usize).enumerate() {
        *o += a.faixa(d.mm(0.10)) * (-(k as f32) / fs / 0.0025).exp();
    }
    s
}

/// Tubo de sopro: poucos harmônicos e muito ar.
struct Tubo {
    /// 2º, 3º e 4º harmônicos.
    h: [f32; 3],
    ar: f32,
    /// Quanto do ruído fica preso perto da nota (Q do filtro).
    foco: f32,
    ataque: f32,
    /// Semitons abaixo de onde a nota chega, e segundos para chegar.
    chega: f32,
    escorrega: f32,
    /// Profundidade do vibrato em semitons.
    vibrato: f32,
}

const PIFANO: Tubo = Tubo { h: [0.42, 0.17, 0.08], ar: 0.16, foco: 5.0, ataque: 0.034, chega: 0.55, escorrega: 0.045, vibrato: 0.13 };
const ASSOBIO: Tubo = Tubo { h: [0.05, 0.012, 0.0], ar: 0.30, foco: 9.0, ataque: 0.045, chega: 0.9, escorrega: 0.075, vibrato: 0.24 };

fn sopro(t: Toque, m: &Tubo, d: &mut Dado, fs: f32) -> Vec<f32> {
    let solta = 0.06;
    let mut s = vazio(t.dur + solta, fs);
    let f = hz(t.alt);
    let (mut perto, mut acima) = (Filtro::novo(f, m.foco, fs), Filtro::novo((f * 2.7).min(9000.0), 1.6, fs));
    let (vel, ini) = (TAU * d.entre(4.7, 5.6), d.entre(0.0, TAU));
    let (ligada, ataque) = (t.de > 0.0, if t.de > 0.0 { 0.022 } else { m.ataque });
    let vem = if ligada { t.de - t.alt } else { -m.chega };
    let brilho = 0.55 + 0.45 * t.forca;
    let (mut fase, mut passo, mut env) = (d.f(), 0.0, 0.0);
    for (k, o) in s.iter_mut().enumerate() {
        let x = k as f32 / fs;
        if k % 16 == 0 {
            let vib = (x * vel + ini).sin() * degrau(0.16, 0.55, x);
            passo = hz(t.alt + vem * (1.0 - degrau(0.0, m.escorrega, x)) + m.vibrato * vib) / fs;
            // O fôlego enche a nota e cansa no fim dela.
            let folego = curva(&[(0.0, 0.80), (0.35, 1.0), (1.0, 0.72)], x / t.dur.max(0.05));
            env = degrau(0.0, ataque, x) * degrau(t.dur + solta, t.dur - 0.012, x) * (1.0 + 0.10 * vib) * folego;
        }
        fase += passo;
        fase -= fase.floor();
        let (a, c) = (fase * TAU).sin_cos();
        let h2 = 2.0 * a * c;
        let nota = a + brilho * m.h[0] * h2 + brilho * brilho * (m.h[1] * a * (3.0 - 4.0 * a * a) + m.h[2] * 2.0 * h2 * (1.0 - 2.0 * a * a));
        let r = d.mm(1.0);
        // O "tch" do começo: o sopro chega antes da nota firmar.
        let sai = if ligada { 0.0 } else { 0.9 * (-x / 0.022).exp() };
        *o = env * (nota * 0.42 + (perto.faixa(r) * 0.9 + acima.faixa(r) * 0.35) * m.ar * (1.0 + 3.0 * sai));
    }
    s
}

fn sanfona(t: Toque, d: &mut Dado, fs: f32) -> Vec<f32> {
    let f = hz(t.alt);
    let (ataque, solta) = (if t.dur < 0.16 { 0.014 } else { 0.030 }, 0.055);
    let mut s = vazio(t.dur + solta, fs);
    // Duas palhetas, a segunda mais fraca e um fio mais aguda: o batimento lento é o som do fole.
    let mut fases = [d.f(), d.f()];
    let mut corte = Filtro::novo((1000.0 + 1500.0 * t.forca + 0.9 * f).min(5200.0), 0.85, fs);
    let (mut caixa, mut veludo, mut grave) = (Filtro::novo(860.0, 1.1, fs), Polo::novo(3600.0, fs), Polo::novo(120.0, fs));
    let (fole, ini) = (TAU * d.entre(0.8, 1.4), d.entre(0.0, TAU));
    let vem = if t.de > 0.0 { t.de - t.alt } else { 0.0 };
    let (mut passos, mut env) = ([0.0; 2], 0.0);
    for (k, o) in s.iter_mut().enumerate() {
        let x = k as f32 / fs;
        if k % 16 == 0 {
            let base = hz(t.alt + vem * (1.0 - degrau(0.0, t.dur * 0.8, x)));
            passos = [base / fs, (base + 2.7) / fs];
            env = degrau(0.0, ataque, x) * degrau(t.dur + solta, t.dur - 0.008, x) * (0.93 + 0.07 * (x * fole + ini).sin());
        }
        let mut v = 0.0;
        for ((fase, &p), forca) in fases.iter_mut().zip(&passos).zip([1.35, 0.6]) {
            *fase += p;
            *fase -= fase.floor();
            let outra = *fase + 0.34;
            v += forca * (serra(*fase, p) - serra(outra - outra.floor(), p));
        }
        let v = v + d.mm(0.05);
        let v = veludo.baixa(corte.baixa(v)) + 0.5 * caixa.faixa(v);
        *o = grave.alta(v) * env * 0.16;
    }
    s
}

fn coro(t: Toque, d: &mut Dado, fs: f32) -> Vec<f32> {
    let mut s = vazio(t.dur + 0.13, fs);
    let vem = if t.de > 0.0 { t.de - t.alt } else { -0.6 };
    for v in 0..3 {
        let (erro, vel, ini) = (d.mm(0.08), TAU * d.entre(5.0, 6.0), d.entre(0.0, TAU));
        let atraso = (d.f() * 0.028 * fs) as usize;
        vocalizar(&mut s[atraso..], 1.26 + 0.12 * v as f32, d.f().to_bits() as u64, fs, |x| {
            let abre = degrau(0.012, 0.06, x);
            let solta = degrau(t.dur + 0.05, t.dur - 0.03, x);
            let treme = 0.16 * degrau(0.2, 0.6, x) * (x * vel + ini).sin();
            Boca {
                f0: hz(t.alt + erro + treme + vem * (1.0 - degrau(0.0, 0.07, x))),
                voz: mistura(0.35, 0.8, abre) * solta,
                sopro: 0.25 * abre * solta,
                f: [mistura(330.0, VA[0], abre), mistura(1450.0, VA[1], abre), VA[2]],
                nariz: 0.1,
                aspereza: 0.03,
                ..Default::default()
            }
        });
    }
    s
}

fn zabumba(t: Toque, d: &mut Dado, fs: f32) -> Vec<f32> {
    if t.alt < 0.5 {
        // Bacalhau: a vareta fina na pele de baixo.
        let mut s = vazio(0.16, fs);
        let k = d.entre(0.96, 1.04);
        ressoar(&mut s, &golpe(0.7, 0.8, d, fs), &[(312.0 * k, 0.42, 0.09), (498.0 * k, 0.26, 0.07), (842.0 * k, 0.16, 0.05), (1720.0, 0.10, 0.025)], fs);
        let mut f = Filtro::novo(2300.0, 0.9, fs);
        for (k, v) in s.iter_mut().enumerate() {
            *v += f.faixa(d.mm(0.5)) * (-(k as f32) / fs / 0.012).exp() * degrau(0.0, 0.0015, k as f32 / fs);
        }
        return s;
    }
    let aberta = t.alt > 1.5;
    let (f, v) = if aberta { (d.entre(71.0, 74.0), 0.50) } else { (d.entre(76.0, 80.0), 0.26) };
    let mut s = vazio(v * 1.3, fs);
    let (mut fase, mut macio) = (0.0f32, Polo::novo(420.0, fs));
    for (k, o) in s.iter_mut().enumerate() {
        let x = k as f32 / fs;
        // A pele estica com a pancada e volta: a altura cai nos primeiros instantes.
        fase += f * (1.0 + 0.75 * (-x / 0.024).exp()) / fs;
        let corpo = (fase * TAU).sin() + 0.30 * (fase * TAU * 1.59).sin() * (-x / 0.035).exp() + 0.12 * (fase * TAU * 2.0).sin();
        let feltro = macio.baixa(d.mm(1.0)) * (-x / 0.010).exp() * 2.2;
        *o = (corpo * (-6.9 * x / v).exp() + feltro) * degrau(0.0, 0.003, x) * 0.7;
    }
    s
}

fn triangulo(t: Toque, d: &mut Dado, fs: f32) -> Vec<f32> {
    let aberto = t.alt > 1.5;
    let v = if aberto { 0.75 } else { 0.065 };
    let mut s = vazio(v * 1.1, fs);
    let modos: Vec<_> = [(1420.0, 0.10), (2870.0, 0.16), (3960.0, 0.12), (5140.0, 0.22), (6480.0, 0.14), (7910.0, 0.17), (9320.0, 0.10), (11_050.0, 0.08), (13_400.0, 0.05)]
        .iter()
        .map(|&(f, a)| (f * d.entre(0.998, 1.002), a * d.entre(0.6, 1.3), v * d.entre(0.6, 1.0)))
        .collect();
    ressoar(&mut s, &golpe(0.22, 0.4, d, fs), &modos, fs);
    s
}

fn ganza(d: &mut Dado, fs: f32) -> Vec<f32> {
    // Sementes: cada uma bate numa hora; juntas formam o "tch" que cresce e some.
    let mut s = vazio(0.13, fs);
    let (mut a, mut b) = (Filtro::novo(d.entre(5600.0, 6200.0), 1.4, fs), Filtro::novo(8800.0, 1.2, fs));
    let (sobe, desce) = (d.entre(0.014, 0.022), d.entre(0.020, 0.028));
    for (k, v) in s.iter_mut().enumerate() {
        let x = k as f32 / fs;
        let e = if x < sobe { (x / sobe).powi(2) } else { (-(x - sobe) / desce).exp() };
        let r = if d.chance(0.22) { d.mm(1.6) } else { 0.0 };
        *v = (a.faixa(r) + 0.6 * b.faixa(r)) * e;
    }
    s
}

fn pandeiro(t: Toque, d: &mut Dado, fs: f32) -> Vec<f32> {
    let mut s = vazio(0.28, fs);
    if t.alt > 1.5 {
        ressoar(&mut s, &golpe(3.0, 0.3, d, fs), &[(104.0, 0.55, 0.20), (171.0, 0.22, 0.10), (238.0, 0.10, 0.07)], fs);
    } else {
        ressoar(&mut s, &golpe(1.0, 0.5, d, fs), &[(330.0, 0.10, 0.05), (520.0, 0.06, 0.04)], fs);
    }
    // Platinelas: pares de latinhas que se tocam cada um na sua hora.
    let v = if t.alt > 1.5 { 0.010 } else { 0.045 };
    for _ in 0..6 {
        let i = (d.f() * 0.016 * fs) as usize;
        let modos: [_; 3] = std::array::from_fn(|_| (d.entre(4600.0, 11_500.0), v * d.entre(0.5, 1.2), d.entre(0.05, 0.12)));
        ressoar(&mut s[i..], &golpe(0.25, 0.5, d, fs), &modos, fs);
    }
    s
}

/// Palmas de vários gnomos, nunca juntas de verdade.
pub fn palmas(maos: usize, d: &mut Dado, fs: f32) -> Vec<f32> {
    let mut s = vazio(0.2, fs);
    for _ in 0..maos {
        let (ini, cai) = (d.f() * 0.026, d.entre(0.006, 0.011));
        let (mut oco, mut pele) = (Filtro::novo(d.entre(1050.0, 1750.0), 2.0, fs), Filtro::novo(d.entre(2600.0, 3600.0), 0.9, fs));
        for (k, v) in s.iter_mut().enumerate().skip((ini * fs) as usize) {
            let x = k as f32 / fs - ini;
            let r = d.mm(1.0) * degrau(0.0, 0.0012, x) * ((-x / cai).exp() + 0.10 * (-x / 0.035).exp());
            *v += (oco.faixa(r) + 0.30 * pele.faixa(r)) * 0.8;
        }
    }
    s
}

/// Corda de brinquedo sendo dada: dentes de madeira e latão, cada vez mais apertados.
fn catraca(t: Toque, d: &mut Dado, fs: f32) -> Vec<f32> {
    let mut s = vazio(t.dur.max(0.2) + 0.1, fs);
    let (mut x, mut passo) = (0.0, 0.052);
    while x < t.dur {
        let k = d.entre(0.94, 1.06);
        let modos = [(890.0 * k, 0.30, 0.022), (2140.0 * k, 0.24, 0.014), (3370.0 * k, 0.14, 0.010)];
        ressoar(&mut s[(x * fs) as usize..], &golpe(0.4, 0.5, d, fs), &modos, fs);
        x += passo * d.entre(0.92, 1.08);
        passo *= 1.05;
    }
    s
}

/// Lareira: x = um estalo de lenha, o resto = o bafo grave e contínuo das chamas durante a nota.
fn fogo(t: Toque, d: &mut Dado, fs: f32) -> Vec<f32> {
    if t.alt < 0.5 {
        let mut s = vazio(0.22, fs);
        let mut x = 0.0;
        for k in 0..1 + d.indice(4) {
            let f = d.entre(900.0, 2600.0);
            let v = 2.4 * d.entre(0.4, 1.0) / (1.0 + k as f32);
            ressoar(&mut s[(x * fs) as usize..], &golpe(d.entre(0.2, 0.7), 1.0, d, fs), &[(f, v, 0.018), (f * 2.3, v * 0.5, 0.010), (f * 0.31, v * 0.5, 0.030)], fs);
            x += d.entre(0.008, 0.045);
        }
        return s;
    }
    let mut s = vazio(t.dur, fs);
    let (mut grave, mut chama, mut treme) = ([Polo::novo(190.0, fs); 2], Filtro::novo(700.0, 0.6, fs), Polo::novo(9.0, fs));
    let n = s.len() as f32;
    for (k, v) in s.iter_mut().enumerate() {
        let x = k as f32 / n;
        let r = d.mm(1.0);
        let balanco = 1.0 + 26.0 * treme.baixa(d.mm(1.0));
        let fundo = grave.iter_mut().fold(r, |v, p| p.baixa(v));
        *v = (fundo * 2.8 * balanco + chama.faixa(r) * 0.05) * (x * std::f32::consts::PI).sin();
    }
    s
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::base::testes::altura;

    #[test]
    fn todo_instrumento_afinado_na_faixa() {
        let fs = 32_000.0;
        for i in Inst::TODOS {
            let Some((a, b)) = i.faixa() else { continue };
            for k in 0..=4 {
                let alt = (a + (b - a) * k as f32 / 4.0).round();
                let s = i.tocar(Toque { alt, dur: 0.6, forca: 0.8, de: 0.0 }, &mut Dado::novo(k), fs);
                let c = 1200.0 * (altura(&s[(0.08 * fs) as usize..], hz(alt), fs) / hz(alt)).log2();
                let folga = if i == Inst::Coro { 25.0 } else { 9.0 };
                assert!(c.abs() < folga, "{i:?} na nota {alt}: {c:.1} centésimos fora");
            }
        }
    }

    #[test]
    fn toda_nota_e_finita_e_acaba_em_silencio() {
        for i in Inst::TODOS {
            for toque in 0..3 {
                let alt = i.faixa().map_or(toque as f32, |f| (f.0 + f.1) / 2.0);
                let s = i.tocar(Toque { alt, dur: 0.4, forca: 1.0, de: 0.0 }, &mut Dado::novo(toque), 32_000.0);
                let pico = s.iter().fold(0.0f32, |m, v| m.max(v.abs()));
                assert!(s.iter().all(|v| v.is_finite()) && pico > 0.01 && pico < 4.0, "{i:?} toque {toque}: pico {pico}");
                assert!(s.last().unwrap().abs() < pico * 0.01, "{i:?} toque {toque}: corta no fim");
            }
        }
    }
}
