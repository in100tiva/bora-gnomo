//! Frases tiradas do mundo: o que cada um está fazendo, como está cada lugar, quem vem de noite.
//! Nada aqui entrega o que o jogador ainda não descobriu.
use forja::ruido::Dado;
pub use simula::falas::{conta, falta, juntar, porcao};
use simula::ladrao::{QUATRO_MEIAS, planejar};
use simula::mapa::LADOS;
use simula::obra::MORDIDO;
use glam::Vec2;
use simula::{Ato, Bonus, Bote, Fazer, Gnomo, Inseto, Ladrao, Lugar, Meia, Motivo, Mundo, Parte, Praga, Recurso, Tempo, Tipo, Trama};

/// Segundos para ler uma frase sem pressa.
pub fn leitura(s: &str) -> f32 {
    2.2 + 0.045 * s.chars().count() as f32
}

/// "no lenheiro", "na bota velha".
pub fn no(t: Tipo) -> String {
    format!("{} {}", if t.dela() { "na" } else { "no" }, t.nome().to_lowercase())
}
fn o(t: Tipo) -> String {
    format!("{} {}", if t.dela() { "a" } else { "o" }, t.nome().to_lowercase())
}
/// O que a turma faz na obra: erguer do zero, consertar o que quebrou, remendar uma mordida ou melhorar o que está de pé.
fn verbo(l: &Lugar) -> (&'static str, &'static str) {
    match (l.obra < 1.0, l.quebrado()) {
        (true, _) => ("erguer", "Erguendo"),
        (_, true) => ("consertar", "Consertando"),
        _ if l.conserto.is_some() => ("remendar", "Remendando"),
        _ => ("melhorar", "Melhorando"),
    }
}
pub fn segundos(s: f32) -> String {
    let s = s.ceil() as u32;
    if s > 90 { format!("{} min", (s + 30) / 60) } else { format!("{s} s") }
}

fn servico(m: &Mundo, g: &Gnomo) -> String {
    match g.posto.and_then(|p| m.lugar(p.lugar)).map(|l| l.tipo) {
        Some(Tipo::Lenheiro) => "Cortando lenha".into(),
        Some(Tipo::Canteiro) => "Colhendo cogumelo".into(),
        Some(Tipo::Toca) => "Revirando a toca".into(),
        Some(Tipo::Pedra) => "Lustrando a pedra das runas".into(),
        Some(Tipo::Banquinho) => "De olho em quem cochila".into(),
        Some(t) => format!("Trabalhando {}", no(t)),
        None => "Trabalhando".into(),
    }
}

