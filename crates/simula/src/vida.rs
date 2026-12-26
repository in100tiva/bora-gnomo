//! O dia de cada gnomo: trabalho, preguiça, conversa, sono e o caminho entre uma coisa e outra.
use crate::falas::Vez;
use crate::gente::{Fase, Fazer, Gnomo, Jeito, Motivo};
use crate::mapa::LADOS;
use crate::mundo::{FOLEGO, Mundo, Parte, SONHO};
use crate::obra::{Lugar, Tipo};
use crate::sopa::Efeito;
use crate::tempo::{Tempo, VARRE};
use crate::{Evento, Recurso, Tom, graus, rumo};
use glam::Vec2;

/// Segundos de cochilo por vaga-lume.
pub const SONO: f32 = 12.0;
/// Quanto dura o bocejo antes de parar de vez: é a chance de cutucar na hora.
pub const AVISO: f32 = 5.0;
/// Ciclo do caprichoso: refaz a peça e depois se afasta para admirar.
pub const REFAZ: f32 = 5.5;
pub const ADMIRA: f32 = 3.5;
/// Cair, ficar zonzo e levantar.
pub const TOMBO: f32 = 2.4;
/// Jogar a carga na pilha e bater as mãos.
pub const DESCARGA: f32 = 1.1;
/// Do meio do banco para o chão entre ele e o fogo.
const NA_FRENTE: f32 = 0.79;
/// Direções em volta de uma obra, a partir da frente dela: longe do estrado e do balde do andaime.
const EM_OBRA: [f32; 4] = [3.0, -73.0, 120.0, 170.0];

/// Gira `a` em direção a `b` pelo lado mais curto, no máximo `passo` graus.
pub(crate) fn virar(a: f32, b: f32, passo: f32) -> f32 {
    let d = (b - a + 180.0).rem_euclid(360.0) - 180.0;
    a + d.clamp(-passo, passo)
}

impl Mundo {
    pub(crate) fn mudar(&mut self, i: usize, f: Fazer, ate: f32) {
        let g = &mut self.gnomos[i];
        (g.fazer, g.t, g.ate, g.vel) = (f, 0.0, ate, 0.0);
        if !matches!(f, Fazer::Andar(_)) {
            g.rota.clear();
        }
    }

    pub(crate) fn ir(&mut self, i: usize, para: Vec2, m: Motivo) {
        self.sair_do_canto(i);
        self.gnomos[i].rota = self.grade.rota(self.gnomos[i].p, para);
        self.mudar(i, Fazer::Andar(m), f32::MAX);
    }

    /// Desce da cama, do banco ou do posto alto, ou sai do esconderijo, para um chão livre.
    pub(crate) fn sair_do_canto(&mut self, i: usize) {
        let g = &self.gnomos[i];
        let de = match g.fazer {
            Fazer::Esconder(l) => self.lugar(l).map(|l| l.no_mundo(Vec2::Y * (l.tipo.raio() + 0.5))),
            _ if g.cama.is_some() => Some(g.p),
            _ if g.alto > 0.0 => Some(self.posto_de(i).map_or(g.p, |v| v.1)),
            _ => self.banco(g.p, 0.3).map(|b| b * NA_FRENTE),
        };
        if let Some(p) = de {
            self.gnomos[i].p = self.grade.perto(p);
        }
        self.gnomos[i].cama = None;
        self.gnomos[i].alto = 0.0;
        self.gnomos[i].dormindo = false;
    }

    /// Onde se trabalha numa vaga (chão, altura e direção) e até onde se vai andando antes de subir nela.
    fn vaga(&self, l: &Lugar, vaga: u8) -> ((Vec2, f32, f32), Vec2) {
        let nome = match (l.tipo, vaga) {
            (Tipo::Banquinho, _) => "senta1",
            (_, 0) => "posto1",
            _ => "posto2",
        };
        let (p, alto, giro) = self.moldes.ponto(l, nome);
        let pe = match l.tipo {
            Tipo::Mirante => self.moldes.ponto(l, "escada").0,
            Tipo::Banquinho => l.no_mundo(Vec2::Y * l.tipo.raio()),
            _ if alto > 0.0 => p - rumo(giro) * 0.9,
            _ => p,
        };
        ((p, alto, giro), pe)
    }
    fn posto_de(&self, i: usize) -> Option<((Vec2, f32, f32), Vec2)> {
        let p = self.gnomos[i].posto?;
        Some(self.vaga(self.lugar(p.lugar)?, p.vaga))
    }

    /// Banco da fogueira a até `folga` de `p`.
    fn banco(&self, p: Vec2, folga: f32) -> Option<Vec2> {
        self.mapa.assentos().iter().map(|a| a.0).find(|a| a.distance(p) < folga)
    }
    /// Está num banco da fogueira?
    pub fn sentado(&self, g: &Gnomo) -> bool {
        self.banco(g.p, 0.3).is_some()
    }

