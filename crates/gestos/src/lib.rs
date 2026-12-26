//! Gestos dos gnomos e dos ladrões: poses calculadas por código, uma função por gesto.
//!
//! Um gesto é uma sequência de poses-chave com tempo marcado em quadros de 1/12 s, o mesmo passo em que
//! o jogo as mostra. Cada pose diz onde estão o tronco, as mãos e os pés (`corpo::Jeito`); a conta que
//! dobra cotovelos e joelhos roda por último e mantém o contato com ferramenta, corpo e chão.
//!
//! O jogo chama [`pose`] 12 vezes por segundo e [`seguir`] a cada quadro, para o gorro, a barba e o
//! cachecol. [`batida`] diz quando tocar o som e soltar a poeira.
mod castigo;
mod corpo;
mod marcha;
mod molas;
mod ritmo;
mod servico;
mod sono;
#[cfg(test)]
mod testes;
mod vida;

use corpo::Jeito;
use forja::esqueleto::{Osso, Pose, Repouso};
pub use molas::{Molas, seguir};
use ritmo::{Instante, QPS};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Gesto {
    Parado,
    Andar,
    Correr,
    Carregar,
    /// A carga sai das mãos em [`SOLTA`] e cai na pilha na batida.
    Descarregar,
    Furtivo,
    /// Sobe [`SUBIDA`] u por segundo numa escada 0,22 u à frente, em pé no espaço do modelo: quem chama
    /// inclina o corpo todo com ela.
    Escalar,
    Cortar,
    Serrar,
    Regar,
    Cavucar,
    /// O cogumelo vai preso ao osso `Item`, que encolhe até sumir quando não há nada na mão.
    Colher,
    Mexer,
    Rezar,
    Costurar,
    Construir,
    Vigiar,
    Atirar,
    Puxar,
    Bocejar,
    Deitar,
    Dormir,
    DormirSentado,
    DormirEmPe,
    Espreguicar,
    Acordar,
    Fingir,
    Espiar,
    Conversar,
    Admirar,
    Birra,
    Pendurado,
    Voar,
    Tombo,
    Levantar,
    Comemorar,
    Assustado,
    Tremer,
    Esconder,
    Comer,
    Sentar,
    Dancar,
    Acenar,
    Despedir,
    Tchau,
    /// A corda vai reta das mãos até o ladrão, 0,46 u acima do chão.
    Amarrar,
    /// Bate em quem está 0,95 u à frente, uma volta de cima e outra de lado. Serve para vassoura, concha e martelo.
    Surrar,
    /// O galão despeja da batida até uns 4 quadros depois; daí em diante, de bico para baixo, só sai o resto.
    Encharcar,
    /// O ladrão preso na estaca. O tronco não sai do lugar, para a corda em volta dele ser um modelo parado.
    Amarrado,
    /// Uma pancada por cima de `Amarrado`. O lado para onde a cabeça vai depende só da `fase`.
    Apanhar,
    /// A palha raspa o chão da direita para a esquerda, uns 0,75 u à frente, e volta pelo alto.
    Varrer,
}

/// Quem faz o gesto.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ator {
    /// De 0 a 1, próprio de cada gnomo: escolhe manias, lado e hora de piscar e adianta o ciclo dos
    /// gestos que a vila faz junto (veja [`batida`]).
    pub fase: f32,
    /// 0 = descansado, 1 = exausto: ombro caído, olho a meio pau, movimento curto. Não muda a duração;
    /// para ficar mais lento, ande com o tempo mais devagar.
    pub cansaco: f32,
    /// 0 a 1: corcunda e pescoço para a frente. Acima de 0,5 anda com o dobro de passos, bem curtos.
    pub velho: f32,
    /// 1 = normal, 1,3 = pesado: pés abertos e tronco para trás.
    pub peso: f32,
}

impl Default for Ator {
    fn default() -> Self {
        Ator { fase: 0.0, cansaco: 0.0, velho: 0.0, peso: 1.0 }
    }
}

/// O que vai preso ao osso `Item`: pegada na origem, cabo em +Y, fio (ou bico) em +Z.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ferramenta {
    Nenhuma,
    Machado,
    Serrote,
    Regador,
    Enxada,
    Concha,
    Martelo,
    Agulha,
    Luneta,
    Vassoura,
    /// A pegada é a alça, em cima: o corpo desce até -0,36 em Y e o bico sai para +Z, 43 graus para cima.
    Galao,
}