pub fn fazendo(m: &Mundo, g: &Gnomo) -> String {
    let lugar = |id: u32| m.lugar(id).map(|l| l.tipo);
    match g.fazer {
        Fazer::Andar(Motivo::Entrega(_)) if !g.cesta.is_empty() => "Voltando da mata de cesta cheia".into(),
        Fazer::Parado if m.costurando(g) => "Remendando um gorro".into(),
        Fazer::Parado => "À toa".into(),
        Fazer::Andar(q) => match q {
            Motivo::Posto => "A caminho do posto".into(),
            Motivo::Entrega(_) => match g.carga {
                Some((r, n)) => format!("Levando {} para o galpão", porcao(r, n)),
                None => "Indo para o galpão".into(),
            },
            Motivo::Cama(_) | Motivo::Casa => "Indo deitar".into(),
            Motivo::Conversa(_) => "Procurando conversa".into(),
            Motivo::Mesa => "Indo comer".into(),
            Motivo::Fogueira => "Indo para a fogueira".into(),
            Motivo::Obra(id) => m.lugar(id).map_or("A caminho da obra".into(), |l| format!("Indo {} {}", verbo(l).0, o(l.tipo))),
            Motivo::Mata(k) => format!("Indo catar tempero, pelo {}", LADOS[k.min(3)].0),
            Motivo::Abrigo => "Correndo da chuva".into(),
            Motivo::Neve(_) => "Indo buscar a vassoura".into(),
            Motivo::Panela => "Indo mexer a sopa".into(),
            Motivo::Esconder(_) | Motivo::Passeio => "Andando por aí".into(),
            Motivo::Fuga => "De saída para a mata".into(),
            Motivo::Chegada => "Chegando de mudança".into(),
            Motivo::Despedida => "A caminho do último cochilo".into(),
            Motivo::Castigo(_) => "Indo bater no ladrão".into(),
        },
        Fazer::Trabalhar => servico(m, g),
        // Quem ainda não descobriu a mania lê o que a cena finge.
        Fazer::Fingir if g.revelado => "Fazendo teatro de trabalho".into(),
        Fazer::Fingir => servico(m, g),
        Fazer::Vigiar => "De vigia".into(),
        Fazer::Descarregar(_) => "Descarregando no galpão".into(),
        Fazer::Construir(id) => m.lugar(id).map_or("Na obra".into(), |l| format!("{} {}", verbo(l).1, o(l.tipo))),
        Fazer::Buscar(_) => "Na mata, catando tempero".into(),
        Fazer::Varrer(id) => lugar(id).map_or("Varrendo a neve".into(), |t| format!("Varrendo a neve {}", no(t))),
        Fazer::Mexer => "Mexendo a sopa".into(),
        Fazer::Bocejar => "Bocejando. Vai parar já, já".into(),
        Fazer::Cochilar => "Cochilando".into(),
        Fazer::Espreguicar => "Se espreguiçando".into(),
        Fazer::Empacar => "Fincou o pé e não sai".into(),
        Fazer::Esconder(_) => "Sumiu de vista".into(),
        Fazer::Conversar(id) => m.gnomo(id).map_or("De conversa".into(), |q| format!("De conversa com {}", q.nome)),
        Fazer::Admirar => "Admirando a própria obra".into(),
        Fazer::Birra => "Fazendo birra".into(),
        Fazer::Comer => "Comendo".into(),
        Fazer::Sentar => "Na roda da fogueira".into(),
        Fazer::Comemorar => "Comemorando".into(),
        Fazer::Assustar => "Levou um susto".into(),
        Fazer::Acordar => "Acordando".into(),
        Fazer::Mao => if g.dormindo { "Na sua mão, dormindo" } else { "Na sua mão" }.into(),
        Fazer::Voar => "No ar".into(),
        Fazer::Tombo => "De cara no chão".into(),
        Fazer::Dormir(Some(c)) => lugar(c).map_or("Dormindo".into(), |t| format!("Dormindo {}", no(t))),
        Fazer::Dormir(None) => "Dormindo no relento".into(),
        Fazer::Fora => "Sumiu na mata".into(),
        Fazer::Levado(_) => "O bando levou no barril".into(),
        Fazer::Despedir => "No último cochilo".into(),
        Fazer::Castigar(id) => match m.ladroes.iter().find(|l| l.id == id).and_then(|l| Some((l, l.ato()?.0))) {
            None => "De olho no ladrão caído",
            Some((_, Ato::Amarrar)) => "Amarrando o ladrão",
            Some((_, Ato::Bater)) => "Batendo no ladrão",
            Some((l, Ato::Gasolina)) if m.do_galao(l) == Some(g.id) => "Jogando gasolina no ladrão",
            Some(_) => "Rindo do ladrão",
        }
        .into(),
    }
}

/// Disposição em palavras, sem gênero, para ler depois de "Humor:".
pub fn humor(d: f32) -> &'static str {
    match d {
        d if d < 2.0 => "de mal com a vida",
        d if d < 4.0 => "sem ânimo",
        d if d < 6.5 => "vai levando",
        d if d < 8.5 => "bom",
        _ => "nas nuvens",
    }
}

/// Quem trabalha (ou vigia) neste lugar.
pub fn turma(m: &Mundo, l: &Lugar) -> Vec<String> {
    m.gnomos.iter().filter(|g| g.posto.is_some_and(|p| p.lugar == l.id)).map(|g| g.nome.clone()).collect()
}
fn deitado<'a>(m: &'a Mundo, l: &Lugar) -> Option<&'a Gnomo> {
    m.gnomos.iter().find(|g| g.cama == Some(l.id) && matches!(g.fazer, Fazer::Cochilar | Fazer::Dormir(_)))
}

