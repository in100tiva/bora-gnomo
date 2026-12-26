//! As cenas do que a vila ganhou na 1.2: arrumar, empilhar, melhorar, vestir a casa, chuva e neve, insetos e sopa.
//! Cada uma começa numa vila da mesma semente, no dia em que a novidade aparece, e só usa mouse e teclado.
use super::{Jogador, adiantar};
use crate::camera::{INICIO, Olhar, lado_livre};
use crate::jogo::Fase;
use glam::{Vec2, Vec3};
use painel::{Alvo, Ferramenta, Objeto, Pedido, ident};
use simula::inseto::Bote;
use simula::{Adorno, Bichos, Coisa, Fazer, Ingrediente, Mundo, Pincel, Pintura, Praga, Preso, Tempo, Tipo, rumo};
use tela::id;
use winit::keyboard::KeyCode;

/// Pontos da clareira em caracol, do meio para fora.
fn caracol(de: f32) -> impl Iterator<Item = Vec2> {
    (0..400).map(move |k| rumo(k as f32 * 47.0) * (de + k as f32 * 0.035)).take_while(|p| p.length() < 18.0)
}

impl Jogador {
    /// Uma vila que o jogador automático levou até o dia e a hora, com o depósito cheio.
    fn vila_no_dia(&mut self, dia: u32, hora: f32) -> Result<(), String> {
        let mut m = Mundo::novo(7, self.j.acervo.as_ref().ok_or("sem acervo")?.moldes());
        adiantar(&mut m, dia, hora)?;
        m.estoque = [80, 80, 80, 12, 12];
        self.j.trocar(m);
        self.j.fase = Fase::Vila;
        self.espera();
        self.j.painel.limpar();
        self.olhar(INICIO);
        self.anda(1.0);
        Ok(())
    }

    /// Passa o tempo sem desenhar até `f` valer, por no máximo `segundos`.
    fn ate(&mut self, segundos: f32, f: impl Fn(&Mundo) -> bool) -> bool {
        let m = self.mundo();
        for _ in 0..(segundos * 30.0) as u32 {
            if f(m) {
                break;
            }
            m.passar(1.0 / 30.0);
            m.eventos.clear();
        }
        let deu = f(m);
        self.anda(0.3);
        deu
    }

    /// Tira a luva da frente, para a foto.
    fn afasta(&mut self) {
        self.j.e.px = Vec2::new(0.97, 0.62) * Vec2::new(self.alvo.w as f32, self.alvo.h as f32);
        self.anda(0.3);
    }

    /// Aperta `k` com a tecla `segura` embaixo, como Shift Z.
    fn com(&mut self, segura: KeyCode, k: KeyCode, espera: f32) {
        self.j.teclas.insert(segura);
        self.tecla(k, espera);
        self.j.teclas.remove(&segura);
    }

    /// Para o mouse em cima do botão `i`, sem apertar.
    fn paira(&mut self, i: u64) {
        if let Some(b) = self.j.tela.onde(i) {
            self.j.e.px = b.meio() * self.j.tela.k;
        }
        self.anda(0.6);
    }

    /// Aperta com o mouse o botão `i` da interface.
    fn aperta(&mut self, i: u64) -> bool {
        let Some(b) = self.j.tela.onde(i) else { return false };
        self.j.e.px = b.meio() * self.j.tela.k;
        self.anda(0.05);
        self.botao(true);
        self.anda(0.05);
        self.botao(false);
        self.anda(0.4);
        true
    }

    /// Abre a ficha do lugar com um clique nele, de perto.
    fn abre_ficha(&mut self, l: u32, dist: f32) -> bool {
        let Some(p) = self.mundo().lugar(l).map(|l| l.p) else { return false };
        self.olhar(Olhar::novo(p.x, p.y, dist, self.giro_livre(p), 0.0));
        self.toca(move |r| r.chao(p.x, p.y) + Vec3::Y * 0.7);
        self.anda(0.6);
        self.j.mao.escolhido == Some(Alvo::Lugar(l))
    }

