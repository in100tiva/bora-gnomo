//! Sol, chuva e neve: o que cai do céu e o que isso muda no trabalho, no passo e no sono.
use crate::desejo::CAMINHO;
use crate::falas::{Vez, conta};
use crate::gente::{Fazer, Motivo};
use crate::mundo::{Mundo, Parte};
use crate::obra::{Lugar, Tipo};
use crate::sopa::{Efeito, Ingrediente};
use crate::{Evento, Tom, rumo};
use forja::ruido::Dado;
use glam::Vec2;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Tempo {
    #[default]
    Sol,
    Chuva,
    Neve,
}

impl Tempo {
    /// O tempo do dia `dia` nesta vila. A história tem o seu; depois dela, cada vila tem o próprio.
    pub fn do_dia(semente: u64, dia: u32) -> Tempo {
        match dia {
            3 | 6 => Tempo::Chuva,
            8 | 9 => Tempo::Neve,
            0..=10 => Tempo::Sol,
            _ => match Dado::novo(semente ^ u64::from(dia).wrapping_mul(0x9e37_79b9_7f4a_7c15)).f() {
                r if r < 0.25 => Tempo::Chuva,
                r if r < 0.45 => Tempo::Neve,
                _ => Tempo::Sol,
            },
        }
    }
    pub fn nome(self) -> &'static str {
        ["Sol", "Chuva", "Neve"][self as usize]
    }
}

/// Neve num posto acima disto chama alguém para varrer.
const ATOLADO: f32 = 0.55;
/// Quanto leva para varrer.
pub const VARRE: f32 = 7.0;
/// Neve no chão que já dá para juntar e fazer boneco.
pub const BONECO: f32 = 0.4;

impl Mundo {
    /// Quanto cai agora de chuva e de neve, de 0 a 1.
    pub fn queda(&self) -> (f32, f32) {
        match self.tempo {
            Tempo::Sol => (0.0, 0.0),
            Tempo::Chuva => (self.cai, 0.0),
            Tempo::Neve => (0.0, self.cai),
        }
    }
    pub fn chove(&self) -> bool {
        self.queda().0 > 0.3
    }

    /// Lenha que a fogueira come nesta noite para ninguém congelar.
    pub fn lenha_da_noite(&self, tempo: Tempo) -> u32 {
        if tempo == Tempo::Neve && !self.sob(Efeito::Quente) { 4 + self.gnomos.len() as u32 / 3 } else { 0 }
    }
    /// O que juntar para passar um dia de neve: lenha e cogumelos.
    pub fn estoque_da_neve(&self) -> (u32, u32) {
        let n = self.gnomos.len() as u32;
        (4 + n / 3, n * 2 + n.div_ceil(2))
    }

    /// Por quanto o céu multiplica o que se faz neste lugar.
    pub fn clima_no(&self, l: &Lugar) -> f32 {
        let (chuva, _) = self.queda();
        let quente = self.sob(Efeito::Quente);
        let ceu = match l.tipo {
            Tipo::Canteiro => (1.0 + 0.4 * chuva) * if l.coberto || quente { 1.0 } else { 1.0 - 0.5 * self.neve },
            Tipo::Lenheiro if !quente => 1.0 - 0.2 * chuva,
            _ => 1.0,
        };
        ceu * if quente { 1.0 } else { 1.0 - 0.5 * l.neve }
    }

    /// Por quanto o chão multiplica o passo de quem está em `p`.
    pub(crate) fn passo_em(&self, p: Vec2) -> f32 {
        if self.grade.no_caminho(p) {
            1.2
        } else if self.sob(Efeito::Quente) {
            1.0
        } else {
            1.0 - 0.2 * self.neve
        }
    }

    /// Lê no calendário o tempo de hoje e o de amanhã.
    pub(crate) fn olhar_o_ceu(&mut self) {
        (self.tempo, self.amanha) = (Tempo::do_dia(self.semente, self.dia), Tempo::do_dia(self.semente, self.dia + 1));
    }

