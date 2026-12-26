//! A noite: luz, vigias e o Bando da Meia-Noite.
use crate::falas::Vez;
use crate::gente::{Fazer, Jeito, Motivo};
use crate::ladrao::{Ladrao, Meia, Trama};
use crate::mao::G;
use crate::mapa::LADOS;
use crate::mundo::{Mundo, Parte, Preso, TRANCA};
use crate::obra::Tipo;
use crate::sopa::Efeito;
use crate::vida::virar;
use crate::{Evento, Recurso, Tom, graus, rumo};
use glam::{Vec2, Vec3, Vec3Swizzles};

/// Até onde o vaga-lume solto pela mão clareia.
pub const CLARAO: f32 = 4.0;

impl Mundo {
    /// Quanta luz chega num ponto à noite, de 0 a 1.
    pub fn luz_em(&self, p: Vec2) -> f32 {
        let brilho = if self.sob(Efeito::Brilho) { 1.25 } else { 1.0 };
        let fixas = self.lugares.iter().filter(|l| l.aceso && l.pronto() && l.luz() > 0.0).map(|l| (l.p, l.luz()));
        let soltas = self.soltos.iter().map(|s| (s.xy(), CLARAO));
        let velas = self.mapa.velas().filter(|_| self.parte == Parte::Noite).map(|p| (p, Tipo::PosteVela.luz()));
        (fixas.chain(soltas).chain(velas).map(|(q, r)| 1.0 - p.distance(q) / (r * brilho)).fold(0.0, f32::max) * 2.2).min(1.0)
    }

    /// Alguém acordado no mirante?
    fn mirante(&self) -> bool {
        self.gnomos.iter().any(|g| g.fazer == Fazer::Vigiar && g.posto.and_then(|p| self.lugar(p.lugar)).is_some_and(|l| l.tipo == Tipo::Mirante))
    }

    pub(crate) fn vigiar(&mut self, i: usize, dt: f32) {
        if !self.hora_do_posto(i) {
            return self.decidir(i);
        }
        let noite = self.parte == Parte::Noite;
        let g = &mut self.gnomos[i];
        g.folego -= dt * if noite { 0.75 } else { 0.4 };
        // Aqui `monte` conta o tempo desde a última pedrada ou o último cutucão do velho.
        g.monte += dt;
        let (p, espera, cansou) = (g.p, g.monte, g.folego <= 0.0);
        // Do alto se enxerga mais longe, e com a sopa certa a pedra vai mais forte.
        let Some((tipo, longe)) = g.posto.and_then(|q| self.lugar(q.lugar)).map(|l| (l.tipo, 1.0 + l.bonus)) else { return self.decidir(i) };
        let forte = if self.sob(Efeito::Coragem) { 1.5 } else { 1.0 };
        match tipo {
            Tipo::Banquinho if espera > 8.0 => {
                let k = (0..self.gnomos.len()).find(|k| {
                    let o = &self.gnomos[*k];
                    *k != i && o.p.distance(p) < 8.5 && matches!(o.fazer, Fazer::Cochilar | Fazer::Conversar(_)) && o.cama.is_none() && o.t > 3.0
                });
                if let Some(k) = k {
                    self.gnomos[i].monte = 0.0;
                    self.falar(i, Vez::ParaVelho, true);
                    self.acordar(k);
                }
            }
            Tipo::Estilingue if noite && espera > 3.4 => {
                if let Some(k) = self.alvo(p, 10.0 * longe) {
                    self.atirar(i, k, 1.6 * forte, false);
                }
            }
            Tipo::Catapulta if noite && espera > 6.5 => {
                if let Some(k) = self.alvo(p, 17.0 * longe) {
                    let onde = self.ladroes[k].p;
                    self.atirar(i, k, 3.0 * forte, true);
                    for o in 0..self.ladroes.len() {
                        if o != k && self.ladroes[o].p.distance(onde) < 2.6 {
                            self.assustar_ladrao(o, 2.0);
                        }
                    }
                }
            }
            _ => {}
        }
        if cansou {
            // Conversa fiada por perto não deixa o vigia dormir.
            let prosa = noite && self.gnomos.iter().any(|o| o.jeito == Jeito::Tagarela && o.p.distance(p) < 6.0 && o.fazer == Fazer::Vigiar && o.p != p);
            if prosa {
                self.gnomos[i].folego = 12.0;
            } else {
                self.mudar(i, Fazer::Bocejar, crate::vida::AVISO);
                self.falar(i, Vez::Bocejo, false);
            }
        }
    }

