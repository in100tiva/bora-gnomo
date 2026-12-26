//! O que os gnomos resmungam. Frase curta, de uma piada só.
use crate::gente::Jeito;
use crate::{Humor, Recurso, Tipo};
use forja::ruido::Dado;

/// "a, b e c".
pub fn juntar(v: &[String]) -> String {
    match v {
        [] => String::new(),
        [so] => so.clone(),
        [ini @ .., fim] => format!("{} e {fim}", ini.join(", ")),
    }
}
/// Põe o plural só quando precisa: "1 morador", "3 moradores".
pub fn conta(n: u32, um: &str, varios: &str) -> String {
    format!("{n} {}", if n == 1 { um } else { varios })
}
/// "6 de lenha", "1 cogumelo".
pub fn porcao(r: Recurso, n: u32) -> String {
    match r {
        Recurso::Cogumelo => conta(n, "cogumelo", "cogumelos"),
        Recurso::Vagalume => conta(n, "vaga-lume", "vaga-lumes"),
        _ => format!("{n} de {}", r.nome().to_lowercase()),
    }
}
/// "3 de lenha e 1 cogumelo". Vazio quando não há nada.
pub fn porcoes(q: &[u32; 5]) -> String {
    juntar(&Recurso::TODOS.into_iter().filter(|r| q[*r as usize] > 0).map(|r| porcao(r, q[r as usize])).collect::<Vec<_>>())
}
/// O que falta juntar, com o verbo certo: "Falta 1 de lenha", "Faltam 6 de lenha e 1 cogumelo". Vazio quando
/// não falta nada.
pub fn falta(custo: &[u32; 5], tem: &[u32; 5]) -> String {
    let q: [u32; 5] = std::array::from_fn(|k| custo[k].saturating_sub(tem[k]));
    match q.iter().sum() {
        0 => String::new(),
        1 => format!("Falta {}", porcoes(&q)),
        _ => format!("Faltam {}", porcoes(&q)),
    }
}

/// O que a crônica conta da primeira obra de cada tipo, com o nome de quem terminou.
pub fn da_obra(t: Tipo, quem: &str) -> String {
    match t {
        Tipo::Lampiao => format!("O lampião está de pé. {quem} já reclamou da claridade."),
        Tipo::CasaCogumelo => format!("A casa-cogumelo ficou pronta. {quem} estreou a cama antes de guardar o martelo."),
        Tipo::Estilingue => format!("{quem} testou o estilingue com um cogumelo. Acertou o telhado errado."),
        Tipo::Sineta => format!("{quem} pendurou a sineta. Desde então, ninguém fala com {quem}."),
        Tipo::Banquinho => format!("O banquinho ficou pronto. {quem} jura que só sentou para testar."),
        Tipo::Cama => format!("{quem} montou a cama de estojo e testou até o dia seguinte."),
        Tipo::Canteiro => format!("Tem mais uma lata de cogumelo na vila. {quem} já provou, em nome de todos."),
        Tipo::Moinho => format!("{quem} deu a primeira corda no moinho e passou a tarde olhando."),
        Tipo::Cesto => format!("O cesto ficou pronto. {quem} entrou para ver se cabia um gnomo. Cabe."),
        Tipo::Catapulta => format!("A catapulta ficou pronta. Pediram um voluntário e {quem} mudou de assunto."),
        Tipo::Mirante => format!("{quem} subiu no mirante, viu a vila inteira dormindo e desceu com inveja."),
        Tipo::Caixinha => format!("{quem} deu corda na caixinha de música. Metade da vila dormiu no segundo compasso."),
        Tipo::Relogio => format!("O relógio está de pé. {quem} acertou os ponteiros para mais tarde."),
        Tipo::Bola => format!("A bola acendeu sozinha. {quem} não sabe explicar e não pretende tentar."),
        Tipo::Barril => format!("O barril novo ficou pronto e {quem} sumiu. Ninguém ligou uma coisa à outra."),
        Tipo::Predio => format!("O predinho está de pé. {quem} já bateu no teto do vizinho por causa do ronco."),
        _ => format!("{quem} terminou {} {}.", if t.dela() { "a" } else { "o" }, t.nome().to_lowercase()),
    }
}