    /// Está na mesinha, remendando um gorro?
    pub fn costurando(&self, g: &Gnomo) -> bool {
        g.fazer == Fazer::Parado && self.mapa.costura().is_some_and(|c| g.p.distance(c.0) < 0.3)
    }
    /// A mesinha de costura, se ninguém está nela.
    fn costura_livre(&self, i: usize) -> Option<(Vec2, f32)> {
        self.mapa.costura().filter(|c| self.vazio(i, c.0))
    }

    /// Este é o horário de estar no posto?
    pub fn hora_do_posto(&self, i: usize) -> bool {
        let g = &self.gnomos[i];
        let Some(l) = g.posto.and_then(|p| self.lugar(p.lugar)).filter(|l| l.pronto()) else { return false };
        match self.parte {
            Parte::Manha => g.cedo && !l.tipo.vigia(),
            Parte::Servico => !l.tipo.vigia(),
            Parte::Tarde => true,
            Parte::Noite => l.tipo.vigia() || (g.jeito == Jeito::DoContra && l.tipo.rende().is_some()),
        }
    }

    /// Peças por peça-padrão: idade, disposição e o embalo do cutucão.
    pub fn ritmo(&self, i: usize) -> f32 {
        let g = &self.gnomos[i];
        let base = match g.fase() {
            Fase::Crianca => 0.6,
            Fase::Adulto => 1.0,
            Fase::Velho => 0.8,
        };
        let sopa = if self.sob(Efeito::Vigor) {
            1.25
        } else if self.sob(Efeito::Fedida) {
            0.85
        } else {
            1.0
        };
        base * sopa * (0.75 + 0.035 * g.disposicao) * if g.animo > 0.0 { 2.0 } else { 1.0 }
    }

    pub(crate) fn folego_cheio(&mut self, i: usize) -> f32 {
        let base = self.dado().entre(30.0, 50.0) * if self.sob(Efeito::Soneca) { 0.6 } else { 1.0 };
        let g = &self.gnomos[i];
        base * 0.82f32.powi(i32::from(g.atraso.min(6))) * (0.65 + 0.06 * g.disposicao) * if self.runas[FOLEGO] { 1.4 } else { 1.0 } * if g.fase() == Fase::Velho { 0.75 } else { 1.0 }
    }

    pub(crate) fn animar(&mut self, i: usize, quanto: f32) {
        let g = &mut self.gnomos[i];
        g.disposicao = (g.disposicao + quanto).clamp(0.0, 10.0);
    }

    /// O jogador já entendeu esta mania em alguém?
    pub fn conhece(&self, j: Jeito) -> bool {
        self.contas.manias[j as usize] || self.gnomos.iter().any(|g| g.revelado && g.jeito == j)
    }
    /// O jogador entendeu a mania deste gnomo.
    pub(crate) fn revelar(&mut self, i: usize) {
        if !self.gnomos[i].revelado {
            self.gnomos[i].revelado = true;
            self.contas.manias[self.gnomos[i].jeito as usize] = true;
            self.eventos.push(Evento::Revelou(self.gnomos[i].id));
            let g = &self.gnomos[i];
            let texto = format!("{} é {}. {}", g.nome, g.mania().to_lowercase(), g.jeito.truque());
            self.avisar(texto, Tom::Bom);
        }
    }

    pub(crate) fn viver(&mut self, i: usize, dt: f32) {
        let g = &mut self.gnomos[i];
        g.t += dt;
        g.animo = (g.animo - dt).max(0.0);
        g.imune = (g.imune - dt).max(0.0);
        g.calado = (g.calado - dt).max(0.0);
        let acabou = g.t >= g.ate;
        match g.fazer {
            Fazer::Andar(m) => {
                if self.andar(i, dt) {
                    self.chegar(i, m);
                }
            }
            Fazer::Trabalhar => self.trabalhar(i, dt),
            Fazer::Vigiar => self.vigiar(i, dt),
            Fazer::Cochilar => self.cochilar(i, dt),
            Fazer::Construir(l) => self.martelar(i, l, dt),
            Fazer::Voar => self.voar(i, dt),
            Fazer::Mao | Fazer::Fora | Fazer::Levado(_) | Fazer::Despedir => {}
            // A panela saiu do fogo: larga a colher.
            Fazer::Mexer if self.panela.fogo.is_none() => self.decidir(i),
            Fazer::Varrer(l) if acabou => self.varrido(i, l),
            Fazer::Buscar(lado) if acabou => self.voltar_com_a_cesta(i, lado),
            Fazer::Dormir(_) if self.parte == Parte::Noite => {}
            // O ladrão sumiu: não se bate no ar.
            Fazer::Castigar(id) if !self.ladroes.iter().any(|l| l.id == id && l.preso()) => self.decidir(i),
            _ if !acabou => {}
            Fazer::Bocejar => self.amolecer(i),
            Fazer::Descarregar(l) => self.descarregar(i, l),
            Fazer::Comer => self.comer(i),
            Fazer::Espreguicar => {
                self.gnomos[i].folego = self.folego_cheio(i);
                self.decidir(i);
            }
            Fazer::Fingir | Fazer::Empacar | Fazer::Admirar | Fazer::Conversar(_) | Fazer::Esconder(_) => {
                self.sair_do_canto(i);
                self.mudar(i, Fazer::Espreguicar, 1.6);
            }
            _ => self.decidir(i),
        }
    }

