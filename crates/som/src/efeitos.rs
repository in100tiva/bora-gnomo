//! Os sons curtos da vila: madeira, feltro, barro e fôlego. Cada variante é o mesmo gesto feito de novo por
//! outra mão. Os que dão recompensa são notas da escala pentatônica de sol, então muitos juntos viram música.
use crate::Efeito::{self, *};
use crate::base::*;
use crate::instrumentos::{Inst, Toque};
use crate::voz::*;
use std::f32::consts::{PI, TAU};

/// Sol, lá, si, ré, mi, a partir do sol acima do dó central.
const PENTA: [f32; 10] = [67.0, 69.0, 71.0, 74.0, 76.0, 79.0, 81.0, 83.0, 86.0, 88.0];

/// Quantas versões cada som tem: mais para o que se ouve toda hora.
pub fn variantes(e: Efeito) -> u32 {
    match e {
        Passo => 10,
        Cutucar | FeGanha | Ronco | Machado | Martelo | Moita | Clicar | Passar | Paulada => 5,
        Amanhece | Anoitece | ObraPronta | Alarme | Nascimento | Despedida | Aniversario => 2,
        Bocejo | Espirro | Coruja | Fogueira | Moinho | PortaAbre | PortaFecha | LadraoFoge | LadraoRouba | Erro | DesejoNovo | DesejoAtendido | Assobio | Achou | AbrirPainel | FecharPainel => 3,
        _ => 4,
    }
}

/// Sons com nota certa: mudam de altura junto com o tom da música que está tocando.
pub fn afinado(e: Efeito) -> bool {
    matches!(
        e,
        AbrirPainel | FecharPainel | DesejoNovo | DesejoAtendido | FeGanha | Amanhece | Anoitece | Assobio | ObraPronta | GanhaLenha | GanhaCogumelo | GanhaTralha | GanhaLume | LadraoRouba | Alarme | Nascimento | Despedida | Aniversario | Achou | SopaPronta
    )
}

/// Força do trecho mais alto, em LUFS. A música fica perto de -20.
fn volume(e: Efeito) -> f32 {
    match e {
        Passar => -36.0,
        Passo => -33.0,
        Vassoura => -30.0,
        Clicar | AbrirPainel | FecharPainel | VirarPagina | Moita | Tilintar | Roer | Borbulha => -28.0,
        Fogueira | Coruja | Sapo | Moinho | Colher | PortaAbre | Pincelada => -27.0,
        Serra | Cavar | Erro | PortaFecha => -26.0,
        Ronco | Assobio | Largar | Barril | Estilingue | Resmungo | Paulada | Gasolina => -24.5,
        DesejoNovo | FeGanha | GanhaLenha | GanhaCogumelo | GanhaTralha | GanhaLume | Bocejo => -24.0,
        Aniversario | ObraPronta | Alarme | Nascimento | Susto | Quebra => -20.5,
        _ => -22.5,
    }
}

/// Rascunho de um efeito: pedaços de som colados no tempo. Cresce sozinho.
struct Tela {
    s: Vec<f32>,
    d: Dado,
}

impl Tela {
    fn cola(&mut self, t: f32, som: &[f32]) {
        let i = (t.max(0.0) * TAXA) as usize;
        if self.s.len() < i + som.len() {
            self.s.resize(i + som.len(), 0.0);
        }
        self.s[i..].iter_mut().zip(som).for_each(|(o, x)| *o += x);
    }

    fn nota(&mut self, t: f32, i: Inst, alt: f32, dur: f32, forca: f32) {
        self.ligada(t, i, alt, dur, forca, 0.0);
    }
    /// Nota que escorrega de outra altura.
    fn ligada(&mut self, t: f32, i: Inst, alt: f32, dur: f32, forca: f32, de: f32) {
        let n = i.tocar(Toque { alt, dur, forca, de }, &mut self.d, TAXA);
        self.cola(t, &n);
    }

    /// Pancada de `ms` milissegundos num objeto: (hertz, volume, segundos até sumir). Nunca pega no mesmo
    /// lugar, então cada modo sai com uma força.
    fn bate(&mut self, t: f32, ms: f32, modos: &[(f32, f32, f32)]) {
        let g = golpe(ms, 0.4, &mut self.d, TAXA);
        let m: Vec<_> = modos.iter().map(|&(f, v, s)| (f * self.d.entre(0.985, 1.015), v * self.d.entre(0.55, 1.35), s)).collect();
        self.ressoa(t, &g, &m);
    }
    fn ressoa(&mut self, t: f32, g: &[f32], modos: &[(f32, f32, f32)]) {
        let fim = modos.iter().fold(0.0f32, |m, x| m.max(x.2)) * 1.2;
        let mut s = vec![0.0; g.len() + (fim * TAXA) as usize];
        ressoar(&mut s, g, modos, TAXA);
        apagar(&mut s, 5.0, TAXA);
        self.cola(t, &s);
    }

    /// Ruído por um filtro que anda: `f` recebe os segundos do som e devolve (hertz, Q, volume).
    fn sopra(&mut self, t: f32, dur: f32, f: impl Fn(f32) -> (f32, f32, f32)) {
        let (mut filtro, mut g, mut alvo) = (Filtro::novo(1000.0, 1.0, TAXA), 0.0, 0.0);
        let mut s = vec![0.0; (dur * TAXA) as usize];
        for (k, o) in s.iter_mut().enumerate() {
            if k % 16 == 0 {
                let (hz, q, v) = f(k as f32 / TAXA);
                filtro.afinar(hz, q, TAXA);
                // Faixa estreita deixa passar menos ruído: compensa para o volume valer igual em qualquer uma.
                alvo = v * (q * 8000.0 / hz).sqrt();
            }
            g += 0.06 * (alvo - g);
            *o = filtro.faixa(self.d.mm(1.0)) * g;
        }
        apagar(&mut s, 3.0, TAXA);
        self.cola(t, &s);
    }

    /// Corpo macio cuja nota anda (rolha, elástico, bolha): `f` devolve (hertz, volume).
    fn canta(&mut self, t: f32, dur: f32, f: impl Fn(f32) -> (f32, f32)) {
        let mut s = vec![0.0; (dur * TAXA) as usize];
        let (mut fase, mut g, mut passo, mut alvo) = (0.0f32, 0.0, 0.0, 0.0);
        for (k, o) in s.iter_mut().enumerate() {
            if k % 8 == 0 {
                let (hz, v) = f(k as f32 / TAXA);
                (passo, alvo) = (hz / TAXA, v);
            }
            g += 0.025 * (alvo - g);
            fase = (fase + passo).fract();
            let w = fase * TAU;
            *o = (w.sin() + 0.24 * (2.0 * w).sin() + 0.09 * (3.0 * w).sin()) * g;
        }
        apagar(&mut s, 4.0, TAXA);
        self.cola(t, &s);
    }

    fn boca(&mut self, t: f32, dur: f32, escala: f32, f: impl Fn(f32) -> Boca) {
        let mut s = vec![0.0; ((dur + 0.02) * TAXA) as usize];
        vocalizar(&mut s, escala, self.d.f().to_bits() as u64, TAXA, |x| if x < dur { f(x) } else { Boca { f0: 200.0, ..f(dur) } });
        apagar(&mut s, 18.0, TAXA);
        self.cola(t, &s);
    }

    /// Folhas, papel, terra: grãos de ruído soltos, mais juntos no meio.
    fn graos(&mut self, t: f32, dur: f32, n: u32, (lo, hi): (f32, f32), v: f32) {
        for _ in 0..n {
            let x = (self.d.f() + self.d.f()) * 0.5 * dur;
            let (hz, seg, v) = (lo * (hi / lo).powf(self.d.f()), self.d.entre(0.008, 0.032), v * self.d.entre(0.25, 1.0));
            self.sopra(t + x, seg, |y| (hz, 1.6, v * sino(y / seg).powi(2)));
        }
    }

