//! Jogador automático. Joga dias inteiros nos testes para medir o equilíbrio e, na janela,
//! mostra se dá para jogar do começo ao fim.
use crate::casa::{Adorno, Pintura};
use crate::gente::{Fazer, Jeito, Motivo};
use crate::inseto::{Bote, Praga};
use crate::ladrao::{Meia, Trama};
use crate::mundo::{Mundo, Parte, RUNAS};
use crate::obra::{OBRAS, Tipo};
use crate::sopa::{CUSTO, DA_MATA, Ingrediente, RECEITAS};
use crate::terreno::{Coisa, Pincel};
use crate::vida::{ADMIRA, REFAZ};
use crate::{Fase, rumo};
use glam::{Vec2, vec2};

pub struct Robo {
    /// Segundos entre uma ação e outra: o tempo de olhar, decidir e levar a mão.
    pub ritmo: f32,
    /// Só dá emprego e constrói; não cutuca ninguém.
    pub ausente: bool,
    pub acoes: u32,
    /// Onde foi a última ação: a janela leva o cursor até lá.
    pub onde: Vec2,
    espera: f32,
}

impl Robo {
    pub fn novo(ritmo: f32, ausente: bool) -> Self {
        Robo { ritmo, ausente, acoes: 0, onde: Vec2::ZERO, espera: 1.0 }
    }

    pub fn passo(&mut self, m: &mut Mundo, dt: f32) {
        self.espera -= dt;
        if self.espera > 0.0 {
            return;
        }
        let agiu = self.agir(m);
        self.espera = if agiu { self.ritmo } else { 0.4 };
        self.acoes += u32::from(agiu);
    }

    fn agir(&mut self, m: &mut Mundo) -> bool {
        self.despedida(m)
            || (!self.ausente && (self.ladroes(m) || self.insetos(m) || self.preguica(m)))
            || self.empregos(m)
            || self.obras(m)
            || self.miudezas(m)
            || self.cozinha(m)
            || self.capricho(m)
    }

    /// Peteleco na formiga; o besouro vai pelo ar.
    fn insetos(&mut self, m: &mut Mundo) -> bool {
        let perto = |b: Bote| matches!(b, Bote::Vir | Bote::Comer | Bote::Fugir);
        let alvo = m.insetos.iter().filter(|i| i.coragem > 0.0 && perto(i.fazer) && i.p.length() < 19.0).max_by_key(|i| (i.fazer == Bote::Comer, i.leva, i.id));
        let Some((id, praga, p)) = alvo.map(|i| (i.id, i.praga, i.p)) else { return false };
        self.onde = p;
        if praga == Praga::Besouro {
            m.mover(p, 1.0);
            if m.pegar_inseto(id) {
                for k in 1..=8 {
                    m.mover(p + p.normalize_or(Vec2::X) * k as f32 * 0.35, 0.02);
                }
                m.soltar();
                return true;
            }
        }
        m.cutucar_inseto(id);
        true
    }

    /// Leva alguém devagar de onde está até `p` e solta.
    fn levar(&mut self, m: &mut Mundo, id: u32, p: Vec2) -> bool {
        let Some(de) = m.gnomo(id).map(|g| g.p) else { return false };
        m.mover(de, 1.0);
        if !m.pegar(id) {
            return false;
        }
        for _ in 0..30 {
            m.mover(p, 0.1);
        }
        m.soltar();
        self.onde = p;
        true
    }

    fn despedida(&mut self, m: &mut Mundo) -> bool {
        let Some(id) = m.partida.filter(|_| m.parte == Parte::Tarde && m.hora > 6.0) else { return false };
        if m.gnomo(id).is_some_and(|g| matches!(g.fazer, Fazer::Despedir | Fazer::Voar)) {
            return false;
        }
        let canto = m.grade.perto(vec2(-3.0, 9.0));
        self.levar(m, id, canto)
    }