/// Como o lugar está agora.
pub fn estado(m: &Mundo, l: &Lugar) -> String {
    let genero = |o: &'static str, a: &'static str| if l.tipo.dela() { a } else { o };
    if let Some(f) = l.em_obra() {
        let n = m.gnomos.iter().filter(|g| g.fazer == Fazer::Construir(l.id)).count() as u32;
        let quanto = (f * 100.0) as u32;
        let que = match verbo(l).0 {
            "erguer" => format!("{quanto}% pront{}", genero("o", "a")),
            "consertar" => format!("Conserto {quanto}% feito"),
            "remendar" if n == 0 => {
                let perde = if l.tipo.rende().is_some() || l.tipo == Tipo::Moinho { format!(" Rende {:.0}% menos.", MORDIDO * 100.0) } else { String::new() };
                return format!("Mordid{} de besouro.{perde} Quem estiver à toa remenda.", genero("o", "a"));
            }
            "remendar" => format!("Remendo {quanto}% feito"),
            _ => format!("Melhoria {quanto}% feita"),
        };
        return if n == 0 { format!("{que}. Obra quase parada, falta gente.") } else { format!("{que}, {} na obra.", conta(n, "gnomo", "gnomos")) };
    }
    if l.quebrado() {
        return format!("Quebrad{}. Para de funcionar até alguém consertar.", genero("o", "a"));
    }
    if l.mordido() {
        return "Um besouro está roendo. Três petelecos e ele larga.".into();
    }
    if l.neve > 0.5 {
        return format!("Atolad{} na neve. Alguém precisa varrer.", genero("o", "a"));
    }
    if l.tipo.vagas() > 0 {
        let quem = turma(m, l);
        let vigia = if l.tipo.vigia() { "de vigia" } else { "no posto" };
        return match quem.len() {
            0 => "Ninguém no posto.".into(),
            n if n < l.tipo.vagas() as usize => format!("{} {vigia}. Cabe mais um.", juntar(&quem)),
            _ => format!("{} {vigia}. Sem vaga.", juntar(&quem)),
        };
    }
    match l.tipo {
        Tipo::Fogueira => "Aqui a vila come, conversa e enrola.".into(),
        t if t.casa() => format!("{}{}.", conta(l.camas() as u32, "cama", "camas"), if l.aceso { ", com a luz acesa" } else { "" }),
        Tipo::Galpao => "Guarda tudo que a vila junta. É para cá que o bando vem.".into(),
        Tipo::Rede | Tipo::Cama => deitado(m, l).map_or("Cochilo aqui rende metade a mais.".into(), |g| format!("{} cochila aqui.", g.nome)),
        Tipo::Ponte => "Régua velha por cima do riacho.".into(),
        Tipo::Barril | Tipo::BarrilDeitado | Tipo::Moita => "Cabe um gnomo sem vontade.".into(),
        Tipo::Lampiao => match (l.aceso, m.parte) {
            (true, _) => "Aceso.".into(),
            (_, Parte::Noite) => "Apagado.".into(),
            _ => "Acende de noite, com um vaga-lume.".into(),
        },
        Tipo::Sineta if l.conta > 0.0 => format!("Ainda balança. Espere {}.", segundos(l.conta)),
        Tipo::Sineta => "Parada, pronta para tocar.".into(),
        Tipo::Moinho if l.conta > 0.0 => format!("Com corda para {}.", segundos(l.conta)),
        Tipo::Moinho => "Sem corda.".into(),
        Tipo::CogumeloLuz => format!("Nasceu onde {} deu o último cochilo.", l.de),
        Tipo::Espantalho if l.conta <= 0.0 => "Todo torto. Assim não assusta ninguém.".into(),
        Tipo::Espantalho => format!("Ainda assusta {}.", conta(l.conta as u32, "inseto", "insetos")),
        t => t.ficha().map_or(String::new(), |f| f.linha.into()),
    }
}

/// O que dá para fazer com este lugar, em poucas palavras. Vazio quando não há nada.
pub fn uso(m: &Mundo, l: &Lugar) -> &'static str {
    if l.em_obra().is_some() {
        return "Solte alguém aqui para ajudar.";
    }
    if l.quebrado() {
        return "Clique para mandar consertar.";
    }
    match l.tipo {
        Tipo::Fogueira => "Clique abre a panela.",
        Tipo::Espantalho if l.conta <= 0.0 => "Clique arruma o espantalho.",
        t if t.esconde() => "Clique para espiar dentro.",
        Tipo::Sineta if l.conta <= 0.0 => "Clique toca e acorda quem está em volta.",
        Tipo::Moinho => "Clique dá corda.",
        t if t.macio() && deitado(m, l).is_none() => "Solte alguém aqui para cochilar.",
        t if turma(m, l).len() < t.vagas() as usize => "Solte alguém aqui e ele assume.",
        _ => "",
    }
}

