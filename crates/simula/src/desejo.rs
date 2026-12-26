//! Desejos da vila: um pedido por vez, que ensina o jogo e paga em fé.
use crate::gente::{Fazer, Jeito};
use crate::mundo::Mundo;
use crate::obra::Tipo;
use crate::{Evento, Recurso, Tom};
use glam::Vec2;

pub struct Desejo {
    pub texto: &'static str,
    /// O que fazer com a mão, para quem nunca jogou.
    pub como: &'static str,
    pub meta: u32,
    pub fe: u32,
    /// Quanto já foi feito.
    pub conta: fn(&Mundo) -> u32,
    /// A obra que este desejo pede.
    pub obra: Option<Tipo>,
}

impl Desejo {
    const fn com(self, t: Tipo) -> Desejo {
        Desejo { obra: Some(t), ..self }
    }
}

const fn quero(texto: &'static str, como: &'static str, meta: u32, fe: u32, conta: fn(&Mundo) -> u32) -> Desejo {
    Desejo { texto, como, meta, fe, conta, obra: None }
}

fn empregados(m: &Mundo, t: Tipo) -> u32 {
    m.gnomos.iter().filter(|g| g.posto.and_then(|p| m.lugar(p.lugar)).is_some_and(|l| l.tipo == t)).count() as u32
}

fn manias(m: &Mundo) -> u32 {
    m.gnomos.iter().filter(|g| g.revelado).count() as u32
}
fn runas(m: &Mundo) -> u32 {
    m.runas.iter().filter(|r| **r).count() as u32
}
fn enfeites(m: &Mundo) -> u32 {
    m.lugares.iter().filter(|l| l.tipo.enfeite()).count() as u32
}

/// Desejos que a versão 1.2 trouxe, na posição que ocupam na lista. Partida mais velha volta e passa por eles.
const DA_1_2: [usize; 9] = [11, 12, 16, 17, 19, 22, 23, 26, 29];

