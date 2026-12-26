//! Os insetos que descem da mata de dia: a fila de formigas que quer cogumelo e o besouro que rói construção.
use crate::desejo::INSETOS;
use crate::falas::{self, Vez};
use crate::gente::Fazer;
use crate::mao::{G, PENDURA};
use crate::mapa::LADOS;
use crate::mundo::{Mundo, Parte, Preso};
use crate::obra::{Lugar, Tipo};
use crate::sopa::Efeito;
use crate::tempo::Tempo;
use crate::vida::virar;
use crate::{Evento, Recurso, Tom, graus, rumo};
use forja::ruido::Dado;
use glam::{Vec2, Vec3, Vec3Swizzles};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Praga {
    Formiga,
    Besouro,
}

impl Praga {
    pub const TODAS: [Praga; 2] = [Praga::Formiga, Praga::Besouro];
    pub fn nome(self) -> &'static str {
        ["Formiga", "Besouro-serrote"][self as usize]
    }
    /// Como espantar, para o livro e para a dica.
    pub fn truque(self) -> &'static str {
        match self {
            Praga::Formiga => "Vem em fila atrás de cogumelo. Um peteleco e ela larga tudo.",
            Praga::Besouro => "Rói construção até quebrar. Três petelecos, ou pegue e arremesse.",
        }
    }
    fn vel(self) -> f32 {
        [1.7, 1.25][self as usize]
    }
    fn coragem(self) -> f32 {
        [1.0, 3.0][self as usize]
    }

    /// A praga do dia: qual, a que segundo do serviço e de que lado. Vem de dois em dois ou três em três dias, nunca na
    /// neve, nem na véspera da noite grande.
    pub fn do_dia(semente: u64, dia: u32) -> Option<(Praga, f32, usize)> {
        let mut d = Dado::novo(semente ^ u64::from(dia).wrapping_mul(0xd1b5_4a32_d192_ed03));
        let (qual, lado) = (if d.chance(0.5) { Praga::Formiga } else { Praga::Besouro }, d.indice(LADOS.len()));
        let qual = match dia {
            4 => Praga::Formiga,
            // De longe do riacho ela precisa dar a volta: na estreia vem de onde se vê bem.
            ESTREIA => Praga::Besouro,
            0..=10 => return None,
            _ if !matches!((dia - 11) % 5, 0 | 2) || Tempo::do_dia(semente, dia) == Tempo::Neve => return None,
            _ => qual,
        };
        Some((qual, d.entre(25.0, 70.0), lado))
    }
}

/// Quanto os insetos podem fazer: o jogo todo, só morder sem nunca quebrar, ou nem aparecer.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Bichos {
    #[default]
    Soltos,
    Mansos,
    Longe,
}

/// O que o inseto está aprontando.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Bote {
    Vir,
    /// Enchendo a boca, ou roendo.
    Comer,
    Fugir,
    Mao,
    Voar,
    /// De barriga para cima, esperneando.
    Tonto,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Inseto {
    pub id: u32,
    pub praga: Praga,
    pub p: Vec2,
    pub alto: f32,
    pub giro: f32,
    pub vel: f32,
    pub v: Vec3,
    pub fazer: Bote,
    pub t: f32,
    pub rota: Vec<Vec2>,
    pub coragem: f32,
    /// Construção que o besouro escolheu.
    pub alvo: Option<u32>,
    /// Cogumelos que a formiga carrega.
    pub leva: u32,
    pub lado: usize,
    pub foi: bool,
}

/// Segundos que um besouro leva para quebrar uma construção inteira, e o que já sai na primeira dentada.
pub const ROER: f32 = 24.0;
pub const DENTADA: f32 = 0.2;
/// O dia do primeiro besouro. Ele é mais fraco: para no meio da mordida, como os mansos, e não quebra nada.
const ESTREIA: u32 = 7;
const MEIO: f32 = 0.6;
/// Até onde o espantalho assusta, e quantos sustos ele dá antes de precisar de arrumação.
pub const ESPANTA: f32 = 6.0;
pub const SUSTOS: f32 = 6.0;
/// Cogumelos que a formiga nunca leva: o café de amanhã.
const RESTO: u32 = 6;

impl Tipo {
    /// Madeira, papel e cogumelo o besouro rói; pedra, vidro, lata e bota ele deixa.
    fn roivel(self) -> bool {
        use Tipo::*;
        matches!(self, Lenheiro | Lampiao | CasaCogumelo | Estilingue | Sineta | Banquinho | Cama | Moinho | Cesto | Catapulta | Mirante | Predio | Barril)
    }
}

