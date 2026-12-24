//! Grava os sons em wav e mede o motor, para conferir com o ffmpeg sem tocar nada na caixa de som.
//!
//! cargo run -p som --example exportar -- Ronco | musica Servico | tudo | medir
use som::ambiente::{CAMADAS, TAXA_AMBIENTE, camada};
use som::banco::{Banco, MUSICAS};
use som::base::{Dado, TAXA, energia_ouvida};
use som::efeitos::variantes;
use som::fila::fila;
use som::instrumentos::{Inst, Toque};
use som::mesa::{Mesa, Painel, Pedido};
use som::musicas::peca;
use som::partitura::TAXA_MUSICA;
use som::voz::Fala;
use som::{Ambiente, Efeito, Humor, Musica, Som, Voz, sintetizar};
use std::fmt::Debug;
use std::sync::Arc;
use std::time::{Duration, Instant};

const USO: &str = "uso: exportar <efeito> | efeitos | musica [nome] [instrumento] | ambiente | fala | vivo | tudo\n     exportar banda [instrumento] | mesa [nome] | partitura [nome] | medir";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let nome = args.get(1).map(String::as_str);
    match args.first().map_or("", String::as_str) {
        "efeitos" => efeitos(None),
        "musica" => musicas(nome, args.get(2).map(String::as_str)),
        "ambiente" => ambientes(),
        "fala" => falas(),
        "vivo" => ao_vivo(),
        "tudo" => {
            efeitos(None);
            musicas(None, None);
            ambientes();
            falas();
            ao_vivo();
        }
        "banda" => banda(nome),
        "mesa" => pesos(nome),
        "partitura" => escolhe(Musica::TODOS, nome).into_iter().for_each(|m| println!("{}", peca(m).texto())),
        "medir" => medir(),
        e if !escolhe(Efeito::TODOS, Some(e)).is_empty() => efeitos(Some(e)),
        _ => println!("{USO}"),
    }
}

/// Os itens com este nome, ou todos.
fn escolhe<T: Copy + Debug>(todos: &[T], nome: Option<&str>) -> Vec<T> {
    todos.iter().copied().filter(|t| nome.is_none_or(|n| n == format!("{t:?}"))).collect()
}