    fn vel_de(&self, i: usize, m: Motivo) -> f32 {
        let g = &self.gnomos[i];
        let base = match g.fase() {
            Fase::Crianca => 2.1,
            Fase::Adulto => 1.9,
            Fase::Velho => 1.15,
        };
        let pressa = if matches!(m, Motivo::Fuga | Motivo::Castigo(_)) {
            1.55
        } else if g.animo > 0.0 {
            1.5
        } else {
            0.82 + 0.028 * g.disposicao
        };
        base * pressa * self.passo_em(g.p) * if g.carga.is_some() { 0.88 } else { 1.0 } * if self.sob(Efeito::Ligeira) { 1.25 } else { 1.0 }
    }

    fn andar(&mut self, i: usize, dt: f32) -> bool {
        let Fazer::Andar(m) = self.gnomos[i].fazer else { return false };
        let vel = self.vel_de(i, m);
        let g = &mut self.gnomos[i];
        let Some(&q) = g.rota.first() else { return true };
        let d = q - g.p;
        let anda = vel * dt;
        g.vel = vel;
        if d.length() <= anda.max(0.02) {
            g.p = q;
            g.rota.remove(0);
            return g.rota.is_empty();
        }
        g.p += d.normalize() * anda;
        g.giro = virar(g.giro, graus(d), 560.0 * dt);
        false
    }

    /// Quem anda desvia de quem está no caminho, sem entrar em lugar fechado.
    pub(crate) fn afastar(&mut self, dt: f32) {
        for i in 0..self.gnomos.len() {
            let g = &self.gnomos[i];
            let Some(q) = g.rota.first().filter(|_| matches!(g.fazer, Fazer::Andar(_))) else { continue };
            let p = g.p;
            // Dois a caminho do mesmo ponto se empurrariam para sempre: quem anda faz tempo passa.
            if g.t > 10.0 && q.distance(p) < 0.9 {
                continue;
            }
            let mut empurra = Vec2::ZERO;
            for (k, o) in self.gnomos.iter().enumerate() {
                let d = p - o.p;
                let perto = d.length();
                // Quem leva carga ocupa mais lugar.
                let raio = if self.gnomos[i].carga.is_some() || o.carga.is_some() { 1.15 } else { 0.8 };
                if k != i && o.visivel() && o.alto < 0.3 && perto < raio {
                    // Um pouco para o lado também, senão dois de frente ficam se empurrando.
                    let fora = d.normalize_or(rumo(k as f32 * 77.0));
                    empurra += (fora + fora.perp() * 0.6) * (raio - perto);
                }
            }
            // Nem se passa por dentro de quem está na estaca.
            for l in self.ladroes.iter().filter(|l| l.preso() && l.p.distance(p) < 0.8) {
                let fora = (p - l.p).normalize_or(Vec2::Y);
                empurra += (fora + fora.perp() * 0.6) * (0.8 - l.p.distance(p));
            }
            let q = p + empurra * 4.0 * dt;
            if self.grade.aberto(q) {
                self.gnomos[i].p = q;
            }
        }
    }

