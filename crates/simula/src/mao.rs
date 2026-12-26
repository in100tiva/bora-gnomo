//! O Dedo: cutucar, pegar, soltar, arremessar, abanar, tocar nas coisas e construir.
use crate::casa::Cara;
use crate::falas::{self, Vez};
use crate::gente::{Fazer, Gnomo, Jeito, Motivo};
use crate::inseto::{Bote, SUSTOS};
use crate::ladrao::{Meia, Trama};
use crate::mapa::{CLAREIRA, COMECO, MARGEM};
use crate::mundo::{ASSOBIO, LUA, MAO_GRANDE, Mundo, Parte, Preso, RUNAS};
use crate::obra::{Lugar, Posto, Tipo};
use crate::sopa::Efeito;
use crate::tempo::{BONECO, Tempo};
use crate::vida::{ADMIRA, REFAZ, TOMBO};
use crate::volta::Era;
use crate::{Evento, Recurso, Tom, rumo};
use glam::{Vec2, Vec3, Vec3Swizzles, vec3};

/// Gravidade em u/s². Gnomo é pequeno: a queda é ligeira.
pub const G: f32 = 22.0;
/// Altura dos pés de quem está pendurado na mão.
pub const PENDURA: f32 = 1.25;
/// Mão mais rápida que isto (u/s) acorda quem dorme pendurado.
const SACODE: f32 = 11.0;
/// Mão mais rápida que isto solta com arremesso.
const ARREMESSO: f32 = 6.0;
const CORDA: f32 = 240.0;

impl Mundo {
    pub fn cutucar(&mut self, id: u32) {
        let Some(i) = self.indice(id) else { return };
        let certo = self.cutucar_um(i);
        self.eventos.push(Evento::Cutucou { g: id, certo });
        if self.runas[ASSOBIO] {
            let p = self.gnomos[i].p;
            for k in 0..self.gnomos.len() {
                if k != i && self.gnomos[k].p.distance(p) < 2.5 && matches!(self.gnomos[k].fazer, Fazer::Cochilar | Fazer::Conversar(_) | Fazer::Fingir) {
                    self.acordar(k);
                }
            }
        }
    }

    /// Devolve se o cutucão foi bem dado.
    fn cutucar_um(&mut self, i: usize) -> bool {
        let (agora, doce) = (self.t, self.sob(Efeito::Doce));
        let g = &mut self.gnomos[i];
        let (f, j) = (g.fazer, g.jeito);
        if matches!(f, Fazer::Mao | Fazer::Voar | Fazer::Tombo | Fazer::Despedir | Fazer::Birra | Fazer::Acordar) || !g.visivel() {
            return false;
        }
        if g.castiga() {
            // Para bater em ladrão ninguém precisa de cutucão.
            self.falar(i, Vez::Castigo, true);
            return true;
        }
        let terceiro = agora - g.toques[0] < 30.0;
        g.toques = [g.toques[1], agora];
        if terceiro && j != Jeito::Teimoso && !doce {
            g.toques = [-99.0; 2];
            self.animar(i, -1.0);
            self.sair_do_canto(i);
            self.mudar(i, Fazer::Birra, 15.0);
            self.falar(i, Vez::Birra, true);
            return false;
        }
        match f {
            Fazer::Cochilar if j == Jeito::DoContra => {
                self.gnomos[i].ate += 20.0;
                self.falar(i, Vez::Mole, true);
                self.revelar(i);
                false
            }
            Fazer::Cochilar | Fazer::Dormir(_) => {
                self.acordar(i);
                self.falar(i, Vez::Acordado, true);
                true
            }
            Fazer::Empacar => {
                self.gnomos[i].ate += 8.0;
                self.falar(i, Vez::Mole, true);
                self.revelar(i);
                false
            }
            Fazer::Admirar if self.gnomos[i].t % (REFAZ + ADMIRA) < REFAZ => {
                self.gnomos[i].t = 0.0;
                self.animar(i, -0.4);
                self.falar(i, Vez::Mole, true);
                false
            }
            Fazer::Admirar => {
                let rende = self.gnomos[i].posto.and_then(|p| self.lugar(p.lugar)).and_then(Lugar::rende);
                self.flagrar(i);
                if let Some(r) = rende.filter(|r| r.r != Recurso::Fe) {
                    let n = self.gnomos[i].carga.map_or(0, |c| c.1) + 3;
                    self.gnomos[i].carga = Some((r.r, n));
                } else {
                    let p = self.gnomos[i].p;
                    self.ganhar(Recurso::Fe, 2, p, 2.0);
                }
                true
            }
            Fazer::Fingir | Fazer::Andar(Motivo::Fuga | Motivo::Esconder(_)) => {
                self.flagrar(i);
                true
            }
            Fazer::Conversar(o) => {
                if j == Jeito::Tagarela {
                    self.revelar(i);
                }
                self.flagrar(i);
                if let Some(k) = self.indice(o).filter(|k| matches!(self.gnomos[*k].fazer, Fazer::Conversar(_))) {
                    if self.gnomos[k].jeito == Jeito::Tagarela {
                        self.revelar(k);
                    }
                    self.acordar(k);
                }
                true
            }
            Fazer::Bocejar => {
                self.gnomos[i].atraso += 1;
                self.gnomos[i].folego = self.folego_cheio(i) * 0.8;
                self.falar(i, Vez::NaHora, true);
                self.decidir(i);
                true
            }
            Fazer::Trabalhar
            | Fazer::Vigiar
            | Fazer::Construir(_)
            | Fazer::Descarregar(_)
            | Fazer::Varrer(_)
            | Fazer::Mexer
            | Fazer::Andar(Motivo::Posto | Motivo::Entrega(_) | Motivo::Obra(_) | Motivo::Neve(_) | Motivo::Panela | Motivo::Mata(_)) => {
                let g = &mut self.gnomos[i];
                g.monte = (g.monte - 0.25).max(0.0);
                self.animar(i, -0.5);
                self.falar(i, Vez::Injusto, true);
                false
            }
            _ => {
                let empregado = self.gnomos[i].posto.is_some();
                self.falar(i, if empregado { Vez::Flagra } else { Vez::Atoa }, true);
                self.acordar(i);
                empregado
            }
        }
    }