    pub(crate) fn cuidar_do_tempo(&mut self, dt: f32) {
        // Dois dias iguais seguidos emendam; senão o céu abre no fim da noite.
        let abre = self.parte == Parte::Noite && self.hora > self.dura() - 14.0 && self.amanha != self.tempo;
        let quer = if self.tempo == Tempo::Sol || abre { 0.0 } else { 1.0 };
        self.cai += (quer - self.cai).clamp(-dt / 12.0, dt / 9.0);
        let (chuva, neve) = self.queda();
        self.molhado = (self.molhado + if chuva > 0.0 { dt * chuva / 22.0 } else { -dt / 45.0 }).clamp(0.0, 1.0);
        self.neve = (self.neve + if neve > 0.0 { dt * neve / 50.0 } else { -dt / 30.0 * (1.0 + 2.0 * chuva) }).clamp(0.0, 1.0);
        let dia = matches!(self.parte, Parte::Servico | Parte::Tarde);
        for k in 0..self.lugares.len() {
            let l = &mut self.lugares[k];
            if l.tipo.vagas() == 0 {
                continue;
            }
            let junta = if l.coberto { 0.0 } else { neve };
            l.neve = (l.neve + if junta > 0.0 { dt * junta / 75.0 } else { -dt / 25.0 }).clamp(0.0, 1.0);
            if dia && l.neve > ATOLADO && l.pronto() {
                let (id, p) = (l.id, l.p);
                self.chamar_a_vassoura(id, p);
            }
        }
    }

    /// Posto atolado na neve: vem quem está à toa; se não há ninguém, um dos que trabalham ali larga tudo.
    fn chamar_a_vassoura(&mut self, id: u32, p: Vec2) {
        if self.gnomos.iter().any(|g| matches!(g.fazer, Fazer::Varrer(l) | Fazer::Andar(Motivo::Neve(l)) if l == id)) {
            return;
        }
        let nota = |g: &crate::Gnomo| match g.fazer {
            Fazer::Sentar | Fazer::Parado | Fazer::Andar(Motivo::Passeio | Motivo::Fogueira | Motivo::Abrigo) if g.carga.is_none() && self.partida != Some(g.id) => Some(g.p.distance(p)),
            Fazer::Trabalhar if g.posto.is_some_and(|q| q.lugar == id) => Some(100.0),
            _ => None,
        };
        let quem = self.gnomos.iter().enumerate().filter_map(|(i, g)| Some((i, nota(g)?))).min_by(|a, b| a.1.total_cmp(&b.1));
        let Some((i, _)) = quem else { return };
        let Some(q) = self.lugar(id).map(|l| self.grade.perto(l.p + rumo(l.giro) * (l.tipo.raio() + 0.5))) else { return };
        self.ir(i, q, Motivo::Neve(id));
        self.falar(i, Vez::Neve, false);
    }

    /// Acabou de varrer: o posto fica limpo.
    pub(crate) fn varrido(&mut self, i: usize, id: u32) {
        if let Some(l) = self.lugar_mut(id) {
            l.neve = 0.0;
        }
        self.contas.varridas += 1;
        self.eventos.push(Evento::Varreu(id));
        self.decidir(i);
    }