    fn chegar(&mut self, i: usize, m: Motivo) {
        let mut d = self.dado();
        match m {
            Motivo::Posto => {
                let Some((l, vaga)) = self.gnomos[i].posto.and_then(|p| Some((self.lugar(p.lugar)?, p.vaga))) else {
                    return self.mudar(i, Fazer::Parado, 0.5);
                };
                let ((p, alto, giro), _) = self.vaga(l, vaga);
                let vigia = l.tipo.rende().is_none();
                let g = &mut self.gnomos[i];
                (g.p, g.alto, g.giro) = (p, alto, giro);
                if g.folego <= 1.0 {
                    self.gnomos[i].folego = self.folego_cheio(i);
                }
                self.mudar(i, if vigia { Fazer::Vigiar } else { Fazer::Trabalhar }, f32::MAX);
            }
            Motivo::Entrega(l) => {
                if let Some(l) = self.lugar(l) {
                    self.gnomos[i].giro = self.moldes.ponto(l, "entrega").2;
                }
                self.mudar(i, Fazer::Descarregar(l), DESCARGA);
            }
            Motivo::Cama(l) => {
                // A mão pode ter posto outro nela enquanto este vinha.
                let vaga = !self.gnomos.iter().any(|g| g.cama == Some(l));
                self.deitar(i, vaga.then_some(l), d.entre(35.0, 55.0));
            }
            Motivo::Esconder(l) if self.lugar(l).is_none() => self.decidir(i),
            Motivo::Esconder(l) => {
                if let Some(l) = self.lugar(l) {
                    let (p, _, giro) = self.moldes.ponto(l, "esconde");
                    (self.gnomos[i].p, self.gnomos[i].giro) = (p, giro);
                }
                self.mudar(i, Fazer::Esconder(l), d.entre(60.0, 100.0));
            }
            Motivo::Conversa(o) => self.prosear(i, o, d.entre(24.0, 36.0)),
            Motivo::Mesa | Motivo::Fogueira => {
                // Um pulinho do chão para cima do banco, já de frente para o fogo.
                let p = self.gnomos[i].p;
                let p = self.banco(p, 1.2).unwrap_or(p);
                (self.gnomos[i].p, self.gnomos[i].giro) = (p, graus(-p));
                if m == Motivo::Mesa { self.mudar(i, Fazer::Comer, d.entre(5.0, 8.0)) } else { self.mudar(i, Fazer::Sentar, d.entre(14.0, 30.0)) }
            }
            // Chegou em casa e já amanheceu.
            Motivo::Casa if self.parte != Parte::Noite => self.decidir(i),
            Motivo::Casa => {
                let casa = self.casa_de(i);
                self.mudar(i, Fazer::Dormir(casa), f32::MAX);
            }
            Motivo::Obra(l) => {
                if let Some(l) = self.lugar(l) {
                    self.gnomos[i].giro = graus(l.p - self.gnomos[i].p);
                }
                self.mudar(i, Fazer::Construir(l), f32::MAX);
            }
            Motivo::Passeio => {
                let mesinha = self.costura_livre(i).filter(|c| c.0.distance(self.gnomos[i].p) < 0.5);
                if let Some(c) = mesinha {
                    (self.gnomos[i].p, self.gnomos[i].giro) = c;
                }
                self.mudar(i, Fazer::Parado, if mesinha.is_some() { d.entre(24.0, 40.0) } else { d.entre(2.0, 7.0) });
            }
            // Debaixo do teto: dorme quem está sem fôlego, e o resto espera olhando a chuva.
            Motivo::Abrigo if self.gnomos[i].folego <= 0.0 => self.deitar(i, None, d.entre(30.0, 50.0)),
            Motivo::Abrigo => {
                self.gnomos[i].giro = graus(-self.gnomos[i].p);
                self.mudar(i, Fazer::Parado, d.entre(8.0, 16.0));
            }
            Motivo::Neve(l) => {
                if let Some(l) = self.lugar(l) {
                    self.gnomos[i].giro = graus(l.p - self.gnomos[i].p);
                }
                self.mudar(i, Fazer::Varrer(l), VARRE);
            }
            Motivo::Panela => {
                self.gnomos[i].giro = graus(-self.gnomos[i].p);
                self.mudar(i, Fazer::Mexer, f32::MAX);
            }
            Motivo::Mata(lado) => self.mudar(i, Fazer::Buscar(lado), d.entre(30.0, 44.0) * (1.0 + 0.3 * self.neve)),
            Motivo::Fuga => {
                self.mudar(i, Fazer::Fora, f32::MAX);
                let nome = self.gnomos[i].nome.clone();
                self.avisar(format!("{nome} sumiu na mata. Amanhã volta."), Tom::Calmo);
            }
            Motivo::Chegada => {
                self.falar(i, Vez::Chegada, true);
                self.mudar(i, Fazer::Comemorar, 2.2);
            }
            Motivo::Despedida => {
                let alvo = self.gnomos.iter().find(|g| g.fazer == Fazer::Despedir).map(|g| (g.p, g.ate - g.t));
                let (p, falta) = alvo.unwrap_or((Vec2::ZERO, 1.0));
                self.gnomos[i].giro = graus(p - self.gnomos[i].p);
                self.mudar(i, Fazer::Parado, falta);
            }
            Motivo::Castigo(l) => self.entrar_na_roda(i, l),
        }
    }