/// O que acontece se a mão soltar `g` aqui.
pub fn soltar(m: &Mundo, g: &Gnomo, l: Option<&Lugar>) -> String {
    if m.partida == Some(g.id) && m.parte == Parte::Tarde {
        return "O último cochilo pode ser aqui.".into();
    }
    let Some(l) = l else {
        return match m.beira_da_mata(g.p) {
            Some(k) if m.parte != Parte::Noite => format!("Entra na mata pelo {} e volta com tempero para a sopa.", LADOS[k].0),
            _ if g.dormindo => "Continua dormindo no chão.".into(),
            _ => "Fica por aqui mesmo.".into(),
        };
    };
    if l.em_obra().is_some() {
        return format!("Ajuda a {} {}.", verbo(l).0, o(l.tipo));
    }
    if l.quebrado() {
        return "Está quebrado. Mande consertar primeiro.".into();
    }
    if l.tipo.macio() {
        return if deitado(m, l).is_some() { "Já tem alguém deitado.".into() } else { format!("Cochila {}.", no(l.tipo)) };
    }
    let meu = g.posto.is_some_and(|p| p.lugar == l.id);
    if l.tipo == Tipo::Catapulta && m.parte < Parte::Noite && l.conta <= 0.0 && !meu && g.posto.and_then(|p| m.lugar(p.lugar)).is_some_and(|q| q.tipo.rende().is_some()) {
        return "Vai voando para o posto.".into();
    }
    match l.tipo.vagas() as usize {
        0 => "Fica por aqui mesmo.".into(),
        n if !meu && turma(m, l).len() >= n => "Sem vaga aqui.".into(),
        _ if l.tipo.vigia() => format!("Fica de vigia {}.", no(l.tipo)),
        _ => format!("Trabalha {}.", no(l.tipo)),
    }
}

pub fn ladrao(l: &Ladrao) -> &'static str {
    match l.fazer {
        Trama::Espiar => "Só espia. Volta outra noite.",
        Trama::Fugir if l.molhado > 0.0 => "Foge pingando gasolina.",
        Trama::Fugir => "Está fugindo.",
        Trama::Tonto => "Vendo estrelas.",
        Trama::Pego => "Caiu. A turma já vem com a estaca.",
        Trama::Estaca => match l.ato() {
            Some((Ato::Amarrar, _)) => "Vai para a estaca.",
            Some((Ato::Bater, _)) => "Está apanhando. Clique e bata também.",
            Some((Ato::Gasolina, _)) => "Tomando banho de gasolina.",
            _ => "Pingando gasolina.",
        },
        _ => l.meia.truque(),
    }
}

/// "duas Meias-Finas, um Pé-Frio e um Chulé".
fn nomes(meias: impl Iterator<Item = Meia> + Clone) -> String {
    const ATE_DEZ: [&str; 8] = ["três", "quatro", "cinco", "seis", "sete", "oito", "nove", "dez"];
    let v: Vec<String> = Meia::TODAS
        .iter()
        .filter_map(|q| {
            let (um, dois, varios) = match q {
                Meia::Fina => ("uma", "duas", "Meias-Finas"),
                Meia::Meiao => ("um", "dois", "Meiões"),
                Meia::PeFrio => ("um", "dois", "Pés-Frios"),
                Meia::Chule => ("um", "dois", "Chulés"),
            };
            match meias.clone().filter(|m| m == q).count() {
                0 => None,
                1 => Some(format!("{um} {}", q.nome())),
                2 => Some(format!("{dois} {varios}")),
                n => Some(format!("{} {varios}", ATE_DEZ.get(n - 3).map_or(n.to_string(), |s| s.to_string()))),
            }
        })
        .collect();
    juntar(&v)
}
/// Começo de frase: só a primeira letra sobe.
fn frase(s: String) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |a| a.to_uppercase().chain(c).collect())
}

