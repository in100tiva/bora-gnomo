//! O castigo de quem é pego roubando: a vila finca uma estaca, amarra o ladrão, bate nele e joga gasolina.
use crate::falas::Vez;
use crate::gente::{Fase, Fazer, Gnomo, Motivo};
use crate::ladrao::{Ladrao, Trama};
use crate::mundo::Mundo;
use crate::vida::virar;
use crate::{Evento, Tom, graus, rumo};
use glam::Vec2;

/// Uma parte do castigo.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ato {
    Amarrar,
    Bater,
    Gasolina,
    /// Riem dele, que já está pingando.
    Rir,
}
/// Quantos segundos dura cada parte, na ordem, a partir de quando a estaca entra no chão.
const ATOS: [(Ato, f32); 4] = [(Ato::Amarrar, 1.6), (Ato::Bater, 6.8), (Ato::Gasolina, 3.6), (Ato::Rir, 2.2)];

/// Cantos em volta da estaca, em graus a partir da frente do ladrão. Na frente não fica ninguém: é a cara dele que se quer ver.
const RODA: [f32; 4] = [-65.0, 65.0, -118.0, 118.0];
/// Do meio do ladrão ao meio de quem bate.
const LONGE: f32 = 0.95;
/// Para onde o ladrão olha, se couber: o jogo abre com a câmera desse lado.
const VISTA: f32 = 14.0;
/// Segundos no chão à espera de alguém. Se a vila inteira está fora, ele foge.
const ESPERA: f32 = 40.0;

const ESTREIA: &str = "Pegaram uma meia no pulo. Teve estaca, surra e banho de gasolina.";

impl Ladrao {
    /// Caiu na mão da vila: ainda no chão ou já na estaca.
    pub fn preso(&self) -> bool {
        matches!(self.fazer, Trama::Pego | Trama::Estaca)
    }
    /// Em que parte do castigo ele está, e há quantos segundos. `None` = fora da estaca, ou acabou.
    pub fn ato(&self) -> Option<(Ato, f32)> {
        let mut t = self.t;
        ATOS.into_iter().filter(|_| self.fazer == Trama::Estaca).find_map(|(ato, dura)| {
            let agora = (t < dura).then_some((ato, t));
            t -= dura;
            agora
        })
    }
}

impl Gnomo {
    /// Bate num ladrão, ou corre para bater.
    pub(crate) fn castiga(&self) -> bool {
        matches!(self.fazer, Fazer::Castigar(_) | Fazer::Andar(Motivo::Castigo(_)))
    }
}

fn canto(estaca: (Vec2, f32), graus: f32) -> Vec2 {
    estaca.0 + rumo(estaca.1 + graus) * LONGE
}
fn mais_perto(p: Vec2) -> impl Fn(&Vec2, &Vec2) -> std::cmp::Ordering {
    move |a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p))
}

impl Mundo {
    /// Quem já está em volta do ladrão `id`.
    pub fn em_volta(&self, id: u32) -> impl Iterator<Item = &Gnomo> {
        self.gnomos.iter().filter(move |g| g.fazer == Fazer::Castigar(id))
    }
    /// Quem joga a gasolina: o do primeiro canto, ou quem estiver mais perto dele. Quem chega depois de ela começar não toma o galão.
    pub fn do_galao(&self, l: &Ladrao) -> Option<u32> {
        let (perto, jorra) = (mais_perto(canto(l.estaca?, RODA[0])), l.t - ATOS[0].1 - ATOS[1].1);
        self.em_volta(l.id).min_by(|a, b| (a.t < jorra).cmp(&(b.t < jorra)).then(perto(&a.p, &b.p))).map(|g| g.id)
    }
    /// Quantos já estão em volta do ladrão `id` ou vêm para lá.
    fn da_roda(&self, id: u32) -> usize {
        self.gnomos.iter().filter(|g| matches!(g.fazer, Fazer::Castigar(l) | Fazer::Andar(Motivo::Castigo(l)) if l == id)).count()
    }