    /// Pego no pulo: trabalha em dobro por um tempo e a mania fica conhecida.
    fn flagrar(&mut self, i: usize) {
        self.contas.flagras += 1;
        if !matches!(self.gnomos[i].fazer, Fazer::Conversar(_) | Fazer::Andar(Motivo::Esconder(_))) {
            self.revelar(i);
        }
        self.falar(i, Vez::Flagra, true);
        self.acordar(i);
    }

    pub(crate) fn acordar(&mut self, i: usize) {
        self.sair_do_canto(i);
        if self.gnomos[i].mole() && self.gnomos[i].t < 22.0 {
            self.gnomos[i].atraso += 1;
        }
        let folego = self.folego_cheio(i);
        let g = &mut self.gnomos[i];
        (g.folego, g.animo, g.cedo, g.sono) = (folego, 20.0, true, 0.0);
        self.contas.acordou += u32::from(g.fazer == Fazer::Cochilar);
        let id = g.id;
        self.mudar(i, Fazer::Acordar, 0.6);
        self.eventos.push(Evento::Acordou { g: id });
    }

    /// Toque num lugar: acha quem se escondeu, bate a sineta, dá corda no moinho.
    pub fn tocar(&mut self, id: u32) {
        if let Some(i) = self.gnomos.iter().position(|g| g.fazer == Fazer::Esconder(id)) {
            let g = self.gnomos[i].id;
            self.contas.achou += 1;
            if self.gnomos[i].jeito == Jeito::Medroso {
                self.revelar(i);
            }
            self.acordar(i);
            let p = self.gnomos[i].p;
            self.eventos.push(Evento::Achou { g });
            self.ganhar(Recurso::Fe, 1, p, 1.4);
            self.falar(i, Vez::Achado, true);
            return;
        }
        let Some(l) = self.lugar_mut(id).filter(|l| l.pronto()) else { return };
        match l.tipo {
            Tipo::Sineta if l.conta <= 0.0 => {
                l.conta = 30.0;
                let p = l.p;
                self.eventos.push(Evento::Sino(id));
                self.contas.sinos += 1;
                for i in 0..self.gnomos.len() {
                    let g = &self.gnomos[i];
                    if g.p.distance(p) > 7.5 || !g.visivel() {
                        continue;
                    }
                    match g.fazer {
                        Fazer::Mao | Fazer::Voar | Fazer::Despedir | Fazer::Fingir | Fazer::Empacar | Fazer::Birra => {}
                        Fazer::Cochilar | Fazer::Conversar(_) | Fazer::Sentar | Fazer::Parado | Fazer::Andar(Motivo::Fuga) => self.acordar(i),
                        _ if g.jeito == Jeito::Medroso => {
                            self.esconder(i);
                        }
                        _ => {}
                    }
                }
            }
            Tipo::Moinho => {
                l.conta = CORDA;
                self.contas.cordas += 1;
                self.eventos.push(Evento::Corda(id));
            }
            // Espantalho desfeito não assusta: um toque arruma.
            Tipo::Espantalho => {
                l.conta = SUSTOS;
                self.eventos.push(Evento::Arrumou(id));
            }
            _ => {}
        }
    }

    pub fn pegar(&mut self, id: u32) -> bool {
        let cabe = if self.runas[MAO_GRANDE] { 3 } else { 1 };
        let Some(i) = self.indice(id) else { return false };
        let g = &self.gnomos[i];
        if self.mao.len() >= cabe || self.mao.iter().any(|p| !matches!(p, Preso::Gnomo(_))) || !g.visivel() || matches!(g.fazer, Fazer::Despedir | Fazer::Voar | Fazer::Mao) {
            return false;
        }
        let dormia = matches!(g.fazer, Fazer::Cochilar | Fazer::Dormir(_));
        let empacado = g.fazer == Fazer::Empacar;
        self.deixar_a_prosa(i);
        self.sair_do_canto(i);
        if empacado {
            self.revelar(i);
        }
        self.mudar(i, Fazer::Mao, f32::MAX);
        let g = &mut self.gnomos[i];
        (g.alto, g.dormindo, g.p) = (PENDURA, dormia, self.mao_p);
        self.mao.push(Preso::Gnomo(id));
        self.eventos.push(Evento::Pegou { g: id });
        if !dormia {
            self.falar(i, Vez::Pego, false);
        }
        true
    }

    /// Se estava de conversa, o outro para de falar sozinho.
    pub(crate) fn deixar_a_prosa(&mut self, i: usize) {
        if let Fazer::Conversar(o) = self.gnomos[i].fazer
            && let Some(k) = self.indice(o)
        {
            self.mudar(k, Fazer::Parado, 1.2);
        }
    }

    pub fn pegar_ladrao(&mut self, id: u32) -> bool {
        let Some(k) = self.ladroes.iter().position(|l| l.id == id) else { return false };
        // Quem já é da vila, no chão ou na estaca, não sai de lá nem pela mão.
        if !self.mao.is_empty() || matches!(self.ladroes[k].fazer, Trama::Voar | Trama::Mao) || self.ladroes[k].preso() {
            return false;
        }
        self.largar_saque(k);
        let l = &mut self.ladroes[k];
        (l.fazer, l.t, l.alto, l.vel, l.estaca) = (Trama::Mao, 0.0, PENDURA, 0.0, None);
        self.mao.push(Preso::Ladrao(id));
        true
    }