    fn inseto(&self) -> Vec3 {
        self.vila().atores.capsulas.iter().find(|c| matches!(c.quem, Alvo::Inseto(_))).map_or(Vec3::ZERO, |c| (c.a + c.b) * 0.5)
    }
    /// De onde se vê `p` sem obra na frente, o mais perto possível do giro de sempre.
    fn giro_livre(&self, p: Vec2) -> f32 {
        let cheios: Vec<_> = self.vila().mundo.lugares.iter().map(|l| (l.p, l.tipo.raio())).collect();
        lado_livre(p, 11.0, INICIO.giro, 0.0, &cheios)
    }

    /// Mudar, girar, abrir caminho, levantar morro, tirar, empilhar, melhorar e vestir a casa.
    pub(super) fn cena_vila(&mut self) -> Result<(), String> {
        let r = self;
        r.vila_no_dia(5, 9.0)?;
        // Com o rolo de obras aberto a mesma tecla fecha um e abre o outro.
        r.tecla(KeyCode::KeyB, 0.6);
        r.tecla(KeyCode::KeyT, 0.6);
        r.foto("arrumar");
        let deu = r.j.mao.arruma == Some(Ferramenta::Mover);
        r.confere(deu, "T pega a ferramenta de mudar as coisas de lugar");

        // Um lance da cerca que já estava lá, arrastado com um quarto de volta no meio do caminho.
        let m = r.mundo();
        let cercas = (0..m.mapa.enfeites.len()).filter(|k| m.mapa.enfeites[*k].nome == "cerca_fosforo" && m.se_muda(Coisa::Enfeite(*k)));
        let k = cercas.min_by(|a, b| m.mapa.enfeites[*a].p.length().total_cmp(&m.mapa.enfeites[*b].p.length())).ok_or("a vila não tem cerca")?;
        let (cerca, de) = (Coisa::Enfeite(k), m.mapa.enfeites[k]);
        // A câmera olha de frente para a cerca já virada, sem obra no meio: a foto tem que mostrá-la.
        let giro = de.giro + 90.0;
        let na_frente = |d: Vec2| d.dot(rumo(giro)) > 0.0 && d.perp_dot(rumo(giro)).abs() < 3.0;
        let a_vista = |p: Vec2| !m.lugares.iter().any(|l| na_frente(l.p - p));
        let para = caracol(4.0).find(|p| (3.5..10.0).contains(&p.distance(de.p)) && a_vista(*p) && m.cabe_coisa(cerca, *p).is_ok()).ok_or("não há chão livre")?;
        let antes = m.contas.mudancas;
        // Os dois lugares à vista: a barra das ferramentas tapa o pé da tela.
        let meio = (de.p + para) * 0.5;
        r.olhar(Olhar::novo(meio.x, meio.y, 20.0, giro, 0.0));
        r.leva(move |r| r.chao(de.p.x, de.p.y) + Vec3::Y * 0.4, 0.4);
        r.botao(true);
        let pegou = r.j.mao.previa.is_some_and(|q| q.o == Objeto::Muda(cerca));
        r.leva(move |r| r.chao(para.x, para.y), 0.5);
        r.tecla(KeyCode::KeyR, 0.3);
        r.foto("cerca_na_mao");
        r.botao(false);
        r.anda(0.4);
        r.foto("cerca_mudada");
        let m = r.mundo();
        let nova = m.mapa.enfeites.iter().find(|e| e.nome == de.nome && e.p.distance(para) < 1.6).map(|e| (e.giro - de.giro).rem_euclid(360.0));
        let deu = pegou && m.contas.mudancas == antes + 1 && nova.is_some_and(|g| (g - 90.0).abs() < 1.0);
        r.confere(deu, "a cerca vai arrastada para outro canto, com um quarto de volta");
        let esta = move |m: &Mundo, p: Vec2, vao: f32| m.mapa.enfeites.iter().any(|e| e.nome == de.nome && e.p.distance(p) < vao);
        r.tecla(KeyCode::KeyZ, 0.4);
        r.foto("desfeita");
        let voltou = esta(r.mundo(), de.p, 0.01) && !esta(r.mundo(), para, 1.6);
        r.com(KeyCode::ShiftLeft, KeyCode::KeyZ, 0.4);
        let deu = voltou && esta(r.mundo(), para, 1.6) && !esta(r.mundo(), de.p, 0.01);
        r.confere(deu, "Z devolve a cerca ao lugar de antes, e Shift Z leva de novo");

        // Com a ferramenta na mão o espaço para só o tempo: o pincel continua valendo.
        r.tecla(KeyCode::Space, 0.4);
        let antes = r.mundo().hora;

        // Um pedaço reto de relva, longe da água e das obras.
        let m = r.mundo();
        let reta = |p: Vec2, giro: f32| (0..=10).map(move |k| p + rumo(giro) * (k as f32 * 0.45 - 2.25));
        let limpo = |q: Vec2| m.mapa.solo(q)[0] < 0.25 && m.mapa.dist_riacho(q) > 5.0 && q.length() > 6.5 && q.length() < 18.0 && m.lugares.iter().all(|l| l.p.distance(q) > l.tipo.raio() + 0.9);
        let (meio, giro) = caracol(7.0).flat_map(|p| [0.0, 45.0, 90.0, 135.0].map(|g| (p, g))).find(|&(p, g)| reta(p, g).all(limpo)).ok_or("não há relva livre")?;
        let (a, b) = (meio - rumo(giro) * 2.2, meio + rumo(giro) * 2.2);
        r.olhar(Olhar::novo(meio.x, meio.y, 16.0, 14.0, 0.0));
        let risca = |r: &mut Jogador, tecla, nome: &str| {
            r.tecla(tecla, 0.15);
            r.leva(move |r| r.chao(a.x, a.y), 0.25);
            r.botao(true);
            r.leva(move |r| r.chao(b.x, b.y), 0.5);
            r.foto(nome);
            r.botao(false);
        };
        risca(r, KeyCode::Digit2, "caminho");
        let deu = r.j.mao.arruma == Some(Ferramenta::Pincel(Pincel::Caminho)) && r.mundo().mapa.solo(meio)[0] > 0.6;
        r.confere(deu, "o pincel de caminho abre terra batida por onde passa");
        let deu = r.j.quieto && r.mundo().hora == antes && !r.j.painel.parado();
        r.confere(deu, "com a ferramenta na mão o espaço para o tempo, sem abrir a pausa");
        r.tecla(KeyCode::Space, 0.4);
        let andou = r.mundo().hora > antes;
        r.tecla(KeyCode::KeyZ, 0.3);
        let limpou = r.mundo().mapa.solo(meio)[0] < 0.3;
        r.com(KeyCode::ShiftLeft, KeyCode::KeyZ, 0.3);
        let deu = andou && limpou && r.mundo().mapa.solo(meio)[0] > 0.6;
        r.confere(deu, "um Z apaga a pincelada inteira, e Shift Z risca de novo");
        r.tecla(KeyCode::Digit4, 0.15);
        r.leva(move |r| r.chao(meio.x, meio.y), 0.25);
        r.botao(true);
        r.anda(1.6);
        r.botao(false);
        r.foto("morro");
        // O ponto mais alto é o de onde a mão não saiu, mesmo com a câmera subindo junto com o chão.
        let m = r.mundo();
        let topo = (0..441).map(|k| meio + Vec2::new((k % 21) as f32 - 10.0, (k / 21) as f32 - 10.0) * 0.3).max_by(|a, b| m.mapa.morro(*a).total_cmp(&m.mapa.morro(*b)));
        let deu = m.no_alto(meio) && topo.is_some_and(|p| p.distance(meio) < 0.45);
        r.confere(deu, "segurar o pincel de subir levanta um morro debaixo da mão");
        r.j.teclas.insert(KeyCode::ControlLeft);
        r.botao(true);
        r.anda(2.2);
        r.botao(false);
        r.foto("ctrl_cava");
        r.j.teclas.clear();
        let deu = !r.mundo().no_alto(meio);
        r.confere(deu, "com Ctrl o mesmo pincel cava");
        // A câmera ainda desliza depois que se solta o D, e a mão desliza com ela.
        r.botao(true);
        r.j.teclas.insert(KeyCode::KeyD);
        r.anda(0.3);
        r.j.teclas.clear();
        r.anda(1.0);
        let deu = r.pixel(r.j.mao.chao).distance(r.j.e.px) < r.alvo.h as f32 * 0.02;
        r.confere(deu, "andando com a câmera, o pincel vai junto com a mão");
        r.botao(false);
        r.tecla(KeyCode::KeyZ, 0.3);
        r.olhar(Olhar::novo(meio.x, meio.y, 16.0, 14.0, 0.0));
        risca(r, KeyCode::Digit3, "relva");
        let deu = r.mundo().mapa.solo(meio)[0] < 0.3;
        r.confere(deu, "o de relva fecha o caminho de novo");

        // Tirar da vila um enfeite que já estava lá.
        r.tecla(KeyCode::Digit1, 0.2);
        let m = r.mundo();
        let k = (0..m.mapa.enfeites.len()).filter(|k| m.se_muda(Coisa::Enfeite(*k)) && m.mapa.enfeites[*k].nome == "cerca_fosforo").min_by(|a, b| m.mapa.enfeites[*a].p.length().total_cmp(&m.mapa.enfeites[*b].p.length())).ok_or("a vila não tem cerca")?;
        let (p, antes) = (m.mapa.enfeites[k].p, m.mapa.enfeites.len());
        r.olhar(Olhar::novo(p.x, p.y, 16.0, 14.0, 0.0));
        r.toca(move |r| r.chao(p.x, p.y) + Vec3::Y * 0.4);
        r.tecla(KeyCode::KeyX, 0.3);
        let deu = r.mundo().mapa.enfeites.len() == antes - 1;
        r.confere(deu, "X tira da vila o que está na mão");
        r.tecla(KeyCode::KeyZ, 0.3);
        r.toca(move |r| r.chao(p.x, p.y) + Vec3::Y * 0.4);
        let pegou = r.j.mao.previa.is_some();
        r.com(KeyCode::ShiftLeft, KeyCode::KeyZ, 0.3);
        let largou = pegou && r.j.mao.previa.is_none() && r.mundo().mapa.enfeites.len() == antes;
        r.com(KeyCode::ShiftLeft, KeyCode::KeyZ, 0.3);
        let deu = largou && r.mundo().mapa.enfeites.len() == antes - 1;
        r.confere(deu, "com uma coisa na mão Shift Z só a larga, e de mão vazia refaz");
        r.tecla(KeyCode::Escape, 0.3);
        let deu = r.j.mao.arruma.is_none() && !r.j.painel.parado();
        r.confere(deu, "Esc larga a ferramenta sem pausar o jogo");

        // Lugar certo rende mais: a conta aparece com a obra ainda na mão, e é a que vale depois do clique.
        let soma = |m: &Mundo, p: Vec2| m.bonus(Tipo::Canteiro, p, None).iter().map(|b| b.quanto).sum::<f32>();
        let m = r.mundo();
        let beira = caracol(8.0).filter(|p| m.cabe(Tipo::Canteiro, *p).is_ok()).max_by(|a, b| soma(m, *a).total_cmp(&soma(m, *b))).ok_or("não há chão livre")?;
        let promete = soma(m, beira);
        r.j.pedir(Pedido::Obra(Some(Tipo::Canteiro)));
        r.olhar(Olhar::novo(beira.x, beira.y, 16.0, r.giro_livre(beira), 0.0));
        r.leva(move |r| r.chao(beira.x, beira.y), 0.3);
        r.anda(0.2);
        r.foto("conta_do_lugar");
        r.toca(move |r| r.chao(beira.x, beira.y));
        let deu = promete > 0.2 && r.mundo().lugares.iter().any(|l| l.tipo == Tipo::Canteiro && l.p.distance(beira) < 0.6 && (l.bonus - promete).abs() < 0.01);
        r.confere(deu, "a lata no lugar certo ganha o que a conta prometeu antes do clique");

        // Predinho: o primeiro sai do rolo, os outros vão por cima.
        r.tecla(KeyCode::KeyB, 0.6);
        r.foto("rolo_obras");
        r.aperta(ident("bolso", Tipo::Predio as u32));
        let deu = r.j.mao.previa.is_some_and(|q| q.o == Objeto::Obra(Tipo::Predio));
        r.confere(deu, "o bolso do rolo põe o predinho na mão");
        // A vila do dia 5 pode já ter um: este é outro, longe de cima dele.
        let livre = caracol(5.0).find(|p| r.vila().mundo.empilha(Tipo::Predio, *p).is_none() && r.vila().mundo.cabe(Tipo::Predio, *p).is_ok()).ok_or("não há chão livre")?;
        r.olhar(Olhar::novo(livre.x, livre.y, 15.0, 14.0, 0.0));
        let mut giros = vec![];
        for andar in 0..3 {
            if andar > 0 {
                r.j.pedir(Pedido::Obra(Some(Tipo::Predio)));
            }
            r.leva(move |r| r.chao(livre.x, livre.y), 0.3);
            if andar == 0 {
                r.tecla(KeyCode::KeyR, 0.1);
            }
            r.anda(0.2);
            giros.push(r.j.mao.previa.map_or(0.0, |q| q.giro));
            r.foto(&format!("andar{}_na_mao", andar + 1));
            r.toca(move |r| r.chao(livre.x, livre.y));
            r.anda(0.8);
            // A obra acaba agora: esperar martelo não prova nada aqui.
            for l in r.mundo().lugares.iter_mut().filter(|l| l.tipo == Tipo::Predio) {
                l.obra = l.obra.max(0.999);
                l.reforma = l.reforma.map(|_| 0.999);
            }
            r.mundo().estoque = [80, 80, 80, 12, 12];
            r.ate(12.0, |m| m.lugares.iter().all(|l| l.tipo != Tipo::Predio || l.em_obra().is_none()));
        }
        r.anda(1.2);
        r.foto("predio");
        let deu = r.mundo().lugares.iter().filter(|l| l.tipo == Tipo::Predio && l.p.distance(livre) < 1.0).map(|l| (l.nivel, l.camas())).eq([(2, 9)]);
        r.confere(deu, "três caixinhas viram um predinho só, de três andares e nove camas");
        r.confere(giros[1] == giros[0] && giros[2] == giros[0], "depois que se gira uma, a próxima já vem virada igual");

        // Melhorar pela ficha.
        let lenheiro = r.mundo().lugares.iter().filter(|l| l.tipo == Tipo::Lenheiro).min_by_key(|l| l.nivel).map(|l| (l.id, l.nivel)).ok_or("sem lenheiro")?;
        r.abre_ficha(lenheiro.0, 13.0);
        r.foto("ficha_lenheiro");
        r.paira(id("mandar fazer"));
        r.foto("antes_e_depois");
        let deu = r.vila().cenario.sonho == Some(lenheiro.0);
        r.confere(deu, "com o mouse no botão a obra mostra como fica no próximo nível");
        r.aperta(id("mandar fazer"));
        r.anda(0.5);
        r.foto("melhorando");
        let deu = r.mundo().lugar(lenheiro.0).is_some_and(|l| l.reforma.is_some());
        r.confere(deu, "a ficha do lenheiro manda melhorar");
        let deu = r.ate(150.0, |m| m.lugar(lenheiro.0).is_some_and(|l| l.nivel == lenheiro.1 + 1));
        r.anda(1.0);
        r.foto("melhorado");
        r.confere(deu, "e os gnomos terminam a melhoria sozinhos");

        // Vestir a bota.
        let bota = r.mundo().lugares.iter().find(|l| l.tipo == Tipo::Bota).map(|l| l.id).ok_or("sem bota")?;
        r.abre_ficha(bota, 15.0);
        r.aperta(id("enfeitar"));
        r.mundo().estoque = [80, 80, 80, 12, 12];
        r.aperta(ident(Pintura::Parede.nome(), 5));
        r.aperta(ident(Pintura::Porta.nome(), 2));
        for k in 0..4 {
            let tem = r.mundo().lugar(bota).is_some_and(|l| l.cara.tem(Adorno::TODOS[k]));
            if !tem {
                r.aperta(ident("adorno", k as u32));
            }
        }
        r.anda(0.6);
        r.foto("bota_vestida");
        let deu = r.mundo().lugar(bota).is_some_and(|l| l.cara.cores[Pintura::Parede as usize] == 5 && l.cara.cores[Pintura::Porta as usize] == 2 && Adorno::TODOS[..4].iter().all(|a| l.cara.tem(*a)));
        r.confere(deu, "tinta e enfeite escolhidos na ficha vão para a casa");
        r.aperta(id("levar esta cara"));
        let cara = r.mundo().lugar(bota).map(|l| l.cara).ok_or("sem bota")?;
        let casa = r.mundo().lugares.iter().filter(|l| l.tipo.casa() && l.pronto() && l.id != bota).min_by(|a, b| a.p.length().total_cmp(&b.p.length())).map(|l| (l.id, l.p, l.cara)).ok_or("só há a bota")?;
        r.olhar(Olhar::novo(casa.1.x, casa.1.y, 15.0, r.giro_livre(casa.1), 0.0));
        r.leva(move |r| r.chao(casa.1.x, casa.1.y) + Vec3::Y * 0.8, 0.4);
        r.anda(0.3);
        r.foto("vestindo");
        r.toca(move |r| r.chao(casa.1.x, casa.1.y) + Vec3::Y * 0.8);
        let vestiu = r.mundo().lugar(casa.0).is_some_and(|l| l.cara == cara);
        r.tecla(KeyCode::KeyZ, 0.3);
        let deu = vestiu && r.mundo().lugar(casa.0).is_some_and(|l| l.cara == casa.2);
        r.confere(deu, "a cara da bota veste outra casa com um clique, e Z devolve a dela");
        r.tecla(KeyCode::Escape, 0.3);

        // O pedido que não serve agora dá a vez ao próximo.
        let antes = r.mundo().desejo;
        r.aperta(id("adiar o pedido"));
        r.anda(0.5);
        r.foto("pedido_depois");
        let deu = r.mundo().desejo != antes;
        r.confere(deu, "Depois troca o pedido da vila por outro");
        Ok(())
    }

