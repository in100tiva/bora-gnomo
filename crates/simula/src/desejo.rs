//! Desejos da vila: um pedido por vez, que ensina o jogo e paga em fé.
use crate::gente::{FIM, Fazer, Jeito, VELHO};
use crate::inseto::Bichos;
use crate::ladrao::QUATRO_MEIAS;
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
    /// Só dá para atender deste dia em diante. Obra já diz o dia dela na ficha.
    pub dia: u32,
}

impl Desejo {
    const fn com(self, t: Tipo) -> Desejo {
        Desejo { obra: Some(t), ..self }
    }
    const fn no_dia(self, dia: u32) -> Desejo {
        Desejo { dia, ..self }
    }
    fn abre(&self) -> u32 {
        self.obra.and_then(Tipo::ficha).map_or(self.dia, |f| f.dia)
    }
}

const fn quero(texto: &'static str, como: &'static str, meta: u32, fe: u32, conta: fn(&Mundo) -> u32) -> Desejo {
    Desejo { texto, como, meta, fe, conta, obra: None, dia: 1 }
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
/// Quem desligou os insetos não fica devendo este pedido.
fn insetos(m: &Mundo) -> u32 {
    if m.bichos == Bichos::Longe { u32::MAX } else { m.contas.insetos + m.contas.pragas }
}

/// Desejos que a versão 1.2 trouxe, na posição que ocupam na lista. Partida mais velha volta e passa por eles.
const DA_1_2: [usize; 9] = [11, 12, 16, 17, 19, 22, 23, 26, 29];

/// Pedidos que esperam outro: o segundo dia já tem novidade que chegue. Enfeite vem depois da sopa; mudar de lugar,
/// depois do predinho, quando o espaço aperta; e o caminho, depois da luz.
const DEPOIS: [(usize, usize); 3] = [(12, 23), (16, 29), (17, 32)];
/// Estes passam na frente na hora em que servem.
pub(crate) const CAMINHO: usize = 17;
pub(crate) const INSETOS: usize = 26;
pub(crate) const NOITE_GRANDE: usize = DESEJOS.len() - 1;
/// Manhã, serviço, tarde e noite, em segundos.
const UM_DIA: f32 = 330.0;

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
    quero("Melhore um lugar da vila", "Clique nele e em Melhorar. Rende mais e muda de cara.", 1, 2, |m| m.contas.melhorias).no_dia(3),
    quero("Ponha um vigia no estilingue", "Erga o estilingue e solte um gnomo nele.", 1, 1, |m| empregados(m, Tipo::Estilingue)).com(Tipo::Estilingue),
    quero("Erga e toque uma sineta", "Depois de pronta, clique nela.", 1, 2, |m| m.contas.sinos).com(Tipo::Sineta),
    quero("Mande buscar ingrediente na mata", "Clique na panela e mande um gnomo para cada lado.", 2, 1, |m| m.contas.buscas),
    quero("Cozinhe a primeira sopa", "Três ingredientes diferentes nunca dão errado.", 1, 2, |m| m.contas.sopas),
    quero("Sente alguém no banquinho", "De lá ele cutuca por você quem dormir por perto.", 1, 2, |m| empregados(m, Tipo::Banquinho)).com(Tipo::Banquinho),
    quero("Descubra cinco manias", "O livro guarda o truque de cada uma.", 5, 2, |m| Jeito::TODOS.iter().filter(|j| m.conhece(**j)).count() as u32),
    quero("Ponha os insetos para correr", "Peteleco na formiga. Besouro pede três, ou arremesse.", 3, 2, insetos).no_dia(4),
    quero("Grave três runas", "Quem trabalha na pedra também junta fé.", 3, 2, runas),
    quero("Dê corda num moinho", "Clique nele uma vez por dia.", 1, 2, |m| m.contas.cordas).com(Tipo::Moinho),
    quero("Erga um predinho de caixinhas", "São três camas em pouco chão. Dá para empilhar outra.", 1, 2, |m| m.prontos(Tipo::Predio)).com(Tipo::Predio),
    quero("Pegue seis do bando", "Meia-Fina cai com um clique. Meião, só arremessado.", 6, 2, |m| m.contas.espantou),
    quero("Tenha oito moradores", "Faça camas: dia sim, dia não, chega alguém.", 8, 2, |m| m.gnomos.len() as u32 + m.contas.despedidas),
    quero("Erga cinco lampiões", "Espalhe bem: no claro o ladrão anda devagar.", 5, 2, |m| m.prontos(Tipo::Lampiao)).com(Tipo::Lampiao),
    quero("Ponha dois vigias ao mesmo tempo", "Estilingue, catapulta ou mirante: todos servem.", 2, 2, |m| m.gnomos.iter().filter(|g| g.posto.and_then(|p| m.lugar(p.lugar)).is_some_and(|l| l.tipo.vigia())).count() as u32).com(Tipo::Mirante),
    quero("Leve a Vó ao cantinho dela", "No dia 8, à tarde, segure a Vó e solte onde for bonito.", 1, 3, |m| m.contas.despedidas).no_dia(FIM - VELHO + 1),
    quero("Erga uma catapulta", "De dia ela manda gnomo pelo ar. À noite, pedra.", 1, 2, |m| m.prontos(Tipo::Catapulta)).com(Tipo::Catapulta),
    quero("Guarde doze vaga-lumes", "É luz para a vila toda na noite grande.", 12, 2, |m| m.estoque[Recurso::Vagalume as usize]),
    quero("Aguente a Noite das Quatro Meias", "É na décima noite, e vêm oito.", 1, 6, |m| u32::from(m.dia > QUATRO_MEIAS)).no_dia(QUATRO_MEIAS),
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

    /// Marca o que uma partida antiga já cumpriu e escolhe de novo o pedido da vez. Até a 1.1 ela seguia uma lista
    /// mais curta, e na 1.2 a ordem era fixa: tudo antes do pedido da vez estava feito.
    pub(crate) fn trazer_desejos(&mut self, versao: u32, velho: usize) {
        if versao < 2 {
            let antigos = (0..DESEJOS.len()).filter(|k| !DA_1_2.contains(k));
            self.feitos = antigos.take(velho).fold(0, |f, k| f | 1 << k);
        } else {
            self.feitos |= (1 << velho.min(DESEJOS.len())) - 1;
            self.sem_fim = velho.saturating_sub(DESEJOS.len());
        }
        let (base, tempo) = (self.desejo_base, self.desejo_t);
        self.outro_desejo(None);
        if versao == 2 && self.desejo >= DESEJOS.len() {
            self.desejo_base = base;
        } else if versao == 2 && tempo >= UM_DIA {
            // Já passou um dia inteiro na tela: se amanhecer igual, dá a vez.
            self.desejo_ontem = Some((self.desejo, self.desejo_atual().1));
        }
    }

    fn cumprido(&self, k: usize) -> bool {
        self.feitos >> k & 1 == 1
    }
    /// O pedido que vem agora: o primeiro da história que já dá para atender. Depois os que ficaram para trás, depois
    /// os que ainda não têm dia, e por fim os que se repetem. `menos` é o que acabou de perder a vez.
    fn proximo_desejo(&self, menos: Option<usize>) -> usize {
        let falta = |k: &usize| !self.cumprido(*k) && Some(*k) != menos;
        let espera = |k: usize| DEPOIS.iter().any(|(este, outro)| *este == k && !self.cumprido(*outro) && !self.adiados.contains(outro));
        let mut historia = (0..DESEJOS.len()).filter(falta).filter(|k| !self.adiados.contains(k));
        let hoje = historia.clone().find(|k| self.dia >= DESEJOS[*k].abre() && !espera(*k));
        hoje.or_else(|| self.adiados.iter().copied().find(falta)).or_else(|| historia.next()).unwrap_or(DESEJOS.len() + self.sem_fim)
    }
    fn outro_desejo(&mut self, menos: Option<usize>) {
        self.desejo = self.proximo_desejo(menos);
        self.desejo_t = 0.0;
        self.desejo_base = if self.desejo < DESEJOS.len() { 0 } else { (self.desejando().conta)(self) };
    }

    /// Dá para deixar o pedido de agora para depois? Só se houver outro para pôr no lugar.
    pub fn pode_adiar(&self) -> bool {
        self.desejo < DESEJOS.len() && self.desejo != NOITE_GRANDE && self.proximo_desejo(Some(self.desejo)) != self.desejo
    }
    /// O pedido de agora vai para o fim da fila. Cumprido mais tarde, ele paga do mesmo jeito.
    pub fn adiar_desejo(&mut self) -> bool {
        let (k, pode) = (self.desejo, self.pode_adiar());
        if pode {
            self.adiados.retain(|x| *x != k);
            self.adiados.push(k);
            self.outro_desejo(Some(k));
        }
        pode
    }
    /// Amanheceu com o mesmo pedido de ontem, sem ele ter andado nada: outro toma a vez. O que ficou atrás de um pedido do
    /// momento também perde a dele, calado: senão cada praga e cada noite grande lhe davam mais um dia.
    pub(crate) fn rever_o_desejo(&mut self) {
        let igual = |&(k, n): &(usize, u32)| DESEJOS.get(k).is_some_and(|d| self.dia > d.abre() && !self.cumprido(k) && (d.conta)(self).min(d.meta) == n);
        let parado = self.desejo_ontem.filter(igual).map(|o| o.0);
        if let Some(k) = parado.filter(|k| ![self.desejo, NOITE_GRANDE].contains(k) && !self.adiados.contains(k)) {
            self.adiados.push(k);
        }
        if parado == Some(self.desejo) && self.adiar_desejo() {
            self.avisar("Aquele pedido fica para depois. Feito um dia, ainda vale fé.", Tom::Calmo);
        } else if self.desejo < DESEJOS.len() && self.dia >= DESEJOS[self.proximo_desejo(None).min(NOITE_GRANDE)].abre() && self.dia < DESEJOS[self.desejo].abre() {
            // Estava na tela só por falta de outro, e hoje abriu um que já dá para atender.
            self.outro_desejo(None);
        }
        self.desejo_ontem = Some((self.desejo, self.desejo_atual().1));
    }
    /// A coisa está acontecendo agora: o pedido que a ensina passa na frente, e o que estava na vez espera.
    pub(crate) fn chamar_desejo(&mut self, k: usize) {
        if !self.cumprido(k) && self.desejo != k {
            self.adiados.retain(|x| *x != k);
            (self.desejo, self.desejo_t, self.desejo_base) = (k, 0.0, 0);
        }
    }

    pub(crate) fn conferir_desejo(&mut self, dt: f32) {
        self.desejo_t += dt;
        // Fica um pouco na tela mesmo quando já estava feito, para dar tempo de ler.
        if self.desejo_t < 3.0 {
            return;
        }
        // Os próximos que o jogador já cumpriu sem saber vão no mesmo pacote, e os que ficaram para depois também.
        let (mut quantos, mut total) = (0, 0);
        loop {
            let (_, feito, meta, fe) = self.desejo_atual();
            let (k, fe) = if feito >= meta {
                (self.desejo, fe)
            } else if let Some(k) = self.adiados.iter().copied().find(|k| (DESEJOS[*k].conta)(self) >= DESEJOS[*k].meta) {
                (k, DESEJOS[k].fe)
            } else {
                break;
            };
            self.eventos.push(Evento::Desejo(k));
            (quantos, total) = (quantos + 1, total + fe);
            if k < DESEJOS.len() {
                self.feitos |= 1 << k;
                self.adiados.retain(|x| *x != k);
            } else {
                self.sem_fim += 1;
            }
            if k == self.desejo {
                self.outro_desejo(None);
            }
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

    /// Passa por todos os pedidos que faltam, na ordem em que a vila os faria.
    fn fila(m: &mut Mundo) -> Vec<usize> {
        let mut vistos = vec![];
        while m.desejo < DESEJOS.len() {
            vistos.push(m.desejo);
            m.feitos |= 1 << m.desejo;
            m.outro_desejo(None);
        }
        vistos
    }
    fn manha(m: &mut Mundo) {
        m.dia += 1;
        m.rever_o_desejo();
    }

    /// Quem já jogava não repete o que fez, e passa pelos pedidos novos.
    #[test]
    fn partida_de_antes_segue_de_onde_parou() {
        let titulo = |k: usize| DESEJOS[k].texto;
        assert_eq!(DA_1_2.map(titulo)[..3], ["Deixe uma casa com a sua cara", "Espalhe três enfeites pela vila", "Mude alguma coisa de lugar"]);
        assert_eq!(DA_1_2.map(titulo)[7..], ["Ponha os insetos para correr", "Erga um predinho de caixinhas"]);
        for velho in [0, 5, 18, 29, 33] {
            let mut m = Mundo::novo(1, Moldes::de_teste());
            m.dia = 12;
            m.trazer_desejos(1, velho);
            let vistos = fila(&mut m);
            assert_eq!(vistos.len(), 9 + 29usize.saturating_sub(velho), "veio do {velho}");
            assert!(DA_1_2.iter().all(|k| vistos.contains(k)));
        }
        // Da 1.2, pelo arquivo: no meio da história e já nos pedidos que se repetem, sem perder o que juntou neles.
        for (parou, base) in [(0, 0), (20, 0), (40, 7)] {
            let mut m = Mundo::novo(1, Moldes::de_teste());
            (m.dia, m.desejo, m.desejo_base, m.contas.cochilos) = (12, parou, base, 9);
            let mut n = Mundo::abrir(&m.salvar().replace("\"versao\":3", "\"versao\":2"), Moldes::de_teste()).expect("abre");
            assert_eq!((n.desejo, n.desejo_base), (parou, base), "a 1.2 parou no {parou}");
            assert!(fila(&mut n).iter().all(|k| *k >= parou));
        }
        // Pedido que já vinha parado há mais de um dia não começa a contar de novo.
        for (tempo, vem) in [(393.0, 21), (100.0, 20)] {
            let mut m = Mundo::novo(1, Moldes::de_teste());
            (m.dia, m.desejo, m.desejo_t) = (9, 20, tempo);
            let mut n = Mundo::abrir(&m.salvar().replace("\"versao\":3", "\"versao\":2"), Moldes::de_teste()).expect("abre");
            manha(&mut n);
            assert_eq!(n.desejo, vem, "{tempo} s na tela");
        }
    }

    /// O dia 2 não ensina a vila inteira: enfeitar, mudar e abrir caminho esperam a hora em que servem.
    #[test]
    fn cada_pedido_espera_a_sua_hora() {
        assert!(DESEJOS[CAMINHO].texto.contains("caminho") && DESEJOS[INSETOS].texto.contains("insetos") && DESEJOS[NOITE_GRANDE].texto.contains("Quatro Meias"));
        let mut m = Mundo::novo(1, Moldes::de_teste());
        m.dia = 12;
        m.outro_desejo(None);
        let v = fila(&mut m);
        let onde = |k: usize| v.iter().position(|x| *x == k).expect("está na fila");
        assert_eq!(v.len(), DESEJOS.len());
        for (este, outro) in DEPOIS {
            assert!(onde(este) > onde(outro), "{} veio antes de {}", DESEJOS[este].texto, DESEJOS[outro].texto);
        }
        // Ninguém pede a Vó antes do dia dela, se há outra coisa para pedir.
        let mut m = Mundo::novo(1, Moldes::de_teste());
        (m.dia, m.feitos) = (6, (1 << 34) - 1);
        m.outro_desejo(None);
        assert_eq!(DESEJOS[m.desejo].obra, Some(Tipo::Catapulta));
        // Sem outra, ela fica na tela esperando, e a espera não conta como preguiça.
        m.feitos |= 0b110 << 34 | 1 << NOITE_GRANDE;
        m.outro_desejo(None);
        for _ in 0..2 {
            manha(&mut m);
            assert_eq!(m.desejo, 34);
        }
    }

    #[test]
    fn pedido_parado_da_a_vez_e_ainda_paga() {
        let mut m = Mundo::novo(1, Moldes::de_teste());
        (m.dia, m.feitos) = (4, 0b1111);
        m.outro_desejo(None);
        manha(&mut m);
        assert_eq!(m.desejo, 4, "um dia só não é estar parado");
        // Andou um pouco: continua na vez. Parou o dia inteiro: dá a vez, e o seguinte aparece.
        m.contas.entregue[1] = 2;
        manha(&mut m);
        assert_eq!(m.desejo, 4);
        m.eventos.clear();
        manha(&mut m);
        assert_eq!((m.desejo, m.adiados.clone()), (5, vec![4]));
        assert!(m.eventos.iter().any(|e| matches!(e, Evento::Aviso { texto, .. } if texto.contains("fica para depois"))));
        // Cumprido fora da vez, paga e sai da lista.
        let fe = m.estoque[Recurso::Fe as usize];
        m.contas.entregue[1] = 6;
        m.conferir_desejo(4.0);
        assert_eq!((m.desejo, m.adiados.len(), m.estoque[Recurso::Fe as usize]), (5, 0, fe + DESEJOS[4].fe));
        // Pela mão, na hora. Quando só ele sobra, volta depois de um pedido dos que se repetem.
        m.feitos = u64::MAX >> (64 - DESEJOS.len()) & !(1 << 24 | 1 << 25);
        m.outro_desejo(None);
        assert!(m.adiar_desejo() && m.desejo == 25 && m.adiar_desejo() && m.desejo == 24);
        m.feitos |= 1 << 25;
        assert!(m.pode_adiar() && m.adiar_desejo() && m.desejo >= DESEJOS.len() && !m.pode_adiar());
        m.contas.entregue[0] += 99;
        m.conferir_desejo(4.0);
        assert_eq!((m.desejo, m.sem_fim), (24, 1));
    }

    /// Praga, neve e noite grande passam na frente, e isso não dá mais um dia a quem já estava parado.
    #[test]
    fn quem_espera_atras_de_outro_tambem_da_a_vez() {
        for (andou, vem) in [(0, 5), (1, 4)] {
            let mut m = Mundo::novo(1, Moldes::de_teste());
            (m.dia, m.feitos) = (4, 0b1111);
            m.outro_desejo(None);
            manha(&mut m);
            m.chamar_desejo(INSETOS);
            m.contas.entregue[1] = andou;
            manha(&mut m);
            assert_eq!(m.desejo, INSETOS);
            m.contas.insetos = 3;
            m.conferir_desejo(4.0);
            assert_eq!(m.desejo, vem, "andou {andou}");
        }
    }

    #[test]
    fn o_que_acontece_agora_passa_na_frente() {
        let mut m = Mundo::novo(1, Moldes::de_teste());
        m.dia = 4;
        m.soltar_praga(crate::Praga::Formiga, 0);
        assert_eq!(m.desejo, INSETOS);
        // Espantadas as formigas, volta ao que estava pedindo.
        m.contas.insetos = 5;
        m.conferir_desejo(4.0);
        assert_eq!(m.desejo, 0);
        // Quem desligou os insetos não fica devendo.
        let mut m = Mundo::novo(1, Moldes::de_teste());
        (m.dia, m.bichos) = (5, Bichos::Longe);
        m.chamar_desejo(INSETOS);
        m.conferir_desejo(4.0);
        assert!(m.cumprido(INSETOS) && m.desejo == 0);
        // Véspera de neve: fora do caminho vai se andar devagar.
        let mut m = Mundo::novo(1, Moldes::de_teste());
        m.dia = 7;
        m.olhar_o_ceu();
        m.prever();
        assert_eq!(m.desejo, CAMINHO);
    }

    #[test]
    fn todo_desejo_diz_o_que_fazer_e_cabe_na_etiqueta() {
        for d in DESEJOS.iter().chain(&SEM_FIM) {
            assert!(d.texto.chars().count() <= 38 && !d.texto.ends_with('.'), "{}", d.texto);
            assert!((12..=56).contains(&d.como.chars().count()) && d.como.ends_with('.'), "{}", d.como);
        }
    }
}