/// A ocasião da fala.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Vez {
    /// Acordado de um cochilo.
    Acordado,
    /// Cutucado enquanto trabalhava de verdade.
    Injusto,
    /// Pego no flagra da própria mania.
    Flagra,
    /// Cutucado bem na hora do bocejo.
    NaHora,
    /// Começou a fazer corpo mole.
    Mole,
    Birra,
    Pego,
    Jogado,
    Agua,
    PostoNovo,
    SemVaga,
    Bocejo,
    Achado,
    Conversa,
    Chegada,
    Ladrao,
    Fome,
    Barriga,
    Voltou,
    Vespera,
    Adeus,
    Obra,
    Contra,
    ParaVelho,
    /// Cutucado sem ter posto nenhum.
    Atoa,
    /// Batendo no ladrão amarrado.
    Castigo,
    /// Com o galão na mão.
    Gasolina,
    /// Rindo do ladrão que já vai embora.
    Solto,
    /// Correndo da chuva.
    Chuva,
    /// Com a vassoura na mão.
    Neve,
    /// Viu os insetos chegando.
    Inseto,
    /// De saída para a mata, e de volta com a cesta.
    Mata,
    Cesta,
    SopaBoa,
    SopaRuim,
}

type Lista = &'static [&'static str];

fn da_mania(j: Jeito) -> Lista {
    match j {
        Jeito::Dorminhoco => &[
            "Fechei os olhos pra pensar melhor.",
            "Cinco minutinhos. Dos compridos.",
            "Sonhei que trabalhava. Acordei exausto.",
            "O chão me chamou pelo nome.",
            "Travesseiro é qualquer coisa parada.",
        ],
        Jeito::Teimoso => &[
            "Cutuca de novo que eu finco o pé.",
            "Daqui não saio nem puxado por formiga.",
            "Vou. Mas só quando for ideia minha.",
            "Pode empurrar. Já virei toco.",
            "Não é preguiça. É princípio.",
        ],
        Jeito::Fingido => &[
            "Estou vendo se o martelo martela.",
            "Esse suor é de concentração.",
            "Já terminei a parte de começar.",
            "Quase quebrei essa lenha com o olhar.",
            "Trabalho invisível também cansa.",
        ],
        Jeito::Fujao => &[
            "Fui ali. Se demorar, é longe.",
            "Não fugi. Fui embora devagarinho.",
            "Volto antes de você notar. Notou?",
            "A mata pediu minha opinião.",
            "Só vou ver se o mato ainda é verde.",
        ],
        Jeito::Tagarela => &[
            "Nem te conto. Senta que eu conto.",
            "Falo trabalhando. Só falta a segunda parte.",
            "Resumindo: tudo começou com meu avô.",
            "Psiu, deixa eu acabar essa história.",
            "Você soube da minhoca do vizinho?",
        ],
        Jeito::Caprichoso => &[
            "Ficou quase bom. Vou começar do zero.",
            "Esse prego está meio triste.",
            "Não encosta! A cola está pensando.",
            "Perfeito. Agora só falta refazer.",
            "Um tiquinho pra esquerda. Não, pra outra.",
        ],
        Jeito::DoContra => &[
            "Mandou dormir? Agora vou martelar.",
            "Descansar cansa.",
            "Se é pra ir, eu fico.",
            "Boa noite pra você. Bom dia pra mim.",
            "Concordo. Por isso vou fazer o contrário.",
        ],
        Jeito::Medroso => &[
            "Ouviu isso? Era eu? Que susto.",
            "Só entrei pra conferir o barril.",
            "Não é medo. É pressa parada.",
            "Tem um barulho morando ali.",
            "Eu seguro a lanterna. De longe.",
        ],
    }
}

