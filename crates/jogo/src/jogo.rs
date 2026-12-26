//! O jogo inteiro, sem saber se está numa janela ou numa foto: recebe entrada, anda e pinta um quadro.
use crate::acervo::{Acervo, Progresso};
use crate::atores;
use crate::camera::{INICIO, Olhar, Orbita, lado_livre};
use crate::figuras::{self, Carinhas, Fixa};
use crate::guarda;
use crate::mao::{self, Entrada, Feito, Mao, Objeto, Previa};
use crate::sons::Sons;
use crate::titulo;
use crate::vila::Vila;
use gente::Dedos;
use glam::{Vec2, Vec3, vec2, vec4};
use motor::{Cena, Gpu, Motor, Reserva};
use painel::{Alvo, FERRAMENTAS, Ferramenta, Folha, Opcoes, Painel, Pedido, Resumo, Vista};
use simula::{Coisa, Evento, Mundo, Parte, Tipo, Tom};
use som::{Efeito, Musica};
use std::collections::HashSet;
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use tela::{Rato, Tela};
use winit::keyboard::KeyCode;

/// Quantas vezes mais rápido passa a noite pulada.
const PULO: f32 = 16.0;
/// Pressa da câmera na despedida.
const PRESSA_DE_TEATRO: f32 = 1.1;
/// Manhã do balanço, depois da Noite das Quatro Meias.
const DIA_DO_FIM: u32 = 11;

pub enum Fase {
    /// Os modelos estão sendo costurados em outro fio.
    Esperando(Arc<Progresso>, Receiver<(Acervo, Reserva)>),
    /// As figuras da interface que ainda faltam. Vão aos poucos: numa placa fraca, todas num quadro só
    /// deixariam a janela sem responder.
    Retratando(std::vec::IntoIter<Fixa>),
    Titulo,
    Abertura(f32),
    Vila,
}

pub struct Jogo {
    pub mt: Motor,
    pub tela: Tela,
    pub painel: Painel,
    pub sons: Sons,
    pub op: Opcoes,
    pub fase: Fase,
    pub acervo: Option<Acervo>,
    pub vila: Option<Vila>,
    pub orb: Orbita,
    pub mao: Mao,
    pub e: Entrada,
    pub teclas: HashSet<KeyCode>,
    /// O jogador mandou fechar.
    pub sair: bool,
    /// A janela está na frente e o mouse está nela.
    pub em_foco: bool,
    pub dentro: bool,
    carinhas: Carinhas,
    /// Onde cada gesto da luva toca o mundo, dentro da figura dele.
    luvas: Vec<(Dedos, Vec2)>,
    /// Lado da luva na tela, em pontos. Encolhe em cima da interface para não tapar o que aponta.
    luva: f32,
    /// O que o título mostra da vila guardada.
    pub resumo: Option<Resumo>,
    seguindo: bool,
    pulando: bool,
    /// O jogador parou o tempo para arrumar a vila. Vale enquanto houver o que arrumar na mão.
    pub quieto: bool,
    pub foto: bool,
    confirma: bool,
    anda_menu: Vec2,
    /// Grava em disco? O robô joga sem encostar na partida do jogador.
    grava: bool,
    /// O que está sendo gravado em outro fio.
    pub discos: Vec<(&'static str, JoinHandle<Result<(), String>>)>,
    /// O jogador já mandou fechar uma vez e a vila não gravou.
    insistiu: bool,
    /// De onde a barra de espera parte quando faltam só os moradores.
    barra: f32,
}

/// O que se lê enquanto os modelos são feitos, só na primeira vez.
const COSTURA: [&str; 6] = ["Escolhendo os retalhos", "Engraxando a bota", "Costurando chapéus", "Plantando cogumelos", "Acordando os gnomos", "Acordando os gnomos de novo"];

/// Começa um quadro liso, da cor da tela de espera.
pub fn fundo(gpu: &Gpu, alvo: &wgpu::TextureView) -> wgpu::CommandEncoder {
    let mut enc = gpu.dev.create_command_encoder(&Default::default());
    let liso = wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.075, g: 0.10, b: 0.105, a: 1.0 }), store: wgpu::StoreOp::Store };
    enc.begin_render_pass(&wgpu::RenderPassDescriptor { color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: alvo, depth_slice: None, resolve_target: None, ops: liso })], ..Default::default() });
    enc
}

fn escala(o: &Opcoes) -> f32 {
    [0.58, 0.72, 1.0][o.qualidade.min(2) as usize]
}

pub fn texturas() -> Vec<forja::material::Textura> {
    motor::texturas::com_cache(guarda::pasta(), u64::from_str_radix(env!("CHAVE_TEXTURAS"), 16).unwrap_or(0), 512)
}