    fn ladroes(&mut self, m: &mut Mundo) -> bool {
        let alvo = m.ladroes.iter().filter(|l| (l.percebido || l.visto > 0.3) && (matches!(l.fazer, Trama::Chegar | Trama::Aprontar) || l.saque.is_some())).max_by_key(|l| (l.saque.is_some(), l.id));
        let Some((id, meia, p)) = alvo.map(|l| (l.id, l.meia, l.p)) else { return false };
        self.onde = p;
        match meia {
            Meia::Meiao => {
                m.mover(p, 1.0);
                if m.pegar_ladrao(id) {
                    for k in 1..=8 {
                        m.mover(p + p.normalize_or(Vec2::X) * k as f32 * 0.35, 0.02);
                    }
                    m.soltar();
                }
            }
            Meia::Chule => {
                for k in 0..12 {
                    m.mover(p + rumo(k as f32 * 170.0) * 0.8, 0.06);
                }
            }
            _ => m.cutucar_ladrao(id),
        }
        true
    }

    fn preguica(&mut self, m: &mut Mundo) -> bool {
        let falta_luz = m.estoque[3] < m.prontos(Tipo::Lampiao) + m.prontos(Tipo::Bota) + m.prontos(Tipo::CasaCogumelo) + m.prontos(Tipo::Predio) + 1;
        let noite = m.parte == Parte::Noite;
        let alvo = m.gnomos.iter().find(|g| match g.fazer {
            Fazer::Andar(Motivo::Fuga) => true,
            Fazer::Bocejar => noite || !falta_luz,
            Fazer::Cochilar if m.desejo == 0 => true,
            Fazer::Fingir | Fazer::Conversar(_) | Fazer::Empacar | Fazer::Esconder(_) => g.t > 2.5,
            Fazer::Admirar => g.t % (REFAZ + ADMIRA) > REFAZ + 0.4,
            Fazer::Cochilar => g.t > 2.0 && g.posto.is_some() && g.jeito != Jeito::DoContra && (noite || !falta_luz),
            _ => false,
        });
        let Some((id, f, p, posto)) = alvo.map(|g| (g.id, g.fazer, g.p, g.posto)) else { return false };
        self.onde = p;
        match f {
            Fazer::Esconder(l) => m.tocar(l),
            Fazer::Empacar => {
                let onde = posto.and_then(|x| m.lugar(x.lugar)).map_or(p, |l| l.p);
                return self.levar(m, id, onde);
            }
            _ => m.cutucar(id),
        }
        true
    }

    /// Dá posto a quem não tem, na ordem do que a vila mais precisa.
    fn empregos(&mut self, m: &mut Mundo) -> bool {
        if m.parte == Parte::Noite {
            return false;
        }
        let ocupado = |m: &Mundo, t: Tipo| m.gnomos.iter().filter(|g| g.posto.and_then(|p| m.lugar(p.lugar)).is_some_and(|l| l.tipo == t)).count() as u32;
        // Sobra de um lado e falta do outro: muda um de posto. Quem o desejo pede para sentar ou vigiar também sai de onde sobra.
        const RENDE: [(Tipo, usize); 3] = [(Tipo::Lenheiro, 0), (Tipo::Canteiro, 1), (Tipo::Toca, 2)];
        let vagas = |t: Tipo| m.prontos(t) * u32::from(t.vagas()) - ocupado(m, t);
        let rico = RENDE.into_iter().filter(|(t, _)| ocupado(m, *t) > 0).max_by_key(|(_, r)| m.estoque[*r]);
        let pobre = RENDE.into_iter().filter(|(t, _)| vagas(*t) > 0).min_by_key(|(_, r)| m.estoque[*r]);
        let troca = match (m.desejo_posto().filter(|t| vagas(*t) > 0 && ocupado(m, *t) == 0), rico, pobre) {
            (Some(para), Some((de, _)), _) => Some((de, para)),
            (_, Some((de, r)), Some((para, p))) if m.estoque[r] > 2 * m.estoque[p] + 12 => Some((de, para)),
            _ => None,
        };
        if let Some((de, para)) = troca
            && let Some(id) = m.gnomos.iter().find(|g| g.visivel() && g.posto.and_then(|p| m.lugar(p.lugar)).is_some_and(|l| l.tipo == de)).map(|g| g.id)
            && let Some(p) = m.lugares.iter().find(|l| l.tipo == para && l.pronto() && m.gnomos.iter().filter(|g| g.posto.is_some_and(|p| p.lugar == l.id)).count() < usize::from(para.vagas())).map(|l| l.p)
        {
            return self.levar(m, id, p);
        }
        let Some((id, fase, jeito)) = m.gnomos.iter().find(|g| g.posto.is_none() && g.visivel() && m.partida != Some(g.id) && !matches!(g.fazer, Fazer::Voar | Fazer::Despedir | Fazer::Andar(Motivo::Chegada))).map(|g| (g.id, g.fase(), g.jeito)) else {
            return false;
        };
        let ordem = [(Tipo::Canteiro, 1), (Tipo::Lenheiro, 1), (Tipo::Toca, 1), (Tipo::Canteiro, 2), (Tipo::Lenheiro, 2), (Tipo::Estilingue, 1), (Tipo::Pedra, 1), (Tipo::Toca, 2), (Tipo::Canteiro, 3), (Tipo::Mirante, 1), (Tipo::Estilingue, 2), (Tipo::Catapulta, 1), (Tipo::Canteiro, 4)];
        let banco = (Tipo::Banquinho, 1);
        let mirante = (Tipo::Mirante, 1);
        let quer = ordem.iter().chain((jeito == Jeito::Medroso).then_some(&mirante)).chain((fase == Fase::Velho).then_some(&banco)).rev().take(if fase == Fase::Velho || jeito == Jeito::Medroso { 1 } else { 0 }).chain(ordem.iter());
        let livre = quer.filter(|(t, n)| m.prontos(*t) * u32::from(t.vagas()) >= *n && ocupado(m, *t) < *n).map(|x| x.0).next();
        let Some(t) = livre else { return false };
        // Entre lugares iguais, o que ainda tem vaga.
        let Some(p) = m.lugares.iter().find(|l| l.tipo == t && l.pronto() && m.gnomos.iter().filter(|g| g.posto.is_some_and(|p| p.lugar == l.id)).count() < usize::from(t.vagas())).map(|l| l.p) else {
            return false;
        };
        self.levar(m, id, p)
    }