impl Mundo {
    /// Põe a praga na borda da mata.
    pub fn soltar_praga(&mut self, praga: Praga, lado: usize) {
        let quantos = match praga {
            Praga::Formiga => 4 + (self.dia / 3).min(5),
            Praga::Besouro => 1 + (self.dia / 15).min(2),
        };
        let fora = LADOS[lado].1;
        for k in 0..quantos {
            let id = self.proximo;
            self.proximo += 1;
            let p = fora + fora.normalize_or(Vec2::X) * 0.95 * k as f32;
            self.insetos.push(Inseto {
                id,
                praga,
                p,
                alto: 0.0,
                giro: graus(-p),
                vel: 0.0,
                v: Vec3::ZERO,
                fazer: Bote::Vir,
                t: 0.0,
                rota: vec![],
                coragem: praga.coragem(),
                alvo: None,
                leva: 0,
                lado,
                foi: false,
            });
            self.farejar(self.insetos.len() - 1, k as usize);
        }
        self.contas.pragas += 1;
        self.chamar_desejo(INSETOS);
        self.eventos.push(Evento::Praga { praga, lado });
        // O aviso diz o gesto que espanta: é na hora do susto que se lê.
        let de = LADOS[lado].0;
        self.avisar(
            match praga {
                Praga::Formiga => format!("Fila de formiga pelo {de}! Dê um peteleco em cada uma."),
                Praga::Besouro if quantos == 1 => format!("Um besouro vem pelo {de}! Três petelecos, ou pegue e arremesse."),
                Praga::Besouro => format!("{quantos} besouros vêm pelo {de}! Três petelecos em cada um."),
            },
            Tom::Perigo,
        );
        let quem = (0..self.gnomos.len()).filter(|i| self.gnomos[*i].visivel() && matches!(self.gnomos[*i].fazer, Fazer::Trabalhar | Fazer::Parado | Fazer::Sentar | Fazer::Andar(_)));
        if let Some(i) = quem.min_by(|a, b| self.gnomos[*a].p.distance_squared(fora).total_cmp(&self.gnomos[*b].p.distance_squared(fora))) {
            self.falar(i, Vez::Inseto, true);
        }
    }

    /// Escolhe para onde o inseto vai.
    pub(crate) fn farejar(&mut self, k: usize, da_fila: usize) {
        let (praga, p, id) = (self.insetos[k].praga, self.insetos[k].p, self.insetos[k].id);
        let alvo = match praga {
            Praga::Formiga => self.mapa.enfeites.iter().find(|e| e.nome == "estoque_cogumelo").map(|e| (0, self.grade.perto(e.p + rumo(graus(p - e.p) + 34.0 * (da_fila as f32 - 2.0)) * 1.1))),
            Praga::Besouro => {
                let guardado = |q: Vec2| self.lugares.iter().any(|l| l.tipo == Tipo::Espantalho && l.conta > 0.0 && l.p.distance(q) < ESPANTA);
                let ocupado = |l: &Lugar| self.insetos.iter().any(|o| o.alvo == Some(l.id));
                let v: Vec<&Lugar> = self.lugares.iter().filter(|l| l.pronto() && l.tipo.roivel() && !guardado(l.p) && !ocupado(l)).collect();
                // Escolhe pelo próprio faro, sem gastar o dado da partida.
                let mut d = Dado::novo(self.semente ^ (u64::from(id) * 6311));
                (!v.is_empty()).then(|| d.escolhe(&v)).map(|l| (l.id, self.grade.perto(l.p + (p - l.p).normalize_or(Vec2::Y) * (l.tipo.raio() * 0.85 + 0.35))))
            }
        };
        let Some((lugar, q)) = alvo else { return self.debandar(k) };
        let i = &mut self.insetos[k];
        i.alvo = (praga == Praga::Besouro).then_some(lugar);
        (i.rota, i.fazer, i.t) = (self.grade.rota(p, q), Bote::Vir, 0.0);
    }

    /// Vai embora por onde veio. O besouro abre a asa e vai pelo ar.
    fn debandar(&mut self, k: usize) {
        let i = &self.insetos[k];
        let fim = LADOS[i.lado].1 * 1.04;
        let rota = if i.praga == Praga::Besouro { vec![fim] } else { self.grade.rota(i.p, fim) };
        let i = &mut self.insetos[k];
        (i.fazer, i.t, i.rota, i.alvo) = (Bote::Fugir, 0.0, rota, None);
    }

