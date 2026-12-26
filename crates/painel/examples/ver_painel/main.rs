//! Fotografa cada tela da interface por cima da vila, sem abrir janela.
//!
//! ```text
//! cargo run -p painel --example ver_painel                 todas as telas
//! cargo run -p painel --example ver_painel -- livro rolo   só as que têm isto no nome
//! cargo run -p painel --example ver_painel -- figuras      prancha dos ícones em 256, 64 e 40 pixels
//! cargo run -p painel --example ver_painel -- contraste    letra contra pano, medida no pano pintado
//! cargo run --release -p painel --example ver_painel -- medir
//! cargo run -p painel --example ver_painel -- figuras --refazer    esculpe e fotografa de novo
//! ```
use estudio::{Fundo, Mirada, a_vista, rosto};
use forja::ruido::Dado;
use glam::{Vec2, vec2};
use motor::{Motor, Reserva, salvar_png};
use painel::{Alvo, Ferramenta, Folha, LUVA, Objeto, Opcoes, Painel, Pedido, Previa, Resumo, Vista};
use simula::ladrao::{QUATRO_MEIAS, planejar};
use simula::{Adorno, Cara, Coisa, DESEJOS, Evento, Fazer, Humor, Ingrediente, Jeito, Lugar, Meia, Moldes, Motivo, Mundo, Parte, Pincel, Pintura, Preso, Recurso, Tempo, Tipo, Tom, Trama, robo::Robo};
use std::collections::HashMap;
use std::time::Instant;
use tela::{CELULA, Rato, Ret, Tela, ret};

mod contraste;
mod estudio;
#[path = "../../src/pecas.rs"]
#[allow(dead_code)]
mod pecas;

const DT: f32 = 1.0 / 60.0;
const FULL: (u32, u32, f32) = (1920, 1080, 1.0);
const HD: (u32, u32, f32) = (1280, 720, 1.0);
const GRANDE: (u32, u32, f32) = (1920, 1080, 1.4);
/// A janela com menos espaço de todas: tela antiga com a interface no maior tamanho.
const ESTREITO: (u32, u32, f32) = (1024, 768, 1.4);

/// O que o jogo diria ao painel neste quadro.
#[derive(Default, Clone)]
struct Estado {
    sobre: Option<Alvo>,
    escolhido: Option<Alvo>,
    seguindo: bool,
    previa: Option<Previa>,
    arruma: Option<Ferramenta>,
    aponta: Option<Coisa>,
    quieto: bool,
    teatro: bool,
    foto: bool,
}

/// Mão de mentira: parada num ponto, apertando ou andando pelas setas.
#[derive(Clone, Copy)]
enum Mao {
    Longe,
    Sobre(f32, f32),
    Aperta(f32, f32),
    /// Clica no meio do tempo e sai de cima.
    Clica(f32, f32),
    /// Quantas vezes a seta para baixo.
    Setas(u32),
}

struct Prova {
    mt: Motor,
    t: Tela,
    img: HashMap<String, Vec<u8>>,
    so: Vec<String>,
    n: u32,
}

impl Prova {
    fn quer(&self, nome: &str) -> bool {
        self.so.is_empty() || self.so.iter().any(|s| nome.contains(s.as_str()))
    }
    fn fig(&mut self, nome: &str, imagem: &str) {
        self.t.guardar_figura(&self.mt.gpu, nome, CELULA, CELULA, &self.img[imagem][..(CELULA * CELULA * 4) as usize]);
    }
    /// A luva do jogo, do tamanho e no lugar em que `jogo` a pinta: é ela que pode tapar um texto.
    fn luva(&mut self, gesto: &str, p: Vec2) {
        let fim = self.img[gesto].last_chunk::<8>().unwrap();
        let toque = vec2(f32::from_le_bytes(fim[..4].try_into().unwrap()), f32::from_le_bytes(fim[4..].try_into().unwrap()));
        let lado = LUVA[usize::from(self.t.ocupada)];
        let (r, giro) = painel::luva(p, toque, lado);
        self.t.no_topo(|t| {
            t.figura_tingida(r.mais(vec2(-0.06, 0.11) * lado), gesto, [1.0, 1.0, 1.0, 0.20], giro, [0.03, 0.05, 0.05, 1.0]);
            t.figura(r, gesto, [1.0; 4], giro);
        });
    }
    /// Roda `segundos` de quadros e fotografa o último em cima do fundo pedido.
    fn tirar(&mut self, nome: &str, fundo: &str, (w, h, tam): (u32, u32, f32), segundos: f32, mao: Mao, mut quadro: impl FnMut(&mut Tela) -> Vec<Pedido>) {
        let n = (segundos / DT) as u32;
        let k = (h as f32 / 1080.0).min(w as f32 / 1500.0) * tam;
        let mut pedidos = vec![];
        for i in 0..n {
            let mut r = Rato { p: vec2(-100.0, -100.0), ..Default::default() };
            match mao {
                Mao::Longe => {}
                Mao::Sobre(x, y) => r.p = vec2(x, y) * k,
                Mao::Aperta(x, y) => (r.p, r.apertou, r.segura) = (vec2(x, y) * k, i + 12 == n, i + 12 >= n),
                Mao::Clica(x, y) if i < n / 2 + 4 => (r.p, r.apertou, r.segura, r.soltou) = (vec2(x, y) * k, i == n / 2, (n / 2..n / 2 + 3).contains(&i), i == n / 2 + 3),
                Mao::Clica(..) => {}
                Mao::Setas(v) => r.anda = if (0..v).any(|k| i + 40 == n + 5 * k) { Vec2::Y } else { Vec2::ZERO },
            }
            self.t.comecar(w, h, tam, DT, r);
            pedidos.extend(quadro(&mut self.t).into_iter().filter(|p| !matches!(p, Pedido::Som(_))));
        }
        if let Mao::Sobre(x, y) | Mao::Aperta(x, y) = mao {
            self.luva(if nome == "na_mao" { "mao_pinca" } else { "mao_aponta" }, vec2(x, y));
        }
        let a = self.mt.gpu.alvo("prova", w, h, wgpu::TextureFormat::Rgba8Unorm);
        let escuro: Vec<u8> = [19u8, 26, 27, 255].repeat((w * h) as usize);
        let img = self.img.get(&format!("fundo_{fundo}_{w}x{h}")).unwrap_or(&escuro);
        self.mt.gpu.escrever(&a, &img[..escuro.len()]);
        let mut e = self.mt.gpu.dev.create_command_encoder(&Default::default());
        self.t.pintar(&self.mt.gpu, &mut e, &a.v);
        self.mt.gpu.fila.submit([e.finish()]);
        let arq = vitrine::pasta().join("fotos").join(format!("painel_{nome}.png"));
        salvar_png(&arq, w, h, &self.mt.gpu.ler_pixels(&a)).unwrap();
        self.n += 1;
        println!("{} {}", arq.display(), if pedidos.is_empty() { String::new() } else { format!("pediu {pedidos:?}") });
    }