/// Uma linha da tabela de gestos. Tempos em quadros de 1/12 s.
struct Ficha {
    quadros: f32,
    repete: bool,
    passo: f32,
    batida: Option<f32>,
    ferramenta: Ferramenta,
    /// A `fase` adianta o ciclo: quem anda ou festeja em bando não fica igual ao vizinho.
    solto: bool,
    jeito: fn(&Instante) -> Jeito,
}

/// Gesto que repete, sem batida, sem ferramenta e que começa sempre do começo.
const fn volta(quadros: f32, jeito: fn(&Instante) -> Jeito) -> Ficha {
    Ficha { quadros, repete: true, passo: 0.0, batida: None, ferramenta: Ferramenta::Nenhuma, solto: false, jeito }
}
/// Gesto que acontece uma vez e segura a última pose.
const fn uma_vez(quadros: f32, jeito: fn(&Instante) -> Jeito) -> Ficha {
    Ficha { repete: false, ..volta(quadros, jeito) }
}

impl Ficha {
    const fn bate(self, quadro: f32) -> Ficha {
        Ficha { batida: Some(quadro), ..self }
    }
    const fn com(self, ferramenta: Ferramenta) -> Ficha {
        Ficha { ferramenta, ..self }
    }
    const fn anda(self, passo: f32) -> Ficha {
        Ficha { passo, ..self }
    }
    const fn solto(self) -> Ficha {
        Ficha { solto: true, ..self }
    }
}

const fn ficha(g: Gesto) -> Ficha {
    use Ferramenta::*;
    match g {
        Gesto::Parado => volta(96.0, vida::parado),
        Gesto::Andar => volta(8.0, marcha::andar).anda(marcha::ANDAR).bate(1.0).solto(),
        Gesto::Correr => volta(6.0, marcha::correr).anda(marcha::CORRER).bate(1.0).solto(),
        Gesto::Carregar => volta(8.0, marcha::carregar).anda(marcha::CARREGAR).bate(1.0).solto(),
        Gesto::Descarregar => uma_vez(13.0, servico::descarregar).bate(9.0),
        Gesto::Furtivo => volta(12.0, marcha::furtivo).anda(marcha::FURTIVO).bate(1.0).solto(),
        Gesto::Escalar => volta(4.0, marcha::escalar).bate(1.0),
        Gesto::Cortar => volta(18.0, servico::cortar).bate(13.0).com(Machado),
        Gesto::Serrar => volta(12.0, servico::serrar).bate(1.0).com(Serrote),
        Gesto::Regar => volta(36.0, servico::regar).com(Regador),
        Gesto::Cavucar => volta(16.0, servico::cavucar).bate(1.0),
        Gesto::Colher => volta(24.0, servico::colher).bate(9.0),
        Gesto::Mexer => volta(24.0, servico::mexer).com(Concha),
        Gesto::Rezar => volta(48.0, servico::rezar),
        Gesto::Costurar => volta(24.0, servico::costurar).bate(3.0).com(Agulha),
        Gesto::Construir => volta(9.0, servico::construir).bate(5.0).com(Martelo),
        Gesto::Vigiar => volta(72.0, servico::vigiar).com(Luneta),
        Gesto::Atirar => uma_vez(15.0, servico::atirar).bate(11.0),
        Gesto::Puxar => volta(16.0, servico::puxar).bate(8.0),
        Gesto::Bocejar => uma_vez(16.8, sono::bocejar).bate(5.0),
        Gesto::Deitar => uma_vez(14.4, sono::deitar).bate(6.0),
        Gesto::Dormir => volta(42.0, sono::dormir).bate(4.0),
        Gesto::DormirSentado => volta(72.0, sono::dormir_sentado).bate(50.0),
        Gesto::DormirEmPe => volta(48.0, sono::dormir_em_pe).bate(18.0).com(Enxada),
        Gesto::Espreguicar => uma_vez(24.0, sono::espreguicar).bate(18.0),
        Gesto::Acordar => uma_vez(7.2, sono::acordar).bate(5.0),
        Gesto::Fingir => volta(12.0, servico::fingir).com(Martelo),
        Gesto::Espiar => volta(48.0, vida::espiar),
        Gesto::Conversar => volta(48.0, vida::conversar),
        Gesto::Admirar => volta(48.0, vida::admirar),
        Gesto::Birra => volta(48.0, vida::birra).bate(40.0),
        Gesto::Pendurado => volta(16.0, vida::pendurado),
        Gesto::Voar => volta(6.0, vida::voar).solto(),
        Gesto::Tombo => uma_vez(10.8, vida::tombo).bate(1.0),
        Gesto::Levantar => uma_vez(18.0, vida::levantar).bate(10.0),
        Gesto::Comemorar => volta(9.0, vida::comemorar).bate(6.0).solto(),
        Gesto::Assustado => uma_vez(10.0, vida::assustado).bate(1.0),
        Gesto::Tremer => volta(12.0, vida::tremer).solto(),
        Gesto::Esconder => volta(48.0, vida::esconder),
        Gesto::Comer => volta(24.0, vida::comer).bate(10.0).com(Concha),
        Gesto::Sentar => volta(36.0, vida::sentar).solto(),
        Gesto::Dancar => volta(48.0, vida::dancar).bate(6.0).solto(),
        Gesto::Acenar => volta(12.0, vida::acenar).solto(),
        Gesto::Despedir => uma_vez(60.0, sono::despedir),
        Gesto::Tchau => uma_vez(24.0, vida::tchau),
        Gesto::Amarrar => volta(16.0, castigo::amarrar),
        Gesto::Surrar => volta(14.0, castigo::surrar).bate(8.0).com(Vassoura),
        Gesto::Encharcar => volta(22.0, castigo::encharcar).bate(10.0).com(Galao),
        Gesto::Amarrado => volta(36.0, castigo::amarrado),
        Gesto::Apanhar => uma_vez(7.0, castigo::apanhar),
        Gesto::Varrer => volta(13.0, servico::varrer).bate(2.0).com(Vassoura),
    }
}