    /// A mão andou: leva quem está pendurado e abana o que fede.
    pub fn mover(&mut self, p: Vec2, dt: f32) {
        let v = (p - self.mao_p) / dt.max(1e-3);
        self.mao_v = self.mao_v.lerp(v.clamp_length_max(60.0), (dt * 14.0).min(1.0));
        self.mao_p = p;
        let vel = self.mao_v.length();
        let alto = PENDURA + self.mao_fora.y;
        for (k, preso) in self.mao.clone().into_iter().enumerate() {
            let q = p + self.mao_fora.xz() + if k == 0 { Vec2::ZERO } else { rumo(120.0 * k as f32) * 0.7 };
            match preso {
                Preso::Gnomo(id) => {
                    let Some(i) = self.indice(id) else { continue };
                    let g = &mut self.gnomos[i];
                    (g.p, g.alto) = (q, alto);
                    if g.dormindo && vel > SACODE && g.t > 0.4 {
                        g.dormindo = false;
                        self.animar(i, -0.5);
                        self.falar(i, Vez::Acordado, true);
                    }
                }
                Preso::Ladrao(id) => {
                    if let Some(l) = self.ladroes.iter_mut().find(|l| l.id == id) {
                        (l.p, l.alto) = (q, alto);
                    }
                }
                Preso::Inseto(id) => {
                    if let Some(b) = self.insetos.iter_mut().find(|b| b.id == id) {
                        (b.p, b.alto) = (q, alto);
                    }
                }
            }
        }
        if self.mao.is_empty() {
            for k in 0..self.ladroes.len() {
                if self.ladroes[k].meia == Meia::Chule && self.ladroes[k].p.distance(p) < 3.2 && vel > 4.0 {
                    self.assustar_ladrao(k, vel.min(30.0) * dt / 9.0);
                }
            }
        }
    }

    pub fn soltar(&mut self) {
        let vel = self.mao_v.length();
        let joga = vel > ARREMESSO;
        for preso in std::mem::take(&mut self.mao) {
            match preso {
                Preso::Gnomo(id) => {
                    let Some(i) = self.indice(id) else { continue };
                    let (p, alto) = (self.gnomos[i].p, self.gnomos[i].alto);
                    let v = self.impulso(joga, p, alto);
                    let mira = if joga { None } else { self.recebe(p, self.mira).map(|l| l.id) };
                    self.mudar(i, Fazer::Voar, f32::MAX);
                    (self.gnomos[i].v, self.gnomos[i].mira) = (v, mira);
                    if joga {
                        self.gnomos[i].dormindo = false;
                        self.falar(i, Vez::Jogado, true);
                    }
                }
                Preso::Ladrao(id) => {
                    let Some(k) = self.ladroes.iter().position(|l| l.id == id) else { continue };
                    let v = self.impulso(joga, self.ladroes[k].p, self.ladroes[k].alto);
                    let l = &mut self.ladroes[k];
                    (l.fazer, l.t, l.v) = (Trama::Voar, 0.0, v);
                }
                Preso::Inseto(id) => {
                    let Some(k) = self.insetos.iter().position(|b| b.id == id) else { continue };
                    let v = self.impulso(joga, self.insetos[k].p, self.insetos[k].alto);
                    let b = &mut self.insetos[k];
                    (b.fazer, b.t, b.v) = (Bote::Voar, 0.0, v);
                }
            }
        }
    }

    /// Velocidade de quem sai da mão: o arremesso, ou um pulo até o passo livre mais perto.
    fn impulso(&self, joga: bool, p: Vec2, alto: f32) -> Vec3 {
        if joga {
            let v = self.mao_v.clamp_length_max(14.0);
            return vec3(v.x, 4.2, v.y);
        }
        // Em cima do riacho cai na água mesmo.
        let d = if self.mapa.dist_riacho(p) < MARGEM + 0.1 { Vec2::ZERO } else { self.grade.perto(p) - p };
        let tempo = (2.0 * alto.max(0.1) / G).sqrt().max(d.length() / 4.5);
        let v = d / tempo;
        vec3(v.x, G * tempo * 0.5 - alto / tempo, v.y)
    }

    /// Lugar que fica com quem cair em `p`. O que o dedo aponta vale mais que o mais perto.
    pub fn recebe(&self, p: Vec2, mira: Option<u32>) -> Option<&Lugar> {
        let serve = |l: &&Lugar| l.em_obra().is_some() || (l.pronto() && (l.tipo.vagas() > 0 || l.tipo.macio()));
        let nota = |l: &Lugar| l.p.distance(p) / l.tipo.raio();
        let perto = || self.lugares.iter().filter(|l| l.p.distance(p) < l.tipo.raio() + 0.7).filter(serve).min_by(|a, b| nota(a).total_cmp(&nota(b)));
        mira.and_then(|id| self.lugar(id)).filter(serve).or_else(perto)
    }

    pub(crate) fn voar(&mut self, i: usize, dt: f32) {
        let g = &mut self.gnomos[i];
        g.v.y -= G * dt;
        g.p = (g.p + g.v.xz() * dt).clamp_length_max(24.0);
        g.alto += g.v.y * dt;
        if g.alto <= 0.0 {
            g.alto = 0.0;
            self.pousar(i);
        }
    }