    /// Pego no pulo: fica no chão vendo estrela enquanto a turma vem correndo.
    pub(crate) fn prender(&mut self, k: usize) {
        let estaca = self.onde_fincar(self.ladroes[k].p);
        let l = &mut self.ladroes[k];
        // Quem já estava caído do arremesso continua como está.
        let t = if l.fazer == Trama::Tonto { l.t } else { 0.0 };
        (l.fazer, l.t, l.alto, l.percebido, l.estaca) = (Trama::Pego, t, 0.0, true, Some(estaca));
        l.rota.clear();
        self.chamar(k);
    }

    /// Chão perto de `p` onde cabe a estaca com gente em volta, e para onde o ladrão fica virado.
    fn onde_fincar(&self, p: Vec2) -> (Vec2, f32) {
        let p = self.grade.perto(p);
        let outras: Vec<Vec2> = self.ladroes.iter().filter(|l| l.preso()).filter_map(|l| Some(l.estaca?.0)).collect();
        let mut melhor = (f32::MIN, (p, VISTA));
        // Em espiral, de onde ele caiu para fora. Quase sempre serve ali mesmo.
        for k in 0..110 {
            let q = p + rumo(k as f32 * 137.5) * 0.45 * (k as f32).sqrt();
            if !self.grade.aberto(q) || outras.iter().any(|o| o.distance(q) < 2.4) {
                continue;
            }
            for vira in [0.0f32, 30.0, -30.0, 60.0, -60.0, 90.0, -90.0, 120.0, -120.0, 150.0, -150.0, 180.0] {
                let estaca = (q, VISTA + vira);
                let cabem = RODA.iter().filter(|g| self.grade.aberto(canto(estaca, **g))).count();
                let nota = 2.0 * cabem as f32 - 0.5 * q.distance(p) - vira.abs() / 180.0;
                if nota > melhor.0 {
                    melhor = (nota, estaca);
                }
            }
        }
        melhor.1
    }

    /// Manda vir quem está livre, os mais perto primeiro, até encher a roda. Quem está na hora do posto só vem se não houver
    /// outro: com a turma ocupada em outra estaca, o ladrão espera por ela.
    fn chamar(&mut self, k: usize) {
        let (id, Some(estaca)) = (self.ladroes[k].id, self.ladroes[k].estaca) else { return };
        let livre = |g: &Gnomo| {
            g.fase() != Fase::Crianca
                && g.carga.is_none()
                && g.cesta.is_empty()
                && self.partida != Some(g.id)
                && !matches!(
                    g.fazer,
                    Fazer::Mao | Fazer::Voar | Fazer::Tombo | Fazer::Fora | Fazer::Levado(_) | Fazer::Esconder(_) | Fazer::Empacar | Fazer::Birra | Fazer::Despedir | Fazer::Castigar(_)
                        | Fazer::Buscar(_) | Fazer::Mexer
                        | Fazer::Andar(Motivo::Castigo(_) | Motivo::Fuga | Motivo::Chegada | Motivo::Despedida | Motivo::Mata(_) | Motivo::Panela)
                )
        };
        let mut quem: Vec<(bool, f32, usize)> = (0..self.gnomos.len()).filter(|i| livre(&self.gnomos[*i])).map(|i| (self.hora_do_posto(i), self.gnomos[i].p.distance(estaca.0), i)).collect();
        quem.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let mut roda = self.da_roda(id);
        for (no_posto, _, i) in quem {
            if roda == RODA.len() || (no_posto && self.gnomos.iter().any(Gnomo::castiga)) {
                return;
            }
            // O canto mais perto de onde ele vem: assim ninguém atravessa a estaca.
            let vago = RODA.into_iter().map(|g| canto(estaca, g)).filter(|c| self.grade.aberto(*c) && self.vazio(i, *c)).min_by(mais_perto(self.gnomos[i].p));
            if let Some(c) = vago {
                self.deixar_a_prosa(i);
                self.ir(i, c, Motivo::Castigo(id));
                roda += 1;
            }
        }
    }