    fn obras(&mut self, m: &mut Mundo) -> bool {
        if let Some((id, p)) = m.lugares.iter().find(|l| l.quebrado() && l.conserto.is_none()).map(|l| (l.id, l.p)) {
            self.onde = p;
            return m.consertar(id);
        }
        if m.parte == Parte::Noite || m.lugares.iter().any(|l| l.em_obra().is_some()) {
            return false;
        }
        if m.contas.melhorias == 0 && self.melhoria(m, 1.0) {
            return true;
        }
        let quer = |m: &Mundo, t: Tipo| match t {
            Tipo::Lampiao => m.prontos(t) < 1 + m.dia / 2,
            Tipo::CasaCogumelo => m.camas() <= m.gnomos.len(),
            Tipo::Predio => m.camas() <= m.gnomos.len() + 1 && m.prontos(t) == 0,
            Tipo::Estilingue => m.prontos(t) < 1 + m.dia / 6,
            Tipo::Barril => false,
            Tipo::Canteiro => m.gnomos.len() > 6 && m.prontos(t) < 2,
            _ => m.prontos(t) == 0,
        };
        let ordem = [Tipo::Predio, Tipo::CasaCogumelo, Tipo::Lampiao, Tipo::Bola, Tipo::Caixinha, Tipo::Relogio, Tipo::Estilingue, Tipo::Sineta, Tipo::Banquinho, Tipo::Moinho, Tipo::Cama, Tipo::Canteiro, Tipo::Mirante, Tipo::Cesto, Tipo::Catapulta];
        debug_assert!(OBRAS.iter().all(|f| f.tipo == Tipo::Barril || ordem.contains(&f.tipo)));
        // O desejo manda: o que ele pede vem antes, e para isso o robô até junta material.
        let pedida = m.desejo_obra().filter(|t| *t == Tipo::Lampiao || m.prontos(*t) == 0);
        let Some(t) = pedida.or_else(|| ordem.into_iter().find(|t| m.liberado(*t) && m.restam(*t) > 0 && quer(m, *t))) else { return self.melhoria(m, 1.4) };
        if m.custo(t).iter().zip(m.estoque).any(|(c, e)| *c > e) {
            return self.melhoria(m, 2.5);
        }
        let Some(p) = Self::lote(m, t) else { return false };
        self.onde = p;
        m.construir(t, p, crate::Mapa::para_o_centro(p)).is_ok()
    }