    /// Caiu no chão: o lugar decide o que acontece.
    fn pousar(&mut self, i: usize) {
        let g = &mut self.gnomos[i];
        let rapido = g.v.xz().length() > 5.0;
        let (id, p, jeito) = (g.id, g.p, g.jeito);
        let (dormia, mira) = (std::mem::take(&mut g.dormindo), g.mira.take());
        let cai = |m: &mut Mundo| if rapido { m.mudar(i, Fazer::Tombo, TOMBO) } else { m.decidir(i) };

        let na_ponte = self.lugares.iter().any(|l| l.tipo == Tipo::Ponte && l.p.distance(p) < 3.0 && (p.y - l.p.y).abs() < 0.6);
        if self.mapa.dist_riacho(p) < MARGEM + 0.1 && !na_ponte {
            self.gnomos[i].p = self.grade.perto(p);
            self.gnomos[i].animo = 20.0;
            self.animar(i, -1.0);
            self.eventos.push(Evento::Molhou { g: id, p });
            self.falar(i, Vez::Agua, true);
            return self.mudar(i, Fazer::Tombo, TOMBO);
        }
        if rapido {
            self.gnomos[i].p = self.grade.perto(p);
            self.eventos.push(Evento::Caiu { g: id });
        }
        if self.partida == Some(id) && self.parte >= Parte::Tarde {
            self.gnomos[i].p = self.grade.perto(p);
            return self.despedir(i);
        }
        // Em cima da fila de formiga ou do besouro: susto para os dois lados.
        for k in 0..self.insetos.len() {
            if self.insetos[k].p.distance(p) < 1.6 && self.insetos[k].alto < 0.5 && !matches!(self.insetos[k].fazer, Bote::Mao | Bote::Voar) {
                self.assustar_inseto(k, 1.5);
            }
        }
        let alvo = self.recebe(p, mira).cloned();
        if alvo.is_none()
            && self.parte < Parte::Noite
            && self.partida != Some(id)
            && let Some(lado) = self.beira_da_mata(p)
        {
            self.eventos.push(Evento::Soltou { g: id, posto: true });
            self.gnomos[i].p = self.grade.perto(p);
            return self.ir_a_mata(i, lado);
        }
        self.eventos.push(Evento::Soltou { g: id, posto: alvo.as_ref().is_some_and(|l| l.tipo.vagas() > 0) });
        let Some(l) = alvo else {
            if dormia {
                self.gnomos[i].p = self.grade.perto(p);
                return self.deitar(i, None, 28.0);
            }
            return self.mudar(i, if rapido { Fazer::Tombo } else { Fazer::Parado }, if rapido { TOMBO } else { 1.0 });
        };
        let ocupada = |v: u8| self.gnomos.iter().any(|g| g.id != id && g.posto == Some(Posto { lugar: l.id, vaga: v }));
        let livre = (0..l.tipo.vagas()).find(|v| !ocupada(*v));
        // Durante a reforma o posto segue valendo; com ele cheio, quem chega pega no martelo.
        if !l.pronto() || (l.em_obra().is_some() && livre.is_none()) {
            self.gnomos[i].chamado = Some(l.id);
            return cai(self);
        }
        if l.tipo.macio() {
            if jeito == Jeito::DoContra {
                // Mandou deitar? Ele levanta para trabalhar, e com gosto.
                (self.gnomos[i].folego, self.gnomos[i].animo, self.gnomos[i].cedo) = (75.0, 30.0, true);
                self.gnomos[i].p = self.grade.perto(p);
                self.revelar(i);
                self.falar(i, Vez::Contra, true);
                return cai(self);
            }
            if self.gnomos.iter().any(|g| g.cama == Some(l.id)) {
                self.falar(i, Vez::SemVaga, true);
                return self.mudar(i, Fazer::Parado, 1.0);
            }
            return self.deitar(i, Some(l.id), 45.0);
        }
        if l.tipo == Tipo::Catapulta && self.parte < Parte::Noite && l.conta <= 0.0 && self.lancar(i, &l) {
            return;
        }
        let Some(vaga) = livre else {
            self.falar(i, Vez::SemVaga, true);
            self.avisar(format!("{}: sem vaga", l.tipo.nome()), Tom::Calmo);
            return self.mudar(i, Fazer::Parado, 1.0);
        };
        let folego = if jeito == Jeito::Teimoso { 85.0 } else { self.folego_cheio(i) };
        let g = &mut self.gnomos[i];
        let novo = g.posto != Some(Posto { lugar: l.id, vaga });
        // O que ele juntou no outro posto fica por lá: vai entregar antes de começar.
        if novo {
            g.monte = 0.0;
        }
        (g.posto, g.chamado, g.cedo, g.folego) = (Some(Posto { lugar: l.id, vaga }), None, true, folego);
        if novo {
            self.falar(i, Vez::PostoNovo, false);
        }
        if l.tipo.vigia() && self.parte < Parte::Tarde {
            self.avisar("O vigia assume no fim da tarde", Tom::Calmo);
        }
        cai(self);
    }

    /// Catapulta de dia: manda o gnomo pelo ar direto para o posto dele.
    fn lancar(&mut self, i: usize, l: &Lugar) -> bool {
        let alvo = self.gnomos[i].posto.and_then(|p| self.lugar(p.lugar)).filter(|o| o.id != l.id && o.tipo.rende().is_some()).map(|o| self.grade.perto(self.moldes.ponto(o, "posto1").0));
        let Some(alvo) = alvo else { return false };
        let tempo = 1.35;
        let d = (alvo - l.p) / tempo;
        let folego = self.folego_cheio(i);
        self.mudar(i, Fazer::Voar, f32::MAX);
        let g = &mut self.gnomos[i];
        (g.p, g.alto, g.v) = (l.p, 0.8, vec3(d.x, G * tempo * 0.5 - 0.8 / tempo, d.y));
        (g.animo, g.cedo, g.folego) = (25.0, true, folego);
        self.falar(i, Vez::Jogado, true);
        if let Some(l) = self.lugar_mut(l.id) {
            l.conta = 3.0;
        }
        self.eventos.push(Evento::Tiro { de: l.p, para: alvo, grande: true });
        true
    }

    /// Solta um vaga-lume no chão para clarear um canto por meio minuto.
    pub fn largar_vagalume(&mut self, p: Vec2) -> bool {
        let pode = self.parte == Parte::Noite && self.gastar([0, 0, 0, 1, 0]);
        if pode {
            self.soltos.push(vec3(p.x, p.y, 28.0));
        }
        pode
    }

    pub(crate) fn copias(&self, t: Tipo) -> u32 {
        (self.lugares.iter().filter(|l| l.tipo == t).count() - COMECO.iter().filter(|c| c.0 == t).count()) as u32
    }
    /// Cada cópia custa 15% a mais que a anterior. Enfeite custa sempre o mesmo.
    pub fn custo(&self, t: Tipo) -> [u32; 5] {
        let vezes = if t.enfeite() { 1.0 } else { 1.15f32.powi(self.copias(t) as i32) };
        t.ficha().map_or([0; 5], |f| f.custo.map(|c| (c as f32 * vezes).ceil() as u32))
    }
    /// Já aparece no menu? E ainda cabe mais um?
    pub fn liberado(&self, t: Tipo) -> bool {
        t.ficha().is_some_and(|f| match f.dia {
            // A neve que ficou no chão depois do degelo não serve: daria outra pimenta.
            0 if t == Tipo::Boneco => self.tempo == Tempo::Neve && self.neve > BONECO,
            0 => self.achados.contains(&t),
            dia => self.dia >= dia,
        })
    }
    pub fn restam(&self, t: Tipo) -> u32 {
        t.ficha().map_or(0, |f| f.max.saturating_sub(self.copias(t)))
    }
    /// O feitio da próxima obra deste tipo: o que menos se repete na vila.
    pub fn feitio(&self, t: Tipo) -> u8 {
        (0..3).min_by_key(|n| self.lugares.iter().filter(|l| l.tipo == t && l.feitio == *n).count()).unwrap_or(0)
    }
    /// O predinho em cima do qual a caixinha solta em `p` vira mais um andar.
    pub fn empilha(&self, t: Tipo, p: Vec2) -> Option<u32> {
        let alto = |l: &&Lugar| l.pronto() && l.em_obra().is_none() && l.tipo.nivel(l.nivel + 1).is_some();
        self.lugares.iter().filter(|l| t == Tipo::Predio && l.tipo == t && l.p.distance(p) < 1.3).find(alto).map(|l| l.id)
    }