    /// Madeira que range: gruda e solta, `ritmo` vezes por segundo.
    fn range(&mut self, t: f32, dur: f32, ritmo: impl Fn(f32) -> f32, modos: &[(f32, f32, f32)]) {
        let mut g = vec![0.0; (dur * TAXA) as usize];
        let mut x = 0.0;
        while x < dur {
            let v = sino(x / dur).powf(0.7) * self.d.entre(0.5, 1.0);
            let i = (x * TAXA) as usize;
            g[i..].iter_mut().take(28).enumerate().for_each(|(k, o)| *o += v * sino(k as f32 / 28.0) / 18.0);
            x += self.d.entre(0.86, 1.14) / ritmo(x);
        }
        self.ressoa(t, &g, modos);
    }

    /// Toco de lenha caindo ou batendo em outro.
    fn toco(&mut self, t: f32, f: f32, v: f32) {
        self.bate(t, 1.4, &[(f, 0.7 * v, 0.075), (f * 2.41, 0.42 * v, 0.045), (f * 4.57, 0.2 * v, 0.026), (f * 7.3, 0.08 * v, 0.014)]);
    }
    /// Rolha: um estalinho de ar e a nota que sobe ou desce.
    fn rolha(&mut self, t: f32, de: f32, ate: f32, dur: f32, v: f32) {
        self.canta(t, dur * 2.2, |x| (de * (ate / de).powf((x / dur).min(1.0).powf(0.7)), v * degrau(0.0, 0.004, x) * (-1.7 * (x / dur).powi(2)).exp()));
        self.sopra(t, 0.02, |x| (ate.max(de) * 2.2, 0.8, 0.35 * v * (-x / 0.004).exp()));
    }
}

/// Morro suave de 0 a 1 e de volta. Nunca negativo: quase todo uso eleva a uma potência.
fn sino(x: f32) -> f32 {
    (PI * x.clamp(0.0, 1.0)).sin().max(0.0)
}

/// Um efeito em mono, 48 kHz. Qualquer variante vale; o jogo usa as primeiras `variantes(e)`.
pub fn sintetizar(e: Efeito, variante: u32) -> Vec<f32> {
    let mut t = Tela { s: vec![], d: Dado::novo((e as u64) << 16 | variante as u64) };
    desenhar(e, variante as usize, &mut t);
    let mut s = t.s;
    let mut grave = Polo::novo(30.0, TAXA);
    s.iter_mut().for_each(|v| *v = grave.alta(*v));
    let e_max = energia_ouvida(&s, 0.08, TAXA).into_iter().fold(1e-9, f32::max);
    let pico = s.iter().fold(1e-6f32, |m, v| m.max(v.abs()));
    let g = (10f32.powf((volume(e) + 0.691) / 10.0) / e_max).sqrt().min(db(-6.6) / pico);
    s.iter_mut().for_each(|v| *v *= g);
    // O rabo que ninguém ouve só ocupa memória.
    let fim = s.iter().rposition(|v| v.abs() > 0.0004).map_or(s.len(), |i| i + 1);
    s.truncate(fim);
    apagar(&mut s, 12.0, TAXA);
    s
}