/// Segundo de `Descarregar` em que a carga sai das mãos.
pub const SOLTA: f32 = servico::SOLTA / QPS;
/// Velocidade de `Escalar`, em u/s: dois degraus por volta.
pub const SUBIDA: f32 = marcha::DEGRAUS * QPS / 4.0;

/// Segundos de uma volta, ou da ação inteira.
pub fn duracao(g: Gesto) -> f32 {
    ficha(g).quadros / QPS
}
/// Repete, ou acontece uma vez e segura a última pose.
pub fn repete(g: Gesto) -> bool {
    ficha(g).repete
}
/// u andados por volta, para o pé não escorregar: mostre a pose de `andado / passo(g) * duracao(g)`. 0 em
/// quem não anda. Com 12 poses por segundo, o passo se lê até umas `3 * passo(g)` u/s, quatro poses por
/// volta; mais depressa que isso vira borrão.
pub fn passo(g: Gesto) -> f32 {
    ficha(g).passo
}
/// Em que segundo da volta o machado bate, o martelo acerta, o pé pousa: som e poeira vão aí.
///
/// O segundo da volta é `t % duracao(g)`. Entre os gestos com batida, só nos que a vila faz em bando
/// (Andar, Correr, Carregar, Furtivo, Comemorar, Dancar) a fase adianta o ciclo, em quadros inteiros:
/// `(t + (fase * duracao(g) * 12).floor() / 12) % duracao(g)`. Quem anda pousa o outro pé meia volta
/// depois; quem dança bate a cada 0,5 s.
pub fn batida(g: Gesto) -> Option<f32> {
    ficha(g).batida.map(|q| q / QPS)
}
pub fn ferramenta(g: Gesto) -> Ferramenta {
    ficha(g).ferramenta
}

/// A pose do gesto `g`, `t` segundos depois de começar, no corpo de medidas `rep`.
pub fn pose(g: Gesto, t: f32, rep: &Repouso, a: &Ator) -> Pose {
    jeito(g, t, rep, a).montar(rep)
}

fn jeito(g: Gesto, t: f32, rep: &Repouso, a: &Ator) -> Jeito {
    let f = ficha(g);
    let a = Ator { fase: a.fase.rem_euclid(1.0), cansaco: a.cansaco.clamp(0.0, 1.0), velho: a.velho.clamp(0.0, 1.0), peso: a.peso.clamp(0.5, 2.0) };
    // A fase anda de quadro em quadro: as poses-chave continuam caindo no passo do jogo.
    let t = t.max(0.0) + if f.solto { (a.fase * f.quadros).floor() / QPS } else { 0.0 };
    let voltas = if f.repete { t * QPS / f.quadros } else { 0.0 };
    let quadril = rep[Osso::Quadril as usize].y;
    let c = Instante {
        q: if f.repete { voltas.fract() * f.quadros } else { (t * QPS).min(f.quadros) },
        fim: f.quadros,
        volta: voltas as u32,
        a,
        perna: quadril / 0.28,
        tronco: (rep[Osso::Cabeca as usize].y - quadril) / 0.40,
    };
    let mut j = (f.jeito)(&c).postura(&a);
    if f.repete {
        let k = ritmo::pisca(t, f.quadros / QPS, a.fase);
        j.olho = j.olho.map(|o| o.max(k));
    }
    j
}