    pub fn cabe(&self, t: Tipo, p: Vec2) -> Result<(), &'static str> {
        if self.empilha(t, p).is_some() { Ok(()) } else { self.cabe_sem(t, p, None) }
    }
    /// Cabe em `p`, sem contar o lugar `menos`? É ele que está saindo dali.
    pub(crate) fn cabe_sem(&self, t: Tipo, p: Vec2, menos: Option<u32>) -> Result<(), &'static str> {
        let r = t.raio();
        if p.length() + r * 0.6 > CLAREIRA - 0.5 {
            return Err("Fora da clareira");
        }
        // Porta, posto e entrega também têm de ficar no seco.
        let alcance = self.moldes.de(t).pontos.iter().map(|x| x.1.xz().length()).fold(r * 0.8, f32::max);
        if self.mapa.dist_riacho(p) < MARGEM + alcance {
            return Err("Perto demais do riacho");
        }
        let lugar = self.lugares.iter().any(|l| Some(l.id) != menos && l.p.distance(p) < r + l.tipo.raio() * 0.85);
        // A pilha anda com o galpão: quando é ele que se muda, ela não atrapalha.
        let fixo = |nome: &str| if nome.starts_with("estoque") { t != Tipo::Galpao } else { matches!(nome, "varal" | "mesa_costura") };
        let pilha = self.mapa.enfeites.iter().any(|e| fixo(e.nome) && e.p.distance(p) < r + 0.9);
        let estaca = self.ladroes.iter().filter(|l| l.preso()).any(|l| l.estaca.is_some_and(|e| e.0.distance(p) < r + 1.0));
        if lugar || pilha || estaca { Err("Já tem coisa aqui") } else { Ok(()) }
    }

    pub fn construir(&mut self, t: Tipo, p: Vec2, giro: f32) -> Result<u32, String> {
        if !self.liberado(t) || self.restam(t) == 0 {
            return Err(format!("{}: não dá para fazer mais", t.nome()));
        }
        if let Some(id) = self.empilha(t, p) {
            return self.melhorar(id).map(|()| id);
        }
        self.cabe(t, p)?;
        let custo = self.custo(t);
        if !self.gastar(custo) {
            let aviso = format!("{}.", falas::falta(&custo, &self.estoque));
            self.eventos.push(Evento::Recusou(aviso.clone()));
            return Err(aviso);
        }
        let id = self.proximo;
        self.proximo += 1;
        let mut l = Lugar::novo(id, t, p, giro);
        (l.obra, l.feitio) = (0.0, self.feitio(t));
        // Enfeite fica pronto na hora.
        if t.enfeite() {
            (l.obra, l.conta) = (1.0, if t == Tipo::Espantalho { SUSTOS } else { 0.0 });
            l.aceso = t == Tipo::PosteVela && self.parte == Parte::Noite;
        }
        self.levantar_pincel();
        self.lembrar(Era::Lugar(id, None));
        self.lugares.push(l);
        self.refazer_grade();
        for i in 0..self.gnomos.len() {
            let g = &self.gnomos[i];
            if g.visivel() && g.cama.is_none() && g.alto < 0.1 && g.p.distance(p) < t.raio() {
                self.gnomos[i].p = self.grade.perto(g.p);
            }
        }
        self.eventos.push(if t.enfeite() { Evento::Enfeitou(id) } else { Evento::ObraNova(id) });
        Ok(id)
    }

    /// Começa a melhoria do lugar `id`. Ele segue funcionando enquanto a turma martela.
    pub fn melhorar(&mut self, id: u32) -> Result<(), String> {
        let Some((l, n)) = self.lugar(id).and_then(|l| Some((l, l.tipo.nivel(l.nivel + 1)?))) else { return Err("Daqui não passa".into()) };
        if !l.pronto() || l.em_obra().is_some() {
            return Err("Espere a obra acabar".into());
        }
        if self.dia < n.dia {
            return Err(format!("Só a partir do dia {}", n.dia));
        }
        let nivel = l.nivel;
        if !self.gastar(n.custo) {
            let aviso = format!("{}.", falas::falta(&n.custo, &self.estoque));
            self.eventos.push(Evento::Recusou(aviso.clone()));
            return Err(aviso);
        }
        self.levantar_pincel();
        self.lembrar(Era::Reforma(id, nivel, None));
        if let Some(l) = self.lugar_mut(id) {
            l.reforma = Some(0.0);
        }
        self.eventos.push(Evento::ObraNova(id));
        Ok(())
    }

    /// Obra sem ninguém chama dois: primeiro quem está à toa por perto, depois quem trabalha. Remendo chama um só, e só
    /// quem está à toa.
    fn mutirao(&mut self, obra: u32, p: Vec2, remendo: bool) {
        let tem_gente = |g: &Gnomo| match g.fazer {
            Fazer::Construir(x) | Fazer::Andar(Motivo::Obra(x)) => x == obra,
            Fazer::Cochilar | Fazer::Bocejar | Fazer::Esconder(_) | Fazer::Conversar(_) | Fazer::Fora | Fazer::Andar(Motivo::Fuga) => false,
            _ => g.chamado == Some(obra),
        };
        if self.parte == Parte::Noite || self.gnomos.iter().any(|g| tem_gente(g) || g.fazer == Fazer::Despedir) {
            return;
        }
        let mut livres: Vec<(bool, f32, usize)> = self.gnomos.iter().enumerate().filter_map(|(i, g)| match g.fazer {
            Fazer::Sentar | Fazer::Parado | Fazer::Andar(Motivo::Passeio | Motivo::Fogueira) if g.chamado.is_none() && self.partida != Some(g.id) => Some((false, g.p.distance(p), i)),
            // Quem acabou de ser posto ali pela mão fica.
            Fazer::Trabalhar if g.t > 6.0 && !remendo => Some((true, g.p.distance(p), i)),
            _ => None,
        }).collect();
        livres.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        for (_, _, i) in livres.into_iter().take(if remendo { 1 } else { 2 }) {
            self.gnomos[i].chamado = Some(obra);
            self.mudar(i, Fazer::Parado, 0.4);
        }
    }

    /// Desmonta o que o jogador ergueu e devolve metade do material, com o das melhorias. Enfeite devolve tudo, e do
    /// predinho sai um andar por vez, o de cima primeiro.
    pub fn desmontar(&mut self, id: u32) -> bool {
        if let Some(l) = self.lugar_mut(id).filter(|l| l.tem_andar_em_cima()) {
            // O que ainda está subindo é o de cima.
            let n = l.nivel + u8::from(l.reforma.take().is_some());
            l.nivel = n - 1;
            let custo = l.tipo.nivel(n).map_or([0; 5], |n| n.custo);
            self.levantar_pincel();
            self.despejar(id);
            self.devolver(custo.map(|c| c / 2));
            // As mexidas dele continuam na lista do Z: sem elas, o que veio antes voltaria para dentro dele.
            // Com o andar foi a sombra que ele fazia.
            self.refazer_bonus();
            return true;
        }
        let Some(l) = self.remover(id) else { return false };
        let mut custo = self.custo(l.tipo);
        for n in (1..=l.nivel).filter_map(|n| l.tipo.nivel(n)) {
            custo.iter_mut().zip(n.custo).for_each(|(c, n)| *c += n);
        }
        self.levantar_pincel();
        if l.tipo.enfeite() {
            self.devolver(custo);
            self.lembrar(Era::Lugar(id, Some(Box::new(l))));
        } else {
            self.devolver(custo.map(|c| c / 2));
            self.devolver(l.cara.preco_sem(Cara::default()));
            self.esquecer(id);
        }
        self.refazer_grade();
        true
    }

    /// Tira da vila o que o jogador ergueu. Quem estava dentro sai, e quem trabalhava ali fica sem posto.
    pub(crate) fn remover(&mut self, id: u32) -> Option<Lugar> {
        let k = self.lugares.iter().position(|l| l.id == id && l.tipo.ficha().is_some()).filter(|k| *k >= COMECO.len())?;
        let l = self.lugares.remove(k);
        for i in 0..self.gnomos.len() {
            let g = &self.gnomos[i];
            let aqui = g.cama == Some(id) || g.fazer == Fazer::Dormir(Some(id)) || g.fazer == Fazer::Esconder(id) || (g.posto.is_some_and(|p| p.lugar == id) && matches!(g.fazer, Fazer::Trabalhar | Fazer::Vigiar | Fazer::Bocejar | Fazer::Fingir | Fazer::Admirar | Fazer::Empacar));
            if g.posto.is_some_and(|p| p.lugar == id) {
                self.gnomos[i].posto = None;
            }
            if aqui {
                self.sair_do_canto(i);
                self.mudar(i, Fazer::Parado, 1.0);
            }
        }
        Some(l)
    }

    pub fn gravar_runa(&mut self, k: usize) -> bool {
        if k >= RUNAS.len() || self.runas[k] || !self.gastar([0, 0, 0, 0, RUNAS[k].custo]) {
            return false;
        }
        self.runas[k] = true;
        // O bando de hoje já estava combinado: a Lua vale desde a primeira noite.
        if k == LUA && self.trama.fila.len() > 1 {
            self.trama.fila.pop();
        }
        self.eventos.push(Evento::Runa(k));
        self.anotar(RUNAS[k].caso.into());
        true
    }

    /// Obras, moinho, sineta e as cenas que têm hora para acabar.
    pub(crate) fn cuidar_dos_lugares(&mut self, dt: f32) {
        for k in 0..self.lugares.len() {
            let id = self.lugares[k].id;
            if let Some(feito) = self.lugares[k].em_obra() {
                let remendo = self.lugares[k].conserto.is_some() && self.lugares[k].mordido();
                self.mutirao(id, self.lugares[k].p, remendo);
                let gente: Vec<usize> = (0..self.gnomos.len()).filter(|i| self.gnomos[*i].fazer == Fazer::Construir(id)).collect();
                let forca: f32 = gente.iter().map(|i| self.ritmo(*i)).sum();
                let l = &mut self.lugares[k];
                let nova = l.obra < 1.0;
                // Sem ninguém a obra anda a passo de lesma, mas anda. Mordida espera a agulha.
                let feito = (feito + dt * (if remendo { 0.0 } else { 0.1 } + forca) / l.demora()).min(1.0);
                if nova {
                    l.obra = feito;
                } else if l.conserto.is_some() {
                    l.conserto = Some(feito);
                } else {
                    l.reforma = Some(feito);
                }
                if feito >= 1.0 {
                    let tipo = l.tipo;
                    if nova {
                        self.contas.obras += 1;
                    } else if l.conserto.take().is_some() {
                        (l.dano, l.improviso, l.remendo) = (0.0, false, remendo);
                        if remendo {
                            self.contar_o_remendo(tipo, gente.first().map(|i| self.gnomos[*i].nome.clone()));
                        } else {
                            self.contas.consertos += 1;
                        }
                    } else {
                        (l.reforma, l.nivel) = (None, l.nivel + 1);
                        self.contas.melhorias += 1;
                        let (nivel, camas) = (l.nivel, l.camas());
                        self.festejar_o_nivel(tipo, nivel, camas);
                    }
                    self.refazer_bonus();
                    self.eventos.push(if remendo { Evento::Remendou(id) } else { Evento::ObraPronta(id) });
                    for i in &gente {
                        self.animar(*i, 0.5);
                        self.mudar(*i, Fazer::Comemorar, 1.6);
                    }
                    if let Some(i) = gente.first() {
                        self.falar(*i, Vez::Obra, true);
                    }
                    // Só a primeira de cada tipo vira história.
                    if nova && self.prontos(tipo) == 1 + COMECO.iter().filter(|c| c.0 == tipo).count() as u32 {
                        self.anotar(match gente.get(self.contas.obras as usize % gente.len().max(1)) {
                            Some(i) => falas::da_obra(tipo, &self.gnomos[*i].nome),
                            None => {
                                let (a, o) = if tipo.dela() { ("A", "a") } else { ("O", "o") };
                                format!("{a} {} ficou pront{o}. Ninguém viu quem terminou.", tipo.nome().to_lowercase())
                            }
                        });
                    }
                }
            }
            if !self.lugares[k].pronto() {
                continue;
            }
            let dia = matches!(self.parte, Parte::Servico | Parte::Tarde);
            let l = &mut self.lugares[k];
            match l.tipo {
                Tipo::Sineta | Tipo::Catapulta => l.conta = (l.conta - dt).max(0.0),
                Tipo::Moinho if dia && l.conta > 0.0 => {
                    l.conta -= dt;
                    l.monte += dt * (1.0 + l.bonus) * l.firmeza() / 24.0;
                    if l.monte >= 1.0 {
                        l.monte -= 1.0;
                        let p = self.moldes.ponto(&self.lugares[k], "saida").0;
                        self.ganhar(Recurso::Lenha, 1, p, 0.8);
                    }
                }
                _ => {}
            }
        }
        if let Some(i) = self.gnomos.iter().position(|g| g.fazer == Fazer::Despedir && g.t >= g.ate) {
            self.partir(i);
        }
        self.tagarelar();
    }

    /// O primeiro remendo da vila explica os outros: mordida pequena ninguém precisa mandar consertar.
    fn contar_o_remendo(&mut self, t: Tipo, quem: Option<String>) {
        self.contas.remendos += 1;
        if let Some(quem) = quem.filter(|_| self.contas.remendos == 1) {
            let nome = format!("{} {}", if t.dela() { "a" } else { "o" }, t.nome().to_lowercase());
            self.avisar(format!("{quem} remendou {nome}. Mordida pequena a vila conserta sozinha."), Tom::Bom);
            self.anotar(format!("{quem} passou agulha n{nome} depois do besouro. Ficou um pano à vista."));
        }
    }

    /// Subiu de nível: avisa o que mudou e, na primeira vez de cada um, conta na crônica.
    fn festejar_o_nivel(&mut self, t: Tipo, nivel: u8, camas: usize) {
        let (a, nome) = (if t.dela() { "A" } else { "O" }, t.nome().to_lowercase());
        let texto = match t {
            Tipo::Predio => format!("O predinho ganhou mais um andar. Agora são {camas} camas."),
            _ if t.casa() => format!("{a} {nome} cresceu: agora são {camas} camas."),
            _ => format!("{a} {nome} chegou ao nível {}. Rende mais e carrega mais.", nivel + 1),
        };
        self.avisar(texto.clone(), Tom::Bom);
        if self.lugares.iter().filter(|l| l.tipo == t && l.nivel >= nivel).count() == 1 {
            self.anotar(texto);
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::Moldes;
    use glam::vec2;

    const DT: f32 = 1.0 / 30.0;

    fn vila() -> Mundo {
        let mut m = Mundo::novo(5, Moldes::de_teste());
        (m.dia, m.parte, m.hora, m.estoque) = (5, Parte::Servico, 0.0, [99, 99, 99, 0, 0]);
        m.olhar_o_ceu();
        m.praga = None;
        m
    }
    fn de(m: &Mundo, t: Tipo) -> u32 {
        m.lugares.iter().find(|l| l.tipo == t).map_or(0, |l| l.id)
    }
    fn esperar(m: &mut Mundo, id: u32) {
        for _ in 0..3000 {
            m.passar(DT);
            if m.lugar(id).is_some_and(|l| l.em_obra().is_none()) {
                return;
            }
        }
        panic!("a obra não acaba");
    }

    /// Paga, continua rendendo durante a reforma, sobe de nível e para no último.
    #[test]
    fn melhoria_custa_dura_e_vale() {
        for (t, ultimo) in [(Tipo::Lenheiro, 2), (Tipo::Canteiro, 2), (Tipo::Bota, 2)] {
            let mut m = vila();
            let id = de(&m, t);
            let antes = (m.camas(), m.lugar(id).and_then(Lugar::rende).map(|r| (r.tempo, r.lote)));
            for n in 1..=ultimo {
                let (tem, preco) = (m.estoque, t.nivel(n).expect("tem nível").custo);
                m.melhorar(id).expect("paga");
                assert_eq!(m.estoque[0], tem[0] - preco[0]);
                assert!(m.lugar(id).is_some_and(|l| l.pronto() && l.em_obra() == Some(0.0)), "{t:?} parou na reforma");
                assert!(m.melhorar(id).is_err(), "duas reformas de uma vez");
                esperar(&mut m, id);
                assert_eq!(m.lugar(id).map(|l| l.nivel), Some(n));
                m.estoque = [99, 99, 99, 0, 0];
            }
            assert_eq!(m.melhorar(id), Err("Daqui não passa".into()));
            let depois = (m.camas(), m.lugar(id).and_then(Lugar::rende).map(|r| (r.tempo, r.lote)));
            assert!(depois.0 > antes.0 || depois.1.zip(antes.1).is_some_and(|(d, a)| d.0 < a.0 && d.1 > a.1), "{t:?}: {antes:?} para {depois:?}");
            assert_eq!(m.contas.melhorias, u32::from(ultimo));
        }
        let mut m = vila();
        m.dia = 2;
        assert!(m.melhorar(de(&m, Tipo::Lenheiro)).is_err_and(|e| e.contains("dia 3")));
        (m.dia, m.estoque) = (3, [3, 0, 0, 0, 0]);
        assert!(m.melhorar(de(&m, Tipo::Lenheiro)).is_err_and(|e| e.starts_with("Faltam")));
    }

    /// Remendo é serviço de quem está à toa: chama um só, e não tira ninguém do trabalho.
    #[test]
    fn remendo_nao_tira_ninguem_do_servico() {
        let chama = |fazer: Fazer, remendo: bool| {
            let mut m = vila();
            m.gnomos.iter_mut().for_each(|g| (g.fazer, g.t, g.chamado) = (fazer, 9.0, None));
            let (id, p) = (de(&m, Tipo::Lenheiro), vec2(-7.0, 6.0));
            m.mutirao(id, p, remendo);
            m.gnomos.iter().filter(|g| g.chamado == Some(id)).count()
        };
        assert_eq!([chama(Fazer::Trabalhar, true), chama(Fazer::Parado, true)], [0, 1]);
        assert_eq!([chama(Fazer::Trabalhar, false), chama(Fazer::Parado, false)], [2, 2], "obra de verdade chama dois");
    }

    /// Moinho mordido também mói 15% mais devagar.
    #[test]
    fn moinho_mordido_moi_menos() {
        let moi = |dano: f32| {
            let mut m = vila();
            m.lugares.push(Lugar { dano, conta: 9e9, ..Lugar::novo(900, Tipo::Moinho, vec2(-3.0, 9.0), 0.0) });
            let (tinha, mut t) = (m.estoque[0], 0.0);
            while m.estoque[0] == tinha {
                m.cuidar_dos_lugares(DT);
                t += DT;
            }
            t
        };
        let (inteiro, mordido) = (moi(0.0), moi(0.3));
        assert!((inteiro / mordido - 0.85).abs() < 0.02, "{inteiro} s inteiro e {mordido} s mordido");
    }

    /// Caixinha em cima de caixinha: até quatro andares no mesmo chão, e chega gente para morar.
    #[test]
    fn caixinha_empilha_ate_quatro_andares() {
        let mut m = vila();
        let p = vec2(-3.0, 9.0);
        let id = m.construir(Tipo::Predio, p, 30.0).expect("cabe");
        assert_eq!(m.empilha(Tipo::Predio, p), None, "empilhou em obra");
        esperar(&mut m, id);
        let camas = m.camas();
        for andar in 2..=4 {
            m.estoque = [99, 99, 99, 0, 0];
            assert_eq!(m.cabe(Tipo::Predio, p + vec2(0.4, 0.2)), Ok(()));
            assert_eq!(m.construir(Tipo::Predio, p + vec2(0.4, 0.2), 0.0), Ok(id));
            esperar(&mut m, id);
            assert_eq!(m.camas(), camas + 3 * (andar - 1));
        }
        assert_eq!(m.cabe(Tipo::Predio, p), Err("Já tem coisa aqui"), "o quinto andar não existe");
        assert_eq!(m.lugares.iter().filter(|l| l.tipo == Tipo::Predio).count(), 1);
        // Com cama sobrando chega um por dia, também nos dias ímpares, até lotar. Sem besouro para quebrar o prédio.
        m.bichos = crate::Bichos::Longe;
        let mut chegaram = vec![];
        while m.dia < 12 {
            m.trama.fila.clear();
            m.estoque[1] = 99;
            let (dia, n) = (m.dia, m.contas.chegadas);
            while m.dia == dia {
                m.passar(DT);
            }
            chegaram.push(m.contas.chegadas - n);
        }
        assert!(chegaram.iter().take(5).all(|n| *n == 1), "{chegaram:?}");
        // Desmontar tira um andar por vez, o de cima primeiro, com metade do que ele custou. O térreo é o último.
        m.estoque = [0; 5];
        let metade = |n: u8| Tipo::Predio.nivel(n).map_or([0; 5], |q| q.custo.map(|c| c / 2));
        for n in [3u8, 2, 1] {
            m.estoque = [0; 5];
            m.gnomos[0].cama = Some(id);
            assert!(m.desmontar(id) && m.gnomos.iter().all(|g| g.cama != Some(id)));
            assert_eq!((m.lugar(id).map(|l| l.nivel), m.camas(), m.estoque), (Some(n - 1), camas + 3 * (usize::from(n) - 1), metade(n)));
        }
        // O andar que mal começou a subir é o de cima.
        m.estoque = [99; 5];
        assert_eq!(m.construir(Tipo::Predio, p, 0.0), Ok(id));
        m.estoque = [0; 5];
        assert!(m.desmontar(id) && m.lugar(id).is_some_and(|l| l.nivel == 0 && l.em_obra().is_none()));
        assert_eq!(m.estoque, metade(1));
        assert!(m.desmontar(id) && m.lugar(id).is_none());
    }

    #[test]
    fn enfeite_fica_pronto_na_hora_custa_sempre_o_mesmo_e_devolve_tudo() {
        let mut m = vila();
        let (tem, preco) = (m.estoque, m.custo(Tipo::Bandeirinhas));
        let mut feitos = vec![];
        for k in 0..3 {
            let p = (0..400).map(|j| rumo(j as f32 * 137.5) * (6.0 + 0.03 * j as f32)).find(|p| m.cabe(Tipo::Bandeirinhas, *p).is_ok()).expect("cabe");
            feitos.push(m.construir(Tipo::Bandeirinhas, p, 15.0 * k as f32).expect("paga"));
            assert!(m.lugar(feitos[k]).is_some_and(|l| l.pronto() && l.giro == 15.0 * k as f32));
            assert_eq!(m.custo(Tipo::Bandeirinhas), preco);
        }
        assert!(feitos.into_iter().all(|id| m.tirar(crate::terreno::Coisa::Lugar(id))));
        assert_eq!(m.estoque, tem);
        // Boneco só na neve, e some com o sol.
        assert!(!m.liberado(Tipo::Boneco));
        m.neve = 1.0;
        assert!(!m.liberado(Tipo::Boneco), "o sol já voltou");
        m.tempo = Tempo::Neve;
        assert!(m.liberado(Tipo::Boneco) && m.construir(Tipo::Boneco, vec2(-3.0, 9.0), 0.0).is_ok());
        m.tempo = Tempo::Sol;
        m.derreter();
        assert!(!m.lugares.iter().any(|l| l.tipo == Tipo::Boneco));
    }
}