    /// Escolhe a próxima coisa a fazer.
    pub(crate) fn decidir(&mut self, i: usize) {
        let no_posto = self.posto_de(i).is_some_and(|((p, ..), _)| p.distance(self.gnomos[i].p) < 0.1);
        self.sair_do_canto(i);
        let g = &self.gnomos[i];
        if self.partida == Some(g.id) && self.parte == Parte::Tarde {
            // Espera a mão perto da fogueira.
            let p = self.grade.perto(rumo(-20.0) * 4.6);
            if g.p.distance(p) > 1.0 {
                return self.ir(i, p, Motivo::Passeio);
            }
            return self.mudar(i, Fazer::Parado, 8.0);
        }
        if g.carga.is_some() {
            return self.entregar(i);
        }
        if !g.cesta.is_empty() {
            return self.levar_a_cesta(i);
        }
        // Chamado para uma obra larga o posto até ela ficar pronta.
        let ja_comeu = self.parte != Parte::Manha || g.comeu;
        if self.parte != Parte::Noite && ja_comeu && g.chamado.is_some() && self.ir_a_obra(i) {
            return;
        }
        let g = &self.gnomos[i];
        if self.hora_do_posto(i)
            && let Some((_, pe)) = self.posto_de(i)
        {
            // Quem já estava lá não desce para subir de novo.
            return if no_posto { self.chegar(i, Motivo::Posto) } else { self.ir(i, pe, Motivo::Posto) };
        }
        if self.parte == Parte::Noite && !g.comeu && self.hora < 16.0 {
            let p = self.assento_livre(i);
            return self.ir(i, p, Motivo::Mesa);
        }
        if self.parte == Parte::Noite {
            let porta = self.casa_de(i).and_then(|c| self.lugar(c)).map(|l| self.moldes.ponto(l, "porta").0);
            return self.ir(i, porta.unwrap_or(rumo(i as f32 * 47.0) * 3.9), Motivo::Casa);
        }
        if self.parte == Parte::Manha && !g.comeu {
            let p = self.assento_livre(i);
            return self.ir(i, p, Motivo::Mesa);
        }
        if !self.ir_a_obra(i) {
            self.passatempo(i);
        }
    }

    /// Vai à obra que o chamou; quem não tem posto vai a qualquer uma. Falso se não há obra ou se já está cheia.
    fn ir_a_obra(&mut self, i: usize) -> bool {
        let g = &self.gnomos[i];
        let abertas = || self.lugares.iter().filter(|l| l.em_obra().is_some());
        if let Some(l) = abertas().find(|l| g.chamado == Some(l.id)).or_else(|| abertas().find(|_| g.posto.is_none())) {
            // Longe o bastante para a prancha em que ele martela caber entre ele e o andaime.
            let em = |g: f32| self.grade.perto(l.p + rumo(l.giro + g) * (l.tipo.raio() + 1.35));
            if let Some(p) = EM_OBRA.into_iter().map(em).find(|p| self.vazio(i, *p)) {
                self.ir(i, p, Motivo::Obra(l.id));
                return true;
            }
        }
        self.gnomos[i].chamado = None;
        false
    }

    fn passatempo(&mut self, i: usize) {
        let mut d = self.dado();
        let manha = self.parte == Parte::Manha;
        let sono = match self.gnomos[i].jeito {
            _ if manha => 0.0,
            Jeito::Dorminhoco => 0.5,
            Jeito::DoContra => 0.1,
            _ => 0.22,
        };
        let r = d.f();
        // Chovendo, quem está à toa procura um teto. A preguiça também.
        if self.chove()
            && !manha
            && let Some(p) = self.abrigo(i)
        {
            if r < sono {
                self.gnomos[i].folego = 0.0;
            }
            self.falar(i, Vez::Chuva, false);
            return if self.gnomos[i].p.distance(p) < 0.6 { self.chegar(i, Motivo::Abrigo) } else { self.ir(i, p, Motivo::Abrigo) };
        }
        let mesinha = self.costura_livre(i).filter(|_| !manha && r < sono + if self.gnomos[i].fase() == Fase::Velho { 0.45 } else { 0.06 });
        if r < sono {
            let cama = self.cama_livre(i).filter(|_| d.chance(0.6));
            match cama.and_then(|c| self.lugar(c)).map(|l| (l.id, self.grade.perto(l.p))) {
                Some((c, p)) => self.ir(i, p, Motivo::Cama(c)),
                None => self.deitar(i, None, d.entre(30.0, 55.0)),
            }
        } else if let Some((p, _)) = mesinha {
            // Todo mundo remenda um gorro de vez em quando; a Vó vive disso.
            self.ir(i, self.grade.perto(p), Motivo::Passeio);
        } else if r < sono + 0.32 {
            let p = self.assento_livre(i);
            self.ir(i, p, Motivo::Fogueira);
        } else if !(r < sono + 0.55 && self.puxar_conversa(i, false)) {
            let p = self.gnomos[i].p * 0.7 + d.disco(7.0);
            let p = self.grade.perto(p.clamp_length_max(18.0));
            self.ir(i, p, Motivo::Passeio);
        }
    }

    fn casa_de(&self, i: usize) -> Option<u32> {
        // Os moradores enchem as casas na ordem em que chegaram.
        let mut k = i;
        for l in self.lugares.iter().filter(|l| l.pronto() && l.tipo.casa()) {
            if k < l.camas() {
                return Some(l.id);
            }
            k -= l.camas();
        }
        None
    }

    /// Ninguém está em `p`, nem a caminho?
    pub(crate) fn vazio(&self, i: usize, p: Vec2) -> bool {
        !self.gnomos.iter().enumerate().any(|(k, o)| k != i && o.rota.last().copied().unwrap_or(o.p).distance(p) < 0.8)
    }