fn desenhar(e: Efeito, v: usize, t: &mut Tela) {
    // Tamanho do objeto (ou da garganta) desta variante, bem espalhado entre elas.
    let k = mistura(0.9, 1.13, (v as f32 * 0.618 + t.d.f() * 0.1).fract());
    match e {
        Passar => t.bate(0.0, 0.9, &[(640.0 * k, 0.3, 0.03), (1240.0 * k, 0.4, 0.022), (2110.0 * k, 0.15, 0.015)]),
        Clicar => {
            t.bate(0.0, 0.8, &[(430.0 * k, 0.5, 0.05), (905.0 * k, 0.36, 0.032), (1820.0 * k, 0.15, 0.018)]);
            t.bate(0.055, 0.7, &[(560.0 * k, 0.16, 0.035), (1310.0 * k, 0.12, 0.02)]);
        }
        AbrirPainel | FecharPainel => {
            let abre = e == AbrirPainel;
            t.sopra(0.0, 0.19, |x| (if abre { mistura(1100.0, 3000.0, x / 0.19) } else { mistura(2800.0, 900.0, x / 0.19) }, 0.9, 0.35 * sino(x / 0.19)));
            t.graos(0.0, 0.18, 7, (1800.0, 5200.0), 0.35);
            let (a, b) = if abre { (71.0, 74.0) } else { (74.0, 71.0) };
            t.nota(0.02, Inst::Marimba, a, 0.2, 0.55);
            t.nota(0.105, Inst::Marimba, b, 0.2, 0.7);
            t.bate(0.17, 1.6, &[(240.0 * k, 0.25, 0.05), (520.0 * k, 0.15, 0.03)]);
        }
        VirarPagina => {
            let dur = t.d.entre(0.24, 0.32);
            t.sopra(0.0, dur, |x| (curva(&[(0.0, 1500.0), (dur * 0.6, 4600.0), (dur, 2400.0)], x), 0.8, 0.45 * sino(x / dur).powi(2)));
            t.graos(0.0, dur, 16, (2200.0, 7500.0), 0.5);
            t.sopra(dur * 0.85, 0.07, |x| (420.0, 0.7, 0.5 * (-x / 0.018).exp()));
        }
        Erro => {
            // "Hm-hm", de boca fechada, com a cabeça dizendo não.
            let f = 215.0 * k;
            t.boca(0.0, 0.42, 1.25, |x| Boca {
                f0: f * if x < 0.2 { 1.12 } else { 0.92 } * (1.0 - 0.3 * (x % 0.21)),
                voz: 0.8 * sino((x % 0.21) / 0.165).powf(0.6),
                f: [300.0, 1000.0, 2300.0],
                nariz: 0.85,
                aspereza: 0.08,
                ..Default::default()
            });
            t.bate(0.0, 2.2, &[(196.0 * k, 0.12, 0.08), (440.0 * k, 0.05, 0.04)]);
            t.bate(0.21, 2.2, &[(165.0 * k, 0.12, 0.08), (370.0 * k, 0.05, 0.04)]);
        }
        DesejoNovo => {
            t.rolha(0.0, 380.0 * k, 900.0 * k, 0.055, 0.35);
            let (a, b) = [(74.0, 79.0), (71.0, 76.0), (76.0, 81.0)][v % 3];
            t.nota(0.06, Inst::Kalimba, a, 0.3, 0.75);
            t.nota(0.20, Inst::Kalimba, b, 0.3, 0.9);
            t.nota(0.23, Inst::Caixinha, b + 12.0, 0.3, 0.35);
        }
        DesejoAtendido => {
            let sobe: [f32; 4] = [[67.0, 71.0, 74.0, 79.0], [71.0, 74.0, 76.0, 83.0], [67.0, 74.0, 76.0, 79.0]][v % 3];
            for (i, n) in sobe.into_iter().enumerate() {
                t.nota(i as f32 * 0.088, Inst::Kalimba, n, 0.3, 0.7 + 0.08 * i as f32);
            }
            for (i, n) in [83.0, 86.0, 91.0].into_iter().enumerate() {
                t.nota(0.36 + i as f32 * 0.12, Inst::Caixinha, n, 0.3, 0.55 - 0.1 * i as f32);
            }
            t.nota(0.35, Inst::Triangulo, 2.0, 0.3, 0.16);
        }
        FeGanha => {
            let n = PENTA[3 + v % 5];
            t.nota(0.0, Inst::Kalimba, n, 0.3, 0.9);
            t.nota(0.045, Inst::Caixinha, n + 12.0, 0.3, 0.32);
        }
        Amanhece => {
            for (i, n) in [55.0, 62.0, 67.0, 71.0, 74.0].into_iter().enumerate() {
                t.nota(i as f32 * 0.13, Inst::Viola, n, 1.9, 0.6);
            }
            let canto: [(f32, f32, f32); 4] = if v.is_multiple_of(2) { [(0.72, 74.0, 0.32), (1.04, 71.0, 0.17), (1.21, 76.0, 0.42), (1.63, 74.0, 0.95)] } else { [(0.72, 71.0, 0.17), (0.89, 74.0, 0.32), (1.21, 79.0, 0.42), (1.63, 76.0, 0.95)] };
            for (x, n, dur) in canto {
                t.nota(x, Inst::Pifano, n, dur, 0.75);
            }
            t.nota(1.65, Inst::Kalimba, 79.0, 0.3, 0.5);
            t.nota(1.79, Inst::Kalimba, 83.0, 0.3, 0.45);
            passarinho(t, 2.15, 0.10);
        }
        Anoitece => {
            let desce: [f32; 5] = if v.is_multiple_of(2) { [79.0, 76.0, 74.0, 71.0, 67.0] } else { [76.0, 79.0, 74.0, 69.0, 67.0] };
            for (i, n) in desce.into_iter().enumerate() {
                let x = i as f32 * (0.26 + 0.03 * i as f32);
                t.nota(x, Inst::Kalimba, n, 0.3, 0.8 - 0.07 * i as f32);
                t.nota(x + 0.02, Inst::Caixinha, n + 12.0, 0.3, 0.22);
            }
            for (i, n) in [40.0, 47.0, 55.0, 59.0].into_iter().enumerate() {
                t.nota(0.05 + i as f32 * 0.17, Inst::Violao, n, 2.4, 0.55);
            }
            hu(t, 1.95, 0.20, 392.0, 0.10);
            hu(t, 2.28, 0.42, 392.0, 0.12);
        }
        Cutucar => {
            // Dedo no feltro: afunda, e a barriga devolve.
            let (f, w) = (235.0 * k, t.d.entre(15.0, 21.0));
            t.canta(0.0, 0.30, |x| (f * (1.0 - 0.34 * sino(x / 0.07) + 0.55 * degrau(0.05, 0.13, x)) * (1.0 + 0.07 * (TAU * w * x).sin() * degrau(0.09, 0.14, x)), 0.6 * degrau(0.0, 0.006, x) * ((-x / 0.06).exp() + 0.55 * degrau(0.05, 0.11, x) * (-x / 0.12).exp())));
            t.sopra(0.0, 0.06, |x| (480.0, 0.6, 0.5 * (-x / 0.012).exp()));
        }
        Pegar => {
            t.rolha(0.0, 330.0 * k, 980.0 * k, 0.06, 0.6);
            t.graos(0.0, 0.05, 3, (900.0, 2600.0), 0.15);
        }
        Soltar => {
            t.rolha(0.0, 640.0 * k, 185.0 * k, 0.10, 0.6);
            t.bate(0.085, 3.0, &[(118.0 * k, 0.45, 0.07), (230.0 * k, 0.15, 0.04)]);
        }
        Passo => passo(t, 0.0, k * if v.is_multiple_of(2) { 1.0 } else { 1.13 }, 1.0),
        Ronco => ronco(t, v, k),
        Bocejo => {
            let (f, dur) = (235.0 * k, t.d.entre(1.45, 1.75));
            // Uns sobem e escorregam, outros desafinam no meio.
            let melodia: &[(f32, f32)] = [&[(0.0, 0.95), (0.18, 1.45), (0.42, 1.30), (1.0, 0.56)][..], &[(0.0, 0.80), (0.32, 1.60), (0.55, 1.15), (1.0, 0.50)], &[(0.0, 1.0), (0.14, 1.28), (0.32, 1.08), (0.48, 1.52), (1.0, 0.60)]][v % 3];
            t.sopra(0.0, 0.50, |x| (mistura(650.0, 1500.0, x / 0.5), 1.3, 0.30 * sino(x / 0.5)));
            t.boca(0.36, dur, 1.22, |x| {
                let y = x / dur;
                Boca {
                    f0: f * curva(melodia, y),
                    voz: 0.55 * curva(&[(0.0, 0.0), (0.12, 0.8), (0.4, 1.0), (0.8, 0.5), (1.0, 0.0)], y),
                    sopro: 0.55 * curva(&[(0.0, 0.8), (0.3, 0.4), (0.8, 0.9), (1.0, 0.0)], y),
                    f: if y < 0.5 { entre_vogais(VA_FRACO, VA, degrau(0.0, 0.2, y)) } else { entre_vogais(VA, VU, degrau(0.5, 0.95, y)) },
                    nariz: 0.7 * degrau(0.82, 0.98, y),
                    aspereza: 0.05 + 0.25 * degrau(0.6, 1.0, y),
                    ..Default::default()
                }
            });
            // Nham, nham.
            t.rolha(0.45 + dur, 420.0, 260.0, 0.03, 0.12);
            t.rolha(0.64 + dur, 380.0, 240.0, 0.03, 0.09);
        }
        Susto => {
            let (f, vogais) = (330.0 * k, [(VU, VI), (VO, VI), (VI, VI), (VU, VE)][v % 4]);
            t.boca(0.0, 0.34, 1.32, |x| Boca {
                f0: f * curva(&[(0.0, 1.0), (0.10, 1.95), (0.34, 1.25)], x),
                voz: 1.0 * degrau(0.0, 0.02, x) * degrau(0.34, 0.14, x),
                sopro: 0.3 * degrau(0.34, 0.1, x),
                f: entre_vogais(vogais.0, vogais.1, degrau(0.04, 0.13, x)),
                ..Default::default()
            });
        }
        Resmungo => {
            // Reclama de boca fechada, em três ou quatro soluços graves, e bufa.
            let (f, n) = (148.0 * k, 3 + v % 2);
            let p = t.d.entre(0.17, 0.21);
            t.boca(0.0, p * n as f32, 1.15, |x| {
                let (i, y) = ((x / p).floor(), (x / p).fract());
                Boca {
                    f0: f * [1.0, 1.22, 0.94, 0.8][i as usize % 4] * (1.06 - 0.16 * y),
                    voz: sino(y * 1.08).powf(0.55),
                    f: entre_vogais([330.0, 780.0, 2300.0], [420.0, 1150.0, 2300.0], sino(y)),
                    nariz: 0.72 - 0.35 * sino(y),
                    aspereza: 0.45,
                    ..Default::default()
                }
            });
            t.sopra(p * n as f32, 0.22, |x| (820.0, 0.9, 0.22 * degrau(0.0, 0.02, x) * (-x / 0.06).exp()));
        }
        Risada => {
            let (f, n, p) = (318.0 * k, 4 + v % 3, t.d.entre(0.145, 0.175));
            let vogal = [VE_ABERTO, VA, VI, VO_ABERTO][v % 4];
            risos(t, 0.0, n, p, 1.26, vogal, 0.0, |i, y| f * (1.12 - 0.055 * i) * (1.10 - 0.22 * y));
        }
        Assobio => {
            let canto: &[(f32, f32)] = [&[(86.0, 0.17), (83.0, 0.13), (88.0, 0.30), (86.0, 0.44)][..], &[(83.0, 0.14), (86.0, 0.14), (91.0, 0.30), (88.0, 0.14), (86.0, 0.40)], &[(84.0, 0.14), (84.0, 0.14), (83.0, 0.15), (81.0, 0.15), (83.0, 0.42)]][v % 3];
            let (mut x, mut de) = (0.0, 0.0);
            for &(n, dur) in canto {
                t.ligada(x, Inst::Assobio, n, dur - 0.015, 0.85, if (de - n).abs() > 0.5 { de } else { 0.0 });
                x += dur;
                de = n;
            }
        }
        Espirro => {
            let f = 285.0 * k;
            // "A... a...", com o suspense de cada um.
            let (antes, estoura): (&[(f32, f32, f32)], f32) = [(&[(0.0, 0.20, 1.22), (0.33, 0.27, 1.55)][..], 0.74), (&[(0.0, 0.42, 1.60)], 0.62), (&[(0.0, 0.14, 1.12), (0.22, 0.14, 1.28), (0.46, 0.26, 1.62)], 0.98)][v % 3];
            for &(x, dur, sobe) in antes {
                t.boca(x, dur, 1.28, |y| Boca { f0: f * mistura(1.0, sobe, y / dur), voz: 0.42 * sino(y / dur), sopro: 0.7 * sino(y / dur), f: VA_FRACO, ..Default::default() });
            }
            // "...TCHIM!"
            t.boca(estoura, 0.40, 1.28, |x| Boca {
                f0: f * curva(&[(0.0, 2.1), (0.10, 1.9), (0.40, 1.05)], x),
                voz: 0.8 * degrau(0.05, 0.085, x) * degrau(0.40, 0.16, x),
                sopro: 0.3 * degrau(0.40, 0.1, x),
                chiado: 0.75 * degrau(0.0, 0.004, x) * (0.2 + 0.8 * (-x / 0.035).exp()) * degrau(0.12, 0.05, x),
                chiado_hz: 3900.0,
                f: VI,
                nariz: 0.5 * degrau(0.16, 0.26, x),
                ..Default::default()
            });
        }
        Machado => {
            t.bate(0.0, 0.5, &[(172.0 * k, 0.6, 0.09), (318.0 * k, 0.55, 0.075), (640.0 * k, 0.55, 0.05), (1180.0 * k, 0.42, 0.034), (2350.0 * k, 0.2, 0.018)]);
            t.sopra(0.0, 0.07, |x| (2300.0 * k, 0.8, 0.7 * (-x / 0.010).exp()));
            // Lascas voltando ao chão.
            for i in 0..v % 3 {
                let (x, f) = (0.13 + 0.07 * i as f32 + t.d.f() * 0.05, t.d.entre(1100.0, 1900.0));
                t.bate(x, 0.5, &[(f, 0.10, 0.022), (f * 1.83, 0.06, 0.015)]);
            }
        }
        Serra => {
            for (i, x) in [0.0, 0.34].into_iter().enumerate() {
                let (dur, dentes, hz) = (0.29, t.d.entre(78.0, 96.0), [1500.0, 1950.0][i] * k);
                t.sopra(x, dur, |y| (hz * (0.85 + 0.4 * y / dur), 1.2, 0.5 * sino(y / dur).powf(0.7) * (0.25 + 0.75 * (1.0 - (y * dentes).fract()).powi(2))));
                t.sopra(x, dur, |y| (330.0 * k, 3.0, 0.20 * sino(y / dur) * (0.4 + 0.6 * (1.0 - (y * dentes).fract()))));
            }
        }
        Cavar => {
            t.sopra(0.0, 0.17, |x| (mistura(800.0, 2100.0, x / 0.17) * k, 0.8, 0.55 * degrau(0.0, 0.03, x) * degrau(0.17, 0.07, x)));
            t.graos(0.0, 0.15, 8, (700.0, 2600.0), 0.5);
            t.bate(0.10, 4.5, &[(92.0 * k, 0.8, 0.09), (165.0 * k, 0.35, 0.06)]);
            t.graos(0.24, 0.24, 9, (900.0, 3600.0), 0.28);
        }
        Colher => {
            t.graos(0.0, 0.13, 8, (2200.0, 6200.0), 0.35);
            t.rolha(0.09, 360.0 * k, 760.0 * k, 0.045, 0.5);
        }
        Martelo => {
            t.bate(0.0, 0.6, &[(415.0 * k, 0.5, 0.055), (930.0 * k, 0.46, 0.045), (1640.0 * k, 0.3, 0.03), (2790.0 * k, 0.14, 0.018), (210.0 * k, 0.35, 0.05)]);
            t.bate(0.0, 0.3, &[(3950.0 * k, 0.025, 0.07)]);
        }
        Largar => {
            let mut x = 0.0;
            for i in 0..3 + v % 2 {
                let f = t.d.entre(175.0, 330.0);
                t.toco(x, f, 1.0 / (1.0 + 0.5 * i as f32));
                x += t.d.entre(0.045, 0.12);
            }
            t.graos(0.02, 0.2, 5, (500.0, 1800.0), 0.15);
        }
        Tilintar => {
            let mut x = 0.0;
            for i in 0..3 + v % 3 {
                let f = t.d.entre(1900.0, 3300.0);
                t.bate(x, 0.35, &[(f, 0.2 / (1.0 + 0.4 * i as f32), 0.20), (f * 2.71, 0.06, 0.12), (f * 0.52, 0.05, 0.09)]);
                x += t.d.entre(0.04, 0.13);
            }
        }
        Fogueira => {
            t.sopra(0.0, 1.2, |x| (mistura(170.0, 460.0, sino(x / 1.2)), 0.6, 0.6 * sino((x / 1.2).powf(0.6)).powf(1.4)));
            for _ in 0..9 {
                let (x, f) = (t.d.f() * 1.05, t.d.entre(0.15, 0.6));
                t.nota(x, Inst::Fogo, 0.0, 0.2, f);
            }
        }
        ObraPronta => {
            let (a, b) = [(74.0, 74.0), (71.0, 74.0)][v % 2];
            t.nota(0.0, Inst::Sanfona, a, 0.10, 0.8);
            t.nota(0.15, Inst::Sanfona, b, 0.10, 0.85);
            for n in [59.0, 67.0, 71.0, 74.0, 79.0] {
                t.nota(0.30, Inst::Sanfona, n, 0.62, if n > 78.0 { 0.9 } else { 0.55 });
            }
            t.nota(0.0, Inst::Marimba, a, 0.2, 0.8);
            t.nota(0.15, Inst::Marimba, b, 0.2, 0.8);
            t.nota(0.30, Inst::Marimba, 79.0, 0.2, 0.9);
            t.nota(0.30, Inst::Zabumba, 2.0, 0.2, 0.8);
            t.nota(0.31, Inst::Triangulo, 2.0, 0.2, 0.22);
            t.nota(0.31, Inst::Palmas, 2.0, 0.2, 0.5);
            t.nota(0.62, Inst::Palmas, 0.0, 0.2, 0.4);
            t.nota(0.77, Inst::Palmas, 0.0, 0.2, 0.45);
        }
        GanhaLenha => {
            let f = 260.0 * k;
            t.toco(0.0, f, 0.35);
            t.toco(0.06, f * 1.27, 0.28);
            t.nota(0.05, Inst::Marimba, PENTA[1 + v % 4], 0.3, 0.9);
        }
        GanhaCogumelo => {
            t.rolha(0.0, 300.0 * k, 640.0 * k, 0.05, 0.25);
            t.nota(0.035, Inst::Kalimba, PENTA[2 + v % 4], 0.3, 0.9);
        }
        GanhaTralha => {
            for i in 0..3 {
                let (x, f) = (i as f32 * 0.045, t.d.entre(1700.0, 2900.0));
                t.bate(x, 0.4, &[(f, 0.05, 0.07), (f * 2.3, 0.025, 0.05), (f * 0.41, 0.06, 0.05)]);
            }
            t.nota(0.05, Inst::Pizz, PENTA[3 + v % 4], 0.3, 0.9);
        }
        GanhaLume => {
            let brilha: [f32; 3] = [[79.0, 83.0, 86.0], [81.0, 86.0, 88.0], [83.0, 86.0, 91.0], [86.0, 83.0, 88.0]][v % 4];
            for (i, n) in brilha.into_iter().enumerate() {
                t.nota(i as f32 * 0.075, Inst::Caixinha, n, 0.3, 0.8 - 0.18 * i as f32);
            }
            t.sopra(0.0, 0.4, |x| (5200.0, 1.5, 0.035 * sino(x / 0.4)));
        }
        LadraoRisada => {
            let (f, n) = (505.0 * k, 7 + v % 3);
            let m = n as f32;
            risos(t, 0.0, n, t.d.clone().entre(0.088, 0.104), 1.46, VI, 0.35, |i, y| f * (1.0 + 0.22 * sino(i / m)) * (1.12 - 0.25 * y));
        }
        LadraoFoge => {
            for i in 0..13 {
                let x = i as f32 * (0.074 + 0.0006 * i as f32);
                passo(t, x, 1.5 * k * if i % 2 == 0 { 1.0 } else { 1.14 }, 0.8 * (-(i as f32) / 6.0).exp());
            }
            // "Fiuuu": some na esquina.
            t.canta(0.12, 0.62, |x| (mistura(1650.0, 520.0, degrau(0.05, 0.62, x)) * k, 0.10 * sino(x / 0.62)));
            t.sopra(0.12, 0.62, |x| (mistura(1650.0, 520.0, degrau(0.05, 0.62, x)) * k, 7.0, 0.10 * sino(x / 0.62)));
        }
        LadraoRouba => {
            t.sopra(0.0, 0.14, |x| (mistura(700.0, 3300.0, (x / 0.14).powi(2)), 1.4, 0.4 * sino(x / 0.14)));
            for (i, n) in [64.0, 67.0, 71.0, 76.0].into_iter().enumerate() {
                t.nota(0.02 + 0.042 * i as f32, Inst::Pizz, n + [0.0, 2.0, -2.0][v % 3], 0.2, 0.75);
            }
            let f = 520.0 * k;
            risos(t, 0.30, 3, 0.10, 1.46, VI, 0.35, |i, y| f * (1.0 + 0.08 * i) * (1.1 - 0.2 * y));
        }
        Alarme => {
            for i in 0..16 {
                t.nota(i as f32 * 0.058, Inst::Triangulo, 0.0, 0.1, 0.35 + 0.03 * i as f32);
            }
            t.nota(0.93, Inst::Triangulo, 2.0, 0.6, 0.6);
            let par: [f32; 2] = if v.is_multiple_of(2) { [79.0, 74.0] } else { [76.0, 83.0] };
            for i in 0..6 {
                let f = hz(par[i % 2]);
                t.bate(i as f32 * 0.165, 0.8, &[(f, 0.5, 0.24), (f * 2.74, 0.12, 0.10), (f * 5.1, 0.04, 0.05), (f * 0.5, 0.10, 0.08)]);
            }
        }
        Estilingue => {
            t.range(0.0, 0.16, |x| mistura(38.0, 85.0, x / 0.16), &[(720.0 * k, 0.12, 0.02), (1350.0 * k, 0.08, 0.014)]);
            let f = 285.0 * k;
            t.canta(0.17, 0.42, |x| (f * (1.0 + 0.45 * (-x / 0.02).exp()) * (1.0 + 0.13 * (TAU * 15.0 * x).sin() * (-x / 0.16).exp()), 0.55 * degrau(0.0, 0.003, x) * (-x / 0.10).exp()));
            t.sopra(0.17, 0.22, |x| (mistura(2600.0, 900.0, x / 0.22), 1.6, 0.30 * sino((x / 0.22).sqrt())));
        }
        Acerto => {
            // Coco oco, e o galo que sobe na testa.
            t.bate(0.0, 1.1, &[(515.0 * k, 0.6, 0.075), (1140.0 * k, 0.36, 0.045), (1980.0 * k, 0.1, 0.02), (240.0 * k, 0.2, 0.05)]);
            t.canta(0.07, 0.26, |x| (mistura(250.0, 560.0, (x / 0.26).sqrt()) * k * (1.0 + 0.06 * (TAU * 24.0 * x).sin()), 0.09 * sino(x / 0.26)));
        }
        Coruja => {
            let f = 388.0 * k;
            hu(t, 0.0, 0.17, f, 0.45);
            if !v.is_multiple_of(3) {
                hu(t, 0.30, 0.15, f, 0.4);
            }
            hu(t, 0.52, 0.52, f, 0.6);
        }
        Sapo => {
            let f = 66.0 * k;
            for i in 0..2 + v % 2 {
                let dur = 0.17 + 0.05 * (v % 2) as f32;
                t.boca(i as f32 * 0.30, dur, 1.2, |x| Boca {
                    f0: f * mistura(0.85, 1.35, x / dur),
                    voz: sino((x / dur).powf(0.7)).powf(0.8),
                    f: entre_vogais([420.0, 980.0, 2300.0], [610.0, 1420.0, 2500.0], x / dur),
                    aspereza: 0.35,
                    ..Default::default()
                });
            }
        }
        Moinho => {
            t.sopra(0.0, 1.7, |x| (mistura(260.0, 420.0, sino(x / 1.7)), 0.8, 0.16 * sino(x / 1.7)));
            let modos = [(395.0 * k, 0.32, 0.035), (760.0 * k, 0.36, 0.028), (1310.0 * k, 0.2, 0.018), (2250.0 * k, 0.05, 0.01)];
            t.range(0.1, 0.55, |x| curva(&[(0.0, 24.0), (0.3, 58.0), (0.55, 36.0)], x), &modos);
            t.range(0.92, 0.5, |x| curva(&[(0.0, 30.0), (0.25, 50.0), (0.5, 22.0)], x), &modos);
            t.toco(0.74, 170.0 * k, 0.28);
        }
        PortaAbre => {
            t.bate(0.0, 0.5, &[(690.0 * k, 0.16, 0.03), (1850.0 * k, 0.10, 0.02), (3050.0 * k, 0.04, 0.014)]);
            t.range(0.07, 0.52, |x| curva(&[(0.0, 42.0), (0.3, 118.0), (0.52, 84.0)], x) * k, &[(470.0 * k, 0.3, 0.03), (905.0 * k, 0.34, 0.022), (1460.0 * k, 0.2, 0.015), (2380.0 * k, 0.07, 0.01)]);
        }
        PortaFecha => {
            t.range(0.0, 0.2, |x| mistura(105.0, 58.0, x / 0.2) * k, &[(470.0 * k, 0.12, 0.03), (905.0 * k, 0.12, 0.022), (1460.0 * k, 0.06, 0.015)]);
            t.bate(0.21, 3.2, &[(104.0 * k, 0.8, 0.09), (188.0 * k, 0.5, 0.07), (410.0 * k, 0.2, 0.04)]);
            t.bate(0.255, 0.5, &[(760.0 * k, 0.14, 0.03), (2050.0 * k, 0.07, 0.02)]);
        }
        Barril => {
            for (i, x) in [0.0, 0.17, 0.31, 0.42].into_iter().enumerate().take(2 + v % 3) {
                let q = k * if i % 2 == 0 { 1.0 } else { 1.09 };
                let a = 1.0 / (1.0 + 0.7 * i as f32);
                t.bate(x, 1.2, &[(131.0 * q, 0.7 * a, 0.17), (209.0 * q, 0.6 * a, 0.12), (357.0 * q, 0.34 * a, 0.08), (612.0 * q, 0.18 * a, 0.05), (1090.0 * q, 0.06 * a, 0.025)]);
            }
        }
        Moita => {
            t.graos(0.0, 0.40, 26, (1700.0, 6800.0), 0.5);
            t.graos(0.05, 0.3, 6, (600.0, 1400.0), 0.25);
            let (x, f) = (t.d.entre(0.08, 0.3), t.d.entre(1900.0, 2900.0));
            t.bate(x, 0.3, &[(f, 0.07, 0.012), (f * 0.6, 0.05, 0.014)]);
        }
        Nascimento => {
            t.rolha(0.0, 210.0, 720.0, 0.09, 0.5);
            for (i, n) in [79.0, 83.0, 86.0, 91.0, 88.0, 91.0].into_iter().enumerate() {
                t.nota(0.14 + 0.13 * i as f32, Inst::Caixinha, n, 0.3, 0.55);
            }
            for (i, n) in [55.0, 62.0, 67.0, 71.0].into_iter().enumerate() {
                t.nota(0.14 + 0.07 * i as f32, Inst::Violao, n, 1.8, 0.5);
            }
            // O primeiro "uê?" da vida.
            let f = [470.0, 520.0][v % 2];
            t.boca(1.12, 0.46, 1.52, |x| Boca {
                f0: f * curva(&[(0.0, 0.92), (0.16, 1.0), (0.46, 1.42)], x),
                voz: 0.42 * sino((x / 0.46).powf(0.7)).powf(0.7),
                sopro: 0.25 * sino(x / 0.46),
                f: entre_vogais(VU, VE, degrau(0.10, 0.26, x)),
                ..Default::default()
            });
            t.nota(1.70, Inst::Kalimba, 79.0, 0.3, 0.7);
            t.nota(1.70, Inst::Kalimba, 71.0, 0.3, 0.5);
        }
        Despedida => {
            // Cadência plagal: dó, sol com si no baixo, dó, sol. Volta para casa sem pressa.
            let base: [(f32, &[f32]); 4] = [(0.0, &[48.0, 55.0, 64.0]), (1.08, &[47.0, 55.0, 62.0]), (2.16, &[45.0, 52.0, 60.0]), (3.30, &[43.0, 50.0, 59.0, 67.0])];
            for (x, notas) in base {
                for (i, n) in notas.iter().enumerate() {
                    t.nota(x + 0.17 * i as f32, Inst::Violao, *n, if x > 3.0 { 2.0 } else { 1.0 }, 0.6);
                }
            }
            let canto: &[(f32, f32, f32)] = if v.is_multiple_of(2) {
                &[(0.0, 76.0, 0.72), (0.74, 79.0, 0.32), (1.08, 74.0, 1.0), (2.16, 72.0, 0.5), (2.68, 74.0, 0.25), (2.95, 72.0, 0.33), (3.30, 71.0, 1.5)]
            } else {
                &[(0.0, 79.0, 0.72), (0.74, 76.0, 0.32), (1.08, 74.0, 1.0), (2.16, 76.0, 0.5), (2.68, 74.0, 0.25), (2.95, 72.0, 0.33), (3.30, 74.0, 1.5)]
            };
            for &(x, n, dur) in canto {
                t.nota(x, Inst::Pifano, n, dur, 0.6);
                t.nota(x, Inst::Kalimba, n, 0.3, 0.45);
            }
            t.nota(3.64, Inst::Caixinha, 83.0, 0.3, 0.35);
            t.nota(3.98, Inst::Caixinha, 91.0, 0.3, 0.25);
        }
        Aniversario => {
            // "Mais um ano, mais um sono, e um pedaço de bolo!"
            let p = 0.165;
            let canto: &[(f32, f32, f32)] = if v.is_multiple_of(2) {
                &[(0.0, 74.0, 1.0), (1.0, 74.0, 1.0), (2.0, 76.0, 1.0), (3.0, 74.0, 2.6), (6.0, 76.0, 1.0), (7.0, 76.0, 1.0), (8.0, 79.0, 1.0), (9.0, 76.0, 2.6), (12.0, 74.0, 1.0), (13.0, 76.0, 1.0), (14.0, 78.0, 1.0), (15.0, 81.0, 1.0), (16.0, 79.0, 4.0)]
            } else {
                &[(0.0, 71.0, 1.0), (1.0, 74.0, 1.0), (2.0, 74.0, 1.0), (3.0, 71.0, 2.6), (6.0, 72.0, 1.0), (7.0, 76.0, 1.0), (8.0, 76.0, 1.0), (9.0, 72.0, 2.6), (12.0, 74.0, 1.0), (13.0, 72.0, 1.0), (14.0, 69.0, 1.0), (15.0, 78.0, 1.0), (16.0, 79.0, 4.0)]
            };
            for &(x, n, dur) in canto {
                t.nota(x * p, Inst::Sanfona, n, dur * p * 0.9, 0.85);
                t.nota(x * p, Inst::Marimba, n, 0.2, 0.7);
            }
            for (x, notas) in [(0.0, [55.0, 62.0, 67.0]), (6.0, [48.0, 60.0, 67.0]), (12.0, [50.0, 60.0, 66.0]), (16.0, [55.0, 62.0, 71.0])] {
                for (i, n) in notas.into_iter().enumerate() {
                    t.nota(x * p + 0.012 * i as f32, Inst::Violao, n, 0.7, 0.7);
                }
                t.nota(x * p, Inst::Zabumba, 2.0, 0.2, 0.7);
            }
            for x in [4.0, 10.0, 16.0, 18.0, 19.0, 20.0] {
                t.nota(x * p, Inst::Palmas, 0.0, 0.2, 0.55);
            }
            t.nota(16.0 * p, Inst::Coro, 74.0, 0.55, 0.6);
            t.nota(16.0 * p, Inst::Coro, 79.0, 0.55, 0.6);
        }
        Achou => {
            let sobe: [f32; 3] = [[74.0, 79.0, 83.0], [71.0, 76.0, 79.0], [79.0, 83.0, 86.0]][v % 3];
            for (i, n) in sobe.into_iter().enumerate() {
                t.nota(0.06 * i as f32, Inst::Pizz, n, 0.2, 0.8);
                t.nota(0.06 * i as f32, Inst::Kalimba, n, 0.2, 0.5);
            }
            t.nota(0.20, Inst::Caixinha, sobe[2] + 8.0 - (sobe[2] + 8.0 - 91.0).max(0.0), 0.3, 0.45);
            // "A-há!"
            let f = 300.0 * k;
            t.boca(0.10, 0.44, 1.3, |x| {
                let segunda = x > 0.15;
                let y = if segunda { (x - 0.15) / 0.29 } else { x / 0.13 };
                Boca {
                    f0: f * if segunda { curva(&[(0.0, 1.35), (0.3, 1.75), (1.0, 1.15)], y) } else { 1.0 },
                    voz: if segunda { 0.95 } else { 0.55 } * sino(y).powf(0.6) * degrau(0.0, 0.25, y),
                    sopro: if segunda { 0.7 * degrau(0.35, 0.0, y) + 0.12 } else { 0.2 } * degrau(1.0, 0.8, y),
                    f: VA,
                    ..Default::default()
                }
            });
        }
        Paulada => {
            // Vassoura em meia velha, como quem bate tapete: o baque, o ar que sai e o pó.
            t.bate(0.0, 2.6, &[(128.0 * k, 0.8, 0.07), (236.0 * k, 0.45, 0.05), (505.0 * k, 0.22, 0.03), (1130.0 * k, 0.08, 0.016)]);
            t.sopra(0.0, 0.14, |x| (mistura(1700.0, 480.0, (x / 0.06).min(1.0)) * k, 0.7, 0.9 * degrau(0.0, 0.003, x) * (-x / 0.024).exp()));
            t.graos(0.05, 0.18, 5, (1200.0, 4200.0), 0.10);
            // "Ai!" Nem toda pancada pega em cheio.
            if v % 5 > 2 {
                let f = 540.0 * k;
                t.boca(0.05, 0.24, 1.46, |x| Boca {
                    f0: f * curva(&[(0.0, 1.25), (0.07, 1.6), (0.24, 0.95)], x),
                    voz: 0.5 * sino((x / 0.24).powf(0.6)),
                    sopro: 0.15 * sino(x / 0.24),
                    f: entre_vogais(VA, VI, degrau(0.08, 0.16, x)),
                    ..Default::default()
                });
            }
        }
        Gasolina => {
            // O galão engasga, "glub, glub", e o jorro estala no feltro.
            for i in 0..3 {
                let (x, f) = (0.02 + 0.16 * i as f32 + t.d.f() * 0.04, t.d.entre(150.0, 195.0) * k);
                t.rolha(x, f, f * 2.1, 0.055, 0.5);
            }
            t.sopra(0.10, 0.66, |x| (mistura(2600.0, 1100.0, x / 0.66) * k, 0.7, 0.34 * degrau(0.0, 0.09, x) * degrau(0.66, 0.32, x)));
            t.graos(0.20, 0.62, 24, (700.0, 3800.0), 0.34);
            for i in 0..2 + v % 2 {
                let (x, f) = (0.80 + 0.12 * i as f32 + t.d.f() * 0.05, t.d.entre(820.0, 1150.0) * k);
                t.rolha(x, f, f * 1.8, 0.03, 0.12);
            }
        }
        Roer => {
            // Mandíbula na madeira: mordidas secas, cada vez mais depressa, e o farelo caindo.
            let mut x = 0.0;
            for i in 0..4 + v % 3 {
                let f = t.d.entre(620.0, 980.0) * k;
                t.range(x, 0.05, |_| 150.0, &[(f, 0.30, 0.012), (f * 2.1, 0.20, 0.008), (f * 4.3, 0.08, 0.005)]);
                t.sopra(x, 0.035, |y| (2600.0 * k, 0.9, 0.35 * (-y / 0.008).exp()));
                x += t.d.entre(0.075, 0.12) * (1.0 - 0.06 * i as f32);
            }
            t.graos(0.05, x, 6, (2400.0, 6400.0), 0.12);
        }
        Zumbido => {
            // As asas pegam giro, o besouro sobe e leva o zumbido embora.
            let (f, dur) = (96.0 * k, t.d.entre(1.1, 1.4));
            let volta = |x: f32| f * curva(&[(0.0, 0.55), (0.12, 1.0), (dur * 0.5, 1.12), (dur, 1.5)], x) * (1.0 + 0.03 * (TAU * 9.0 * x).sin());
            let some = |x: f32| degrau(0.0, 0.08, x) * degrau(dur, dur * 0.35, x);
            for (h, g) in [(1.0, 0.20), (2.0, 0.17), (3.0, 0.11), (4.0, 0.065), (6.0, 0.03)] {
                t.canta(0.0, dur, |x| (volta(x) * h, g * some(x)));
            }
            t.sopra(0.0, dur, |x| (volta(x) * 9.0, 1.2, 0.10 * some(x)));
        }
        Vassoura => {
            // Palha na neve: vai comprido, volta curto.
            for (x, dur, g) in [(0.0, 0.24, 1.0), (0.30, 0.15, 0.55)] {
                t.sopra(x, dur, |y| (mistura(2100.0, 4300.0, y / dur) * k, 0.7, 0.4 * g * sino((y / dur).powf(0.7))));
                t.graos(x, dur, 14, (2600.0, 7200.0), 0.35 * g);
            }
        }
        Borbulha => {
            // Caldo grosso: bolhas que estufam e arrebentam, sem pressa.
            for i in 0..3 + v % 3 {
                let (x, f, sobe, g) = (0.17 * i as f32 + t.d.f() * 0.10, t.d.entre(170.0, 330.0) * k, t.d.entre(1.7, 2.3), t.d.entre(0.2, 0.5));
                t.rolha(x, f, f * sobe, 0.06, g);
            }
            t.sopra(0.0, 0.8, |x| (520.0 * k, 0.7, 0.10 * sino(x / 0.8)));
        }
        SopaPronta => {
            // A colher bate na beira da panela, e quem provou faz "hmmm".
            for x in [0.0, 0.15] {
                t.bate(x, 0.5, &[(880.0 * k, 0.26, 0.26), (2370.0 * k, 0.12, 0.17), (4150.0 * k, 0.05, 0.09)]);
            }
            let sobe: [f32; 3] = [[67.0, 74.0, 79.0], [71.0, 74.0, 83.0], [67.0, 71.0, 76.0]][v % 3];
            for (i, n) in sobe.into_iter().enumerate() {
                t.nota(0.32 + 0.09 * i as f32, Inst::Kalimba, n, 0.3, 0.8);
            }
            let f = 210.0 * k;
            t.boca(0.62, 0.62, 1.2, |x| Boca {
                f0: f * curva(&[(0.0, 1.0), (0.22, 1.42), (0.62, 0.92)], x),
                voz: 0.75 * sino((x / 0.62).powf(0.7)).powf(0.7),
                f: [310.0, 1050.0, 2300.0],
                nariz: 0.9,
                aspereza: 0.06,
                ..Default::default()
            });
        }
        Quebra => {
            // Estala, racha e desaba em tocos.
            t.sopra(0.0, 0.12, |x| (1900.0 * k, 0.6, 0.9 * (-x / 0.022).exp()));
            t.bate(0.0, 1.0, &[(150.0 * k, 0.8, 0.12), (290.0 * k, 0.6, 0.08), (710.0 * k, 0.35, 0.04)]);
            t.range(0.05, 0.22, |x| mistura(160.0, 60.0, x / 0.22), &[(520.0 * k, 0.30, 0.02), (1180.0 * k, 0.20, 0.014)]);
            let mut x = 0.16;
            for i in 0..5 + v % 3 {
                let f = t.d.entre(150.0, 420.0);
                t.toco(x, f, 0.9 / (1.0 + 0.25 * i as f32));
                x += t.d.entre(0.05, 0.13);
            }
            t.graos(0.1, 0.7, 18, (600.0, 3600.0), 0.3);
        }
        Pincelada => {
            // Cerda molhada na madeira, ida e volta.
            for (x, dur, de, ate) in [(0.0, 0.19, 900.0, 2300.0), (0.23, 0.16, 2100.0, 1000.0)] {
                t.sopra(x, dur, |y| (mistura(de, ate, y / dur) * k, 0.9, 0.5 * sino((y / dur).powf(0.8))));
                t.graos(x, dur, 6, (1400.0, 3800.0), 0.2);
            }
            t.rolha(0.40, 520.0 * k, 900.0 * k, 0.03, 0.14);
        }
    }
}