/// O aviso da meia listrada: título e quem é. `None` quando ninguém vem.
pub fn bando(m: &Mundo) -> Option<(String, String)> {
    m.vento_do_bando()?;
    let fila = m.trama.fila.iter().map(|f| f.1);
    let mut lados: Vec<String> = vec![];
    for f in &m.trama.fila {
        let l = format!("pelo {}", LADOS[f.2].0);
        if !lados.contains(&l) {
            lados.push(l);
        }
    }
    if m.parte != Parte::Noite {
        let quem = if m.trama.espia { format!("{}, só para espiar", nomes(fila)) } else { nomes(fila) };
        return Some((format!("Visita hoje {}", juntar(&lados)), frase(quem)));
    }
    // De noite só aparece aqui quem a vila já percebeu. Quem foi pego não dá mais trabalho, nem quando foge da estaca.
    let pegos = m.ladroes.iter().filter(|l| l.coragem <= 0.0).map(|l| l.meia);
    let soltos = m.ladroes.iter().filter(|l| l.coragem > 0.0);
    let vistos = soltos.clone().filter(|l| l.percebido || l.visto > 0.5).map(|l| l.meia);
    let faltam = m.trama.fila.len() as u32;
    let a_caminho = if faltam > 0 { format!("Mais {faltam} a caminho") } else { "Não vem mais ninguém".into() };
    Some(match (vistos.clone().count(), soltos.count()) {
        (0, 0) if pegos.clone().next().is_some() => (format!("A vila pegou: {}", nomes(pegos)), a_caminho),
        (0, 0) => (format!("{} {}", if faltam == 1 { "Vem" } else { "Vêm" }, juntar(&lados)), frase(nomes(fila))),
        (0, _) => ("Algo se mexe no escuro".into(), a_caminho),
        _ => (format!("Na vila: {}", nomes(vistos)), a_caminho),
    })
}

/// Dia em que cada meia aparece pela primeira vez, tirado do próprio plano das noites.
pub fn estreia(q: Meia) -> u32 {
    (1..=QUATRO_MEIAS).find(|d| planejar(*d, false, 0, &mut Dado::novo(0)).fila.iter().any(|f| f.1 == q)).unwrap_or(QUATRO_MEIAS)
}
pub fn conhecida(m: &Mundo, q: Meia) -> bool {
    m.dia > estreia(q) || m.ladroes.iter().any(|l| l.meia == q)
}

/// Quantos vaga-lumes a vila pede ao escurecer: um por lampião, um por casa.
pub fn pede_luz(m: &Mundo) -> u32 {
    [Tipo::Lampiao, Tipo::Bota, Tipo::CasaCogumelo, Tipo::Predio].iter().map(|t| m.prontos(*t)).sum()
}