    /// Uma tela da partida. `abre` mexe no painel no terceiro quadro: as molas começam paradas no alvo, e
    /// só assim se vê o que abre a meio caminho.
    #[allow(clippy::too_many_arguments)]
    fn jogo(&mut self, nome: &str, f: &Fundo, m: &Mundo, tam: (u32, u32, f32), segundos: f32, mao: Mao, e: Estado, abre: impl FnOnce(&mut Painel)) {
        if !self.quer(nome) {
            return;
        }
        for g in &m.gnomos {
            self.fig(&format!("gnomo_{}", g.id), &rosto(g));
        }
        let mut p = Painel::novo();
        let op = Opcoes { tamanho: tam.2, ..Opcoes::default() };
        let (mut abre, mut k) = (Some(abre), 0);
        self.tirar(nome, f.nome, tam, segundos, mao, |t| {
            k += 1;
            if k == 3 {
                abre.take().unwrap()(&mut p);
            }
            p.jogo(t, &vista(f, m, &e), &op)
        });
    }
}

fn vista<'a>(f: &'a Fundo, m: &'a Mundo, e: &Estado) -> Vista<'a> {
    Vista { m, camera: &f.camera, topos: &f.topos, sobre: e.sobre, escolhido: e.escolhido, seguindo: e.seguindo, previa: e.previa, arruma: e.arruma, aponta: e.aponta, quieto: e.quieto, teatro: e.teatro, foto: e.foto }
}

/// O jogador automático leva a vila até um dia e uma hora do relógio.
fn ate(dia: u32, hora: f32) -> Mundo {
    let mut m = Mundo::novo(7, Moldes::de_teste());
    let mut r = Robo::novo(1.0, false);
    while (m.dia, m.relogio()) < (dia, hora) && m.dia <= dia {
        m.passar(1.0 / 30.0);
        r.passo(&mut m, 1.0 / 30.0);
        m.eventos.clear();
    }
    m
}