    pub fn cutucar_inseto(&mut self, id: u32) {
        if let Some(k) = self.insetos.iter().position(|i| i.id == id && !matches!(i.fazer, Bote::Mao | Bote::Voar)) {
            self.eventos.push(Evento::CutucouInseto(id));
            self.assustar_inseto(k, 1.0);
        }
    }

    /// Tira coragem. Sem nenhuma, larga o que leva e foge.
    pub(crate) fn assustar_inseto(&mut self, k: usize, dano: f32) {
        let i = &mut self.insetos[k];
        if i.coragem <= 0.0 {
            return;
        }
        i.coragem -= dano;
        if i.coragem > 0.0 {
            return;
        }
        let (id, p, leva) = (i.id, i.p, std::mem::take(&mut i.leva));
        self.estoque[Recurso::Cogumelo as usize] += leva;
        self.contas.insetos += 1;
        self.eventos.push(Evento::InsetoFugiu { i: id, p, largou: leva });
        if !matches!(self.insetos[k].fazer, Bote::Voar | Bote::Mao) {
            self.debandar(k);
        }
    }

    pub fn pegar_inseto(&mut self, id: u32) -> bool {
        let Some(i) = self.insetos.iter_mut().find(|i| i.id == id && i.praga == Praga::Besouro && i.alto < 0.5 && !matches!(i.fazer, Bote::Mao | Bote::Voar)) else { return false };
        if !self.mao.is_empty() {
            return false;
        }
        (i.fazer, i.t, i.alto, i.vel) = (Bote::Mao, 0.0, PENDURA, 0.0);
        self.mao.push(Preso::Inseto(id));
        true
    }

    pub(crate) fn cuidar_dos_insetos(&mut self, dt: f32) {
        if self.bichos == Bichos::Longe {
            self.praga = None;
            for k in 0..self.insetos.len() {
                if matches!(self.insetos[k].fazer, Bote::Vir | Bote::Comer | Bote::Tonto) {
                    self.assustar_inseto(k, 99.0);
                }
            }
        }
        if self.parte == Parte::Servico
            && let Some((praga, _, lado)) = self.praga.filter(|q| q.1 <= self.hora)
        {
            self.praga = None;
            if self.sob(Efeito::Fedida) {
                self.avisar("Os insetos chegaram, sentiram o cheiro da sopa e voltaram.", Tom::Bom);
            } else {
                self.soltar_praga(praga, lado);
            }
        }
        for k in 0..self.insetos.len() {
            self.zanzar(k, dt);
        }
        self.insetos.retain(|i| !i.foi);
        // Sem ninguém roendo, a mordida vira serviço de agulha. Ela não some sozinha.
        for k in 0..self.lugares.len() {
            let l = &self.lugares[k];
            if l.mordido() && l.conserto.is_none() && !self.insetos.iter().any(|i| i.fazer == Bote::Comer && i.alvo == Some(l.id)) {
                self.lugares[k].conserto = Some(0.0);
            }
        }
    }

    fn zanzar(&mut self, k: usize, dt: f32) {
        self.insetos[k].t += dt;
        self.insetos[k].vel = 0.0;
        let (id, praga, p, fazer, t) = (self.insetos[k].id, self.insetos[k].praga, self.insetos[k].p, self.insetos[k].fazer, self.insetos[k].t);
        if matches!(fazer, Bote::Vir | Bote::Comer)
            && let Some(l) = self.lugares.iter_mut().find(|l| l.tipo == Tipo::Espantalho && l.pronto() && l.conta > 0.0 && l.p.distance(p) < ESPANTA)
        {
            l.conta -= 1.0;
            let l = l.id;
            self.eventos.push(Evento::Espantou(l));
            return self.assustar_inseto(k, 99.0);
        }
        match fazer {
            Bote::Mao => {}
            Bote::Voar => {
                let i = &mut self.insetos[k];
                i.v.y -= G * dt;
                i.p += i.v.xz() * dt;
                i.alto += i.v.y * dt;
                if i.alto <= 0.0 {
                    let forte = i.v.xz().length() > 5.0;
                    (i.alto, i.fazer, i.t, i.foi) = (0.0, Bote::Tonto, 0.0, i.p.length() > 25.0);
                    if !i.foi {
                        i.p = self.grade.perto(i.p);
                    }
                    if forte {
                        self.assustar_inseto(k, 99.0);
                        (self.insetos[k].fazer, self.insetos[k].t) = (Bote::Tonto, 0.0);
                    }
                }
            }
            Bote::Tonto if t > 1.6 => {
                if self.insetos[k].coragem > 0.0 { self.farejar(k, 0) } else { self.debandar(k) }
            }
            Bote::Tonto => {}
            Bote::Vir => {
                if self.andar_inseto(k, dt, 1.0) {
                    let i = &mut self.insetos[k];
                    (i.fazer, i.t) = (Bote::Comer, 0.0);
                    if let Some(q) = i.alvo.and_then(|a| self.lugar(a)).map(|l| l.p) {
                        self.insetos[k].giro = graus(q - p);
                    }
                }
            }
            Bote::Comer if praga == Praga::Formiga => {
                if t > 1.6 {
                    let sobra = self.estoque[1].saturating_sub(RESTO).min(2);
                    self.estoque[1] -= sobra;
                    self.insetos[k].leva = sobra;
                    if sobra > 0 {
                        self.eventos.push(Evento::InsetoPegou { i: id, n: sobra });
                    }
                    self.debandar(k);
                }
            }
            Bote::Comer => self.roer(k, dt),
            Bote::Fugir => {
                let voa = praga == Praga::Besouro;
                if voa {
                    self.insetos[k].alto = (self.insetos[k].alto + dt * 2.2).min(3.2);
                }
                let pressa = if voa { 3.2 } else if self.insetos[k].coragem <= 0.0 { 2.0 } else { 1.0 };
                if self.andar_inseto(k, dt, pressa) {
                    self.insetos[k].foi = true;
                    let n = self.insetos[k].leva;
                    if n > 0 {
                        self.contas.roubado += n;
                        self.eventos.push(Evento::InsetoLevou { i: id, n });
                    }
                }
            }
        }
    }