    /// Teto mais perto que ainda tem espaço: a frente de uma casa, do galpão, ou debaixo de uma sombrinha.
    pub(crate) fn abrigo(&self, i: usize) -> Option<Vec2> {
        let p = self.gnomos[i].p;
        self.lugares
            .iter()
            .filter(|l| l.pronto())
            .filter_map(|l| match l.tipo {
                Tipo::Galpao => Some((l, "entrega")),
                Tipo::Sombrinha => Some((l, "")),
                t if t.casa() => Some((l, "porta")),
                _ => None,
            })
            .flat_map(|(l, nome)| {
                let (q, _, giro) = self.moldes.ponto(l, nome);
                [0.0, 1.0, -1.0].map(|k| self.grade.perto(q + rumo(giro).perp() * k))
            })
            .filter(|q| self.vazio(i, *q))
            .min_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p)))
    }

    /// Fim de tarde: a véspera avisa o que vem do céu.
    pub(crate) fn prever(&mut self) {
        let texto = match (self.tempo, self.amanha) {
            (_, Tempo::Chuva) => "Amanhã chove. O cogumelo agradece, a lenha não.".to_string(),
            (Tempo::Neve, Tempo::Sol) => "Amanhã o sol volta e a neve derrete.".to_string(),
            (_, Tempo::Neve) => {
                self.chamar_desejo(CAMINHO);
                return self.avisar_da_neve();
            }
            _ => return,
        };
        self.avisar(texto, Tom::Calmo);
    }
    /// Véspera de neve: o que ela tem de bom, e o que ainda falta guardar. Só assusta quem está devendo.
    fn avisar_da_neve(&mut self) {
        let (lenha, cogumelos) = self.estoque_da_neve();
        // Nevando hoje também, a fogueira desta noite ainda vai comer a parte dela.
        let lenha = lenha + self.lenha_da_noite(self.tempo);
        let chega = self.estoque[0] >= lenha && self.estoque[1] >= cogumelos;
        let guarde = if chega { "Lenha e cogumelo já chegam.".to_string() } else { format!("Guarde {lenha} de lenha e {}.", conta(cogumelos, "cogumelo", "cogumelos")) };
        let abre = if self.tempo == Tempo::Neve { "Amanhã neva de novo" } else { "Amanhã neva: dia de boneco, e inseto não sai" };
        self.avisar(format!("{abre}. {guarde}"), if chega { Tom::Calmo } else { Tom::Perigo });
    }

    /// Anoiteceu nevando: a fogueira come lenha. Sem ela, a vila passa frio.
    pub(crate) fn acender_contra_o_frio(&mut self) {
        let quer = self.lenha_da_noite(self.tempo);
        self.frio = quer > 0 && !self.gastar([quer, 0, 0, 0, 0]);
        if self.frio {
            self.avisar(format!("Faltou lenha: a noite de neve pede {quer}. Vão acordar duros de frio."), Tom::Perigo);
        } else if quer > 0 {
            self.avisar(format!("A fogueira levou {quer} de lenha contra o frio."), Tom::Calmo);
        }
    }

    /// O sol voltou: boneco de neve não dura, mas deixa o nariz. Um por nevasca, que os outros alguém comeu.
    pub(crate) fn derreter(&mut self) {
        let bonecos: Vec<u32> = self.lugares.iter().filter(|l| l.tipo == Tipo::Boneco && self.tempo != Tempo::Neve).map(|l| l.id).collect();
        if !bonecos.is_empty() {
            self.lugares.retain(|l| !bonecos.contains(&l.id));
            bonecos.into_iter().for_each(|id| self.esquecer(id));
            self.refazer_grade();
            self.despensa[Ingrediente::Pimenta as usize] += 1;
            self.avisar("O boneco derreteu e deixou o nariz: uma pimenta para a panela.", Tom::Bom);
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::Moldes;
    use crate::robo::Robo;
    use glam::vec2;

    const DT: f32 = 1.0 / 30.0;

    /// Um dia de serviço com este tempo, já com tudo molhado ou nevado.
    fn dia_de(tempo: Tempo) -> Mundo {
        let mut m = Mundo::novo(5, Moldes::de_teste());
        (m.dia, m.parte, m.hora) = (match tempo {
            Tempo::Sol => 4,
            Tempo::Chuva => 6,
            Tempo::Neve => 8,
        }, Parte::Servico, 0.0);
        m.olhar_o_ceu();
        m.praga = None;
        (0..60).for_each(|_| m.cuidar_do_tempo(1.0));
        assert_eq!(m.tempo, tempo);
        m
    }

    #[test]
    fn a_historia_tem_o_seu_ceu_e_depois_ele_varia() {
        assert_eq!([1, 2, 3, 8, 9, 10].map(|d| Tempo::do_dia(9, d)), [Tempo::Sol, Tempo::Sol, Tempo::Chuva, Tempo::Neve, Tempo::Neve, Tempo::Sol]);
        for semente in 0..5 {
            let v: Vec<Tempo> = (11..111).map(|d| Tempo::do_dia(semente, d)).collect();
            let quantos = |t| v.iter().filter(|x| **x == t).count();
            assert!((12..40).contains(&quantos(Tempo::Chuva)) && (8..34).contains(&quantos(Tempo::Neve)), "{} de chuva, {} de neve", quantos(Tempo::Chuva), quantos(Tempo::Neve));
        }
    }

    #[test]
    fn chuva_ajuda_o_cogumelo_e_neve_atrapalha_o_descoberto() {
        let rende = |m: &Mundo, t: Tipo| m.lugares.iter().find(|l| l.tipo == t).map_or(0.0, |l| m.clima_no(l));
        let (sol, chuva, mut neve) = (dia_de(Tempo::Sol), dia_de(Tempo::Chuva), dia_de(Tempo::Neve));
        assert_eq!((rende(&sol, Tipo::Canteiro), rende(&sol, Tipo::Lenheiro)), (1.0, 1.0));
        assert!((rende(&chuva, Tipo::Canteiro) - 1.4).abs() < 1e-3 && (rende(&chuva, Tipo::Lenheiro) - 0.8).abs() < 1e-3);
        let k = neve.lugares.iter().position(|l| l.tipo == Tipo::Canteiro).expect("a lata");
        neve.lugares[k].neve = 0.0;
        assert!((rende(&neve, Tipo::Canteiro) - 0.5).abs() < 1e-3);
        neve.lugares[k].nivel = 2;
        neve.refazer_bonus();
        assert_eq!(rende(&neve, Tipo::Canteiro), 1.0, "a sombrinha da lata não segurou a neve");
    }

    #[test]
    fn na_neve_se_anda_devagar_menos_no_caminho() {
        let m = dia_de(Tempo::Neve);
        assert!((m.passo_em(vec2(-16.0, 5.0)) - 0.8).abs() < 1e-3);
        assert_eq!(m.passo_em(m.mapa.trilhas[2][12]), 1.2);
    }

    /// A neve junta no posto, alguém larga o que faz, varre e o posto volta a render.
    #[test]
    fn neve_no_posto_chama_a_vassoura() {
        let (mut m, mut r) = (dia_de(Tempo::Neve), Robo::novo(1.4, false));
        let mut varreu = false;
        while m.parte == Parte::Servico {
            m.passar(DT);
            r.passo(&mut m, DT);
            varreu |= m.gnomos.iter().any(|g| matches!(g.fazer, Fazer::Varrer(_)));
        }
        assert!(varreu && m.contas.varridas > 1, "{} varridas", m.contas.varridas);
        // Onde alguém trabalha a neve não vence. Posto vazio espera quem estiver à toa.
        let usado = |id: u32| m.gnomos.iter().any(|g| g.posto.is_some_and(|q| q.lugar == id));
        assert!(m.lugares.iter().all(|l| l.neve < 0.95 || !usado(l.id)), "ficou posto atolado");
    }

    #[test]
    fn noite_de_neve_come_lenha_e_sem_lenha_todos_acordam_duros() {
        let animo = |lenha: u32| {
            let mut m = dia_de(Tempo::Neve);
            (m.parte, m.hora) = (Parte::Tarde, 59.99);
            m.estoque = [lenha, 90, 0, 0, 0];
            m.gnomos.iter_mut().for_each(|g| g.disposicao = 5.0);
            m.passar(0.05);
            assert_eq!(m.parte, Parte::Noite);
            let sobrou = m.estoque[0];
            m.gnomos.iter_mut().for_each(|g| (g.fazer, g.disposicao) = (Fazer::Dormir(Some(2)), 5.0));
            m.trama.fila.clear();
            m.hora = m.dura() - 0.01;
            m.passar(0.05);
            (sobrou, m.gnomos[0].disposicao)
        };
        let ((sobra, bem), (nada, mal)) = (animo(20), animo(2));
        assert_eq!((sobra, nada), (20 - 5, 2), "a fogueira leva quatro mais um para cada três gnomos, ou nada");
        assert!(bem > 5.0 && mal < 4.0, "com lenha {bem}, sem lenha {mal}");
    }

    /// O recado da véspera começa pelo lado bom, diz a conta certa e só assusta quem está devendo.
    #[test]
    fn a_vespera_de_neve_comeca_pelo_lado_bom() {
        let mut m = Mundo::novo(5, Moldes::de_teste());
        let n = m.gnomos.len() as u32;
        let (noite, comida) = (4 + n / 3, 2 * n + n.div_ceil(2));
        // No dia 8 neva e no 9 também: a lenha é para as duas noites.
        for (dia, lenha, tom, abre, diz) in [
            (7, noite - 1, Tom::Perigo, "Amanhã neva: dia de boneco", format!("Guarde {noite} de lenha e {comida} cogumelos")),
            (7, noite, Tom::Calmo, "Amanhã neva: dia de boneco", "já chegam".into()),
            (8, noite, Tom::Perigo, "Amanhã neva de novo", format!("Guarde {} de lenha", 2 * noite)),
        ] {
            (m.dia, m.parte, m.estoque) = (dia, Parte::Tarde, [lenha, comida, 0, 0, 0]);
            m.olhar_o_ceu();
            m.eventos.clear();
            m.prever();
            let ok = m.eventos.iter().any(|e| matches!(e, Evento::Aviso { texto, tom: t } if *t == tom && texto.starts_with(abre) && texto.contains(&diz)));
            assert!(ok, "dia {dia} com {lenha} de lenha: {:?}", m.eventos);
        }
    }

    /// Dia de neve tem o que fazer: boneco é de graça e deixa uma pimenta, uma só por nevasca.
    #[test]
    fn boneco_e_de_graca_e_deixa_o_nariz() {
        let mut m = dia_de(Tempo::Neve);
        m.estoque = [0; 5];
        for k in 0..2 {
            let p = (0..600).map(|j| rumo((j + 77 * k) as f32 * 137.5) * (6.0 + 0.02 * j as f32)).find(|p| m.cabe(Tipo::Boneco, *p).is_ok()).expect("cabe");
            m.construir(Tipo::Boneco, p, 0.0).expect("é de graça");
        }
        m.derreter();
        assert_eq!((m.prontos(Tipo::Boneco), m.despensa.iter().sum::<u32>()), (2, 0), "derreteu nevando");
        m.tempo = Tempo::Sol;
        m.derreter();
        m.derreter();
        assert_eq!((m.prontos(Tipo::Boneco), m.despensa[Ingrediente::Pimenta as usize]), (0, 1));
    }

    /// Chovendo ninguém fica deitado no chão nem na rede.
    #[test]
    fn na_chuva_todo_cochilo_e_debaixo_de_teto() {
        let (mut m, mut r) = (dia_de(Tempo::Chuva), Robo::novo(1.4, true));
        (0..m.gnomos.len()).for_each(|i| m.mudar(i, Fazer::Parado, 0.1));
        let tetos: Vec<Vec2> = m.lugares.iter().filter(|l| l.tipo.casa() || l.tipo == Tipo::Galpao).map(|l| l.p).collect();
        let mut cochilos = 0;
        while m.parte == Parte::Servico {
            m.passar(DT);
            r.passo(&mut m, DT);
            for g in m.gnomos.iter().filter(|g| g.fazer == Fazer::Cochilar) {
                cochilos += 1;
                let teto = tetos.iter().map(|t| t.distance(g.p)).fold(f32::MAX, f32::min);
                assert!(teto < 6.6 || g.cama.and_then(|c| m.lugar(c)).is_some_and(|l| !l.tipo.macio()), "{} dorme na chuva a {teto} do teto", g.nome);
            }
        }
        assert!(cochilos > 100, "ninguém cochilou");
    }
}