fn main() {
    let mut so: Vec<String> = std::env::args().skip(1).collect();
    let refazer = so.iter().any(|a| a == "--refazer");
    so.retain(|a| !a.starts_with("--"));

    let inicio = |_: &Mundo| Mirada(0.0, 1.0, 34.0, 14.0, -6.0);
    let comeco = Fundo::novo("comeco", ate(1, 5.8), inicio);
    let dia = Fundo::novo("dia", ate(5, 11.0), inicio);
    let tarde = Fundo::novo("tarde", ate(7, 17.0), inicio);
    let noite = Fundo::novo("noite", ate(7, 22.0), inicio);
    let cheia = Fundo::novo("cheia", ate(13, 12.5), inicio);
    // De perto, num gnomo que esteja à vista.
    let perto = Fundo::novo("perto", ate(5, 11.0), |m| {
        let g = m.gnomos.iter().find(|g| a_vista(g) && g.p.length() < 12.0).unwrap_or(&m.gnomos[0]);
        Mirada(g.p.x, g.p.y, 12.0, 24.0, -2.0)
    });
    let titulo = Fundo::novo("titulo", ate(3, 21.0), |_| Mirada(-0.8, -0.6, 12.0, 22.0, -15.0));
    let mut fundos = vec![];
    for f in [&comeco, &dia, &tarde, &noite, &cheia, &perto, &titulo] {
        fundos.push((f, 1920, 1080));
    }
    for f in [&dia, &tarde, &noite, &titulo] {
        fundos.push((f, 1280, 720));
    }
    for f in [&comeco, &dia, &tarde] {
        fundos.push((f, 1024, 768));
    }
    let t0 = Instant::now();
    let img = estudio::preparar(&fundos, refazer);
    let mt = vitrine::motor(Reserva::default(), 64, 64, 1.0);
    let t = Tela::nova(&mt.gpu, mt.texturas(), wgpu::TextureFormat::Rgba8Unorm);
    let mut p = Prova { mt, t, img, so, n: 0 };
    println!("pronto para fotografar em {:.1?}", t0.elapsed());

    if p.so.iter().any(|s| s == "contraste") {
        return contraste::medir(&mut p.mt, &mut p.t);
    }
    let nomes: Vec<String> = p.img.keys().filter(|n| !n.starts_with("fundo_") && !n.starts_with("rosto_")).cloned().collect();
    for n in &nomes {
        p.fig(n, n);
    }
    if p.so.iter().any(|s| s == "medir") {
        return medir(&mut p, &cheia);
    }
    if p.quer("figuras") {
        figuras(&mut p, &nomes);
    }

    // ---------- fora da partida ----------
    let op = Opcoes::default();
    for (nome, tam, vila, mao) in [
        ("titulo", FULL, Some(Resumo { dia: 6, moradores: 9 }), Mao::Longe),
        ("titulo_720", HD, Some(Resumo { dia: 6, moradores: 9 }), Mao::Longe),
        ("titulo_grande", GRANDE, Some(Resumo { dia: 128, moradores: 112 }), Mao::Longe),
        ("titulo_primeira_vez", FULL, None, Mao::Sobre(240.0, 860.0)),
        ("titulo_teclado", FULL, Some(Resumo { dia: 1, moradores: 1 }), Mao::Setas(1)),
        // Clica em "Nova vila" e fotografa a pergunta.
        ("titulo_nova", FULL, Some(Resumo { dia: 6, moradores: 9 }), Mao::Clica(240.0, 840.0)),
    ] {
        if p.quer(nome) {
            let mut q = Painel::novo();
            p.tirar(nome, "titulo", tam, 1.2, mao, |t| q.titulo(t, vila, &op));
        }
    }
    for (nome, tam, f) in [("costurando_0", FULL, 0.02), ("costurando", FULL, 0.46), ("costurando_fim", FULL, 0.99), ("costurando_720", HD, 0.3)] {
        if p.quer(nome) {
            let mut q = Painel::novo();
            p.tirar(nome, "", tam, 3.2, Mao::Longe, |t| {
                q.carregando(t, f, "Costurando a vila");
                vec![]
            });
        }
    }
    for (nome, tam) in [("legenda", FULL), ("legenda_720", HD)] {
        if p.quer(nome) {
            let mut q = Painel::novo();
            p.tirar(nome, "noite", tam, 0.5, Mao::Longe, |t| {
                q.legenda(t, "Lá moram uns gnomos. Bons de prosa, melhores de cochilo.", 1.0);
                vec![]
            });
        }
    }

    // ---------- partida ----------
    let nada = Estado::default;
    // Os primeiros segundos da primeira vila, com o recado de como andar.
    let mut primeira = comeco.m.clone();
    primeira.t = 4.0;
    p.jogo("comeco", &comeco, &primeira, FULL, 1.0, Mao::Longe, nada(), |_| {});
    p.jogo("comeco_grande", &comeco, &primeira, GRANDE, 1.0, Mao::Longe, nada(), |_| {});
    p.jogo("comeco_estreito", &comeco, &primeira, ESTREITO, 1.0, Mao::Longe, nada(), |_| {});
    p.jogo("dia", &dia, &dia.m, FULL, 1.0, Mao::Longe, nada(), |_| {});
    // O desejo muda no meio do caminho: o atendido está sendo riscado, e o que ficou para depois só sobe.
    for (nome, cumprido) in [("atendido", true), ("adiado", false)] {
        if !p.quer(nome) {
            continue;
        }
        let (mut q, mut k, op) = (Painel::novo(), 0, Opcoes::default());
        let mut depois = dia.m.clone();
        depois.desejo += 1;
        p.tirar(nome, "dia", FULL, if cumprido { 0.45 } else { 0.25 }, Mao::Longe, |t| {
            k += 1;
            if k == 5 && cumprido {
                q.evento(&depois, &Evento::Desejo(dia.m.desejo));
            }
            q.jogo(t, &vista(&dia, if k < 5 { &dia.m } else { &depois }, &nada()), &op)
        });
    }
    p.jogo("dica_depois", &dia, &dia.m, FULL, 0.6, Mao::Sobre(1406.0, 136.0), nada(), |_| {});
    p.jogo("dia_720", &dia, &dia.m, HD, 1.0, Mao::Longe, nada(), |_| {});
    p.jogo("dia_grande", &dia, &dia.m, GRANDE, 1.0, Mao::Longe, nada(), |_| {});
    p.jogo("dia_noite", &noite, &noite.m, FULL, 1.0, Mao::Longe, nada(), |_| {});
    // Noite quieta com a ficha aberta: é quando há mais coisa no pé da tela.
    let mut quieta = noite.m.clone();
    (quieta.hora, quieta.trama.fila, quieta.ladroes) = (quieta.hora.max(15.0), vec![], vec![]);
    for (nome, tam) in [("dormir", FULL), ("dormir_grande", GRANDE)] {
        p.jogo(nome, &noite, &quieta, tam, 1.0, Mao::Longe, Estado { escolhido: Some(Alvo::Gnomo(quieta.gnomos[0].id)), ..nada() }, |_| {});
    }
    p.jogo("dica_fita", &dia, &dia.m, FULL, 0.6, Mao::Sobre(120.0, 52.0), nada(), |_| {});
    p.jogo("dica_desejo", &dia, &dia.m, FULL, 0.6, Mao::Sobre(1500.0, 90.0), nada(), |_| {});
    p.jogo("dica_hora", &dia, &dia.m, FULL, 0.6, Mao::Sobre(1814.0, 100.0), nada(), |_| {});
    // Com estoque para erguer alguma coisa, o rolo fechado também avisa.
    let mut farta = dia.m.clone();
    farta.estoque = [20, 30, 20, 1, 6];
    p.jogo("dica_construir", &dia, &farta, FULL, 0.6, Mao::Sobre(150.0, 1040.0), nada(), |_| {});
    p.jogo("dica_livro", &dia, &dia.m, FULL, 0.6, Mao::Sobre(420.0, 1040.0), nada(), |_| {});
    p.jogo("dica_canto", &dia, &dia.m, FULL, 0.6, Mao::Sobre(1874.0, 1034.0), nada(), |_| {});
    let canteiro = dia.m.lugares.iter().find(|l| l.tipo == Tipo::Canteiro).map(|l| Alvo::Lugar(l.id));
    p.jogo("dica_pe", &dia, &dia.m, FULL, 0.6, Mao::Sobre(1330.0, 990.0), Estado { sobre: canteiro, ..nada() }, |_| {});

    // Tudo ao mesmo tempo, com os textos mais compridos do jogo.
    let mut pior = tarde.m.clone();
    (pior.dia, pior.estoque) = (128, [999, 888, 777, 0, 666]);
    // Os oito da noite das Quatro Meias, que a meia conta por extenso.
    pior.trama.fila = planejar(QUATRO_MEIAS, false, 0, &mut Dado::novo(3)).fila;
    // O pedido que mais enche a etiqueta: com conta e com mais letra.
    pior.desejo = (0..DESEJOS.len()).max_by_key(|k| (DESEJOS[*k].meta > 1, DESEJOS[*k].texto.len() + DESEJOS[*k].como.len())).unwrap();
    let barulho = |m: &Mundo, p: &mut Painel| {
        for (texto, tom) in [("Carrapeta é caprichoso. Cutuque só quando ele se afasta e admira: vale por três.", Tom::Calmo), ("Gambiarra voltou com uma caixinha de música. Já dá para montar!", Tom::Bom), ("Faltou vaga-lume: 3 no escuro. Deixe alguém cochilar de dia.", Tom::Perigo), ("Quarto aviso, que espera a vez", Tom::Calmo)] {
            p.evento(m, &Evento::Aviso { texto: texto.into(), tom });
        }
        for g in m.gnomos.iter().filter(|g| a_vista(g)).take(4) {
            p.evento(m, &Evento::Fala { g: g.id, texto: ["Já vou, já vou.", "Eu estava descansando os olhos por dentro.", "Hoje não.", "Cuidado com esse dedo aí, dona Mão."][g.id as usize % 4].into(), humor: Humor::Bravo });
        }
    };
    // A ficha mais cheia: o sinal e o serviço de frase mais comprida.
    let quem = pior.gnomos.iter().position(|g| !g.revelado).unwrap_or(0);
    let g = &mut pior.gnomos[quem];
    (g.revelado, g.jeito, g.fazer, g.carga) = (false, Jeito::Fingido, Fazer::Andar(Motivo::Entrega(0)), Some((Recurso::Cogumelo, 3)));
    let quem = g.id;
    for (nome, tam) in [("pior", FULL), ("pior_720", HD), ("pior_grande", GRANDE), ("pior_estreito", ESTREITO)] {
        p.jogo(nome, &tarde, &pior, tam, 1.0, Mao::Longe, Estado { escolhido: Some(Alvo::Gnomo(quem)), ..nada() }, |q| barulho(&pior, q));
    }

    // Balões, anel de cochilo, linha de obra e dica do que está debaixo da mão.
    let mut m = perto.m.clone();
    for (k, g) in m.gnomos.iter_mut().filter(|g| a_vista(g) && g.p.distance(vec2(perto.camera.alvo.x, perto.camera.alvo.z)) < 6.0).enumerate() {
        if k == 1 {
            (g.fazer, g.sono) = (Fazer::Cochilar, 0.62);
        }
    }
    m.lugares.iter_mut().filter(|l| l.tipo == Tipo::Lampiao).take(1).for_each(|l| l.obra = 0.55);
    let quem = m.gnomos.iter().find(|g| a_vista(g) && g.p.length() < 12.0).unwrap_or(&m.gnomos[0]).id;
    p.jogo("balao", &perto, &m, FULL, 0.7, Mao::Sobre(1010.0, 560.0), Estado { sobre: Some(Alvo::Gnomo(quem)), ..nada() }, |q| barulho_de_fala(&perto.m, q));
    let mut preso = m.clone();
    preso.mao = vec![Preso::Gnomo(quem)];
    let lata = m.lugares.iter().find(|l| l.tipo == Tipo::Canteiro).map(|l| Alvo::Lugar(l.id));
    p.jogo("na_mao", &perto, &preso, FULL, 0.6, Mao::Sobre(1200.0, 460.0), Estado { sobre: lata, ..nada() }, |_| {});
    p.jogo("voo", &dia, &dia.m, FULL, 0.42, Mao::Longe, nada(), |q| {
        for (k, r) in Recurso::TODOS.into_iter().enumerate() {
            q.evento(&dia.m, &Evento::Ganhou { r, n: 2, p: vec2(-6.0 + k as f32 * 3.0, 2.0), alto: 1.0 });
        }
    });
    for (nome, titulo, sub, tom) in [("faixa_perigo", "Noite das Quatro Meias", "O bando inteiro vem de dois lados", Tom::Perigo), ("faixa_calma", "O último cochilo", "Leve Vó Cumbuca a um canto bonito da vila", Tom::Calmo), ("faixa_boa", "Dia 12", "Gambiarra veio morar aqui", Tom::Bom)] {
        for (nome, tam) in [(nome.to_string(), FULL), (format!("{nome}_grande"), GRANDE)] {
            p.jogo(&nome, &tarde, &tarde.m, tam, 1.0, Mao::Longe, nada(), |q| q.evento(&tarde.m, &Evento::Faixa { titulo: titulo.into(), sub: sub.into(), tom }));
        }
    }
    p.jogo("teatro", &perto, &m, FULL, 1.2, Mao::Longe, Estado { teatro: true, ..nada() }, |q| {
        barulho_de_fala(&perto.m, q);
        q.evento(&perto.m, &Evento::Faixa { titulo: "Vó Cumbuca".into(), sub: "101 anos, 42 vaga-lumes sonhados".into(), tom: Tom::Calmo });
    });
    p.jogo("foto", &perto, &m, FULL, 0.5, Mao::Longe, Estado { foto: true, ..nada() }, |_| {});

    // Fichas.
    let gnomo = |m: &Mundo, revelado: bool| m.gnomos.iter().find(|g| g.revelado == revelado).unwrap_or(&m.gnomos[0]).id;
    p.jogo("ficha_revelado", &dia, &dia.m, FULL, 1.0, Mao::Sobre(380.0, 930.0), Estado { escolhido: Some(Alvo::Gnomo(gnomo(&dia.m, true))), seguindo: true, ..nada() }, |_| {});
    p.jogo("ficha_lugar", &dia, &dia.m, FULL, 1.0, Mao::Longe, Estado { escolhido: dia.m.lugares.iter().find(|l| l.id >= 100).map(|l| Alvo::Lugar(l.id)), ..nada() }, |_| {});
    // Aprontando, a ficha ensina a espantar, e a do Pé-Frio é a que tem mais letra.
    let mut apronta = noite.m.clone();
    if let Some(l) = apronta.ladroes.first_mut() {
        (l.meia, l.fazer) = (Meia::PeFrio, Trama::Aprontar);
    }
    p.jogo("ficha_ladrao", &noite, &apronta, FULL, 1.0, Mao::Longe, Estado { escolhido: apronta.ladroes.first().map(|l| Alvo::Ladrao(l.id)), ..nada() }, |_| {});
    p.jogo("ficha_desmontar", &dia, &dia.m, FULL, 1.5, Mao::Clica(360.0, 930.0), Estado { escolhido: dia.m.lugares.iter().find(|l| l.id >= 100).map(|l| Alvo::Lugar(l.id)), ..nada() }, |_| {});

    // Rolo de obras: sem nada, com quase tudo e debaixo da mão.
    let mut rico = cheia.m.clone();
    rico.estoque = [146, 233, 8, 31, 104];
    p.jogo("rolo_comeco", &comeco, &comeco.m, FULL, 1.0, Mao::Longe, nada(), Painel::rolo);
    p.jogo("rolo", &cheia, &rico, FULL, 1.0, Mao::Sobre(700.0, 780.0), nada(), Painel::rolo);
    p.jogo("rolo_abrindo", &cheia, &rico, FULL, 0.1, Mao::Longe, nada(), Painel::rolo);
    p.jogo("rolo_720", &dia, &dia.m, HD, 1.0, Mao::Sobre(420.0, 780.0), nada(), Painel::rolo);
    p.jogo("rolo_grande", &dia, &dia.m, GRANDE, 1.0, Mao::Sobre(300.0, 640.0), nada(), Painel::rolo);
    // As abas ficam presas na borda de cima do rolo: a segunda é a dos enfeites.
    p.jogo("rolo_enfeites", &cheia, &rico, FULL, 1.6, Mao::Clica(370.0, 616.0), nada(), Painel::rolo);

    // Com alguma coisa na mão: o que a posição rende vai do lado dela.
    let na_mao = |o: Objeto, p: Vec2, cabe| Estado { previa: Some(Previa { o, p, giro: 0.0, cabe }), ..nada() };
    let mut povoada = dia.m.clone();
    let mut por = |id: u32, t: Tipo, x: f32, z: f32| povoada.lugares.push(Lugar::novo(id, t, vec2(x, z), 0.0));
    por(900, Tipo::CasaCogumelo, 6.0, 9.0);
    por(901, Tipo::Flores, 3.4, 9.6);
    por(902, Tipo::Predio, -4.0, 11.0);
    por(903, Tipo::Bandeirinhas, 6.0, 12.6);
    let casa = vec2(4.6, 11.4);
    p.jogo("previa", &dia, &povoada, FULL, 1.0, Mao::Sobre(900.0, 640.0), na_mao(Objeto::Obra(Tipo::CasaCogumelo), casa, Ok(())), |_| {});
    p.jogo("previa_estreito", &dia, &povoada, ESTREITO, 1.0, Mao::Sobre(500.0, 440.0), na_mao(Objeto::Obra(Tipo::CasaCogumelo), casa, Ok(())), |_| {});
    p.jogo("previa_nao", &dia, &dia.m, FULL, 1.0, Mao::Sobre(900.0, 640.0), na_mao(Objeto::Obra(Tipo::Moinho), Vec2::ZERO, Err("Já tem coisa aqui")), |_| {});
    p.jogo("previa_andar", &dia, &povoada, FULL, 1.0, Mao::Sobre(900.0, 640.0), na_mao(Objeto::Obra(Tipo::Predio), vec2(-4.0, 11.0), Ok(())), |_| {});
    p.jogo("previa_enfeite", &dia, &povoada, FULL, 1.0, Mao::Sobre(900.0, 640.0), na_mao(Objeto::Obra(Tipo::Catavento), casa, Ok(())), |_| {});
    let cerca = Coisa::Enfeite(dia.m.mapa.enfeites.iter().position(|e| e.nome.starts_with("cerca")).unwrap_or(0));
    p.jogo("previa_muda", &dia, &povoada, FULL, 1.0, Mao::Sobre(900.0, 640.0), na_mao(Objeto::Muda(cerca), casa, Ok(())), |_| {});

    // Arrumando a vila, com o que desfazer e o que refazer.
    let mut mexida = povoada.clone();
    mexida.estoque = [9, 2, 1, 0, 0];
    for tinta in [2, 5] {
        assert!(mexida.pintar(900, Pintura::Telhado, tinta));
    }
    mexida.desfazer().unwrap();
    let vestida = Ferramenta::Vestir(Cara { cores: [4, 7, 3], adornos: 1 << Adorno::Floreira as u8 | 1 << Adorno::Laco as u8 | 1 << Adorno::Lanternas as u8 });
    for (nome, tam, f, aponta) in [
        ("arrumar", FULL, Ferramenta::Mover, Some(cerca)),
        ("arrumar_caminho", FULL, Ferramenta::Pincel(Pincel::Caminho), None),
        ("arrumar_estreito", ESTREITO, Ferramenta::Mover, None),
        ("arrumar_grande", GRANDE, Ferramenta::Pincel(Pincel::Subir), None),
        ("vestir", FULL, vestida, Some(Coisa::Lugar(900))),
        ("vestir_estreito", ESTREITO, vestida, None),
    ] {
        p.jogo(nome, if tam == ESTREITO { &dia } else { &tarde }, &mexida, tam, 1.0, Mao::Sobre(700.0, 420.0), Estado { arruma: Some(f), aponta, quieto: nome != "arrumar_caminho", ..nada() }, |_| {});
    }

    // Fichas do que melhora, quebra e se enfeita. O botão "Enfeitar" é o primeiro do pé da ficha.
    let de_perto = |m: &Mundo, muda: &dyn Fn(&mut Lugar), id: u32| {
        let mut m = m.clone();
        (m.dia, m.estoque) = (9, [60, 40, 3, 5, 6]);
        m.lugares.iter_mut().filter(|l| l.id == id).for_each(muda);
        m
    };
    let canteiro = dia.m.lugares.iter().find(|l| l.tipo == Tipo::Canteiro).map_or(0, |l| l.id);
    for (nome, id, muda, mao) in [
        ("ficha_melhorar", canteiro, (&|_: &mut Lugar| {}) as &dyn Fn(&mut Lugar), Mao::Longe),
        // Do lado da fogueira: a linha vermelha e o botão que resolve.
        ("ficha_ruim", canteiro, &|l: &mut Lugar| l.p = vec2(3.4, 3.4), Mao::Longe),
        ("ficha_mordida", canteiro, &|l: &mut Lugar| l.dano = 0.45, Mao::Longe),
        ("ficha_remendo", canteiro, &|l: &mut Lugar| (l.dano, l.conserto) = (0.45, Some(0.4)), Mao::Longe),
        ("ficha_nivel", canteiro, &|l: &mut Lugar| l.nivel = 1, Mao::Longe),
        ("ficha_reforma", canteiro, &|l: &mut Lugar| l.reforma = Some(0.4), Mao::Longe),
        ("ficha_quebrada", 900, &|l: &mut Lugar| l.dano = 1.0, Mao::Longe),
        ("ficha_neve", canteiro, &|l: &mut Lugar| l.neve = 1.0, Mao::Longe),
        ("ficha_casa", 900, &|l: &mut Lugar| l.nivel = 1, Mao::Longe),
        ("ficha_predio", 902, &|l: &mut Lugar| l.nivel = 2, Mao::Longe),
        // A pergunta do predinho: sai um andar só.
        ("ficha_andar", 902, &|l: &mut Lugar| l.nivel = 2, Mao::Clica(360.0, 930.0)),
        ("ficha_flores", 901, &|_: &mut Lugar| {}, Mao::Longe),
        ("enfeitar", 900, &|l: &mut Lugar| (l.cara.cores, l.cara.adornos) = ([0, 7, 3], 1 << Adorno::Floreira as u8 | 1 << Adorno::Laco as u8), Mao::Clica(100.0, 930.0)),
    ] {
        let m = de_perto(&povoada, muda, id);
        for (nome, tam) in [(nome.to_string(), FULL), (format!("{nome}_estreito"), ESTREITO)] {
            // Na janela estreita o pé da ficha fica noutra altura.
            let mao = if let (Mao::Clica(x, _), true) = (mao, tam == ESTREITO) { Mao::Clica(x, 803.6 - 150.0) } else { mao };
            p.jogo(&nome, &dia, &m, tam, 1.6, mao, Estado { escolhido: Some(Alvo::Lugar(id)), ..nada() }, |_| {});
        }
    }

    // A panela, vazia, com a mistura pronta e no fogo.
    let fogueira = Estado { escolhido: Some(Alvo::Lugar(dia.m.lugares[0].id)), ..nada() };
    let mut sopa = dia.m.clone();
    p.jogo("panela_vazia", &dia, &sopa, FULL, 1.0, Mao::Longe, fogueira.clone(), |_| {});
    (sopa.despensa, sopa.panela.dentro) = ([3, 0, 1, 12, 2, 0], vec![Ingrediente::Bolota, Ingrediente::Urtiga]);
    p.jogo("panela", &dia, &sopa, FULL, 1.0, Mao::Sobre(136.0, 760.0), fogueira.clone(), |_| {});
    p.jogo("panela_estreito", &dia, &sopa, ESTREITO, 1.0, Mao::Longe, fogueira.clone(), |_| {});
    // Mistura que já deu errado uma vez, e o terceiro que a completaria apagado na prateleira.
    sopa.receitas = [true, false, true, false, false, true, false, false, true, false];
    sopa.gororobas = u64::MAX;
    p.jogo("panela_sabida", &dia, &sopa, FULL, 1.0, Mao::Longe, fogueira.clone(), |_| {});
    p.jogo("panela_sabida_estreito", &dia, &sopa, ESTREITO, 1.0, Mao::Longe, fogueira.clone(), |_| {});
    sopa.panela.dentro.push(Ingrediente::Mel);
    p.jogo("panela_gororoba", &dia, &sopa, FULL, 1.0, Mao::Longe, fogueira.clone(), |_| {});
    sopa.panela.fogo = Some(0.4);
    sopa.sopa = Some((3, 130.0));
    p.jogo("panela_fogo", &dia, &sopa, FULL, 1.0, Mao::Longe, fogueira, |_| {});

    // O tempo no bastidor, com o de amanhã pregado no aro, e as marcas do que pede conserto.
    for (nome, tempo, amanha) in [("tempo_chuva", Tempo::Chuva, Tempo::Neve), ("tempo_neve", Tempo::Neve, Tempo::Chuva)] {
        let mut m = tarde.m.clone();
        (m.tempo, m.amanha, m.cai, m.sopa) = (tempo, amanha, 1.0, Some((8, 60.0)));
        m.neve = if tempo == Tempo::Neve { 1.0 } else { 0.0 };
        if let Some(l) = m.lugares.iter_mut().find(|l| l.tipo == Tipo::Lenheiro) {
            l.dano = 1.0;
        }
        if let Some(l) = m.lugares.iter_mut().find(|l| l.tipo == Tipo::Canteiro) {
            l.reforma = Some(0.6);
        }
        p.jogo(nome, &tarde, &m, FULL, 1.0, Mao::Sobre(1814.0, 100.0), nada(), |_| {});
        p.jogo(&format!("{nome}_estreito"), &tarde, &m, ESTREITO, 1.0, Mao::Longe, nada(), |_| {});
    }

    // Livro.
    let mut fim = cheia.m.clone();
    fim.contas.roubado = 128;
    for (nome, folha, mundo, tam, mao) in [
        ("livro_moradores", Folha::Moradores, &cheia, FULL, Mao::Sobre(500.0, 420.0)),
        ("livro_moradores_grande", Folha::Moradores, &cheia, GRANDE, Mao::Longe),
        // O livro abre no dia mais novo: a mão está em "Voltar".
        ("livro_cronica", Folha::Cronica, &cheia, FULL, Mao::Sobre(470.0, 920.0)),
        ("livro_cronica_720", Folha::Cronica, &dia, HD, Mao::Longe),
        ("livro_bando", Folha::Bando, &dia, FULL, Mao::Longe),
        ("livro_bando_grande", Folha::Bando, &dia, GRANDE, Mao::Longe),
        ("livro_runas", Folha::Runas, &cheia, FULL, Mao::Longe),
        ("livro_runas_teclado", Folha::Runas, &cheia, FULL, Mao::Setas(3)),
        ("livro_runas_grande", Folha::Runas, &cheia, GRANDE, Mao::Longe),
        // Vira a folha das meias para a dos insetos.
        ("livro_insetos", Folha::Bando, &cheia, FULL, Mao::Clica(1474.0, 917.0)),
        ("livro_sopas", Folha::Panela, &cheia, FULL, Mao::Longe),
        ("livro_sopas_grande", Folha::Panela, &cheia, GRANDE, Mao::Longe),
        ("livro_fim", Folha::Fim, &cheia, FULL, Mao::Longe),
        ("livro_fim_grande", Folha::Fim, &cheia, GRANDE, Mao::Longe),
    ] {
        let mut m = if folha == Folha::Fim { fim.clone() } else { mundo.m.clone() };
        match folha {
            Folha::Runas => (m.estoque[4], m.runas) = (13, [true, false, false, false, true, false]),
            // Mais dias do que cabem em duas páginas, para haver o que virar.
            Folha::Cronica => m.cronica.extend_from_within(..),
            Folha::Panela => m.receitas = [true, false, true, false, false, true, false, false, true, false],
            _ => {}
        }
        p.jogo(nome, mundo, &m, tam, 1.0, mao, nada(), |q| q.livro(folha));
    }

    // Pausa e opções.
    p.jogo("pausa", &dia, &dia.m, FULL, 1.0, Mao::Sobre(960.0, 566.0), nada(), Painel::pausa);
    p.jogo("pausa_720", &dia, &dia.m, HD, 1.0, Mao::Aperta(960.0, 636.0), nada(), Painel::pausa);
    p.jogo("pausa_teclado", &dia, &dia.m, FULL, 1.2, Mao::Setas(3), nada(), Painel::pausa);
    // Clica em "Controles", o terceiro botão da pausa.
    for (nome, tam) in [("controles", FULL), ("controles_grande", GRANDE), ("controles_estreito", ESTREITO)] {
        let k = (tam.1 as f32 / 1080.0).min(tam.0 as f32 / 1500.0) * tam.2;
        p.jogo(nome, &dia, &dia.m, tam, 1.5, Mao::Clica(tam.0 as f32 / k * 0.5, tam.1 as f32 / k * 0.5 + 21.0), nada(), Painel::pausa);
    }
    for (nome, tam) in [("opcoes", FULL), ("opcoes_720", HD), ("opcoes_grande", GRANDE)] {
        if p.quer(nome) {
            let op = Opcoes { volumes: [0.8, 0.0, 1.0, 0.45], tela_cheia: true, tamanho: tam.2, ..Opcoes::default() };
            let mut q = Painel::novo();
            // Penúltimo botão da coluna do título.
            p.tirar(nome, "titulo", tam, 1.5, Mao::Clica(240.0, 1080.0 / tam.2 - 170.0), |t| q.titulo(t, None, &op));
        }
    }
    println!("{} fotos em {:.1?}", p.n, t0.elapsed());
}