/// Wav de 16 bits; `canais` amostras por quadro.
fn gravar(nome: &str, s: &[f32], canais: u16, fs: u32) {
    let mut b = Vec::with_capacity(44 + s.len() * 2);
    let dados = s.len() as u32 * 2;
    b.extend(b"RIFF");
    b.extend((36 + dados).to_le_bytes());
    b.extend(b"WAVEfmt ");
    b.extend(16u32.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend(canais.to_le_bytes());
    b.extend(fs.to_le_bytes());
    b.extend((fs * canais as u32 * 2).to_le_bytes());
    b.extend((canais * 2).to_le_bytes());
    b.extend(16u16.to_le_bytes());
    b.extend(b"data");
    b.extend(dados.to_le_bytes());
    b.extend(s.iter().flat_map(|v| ((v.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()));
    // O exemplo sai em `<compilação>/debug/examples`; os sons vão para `<compilação>/fotos`, junto das fotos.
    let pasta = std::env::current_exe().unwrap().ancestors().nth(3).unwrap().join("fotos");
    std::fs::create_dir_all(&pasta).unwrap();
    std::fs::write(pasta.join(format!("{nome}.wav")), &b).unwrap();
}

/// Todas as variantes de cada efeito num wav só, com a medição de cada uma.
fn efeitos(nome: Option<&str>) {
    let (mut total, mut gasto) = (0.0, 0.0);
    for e in escolhe(Efeito::TODOS, nome) {
        let (mut s, mut medidas) = (vec![], vec![]);
        for v in 0..variantes(e) {
            let t = Instant::now();
            let n = sintetizar(e, v);
            gasto += t.elapsed().as_secs_f32();
            total += n.len() as f32 / TAXA;
            let forte = energia_ouvida(&n, 0.08, TAXA).into_iter().fold(0.0, f32::max);
            let pico = n.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            medidas.push(format!("{:.2}s {:.0}/{:.0}", n.len() as f32 / TAXA, -0.691 + 10.0 * forte.log10(), 20.0 * pico.log10()));
            s.extend(n);
            s.resize(s.len() + (0.12 * TAXA) as usize, 0.0);
        }
        println!("{:<14} {}", format!("{e:?}"), medidas.join("  "));
        gravar(&format!("efeito_{e:?}"), &s, 1, TAXA as u32);
    }
    println!("{total:.0} s de som em {gasto:.2} s; em 16 bits são {:.1} MB", total * TAXA * 2.0 / 1e6);
}

/// A peça inteira, ou um músico sozinho.
fn musicas(nome: Option<&str>, so: Option<&str>) {
    for m in escolhe(Musica::TODOS, nome) {
        let t = Instant::now();
        let p = peca(m);
        let s: Vec<f32> = p.gravar(so.map(|_| escolhe(&Inst::TODOS, so)[0])).iter().flatten().map(|v| *v as f32 / 32768.0).collect();
        println!("{m:?}: {:.1} s de música em {:.2} s", p.duracao(), t.elapsed().as_secs_f32());
        gravar(&format!("musica_{m:?}{}", so.map_or(String::new(), |a| format!("_{a}"))), &s, 2, TAXA_MUSICA as u32);
    }
}

fn ambientes() {
    for (k, nome) in ["vento", "passaros", "grilos", "riacho", "fogo", "ronco_da_colina", "chuva"].into_iter().enumerate() {
        let t = Instant::now();
        let s: Vec<f32> = camada(k).iter().map(|v| *v as f32 / 32768.0).collect();
        println!("{nome}: {:.1} s em {:.2} s", s.len() as f32 / TAXA_AMBIENTE, t.elapsed().as_secs_f32());
        gravar(&format!("ambiente_{nome}"), &s, 1, TAXA_AMBIENTE as u32);
    }
}

fn falas() {
    for &h in Humor::TODOS {
        let mut s = vec![];
        for (k, tom) in [0.6, 1.0, 1.4, 1.8].into_iter().enumerate() {
            let mut f = Fala::nova(Voz { tom, aspereza: 0.2, velocidade: 1.0, nasal: 0.2 }, h, 7, k as u64 + 1, TAXA);
            s.extend(std::iter::from_fn(|| f.mais()).flatten());
            s.resize(s.len() + 9600, 0.0);
        }
        gravar(&format!("fala_{h:?}"), &s, 1, TAXA as u32);
    }
}

/// Seis notas de cada instrumento pela faixa toda, com o volume de cada uma.
fn banda(nome: Option<&str>) {
    let fs = TAXA_MUSICA;
    for i in escolhe(&Inst::TODOS, nome) {
        let (mut s, mut nivel, mut d) = (vec![], vec![], Dado::novo(1));
        let notas: Vec<f32> = match i.faixa() {
            Some((a, b)) => (0..6).map(|k| (a + (b - a) * k as f32 / 5.0).round()).collect(),
            None => vec![0.0, 0.0, 1.0, 1.0, 2.0, 2.0],
        };
        for alt in notas {
            let n = i.tocar(Toque { alt, dur: 0.5, forca: 0.8, de: 0.0 }, &mut d, fs);
            let e = energia_ouvida(&n, 0.1, fs).into_iter().fold(0.0, f32::max);
            let pico = n.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            nivel.push(format!("{alt}: {:.1} (pico {:.2})", -0.691 + 10.0 * e.log10(), pico));
            let ini = s.len();
            s.extend(n.iter().map(|v| v * 0.5));
            s.resize((ini + (0.9 * fs) as usize).max(s.len()), 0.0);
        }
        println!("{i:?}: {}", nivel.join("  "));
        gravar(&format!("banda_{i:?}"), &s, 1, fs as u32);
    }
}

/// Quanto cada músico pesa, sozinho, na peça.
fn pesos(nome: Option<&str>) {
    for m in escolhe(Musica::TODOS, nome) {
        let p = peca(m);
        let nivel = |s: Vec<[i16; 2]>| {
            let e: Vec<Vec<f32>> = (0..2).map(|c| energia_ouvida(&s.iter().map(|v| v[c] as f32 / 32768.0).collect::<Vec<_>>(), 0.4, TAXA_MUSICA)).collect();
            integrado(&e[0].iter().zip(&e[1]).map(|(a, b)| a + b).collect::<Vec<_>>())
        };
        let solos: Vec<String> = p.banda().into_iter().map(|i| format!("{i:?} {:.1}", nivel(p.gravar(Some(i))))).collect();
        println!("{m:?} {:.1} LUFS: {}", nivel(p.gravar(None)), solos.join("  "));
    }
}

/// Volume integrado em LUFS, com as duas portas da norma (silêncio não conta).
fn integrado(blocos: &[f32]) -> f32 {
    let l = |e: f32| -0.691 + 10.0 * e.max(1e-12).log10();
    let media = |piso: f32| {
        let b: Vec<f32> = blocos.iter().copied().filter(|e| l(*e) > piso).collect();
        l(b.iter().sum::<f32>() / b.len().max(1) as f32)
    };
    media(media(-70.0) - 10.0)
}

/// Meio minuto de jogo pela mesa, como sairia no aparelho: trabalho, ladrão e noite. E dois segundos de tudo
/// ao mesmo tempo, para o limitador suar.
fn ao_vivo() {
    use Efeito::*;
    let (b, p) = (Arc::new(Banco::novo()), Arc::new(Painel::novo()));
    b.trabalhar(&p);
    let (mut fila, saida) = fila(256, Pedido::Nada);
    let mut mesa = Mesa::nova(b, p.clone(), saida);
    let mut d = Dado::novo(3);
    // (efeito, de quando até quando, a cada quantos centésimos, volume)
    let rotina = [
        (Passo, 1, 14, 31, 0.8), (Passo, 1, 34, 43, 0.6), (Machado, 3, 13, 88, 0.8), (Martelo, 6, 13, 61, 0.6), (GanhaLenha, 4, 14, 310, 0.9), (Risada, 5, 14, 530, 0.7),
        (LadraoRisada, 15, 22, 330, 0.9), (Alarme, 16, 18, 400, 0.8), (Susto, 16, 20, 170, 0.7), (Estilingue, 18, 23, 210, 0.9), (Acerto, 19, 23, 240, 0.9), (Moita, 15, 23, 130, 0.8),
        (Ronco, 25, 34, 290, 0.7), (Bocejo, 25, 27, 400, 0.7), (Fogueira, 25, 34, 210, 0.7), (Coruja, 26, 34, 520, 0.6), (FeGanha, 24, 34, 390, 0.8),
    ];
    let mut s: Vec<f32> = vec![];
    for q in 0..3700u32 {
        match q {
            0 => {
                p.musica(Some(Musica::Servico));
                p.ambiente(Ambiente { vento: 0.4, passaros: 0.7, riacho: 0.4, ..Default::default() });
            }
            1400 => {
                p.musica(Some(Musica::Perigo));
                p.ambiente(Ambiente { vento: 0.6, ..Default::default() });
            }
            2300 => {
                p.musica(Some(Musica::Noite));
                p.ambiente(Ambiente { grilos: 0.8, fogo: 0.7, ronco_da_colina: 0.6, vento: 0.2, ..Default::default() });
            }
            3500 => Efeito::TODOS.iter().for_each(|&efeito| {
                fila.por(Pedido::Tocar { efeito, variante: 0, volume: 1.0, pan: 0.0, passo: 1.0 });
            }),
            _ => {}
        }
        for (k, &(efeito, de, ate, cada, volume)) in rotina.iter().enumerate() {
            if (de * 100..ate * 100).contains(&q) && (q + k as u32 * 17).is_multiple_of(cada) {
                let variante = d.indice(variantes(efeito) as usize);
                fila.por(Pedido::Tocar { efeito, variante, volume, pan: d.mm(0.8), passo: d.entre(0.96, 1.04) });
            }
        }
        if q % 260 == 120 && q < 3400 {
            let voz = Voz { tom: d.entre(0.6, 1.8), aspereza: 0.2, velocidade: 1.0, nasal: 0.2 };
            fila.por(Pedido::Falar { voz, humor: Humor::TODOS[d.indice(6)], silabas: 6, volume: 1.0, pan: d.mm(0.6), semente: q as u64 });
        }
        let mut quadros = [0.0f32; 960];
        mesa.encher(&mut quadros, 2);
        s.extend(quadros);
    }
    gravar("vivo", &s, 2, TAXA as u32);
    println!("vivo: {:.0} s gravados pela mesa", s.len() as f32 / 2.0 / TAXA);
}

/// Tempo de carga, memória e custo do fio de áudio.
fn medir() {
    let t = Instant::now();
    let som = Som::abrir();
    println!("abrir: {:.0} ms, aparelho: {}", t.elapsed().as_secs_f32() * 1000.0, som.is_some());
    drop(som);

    let (b, p) = (Arc::new(Banco::novo()), Arc::new(Painel::novo()));
    let t = Instant::now();
    b.carregar(&p);
    p.musica(Some(Musica::Titulo));
    let efeitos = || Efeito::TODOS.iter().flat_map(|&e| (0..variantes(e) as usize).map(move |v| (e, v)));
    let mut faltam = vec!["efeitos", "primeira música", "ambiente", "tudo"];
    while !faltam.is_empty() {
        std::thread::sleep(Duration::from_millis(2));
        faltam.retain(|f| {
            let pronto = match *f {
                "efeitos" => efeitos().all(|(e, v)| b.efeito(e, v).is_some()),
                "primeira música" => b.musica(Musica::Titulo as usize).is_some(),
                "ambiente" => (0..CAMADAS).all(|k| b.camada(k).is_some()),
                _ => (0..MUSICAS).all(|k| b.musica(k).is_some()),
            };
            if pronto {
                println!("{f}: {:.2} s", t.elapsed().as_secs_f32());
            }
            !pronto
        });
    }
    let mb = |bytes: usize| bytes as f32 / 1e6;
    let fx = mb(efeitos().map(|(e, v)| b.efeito(e, v).unwrap().len() * 2).sum());
    let am = mb((0..CAMADAS).map(|k| b.camada(k).unwrap().len() * 2).sum());
    let mu = mb((0..MUSICAS).map(|k| b.musica(k).unwrap().len() * 4).sum());
    println!("memória: efeitos {fx:.1} + ambiente {am:.1} + música {mu:.1} = {:.1} MB", fx + am + mu);

    let (mut fila, saida) = fila(256, Pedido::Nada);
    let mut mesa = Mesa::nova(b, p.clone(), saida);
    // Dez segundos de mesa, começando tantos efeitos e tantas falas por segundo (cada um dura uns três),
    // trocando de música ou não.
    let mut custo = |nome: &str, sons: usize, falas: u64, troca: bool| {
        let mut tempos = vec![];
        for q in 0..1000 {
            if q % 100 == 0 {
                for k in 0..sons {
                    fila.por(Pedido::Tocar { efeito: [Efeito::Ronco, Efeito::Bocejo, Efeito::Moinho][k % 3], variante: k % 3, volume: 0.3, pan: 0.0, passo: 1.01 });
                }
                for semente in 0..falas {
                    fila.por(Pedido::Falar { voz: Voz { tom: 1.0, aspereza: 0.3, velocidade: 0.5, nasal: 0.3 }, humor: Humor::Neutro, silabas: 12, volume: 0.5, pan: 0.0, semente });
                }
                if troca {
                    p.musica(Some(Musica::TODOS[q / 100 % 2]));
                }
            }
            let mut quadros = [0.0f32; 960];
            let t = Instant::now();
            mesa.encher(&mut quadros, 2);
            tempos.push(t.elapsed().as_secs_f32() * 1000.0);
        }
        // A mediana não se assusta com o resto do PC trabalhando ao mesmo tempo.
        tempos.sort_by(f32::total_cmp);
        println!("{nome}: {:.2}% de um núcleo; pior pedaço de 10 ms em {:.2} ms", tempos[500] * 10.0, tempos[999]);
    };
    custo("só música", 0, 0, false);
    p.ambiente(Ambiente { vento: 0.5, passaros: 0.8, riacho: 0.5, ..Default::default() });
    custo("jogo cheio: música, 3 camadas, 12 efeitos e 3 falas", 4, 1, false);
    p.ambiente(Ambiente::default());
    custo("42 efeitos", 42, 0, false);
    custo("6 falas", 0, 6, false);
    p.ambiente(Ambiente { vento: 1.0, passaros: 1.0, grilos: 1.0, riacho: 1.0, fogo: 1.0, ronco_da_colina: 1.0, chuva: 1.0 });
    custo("7 camadas", 0, 0, false);
    custo("tudo no limite: 48 vozes, 7 camadas e troca de música", 42, 6, true);
    p.ambiente(Ambiente::default());
    p.musica(None);
    custo("indo para o silêncio", 0, 0, false);
    custo("silêncio", 0, 0, false);
}