    /// Melhora o lugar mais atrasado, se o estoque tem `folga` vezes o preço.
    fn melhoria(&mut self, m: &mut Mundo, folga: f32) -> bool {
        let paga = |c: &[u32; 5]| c.iter().zip(m.estoque).all(|(c, e)| *c as f32 * folga <= e as f32);
        let alvo = m.lugares.iter().filter(|l| l.pronto() && l.em_obra().is_none());
        let alvo = alvo.filter_map(|l| Some((l, l.tipo.nivel(l.nivel + 1)?))).filter(|(_, n)| m.dia >= n.dia && paga(&n.custo)).min_by_key(|(l, _)| (l.nivel, l.tipo.casa(), l.id));
        let Some((id, p)) = alvo.map(|(l, _)| (l.id, l.p)) else { return false };
        self.onde = p;
        m.melhorar(id).is_ok()
    }

    /// Manda buscar o que falta para uma receita ainda não provada e põe no fogo quando tem tudo.
    fn cozinha(&mut self, m: &mut Mundo) -> bool {
        if m.dia < 3 || m.parte != Parte::Servico || m.panela.fogo.is_some() || m.sopa.is_some() {
            return false;
        }
        self.onde = Vec2::ZERO;
        let falta = |q: Ingrediente| m.despensa[q as usize] == 0;
        let receita = (0..RECEITAS.len()).filter(|k| RECEITAS[*k].boa).min_by_key(|k| {
            let (a, b) = RECEITAS[*k].par;
            (u32::from(falta(a)) + u32::from(falta(b)), m.receitas[*k], *k)
        });
        let Some((a, b)) = receita.map(|k| RECEITAS[k].par) else { return false };
        let resto = |q: Ingrediente| m.despensa[q as usize].saturating_sub(u32::from(q == a || q == b));
        let tempero = Ingrediente::TODOS.into_iter().find(|q| resto(*q) > 0).filter(|_| !falta(a) && !falta(b));
        if let Some(c) = tempero {
            return CUSTO.iter().zip(m.estoque).all(|(c, e)| c * 2 <= e) && [a, b, c].iter().all(|q| m.por_na_panela(*q)) && m.mexer().is_ok();
        }
        // Um de cada vez: quem está na mata não trabalha.
        let fora = m.gnomos.iter().any(|g| !g.cesta.is_empty() || matches!(g.fazer, Fazer::Buscar(_) | Fazer::Andar(Motivo::Mata(_))));
        let lado = DA_MATA.iter().position(|d| [a, b].iter().any(|q| falta(*q) && (d.0 == *q || d.1 == *q))).unwrap_or(m.dia as usize % DA_MATA.len());
        !fora && m.hora < 110.0 && m.mandar_buscar(lado).is_ok()
    }

    /// Uma vez cada: pinta e enfeita a casa, planta flor, muda uma coisa de lugar e abre um caminho.
    fn capricho(&mut self, m: &mut Mundo) -> bool {
        if m.parte != Parte::Servico || m.dia < 2 {
            return false;
        }
        let Some((id, casa)) = m.lugares.iter().rfind(|l| l.tipo.casa() && l.obra >= 1.0).map(|l| (l.id, l.p)) else { return false };
        self.onde = casa;
        if m.contas.caras == 0 {
            return m.pintar(id, Pintura::Telhado, 6);
        }
        if m.contas.caras < 3 && m.estoque[2] > 3 {
            return m.adornar(id, if m.contas.caras == 1 { Adorno::Bandeirinhas } else { Adorno::Laco }).is_ok();
        }
        let enfeite = [Tipo::Flores, Tipo::Dedal, Tipo::Cerca].into_iter().find(|t| m.copias(*t) == 0 && m.custo(*t).iter().zip(m.estoque).all(|(c, e)| c * 3 <= e));
        if let Some(t) = enfeite {
            let Some(p) = (0..60).map(|k| casa + rumo(k as f32 * 137.5) * (2.6 + 0.05 * k as f32)).find(|p| m.cabe(t, *p).is_ok()) else { return false };
            self.onde = p;
            return m.construir(t, p, 0.0).is_ok();
        }
        if m.contas.mudancas == 0
            && let Some(banco) = m.mapa.enfeites.iter().position(|e| e.nome == "banco_lapis")
        {
            let c = Coisa::Enfeite(banco);
            let Some(p) = (0..200).map(|k| rumo(k as f32 * 137.5) * (6.0 + 0.05 * k as f32)).find(|p| m.cabe_coisa(c, *p).is_ok()) else { return false };
            self.onde = p;
            return m.mudar_de_lugar(c, p, 40.0).is_ok();
        }
        if m.contas.caminhos < 12 {
            let (fora, mut abriu) = (casa.normalize_or(Vec2::Y), false);
            for k in 0..=24 {
                abriu |= m.pincelar(Pincel::Caminho, casa + fora * (0.2 * k as f32 - 1.0), 0.02);
            }
            return abriu;
        }
        false
    }