    fn andar_inseto(&mut self, k: usize, dt: f32, pressa: f32) -> bool {
        let i = &mut self.insetos[k];
        let Some(&q) = i.rota.first() else { return true };
        let vel = i.praga.vel() * pressa;
        let d = q - i.p;
        i.vel = vel;
        if d.length() <= (vel * dt).max(0.02) {
            i.p = q;
            i.rota.remove(0);
            return i.rota.is_empty();
        }
        i.p += d.normalize() * vel * dt;
        i.giro = virar(i.giro, graus(d), 480.0 * dt);
        false
    }

    /// O besouro rói. Quando a construção cede, ele vai embora satisfeito.
    fn roer(&mut self, k: usize, dt: f32) {
        let manso = self.bichos == Bichos::Mansos || self.dia == ESTREIA;
        let Some(l) = self.insetos[k].alvo.and_then(|a| self.lugar_mut(a)).filter(|l| l.pronto()) else { return self.debandar(k) };
        let antes = l.dano;
        l.dano = (antes.max(DENTADA) + dt * (1.0 - DENTADA) / ROER).min(1.0);
        l.conserto = None;
        let (id, tipo, dano) = (l.id, l.tipo, l.dano);
        if (antes * 24.0).floor() != (dano * 24.0).floor() {
            self.eventos.push(Evento::Roeu(id));
        }
        if manso && dano >= MEIO {
            self.debandar(k);
        } else if dano >= 1.0 {
            self.quebrar(id, tipo);
            self.debandar(k);
        }
    }

    fn quebrar(&mut self, id: u32, tipo: Tipo) {
        if let Some(l) = self.lugar_mut(id) {
            (l.dano, l.aceso, l.reforma, l.conserto, l.remendo) = (1.0, false, None, None, false);
        }
        self.contas.quebrados += 1;
        let (a, o) = if tipo.dela() { ("A", "a") } else { ("O", "o") };
        let nome = tipo.nome().to_lowercase();
        self.eventos.push(Evento::Quebrou(id));
        self.avisar(format!("{a} {nome} quebrou! Clique nel{} e conserte.", if o == "a" { "a" } else { "e" }), Tom::Perigo);
        self.contar(self.contas.quebrados as usize, [format!("Um besouro roeu {o} {nome} até cair."), format!("{a} {nome} foi parar na barriga de um besouro."), format!("Sobrou serragem no lugar d{o} {nome}.")]);
        // Quem trabalhava, vigiava ou cochilava ali leva um susto.
        for i in 0..self.gnomos.len() {
            let g = &self.gnomos[i];
            let aqui = g.cama == Some(id) || g.fazer == Fazer::Esconder(id) || (g.posto.is_some_and(|p| p.lugar == id) && matches!(g.fazer, Fazer::Trabalhar | Fazer::Vigiar | Fazer::Bocejar | Fazer::Fingir | Fazer::Admirar | Fazer::Empacar));
            if aqui {
                self.sair_do_canto(i);
                self.mudar(i, Fazer::Assustar, 1.4);
            }
        }
        self.refazer_bonus();
    }

