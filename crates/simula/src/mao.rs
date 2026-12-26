//! O Dedo: cutucar, pegar, soltar, arremessar, abanar, tocar nas coisas e construir.
use crate::falas::{self, Vez};
use crate::gente::{Fazer, Gnomo, Jeito, Motivo};
use crate::ladrao::{Meia, Trama};
use crate::mapa::{CLAREIRA, COMECO, MARGEM};
use crate::mundo::{ASSOBIO, LUA, MAO_GRANDE, Mundo, Parte, Preso, RUNAS};
use crate::obra::{Lugar, Posto, Tipo};
use crate::vida::{ADMIRA, REFAZ, TOMBO};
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
        let agora = self.t;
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
        if terceiro && j != Jeito::Teimoso {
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
                let rende = self.gnomos[i].posto.and_then(|p| self.lugar(p.lugar)).and_then(|l| l.tipo.rende());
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
            Fazer::Trabalhar | Fazer::Vigiar | Fazer::Construir(_) | Fazer::Descarregar(_) | Fazer::Andar(Motivo::Posto | Motivo::Entrega(_) | Motivo::Obra(_)) => {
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
            _ => {}
        }
    }

    pub fn pegar(&mut self, id: u32) -> bool {
        let cabe = if self.runas[MAO_GRANDE] { 3 } else { 1 };
        let Some(i) = self.indice(id) else { return false };
        let g = &self.gnomos[i];
        if self.mao.len() >= cabe || self.mao.iter().any(|p| matches!(p, Preso::Ladrao(_))) || !g.visivel() || matches!(g.fazer, Fazer::Despedir | Fazer::Voar | Fazer::Mao) {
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
        let serve = |l: &&Lugar| !l.pronto() || l.tipo.vagas() > 0 || l.tipo.macio();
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
        let alvo = self.recebe(p, mira).cloned();
        self.eventos.push(Evento::Soltou { g: id, posto: alvo.as_ref().is_some_and(|l| l.tipo.vagas() > 0) });
        let Some(l) = alvo else {
            if dormia {
                self.gnomos[i].p = self.grade.perto(p);
                return self.deitar(i, None, 28.0);
            }
            return self.mudar(i, if rapido { Fazer::Tombo } else { Fazer::Parado }, if rapido { TOMBO } else { 1.0 });
        };
        if !l.pronto() {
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
        let ocupada = |v: u8| self.gnomos.iter().any(|g| g.id != id && g.posto == Some(Posto { lugar: l.id, vaga: v }));
        let Some(vaga) = (0..l.tipo.vagas()).find(|v| !ocupada(*v)) else {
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

    fn copias(&self, t: Tipo) -> u32 {
        (self.lugares.iter().filter(|l| l.tipo == t).count() - COMECO.iter().filter(|c| c.0 == t).count()) as u32
    }
    /// Cada cópia custa 15% a mais que a anterior.
    pub fn custo(&self, t: Tipo) -> [u32; 5] {
        let vezes = 1.15f32.powi(self.copias(t) as i32);
        t.ficha().map_or([0; 5], |f| f.custo.map(|c| (c as f32 * vezes).ceil() as u32))
    }
    /// Já aparece no menu? E ainda cabe mais um?
    pub fn liberado(&self, t: Tipo) -> bool {
        t.ficha().is_some_and(|f| if f.dia == 0 { self.achados.contains(&t) } else { self.dia >= f.dia })
    }
    pub fn restam(&self, t: Tipo) -> u32 {
        t.ficha().map_or(0, |f| f.max.saturating_sub(self.copias(t)))
    }
    /// O feitio da próxima obra deste tipo: o que menos se repete na vila.
    pub fn feitio(&self, t: Tipo) -> u8 {
        (0..3).min_by_key(|n| self.lugares.iter().filter(|l| l.tipo == t && l.feitio == *n).count()).unwrap_or(0)
    }
    pub fn cabe(&self, t: Tipo, p: Vec2) -> Result<(), &'static str> {
        let r = t.raio();
        if p.length() + r * 0.6 > CLAREIRA - 0.5 {
            return Err("Fora da clareira");
        }
        // Porta, posto e entrega também têm de ficar no seco.
        let alcance = self.moldes.de(t).pontos.iter().map(|x| x.1.xz().length()).fold(r * 0.8, f32::max);
        if self.mapa.dist_riacho(p) < MARGEM + alcance {
            return Err("Perto demais do riacho");
        }
        let lugar = self.lugares.iter().any(|l| l.p.distance(p) < r + l.tipo.raio() * 0.85);
        let pilha = self.mapa.enfeites.iter().any(|e| (e.nome.starts_with("estoque") || matches!(e.nome, "varal" | "mesa_costura")) && e.p.distance(p) < r + 0.9);
        let estaca = self.ladroes.iter().filter(|l| l.preso()).any(|l| l.estaca.is_some_and(|e| e.0.distance(p) < r + 1.0));
        if lugar || pilha || estaca { Err("Já tem coisa aqui") } else { Ok(()) }
    }

    pub fn construir(&mut self, t: Tipo, p: Vec2, giro: f32) -> Result<u32, String> {
        if !self.liberado(t) || self.restam(t) == 0 {
            return Err(format!("{}: não dá para fazer mais", t.nome()));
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
        self.lugares.push(l);
        self.refazer_grade();
        for i in 0..self.gnomos.len() {
            let g = &self.gnomos[i];
            if g.visivel() && g.cama.is_none() && g.alto < 0.1 && g.p.distance(p) < t.raio() {
                self.gnomos[i].p = self.grade.perto(g.p);
            }
        }
        self.eventos.push(Evento::ObraNova(id));
        Ok(id)
    }

    /// Obra sem ninguém chama dois: primeiro quem está à toa por perto, depois quem trabalha.
    fn mutirao(&mut self, obra: u32, p: Vec2) {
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
            Fazer::Trabalhar if g.t > 6.0 => Some((true, g.p.distance(p), i)),
            _ => None,
        }).collect();
        livres.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        for (_, _, i) in livres.into_iter().take(2) {
            self.gnomos[i].chamado = Some(obra);
            self.mudar(i, Fazer::Parado, 0.4);
        }
    }

    /// Desmonta o que o jogador ergueu e devolve metade do material.
    pub fn desmontar(&mut self, id: u32) -> bool {
        let Some(k) = self.lugares.iter().position(|l| l.id == id && l.tipo.ficha().is_some()).filter(|k| *k >= COMECO.len()) else { return false };
        let l = self.lugares.remove(k);
        let custo = self.custo(l.tipo);
        for (e, c) in self.estoque.iter_mut().zip(custo) {
            *e += c / 2;
        }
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
        self.refazer_grade();
        true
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
            if !self.lugares[k].pronto() {
                self.mutirao(id, self.lugares[k].p);
                let gente: Vec<usize> = (0..self.gnomos.len()).filter(|i| self.gnomos[*i].fazer == Fazer::Construir(id)).collect();
                let forca: f32 = gente.iter().map(|i| self.ritmo(*i)).sum();
                let l = &mut self.lugares[k];
                // Sem ninguém a obra anda a passo de lesma, mas anda.
                l.obra += dt * (0.1 + forca) / l.tipo.ficha().map_or(10.0, |f| f.obra);
                if l.obra >= 1.0 {
                    l.obra = 1.0;
                    let tipo = l.tipo;
                    self.contas.obras += 1;
                    self.eventos.push(Evento::ObraPronta(id));
                    for i in &gente {
                        self.animar(*i, 0.5);
                        self.mudar(*i, Fazer::Comemorar, 1.6);
                    }
                    if let Some(i) = gente.first() {
                        self.falar(*i, Vez::Obra, true);
                    }
                    // Só a primeira de cada tipo vira história.
                    if self.prontos(tipo) == 1 + COMECO.iter().filter(|c| c.0 == tipo).count() as u32 {
                        self.anotar(match gente.get(self.contas.obras as usize % gente.len().max(1)) {
                            Some(i) => falas::da_obra(tipo, &self.gnomos[*i].nome),
                            None => {
                                let (a, o) = if tipo.dela() { ("A", "a") } else { ("O", "o") };
                                format!("{a} {} ficou pront{o}. Ninguém viu quem terminou.", tipo.nome().to_lowercase())
                            }
                        });
                    }
                }
                continue;
            }
            let dia = matches!(self.parte, Parte::Servico | Parte::Tarde);
            let l = &mut self.lugares[k];
            match l.tipo {
                Tipo::Sineta | Tipo::Catapulta => l.conta = (l.conta - dt).max(0.0),
                Tipo::Moinho if dia && l.conta > 0.0 => {
                    l.conta -= dt;
                    l.monte += dt / 24.0;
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
}