fn barulho_de_fala(m: &Mundo, p: &mut Painel) {
    for (k, g) in m.gnomos.iter().filter(|g| a_vista(g)).enumerate() {
        let texto = ["Eu estava descansando os olhos por dentro.", "Já vou.", "Hoje não. Amanhã a gente vê.", "Quem mandou?"][k % 4];
        p.evento(m, &Evento::Fala { g: g.id, texto: texto.into(), humor: Humor::Neutro });
    }
}

/// Todas as figuras em três tamanhos, sobre feltro, linho e fita.
fn figuras(p: &mut Prova, nomes: &[String]) {
    let mut nomes = nomes.to_vec();
    nomes.sort();
    p.tirar("figuras", "", (1920, 1400, 1.0), 0.05, Mao::Longe, |t| {
        let k = 1080.0 / 1400.0;
        t.k = 1.0;
        (t.w, t.h) = (1920.0, 1400.0 * k / k);
        for (y, h, c) in [(0.0, 1040.0, pecas::PINHO), (1040.0, 360.0, pecas::LINHO)] {
            t.pano(ret(0.0, y, 1920.0, h), &tela::Pano { sombra: 0.0, bisel: 0.0, ..if y < 1.0 { pecas::feltro(c) } else { pecas::linho() } });
        }
        for (k, n) in nomes.iter().enumerate() {
            let (x, y) = ((k % 12) as f32 * 160.0, (k / 12) as f32 * 260.0);
            if y < 1040.0 {
                pecas::icone(t, ret(x + 6.0, y + 4.0, 148.0, 148.0), n);
                pecas::icone(t, ret(x + 10.0, y + 156.0, 64.0, 64.0), n);
                pecas::icone(t, ret(x + 84.0, y + 168.0, 40.0, 40.0), n);
                t.texto(vec2(x + 80.0, y + 246.0), &pecas::corpo(17.0, pecas::GIZ).meio(), n);
            }
            let (x, y) = ((k % 24) as f32 * 80.0, 1050.0 + (k / 24) as f32 * 110.0);
            pecas::icone(t, Ret::em_volta(vec2(x + 40.0, y + 36.0), 64.0, 64.0), n);
            pecas::icone(t, Ret::em_volta(vec2(x + 40.0, y + 88.0), 34.0, 34.0), n);
        }
        vec![]
    });
}