    /// Material para consertar o lugar: um terço do que ele custa.
    pub fn custo_do_conserto(&self, l: &Lugar) -> [u32; 5] {
        l.tipo.ficha().map_or([5, 0, 3, 0, 0], |f| f.custo.map(|c| c.div_ceil(3)))
    }

    /// Manda consertar o que quebrou. Sem material eles remendam com barbante, e demora o dobro.
    pub fn consertar(&mut self, id: u32) -> bool {
        let Some(l) = self.lugar(id).filter(|l| l.quebrado() && l.conserto.is_none()) else { return false };
        let pagou = { let c = self.custo_do_conserto(l); self.gastar(c) };
        if let Some(l) = self.lugar_mut(id) {
            (l.conserto, l.improviso) = (Some(0.0), !pagou);
        }
        if !pagou {
            self.avisar("Sem material: vão remendar com barbante. Demora o dobro.", Tom::Calmo);
        }
        self.eventos.push(Evento::ObraNova(id));
        true
    }

    /// Diz o que falta para um conserto de verdade. Vazio quando dá.
    pub fn falta_do_conserto(&self, l: &Lugar) -> String {
        falas::falta(&self.custo_do_conserto(l), &self.estoque)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::Moldes;
    use crate::robo::Robo;
    use crate::terreno::Coisa;
    use glam::vec2;

    const DT: f32 = 1.0 / 30.0;

    fn vila() -> Mundo {
        let mut m = Mundo::novo(5, Moldes::de_teste());
        (m.dia, m.parte, m.hora, m.estoque) = (4, Parte::Servico, 0.0, [40, 40, 40, 0, 0]);
        m.olhar_o_ceu();
        m.praga = None;
        m
    }
    fn ate(m: &mut Mundo, limite: f32, mut fim: impl FnMut(&Mundo) -> bool) {
        let ate = m.t + limite;
        while !fim(m) {
            m.passar(DT);
            assert!(m.t < ate, "não aconteceu em {limite} s: {:?}", m.insetos.iter().map(|i| (i.praga, i.fazer, i.p)).collect::<Vec<_>>());
        }
    }

    #[test]
    fn praga_vem_de_vez_em_quando_e_nunca_na_neve() {
        for semente in 0..6 {
            assert_eq!([1, 2, 3, 8, 9, 10].map(|d| Praga::do_dia(semente, d).is_some()), [false; 6]);
            assert_eq!((Praga::do_dia(semente, 4).map(|q| q.0), Praga::do_dia(semente, 7).map(|q| q.0)), (Some(Praga::Formiga), Some(Praga::Besouro)));
            let dias: Vec<u32> = (11..71).filter(|d| Praga::do_dia(semente, *d).is_some()).collect();
            assert!((10..=24).contains(&dias.len()) && dias.windows(2).all(|w| w[1] - w[0] >= 2), "{dias:?}");
            assert!(dias.iter().all(|d| Tempo::do_dia(semente, *d) != Tempo::Neve));
        }
    }

    #[test]
    fn formiga_leva_cogumelo_se_ninguem_mexe_e_devolve_com_um_peteleco() {
        for mexe in [false, true] {
            let mut m = vila();
            m.gnomos.iter_mut().for_each(|g| (g.fazer, g.ate) = (Fazer::Fora, f32::MAX));
            m.soltar_praga(Praga::Formiga, 0);
            let quantas = m.insetos.len() as u32;
            assert!(quantas >= 5);
            ate(&mut m, 60.0, |m| m.insetos.iter().all(|i| i.fazer == Bote::Fugir));
            assert_eq!(m.estoque[1], 40 - 2 * quantas);
            if mexe {
                m.insetos.iter().map(|i| i.id).collect::<Vec<_>>().into_iter().for_each(|id| m.cutucar_inseto(id));
            }
            ate(&mut m, 60.0, |m| m.insetos.is_empty());
            assert_eq!((m.estoque[1], m.contas.insetos), if mexe { (40, quantas) } else { (40 - 2 * quantas, 0) });
        }
        // E o café de amanhã elas não levam.
        let mut m = vila();
        m.gnomos.iter_mut().for_each(|g| (g.fazer, g.ate) = (Fazer::Fora, f32::MAX));
        m.estoque[1] = 9;
        m.soltar_praga(Praga::Formiga, 2);
        ate(&mut m, 90.0, |m| m.insetos.is_empty());
        assert_eq!(m.estoque[1], RESTO);
    }

    /// O besouro quebra, o lugar para, a vila conserta e ele volta a funcionar.
    #[test]
    fn besouro_quebra_e_a_vila_conserta() {
        for pobre in [false, true] {
            let mut m = vila();
            let id = m.proximo;
            m.proximo += 1;
            m.lugares.retain(|l| !l.tipo.roivel() || l.tipo == Tipo::Barril);
            m.lugares.iter_mut().filter(|l| l.tipo == Tipo::Barril).for_each(|l| l.tipo = Tipo::Moita);
            m.lugares.push(Lugar::novo(id, Tipo::Estilingue, vec2(-3.0, 9.0), 0.0));
            m.refazer_grade();
            m.soltar_praga(Praga::Besouro, 2);
            ate(&mut m, 70.0, |m| m.lugar(id).is_some_and(|l| l.quebrado()));
            assert!(m.lugar(id).is_some_and(|l| !l.pronto()) && m.prontos(Tipo::Estilingue) == 0);
            (0..90).for_each(|_| m.passar(DT));
            assert!(m.lugar(id).is_some_and(|l| l.quebrado()), "consertou sozinho");
            if pobre {
                m.estoque = [0; 5];
            }
            let antes = m.estoque;
            assert!(m.consertar(id) && !m.consertar(id));
            assert_eq!(m.estoque[0] < antes[0], !pobre);
            ate(&mut m, 60.0, |m| m.lugar(id).is_some_and(|l| l.pronto()));
            assert_eq!((m.contas.consertos, m.lugar(id).map(|l| l.dano)), (1, Some(0.0)));
        }
    }

    #[test]
    fn besouro_cai_com_tres_petelecos_ou_um_arremesso() {
        for joga in [false, true] {
            let mut m = vila();
            m.soltar_praga(Praga::Besouro, 1);
            let id = m.insetos[0].id;
            ate(&mut m, 60.0, |m| m.insetos[0].fazer == Bote::Comer);
            let p = m.insetos[0].p;
            if joga {
                m.mover(p, 1.0);
                assert!(m.pegar_inseto(id));
                // Com uma obra no caminho a mão vem para perto da câmera, e ele sobe junto, debaixo do dedo.
                m.mao_fora = glam::Vec3::Y * 2.0;
                m.mover(p, DT);
                assert_eq!(m.insetos[0].alto, PENDURA + 2.0);
                m.mao_fora = glam::Vec3::ZERO;
                (1..=8).for_each(|k| m.mover(p + p.normalize() * 0.35 * k as f32, 0.02));
                m.soltar();
            } else {
                m.cutucar_inseto(id);
                m.cutucar_inseto(id);
                assert_eq!(m.insetos[0].fazer, Bote::Comer, "fugiu cedo demais");
                m.cutucar_inseto(id);
            }
            ate(&mut m, 40.0, |m| m.insetos.is_empty());
            assert_eq!((m.contas.insetos, m.contas.quebrados), (1, 0));
            // O que ele mordeu alguém remenda.
            ate(&mut m, 60.0, |m| m.lugares.iter().all(|l| l.dano == 0.0));
        }
    }

    /// Uma vila de um lugar só para roer: o lenheiro.
    fn so_o_lenheiro(m: &mut Mundo) -> u32 {
        m.lugares.iter_mut().filter(|l| l.tipo == Tipo::Barril).for_each(|l| l.tipo = Tipo::Moita);
        m.lugares.iter().find(|l| l.tipo == Tipo::Lenheiro).map_or(0, |l| l.id)
    }

    /// Mordida não some sozinha: fica à vista e atrapalha até alguém à toa passar com a agulha, de graça e sem clique.
    #[test]
    fn mordida_espera_quem_esta_a_toa_remendar() {
        let mut m = vila();
        let id = so_o_lenheiro(&mut m);
        m.gnomos.iter_mut().for_each(|g| (g.fazer, g.ate) = (Fazer::Fora, f32::MAX));
        m.soltar_praga(Praga::Besouro, 1);
        ate(&mut m, 60.0, |m| m.lugar(id).is_some_and(|l| l.dano > 0.0));
        assert!(m.lugar(id).is_some_and(|l| (0.2..0.22).contains(&l.dano)), "a primeira dentada é grande");
        m.cutucar_inseto(m.insetos[0].id);
        m.assustar_inseto(0, 9.0);
        let dano = m.lugar(id).map(|l| l.dano);
        (0..2400).for_each(|_| m.passar(DT));
        let l = m.lugar(id).expect("o lenheiro");
        assert!(Some(l.dano) == dano && l.conserto == Some(0.0) && l.pronto() && !l.remendo, "sarou sozinho");
        assert!((l.firmeza() - 0.85).abs() < 1e-6);
        let tem = m.estoque;
        m.mudar(0, Fazer::Parado, 1.0);
        m.gnomos[0].p = vec2(0.0, 5.0);
        (m.parte, m.hora) = (Parte::Servico, 0.0);
        ate(&mut m, 40.0, |m| m.lugar(id).is_some_and(|l| l.remendo));
        let l = m.lugar(id).expect("o lenheiro");
        assert_eq!((l.dano, l.conserto, l.firmeza(), m.contas.remendos, m.contas.consertos), (0.0, None, 1.0, 1, 0));
        assert!((0..3).all(|k| m.estoque[k] >= tem[k]), "remendo gastou material");
        assert!(m.eventos.iter().any(|e| matches!(e, Evento::Aviso { texto, .. } if texto.contains("remendou o lenheiro"))));
        // O pano some com o sol seguinte.
        (m.parte, m.hora) = (Parte::Noite, 74.99);
        m.passar(0.05);
        assert!(m.lugares.iter().all(|l| !l.remendo));
    }

    /// Mudar de lugar o que eles querem dá tempo, e só: eles vão atrás, e nada se rói nem se leva de longe.
    #[test]
    fn inseto_vai_atras_do_que_mudou_de_lugar() {
        let outro = |m: &Mundo, id: u32, longe: f32| {
            let de = m.lugar(id).map_or(Vec2::ZERO, |l| l.p);
            (0..900).map(|k| rumo(k as f32 * 137.5) * (6.0 + 13.0 * k as f32 / 900.0)).find(|p| p.distance(de) > longe && m.cabe_coisa(Coisa::Lugar(id), *p).is_ok()).expect("um canto livre")
        };
        let mut m = vila();
        let id = so_o_lenheiro(&mut m);
        m.gnomos.iter_mut().for_each(|g| (g.fazer, g.ate) = (Fazer::Fora, f32::MAX));
        m.soltar_praga(Praga::Besouro, 1);
        for volta in [false, true] {
            ate(&mut m, 90.0, |m| m.insetos[0].fazer == Bote::Comer && m.lugar(id).is_some_and(Lugar::mordido));
            let dano = m.lugar(id).map(|l| l.dano);
            if volta {
                m.desfazer().expect("volta");
            } else {
                let p = outro(&m, id, 14.0);
                m.mudar_de_lugar(Coisa::Lugar(id), p, 0.0).expect("cabe");
            }
            assert_eq!((m.insetos[0].fazer, m.insetos[0].alvo), (Bote::Vir, Some(id)));
            (0..60).for_each(|_| m.passar(DT));
            assert_eq!(m.lugar(id).map(|l| l.dano), dano, "roeu de longe");
            ate(&mut m, 60.0, |m| m.insetos[0].fazer == Bote::Comer);
            assert!(m.lugar(id).is_some_and(|l| l.p.distance(m.insetos[0].p) < l.tipo.raio() + 1.0));
        }
        // As formigas também acham o monte de cogumelo que foi embora com o galpão.
        let mut m = vila();
        m.gnomos.iter_mut().for_each(|g| (g.fazer, g.ate) = (Fazer::Fora, f32::MAX));
        m.soltar_praga(Praga::Formiga, 0);
        (0..60).for_each(|_| m.passar(DT));
        let galpao = m.lugares[2].id;
        let p = outro(&m, galpao, 8.0);
        m.mudar_de_lugar(Coisa::Lugar(galpao), p, 0.0).expect("cabe");
        let monte = m.mapa.enfeites.iter().find(|e| e.nome == "estoque_cogumelo").map_or(Vec2::ZERO, |e| e.p);
        for k in 0..m.insetos.len() {
            ate(&mut m, 90.0, |m| m.insetos[k].fazer != Bote::Vir);
            assert!(m.insetos[k].p.distance(monte) < 2.5, "a formiga {k} comeu longe do monte");
        }
    }

    /// A melhoria cai junto com a construção. Z e Shift Z não devolvem o que ela custou, nem uma vez nem vinte.
    #[test]
    fn melhoria_que_o_besouro_derrubou_nao_vira_material() {
        let mut m = vila();
        m.estoque = [90; 5];
        let id = so_o_lenheiro(&mut m);
        m.melhorar(id).expect("paga");
        let tem = m.estoque;
        m.quebrar(id, Tipo::Lenheiro);
        for _ in 0..3 {
            assert!(m.desfazer().is_err() && m.refazer().is_err());
        }
        assert_eq!(m.estoque, tem);
        // E a que se desfez a tempo não recomeça numa construção no chão.
        m.lugares.iter_mut().filter(|l| l.id == id).for_each(|l| l.dano = 0.0);
        m.melhorar(id).expect("paga");
        m.desfazer().expect("devolve");
        m.quebrar(id, Tipo::Lenheiro);
        assert!(m.refazer().is_err() && m.estoque == tem && m.lugar(id).is_some_and(|l| l.reforma.is_none()));
    }

    /// O aviso diz o gesto que espanta, e o besouro da estreia, no dia 7, só morde. Deixado em paz, o seguinte quebra.
    #[test]
    fn o_primeiro_besouro_ensina_sem_quebrar() {
        for (dia, quebra) in [(7, 0), (12, 1)] {
            let mut m = vila();
            so_o_lenheiro(&mut m);
            m.dia = dia;
            m.soltar_praga(Praga::Besouro, 1);
            assert_eq!(m.desejo, INSETOS);
            assert!(m.eventos.iter().any(|e| matches!(e, Evento::Aviso { texto, .. } if texto.contains("Três petelecos, ou pegue e arremesse"))));
            m.gnomos.iter_mut().for_each(|g| (g.fazer, g.ate) = (Fazer::Fora, f32::MAX));
            ate(&mut m, 90.0, |m| m.insetos.is_empty());
            assert_eq!((m.contas.quebrados, m.lugares.iter().any(Lugar::mordido)), (quebra, quebra == 0), "dia {dia}");
        }
    }

    /// Três jeitos de jogar com inseto, que valem na hora em qualquer vila.
    #[test]
    fn quem_joga_escolhe_o_que_o_inseto_pode() {
        let depois = |bichos: Bichos| {
            let mut m = vila();
            so_o_lenheiro(&mut m);
            (m.bichos, m.praga) = (bichos, Some((Praga::Besouro, 0.0, 1)));
            m.gnomos.iter_mut().for_each(|g| (g.fazer, g.ate) = (Fazer::Fora, f32::MAX));
            m.passar(DT);
            let vieram = m.contas.pragas;
            ate(&mut m, 120.0, |m| m.insetos.is_empty() && m.praga.is_none());
            (vieram, m.contas.quebrados, m.lugares.iter().any(Lugar::mordido))
        };
        assert_eq!([Bichos::Soltos, Bichos::Mansos, Bichos::Longe].map(depois), [(1, 1, false), (1, 0, true), (0, 0, false)]);
        // Desligou com a fila já na vila: elas largam tudo e vão embora.
        let mut m = vila();
        m.soltar_praga(Praga::Formiga, 0);
        ate(&mut m, 60.0, |m| m.insetos.iter().any(|i| i.leva > 0));
        m.bichos = Bichos::Longe;
        ate(&mut m, 60.0, |m| m.insetos.is_empty());
        assert!(m.contas.roubado <= 2, "a fila levou {}", m.contas.roubado);
    }

    #[test]
    fn espantalho_segura_a_fila_ate_gastar_os_sustos() {
        let mut m = vila();
        let galpao = m.lugares[2].p;
        let id = m.proximo;
        m.proximo += 1;
        let mut l = Lugar::novo(id, Tipo::Espantalho, m.grade.perto(galpao + vec2(4.0, 4.0)), 0.0);
        l.conta = SUSTOS;
        m.lugares.push(l);
        m.refazer_grade();
        m.soltar_praga(Praga::Formiga, 0);
        let n = m.insetos.len() as f32;
        ate(&mut m, 90.0, |m| m.insetos.is_empty());
        assert_eq!((m.estoque[1] >= 40 - 2 * m.gnomos.len() as u32, m.lugar(id).map(|l| l.conta)), (true, Some(SUSTOS - n)));
        m.tocar(id);
        assert_eq!(m.lugar(id).map(|l| l.conta), Some(SUSTOS), "o toque arruma o espantalho");
    }

    #[test]
    fn os_insetos_voltam_do_arquivo() {
        let mut m = vila();
        m.soltar_praga(Praga::Formiga, 3);
        m.soltar_praga(Praga::Besouro, 1);
        let mut r = Robo::novo(1.4, true);
        for _ in 0..20 {
            (0..40).for_each(|_| {
                m.passar(DT);
                r.passo(&mut m, DT);
            });
            m.eventos.clear();
            let mut n = Mundo::abrir(&m.salvar(), Moldes::de_teste()).expect("abre");
            let mut o = m.clone();
            (0..60).for_each(|_| {
                n.passar(DT);
                o.passar(DT);
            });
            assert_eq!(n.salvar(), o.salvar());
        }
    }
}