fn da_vez(v: Vez) -> (Lista, Humor) {
    match v {
        Vez::Acordado => (&["Hã? Quem? Lenha!", "Eu tava só piscando devagar.", "Já é amanhã?", "Tava quase no fim do sonho!", "Bom dia. Que dia é?", "Ai! Unha gelada!"], Humor::Sonolento),
        Vez::Injusto => (&["Ei! Agora eu tava trabalhando!", "Justo na hora que eu ia bem.", "Você viu? Eu tava fazendo!", "Assim eu perco a conta!", "Cutuca o outro!"], Humor::Bravo),
        Vez::Flagra => (&["Tá bom, tá bom, tô indo.", "Você viu? Então tá.", "Era ensaio!", "Pronto, acabou o teatro."], Humor::Assustado),
        Vez::NaHora => (&["Nem deu tempo de abrir a boca!", "Engoli o bocejo.", "Tá, mais um pouquinho.", "Como você sabia?"], Humor::Neutro),
        Vez::Mole => (&[""], Humor::Sonolento),
        Vez::Birra => (&["Agora também não vou!", "Chega de dedo!", "Conta até cem. Eu espero.", "Três cutucões? Greve!", "Hunf."], Humor::Bravo),
        Vez::Pego => (&["Opa opa opa!", "Meu gorro! Cuidado com o gorro!", "Que vista bonita. Me desce.", "Eu sei andar, sabia?", "Tô voando ou é fome?"], Humor::Assustado),
        Vez::Jogado => (&["Aaaaaah!", "De novo! De novo!", "Isso não tava no combinado!", "Vi minha casa lá de cima.", "Pousei. Eu acho."], Humor::Assustado),
        Vez::Agua => (&["Tá gelada!", "Banho não era hoje!", "Agora tô acordado. E molhado."], Humor::Bravo),
        Vez::PostoNovo => (&["Aqui? Tá. Mas devagar.", "Onde é que senta?", "Isso eu sei fazer. Mais ou menos.", "Tá bom, mas eu escolho a música.", "Emprego novo, sono antigo."], Humor::Neutro),
        Vez::SemVaga => (&["Já tem gente aqui. Que pena!", "Lotado! Volto pra cama?"], Humor::Feliz),
        Vez::Bocejo => (&["Uaaaah…", "Aaah… que canseira…", "Uuuh… pesou o olho…"], Humor::Sonolento),
        Vez::Achado => (&["Como você me achou?", "O barril me entregou.", "Eu tava guardando o lugar!", "Tá bom, tá bom, eu saio."], Humor::Assustado),
        Vez::Conversa => (&["E aí eu falei pra lesma…", "Não acredito! Conta mais!", "Meu primo faz melhor. Dormindo.", "Você viu o tamanho da minhoca?", "Dizem que o Dedo não dorme.", "Trabalho? Já ouvi falar."], Humor::Feliz),
        Vez::Chegada => (&["Ouvi dizer que aqui tem soneca.", "É aqui que é a vila? Onde deito?", "Trouxe minha preguiça. Cabe?", "Cheguei! Já posso descansar?"], Humor::Feliz),
        Vez::Ladrao => (&["Meia! Meia andando!", "Levaram! Levaram!", "Acode, Dedo!", "Tem chulé se mexendo ali!"], Humor::Assustado),
        Vez::Fome => (&["Cadê meu cogumelo?", "Minha barriga tá cantando.", "Hoje o café foi vento."], Humor::Triste),
        Vez::Barriga => (&["Barriga cheia, olho pesado.", "Mais um e eu rolo.", "Isso sim é trabalho bom."], Humor::Feliz),
        Vez::Voltou => (&["Voltei! Olha o que eu achei!", "Sentiu falta? Trouxe um negócio.", "A mata mandou lembrança."], Humor::Feliz),
        Vez::Vespera => (&["Amanhã vou dormir até mais tarde.", "Escolhe um cantinho bonito pra mim.", "Já cochilei quase tudo que eu queria."], Humor::Neutro),
        Vez::Adeus => (&["Me leva pro meu canto?", "Hoje o cochilo é dos bons."], Humor::Neutro),
        Vez::Obra => (&["Ficou torto. Ficou ótimo.", "Fui eu que bati aquele prego.", "Pronto! Quem limpa?"], Humor::Feliz),
        Vez::Contra => (&["Cama? Então vou trabalhar!", "Dormir agora? Nem pensar.", "Tira essa cama daqui. Cadê a lenha?"], Humor::Bravo),
        Vez::Atoa => (&["Que foi? Eu nem fiz nada.", "Tô à toa. Me dá um posto?", "Oi, Dedo.", "Nem comecei e já tô errado?"], Humor::Neutro),
        Vez::ParaVelho => (&["No meu tempo a gente dormia melhor.", "Acorda, menino, que o sono é meu.", "Já vi três rios e uma lesma apressada."], Humor::Neutro),
        Vez::Castigo => (&["Essa é pela minha lenha!", "Quem mandou mexer na vila?", "Bate que sai poeira!", "Meia se lava é assim!", "Me acordou, agora aguenta!", "Isso sim é serviço bom."], Humor::Bravo),
        Vez::Gasolina => (&["Comum ou aditivada?", "Completa o tanque dele!", "Banho de gasolina, por conta da casa!", "Ninguém risca fósforo, hein?"], Humor::Feliz),
        Vez::Solto => (&["Volta sempre, freguês!", "Vai secar lá no varal!", "Conta pro bando como foi!", "Tá limpinho. Pode ir."], Humor::Feliz),
        Vez::Chuva => (&["Choveu. Que pena. Vou deitar.", "Meu gorro encolhe na chuva!", "Trabalho molhado não conta."], Humor::Feliz),
        Vez::Neve => (&["Quem derrubou o céu? Derruba mais!", "Guardei uma bola no gorro. É surpresa.", "Varro hoje, amanhã tem de novo."], Humor::Feliz),
        Vez::Inseto => (&["Bicho! Bicho de seis patas!", "Dedo, tem visita sem convite!", "Eles trouxeram a família!"], Humor::Assustado),
        Vez::Mata => (&["Se eu não voltar, a rede é minha.", "Vou. Mas vou cheirando tudo.", "Fico com o que cair no bolso."], Humor::Neutro),
        Vez::Cesta => (&["Olha o que eu achei! Provei um.", "Tá fresco. Mordi só pra conferir.", "Trouxe dois. Eram três."], Humor::Feliz),
        Vez::SopaBoa => (&["Repete!", "Essa a gente anota.", "Desceu até o dedão do pé."], Humor::Feliz),
        Vez::SopaRuim => (&["Quem cozinhou? Eu? Mentira.", "Meu nariz foi embora.", "Isso é sopa ou é castigo?"], Humor::Triste),
    }
}