/// Tempo de processador de um quadro da interface cheia, montar e enviar, e quanto se espera até a placa
/// terminar: a espera é teto do custo dela, não o custo.
fn medir(p: &mut Prova, f: &Fundo) {
    let op = Opcoes::default();
    for g in &f.m.gnomos {
        p.fig(&format!("gnomo_{}", g.id), &rosto(g));
    }
    let mut m = f.m.clone();
    (m.parte, m.hora) = (Parte::Tarde, 20.0);
    let a = p.mt.gpu.alvo("medida", 1920, 1080, wgpu::TextureFormat::Rgba8Unorm);
    let quem = Some(Alvo::Gnomo(m.gnomos[0].id));
    type Caso = (&'static str, Estado, fn(&mut Painel));
    let casos: [Caso; 7] = [
        // Só balões e faixa: quase tudo é o custo de enviar e esperar.
        ("quase nada", Estado { teatro: true, ..Default::default() }, |_| {}),
        ("vila", Estado::default(), |_| {}),
        ("vila com ficha", Estado { escolhido: quem, ..Default::default() }, |_| {}),
        ("rolo aberto", Estado::default(), |q| q.rolo()),
        ("livro, moradores", Estado::default(), |q| q.livro(Folha::Moradores)),
        ("livro, crônica", Estado::default(), |q| q.livro(Folha::Cronica)),
        ("pausa", Estado::default(), |q| q.pausa()),
    ];
    for (nome, e, abre) in casos {
        let mut q = Painel::novo();
        abre(&mut q);
        let (mut monta, mut envia, mut espera) = (vec![], vec![], vec![]);
        for k in 0..900 {
            if k % 120 == 0 {
                barulho_de_fala(&m, &mut q);
                q.evento(&m, &Evento::Aviso { texto: "Os gorros apontam para o norte. Quem vigia hoje?".into(), tom: Tom::Perigo });
            }
            let t = Instant::now();
            p.t.comecar(1920, 1080, 1.0, DT, Rato { p: vec2(600.0 + k as f32, 760.0), ..Default::default() });
            std::hint::black_box(q.jogo(&mut p.t, &vista(f, &m, &e), &op));
            monta.push(t.elapsed().as_secs_f32() * 1000.0);
            let t = Instant::now();
            let mut enc = p.mt.gpu.dev.create_command_encoder(&Default::default());
            p.t.pintar(&p.mt.gpu, &mut enc, &a.v);
            p.mt.gpu.fila.submit([enc.finish()]);
            envia.push(t.elapsed().as_secs_f32() * 1000.0);
            let t = Instant::now();
            let _ = p.mt.gpu.dev.poll(wgpu::PollType::wait_indefinitely());
            espera.push(t.elapsed().as_secs_f32() * 1000.0);
        }
        let conta = |v: &mut Vec<f32>| {
            v.drain(..60);
            v.sort_by(f32::total_cmp);
            (v[v.len() / 2], v[v.len() * 95 / 100])
        };
        let (a, b, c) = (conta(&mut monta), conta(&mut envia), conta(&mut espera));
        println!("{nome:>18}: jogo() {:.3} ms (95% até {:.3}), pintar() {:.3} (95% até {:.3}), placa {:.3} (95% até {:.3})", a.0, a.1, b.0, b.1, c.0, c.1);
    }
}