/// Passinho de bota de feltro na terra: calcanhar, ponta e uma folha.
fn passo(t: &mut Tela, x: f32, k: f32, v: f32) {
    let (f, gira) = (t.d.entre(98.0, 124.0) * k, t.d.entre(0.022, 0.034));
    t.bate(x, 5.0, &[(f, 0.7 * v, 0.05), (f * 2.3, 0.25 * v, 0.03)]);
    t.sopra(x, 0.05, |y| (640.0 * k, 0.6, 0.22 * v * degrau(0.0, 0.004, y) * (-y / 0.012).exp()));
    t.sopra(x + gira, 0.06, |y| (1250.0 * k, 0.7, 0.14 * v * degrau(0.0, 0.006, y) * (-y / 0.014).exp()));
    t.graos(x, 0.07, 3, (1500.0, 4200.0), 0.16 * v);
}

/// Pio de coruja: sopro redondo, quase flauta.
fn hu(t: &mut Tela, x: f32, dur: f32, f: f32, v: f32) {
    let nota = |y: f32| f * (0.94 + 0.08 * sino(y / dur * 0.8));
    t.canta(x, dur, |y| (nota(y), v * sino(y / dur).powf(0.6)));
    t.sopra(x, dur, |y| (nota(y), 3.5, 0.30 * v * sino(y / dur).powf(0.6)));
}