    /// Um dia de chuva e um de neve.
    pub(super) fn cena_tempo(&mut self) -> Result<(), String> {
        let r = self;
        r.vila_no_dia(3, 10.5)?;
        r.anda(1.5);
        r.foto("chuva");
        let m = r.mundo();
        let lata = m.lugares.iter().find(|l| l.tipo == Tipo::Canteiro && !l.coberto).ok_or("sem lata")?;
        let deu = m.tempo == Tempo::Chuva && m.chove() && m.molhado > 0.5 && m.clima_no(lata) > 0.0;
        r.confere(deu, "no terceiro dia chove, o chão molha e a lata cresce mais depressa");

        r.vila_no_dia(8, 9.5)?;
        r.anda(1.5);
        r.foto("neve");
        let m = r.mundo();
        let deu = m.tempo == Tempo::Neve && m.queda().1 > 0.0 && m.neve > 0.4;
        r.confere(deu, "no oitavo dia neva e a neve fica no chão");
        let deu = r.ate(90.0, |m| m.gnomos.iter().any(|g| matches!(g.fazer, Fazer::Varrer(_)) && g.t > 0.8));
        let q = r.mundo().gnomos.iter().find(|g| matches!(g.fazer, Fazer::Varrer(_))).map_or(Vec2::ZERO, |g| g.p);
        r.olhar(Olhar::novo(q.x, q.y, 9.0, 14.0, -4.0));
        r.afasta();
        r.foto("varrendo");
        r.confere(deu, "na neve alguém pega a vassoura");
        // De noite, com e sem lenha.
        adiantar(r.mundo(), 8, 20.5)?;
        r.olhar(INICIO);
        r.anda(1.0);
        r.foto("noite_de_neve");
        Ok(())
    }