/// Número com sinal e vírgula: "+0,5".
fn com_sinal(q: f32) -> String {
    let s = format!("{q:+.2}");
    s.trim_end_matches('0').trim_end_matches('.').replace('.', ",").replace('-', "−")
}
/// Um ganho ou uma perda de lugar, em palavras: "+25% Beira do riacho".
pub fn bonus(t: Tipo, b: &Bonus) -> String {
    if t.casa() { format!("{} de humor  {}", com_sinal(b.quanto), b.nome) } else { format!("{}%  {}", com_sinal((b.quanto * 100.0).round()), b.nome) }
}
/// Só o tanto, para a ponta do fio que vai até o vizinho: "+0,25", "−15%".
pub fn so_o_tanto(t: Tipo, quanto: f32) -> String {
    if t.casa() { com_sinal(quanto) } else { com_sinal((quanto * 100.0).round()) + "%" }
}
/// O que os vizinhos ganham ou perdem com uma coisa do tipo `t` posta em `p`: a frase e se é bom. Quem muda igual vai junto.
pub fn em_volta(m: &Mundo, t: Tipo, p: Vec2, menos: Option<u32>) -> Vec<(String, bool)> {
    let mut v: Vec<(Tipo, f32, u32)> = vec![];
    for (id, quanto) in m.quem_ganha(t, p, menos) {
        let Some(tipo) = m.lugar(id).map(|l| l.tipo) else { continue };
        match v.iter_mut().find(|x| x.0 == tipo && (x.1 - quanto).abs() < 0.01) {
            Some(x) => x.2 += 1,
            None => v.push((tipo, quanto, 1)),
        }
    }
    let diz = |(t, quanto, n): (Tipo, f32, u32)| (bonus(t, &Bonus { nome: t.nome(), quanto }) + &if n > 1 { format!(" ({n})") } else { String::new() }, quanto > 0.0);
    v.into_iter().map(diz).collect()
}
/// O que a próxima melhoria muda: o nome da conta, quanto é hoje e quanto passa a ser.
pub fn melhoria(l: &Lugar) -> Vec<(&'static str, String, String)> {
    let n = Lugar { nivel: l.nivel + 1, ..l.clone() };
    if let (Some(a), Some(b)) = (l.rende(), n.rende()) {
        let s = |t: f32| format!("{t:.1}").trim_end_matches(".0").replace('.', ",") + " s";
        return vec![("Por viagem", a.lote.to_string(), b.lote.to_string()), ("Cada carga", s(a.tempo), s(b.tempo))];
    }
    vec![("Camas", l.camas().to_string(), n.camas().to_string())]
}
/// O que sai e o que volta para o estoque quando se desmonta.
pub fn devolve(l: &Lugar) -> &'static str {
    match l.tipo {
        t if t.enfeite() => "Devolve todo o material.",
        _ if l.tem_andar_em_cima() => "Sai o andar de cima, com metade dele de volta.",
        _ => "Devolve metade do material.",
    }
}
/// "Nível 2", "3 andares". Vazio para quem ainda está como nasceu.
pub fn nivel(l: &Lugar) -> String {
    match (l.tipo, l.nivel) {
        (_, 0) => String::new(),
        (Tipo::Predio, n) => format!("{} andares", n + 1),
        (_, n) => format!("Nível {}", n + 1),
    }
}
pub fn inseto(i: &Inseto) -> &'static str {
    match i.fazer {
        Bote::Fugir if i.leva > 0 => "Leva cogumelo nas costas. Um peteleco e ela larga.",
        Bote::Fugir => "Está indo embora.",
        Bote::Tonto => "De pernas para o ar.",
        _ => i.praga.truque(),
    }
}
/// Dia em que a praga aparece pela primeira vez, igual em toda vila.
pub fn estreia_da_praga(q: Praga) -> u32 {
    (1..=10).find(|d| Praga::do_dia(0, *d).is_some_and(|x| x.0 == q)).unwrap_or(10)
}
/// Onde este tipo de coisa vale mais, para quem está escolhendo o lugar. Vazio quando tanto faz.
pub fn gosta(t: Tipo) -> &'static str {
    match t {
        Tipo::Canteiro => "Rende mais na beira do riacho e na sombra, longe do fogo.",
        Tipo::Lenheiro => "Rende mais na beira da mata. Quem mora perto não gosta do barulho.",
        Tipo::Toca => "Rende mais no barranco do riacho.",
        Tipo::Pedra => "Rende mais longe do barulho.",
        Tipo::Estilingue | Tipo::Catapulta => "No alto de um morro alcança mais longe.",
        Tipo::Moinho => "No alto de um morro pega mais vento.",
        Tipo::Sombrinha => "Faz sombra: cogumelo debaixo dela rende mais e não pega neve.",
        Tipo::Pires => "Longe do riacho, molha a lata de cogumelos.",
        Tipo::Espantalho => "Assusta inseto em volta. Guarde com ele o que é de madeira.",
        t if t.casa() => "Quem mora perto de enfeite acorda de bom humor.",
        t if t.enfeite() => "Perto de uma casa, melhora o humor de quem mora nela.",
        _ => "",
    }
}
/// Nome do que a mata deixou na vila.
pub fn da_mata(nome: &str) -> &'static str {
    match nome.split('_').next().unwrap_or(nome) {
        "cerca" => "Cerca de fósforo",
        "banco" => "Banquinho",
        "bolotas" => "Bolotas",
        "casca" => "Casca de ovo",
        "galho" => "Galho caído",
        "mesa" => "Mesa de costura",
        "moita" => "Moita",
        "pedra" => "Pedra",
        "pedras" => "Pedras do rio",
        "pena" => "Pena",
        "pinha" => "Pinha",
        "placa" => "Placa",
        "poste" => "Poste de vela",
        "raiz" => "Raiz em arco",
        "samambaia" => "Samambaia",
        "toco" => "Toco velho",
        "tronco" => "Tronco oco",
        "varal" => "Varal",
        _ => "Coisa da mata",
    }
}
/// O tempo de hoje e o que esperar do de amanhã.
pub fn ceu(m: &Mundo) -> String {
    let hoje = match m.tempo {
        Tempo::Sol => "Dia de sol.",
        Tempo::Chuva => "Chove: o cogumelo cresce mais, a lenha rende menos e ninguém cochila no chão.",
        Tempo::Neve => "Neva: lata descoberta rende menos, posto atolado para até alguém varrer e a fogueira come lenha.",
    };
    // O de amanhã só se sabe de tarde.
    let amanha = match m.amanha {
        _ if m.parte < Parte::Tarde => "",
        Tempo::Sol => " Amanhã, sol.",
        Tempo::Chuva => " Amanhã, chuva.",
        Tempo::Neve => " Amanhã, neve: inseto não sai e dá para fazer boneco.",
    };
    format!("{hoje}{amanha}")
}
/// O que dizer ao lado dos vaga-lumes guardados: a conta desta noite ou, já no escuro, para que servem.
pub fn luz(tem: u32, pede: u32, p: Parte) -> String {
    let conta = |n: u32, um, varios| format!("{} {n}", if n == 1 { um } else { varios });
    match tem.checked_sub(pede) {
        _ if p == Parte::Noite => "para soltar".into(),
        None => conta(pede - tem, "falta", "faltam"),
        Some(0) => "na conta".into(),
        Some(n) => conta(n, "sobra", "sobram"),
    }
}