    /// Ladrão mais perto dentro do alcance; no escuro só dá para acertar de perto.
    fn alvo(&self, p: Vec2, alcance: f32) -> Option<usize> {
        self.ladroes
            .iter()
            .enumerate()
            .filter(|(_, l)| matches!(l.fazer, Trama::Chegar | Trama::Aprontar) || (l.fazer == Trama::Fugir && l.saque.is_some()))
            .map(|(k, l)| (k, l.p.distance(p), alcance * (0.5 + 0.5 * l.visto)))
            .filter(|(_, d, a)| d < a)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|a| a.0)
    }

    fn atirar(&mut self, i: usize, k: usize, dano: f32, grande: bool) {
        let g = &mut self.gnomos[i];
        g.monte = 0.0;
        g.giro = graus(self.ladroes[k].p - g.p);
        self.eventos.push(Evento::Tiro { de: g.p, para: self.ladroes[k].p, grande });
        self.assustar_ladrao(k, dano);
    }

    pub fn cutucar_ladrao(&mut self, id: u32) {
        if let Some(k) = self.ladroes.iter().position(|l| l.id == id) {
            self.eventos.push(Evento::CutucouLadrao(id));
            self.assustar_ladrao(k, 1.0);
        }
    }

    pub(crate) fn assustar_ladrao(&mut self, k: usize, dano: f32) {
        let l = &mut self.ladroes[k];
        if l.coragem <= 0.0 || matches!(l.fazer, Trama::Mao | Trama::Voar | Trama::Tonto) {
            return;
        }
        l.coragem -= dano;
        if l.coragem <= 0.0 {
            self.cair(k);
        }
    }

    /// Solta o que roubou; o material volta para a pilha.
    pub(crate) fn largar_saque(&mut self, k: usize) -> bool {
        let l = &mut self.ladroes[k];
        let (p, saque, refem) = (l.p, l.saque.take(), l.refem.take());
        if let Some((r, n)) = saque {
            self.estoque[r as usize] += n;
            self.trama.levado[r as usize] -= n;
        }
        if let Some(i) = refem.and_then(|id| self.indice(id)) {
            self.gnomos[i].p = self.grade.perto(p);
            self.mudar(i, Fazer::Assustar, 1.2);
            self.falar(i, Vez::Ladrao, true);
        }
        saque.is_some()
    }

    /// Perdeu a coragem: larga tudo e cai na mão da vila.
    fn cair(&mut self, k: usize) {
        let largou = self.largar_saque(k);
        let l = &mut self.ladroes[k];
        let (id, p) = (l.id, l.p);
        self.eventos.push(Evento::LadraoCaiu { l: id, largou });
        self.contas.espantou += 1;
        self.ganhar(Recurso::Fe, 1, p, 1.2);
        self.prender(k);
    }

    /// Some pelo lado de onde veio.
    pub(crate) fn fugir_ladrao(&mut self, k: usize) {
        let l = &self.ladroes[k];
        let rota = self.grade.rota(l.p, LADOS[l.lado].1);
        let l = &mut self.ladroes[k];
        (l.fazer, l.t, l.rota, l.alto) = (Trama::Fugir, 0.0, rota, 0.0);
    }

    fn nascer(&mut self, meia: Meia, lado: usize) {
        let mut d = self.dado();
        let id = self.proximo;
        self.proximo += 1;
        let p = LADOS[lado].1 + d.disco(1.6);
        self.ladroes.push(Ladrao {
            id,
            meia,
            p,
            alto: 0.0,
            giro: graus(-p),
            vel: 0.0,
            v: Vec3::ZERO,
            fazer: if self.trama.espia { Trama::Espiar } else { Trama::Chegar },
            t: 0.0,
            rota: vec![],
            saque: None,
            coragem: meia.coragem(),
            visto: 0.0,
            lado,
            alvo: None,
            apagou: 0,
            refem: None,
            percebido: false,
            foi: false,
            estaca: None,
            molhado: 0.0,
        });
        self.trama.veio += u32::from(!self.trama.espia);
        self.mirar(self.ladroes.len() - 1);
    }

    /// Escolhe para onde o ladrão vai agora.
    fn mirar(&mut self, k: usize) {
        let l = &self.ladroes[k];
        let (p, id) = (l.p, l.id);
        let galpao = self.lugares.iter().find(|l| l.tipo == Tipo::Galpao).map(|l| self.moldes.ponto(l, "entrega").0 + rumo(id as f32 * 83.0) * 1.1);
        let mut lampiao = None;
        let alvo = match l.meia {
            _ if l.fazer == Trama::Espiar => Some(p * 0.68),
            Meia::Fina => galpao,
            Meia::Meiao => {
                // Barril com gente dentro parece mais pesado: deve ser coisa boa.
                let cheio = self.gnomos.iter().find_map(|g| match g.fazer {
                    Fazer::Esconder(l) => self.lugar(l).filter(|l| l.tipo == Tipo::Barril).map(|l| (g.id, l.p)),
                    _ => None,
                });
                self.ladroes[k].alvo = cheio.map(|c| c.0);
                cheio.map(|c| c.1).or(galpao)
            }
            Meia::PeFrio => {
                let l = self.lugares.iter().filter(|l| l.aceso && l.tipo == Tipo::Lampiao).min_by(|a, b| a.p.distance_squared(p).total_cmp(&b.p.distance_squared(p)));
                lampiao = l.map(|l| l.id);
                l.map(|l| l.p + (p - l.p).normalize_or(Vec2::Y))
            }
            Meia::Chule => {
                // Dança na cara do vigia, não dentro dele.
                let vigia = self.gnomos.iter().find(|g| g.fazer == Fazer::Vigiar).map(|g| self.grade.perto(g.p + (p - g.p).normalize_or(Vec2::Y) * 1.3));
                vigia.or_else(|| self.lugares.iter().find(|l| l.tipo == Tipo::Bota).map(|l| self.moldes.ponto(l, "porta").0))
            }
        };
        if self.ladroes[k].meia == Meia::PeFrio {
            self.ladroes[k].alvo = lampiao;
        }
        match alvo {
            Some(a) => self.ladroes[k].rota = self.grade.rota(p, self.grade.perto(a)),
            None => self.fugir_ladrao(k),
        }
    }

    pub(crate) fn passar_a_noite(&mut self, dt: f32) {
        self.soltos.iter_mut().for_each(|s| s.z -= dt);
        self.soltos.retain(|s| s.z > 0.0);
        if self.parte == Parte::Noite {
            while self.trama.fila.first().is_some_and(|f| f.0 <= self.hora) {
                let (_, meia, lado) = self.trama.fila.remove(0);
                self.nascer(meia, lado);
            }
        }
        let mirante = self.mirante();
        for k in 0..self.ladroes.len() {
            self.aprontar(k, dt, mirante);
        }
        self.ladroes.retain(|l| !l.foi);
    }

    fn aprontar(&mut self, k: usize, dt: f32, mirante: bool) {
        let l = &self.ladroes[k];
        let (id, p, meia) = (l.id, l.p, l.meia);
        let luz = self.luz_em(p);
        // Na neve a pegada entrega qualquer um.
        let visto = mirante || self.neve > 0.5 || self.mao_p.distance(p) < 2.6;
        let l = &mut self.ladroes[k];
        l.t += dt;
        let quer: f32 = if visto || l.preso() { 1.0 } else { luz };
        l.visto += (quer - l.visto).clamp(-dt * 1.5, dt * 3.0);
        let no_claro = self.soltos.iter().any(|s| s.xy().distance(p) < CLARAO);
        if meia == Meia::PeFrio && no_claro {
            self.assustar_ladrao(k, dt * 1.1);
        }
        self.perceber(k, mirante);

        let l = &mut self.ladroes[k];
        l.vel = 0.0;
        match l.fazer {
            Trama::Mao => {}
            Trama::Voar => {
                l.v.y -= G * dt;
                l.p = (l.p + l.v.xz() * dt).clamp_length_max(27.0);
                l.alto += l.v.y * dt;
                if l.alto <= 0.0 {
                    (l.alto, l.fazer, l.t) = (0.0, Trama::Tonto, 0.0);
                    l.p = self.grade.perto(l.p);
                    if std::mem::take(&mut l.coragem) > 0.0 {
                        self.cair(k);
                    }
                }
            }
            Trama::Tonto => {
                if l.t > 1.4 {
                    // Quem já foi pego uma vez só foge.
                    let ja_caiu = std::mem::take(&mut l.coragem) <= 0.0;
                    if ja_caiu { self.fugir_ladrao(k) } else { self.cair(k) }
                }
            }
            Trama::Pego | Trama::Estaca => self.castigar(k, dt),
            Trama::Espiar => {
                if self.andar_ladrao(k, dt, 0.6) && self.ladroes[k].t > 16.0 {
                    self.fugir_ladrao(k);
                }
            }
            Trama::Chegar => {
                // No claro eles vão na ponta do pé.
                if self.andar_ladrao(k, dt, if luz > 0.45 { 0.55 } else { 1.0 }) {
                    let l = &mut self.ladroes[k];
                    (l.fazer, l.t) = (Trama::Aprontar, 0.0);
                    if meia == Meia::Chule
                        && let Some(g) = self.gnomos.iter().filter(|g| g.visivel()).min_by(|a, b| a.p.distance_squared(l.p).total_cmp(&b.p.distance_squared(l.p)))
                    {
                        l.giro = graus(g.p - l.p);
                    }
                }
            }
            Trama::Aprontar => {
                let espera = match meia {
                    Meia::Fina => 2.2,
                    Meia::Meiao => 4.5,
                    Meia::PeFrio => 2.0,
                    Meia::Chule => 18.0,
                };
                if self.ladroes[k].t > espera {
                    self.concluir(k);
                }
            }
            Trama::Fugir => {
                let pressa = if self.ladroes[k].coragem <= 0.0 { 1.6 } else { 0.95 };
                if self.andar_ladrao(k, dt, pressa) {
                    let l = &mut self.ladroes[k];
                    l.foi = true;
                    let saque = l.saque;
                    if let Some(i) = l.refem.and_then(|g| self.indice(g)) {
                        self.mudar(i, Fazer::Levado(id), f32::MAX);
                    }
                    if let Some((r, n)) = saque {
                        self.contas.roubado += n;
                        self.eventos.push(Evento::LadraoRoubou { l: id, r, n });
                    }
                }
            }
        }
        if meia == Meia::Chule && matches!(self.ladroes[k].fazer, Trama::Chegar | Trama::Aprontar) {
            self.empestear(p);
        }
    }

    /// Vigia nenhum aguenta chulé: larga o posto.
    fn empestear(&mut self, p: Vec2) {
        for i in 0..self.gnomos.len() {
            if self.gnomos[i].fazer == Fazer::Vigiar && self.gnomos[i].p.distance(p) < 3.6 {
                self.falar(i, Vez::Ladrao, true);
                let longe = self.grade.perto(self.gnomos[i].p + (self.gnomos[i].p - p).normalize_or(Vec2::Y) * 6.0);
                self.ir(i, longe, Motivo::Passeio);
            }
        }
    }

    /// Alguém viu ou ouviu o ladrão? Só então a vila dá o alarme.
    fn perceber(&mut self, k: usize, mirante: bool) {
        let l = &self.ladroes[k];
        if l.percebido || l.fazer == Trama::Espiar {
            return;
        }
        let (id, p) = (l.id, l.p);
        let medroso = self.gnomos.iter().any(|g| g.jeito == Jeito::Medroso && g.fazer == Fazer::Vigiar);
        if mirante || medroso || l.visto > 0.5 || p.length() < 13.0 {
            self.ladroes[k].percebido = true;
            self.eventos.push(Evento::LadraoChegou(id));
            let quem = (0..self.gnomos.len())
                .filter(|i| self.gnomos[*i].visivel() && !matches!(self.gnomos[*i].fazer, Fazer::Cochilar | Fazer::Mao | Fazer::Voar | Fazer::Despedir))
                .min_by(|a, b| self.gnomos[*a].p.distance_squared(p).total_cmp(&self.gnomos[*b].p.distance_squared(p)));
            if let Some(i) = quem {
                self.falar(i, Vez::Ladrao, true);
            }
        }
    }

    fn andar_ladrao(&mut self, k: usize, dt: f32, fator: f32) -> bool {
        // Meia molhada pesa.
        let fator = fator * (1.0 - 0.2 * self.queda().0);
        let l = &mut self.ladroes[k];
        let Some(&q) = l.rota.first() else { return true };
        let vel = l.meia.vel() * fator * if l.saque.is_some() { 0.8 } else { 1.0 };
        let d = q - l.p;
        l.vel = vel;
        if d.length() <= (vel * dt).max(0.02) {
            l.p = q;
            l.rota.remove(0);
            return l.rota.is_empty();
        }
        l.p += d.normalize() * vel * dt;
        l.giro = virar(l.giro, graus(d), 600.0 * dt);
        false
    }

    /// Fez o que veio fazer.
    fn concluir(&mut self, k: usize) {
        let l = &self.ladroes[k];
        let (id, meia, alvo) = (l.id, l.meia, l.alvo);
        match meia {
            Meia::PeFrio => {
                if let Some(a) = alvo.and_then(|a| self.lugar_mut(a)).filter(|a| a.aceso) {
                    a.aceso = false;
                    let a = a.id;
                    self.eventos.push(Evento::LampiaoApagou(a));
                }
                self.ladroes[k].apagou += 1;
                if self.ladroes[k].apagou >= 3 {
                    return self.fugir_ladrao(k);
                }
                (self.ladroes[k].fazer, self.ladroes[k].t) = (Trama::Chegar, 0.0);
                self.mirar(k);
            }
            Meia::Chule => {
                (0..self.gnomos.len()).for_each(|i| self.animar(i, -1.0));
                self.avisar("Ninguém dormiu direito com esse chulé", Tom::Perigo);
                self.fugir_ladrao(k);
            }
            Meia::Fina | Meia::Meiao => {
                // Barril com gnomo dentro: leva sem olhar.
                if let Some(i) = alvo.and_then(|g| self.indice(g)).filter(|i| matches!(self.gnomos[*i].fazer, Fazer::Esconder(_))) {
                    self.ladroes[k].refem = Some(self.gnomos[i].id);
                    self.mudar(i, Fazer::Levado(id), f32::MAX);
                    self.avisar(format!("Levaram o barril com {} dentro!", self.gnomos[i].nome.clone()), Tom::Perigo);
                    return self.fugir_ladrao(k);
                }
                let quer = if meia == Meia::Fina { 3 + self.dia / 4 } else { 6 + self.dia / 2 };
                let sobra = |r: usize| self.estoque[r].saturating_sub(TRANCA).min((self.trama.tinha[r] / 5).saturating_sub(self.trama.levado[r]));
                // Vaga-lume e fé ninguém carrega em saco.
                let r = (0..3).max_by_key(|r| sobra(*r)).unwrap_or(0);
                let n = sobra(r).min(quer);
                if n > 0 {
                    self.estoque[r] -= n;
                    self.trama.levado[r] += n;
                    self.ladroes[k].saque = Some((Recurso::TODOS[r], n));
                    self.eventos.push(Evento::LadraoPegou { l: id, r: Recurso::TODOS[r], n });
                }
                self.fugir_ladrao(k);
            }
        }
    }

    /// Não vem mais ninguém e quem devia dormir dorme: dá para pular a noite.
    pub fn noite_quieta(&self) -> bool {
        self.parte == Parte::Noite
            && self.hora > 14.0
            && self.trama.fila.is_empty()
            && self.ladroes.is_empty()
            && !self.gnomos.iter().any(|g| g.fazer == Fazer::Despedir)
            && !self.mao.iter().any(|p| matches!(p, Preso::Gnomo(_)))
    }
}