    /// A fila de formigas, o besouro e o conserto.
    pub(super) fn cena_insetos(&mut self) -> Result<(), String> {
        let r = self;
        r.vila_no_dia(5, 9.0)?;
        let m = r.mundo();
        (m.insetos, m.praga) = (vec![], None);
        m.soltar_praga(Praga::Formiga, 2);
        let deu = r.ate(90.0, |m| m.insetos.iter().any(|i| i.fazer == Bote::Comer));
        let q = r.mundo().insetos.iter().find(|i| i.fazer == Bote::Comer).map_or(Vec2::ZERO, |i| i.p);
        r.olhar(Olhar::novo(q.x, q.y, 11.0, 14.0, -2.0));
        r.foto("formigas");
        r.confere(deu, "a fila de formigas chega ao monte de cogumelos");
        let antes = r.mundo().contas.insetos;
        r.toca(|r| r.inseto());
        r.anda(0.3);
        r.foto("peteleco");
        let deu = r.mundo().contas.insetos == antes + 1;
        r.confere(deu, "um peteleco espanta a formiga");

        // O besouro, pego com a mão.
        let m = r.mundo();
        m.insetos.clear();
        m.soltar_praga(Praga::Besouro, 2);
        let deu = r.ate(120.0, |m| m.insetos.iter().any(|i| i.alvo.and_then(|a| m.lugar(a)).is_some_and(|l| i.fazer == Bote::Comer && l.dano > 0.3)));
        let q = r.mundo().insetos.first().map_or(Vec2::ZERO, |i| i.p);
        let giro = r.giro_livre(q);
        r.olhar(Olhar::novo(q.x, q.y, 11.0, giro, -2.0));
        r.anda(0.4);
        r.foto("besouro");
        r.confere(deu, "o besouro acha uma construção de madeira e rói");
        r.leva(|r| r.inseto(), 0.3);
        r.botao(true);
        r.anda(0.4);
        let mao = matches!(r.mundo().mao.first(), Some(Preso::Inseto(_)));
        r.anda(0.4);
        // O dedo segura pelo traseiro, 0,45 acima do meio do corpo.
        let dedo = r.pixel(r.inseto() + Vec3::Y * 0.45);
        let preso = dedo.distance(r.j.e.px) < r.alvo.h as f32 * 0.03;
        r.foto("besouro_na_mao");
        r.confere(mao && preso, "o besouro vem pendurado no dedo");
        r.olhar(Olhar::novo(q.x, q.y, 20.0, giro, -2.0));
        let longe = q + rumo(giro + 90.0) * 3.0;
        r.leva(move |r| r.chao(longe.x, longe.y), 0.15);
        r.botao(false);
        r.anda(0.2);
        r.foto("besouro_no_ar");
        let deu = mao && r.mundo().insetos.iter().all(|i| matches!(i.fazer, Bote::Voar | Bote::Tonto | Bote::Fugir));
        r.confere(deu, "e vai embora arremessado");
        let l = r.mundo().lugares.iter().filter(|l| l.dano > 0.1).map(|l| (l.id, l.p)).next().ok_or("ninguém foi mordido")?;
        let deu = r.ate(60.0, |m| m.lugar(l.0).is_some_and(|l| l.remendo && l.dano == 0.0));
        r.olhar(Olhar::novo(l.1.x, l.1.y, 9.5, giro, -2.0));
        r.afasta();
        r.foto("remendo");
        r.confere(deu, "quem está à toa remenda a mordida sozinho, e o retalho fica à vista");

        // Outro vem e ninguém espanta.
        let m = r.mundo();
        m.insetos.clear();
        m.soltar_praga(Praga::Besouro, 2);
        let deu = r.ate(180.0, |m| m.lugares.iter().any(|l| l.quebrado()));
        r.confere(deu, "sem ninguém para espantar, ele quebra a construção");
        let l = r.mundo().lugares.iter().find(|l| l.quebrado()).map(|l| l.id).ok_or("nada quebrou")?;
        r.mundo().insetos.clear();
        let abriu = r.abre_ficha(l, 12.0);
        r.foto("quebrada");
        r.mundo().estoque = [80, 80, 80, 12, 12];
        r.aperta(id("mandar fazer"));
        let deu = abriu && r.mundo().lugar(l).is_some_and(|l| l.conserto.is_some() || !l.quebrado());
        r.confere(deu, "a ficha do que quebrou manda consertar");
        let deu = r.ate(150.0, |m| m.lugar(l).is_some_and(|l| l.pronto()));
        r.anda(0.6);
        r.foto("consertada");
        r.confere(deu, "e os gnomos deixam de pé outra vez");

        // Quem não quer saber de bicho desliga nas opções, no meio da partida.
        r.mundo().soltar_praga(Praga::Formiga, 1);
        r.tecla(KeyCode::Escape, 0.6);
        r.aperta(id("Opções"));
        r.aperta(ident("Bichos do mato", 2));
        r.foto("sem_bichos");
        r.aperta(id("pronto"));
        r.aperta(id("Voltar para a vila"));
        r.anda(0.4);
        // Quem já tinha chegado vai embora, e o que ia chegar não chega.
        let m = r.mundo();
        let largam = |m: &Mundo| m.bichos == Bichos::Longe && m.insetos.iter().all(|i| i.fazer == Bote::Fugir);
        let foram = largam(m);
        m.praga = Some((Praga::Besouro, 0.0, 1));
        r.anda(0.3);
        let m = r.mundo();
        let deu = foram && largam(m) && m.praga.is_none() && !r.j.painel.parado();
        r.confere(deu, "com os bichos longe, nas opções, quem veio vai embora e ninguém mais vem");
        r.j.op.bichos = 0;
        Ok(())
    }