/// Duas ou três notinhas de passarinho, longe.
fn passarinho(t: &mut Tela, x: f32, v: f32) {
    for i in 0..3 {
        let f = t.d.entre(2500.0, 3300.0);
        t.canta(x + 0.15 * i as f32, 0.10, |y| (f * (1.0 + 0.16 * sino(y / 0.10)), v * sino(y / 0.10)));
    }
}

/// Risada: `n` sopros com voz, um a cada `p` segundos. `f0` recebe (qual, 0..1 dentro dele).
#[allow(clippy::too_many_arguments)]
fn risos(t: &mut Tela, x: f32, n: usize, p: f32, escala: f32, vogal: [f32; 3], nasal: f32, f0: impl Fn(f32, f32) -> f32) {
    let total = n as f32;
    t.boca(x, p * total, escala, |x| {
        // Quem ri vai se afobando.
        let u = x / p * (0.88 + 0.12 * x / (p * total));
        let (i, y) = (u.floor().min(total - 1.0), u.fract());
        // "H" no começo de cada sílaba, voz logo depois, e o fôlego vai acabando.
        let cai = 1.0 - 0.45 * i / total;
        Boca {
            f0: f0(i, y),
            voz: 0.65 * cai * degrau(0.10, 0.28, y) * degrau(0.86, 0.50, y),
            sopro: cai * (0.8 * degrau(0.0, 0.08, y) * degrau(0.42, 0.18, y) + 0.12 * degrau(0.9, 0.5, y)),
            f: entre_vogais(vogal, VA_FRACO, 0.35 * y),
            nariz: nasal,
            ..Default::default()
        }
    });
}