/// Sorteia uma frase para a ocasião; algumas mudam com a mania.
pub fn escolher(j: Jeito, v: Vez, d: &mut Dado) -> (&'static str, Humor) {
    let (geral, humor) = da_vez(v);
    let da_casa = match v {
        Vez::Mole => true,
        Vez::Flagra | Vez::Achado | Vez::PostoNovo => d.chance(0.45),
        _ => false,
    };
    if da_casa {
        let h = match j {
            Jeito::Teimoso | Jeito::DoContra => Humor::Bravo,
            Jeito::Medroso => Humor::Assustado,
            Jeito::Dorminhoco => Humor::Sonolento,
            _ => Humor::Neutro,
        };
        (d.escolhe(da_mania(j)), h)
    } else {
        (d.escolhe(geral), humor)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn frases_cabem_no_balao() {
        for j in Jeito::TODOS {
            for f in da_mania(j) {
                assert!(f.chars().count() <= 48, "comprida demais: {f}");
            }
        }
        let mut d = Dado::novo(1);
        let novas = [Vez::Chuva, Vez::Neve, Vez::Inseto, Vez::Mata, Vez::Cesta, Vez::SopaBoa, Vez::SopaRuim];
        for f in [Vez::Castigo, Vez::Gasolina, Vez::Solto].iter().chain(&novas).flat_map(|v| da_vez(*v).0) {
            assert!(f.chars().count() <= 48, "comprida demais: {f}");
        }
        for v in [Vez::Acordado, Vez::Injusto, Vez::Birra, Vez::Pego, Vez::Conversa, Vez::Mole, Vez::Vespera] {
            assert!(!escolher(Jeito::Fujao, v, &mut d).0.is_empty());
        }
    }
}