pub const DESEJOS: [Desejo; 38] = [
    quero("Acabe com esse ronco", "Clique em quem dorme no chão.", 1, 1, |m| m.contas.acordou),
    quero("Arrume trabalho na lata de cogumelos", "Segure um gnomo, leve até a lata e solte.", 1, 1, |m| empregados(m, Tipo::Canteiro)),
    quero("Tem alguém tremendo num barril", "Clique no barril que treme.", 1, 1, |m| m.contas.achou),
    quero("O lenheiro martela ou faz teatro?", "Se não sai poeira, é teatro. Clique nele.", 1, 1, |m| m.contas.flagras),
    quero("Junte cogumelos para o café", "Quem está na lata colhe. Acorde quem parar.", 6, 1, |m| m.contas.entregue[Recurso::Cogumelo as usize]),
    quero("Cave tralha na toca", "Leve um gnomo até o buraco e solte.", 2, 1, |m| m.contas.entregue[Recurso::Tralha as usize]),
    quero("Erga um lampião", "Aperte B, escolha o lampião e clique no chão.", 1, 2, |m| m.prontos(Tipo::Lampiao)).com(Tipo::Lampiao),
    quero("Deixe alguém cochilar", "Cada cochilo rende um vaga-lume. Não cutuque.", 2, 1, |m| m.contas.cochilos),
    quero("Passe a primeira noite", "Cada lampião acende um vaga-lume. Ladrão detesta luz.", 1, 2, |m| m.contas.noites),
    quero("Dê um posto a quem chegou", "Leve o novato até a lenha, a lata ou a toca.", 1, 1, |m| u32::from(m.gnomos.iter().any(|g| g.id >= 105 && g.posto.is_some()))),
    quero("Erga uma casa-cogumelo", "São duas camas. Cama vazia chama gente nova.", 1, 2, |m| m.prontos(Tipo::CasaCogumelo)).com(Tipo::CasaCogumelo),
    quero("Deixe uma casa com a sua cara", "Clique numa casa e em Enfeitar. A tinta é de graça.", 2, 1, |m| m.contas.caras),
    quero("Espalhe três enfeites pela vila", "Aperte B e abra Enfeites. Perto de casa, dá bom humor.", 3, 1, enfeites),
    quero("Grave uma runa na pedra", "Clique na pedra das runas. Quem paga é a fé.", 1, 1, runas),
    quero("Pegue uma meia ladra", "À noite, procure dois olhos no escuro e clique neles.", 1, 2, |m| m.contas.espantou),
    quero("Passe uma noite sem perder nada", "Luz nos lampiões, alguém de vigia e a sua mão.", 1, 2, |m| m.contas.noites_limpas),
    quero("Mude alguma coisa de lugar", "Aperte T, arraste a coisa e solte onde quiser.", 1, 1, |m| m.contas.mudancas),
    quero("Abra um caminho de terra", "No T, escolha a terra e risque o chão. Nele se corre.", 12, 1, |m| m.contas.caminhos),
    quero("Descubra a mania de três gnomos", "Clique neles e repare no corpo. A ficha dá a pista.", 3, 2, manias),
    quero("Melhore um lugar da vila", "Clique nele e em Melhorar. Rende mais e muda de cara.", 1, 2, |m| m.contas.melhorias),
    quero("Ponha um vigia no estilingue", "Erga o estilingue e solte um gnomo nele.", 1, 1, |m| empregados(m, Tipo::Estilingue)).com(Tipo::Estilingue),
    quero("Erga e toque uma sineta", "Depois de pronta, clique nela.", 1, 2, |m| m.contas.sinos).com(Tipo::Sineta),
    quero("Mande buscar ingrediente na mata", "Clique na panela da fogueira e escolha um lado.", 2, 1, |m| m.contas.buscas),
    quero("Cozinhe a primeira sopa", "Três ingredientes na panela. O efeito dura um dia.", 1, 2, |m| m.contas.sopas),
    quero("Sente alguém no banquinho", "De lá ele cutuca por você quem dormir por perto.", 1, 2, |m| empregados(m, Tipo::Banquinho)).com(Tipo::Banquinho),
    quero("Descubra cinco manias", "O livro guarda o truque de cada uma.", 5, 2, |m| Jeito::TODOS.iter().filter(|j| m.conhece(**j)).count() as u32),
    quero("Ponha os insetos para correr", "Peteleco na formiga. Besouro pede três, ou arremesse.", 3, 2, |m| m.contas.insetos + m.contas.pragas),
    quero("Grave três runas", "Quem trabalha na pedra também junta fé.", 3, 2, runas),
    quero("Dê corda num moinho", "Clique nele uma vez por dia.", 1, 2, |m| m.contas.cordas).com(Tipo::Moinho),
    quero("Erga um predinho de caixinhas", "São três camas em pouco chão. Dá para empilhar outra.", 1, 2, |m| m.prontos(Tipo::Predio)).com(Tipo::Predio),
    quero("Pegue seis do bando", "Meia-Fina cai com um clique. Meião, só arremessado.", 6, 2, |m| m.contas.espantou),
    quero("Tenha oito moradores", "Faça camas: dia sim, dia não, chega alguém.", 8, 2, |m| m.gnomos.len() as u32 + m.contas.despedidas),
    quero("Erga cinco lampiões", "Espalhe bem: no claro o ladrão anda devagar.", 5, 2, |m| m.prontos(Tipo::Lampiao)).com(Tipo::Lampiao),
    quero("Ponha dois vigias ao mesmo tempo", "Estilingue, catapulta ou mirante: todos servem.", 2, 2, |m| m.gnomos.iter().filter(|g| g.posto.and_then(|p| m.lugar(p.lugar)).is_some_and(|l| l.tipo.vigia())).count() as u32).com(Tipo::Mirante),
    quero("Leve a Vó ao cantinho dela", "No dia 8, à tarde, segure a Vó e solte onde for bonito.", 1, 3, |m| m.contas.despedidas),
    quero("Erga uma catapulta", "De dia ela manda gnomo pelo ar. À noite, pedra.", 1, 2, |m| m.prontos(Tipo::Catapulta)).com(Tipo::Catapulta),
    quero("Guarde doze vaga-lumes", "É luz para a vila toda na noite grande.", 12, 2, |m| m.estoque[Recurso::Vagalume as usize]),
    quero("Aguente a Noite das Quatro Meias", "É na décima noite, e vêm oito.", 1, 6, |m| u32::from(m.dia > crate::ladrao::QUATRO_MEIAS)),
];