/// A parte demorada de abrir: as texturas e os desenhistas. Não encosta na janela, e por isso pode correr em outro fio.
pub fn montar(gpu: Gpu, formato: wgpu::TextureFormat, w: u32, h: u32, op: &Opcoes) -> (Motor, Tela) {
    let mt = Motor::novo(gpu, Reserva::default(), &texturas(), formato, w, h, escala(op));
    let tela = Tela::nova(&mt.gpu, mt.texturas(), formato);
    (mt, tela)
}

impl Jogo {
    pub fn novo((mt, tela): (Motor, Tela), op: Opcoes, com_som: bool, grava: bool) -> Jogo {
        let (prog, (tx, rx)) = (Arc::new(Progresso::default()), channel());
        let p = prog.clone();
        std::thread::spawn(move || {
            let mut reserva = Reserva::default();
            let a = Acervo::abrir(&guarda::pasta().join("acervo"), &mut reserva, &p);
            let _ = tx.send((a, reserva));
        });
        let mut sons = Sons::abrir(com_som);
        sons.volumes(&op);
        Jogo {
            mt,
            tela,
            painel: Painel::novo(),
            sons,
            op,
            fase: Fase::Esperando(prog, rx),
            acervo: None,
            vila: None,
            orb: Orbita::nova(INICIO),
            mao: Mao::nova(),
            e: Entrada::default(),
            teclas: HashSet::new(),
            sair: false,
            em_foco: true,
            dentro: true,
            carinhas: Carinhas::default(),
            luvas: vec![],
            luva: painel::LUVA[0],
            resumo: if grava { guarda::resumo() } else { None },
            seguindo: false,
            pulando: false,
            quieto: false,
            foto: false,
            confirma: false,
            anda_menu: Vec2::ZERO,
            grava,
            discos: vec![],
            insistiu: false,
            barra: 0.0,
        }
    }

    pub fn redimensionar(&mut self, w: u32, h: u32) {
        self.mt.tamanho(w, h, escala(&self.op));
    }

    // ---------- teclado ----------

    pub fn tecla(&mut self, k: KeyCode) {
        use KeyCode::*;
        match k {
            ArrowUp => self.anda_menu.y = -1.0,
            ArrowDown => self.anda_menu.y = 1.0,
            ArrowLeft => self.anda_menu.x = -1.0,
            ArrowRight => self.anda_menu.x = 1.0,
            Enter | NumpadEnter => self.confirma = true,
            F11 => self.opcoes(Opcoes { tela_cheia: !self.op.tela_cheia, ..self.op.clone() }),
            KeyQ => self.e.gira_ja = -1.0,
            KeyE => self.e.gira_ja = 1.0,
            // Um quarto de volta de uma vez.
            KeyR => self.e.gira_ja = 6.0,
            KeyX | Delete => self.e.tira = true,
            _ => {}
        }
        if let Fase::Abertura(t) = &mut self.fase {
            if matches!(k, Escape | Space | Enter) {
                *t = 999.0;
            }
            return;
        }
        let jogando = matches!(self.fase, Fase::Vila);
        match k {
            Escape if self.foto => self.foto = false,
            Escape if self.mao.previa.is_some() && !self.painel.parado() => self.mao.previa = None,
            Escape if self.mao.arruma.is_some() && !self.painel.parado() => self.mao.arrumar(None),
            Escape => {
                if !self.painel.voltar() && jogando {
                    self.painel.pausa();
                }
            }
            _ if !jogando => {}
            // O que está na mão não sai na foto.
            KeyF => (self.foto, self.mao.previa, self.mao.arruma) = (!self.foto, None, None),
            _ if self.foto => {}
            // Quem abre o rolo está trocando de obra: a tira da antiga ficaria por cima dos preços.
            KeyB => {
                (self.mao.previa, self.mao.arruma) = (None, None);
                self.painel.rolo();
            }
            KeyL => self.painel.livro(Folha::Moradores),
            // Com obra, ferramenta ou tinta na mão o espaço para só o tempo: arruma-se sem pressa e sem menu na frente.
            Space if self.arrumando() && !self.painel.parado() => {
                self.quieto = !self.quieto;
                self.sons.solto(if self.quieto { Efeito::AbrirPainel } else { Efeito::FecharPainel }, 0.5);
            }
            Space => self.painel.pausa(),
            KeyN => self.pular_noite(),
            _ if self.painel.parado() => {}
            KeyZ | KeyY => {
                let shift = self.teclas.contains(&ShiftLeft) || self.teclas.contains(&ShiftRight);
                self.pedir(if k == KeyY || shift { Pedido::Refazer } else { Pedido::Desfazer });
            }
            KeyT => self.arrumar(if self.mao.arruma.is_none() { Some(Ferramenta::Mover) } else { None }),
            KeyP => self.abrir_panela(),
            Digit1 | Digit2 | Digit3 | Digit4 | Digit5 | Digit6 if self.mao.arruma.is_some() => {
                let n = [Digit1, Digit2, Digit3, Digit4, Digit5, Digit6].iter().position(|q| *q == k).unwrap_or(0);
                self.arrumar(Some(FERRAMENTAS[n].0));
            }
            _ => {}
        }
    }