    /// Da mata para a panela: uma sopa boa e uma ruim.
    pub(super) fn cena_sopa(&mut self) -> Result<(), String> {
        let r = self;
        r.vila_no_dia(2, 9.0)?;
        r.mundo().despensa = [0; 6];
        r.tecla(KeyCode::KeyP, 0.7);
        let deu = r.mundo().lugares.first().is_some_and(|l| l.tipo == Tipo::Fogueira) && r.j.mao.escolhido.is_some();
        r.confere(deu, "P abre a panela");
        r.foto("panela_vazia");
        let antes = r.mundo().contas.buscas;
        r.aperta(ident("lado da mata", 0));
        let deu = r.mundo().contas.buscas == antes + 1;
        r.confere(deu, "a ficha da panela manda alguém buscar na mata");
        let deu = r.ate(150.0, |m| m.despensa.iter().sum::<u32>() >= 2);
        r.confere(deu, "e ele volta com dois ingredientes para a despensa");
        for (mistura, receita, nome) in [
            ([Ingrediente::Bolota, Ingrediente::Mel, Ingrediente::Bolota], 4, "boa"),
            ([Ingrediente::Mel, Ingrediente::Amora, Ingrediente::Amora], 9, "ruim"),
        ] {
            let m = r.mundo();
            (m.despensa, m.estoque, m.sopa) = ([3; 6], [80, 80, 80, 12, 12], None);
            // Meio-dia, com todo mundo por perto.
            r.anda(0.2);
            for q in mistura {
                r.aperta(ident("despensa", q as u32));
            }
            r.foto(&format!("panela_{nome}"));
            r.aperta(id("mexer"));
            let deu = r.mundo().panela.fogo.is_some();
            r.confere(deu, "Mexer acende o fogo debaixo da panela");
            let mexe = r.ate(40.0, |m| m.sopa.is_some() || m.gnomos.iter().any(|g| g.fazer == Fazer::Mexer && g.t > 1.0));
            let q = r.mundo().gnomos.iter().find(|g| g.fazer == Fazer::Mexer).map_or(Vec2::ZERO, |g| g.p);
            r.olhar(Olhar::novo(q.x * 0.5, q.y * 0.5, 9.0, 60.0, -2.0));
            r.afasta();
            r.foto(&format!("mexendo_{nome}"));
            let pronta = r.ate(60.0, |m| m.sopa.is_some());
            let m = r.mundo();
            let deu = mexe && pronta && m.sopa.is_some_and(|s| s.0 == receita) && m.receitas[usize::from(receita)] && simula::sopa::da_sopa(receita).2 == (nome == "boa");
            r.confere(deu, &format!("a sopa {nome} sai da panela, vale para a vila e entra no livro"));
            r.anda(1.0);
            r.foto(&format!("sopa_{nome}"));
        }
        // Da segunda vez não se adivinha: a receita vai do livro para a panela.
        let m = r.mundo();
        (m.despensa, m.sopa) = ([3; 6], None);
        r.aperta(id("ver as receitas"));
        r.anda(0.6);
        r.foto("receitas");
        r.aperta(ident("receita", 4));
        r.anda(0.6);
        r.foto("receita_na_panela");
        let deu = r.mundo().panela.dentro.len() == 3 && !r.j.painel.parado();
        r.confere(deu, "clicar na receita do livro enche a panela");
        Ok(())
    }
}