/// Pedidos que se repetem depois da história, cada vez maiores. O prêmio é sempre 3 de fé.
const SEM_FIM: [Desejo; 5] = [
    quero("Encha a pilha de lenha", "Gente no lenheiro e a sua mão por perto.", 25, 3, |m| m.contas.entregue[0]),
    quero("Pegue no pulo quem faz corpo mole", "Quem conversa, finge ou foge leva um cutucão.", 3, 3, |m| m.contas.flagras),
    quero("Junte luz: deixe cochilarem", "Cada cochilo rende um vaga-lume.", 18, 3, |m| m.contas.cochilos),
    quero("Pegue o bando", "À noite: clique, arremesse ou abane.", 4, 3, |m| m.contas.espantou),
    quero("Faça um banquete de cogumelos", "Mais latas, mais mãos, menos conversa.", 30, 3, |m| m.contas.entregue[1]),
];
impl Mundo {
    fn desejando(&self) -> &'static Desejo {
        DESEJOS.get(self.desejo).unwrap_or_else(|| &SEM_FIM[(self.desejo - DESEJOS.len()) % SEM_FIM.len()])
    }
    /// Texto, quanto já foi, quanto precisa e o prêmio em fé.
    pub fn desejo_atual(&self) -> (&'static str, u32, u32, u32) {
        let d = self.desejando();
        let volta = self.desejo.checked_sub(DESEJOS.len()).map(|k| (k / SEM_FIM.len()) as u32);
        let meta = d.meta + d.meta / 2 * volta.unwrap_or(0);
        let feito = (d.conta)(self) - if volta.is_some() { self.desejo_base } else { 0 };
        (d.texto, feito.min(meta), meta, d.fe)
    }
    /// O que fazer com a mão para atender o desejo de agora.
    pub fn desejo_como(&self) -> &'static str {
        self.desejando().como
    }
    /// O posto que o desejo de agora quer ver ocupado: vigia ou banquinho.
    pub(crate) fn desejo_posto(&self) -> Option<Tipo> {
        self.desejando().obra.filter(|t| t.vagas() > 0 && t.rende().is_none())
    }
    /// A obra que o desejo de agora pede, se já dá para construir.
    pub fn desejo_obra(&self) -> Option<Tipo> {
        self.desejando().obra.filter(|t| self.liberado(*t) && self.restam(*t) > 0)
    }

    /// Uma partida de antes da 1.2 parou no desejo `velho` da lista antiga: marca o que ela já cumpriu e põe os
    /// pedidos novos na frente.
    pub(crate) fn trazer_desejos(&mut self, velho: usize) {
        let antigos = (0..DESEJOS.len()).filter(|k| !DA_1_2.contains(k));
        self.feitos = antigos.take(velho).fold(0, |f, k| f | 1 << k);
        self.desejo = 0;
        self.pular_feitos();
    }
    fn pular_feitos(&mut self) {
        while self.desejo < DESEJOS.len() && self.feitos >> self.desejo & 1 == 1 {
            self.desejo += 1;
        }
    }

    pub(crate) fn conferir_desejo(&mut self, dt: f32) {
        self.desejo_t += dt;
        // Fica um pouco na tela mesmo quando já estava feito, para dar tempo de ler.
        if self.desejo_t < 3.0 {
            return;
        }
        // Os próximos que o jogador já cumpriu sem saber vão no mesmo pacote.
        let (mut quantos, mut total) = (0, 0);
        loop {
            let (_, feito, meta, fe) = self.desejo_atual();
            if feito < meta {
                break;
            }
            self.eventos.push(Evento::Desejo(self.desejo));
            (quantos, total) = (quantos + 1, total + fe);
            self.desejo += 1;
            self.pular_feitos();
            self.desejo_base = if self.desejo < DESEJOS.len() { 0 } else { (self.desejando().conta)(self) };
        }
        if quantos == 0 {
            return;
        }
        let quais = if quantos == 1 { "Pedido atendido".into() } else { format!("{quantos} pedidos de uma vez") };
        self.avisar(format!("{quais}. Mais {total} de fé."), Tom::Bom);
        self.ganhar(Recurso::Fe, total, Vec2::ZERO, 2.4);
        self.desejo_t = 0.0;
        for i in 0..self.gnomos.len() {
            if matches!(self.gnomos[i].fazer, Fazer::Sentar | Fazer::Parado) {
                self.mudar(i, Fazer::Comemorar, 1.4);
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::Moldes;

    /// Quem já jogava vê primeiro os pedidos novos, e depois volta para onde estava.
    #[test]
    fn partida_de_antes_ganha_os_desejos_novos() {
        let titulo = |k: usize| DESEJOS[k].texto;
        assert_eq!(DA_1_2.map(titulo)[..3], ["Deixe uma casa com a sua cara", "Espalhe três enfeites pela vila", "Mude alguma coisa de lugar"]);
        assert_eq!(DA_1_2.map(titulo)[7..], ["Ponha os insetos para correr", "Erga um predinho de caixinhas"]);
        for velho in [0, 5, 18, 29, 33] {
            let mut m = Mundo::novo(1, Moldes::de_teste());
            m.trazer_desejos(velho);
            let mut vistos = vec![];
            while m.desejo < DESEJOS.len() {
                vistos.push(m.desejo);
                m.desejo += 1;
                m.pular_feitos();
            }
            assert_eq!(vistos.len(), 9 + 29usize.saturating_sub(velho), "veio do {velho}");
            assert!(DA_1_2.iter().all(|k| vistos.contains(k)));
        }
    }

    #[test]
    fn todo_desejo_diz_o_que_fazer_e_cabe_na_etiqueta() {
        for d in DESEJOS.iter().chain(&SEM_FIM) {
            assert!(d.texto.chars().count() <= 38 && !d.texto.ends_with('.'), "{}", d.texto);
            assert!((12..=56).contains(&d.como.chars().count()) && d.como.ends_with('.'), "{}", d.como);
        }
    }
}