    /// Chegou ao seu canto da roda.
    pub(crate) fn entrar_na_roda(&mut self, i: usize, id: u32) {
        let Some((p, _)) = self.ladroes.iter().find(|l| l.id == id && l.preso()).and_then(|l| l.estaca) else { return self.decidir(i) };
        self.gnomos[i].giro = graus(p - self.gnomos[i].p);
        self.mudar(i, Fazer::Castigar(id), f32::MAX);
        if self.em_volta(id).count() == 1 {
            self.falar(i, Vez::Castigo, true);
        }
    }

    /// Um instante do castigo. O `t` do ladrão já andou.
    pub(crate) fn castigar(&mut self, k: usize, dt: f32) {
        let l = &self.ladroes[k];
        let (id, t, ato) = (l.id, l.t, l.ato());
        let Some((p, giro)) = l.estaca else { return self.fugir_ladrao(k) };
        // Quem se desocupa vai ajudar, até a hora da gasolina. Com vários pegos de uma vez, cada um espera a sua turma.
        if self.da_roda(id) == 0 || (t % 2.0 < dt && !matches!(ato, Some((Ato::Gasolina | Ato::Rir, _)))) {
            self.chamar(k);
        }
        let turma: Vec<usize> = (0..self.gnomos.len()).filter(|i| self.gnomos[*i].fazer == Fazer::Castigar(id)).collect();
        let vem = self.da_roda(id) - turma.len();

        if self.ladroes[k].fazer == Trama::Pego {
            let espera = turma.iter().map(|i| self.gnomos[*i].t).fold(0.0, f32::max);
            if turma.len() > 1 || (turma.len() == 1 && (vem == 0 || espera > 4.0)) {
                let l = &mut self.ladroes[k];
                (l.fazer, l.t, l.p) = (Trama::Estaca, 0.0, p);
                self.eventos.push(Evento::Estaca { l: id, p });
                if !self.cronica.iter().any(|c| c.1 == ESTREIA) {
                    self.anotar(ESTREIA.into());
                    self.avisar("Pegaram um ladrão! Clique nele e bata também.", Tom::Bom);
                }
            } else if t > ESPERA && !self.gnomos.iter().any(Gnomo::castiga) {
                self.ladroes[k].estaca = None;
                self.fugir_ladrao(k);
            }
            return;
        }

        let l = &mut self.ladroes[k];
        l.giro = virar(l.giro, giro, 720.0 * dt);
        match ato {
            // A mão levou todo mundo: ele se solta. Se ainda vem alguém, espera.
            Some(_) if turma.is_empty() && vem == 0 => self.fugir_ladrao(k),
            Some(_) if turma.is_empty() => l.t -= dt,
            Some((Ato::Bater, s)) if s % 2.3 < dt => self.falar(turma[(s / 2.3) as usize % turma.len()], Vez::Castigo, false),
            Some((Ato::Gasolina, s)) => {
                // O primeiro jorro chega nele com um segundo.
                if s > 1.0 {
                    l.molhado = (l.molhado + dt / 1.6).min(1.0);
                }
                if s < dt
                    && let Some(i) = self.do_galao(&self.ladroes[k]).and_then(|g| self.indice(g))
                {
                    self.falar(i, Vez::Gasolina, true);
                }
            }
            Some((Ato::Rir, s)) if s < dt => self.falar(turma[turma.len() - 1], Vez::Solto, true),
            Some(_) => {}
            None => {
                turma.into_iter().for_each(|i| self.mudar(i, Fazer::Comemorar, 1.6));
                self.eventos.push(Evento::LadraoSolto(id));
                self.fugir_ladrao(k);
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::robo::Robo;
    use crate::{Lugar, Meia, Moldes, Parte, Posto, Recurso, Tipo};

    const DT: f32 = 1.0 / 30.0;

    /// Uma vila de alguns dias, já deitada, com estas meias perto do centro. O gnomo mais perto da primeira é criança, e o
    /// segundo está de partida.
    fn noite(meias: &[Meia]) -> Mundo {
        let (mut m, mut r) = (Mundo::novo(7, Moldes::de_teste()), Robo::novo(1.4, false));
        while m.dia < 4 || m.parte != Parte::Noite || m.hora < 22.0 {
            if m.dia == 4 && m.parte != Parte::Noite {
                m.trama.fila.clear();
            }
            m.passar(DT);
            r.passo(&mut m, DT);
        }
        m.trama.fila = meias.iter().map(|q| (0.0, *q, 0)).collect();
        m.passar(DT);
        for (k, l) in m.ladroes.iter_mut().enumerate() {
            l.p = m.grade.perto(rumo(40.0 + 71.0 * k as f32) * (6.0 + k as f32));
        }
        let perto = mais_perto(m.ladroes[0].p);
        let mut fila: Vec<&mut Gnomo> = m.gnomos.iter_mut().collect();
        fila.sort_by(|a, b| perto(&a.p, &b.p));
        fila[0].dias = 0;
        m.partida = Some(fila[1].id);
        m.eventos.clear();
        m
    }
    fn ate_o_ato(m: &mut Mundo, ato: Ato, s: f32) {
        while !m.ladroes[0].ato().is_some_and(|a| a.0 == ato && a.1 > s) {
            m.passar(DT);
        }
    }
    /// Passa até não sobrar ladrão e devolve quantas estacas a vila fincou e quantos ela soltou.
    fn ate_o_fim(m: &mut Mundo, limite: f32, mut olha: impl FnMut(&Mundo)) -> [usize; 2] {
        let (mut conta, fim) = ([0; 2], m.t + limite);
        while !m.ladroes.is_empty() {
            m.passar(DT);
            for e in m.eventos.drain(..) {
                conta[0] += usize::from(matches!(e, Evento::Estaca { .. }));
                conta[1] += usize::from(matches!(e, Evento::LadraoSolto(_)));
            }
            olha(m);
            assert!(m.t < fim, "o castigo não acaba: {:?}", m.ladroes);
        }
        m.passar(DT);
        assert!(!m.gnomos.iter().any(|g| matches!(g.fazer, Fazer::Castigar(_))), "alguém ficou batendo no ar");
        conta
    }

    #[test]
    fn todo_ladrao_pego_passa_pela_estaca() {
        for meia in Meia::TODAS {
            let mut m = noite(&[meia]);
            let tinha = std::mem::take(&mut m.estoque[0]);
            m.trama.levado[0] = tinha;
            m.ladroes[0].saque = Some((Recurso::Lenha, tinha));
            m.assustar_ladrao(0, 99.0);
            assert_eq!((m.estoque[0], m.ladroes[0].fazer), (tinha, Trama::Pego), "{meia:?}: devolve o que pegou e cai");
            let mut atos = vec![];
            let conta = ate_o_fim(&mut m, 60.0, |m| {
                let Some(l) = m.ladroes.first() else { return };
                if let Some((ato, _)) = l.ato() {
                    assert!(m.em_volta(l.id).count() > 1, "{ato:?} com pouca gente");
                    assert!(m.em_volta(l.id).all(|g| g.fase() != Fase::Crianca && m.partida != Some(g.id)), "criança ou despedida na roda");
                    if atos.last() != Some(&ato) {
                        atos.push(ato);
                    }
                }
                let festa = || m.gnomos.iter().any(|g| g.fazer == Fazer::Comemorar);
                assert!(l.fazer != Trama::Fugir || (l.molhado == 1.0 && (l.t > 1.0 || festa())), "saiu seco, ou sem festa");
            });
            assert_eq!((conta, atos), ([1, 1], ATOS.map(|a| a.0).to_vec()), "{meia:?}");
        }
    }

    /// Mais ladrão do que gente para bater, e o sol nascendo no meio: ninguém escapa da vez, nem quem está na mão.
    #[test]
    fn com_muitos_pegos_e_o_dia_nascendo_cada_um_tem_a_sua_vez() {
        let mut m = noite(&[Meia::Fina, Meia::Meiao, Meia::PeFrio, Meia::Chule, Meia::Fina, Meia::Fina, Meia::Meiao]);
        m.hora = m.dura() - 1.0;
        let (dia, na_mao, p) = (m.dia, m.ladroes[6].id, m.ladroes[6].p);
        (0..6).for_each(|k| m.assustar_ladrao(k, 99.0));
        m.mover(p, 1.0);
        assert!(m.pegar_ladrao(na_mao));
        (0..60).for_each(|_| m.passar(DT));
        assert_eq!((m.dia, m.ladroes.len()), (dia + 1, 7));

        m.soltar();
        while m.ladroes.iter().any(|l| l.id == na_mao && l.fazer == Trama::Voar) {
            m.passar(DT);
        }
        assert!(m.ladroes.iter().any(|l| l.id == na_mao && l.preso()), "caiu do arremesso e ninguém pegou");
        assert_eq!(ate_o_fim(&mut m, 240.0, |_| ()), [7, 7]);
        assert_eq!(m.cronica.iter().filter(|c| c.1 == ESTREIA).count(), 1);
    }

    #[test]
    fn nao_se_constroi_em_cima_da_estaca() {
        let mut m = noite(&[Meia::Fina]);
        let p = (0..200).map(|k| rumo(k as f32 * 137.5) * (5.0 + 0.05 * k as f32)).find(|p| m.grade.aberto(*p) && m.cabe(Tipo::Lampiao, *p).is_ok()).expect("um canto livre");
        m.ladroes[0].p = p;
        m.assustar_ladrao(0, 99.0);
        assert_eq!(m.cabe(Tipo::Lampiao, p), Err("Já tem coisa aqui"));
        ate_o_fim(&mut m, 60.0, |_| ());
        assert_eq!(m.cabe(Tipo::Lampiao, p), Ok(()));
    }

    #[test]
    fn pegos_no_mesmo_lugar_nao_ficam_um_dentro_do_outro() {
        let mut m = noite(&[Meia::Fina; 8]);
        let p = m.ladroes[0].p;
        for k in 0..8 {
            m.ladroes[k].p = p;
            m.assustar_ladrao(k, 99.0);
        }
        let estacas: Vec<Vec2> = m.ladroes.iter().filter_map(|l| Some(l.estaca?.0)).collect();
        for (k, a) in estacas.iter().enumerate() {
            assert!(estacas[..k].iter().all(|b| a.distance(*b) >= 2.4), "a estaca {k} ficou em cima de outra");
        }
    }

    /// Enquanto há mais alguém, mesmo ocupado com outro ladrão, o vigia fica no posto. Sem mais ninguém, ele desce.
    #[test]
    fn o_vigia_so_desce_se_nao_houver_outro() {
        for sozinho in [false, true] {
            let (mut m, lugar) = (noite(&[Meia::Fina, Meia::Fina]), 9_999);
            m.lugares.push(Lugar::novo(lugar, Tipo::Estilingue, m.grade.perto(rumo(200.0) * 11.0), 0.0));
            m.refazer_grade();
            let vigia = m.gnomos.iter().position(|g| g.fase() != Fase::Crianca && m.partida != Some(g.id)).expect("adulto");
            for i in 0..m.gnomos.len() {
                m.gnomos[i].posto = (i == vigia).then_some(Posto { lugar, vaga: 0 });
                if sozinho && i != vigia {
                    m.mudar(i, Fazer::Fora, f32::MAX);
                }
            }
            m.mudar(vigia, Fazer::Vigiar, f32::MAX);
            (0..2).for_each(|k| m.assustar_ladrao(k, 99.0));
            let mut desceu = false;
            assert_eq!(ate_o_fim(&mut m, 120.0, |m| desceu |= m.gnomos[vigia].castiga()), [2, 2]);
            assert_eq!(desceu, sozinho);
        }
    }

    /// A mão tirou a turma toda no meio da surra: ela volta, e o castigo segue de onde parou.
    #[test]
    fn a_surra_espera_a_turma_voltar() {
        let mut m = noite(&[Meia::Chule]);
        m.assustar_ladrao(0, 99.0);
        ate_o_ato(&mut m, Ato::Bater, 2.0);
        for i in 0..m.gnomos.len() {
            if m.gnomos[i].castiga() {
                m.mudar(i, Fazer::Parado, 0.1);
                m.gnomos[i].p = m.grade.perto(m.gnomos[i].p * 0.5);
            }
        }
        m.eventos.clear();
        assert_eq!(ate_o_fim(&mut m, 60.0, |_| ()), [0, 1]);
    }

    #[test]
    fn cutucar_quem_castiga_nao_da_birra() {
        let mut m = noite(&[Meia::Fina]);
        m.assustar_ladrao(0, 99.0);
        ate_o_ato(&mut m, Ato::Bater, 1.0);
        let turma: Vec<u32> = m.em_volta(m.ladroes[0].id).map(|g| g.id).collect();
        turma.iter().flat_map(|id| [*id; 3]).for_each(|id| m.cutucar(id));
        assert_eq!(m.em_volta(m.ladroes[0].id).count(), turma.len());
    }

    /// Quem só passa contorna a estaca, em vez de atravessar o ladrão.
    #[test]
    fn ninguem_passa_por_dentro_do_preso() {
        let mut m = noite(&[Meia::Fina]);
        m.assustar_ladrao(0, 99.0);
        ate_o_ato(&mut m, Ato::Bater, 0.0);
        let p = m.ladroes[0].p;
        let i = m.gnomos.iter().position(|g| !g.castiga()).expect("alguém de fora");
        // De frente para ele não tem ninguém: é por ali que dá para atravessar.
        let frente = rumo(m.ladroes[0].giro);
        m.sair_do_canto(i);
        m.gnomos[i].p = p + frente * 1.6;
        m.mudar(i, Fazer::Andar(Motivo::Passeio), f32::MAX);
        m.gnomos[i].rota = vec![p - frente * 1.6];
        let mut perto = f32::MAX;
        for _ in 0..90 {
            m.passar(DT);
            perto = perto.min(m.gnomos[i].p.distance(p));
        }
        assert!(perto > 0.25, "passou a {perto} do meio do ladrão");
    }

    /// O sol nasce com ele fugindo: ele corre até a mata, em vez de sumir no meio da vila.
    #[test]
    fn quem_foge_pingando_nao_some_com_o_sol() {
        let mut m = noite(&[Meia::Fina]);
        m.assustar_ladrao(0, 99.0);
        while m.ladroes[0].fazer != Trama::Fugir {
            m.passar(DT);
        }
        m.hora = m.dura();
        m.passar(DT);
        assert_eq!((m.parte, m.ladroes.len()), (Parte::Manha, 1));
    }

    #[test]
    fn quem_chega_atrasado_nao_toma_o_galao() {
        let mut m = noite(&[Meia::Meiao]);
        m.assustar_ladrao(0, 99.0);
        ate_o_ato(&mut m, Ato::Gasolina, 1.0);
        let l = m.ladroes[0].clone();
        let dono = m.do_galao(&l).and_then(|id| m.indice(id)).expect("alguém joga");
        let outro = m.gnomos.iter().position(|g| !g.castiga()).expect("alguém de fora");
        m.gnomos[dono].p.x += 0.3;
        m.gnomos[outro].p = canto(l.estaca.expect("na estaca"), RODA[0]);
        m.mudar(outro, Fazer::Castigar(l.id), f32::MAX);
        let dono = m.gnomos[dono].id;
        while m.ladroes[0].ato().is_some() {
            assert_eq!(m.do_galao(&m.ladroes[0]), Some(dono));
            m.passar(DT);
        }
    }

    #[test]
    fn sem_ninguem_para_bater_ele_foge() {
        for na_estaca in [false, true] {
            let mut m = noite(&[Meia::Fina]);
            m.assustar_ladrao(0, 99.0);
            if na_estaca {
                ate_o_ato(&mut m, Ato::Bater, 0.0);
            }
            (0..m.gnomos.len()).for_each(|i| m.mudar(i, Fazer::Fora, f32::MAX));
            m.eventos.clear();
            assert_eq!(ate_o_fim(&mut m, 60.0, |_| ()), [0, 0]);
        }
    }

    /// Fechou o jogo no meio da surra: ela continua de onde parou. E nem a mão tira o ladrão de lá.
    #[test]
    fn o_castigo_volta_do_arquivo_e_a_mao_nao_solta_o_preso() {
        let mut m = noite(&[Meia::Meiao, Meia::Chule]);
        let antes = m.contas.espantou;
        (0..2).for_each(|k| m.assustar_ladrao(k, 99.0));
        for _ in 0..14 {
            (0..40).for_each(|_| m.passar(DT));
            let Some(l) = m.ladroes.iter().find(|l| l.preso()) else { break };
            let (id, p) = (l.id, l.p);
            m.mover(p, 1.0);
            assert!(!m.pegar_ladrao(id));
            m.cutucar_ladrao(id);
            m.eventos.clear();
            let mut n = Mundo::abrir(&m.salvar(), Moldes::de_teste()).expect("abre");
            let mut o = m.clone();
            for _ in 0..90 {
                n.passar(DT);
                o.passar(DT);
            }
            assert_eq!(n.salvar(), o.salvar());
        }
        assert_eq!(m.contas.espantou, antes + 2, "cada um conta uma vez só");
    }

    #[test]
    fn em_qualquer_canto_da_vila_cabe_a_estaca_com_gente_em_volta() {
        for semente in [1, 7, 42] {
            let m = Mundo::novo(semente, Moldes::de_teste());
            for k in 0..900 {
                let p = rumo(k as f32 * 137.5) * 0.9 * (k as f32).sqrt();
                let estaca = m.onde_fincar(p);
                let cabem = RODA.iter().filter(|g| m.grade.aberto(canto(estaca, **g))).count();
                assert!(m.grade.aberto(estaca.0) && cabem > 1, "em {p} cabem {cabem}");
            }
        }
    }

    /// O pedido: toda vez que um bicho é pego. Conta na partida inteira, com o jogador automático.
    #[test]
    fn na_historia_inteira_cada_pego_teve_a_sua_estaca() {
        let (mut m, mut r) = (Mundo::novo(11, Moldes::de_teste()), Robo::novo(1.4, false));
        let mut conta = [0; 2];
        while m.dia < 14 {
            m.passar(DT);
            r.passo(&mut m, DT);
            for e in m.eventos.drain(..) {
                conta[0] += usize::from(matches!(e, Evento::LadraoCaiu { .. }));
                conta[1] += usize::from(matches!(e, Evento::Estaca { .. }));
            }
        }
        println!("{} pegos, {} estacas", conta[0], conta[1]);
        assert!(conta[0] > 20 && conta[0] - conta[1] <= m.ladroes.len(), "{} pegos e {} estacas", conta[0], conta[1]);
    }
}