    /// Chão na frente do banco vazio mais perto.
    fn assento_livre(&self, i: usize) -> Vec2 {
        let p = self.gnomos[i].p;
        self.mapa
            .assentos()
            .iter()
            .filter(|a| self.vazio(i, a.0))
            .map(|a| self.grade.perto(a.0 * NA_FRENTE))
            .min_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p)))
            .unwrap_or_else(|| self.grade.perto(rumo(i as f32 * 53.0) * 4.6))
    }

    /// Cama de cochilo vazia mais perto; as macias primeiro.
    fn cama_livre(&self, i: usize) -> Option<u32> {
        let p = self.gnomos[i].p;
        let nota = |l: &crate::Lugar| l.p.distance(p) - if l.tipo.macio() { 12.0 } else { 0.0 };
        self.lugares
            .iter()
            .filter(|l| l.pronto() && l.tipo.cochilo() && !(self.chove() && l.tipo.macio()))
            .filter(|l| !self.gnomos.iter().any(|g| g.cama == Some(l.id) || g.fazer == Fazer::Andar(Motivo::Cama(l.id))))
            .min_by(|a, b| nota(a).total_cmp(&nota(b)))
            .map(|l| l.id)
    }

    pub(crate) fn trabalhar(&mut self, i: usize, dt: f32) {
        if !self.hora_do_posto(i) {
            return self.decidir(i);
        }
        let ritmo = self.ritmo(i);
        let g = &self.gnomos[i];
        let Some((rende, ajuda)) = g.posto.and_then(|p| self.lugar(p.lugar)).and_then(|l| Some((l.rende()?, self.clima_no(l) * (1.0 + l.bonus) * l.firmeza()))) else { return self.decidir(i) };
        let g = &mut self.gnomos[i];
        g.folego -= dt;
        g.monte += dt * ritmo * ajuda / rende.tempo;
        if g.monte >= 1.0 {
            g.monte -= 1.0;
            self.eventos.push(Evento::Produziu { g: g.id, r: rende.r });
            if rende.r == Recurso::Fe {
                let p = g.p;
                g.entregou[rende.r as usize] += 1;
                self.ganhar(Recurso::Fe, 1, p, 2.4);
            } else {
                let n = g.carga.map_or(0, |c| c.1) + 1;
                g.carga = Some((rende.r, n));
                if n >= rende.lote {
                    return self.entregar(i);
                }
            }
        }
        if self.gnomos[i].folego <= 0.0 {
            self.bocejar(i);
        }
    }

    fn bocejar(&mut self, i: usize) {
        self.mudar(i, Fazer::Bocejar, AVISO);
        self.falar(i, Vez::Bocejo, false);
    }

    pub(crate) fn entregar(&mut self, i: usize) {
        let p = self.gnomos[i].p;
        let mais_perto = self
            .lugares
            .iter()
            .filter(|l| l.pronto() && matches!(l.tipo, Tipo::Galpao | Tipo::Cesto))
            .map(|l| (l.id, self.moldes.ponto(l, "entrega")))
            .min_by(|a, b| a.1.0.distance_squared(p).total_cmp(&b.1.0.distance_squared(p)));
        if let Some((l, (q, _, giro))) = mais_perto {
            // Quem chega junto para ao lado do outro, de frente para a pilha.
            let vagas = [0.0, 1.0, -1.0, 2.0].map(|k| q + rumo(giro).perp() * 0.95 * k);
            let q = vagas.into_iter().find(|q| self.vazio(i, *q)).unwrap_or(vagas[i % 4]);
            self.ir(i, q, Motivo::Entrega(l));
        }
    }

    fn descarregar(&mut self, i: usize, l: u32) {
        if self.e_a_panela(l) {
            self.esvaziar_a_cesta(i);
        } else if let Some((r, n)) = self.gnomos[i].carga.take() {
            let p = self.lugar(l).map_or(self.gnomos[i].p, |l| self.moldes.ponto(l, "entrega").0);
            self.gnomos[i].entregou[r as usize] += n;
            self.ganhar(r, n, p, 1.0);
        }
        self.decidir(i);
    }

    /// Café e janta: um cogumelo por boca em cada um. Na neve a janta de metade deles é dobrada.
    fn comer(&mut self, i: usize) {
        self.gnomos[i].comeu = true;
        let dobra = self.tempo == Tempo::Neve && self.parte == Parte::Noite && i % 2 == 1 && !self.sob(Efeito::Quente);
        let fome = if self.sob(Efeito::Farta) { 0 } else { 1 + u32::from(dobra) };
        if self.gastar([0, fome, 0, 0, 0]) {
            self.animar(i, 1.0);
            if i.is_multiple_of(3) {
                self.falar(i, Vez::Barriga, false);
            }
        } else {
            self.animar(i, -2.0);
            self.falar(i, Vez::Fome, false);
        }
        let ate = self.dado().entre(6.0, if self.parte == Parte::Noite { 10.0 } else { 22.0 });
        self.mudar(i, Fazer::Sentar, ate);
    }

    pub(crate) fn deitar(&mut self, i: usize, cama: Option<u32>, dura: f32) {
        if let Some(l) = cama.and_then(|c| self.lugar(c)) {
            let (p, alto, giro) = self.moldes.ponto(l, "cama1");
            let g = &mut self.gnomos[i];
            // O ponto da cama diz para onde vai a cabeça; o gnomo deitado aponta os pés.
            (g.p, g.alto, g.giro, g.cama) = (p, alto, giro + 180.0, cama);
        } else if !self.gnomos[i].posto.and_then(|p| self.lugar(p.lugar)).is_some_and(|l| matches!(l.tipo, Tipo::Mirante | Tipo::Banquinho)) {
            // Do degrau da lata ele desce antes. No mirante e no banquinho dorme lá em cima mesmo.
            self.sair_do_canto(i);
        }
        let longo = if self.gnomos[i].jeito == Jeito::Dorminhoco { 1.4 } else { 1.0 };
        self.mudar(i, Fazer::Cochilar, dura * longo);
    }

    fn cochilar(&mut self, i: usize, dt: f32) {
        let g = &self.gnomos[i];
        let macia = g.cama.and_then(|c| self.lugar(c)).is_some_and(|l| l.tipo.macio());
        let musica = self.lugares.iter().any(|l| l.tipo == Tipo::Caixinha && l.pronto() && l.p.distance(g.p) < 8.0);
        let sopa = if self.sob(Efeito::Sonho) { 1.5 } else { 1.0 };
        let rende = if g.jeito == Jeito::Dorminhoco { 2.0 } else { 1.0 } * if macia { 1.5 } else { 1.0 } * if musica { 2.0 } else { 1.0 } * if self.runas[SONHO] { 1.5 } else { 1.0 } * sopa;
        let dia = self.parte != Parte::Noite;
        let g = &mut self.gnomos[i];
        if dia {
            g.sono += dt * rende / SONO;
            if g.sono >= 1.0 {
                g.sono -= 1.0;
                g.luz += 1;
                let (p, alto) = (g.p, g.alto + 0.6);
                self.contas.cochilos += 1;
                self.ganhar(Recurso::Vagalume, 1, p, alto);
                if self.gnomos[i].jeito == Jeito::Dorminhoco && self.gnomos[i].t > 20.0 {
                    self.revelar(i);
                }
            }
        }
        if self.gnomos[i].t > 22.0 {
            self.gnomos[i].atraso = 0;
        }
        if self.gnomos[i].t >= self.gnomos[i].ate {
            self.gnomos[i].sono = 0.0;
            self.animar(i, if macia { 3.0 } else { 2.0 });
            self.sair_do_canto(i);
            self.mudar(i, Fazer::Espreguicar, 1.6);
        }
    }

    /// Bateu a preguiça. Cada mania tem o seu jeito, mas ninguém repete sempre a mesma coisa.
    pub(crate) fn amolecer(&mut self, i: usize) {
        let mut d = self.dado();
        let g = &self.gnomos[i];
        let pausa = d.entre(30.0, 50.0);
        let produz = g.carga.is_none_or(|c| c.0 != Recurso::Fe) && g.posto.and_then(|p| self.lugar(p.lugar)).is_some_and(|l| l.tipo.rende().is_some());
        let mania = d.chance(0.72);
        let jeito = g.jeito;
        self.gnomos[i].folego = 0.0;
        match jeito {
            _ if self.parte == Parte::Noite => self.cochilar_por_ai(i, pausa),
            Jeito::Teimoso if mania => self.mudar(i, Fazer::Empacar, pausa),
            Jeito::Fingido if mania && produz => self.mudar(i, Fazer::Fingir, pausa * 1.2),
            Jeito::Caprichoso if mania && produz => self.mudar(i, Fazer::Admirar, pausa),
            Jeito::Fujao if mania => self.fugir(i),
            Jeito::Tagarela if mania && self.puxar_conversa(i, true) => {}
            Jeito::Medroso if mania && self.esconder(i) => {}
            Jeito::Dorminhoco => self.cochilar_por_ai(i, pausa),
            _ => {
                let r = d.f();
                if !(r > 0.86 && self.esconder(i) || r > 0.64 && self.puxar_conversa(i, true)) {
                    self.cochilar_por_ai(i, pausa);
                }
            }
        }
        if d.chance(0.55) {
            self.falar(i, Vez::Mole, false);
        }
        // Preguiça pega: um vizinho que está trabalhando pode ser o próximo.
        let (id, p) = (self.gnomos[i].id, self.gnomos[i].p);
        if let Some(o) = self.gnomos.iter_mut().find(|o| o.id != id && o.imune <= 0.0 && o.fazer == Fazer::Trabalhar && o.p.distance(p) < 5.0)
            && d.chance(0.35)
        {
            o.folego = o.folego.min(4.0);
            o.imune = 60.0;
        }
    }

    /// Dorme onde está. Se chove, primeiro acha um teto; do mirante e do banquinho ninguém desce por isso.
    fn cochilar_por_ai(&mut self, i: usize, pausa: f32) {
        let la_em_cima = self.gnomos[i].posto.and_then(|p| self.lugar(p.lugar)).is_some_and(|l| matches!(l.tipo, Tipo::Mirante | Tipo::Banquinho));
        match self.abrigo(i).filter(|_| self.chove() && !la_em_cima) {
            Some(p) => self.ir(i, p, Motivo::Abrigo),
            None => self.deitar(i, None, pausa),
        }
    }

    fn fugir(&mut self, i: usize) {
        let p = self.gnomos[i].p;
        let k = (0..4).min_by(|a, b| LADOS[*a].1.distance_squared(p).total_cmp(&LADOS[*b].1.distance_squared(p))).unwrap_or(0);
        self.ir(i, self.grade.perto(LADOS[k].1 * 0.96), Motivo::Fuga);
    }

    pub(crate) fn esconder(&mut self, i: usize) -> bool {
        if self.sob(Efeito::Coragem) {
            return false;
        }
        let p = self.gnomos[i].p;
        let livre = |l: &&crate::Lugar| !self.gnomos.iter().any(|g| matches!(g.fazer, Fazer::Esconder(x) | Fazer::Andar(Motivo::Esconder(x)) if x == l.id));
        let l = self
            .lugares
            .iter()
            .filter(|l| l.pronto() && l.tipo.esconde())
            .filter(livre)
            .min_by(|a, b| a.p.distance_squared(p).total_cmp(&b.p.distance_squared(p)))
            .map(|l| (l.id, self.grade.perto(l.no_mundo(Vec2::Y * (l.tipo.raio() + 0.4)))));
        if let Some((l, q)) = l {
            self.ir(i, q, Motivo::Esconder(l));
        }
        l.is_some()
    }

    /// Procura alguém para conversar. `atrapalha`: vale parar quem está trabalhando.
    fn puxar_conversa(&mut self, i: usize, atrapalha: bool) -> bool {
        let p = self.gnomos[i].p;
        let serve = |f: Fazer| matches!(f, Fazer::Sentar | Fazer::Parado) || (atrapalha && matches!(f, Fazer::Trabalhar | Fazer::Construir(_)));
        let o = self
            .gnomos
            .iter()
            .enumerate()
            .filter(|(k, o)| *k != i && serve(o.fazer) && o.p.distance(p) < 15.0 && self.partida != Some(o.id))
            .min_by(|a, b| a.1.p.distance_squared(p).total_cmp(&b.1.p.distance_squared(p)))
            .map(|(_, o)| (o.id, o.p));
        if let Some((o, q)) = o {
            // Do lado de onde ele vem; se já tem gente ali, no vão mais perto.
            let em = |g: f32| self.grade.perto(q + rumo(graus(p - q) + g) * 1.1);
            let vai = [0.0, 60.0, -60.0, 120.0, -120.0].map(em).into_iter().find(|v| self.vazio(i, *v)).unwrap_or(em(0.0));
            self.ir(i, vai, Motivo::Conversa(o));
        }
        o.is_some()
    }

    fn prosear(&mut self, i: usize, com: u32, dura: f32) {
        let Some(k) = self.indice(com) else { return self.decidir(i) };
        let livre = matches!(self.gnomos[k].fazer, Fazer::Sentar | Fazer::Parado | Fazer::Trabalhar | Fazer::Construir(_));
        if !livre || self.gnomos[k].p.distance(self.gnomos[i].p) > 2.4 {
            return self.mudar(i, Fazer::Parado, 1.0);
        }
        let d = self.gnomos[k].p - self.gnomos[i].p;
        self.gnomos[i].giro = graus(d);
        self.gnomos[k].giro = graus(-d);
        let id = self.gnomos[i].id;
        self.mudar(i, Fazer::Conversar(com), dura);
        self.mudar(k, Fazer::Conversar(id), dura);
        self.falar(i, Vez::Conversa, true);
    }

    /// Conversa em duas vozes, um balão por vez.
    pub(crate) fn tagarelar(&mut self) {
        for i in 0..self.gnomos.len() {
            let g = &self.gnomos[i];
            if let Fazer::Conversar(o) = g.fazer
                && g.calado <= 0.0
                && self.gnomo(o).is_none_or(|o| o.calado < 3.5)
            {
                self.falar(i, Vez::Conversa, false);
            }
        }
    }

    fn martelar(&mut self, i: usize, l: u32, dt: f32) {
        let feita = self.lugar(l).is_none_or(|l| l.em_obra().is_none());
        if feita || self.parte == Parte::Noite {
            return self.decidir(i);
        }
        self.gnomos[i].folego -= dt * 0.7;
        if self.gnomos[i].folego <= 0.0 {
            self.bocejar(i);
        }
    }
}