    /// Há obra, ferramenta ou tinta na mão?
    fn arrumando(&self) -> bool {
        self.mao.previa.is_some() || self.mao.arruma.is_some() || self.painel.enfeitando()
    }

    /// Começa a arrumar a vila com a ferramenta `f`, troca de ferramenta ou termina.
    fn arrumar(&mut self, f: Option<Ferramenta>) {
        if let Some(v) = &mut self.vila {
            // Quem estava pendurado na mão desce antes: com a ferramenta nela ninguém o soltaria.
            v.mundo.soltar();
        }
        self.seguindo = false;
        self.mao.arrumar(f);
    }

    /// Abre a ficha da fogueira, que é onde fica a panela, ou fecha.
    fn abrir_panela(&mut self) {
        let Some(id) = self.vila.as_ref().and_then(|v| v.mundo.lugares.iter().find(|l| l.tipo == Tipo::Fogueira)).map(|l| l.id) else { return };
        let aberta = self.mao.escolhido == Some(Alvo::Lugar(id));
        self.mao.arrumar(None);
        self.seguindo = false;
        self.mao.escolhido = (!aberta).then_some(Alvo::Lugar(id));
        self.sons.solto(if aberta { Efeito::FecharPainel } else { Efeito::AbrirPainel }, 0.8);
    }

    fn pular_noite(&mut self) {
        if self.vila.as_ref().is_some_and(|v| v.mundo.noite_quieta()) {
            self.pulando = true;
            self.sons.solto(Efeito::Bocejo, 0.8);
        }
    }

    fn opcoes(&mut self, o: Opcoes) {
        self.op = o;
        self.sons.volumes(&self.op);
        self.redimensionar(self.mt.w, self.mt.h);
        if self.grava {
            guarda::gravar_opcoes(&self.op);
        }
    }

    // ---------- partidas ----------