/// Ronco de gnomo: puxa o ar com o céu da boca batendo, para um instante, e solta num assobio que sobe e cai.
fn ronco(t: &mut Tela, v: usize, k: f32) {
    // Do velho de barriga ao caçula.
    let k = k * [1.0, 0.86, 1.05, 0.78, 1.3][v % 5];
    let (puxa, pausa, solta) = (t.d.entre(0.95, 1.2), t.d.entre(0.10, 0.2), t.d.entre(0.95, 1.2));
    let ritmo = t.d.entre(27.0, 34.0) * k.sqrt();
    let mut seco = vec![0.0f32; (puxa * TAXA) as usize];
    let (mut fase, mut forca, mut erro) = (0.0, 1.0, 1.0);
    let mut ar = Polo::novo(3800.0, TAXA);
    for (i, o) in seco.iter_mut().enumerate() {
        let x = i as f32 / TAXA / puxa;
        fase += ritmo * erro * (0.82 + 0.45 * x) / TAXA;
        if fase >= 1.0 {
            fase -= 1.0;
            erro = t.d.entre(0.84, 1.2);
            forca = t.d.entre(0.55, 1.0);
        }
        // Cada batida: o palato abre de uma vez e o ar passa raspando.
        let abre = degrau(0.0, 0.05, fase) * (-fase * 4.5).exp();
        let cresce = degrau(0.0, 0.75, x).powf(0.8) * degrau(1.0, 0.93, x);
        *o = ar.baixa(t.d.mm(1.0) * 0.9 + 0.8 * degrau(0.0, 0.1, fase) * (1.0 - fase)) * (abre * forca + 0.035) * cresce;
    }
    let mut s = vec![0.0; seco.len()];
    for (hz, q, g) in [(270.0, 2.6, 0.9), (610.0, 4.5, 1.7), (1230.0, 5.0, 1.5), (2350.0, 4.0, 0.8)] {
        let mut f = Filtro::novo(hz * k, q, TAXA);
        s.iter_mut().zip(&seco).for_each(|(o, x)| *o += g * 2.8 * f.faixa(*x));
    }
    apagar(&mut s, 15.0, TAXA);
    t.cola(0.0, &s);

    let ini = puxa + pausa;
    let nota = |x: f32| k.powf(0.4) * curva(&[(0.0, 1350.0), (0.35, 1780.0), (0.6, 1560.0), (1.0, 820.0)], x / solta) * (1.0 + 0.012 * (TAU * 6.5 * x).sin());
    t.sopra(ini, solta, |x| (curva(&[(0.0, 700.0), (0.4, 1000.0), (1.0, 520.0)], x / solta) * k, 0.9, 0.12 * sino((x / solta).powf(0.6))));
    if v % 5 == 2 {
        // Este solta pelos beiços: "pu-pu-pu-puff".
        let mut x = 0.0;
        while x < solta * 0.8 {
            let forca = 0.34 * (1.0 - x / solta);
            t.canta(ini + x, 0.07, |y| (mistura(190.0, 120.0, y / 0.07) * k, forca * degrau(0.0, 0.004, y) * (-y / 0.018).exp()));
            t.sopra(ini + x, 0.05, |y| (780.0 * k, 0.8, forca * 0.8 * (-y / 0.012).exp()));
            x += mistura(0.075, 0.17, x / solta);
        }
        return;
    }
    t.canta(ini, solta, |x| (nota(x), 0.13 * sino((x / solta).powf(0.75)).powf(1.5)));
    t.sopra(ini, solta, |x| (nota(x), 14.0, 0.16 * sino((x / solta).powf(0.75)).powf(1.5)));
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn todo_efeito_e_limpo_e_cada_variante_e_outra() {
        for &e in Efeito::TODOS {
            let todas: Vec<Vec<f32>> = (0..variantes(e)).map(|v| sintetizar(e, v)).collect();
            for (v, s) in todas.iter().enumerate() {
                let pico = s.iter().fold(0.0f32, |m, x| m.max(x.abs()));
                assert!(s.iter().all(|x| x.is_finite()), "{e:?} {v}: número inválido");
                assert!((0.004..db(-6.0)).contains(&pico), "{e:?} {v}: pico {pico}");
                let meio = s.iter().sum::<f32>() / s.len() as f32;
                assert!(meio.abs() < 0.002, "{e:?} {v}: fora do centro {meio}");
                assert!(s[0].abs() < 0.02 && s.last().unwrap().abs() < 0.002, "{e:?} {v}: estala na ponta");
                let seg = s.len() as f32 / TAXA;
                assert!((0.02..7.5).contains(&seg), "{e:?} {v}: {seg} s");
            }
            for (a, x) in todas.iter().enumerate() {
                for y in &todas[a + 1..] {
                    let (dif, soma) = x.iter().zip(y).fold((0.0, 0.0), |s, (p, q)| (s.0 + (p - q) * (p - q), s.1 + p * p + q * q));
                    assert!(dif > soma * 0.02, "{e:?}: duas variantes iguais");
                }
            }
        }
    }
}