    /// Primeiro lugar livre, do centro para fora.
    pub fn lote(m: &Mundo, t: Tipo) -> Option<Vec2> {
        (0..400).map(|k| rumo(k as f32 * 137.5) * (4.8 + 13.0 * (k as f32 / 400.0))).find(|p| m.cabe(t, *p).is_ok())
    }

    fn miudezas(&mut self, m: &mut Mundo) -> bool {
        if let Some(k) = (0..RUNAS.len()).find(|k| !m.runas[*k] && m.estoque[4] >= RUNAS[*k].custo) {
            return m.gravar_runa(k);
        }
        let dia = matches!(m.parte, Parte::Servico);
        let l = m.lugares.iter().find(|l| l.pronto() && dia && ((l.tipo == Tipo::Moinho && l.conta < 30.0) || (l.tipo == Tipo::Sineta && l.conta <= 0.0 && m.contas.sinos < 2)));
        let Some((id, p)) = l.map(|l| (l.id, l.p)) else { return false };
        self.onde = p;
        m.tocar(id);
        true
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::desejo::DESEJOS;
    use crate::obra::Moldes;

    const DT: f32 = 1.0 / 30.0;

    fn jogar(m: &mut Mundo, r: &mut Robo, ate_o_dia: u32) {
        let mut antes = m.dia;
        while m.dia < ate_o_dia {
            m.passar(DT);
            r.passo(m, DT);
            m.eventos.clear();
            for g in &m.gnomos {
                assert!(g.p.is_finite() && g.p.length() < 34.0, "{} saiu do mapa: {}", g.nome, g.p);
                assert!((0.0..=10.0).contains(&g.disposicao));
                assert!(!matches!(g.fazer, Fazer::Andar(_)) || g.t < 75.0, "{} anda e não chega: {:?}", g.nome, g.fazer);
                assert!(m.parte != Parte::Servico || !matches!(g.fazer, Fazer::Dormir(_)), "{} dorme de dia", g.nome);
            }
            if m.dia != antes {
                antes = m.dia;
                if std::env::var("VER").is_ok() {
                    println!(
                        "dia {:2} {:?} | estoque {:?} | gente {:2} de {:2} | desejo {:2} {} | cochilos {} espantou {} roubado {} | melhorou {} quebrou {} consertou {} | buscas {} {:?} sopas {} | ações {}",
                        m.dia,
                        m.tempo,
                        m.estoque,
                        m.gnomos.len(),
                        m.camas(),
                        m.desejo,
                        m.desejo_atual().0,
                        m.contas.cochilos,
                        m.contas.espantou,
                        m.contas.roubado,
                        m.contas.melhorias,
                        m.contas.quebrados,
                        m.contas.consertos,
                        m.contas.buscas,
                        m.despensa,
                        m.contas.sopas,
                        r.acoes
                    );
                }
            }
        }
    }

    fn produzido(m: &Mundo) -> u32 {
        m.contas.entregue[..3].iter().sum()
    }

    #[test]
    fn a_mao_quase_dobra_a_vila() {
        let mut soma = [0u32; 2];
        for semente in 0..4 {
            for (k, ausente) in [(0, true), (1, false)] {
                let mut m = Mundo::novo(semente, Moldes::de_teste());
                jogar(&mut m, &mut Robo::novo(1.4, ausente), 4);
                soma[k] += produzido(&m);
            }
        }
        let vezes = soma[1] as f32 / soma[0] as f32;
        println!("sozinha {} com a mão {} ({vezes:.2}×)", soma[0], soma[1]);
        assert!((1.35..2.6).contains(&vezes), "a mão rende {vezes:.2}×");
    }

    #[test]
    fn historia_inteira_sem_travar() {
        for semente in [3, 11, 42] {
            let mut m = Mundo::novo(semente, Moldes::de_teste());
            let mut r = Robo::novo(1.4, false);
            jogar(&mut m, &mut r, 12);
            assert_eq!(m.contas.despedidas, 1, "a fundadora se despede uma vez");
            assert!(m.gnomos.len() >= 9, "só {} moradores", m.gnomos.len());
            assert!(Jeito::TODOS.iter().all(|j| m.gnomos.iter().any(|g| g.jeito == *j)), "semente {semente}: falta mania na vila");
            assert!(m.gnomos.iter().any(|g| g.gorro_de.is_some() && g.gorro_jeito.is_some()), "o gorro da fundadora tem herdeiro");
            assert!(m.lugares.iter().any(|l| l.tipo == Tipo::CogumeloLuz && l.de == "Vó Cumbuca"));
            let por_minuto = r.acoes as f32 / (m.t / 60.0);
            println!("semente {semente}: {por_minuto:.1} ações por minuto");
            // A Noite das Quatro Meias só passa na frente: o que se devia volta depois dela, e a história fecha até o dia 15.
            jogar(&mut m, &mut r, 15);
            assert!(m.desejo >= DESEJOS.len(), "semente {semente}: parou no desejo {} ({})", m.desejo, m.desejo_atual().0);
        }
    }

    /// Cada um no seu lugar: ninguém entrega, constrói, senta ou conversa dentro do outro, nem anda no ar.
    #[test]
    fn um_corpo_nao_entra_no_outro() {
        let mut junto = 0.0;
        for semente in 0..8 {
            let mut m = Mundo::novo(semente, Moldes::de_teste());
            let mut r = Robo::novo(1.4, false);
            while m.dia < 9 {
                m.passar(DT);
                r.passo(&mut m, DT);
                for (i, g) in m.gnomos.iter().enumerate() {
                    assert!(g.alto <= 0.0 || !matches!(g.fazer, Fazer::Andar(_)), "{} anda no ar", g.nome);
                    let la_em_cima = g.posto.and_then(|p| m.lugar(p.lugar)).is_some_and(|l| matches!(l.tipo, Tipo::Mirante | Tipo::Banquinho));
                    assert!(g.alto <= 0.0 || g.cama.is_some() || la_em_cima || g.fazer != Fazer::Cochilar, "{} dorme no degrau", g.nome);
                    let parado = |f: Fazer| matches!(f, Fazer::Descarregar(_) | Fazer::Construir(_) | Fazer::Comer | Fazer::Sentar | Fazer::Conversar(_) | Fazer::Castigar(_));
                    junto += DT * m.gnomos[..i].iter().filter(|o| parado(o.fazer) && parado(g.fazer) && g.p.distance(o.p) < 0.7).count() as f32;
                }
            }
        }
        // Um esbarrão de passagem acontece; ficar um dentro do outro, não.
        assert!(junto < 10.0, "{junto:.0} s de corpos misturados em oito vilas");
    }

    #[test]
    fn mesma_semente_mesma_partida() {
        let partida = || {
            let mut m = Mundo::novo(5, Moldes::de_teste());
            jogar(&mut m, &mut Robo::novo(1.1, false), 3);
            m.salvar()
        };
        assert_eq!(partida(), partida());
    }

    #[test]
    fn grava_e_volta_igual() {
        let mut m = Mundo::novo(8, Moldes::de_teste());
        jogar(&mut m, &mut Robo::novo(1.2, false), 3);
        let texto = m.salvar();
        let mut n = Mundo::abrir(&texto, Moldes::de_teste()).expect("abre");
        for _ in 0..3000 {
            m.passar(DT);
            n.passar(DT);
        }
        assert_eq!(m.salvar(), n.salvar());
        assert!(Mundo::abrir("{}", Moldes::de_teste()).is_err());
        assert!(Mundo::abrir(&texto.replacen("\"lado\":", "\"lado\":9", 1), Moldes::de_teste()).is_err());
        assert!(Mundo::abrir(&texto[..texto.len() / 2], Moldes::de_teste()).is_err());
    }

    /// Novecentas despedidas, um cogumelo de luz de cada uma, e a vila ainda abre.
    #[test]
    fn vila_de_anos_abre() {
        let mut m = Mundo::novo(8, Moldes::de_teste());
        for k in 0..900 {
            m.lugares.push(crate::Lugar::novo(m.proximo + k, Tipo::CogumeloLuz, rumo(k as f32 * 137.5) * (6.0 + k as f32 / 70.0), 0.0));
        }
        m.proximo += 900;
        assert_eq!(Mundo::abrir(&m.salvar(), Moldes::de_teste()).map(|n| n.lugares.len()), Ok(m.lugares.len()));
    }

    /// Uma partida gravada pela primeira versão, no meio da noite. Se este teste quebrar, a vila de quem já
    /// joga também não abre: dê um padrão ao campo novo em vez de refazer o arquivo.
    #[test]
    fn partida_antiga_abre_no_jogo_de_hoje() {
        let texto = include_str!("../partida-antiga.json");
        let mut m = Mundo::abrir(texto, Moldes::de_teste()).expect("a partida antiga abre");
        assert!(m.dia == 7 && m.gnomos.len() == 8 && m.ladroes.len() == 1);
        let antes = m.contas.espantou;
        jogar(&mut m, &mut Robo::novo(1.4, false), 9);
        assert!(m.contas.espantou > antes, "ninguém foi pego na vila antiga");
        // Sem um campo qualquer também abre, menos os três sem os quais não há vila.
        let v: serde_json::Map<String, serde_json::Value> = serde_json::from_str(texto).expect("json");
        let sem = |c: &str| serde_json::to_string(&v.iter().filter(|x| x.0 != c).collect::<std::collections::BTreeMap<_, _>>()).expect("json");
        let mut faz_falta: Vec<&String> = v.keys().filter(|c| Mundo::abrir(&sem(c), Moldes::de_teste()).is_err()).collect();
        faz_falta.sort();
        assert_eq!(faz_falta, ["dia", "gnomos", "lugares"]);
    }

    #[test]
    fn ninguem_volta_pendurado_na_mao() {
        let mut m = Mundo::novo(2, Moldes::de_teste());
        while !m.ladroes.iter().any(|l| l.visto > 0.8) {
            m.passar(DT);
        }
        let l = m.ladroes.iter().position(|l| l.visto > 0.8).expect("um à vista");
        let (id, p) = (m.ladroes[l].id, m.ladroes[l].p);
        m.mover(p, 1.0);
        assert!(m.pegar_ladrao(id));
        m.passar(DT);
        let n = Mundo::abrir(&m.salvar(), Moldes::de_teste()).expect("abre");
        assert!(n.mao.is_empty() && n.ladroes.iter().all(|l| l.fazer != Trama::Mao && l.alto == 0.0));
    }

    #[test]
    fn terceiro_cutucao_da_birra_e_teimoso_nao_liga() {
        let mut m = Mundo::novo(1, Moldes::de_teste());
        let id = m.gnomos[4].id;
        for _ in 0..3 {
            m.cutucar(id);
            for _ in 0..40 {
                m.passar(DT);
            }
        }
        assert_eq!(m.gnomo(id).map(|g| g.fazer), Some(Fazer::Birra));
    }

    #[test]
    fn dormindo_na_mao_so_acorda_com_solavanco() {
        let mut m = Mundo::novo(1, Moldes::de_teste());
        let (id, p) = (m.gnomos[1].id, m.gnomos[1].p);
        m.mover(p, 1.0);
        assert!(m.pegar(id));
        for k in 0..60 {
            m.mover(p + vec2(k as f32 * 0.05, 0.0), DT);
            m.passar(DT);
        }
        assert!(m.gnomos[1].dormindo);
        for k in 0..20 {
            m.mover(p + vec2(k as f32, 0.0), DT);
            m.passar(DT);
        }
        assert!(!m.gnomos[1].dormindo);
    }
}