    pub fn trocar(&mut self, mundo: Mundo) {
        let Some(a) = &self.acervo else { return };
        self.carinhas.limpar(&mut self.tela);
        match &mut self.vila {
            Some(v) => v.trocar(mundo, &mut self.mt, a),
            None => self.vila = Some(Vila::nova(mundo, &mut self.mt, a)),
        }
        self.painel.limpar();
        (self.mao, self.seguindo, self.pulando, self.foto) = (Mao::nova(), false, false, false);
        self.mt.cortar();
    }
    /// Os modelos ou os moradores ainda não ficaram prontos.
    pub fn esperando(&self) -> bool {
        matches!(self.fase, Fase::Esperando(..) | Fase::Retratando(_)) || self.vila.as_ref().is_some_and(|v| v.costurando)
    }
    fn gravada(&self) -> Option<Result<Mundo, String>> {
        guarda::abrir_vila(&self.acervo.as_ref()?.moldes()).filter(|_| self.grava)
    }
    /// O título não mostrava a vila porque ela não se deixava ler, e agora ela abre? Então ele passa a mostrar: ela não sai do caminho sem
    /// ninguém perguntar.
    fn soltou(&mut self) -> bool {
        let sabia = self.resumo.is_some();
        if !sabia {
            self.resumo = self.gravada().and_then(Result::ok).as_ref().map(Resumo::de);
        }
        !sabia && self.resumo.is_some()
    }
    fn nova(&self) -> Mundo {
        let semente = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.as_secs());
        Mundo::novo(semente, self.acervo.as_ref().map(Acervo::moldes).unwrap_or_default())
    }
    /// Grava a partida em andamento, em outro fio.
    fn gravar(&mut self, amanheceu: bool) {
        // Uma por vez: duas ao mesmo tempo escreveriam no mesmo arquivo.
        self.conferir_discos(true);
        if let (Fase::Vila, Some(v), true) = (&self.fase, &self.vila, self.grava) {
            self.discos.push(("A vila", guarda::gravar_vila(&v.mundo, amanheceu)));
            self.resumo = Some(Resumo::de(&v.mundo));
        }
    }
    /// Avisa do que não gravou. `todas` espera as que ainda estão no meio. `false` = alguma falhou.
    fn conferir_discos(&mut self, todas: bool) -> bool {
        let mut certo = true;
        for (o_que, fio) in self.discos.extract_if(.., |d| todas || d.1.is_finished()) {
            match fio.join().unwrap_or_else(|_| Err("parou no meio".into())) {
                // Gravou depois de ter falhado: o próximo "sair" volta a avisar antes de fechar.
                Ok(()) => self.insistiu &= o_que != "A vila",
                Err(e) => {
                    certo = false;
                    if let Some(v) = &mut self.vila {
                        v.mundo.eventos.push(Evento::Aviso { texto: format!("{o_que} não foi salva: {e}."), tom: Tom::Perigo });
                    }
                }
            }
        }
        certo
    }
    /// Grava e espera o disco. `false` = não deu, e o aviso já está na tela.
    pub fn guardar(&mut self) -> bool {
        self.gravar(false);
        let certo = self.conferir_discos(true);
        if !certo {
            // Os avisos ficam na vila: com a pausa, o livro ou o modo foto por cima ninguém os leria.
            self.foto = false;
            while self.painel.parado() {
                self.painel.voltar();
            }
        }
        certo
    }
    /// O jogador foi para outra janela: grava, porque pode ser o sistema desligando, que fecha o programa sem pedir.
    pub fn largar(&mut self) {
        self.gravar(false);
    }
    /// Se a vila não gravar, avisa e fica; quem mandar fechar de novo sai mesmo assim.
    pub fn fechar(&mut self) {
        self.sair = self.guardar() || std::mem::replace(&mut self.insistiu, true);
        if !self.sair && let Some(v) = &mut self.vila {
            v.mundo.eventos.push(Evento::Aviso { texto: "Mande sair de novo para fechar sem guardar.".into(), tom: Tom::Calmo });
        }
    }
    fn ir_ao_titulo(&mut self) {
        let gravada = self.gravada().and_then(Result::ok);
        // A que ficou no disco pode não ser a que se jogava, e é ela que "Continuar" abre.
        self.resumo = gravada.as_ref().map(Resumo::de).or(self.resumo);
        let mut m = gravada.unwrap_or_else(|| self.nova());
        titulo::dormindo(&mut m);
        self.trocar(m);
        self.fase = Fase::Titulo;
        self.orb.pular(titulo::OLHAR);
        self.sons.musica(Some(Musica::Titulo));
    }

    pub fn pedir(&mut self, p: Pedido) {
        match p {
            Pedido::Obra(t) => self.mao.por_na_mao(t),
            Pedido::Escolher(a) => {
                self.mao.escolhido = a;
                self.seguindo &= a.is_some();
            }
            Pedido::Seguir(s) => self.seguindo = s,
            Pedido::IrPara(p) => {
                self.seguindo = false;
                self.orb.mirar(p);
            }
            Pedido::Runa(k) => {
                if let Some(v) = &mut self.vila {
                    v.mundo.gravar_runa(k);
                }
            }
            Pedido::Desmontar(id) => {
                if let Some(v) = self.vila.as_mut()
                    && v.mundo.desmontar(id)
                {
                    // Do predinho saiu só um andar: a ficha fica para quem quiser tirar o próximo.
                    self.mao.escolhido = self.mao.escolhido.filter(|_| v.mundo.lugar(id).is_some());
                    self.sons.solto(Efeito::Largar, 0.7);
                }
            }
            Pedido::PularNoite => self.pular_noite(),
            Pedido::Arrumar(f) => self.arrumar(f),
            Pedido::Mudar(id) => {
                if let Some(v) = &self.vila {
                    self.mao.mudar(Coisa::Lugar(id), &v.mundo, false);
                }
            }
            Pedido::Tirar => self.e.tira = true,
            // O que está na mão ainda não saiu do lugar: desfazer é só largar. Refazer também, porque muda a lista do que
            // a mata pôs na vila, e na mão ficaria outra coisa.
            Pedido::Desfazer | Pedido::Refazer if matches!(self.mao.previa, Some(Previa { o: Objeto::Muda(_), .. })) => self.mao.previa = None,
            Pedido::Melhorar(_) | Pedido::Consertar(_) | Pedido::Pintar(..) | Pedido::Adornar(..) | Pedido::Vestir(..) | Pedido::Desfazer | Pedido::Refazer | Pedido::Adiar | Pedido::Buscar(_) | Pedido::PorNaPanela(_) | Pedido::TirarDaPanela(_) | Pedido::Receita(_) | Pedido::Mexer => {
                let Some(v) = &mut self.vila else { return };
                let m = &mut v.mundo;
                // Quando falta material a simulação mesma avisa; o que não dá agora ela só diz aqui.
                let (antes, nao) = (m.eventos.len(), match p {
                    Pedido::Melhorar(id) => m.melhorar(id).err(),
                    Pedido::Adornar(id, q) => m.adornar(id, q).err(),
                    Pedido::Buscar(k) => m.mandar_buscar(k).err(),
                    Pedido::Mexer => m.mexer().err(),
                    Pedido::Receita(k) => m.por_a_receita(k).err(),
                    Pedido::Vestir(id, cara) => m.vestir(id, cara).err(),
                    Pedido::Desfazer => m.desfazer().err(),
                    Pedido::Refazer => m.refazer().err(),
                    Pedido::Adiar => { m.adiar_desejo(); None }
                    Pedido::Consertar(id) => { m.consertar(id); None }
                    Pedido::Pintar(id, q, tinta) => { m.pintar(id, q, tinta); None }
                    Pedido::PorNaPanela(q) => { m.por_na_panela(q); None }
                    Pedido::TirarDaPanela(k) => { m.tirar_da_panela(k); None }
                    _ => None,
                });
                if let Some(e) = nao.filter(|_| m.eventos.len() == antes) {
                    m.eventos.push(Evento::Recusou(format!("{}.", e.trim_end_matches('.'))));
                }
                if !m.eventos[antes..].iter().any(|e| matches!(e, Evento::Recusou(_))) {
                    let fogo = m.lugares.iter().find(|l| l.tipo == Tipo::Fogueira).map(|l| Alvo::Lugar(l.id));
                    let som = match p {
                        Pedido::Pintar(..) | Pedido::Vestir(..) => Efeito::Pincelada,
                        Pedido::Desfazer | Pedido::Refazer => Efeito::Passar,
                        Pedido::Adiar => Efeito::VirarPagina,
                        // Da receita para a panela, que já aparece cheia.
                        Pedido::Receita(_) => {
                            self.mao.arrumar(None);
                            (self.seguindo, self.mao.escolhido) = (false, fogo);
                            Efeito::Soltar
                        }
                        Pedido::Adornar(..) => Efeito::Tilintar,
                        Pedido::Buscar(_) => Efeito::Assobio,
                        Pedido::PorNaPanela(_) | Pedido::TirarDaPanela(_) => Efeito::Soltar,
                        Pedido::Mexer => return,
                        _ => Efeito::Largar,
                    };
                    self.sons.solto(som, 0.7);
                }
            }
            Pedido::Opcoes(o) => self.opcoes(o),
            Pedido::Continuar => match self.gravada() {
                Some(Ok(m)) => {
                    self.trocar(m);
                    self.fase = Fase::Vila;
                    self.orb.pular(Olhar { dist: INICIO.dist + 2.5, ..INICIO });
                    self.orb.quer = INICIO;
                }
                // Abria quando o título apareceu, e agora não. A caixa diz por quê, e o botão fica, para tentar de novo.
                Some(Err(e)) => guarda::nao_abriu(&e),
                // Tiraram o arquivo da pasta com o jogo aberto.
                None => self.resumo = None,
            },
            Pedido::NovaVila => {
                if !self.soltou() {
                    let m = self.nova();
                    self.trocar(m);
                    self.fase = Fase::Abertura(0.0);
                }
            }
            Pedido::IrAoTitulo => {
                if self.guardar() {
                    self.ir_ao_titulo();
                }
            }
            Pedido::Sair => self.fechar(),
            Pedido::Som(e) => self.sons.solto(e, 0.8),
        }
    }

    // ---------- quadro ----------

    fn carregando(&mut self, f: f32) {
        let k = (f * COSTURA.len() as f32) as usize;
        self.painel.carregando(&mut self.tela, f, COSTURA[k.min(COSTURA.len() - 1)]);
    }

    /// Anda `dt` segundos e pinta em `alvo`.
    pub fn quadro(&mut self, dt: f32, alvo: &wgpu::TextureView) {
        let (w, h) = (self.mt.w, self.mt.h);
        self.conferir_discos(false);
        let e = &mut self.e;
        let tem = |k: KeyCode| f32::from(u8::from(self.teclas.contains(&k)));
        use KeyCode::*;
        e.anda = vec2(tem(KeyD) + tem(ArrowRight) - tem(KeyA) - tem(ArrowLeft), tem(KeyW) + tem(ArrowUp) - tem(KeyS) - tem(ArrowDown)).clamp_length_max(1.0);
        e.gira = tem(KeyE) - tem(KeyQ);
        e.varias = self.teclas.contains(&ShiftLeft) || self.teclas.contains(&ShiftRight);
        e.troca = self.teclas.contains(&ControlLeft) || self.teclas.contains(&ControlRight);
        e.tela = vec2(w as f32, h as f32);
        // Fora da janela a mão não está em cima de nada. Com o botão apertado ela continua: é a régua sendo arrastada.
        let p = if self.dentro || e.esq.segura || e.esq.soltou { e.px } else { Vec2::splat(-1e4) };
        let rato = Rato { p, apertou: e.esq.apertou, segura: e.esq.segura, soltou: e.esq.soltou, roda: e.roda, anda: self.anda_menu, confirma: self.confirma };
        self.tela.comecar(w, h, self.op.tamanho, dt, rato);
        let livre = !self.tela.ocupada && self.dentro;

        let mut pedidos = vec![];
        let cena = match self.vila.as_mut().and_then(|v| v.costurar(&mut self.mt)) {
            Some(f) => {
                self.carregando(self.barra + (1.0 - self.barra) * f);
                None
            }
            None => self.encenar(dt, livre, &mut pedidos),
        };

        self.mostrar_mao(dt);
        let tela = &mut self.tela;
        match &cena {
            Some(c) => self.mt.desenhar(c, alvo, |gpu, enc, v| tela.pintar(gpu, enc, v)),
            None => {
                let gpu = &self.mt.gpu;
                let mut enc = fundo(gpu, alvo);
                tela.pintar(gpu, &mut enc, alvo);
                gpu.fila.submit([enc.finish()]);
            }
        }
        for p in pedidos {
            self.pedir(p);
        }
        (self.e.esq.apertou, self.e.esq.soltou, self.e.dir.apertou, self.e.dir.soltou) = (false, false, false, false);
        (self.e.roda, self.e.gira_ja, self.confirma, self.anda_menu) = (0.0, 0.0, false, Vec2::ZERO);
    }

    /// O que cada fase do jogo põe na tela. `None` = só interface.
    fn encenar(&mut self, dt: f32, livre: bool, pedidos: &mut Vec<Pedido>) -> Option<Cena> {
        /// Parte da barra que cabe aos modelos; o resto é dos moradores.
        const MODELOS: f32 = 0.85;
        self.barra = 0.0;
        match &mut self.fase {
            Fase::Esperando(prog, rx) => {
                let f = prog.feitas.load(Relaxed) as f32 / prog.total.load(Relaxed).max(1) as f32;
                match rx.try_recv() {
                    Ok((a, reserva)) => {
                        self.mt.malhas(reserva);
                        self.fase = Fase::Retratando(figuras::fixas(a.pecas().map(|p| p.nome.as_str())).into_iter());
                        self.acervo = Some(a);
                        self.carregando(MODELOS);
                    }
                    Err(TryRecvError::Empty) => self.carregando(f * MODELOS),
                    Err(TryRecvError::Disconnected) => self.sair = true,
                }
                None
            }
            Fase::Retratando(faltam) => {
                let (a, t) = (self.acervo.as_ref()?, Instant::now());
                while t.elapsed() < Duration::from_millis(40)
                    && let Some(f) = faltam.next()
                {
                    self.luvas.extend(figuras::tirar(&mut self.mt, &mut self.tela, a, f));
                }
                if faltam.len() == 0 {
                    self.barra = MODELOS;
                    self.ir_ao_titulo();
                }
                self.carregando(MODELOS);
                None
            }
            Fase::Titulo => {
                *pedidos = self.painel.titulo(&mut self.tela, self.resumo, &self.op);
                self.orb.quer.giro = titulo::OLHAR.giro + 3.0 * (self.vila.as_ref().map_or(0.0, |v| v.t) * 0.10).sin();
                self.teatro(dt, 21.0).map(|mut c| {
                    if let (Some(a), Some(v)) = (&self.acervo, &self.vila) {
                        titulo::letreiro(&mut c, a, &v.mundo.mapa, self.mt.w as f32 / self.mt.h as f32);
                    }
                    c
                })
            }
            Fase::Abertura(t) => {
                *t += dt;
                let agora = *t;
                match titulo::abertura(agora) {
                    None if self.soltou() => {
                        self.ir_ao_titulo();
                        None
                    }
                    None => {
                        // Só agora a vila antiga sai de cena: quem fecha o jogo no meio da abertura ainda a encontra no título.
                        if self.grava {
                            guarda::aposentar_vila();
                        }
                        self.fase = Fase::Vila;
                        self.orb.quer = INICIO;
                        self.gravar(false);
                        self.jogar(dt, false, pedidos)
                    }
                    Some((q, f, opaco)) => {
                        let s = f * f * (3.0 - 2.0 * f);
                        self.orb.pular(q.de.ate(&q.ate, s));
                        if f * q.dura < dt * 1.5 {
                            self.mt.cortar();
                        }
                        self.painel.legenda(&mut self.tela, q.texto, opaco);
                        if self.e.esq.apertou && agora > 0.5 {
                            self.fase = Fase::Abertura(999.0);
                        }
                        self.teatro(dt, q.horas.0 + (q.horas.1 - q.horas.0) * s)
                    }
                }
            }
            Fase::Vila => self.jogar(dt, livre, pedidos),
        }
    }

    /// Vila que respira mas não anda: título e abertura. `hora` manda na luz.
    fn teatro(&mut self, dt: f32, hora: f32) -> Option<Cena> {
        let (a, v) = (self.acervo.as_ref()?, self.vila.as_mut()?);
        titulo::respirar(&mut v.mundo, dt);
        v.passar(0.0, dt, a);
        self.orb.passar(dt, &v.mundo.mapa, None);
        let cam = self.orb.camera(self.op.desfoque, v.t);
        v.hora_de_teatro = Some(hora);
        let c = v.cena(&mut self.mt, a, cam, self.orb.agora.giro, dt, self.op.passo_a_passo, &self.mao);
        v.hora_de_teatro = None;
        self.sons.ouvido(&c.camera);
        self.sons.ambiente(&v.mundo, c.clima.noite, dt);
        Some(c)
    }

    fn jogar(&mut self, dt: f32, livre: bool, pedidos: &mut Vec<Pedido>) -> Option<Cena> {
        self.quieto &= self.arrumando();
        let (a, v) = (self.acervo.as_ref()?, self.vila.as_mut()?);
        v.mundo.bichos = self.op.dos_bichos();
        let teatro = v.teatro();
        if teatro.is_some() {
            // Na despedida a mão fica vazia.
            (self.mao.previa, self.mao.arruma) = (None, None);
            v.mundo.soltar();
        }
        // No modo foto, o painel que ficou aberto por baixo não prende a câmera.
        let painel = self.painel.parado() && !self.foto;
        let parado = painel || self.foto || self.quieto;
        let livre = livre && !painel && teatro.is_none();

        // Mão e câmera.
        let mut e = self.e;
        if painel {
            (e.anda, e.gira, e.gira_ja, e.tira) = (Vec2::ZERO, 0.0, 0.0, false);
        }
        self.e.tira = false;
        if self.op.borda && livre && self.em_foco {
            let f = |v: f32, max: f32| if v < 6.0 { -1.0 } else if v > max - 6.0 { 1.0 } else { 0.0 };
            e.anda += vec2(f(e.px.x, e.tela.x), -f(e.px.y, e.tela.y));
        }
        if e.anda != Vec2::ZERO {
            self.seguindo = false;
        }
        let cam = self.orb.camera(self.op.desfoque, v.t);
        if self.foto {
            // No modo foto a mão só mexe na câmera; o clique tira a foto.
            (e.esq, e.so_olha) = (Default::default(), true);
        }
        if teatro.is_none() {
            for f in self.mao.passar(&e, livre || self.foto, &mut self.orb, &cam, &mut v.mundo, &v.atores, &v.cenario, dt) {
                match f {
                    Feito::TocouChao => {
                        v.efeitos.onda(vec2(self.mao.chao.x, self.mao.chao.z), 0.6, 0.35, vec4(1.0, 0.95, 0.85, 0.4));
                        self.seguindo = false;
                    }
                    // A simulação conta o que mudou, e o som e a poeira vêm de lá.
                    Feito::Construiu => {}
                    Feito::Pincelou(q) => self.sons.riscar(q, self.mao.chao),
                    Feito::Pegou => self.sons.solto(Efeito::Pegar, 0.6),
                    Feito::Tirou => self.sons.solto(Efeito::Largar, 0.7),
                    Feito::NaoCoube => self.sons.solto(Efeito::Erro, 0.6),
                    Feito::Vagalume => self.sons.em(Efeito::Tilintar, 0.8, self.mao.chao),
                    Feito::TocouPedra => self.painel.livro(Folha::Runas),
                    Feito::Vestiu(id, cara) => pedidos.push(Pedido::Vestir(id, cara)),
                }
            }
        }
        if self.foto {
            self.mao.sobre = None;
        }

        // O tempo.
        let mut passo = if parado { 0.0 } else { dt };
        if self.pulando {
            self.pulando = v.mundo.noite_quieta();
            passo *= PULO;
        }
        let mut amanheceu = false;
        for ev in &v.passar(passo, if self.foto { 0.0 } else { dt }, a) {
            self.painel.evento(&v.mundo, ev);
            self.sons.evento(ev, &v.mundo);
            match ev {
                Evento::Parte(Parte::Manha) => (amanheceu, self.pulando) = (true, false),
                Evento::Tiro { grande: true, .. } => self.orb.bater(0.5),
                Evento::Caiu { .. } => self.orb.bater(0.35),
                Evento::ObraPronta(_) => self.orb.bater(0.2),
                _ => {}
            }
        }
        if amanheceu && v.mundo.dia == DIA_DO_FIM {
            self.painel.livro(Folha::Fim);
        }

        // Quem a câmera acompanha.
        let comecou = self.orb.pressa > PRESSA_DE_TEATRO;
        self.orb.pressa = 9.0;
        if let Some(p) = teatro {
            const VOLTA: f32 = 1.2;
            if comecou {
                let cheios: Vec<_> = v.mundo.lugares.iter().map(|l| (l.p, l.tipo.raio())).collect();
                self.orb.quer.giro = lado_livre(p, 11.0, self.orb.agora.giro, VOLTA * 34.0, &cheios);
            }
            self.orb.pressa = PRESSA_DE_TEATRO;
            self.orb.mirar(p);
            (self.orb.quer.dist, self.orb.quer.tomba) = (11.0, -8.0);
            self.orb.girar(VOLTA * dt, 0.0);
        } else if self.seguindo {
            match self.mao.escolhido.and_then(|a| if let Alvo::Gnomo(id) = a { v.mundo.gnomo(id) } else { None }) {
                Some(g) => {
                    self.orb.mirar(g.p);
                    self.orb.degrau = g.alto;
                }
                None => self.seguindo = false,
            }
        }
        if !self.seguindo {
            self.orb.degrau = 0.0;
        }
        // Nítido é o rosto de quem está na mão. De mão vazia o foco anda só metade do caminho até o chão apontado:
        // o resto da vila continua legível.
        let aponta = (self.mao.na_vila && !self.seguindo && teatro.is_none()).then_some((self.mao.chao, 0.5));
        let preso = atores::na_mao(&v.mundo).and_then(|q| v.atores.topo(q)).map(|t| (t - Vec3::Y * 0.6, 1.0));
        let frente = (cam.alvo - cam.olho).normalize();
        self.orb.passar(dt, &v.mundo.mapa, preso.or(aponta).map(|(p, quanto)| ((p - cam.olho).dot(frente), quanto)));

        let cam = self.orb.camera(if self.foto { 1.0 } else { self.op.desfoque }, v.t);
        (v.cenario.inteiro, v.cenario.chega, v.cenario.sonho) = (self.foto, Some(self.orb.destino()), self.painel.sonho());
        let c = v.cena(&mut self.mt, a, cam, self.orb.agora.giro, dt, self.op.passo_a_passo, &self.mao);
        self.carinhas.conferir(&mut self.mt, &mut self.tela, &v.mundo, &v.atores);

        self.sons.ouvido(&c.camera);
        // A noite pulada passa em segundos: os roncos dela sairiam todos juntos.
        for b in v.atores.batidas.iter().filter(|_| !self.pulando) {
            self.sons.batida(b);
        }
        self.sons.ambiente(&v.mundo, v.noite, dt);
        self.sons.musica_da_hora(&v.mundo);

        let vista = Vista {
            m: &v.mundo,
            camera: &c.camera,
            topos: &v.topos,
            sobre: self.mao.sobre,
            escolhido: self.mao.escolhido,
            seguindo: self.seguindo,
            previa: self.mao.previa,
            arruma: self.mao.ferramenta(e.troca),
            aponta: self.mao.aponta,
            quieto: self.quieto,
            // A despedida esconde a tela, e com ela o aviso de que a vila não foi salva: quem mandou sair precisa ler antes de insistir.
            teatro: teatro.is_some() && !self.insistiu,
            foto: self.foto,
        };
        pedidos.extend(self.painel.jogo(&mut self.tela, &vista, &self.op));
        if self.foto && self.e.esq.apertou {
            self.fotografar(&c);
        }
        if amanheceu {
            self.gravar(true);
        }
        Some(c)
    }

    /// Guarda a cena em alta qualidade na pasta `fotos`.
    fn fotografar(&mut self, c: &Cena) {
        let pasta = guarda::pasta().join("fotos");
        let _ = std::fs::create_dir_all(&pasta);
        // Cria o arquivo já, para outra foto tirada em seguida não escolher o mesmo nome.
        let livre = (1..10_000).map(|k| pasta.join(format!("bora-gnomo-{k:03}.png"))).find(|p| !p.exists()).ok_or("a pasta de fotos está cheia".to_string());
        let arq = livre.and_then(|p| std::fs::File::create(&p).map(|_| p).map_err(guarda::frase));
        let (w, h) = (self.mt.w, self.mt.h);
        self.mt.tamanho(w, h, 1.0);
        let px = self.mt.foto(c, 24);
        self.redimensionar(w, h);
        // Gravar PNG demora; a tela não espera.
        self.discos.push(("A foto", std::thread::spawn(move || motor::salvar_png(&arq?, w, h, &px).map_err(guarda::frase))));
        self.sons.solto(Efeito::Passar, 1.0);
    }

    fn mostrar_mao(&mut self, dt: f32) {
        // Na abertura e na despedida quem conta a história é a câmera.
        let despedida = matches!(self.fase, Fase::Vila) && !self.painel.parado() && self.vila.as_ref().is_some_and(|v| v.teatro().is_some());
        if self.foto || !self.dentro || matches!(self.fase, Fase::Abertura(_)) || despedida {
            return;
        }
        let p = self.e.px / self.tela.k;
        let d = if matches!(self.fase, Fase::Vila) { self.mao.gesto } else { Dedos::Aponta };
        let Some((_, toque)) = self.luvas.iter().find(|l| l.0 == d) else {
            // Os modelos ainda estão sendo costurados: um ponto de feltro mostra onde a mão está.
            return self.tela.no_topo(|t| t.halo(p, 6.0, tela::cor(0xFFF3DC, 0.95)));
        };
        let quer = match self.fase {
            _ if self.tela.ocupada => painel::LUVA[1],
            Fase::Vila => painel::LUVA[0] * mao::cresce(self.orb.agora.dist),
            _ => painel::LUVA[0],
        };
        self.luva += (quer - self.luva) * (1.0 - (-dt * 14.0).exp());
        let (r, giro) = painel::luva(p, *toque, self.luva);
        let sombra = r.mais(vec2(-0.06, 0.11) * self.luva);
        let nome = figuras::nome_da_mao(d);
        self.tela.no_topo(|t| {
            t.figura_tingida(sombra, nome, [1.0, 1.0, 1.0, 0.20], giro, [0.03, 0.05, 0.05, 1.0]);
            t.figura(r, nome, [1.0; 4], giro);
        });
    }
}