/// De onde vem e para onde vai cada recurso.
pub fn sobre(m: &Mundo, r: Recurso) -> String {
    match r {
        Recurso::Lenha if m.tempo == Tempo::Neve || (m.amanha == Tempo::Neve && m.parte >= Parte::Tarde) => format!("Vem do lenheiro. Noite de neve come {} na fogueira.", m.estoque_da_neve().0),
        Recurso::Lenha => "Vem do lenheiro. Quase toda obra pede.".into(),
        Recurso::Cogumelo => format!("Cada boca come um no café e outro na janta: {} por dia.", 2 * m.gnomos.len()),
        Recurso::Tralha => "Sai da toca. Prende uma coisa na outra.".into(),
        Recurso::Vagalume => format!("Cochilo de dia rende vaga-lume. Ao escurecer, a vila acende {}.", pede_luz(m)),
        Recurso::Fe => "Vem de pedido atendido, esconderijo achado e ladrão pego. Paga as runas da pedra.".into(),
    }
}
pub fn parte(m: &Mundo) -> &'static str {
    match m.parte {
        Parte::Manha => "A vila levanta, come e procura o posto. Uns procuram mais que outros.",
        Parte::Servico => "Hora de render. Quem cochila agora vira luz de noite.",
        Parte::Tarde => "Os vigias assumem. Repare para onde os gorros apontam.",
        Parte::Noite => "A vila dorme. O bando, não.",
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use simula::Moldes;

    #[test]
    fn lista_e_plural() {
        let v = |s: &[&str]| juntar(&s.iter().map(|x| x.to_string()).collect::<Vec<_>>());
        assert_eq!((v(&[]), v(&["a"]), v(&["a", "b"]), v(&["a", "b", "c"])), ("".into(), "a".into(), "a e b".into(), "a, b e c".into()));
        assert_eq!((conta(1, "cama", "camas"), conta(6, "cama", "camas")), ("1 cama".into(), "6 camas".into()));
        assert_eq!((porcao(Recurso::Lenha, 3), porcao(Recurso::Cogumelo, 1)), ("3 de lenha".into(), "1 cogumelo".into()));
        let todas = [(Meia::Fina, 1), (Meia::Meiao, 2), (Meia::PeFrio, 4), (Meia::Chule, 12)].into_iter().flat_map(|(q, n)| std::iter::repeat_n(q, n));
        assert_eq!(nomes(todas), "uma Meia-Fina, dois Meiões, quatro Pés-Frios e 12 Chulés");
    }

    #[test]
    fn luz_conta_a_noite_que_vem() {
        let de_dia = |tem, pede| luz(tem, pede, Parte::Servico);
        assert_eq!([de_dia(9, 11), de_dia(0, 1), de_dia(4, 4), de_dia(5, 4), de_dia(31, 11)], ["faltam 2", "falta 1", "na conta", "sobra 1", "sobram 20"]);
        assert_eq!(luz(14, 7, Parte::Noite), "para soltar");
    }

    #[test]
    fn meias_estreiam_uma_por_vez_e_o_aviso_soma_as_iguais() {
        let mut dias = Meia::TODAS.map(estreia);
        dias.sort();
        assert!(dias[0] == 1 && dias.windows(2).all(|d| d[0] < d[1]), "{dias:?}");

        let mut m = Mundo::novo(7, Moldes::de_teste());
        assert!(bando(&m).is_none(), "aviso cedo demais");
        m.parte = Parte::Tarde;
        m.trama.espia = false;
        m.trama.fila = vec![(9.0, Meia::Fina, 0), (12.0, Meia::Chule, 2), (15.0, Meia::Fina, 0)];
        assert_eq!(bando(&m), Some(("Visita hoje pelo norte e pelo sul".into(), "Duas Meias-Finas e um Chulé".into())));
        m.trama.fila.clear();
        assert!(bando(&m).is_none());

        // Pego, sai da conta de quem anda solto, e não volta para ela quando foge da estaca.
        (m.parte, m.trama.fila) = (Parte::Noite, vec![(0.0, Meia::Fina, 0)]);
        m.passar(0.1);
        m.cutucar_ladrao(m.ladroes[0].id);
        for fazer in [m.ladroes[0].fazer, Trama::Fugir] {
            m.ladroes[0].fazer = fazer;
            assert_eq!(bando(&m), Some(("A vila pegou: uma Meia-Fina".into(), "Não vem mais ninguém".into())));
        }
    }

    /// A ficha compara o de hoje com o do próximo nível, e o que não muda não aparece.
    #[test]
    fn melhoria_diz_o_antes_e_o_depois() {
        let diz = |t: Tipo, nivel: u8| melhoria(&Lugar { nivel, ..Lugar::novo(900, t, Vec2::ZERO, 0.0) }).into_iter().map(|(a, b, c)| format!("{a} {b}>{c}")).collect::<Vec<_>>();
        assert_eq!(diz(Tipo::Lenheiro, 0), ["Por viagem 3>4", "Cada carga 11 s>8,8 s"]);
        assert_eq!(diz(Tipo::CasaCogumelo, 1), ["Camas 3>4"]);
        assert_eq!(diz(Tipo::Predio, 0), ["Camas 3>6"]);
    }

    /// Do predinho sai um andar por vez, e a pergunta diz isso antes do clique.
    #[test]
    fn a_ficha_diz_o_que_sai_quando_se_desmonta() {
        let diz = |t: Tipo, nivel: u8| devolve(&Lugar { nivel, ..Lugar::novo(900, t, Vec2::ZERO, 0.0) });
        assert!(diz(Tipo::Predio, 1).starts_with("Sai o andar de cima"));
        assert_eq!([diz(Tipo::Predio, 0), diz(Tipo::CasaCogumelo, 2)], ["Devolve metade do material."; 2]);
        assert_eq!(diz(Tipo::Flores, 0), "Devolve todo o material.");
    }

    /// Lugar mordido não é lugar em melhoria: a frase diz o que aconteceu e quem resolve.
    #[test]
    fn mordida_tem_palavra_propria() {
        let m = Mundo::novo(7, Moldes::de_teste());
        let mut l = Lugar { dano: 0.4, conserto: Some(0.0), ..Lugar::novo(900, Tipo::Lenheiro, Vec2::ZERO, 0.0) };
        assert_eq!(estado(&m, &l), "Mordido de besouro. Rende 15% menos. Quem estiver à toa remenda.");
        l.tipo = Tipo::Sineta;
        assert_eq!(estado(&m, &l), "Mordida de besouro. Quem estiver à toa remenda.");
        l.conserto = None;
        assert!(estado(&m, &l).starts_with("Um besouro está roendo."), "o conserto só espera quando ele larga");
        (l.dano, l.conserto) = (1.0, Some(0.0));
        assert!(estado(&m, &l).starts_with("Conserto 0% feito"));
    }

    #[test]
    fn quem_finge_so_e_entregue_depois_de_descoberto() {
        let mut m = Mundo::novo(7, Moldes::de_teste());
        let i = m.gnomos.iter().position(|g| g.fazer == Fazer::Fingir).unwrap();
        assert!(!m.gnomos[i].revelado && fazendo(&m, &m.gnomos[i]) == "Cortando lenha");
        m.gnomos[i].revelado = true;
        assert!(fazendo(&m, &m.gnomos[i]).contains("teatro"));
    }
}
