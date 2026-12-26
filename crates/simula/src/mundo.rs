//! O estado da vila e a passagem do tempo: partes do dia, estoque, chegadas, despedidas e gravação.
use crate::caminho::Grade;
use crate::desejo::{DESEJOS, NOITE_GRANDE};
use crate::falas::{self, Vez};
use crate::casa::{Adorno, MIMO};
use crate::gente::{self, FIM, Fazer, Gnomo, Jeito, VELHO, batizar};
use crate::inseto::{Bichos, Bote, Inseto, Praga};
use crate::ladrao::{Ladrao, Noite, QUATRO_MEIAS, Trama, planejar};
use crate::mapa::{COMECO, LADOS, Mapa};
use crate::obra::{Lugar, Moldes, Tipo};
use crate::sopa::{Efeito, Panela, RECEITAS};
use crate::tempo::Tempo;
use crate::terreno::Arranjo;
use crate::volta::Voltas;
use crate::{Evento, Motivo, Recurso, Tom, rumo};
use forja::ruido::Dado;
use glam::{Vec2, Vec3, vec2};
use serde::{Deserialize, Serialize};

/// Segundos de cada parte do dia: manhã, serviço, fim de tarde e noite.
pub const PARTES: [f32; 4] = [45.0, 150.0, 60.0, 75.0];
/// O galpão tranca esta quantia de cada recurso. O que passa disso dorme do lado de fora.
pub const TRANCA: u32 = 10;
/// Ninguém mais chega quando a vila tem este tanto de gente.
pub const LOTADA: usize = 28;
/// Regras com que se grava a partida. A 2 é a da vila que cresce, a 1.2 do jogo; na 3 os pedidos perdem e retomam a vez.
const VERSAO: u32 = 3;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Debug, Default, Serialize, Deserialize)]
pub enum Parte {
    #[default]
    Manha,
    Servico,
    Tarde,
    Noite,
}
impl Parte {
    pub fn nome(self) -> &'static str {
        ["Manhã", "Serviço", "Fim de tarde", "Noite"][self as usize]
    }
}

/// Melhoria que se grava na pedra com fé.
pub struct Runa {
    pub nome: &'static str,
    pub custo: u32,
    pub linha: &'static str,
    /// O que a crônica conta no dia em que ela é gravada.
    pub(crate) caso: &'static str,
}
const fn runa(nome: &'static str, custo: u32, linha: &'static str, caso: &'static str) -> Runa {
    Runa { nome, custo, linha, caso }
}
pub const RUNAS: [Runa; 6] = [
    runa("Galo", 6, "Todos levantam junto com o sol.", "Gravaram a runa Galo. O sol nasceu e todo mundo reclamou junto."),
    runa("Assobio", 10, "Um cutucão acorda quem está perto também.", "Runa Assobio na pedra. Agora um acorda e leva o vizinho."),
    runa("Sonho", 12, "Cochilo rende metade a mais de luz.", "A pedra ganhou a runa Sonho. Cochilar virou serviço."),
    runa("Fôlego", 14, "Demoram mais para fazer corpo mole.", "Gravaram a runa Fôlego. A preguiça passou a chegar atrasada."),
    runa("Mão grande", 16, "Carregue três gnomos de uma vez.", "Runa Mão grande na pedra. Três gnomos testaram, contra a vontade."),
    runa("Lua", 20, "Vem um ladrão a menos por noite.", "A pedra ganhou a runa Lua. O bando perdeu um par."),
];
pub const GALO: usize = 0;
pub const ASSOBIO: usize = 1;
pub const SONHO: usize = 2;
pub const FOLEGO: usize = 3;
pub const MAO_GRANDE: usize = 4;
pub const LUA: usize = 5;

/// Contadores da partida inteira: movem os desejos e a tela de fim.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Contas {
    pub acordou: u32,
    pub achou: u32,
    pub flagras: u32,
    pub cochilos: u32,
    pub espantou: u32,
    pub noites: u32,
    pub noites_limpas: u32,
    pub sinos: u32,
    pub cordas: u32,
    pub despedidas: u32,
    pub chegadas: u32,
    pub obras: u32,
    pub roubado: u32,
    pub entregue: [u32; 5],
    /// Lugares que subiram de nível, e quebrados que voltaram a funcionar.
    pub melhorias: u32,
    pub consertos: u32,
    /// Pinturas trocadas e enfeites pendurados nas casas.
    pub caras: u32,
    pub mudancas: u32,
    /// Células de caminho abertas.
    pub caminhos: u32,
    pub varridas: u32,
    /// Insetos espantados, vezes em que eles vieram e o que quebraram.
    pub insetos: u32,
    pub pragas: u32,
    pub quebrados: u32,
    /// Mordidas que alguém à toa foi lá e remendou.
    pub remendos: u32,
    /// Idas à mata atrás de ingrediente, e sopas servidas.
    pub buscas: u32,
    pub sopas: u32,
    /// Manias já entendidas, na ordem de `Jeito::TODOS`.
    pub manias: [bool; 8],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Preso {
    Gnomo(u32),
    Ladrao(u32),
    Inseto(u32),
}

/// O que falta numa partida gravada por uma versão antiga vale o padrão. Campo novo em `Gnomo`, `Lugar` ou
/// `Ladrao` precisa do mesmo cuidado: `#[serde(default)]` nele.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Mundo {
    pub semente: u64,
    pub dia: u32,
    pub parte: Parte,
    /// Segundos desde o começo desta parte do dia.
    pub hora: f32,
    /// Segundos de jogo desde o começo da partida.
    pub t: f32,
    pub estoque: [u32; 5],
    pub gnomos: Vec<Gnomo>,
    pub ladroes: Vec<Ladrao>,
    pub lugares: Vec<Lugar>,
    pub trama: Noite,
    /// Vaga-lumes soltos pela mão: x, z e segundos que faltam.
    pub soltos: Vec<Vec3>,
    pub runas: [bool; 6],
    /// Tipos achados na mata e que já podem ser montados.
    pub achados: Vec<Tipo>,
    pub contas: Contas,
    pub desejo: usize,
    /// Valor do contador quando o desejo sem fim começou.
    pub desejo_base: u32,
    /// Segundos que o desejo já está na tela.
    pub desejo_t: f32,
    /// Desejos da história já cumpridos, um bit por posição, e os que ficaram para depois.
    pub(crate) feitos: u64,
    pub(crate) adiados: Vec<usize>,
    /// Quantos dos que se repetem já foram atendidos.
    pub(crate) sem_fim: usize,
    /// O pedido desta manhã e quanto dele já ia feito.
    pub(crate) desejo_ontem: Option<(usize, u32)>,
    versao: u32,
    /// O livro da vila: dia e o que aconteceu.
    pub cronica: Vec<(u32, String)>,
    /// Quem dá o último cochilo hoje.
    pub partida: Option<u32>,
    pub(crate) herdeiro: Option<(String, u64, Jeito, String)>,
    pub mao: Vec<Preso>,
    pub mao_p: Vec2,
    pub mao_v: Vec2,
    /// O que o jogador mudou no chão da vila.
    pub arranjo: Arranjo,
    /// Quanto cai agora da chuva ou da neve de hoje, e quanto dela já está no chão. De 0 a 1.
    pub cai: f32,
    pub molhado: f32,
    pub neve: f32,
    /// Faltou lenha nesta noite de neve.
    pub frio: bool,
    pub insetos: Vec<Inseto>,
    /// A praga de hoje que ainda não veio: qual, a que segundo do serviço e de que lado.
    pub praga: Option<(Praga, f32, usize)>,
    /// Quanto há de cada `Ingrediente`.
    pub despensa: [u32; 6],
    pub panela: Panela,
    /// A sopa que está valendo e quantos segundos faltam.
    pub sopa: Option<(u8, f32)>,
    /// Receitas já descobertas, na ordem de `RECEITAS`.
    pub receitas: [bool; 10],
    /// Misturas que já deram gororoba: um bit para cada conjunto de ingredientes.
    pub gororobas: u64,
    #[serde(skip)]
    pub tempo: Tempo,
    #[serde(skip)]
    pub amanha: Tempo,
    /// Tempo de pincel que ainda não virou um passo.
    #[serde(skip)]
    pub(crate) pincel_t: f32,
    /// O que a mão arrumou e ainda dá para desfazer.
    #[serde(skip)]
    pub(crate) voltas: Voltas,
    /// Quanto os insetos podem fazer. É escolha de quem joga, e vale para qualquer vila.
    #[serde(skip)]
    pub bichos: Bichos,
    /// Quanto quem está pendurado sai do ponto da mão para não entrar numa obra: x, altura e z.
    #[serde(skip)]
    pub mao_fora: Vec3,
    /// Lugar para onde o dedo aponta.
    #[serde(skip)]
    pub mira: Option<u32>,
    pub(crate) proximo: u32,
    sorteios: u64,
    #[serde(skip)]
    pub mapa: Mapa,
    #[serde(skip)]
    pub moldes: Moldes,
    #[serde(skip)]
    pub grade: Grade,
    #[serde(skip)]
    pub eventos: Vec<Evento>,
}

impl Mundo {
    pub fn novo(semente: u64, moldes: Moldes) -> Self {
        let lugares: Vec<Lugar> = COMECO.iter().enumerate().map(|(k, &(t, x, z, g))| Lugar::novo(k as u32 + 1, t, vec2(x, z), g)).collect();
        let mut m = Mundo { semente, dia: 1, proximo: 100, lugares, moldes, mapa: Mapa::novo(semente), estoque: [0, 8, 0, 0, 0], versao: VERSAO, ..Default::default() };
        m.lugares[0].aceso = true;
        m.refazer_grade();
        let mut d = m.dado();
        m.trama = planejar(1, false, 0, &mut d);

        // A cena de abertura: a fundadora na fogueira, um dormindo no chão, um fingindo, um no
        // barril e um à toa. Cada um ensina uma coisa.
        let mut por = |jeito, dias, d: &mut Dado| {
            let usados: Vec<String> = m.gnomos.iter().map(|g| g.nome.clone()).collect();
            let (nome, tranca, cla) = batizar(&usados, d);
            let id = m.proximo;
            m.proximo += 1;
            m.gnomos.push(Gnomo::novo(id, jeito, nome, cla, tranca, dias, semente ^ (id as u64 * 7919)));
        };
        for (jeito, dias) in [(Jeito::Tagarela, VELHO), (Jeito::Dorminhoco, 12), (Jeito::Fingido, 20), (Jeito::Medroso, 8), (Jeito::Fujao, 5)] {
            por(jeito, dias, &mut d);
        }
        let assento = m.mapa.assentos()[1];
        let barril = m.lugares.iter().find(|l| l.tipo == Tipo::Barril).map_or(0, |l| l.id);
        let lenha = m.lugares.iter().find(|l| l.tipo == Tipo::Lenheiro).map_or(0, |l| l.id);
        let g = &mut m.gnomos;
        (g[0].nome, g[0].cla, g[0].tranca) = ("Vó Cumbuca".into(), gente::CLAS[0].into(), true);
        (g[0].p, g[0].giro, g[0].fazer, g[0].ate) = (assento.0, assento.1, Fazer::Sentar, 60.0);
        (g[1].p, g[1].giro, g[1].fazer, g[1].ate) = (rumo(-24.0) * 5.0, 60.0, Fazer::Cochilar, f32::MAX);
        g[2].posto = Some(crate::Posto { lugar: lenha, vaga: 0 });
        (g[2].fazer, g[2].ate) = (Fazer::Fingir, 150.0);
        (g[3].fazer, g[3].ate) = (Fazer::Esconder(barril), f32::MAX);
        (g[4].p, g[4].ate) = (vec2(3.0, 5.4), 4.0);
        m.gnomos[2].p = m.moldes.ponto(&m.lugares[3], "posto1").0;
        m.gnomos[2].giro = m.moldes.ponto(&m.lugares[3], "posto1").2;
        m.gnomos[3].p = m.lugares.iter().find(|l| l.id == barril).map_or(Vec2::ZERO, |l| l.p);
        m.anotar("Uma mão desceu do céu. A vila fingiu que não viu.".into());
        m
    }

    pub fn salvar(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// Lê uma partida gravada. O arquivo pode estar estragado: confere antes de aceitar.
    pub fn abrir(texto: &str, moldes: Moldes) -> Result<Self, String> {
        let mut m: Mundo = serde_json::from_str(texto).map_err(|e| format!("gravação ilegível: {e}"))?;
        let id_ok = |id: u32| m.lugares.iter().any(|l| l.id == id);
        let certo = m.dia > 0
            && !m.gnomos.is_empty()
            && m.gnomos.len() < 200
            // Cada despedida deixa um cogumelo de luz que não sai mais: vila de anos junta centenas.
            && m.lugares.len() < 5000
            && Tipo::TODOS[..9].iter().all(|t| m.lugares.iter().any(|l| l.tipo == *t))
            && m.lugares.iter().all(|l| l.p.is_finite() && l.p.length() < 40.0 && l.giro.is_finite() && l.obra.is_finite())
            && m.gnomos.iter().all(|g| g.p.is_finite() && g.t.is_finite() && g.posto.is_none_or(|p| id_ok(p.lugar)))
            && !m.gnomos.iter().any(|g| matches!(g.fazer, Fazer::Buscar(l) | Fazer::Andar(Motivo::Mata(l)) if l >= LADOS.len()))
            && m.ladroes.iter().all(|l| l.p.is_finite() && l.lado < LADOS.len() && l.estaca.is_none_or(|e| e.0.is_finite() && e.1.is_finite()))
            && m.trama.lado < LADOS.len()
            && m.trama.fila.iter().all(|f| f.2 < LADOS.len())
            && m.lugares.iter().all(|l| l.nivel <= 3 && l.dano.is_finite() && l.neve.is_finite() && [l.reforma, l.conserto].into_iter().flatten().all(f32::is_finite) && l.cara.certa())
            && [m.cai, m.molhado, m.neve].iter().all(|x| (0.0..=1.0).contains(x))
            && m.arranjo.certo()
            && m.insetos.len() < 60
            && m.insetos.iter().all(|i| i.p.is_finite() && i.lado < LADOS.len())
            && m.praga.is_none_or(|q| q.2 < LADOS.len())
            && m.adiados.iter().all(|k| *k < DESEJOS.len())
            && m.panela.dentro.len() <= 3
            && m.sopa.is_none_or(|s| usize::from(s.0) <= RECEITAS.len() && s.1.is_finite());
        if !certo {
            return Err("gravação com dados fora do lugar".into());
        }
        m.moldes = moldes;
        m.mapa = Mapa::novo(m.semente);
        // Ninguém volta pendurado na mão.
        for p in std::mem::take(&mut m.mao) {
            match p {
                Preso::Gnomo(id) => {
                    if let Some(i) = m.indice(id) {
                        m.gnomos[i].alto = 0.0;
                        m.mudar(i, Fazer::Parado, 0.5);
                    }
                }
                Preso::Ladrao(id) => m.ladroes.iter_mut().filter(|l| l.id == id).for_each(|l| (l.alto, l.fazer, l.t) = (0.0, Trama::Tonto, 0.0)),
                Preso::Inseto(id) => m.insetos.iter_mut().filter(|i| i.id == id).for_each(|i| (i.alto, i.fazer, i.t) = (0.0, Bote::Tonto, 0.0)),
            }
        }
        if m.versao < VERSAO {
            m.trazer_desejos(m.versao, m.desejo);
            m.versao = VERSAO;
        }
        m.refazer_grade();
        m.olhar_o_ceu();
        Ok(m)
    }

    /// Dado novo a cada chamada, sempre na mesma ordem para a mesma partida.
    pub(crate) fn dado(&mut self) -> Dado {
        self.sorteios += 1;
        Dado::novo(self.semente ^ self.sorteios.wrapping_mul(0x517c_c1b7_2722_0a95))
    }
    /// Alguma coisa mudou de lugar: refaz o mapa, por onde se anda e o que cada lugar ganha.
    pub(crate) fn refazer_grade(&mut self) {
        self.mapa.arrumar(&self.lugares, &self.arranjo);
        self.grade = Grade::nova(&self.mapa, &self.lugares, &self.moldes);
        self.refazer_bonus();
    }
    pub fn indice(&self, id: u32) -> Option<usize> {
        self.gnomos.iter().position(|g| g.id == id)
    }
    pub fn gnomo(&self, id: u32) -> Option<&Gnomo> {
        self.gnomos.iter().find(|g| g.id == id)
    }
    pub fn lugar(&self, id: u32) -> Option<&Lugar> {
        self.lugares.iter().find(|l| l.id == id)
    }
    pub(crate) fn lugar_mut(&mut self, id: u32) -> Option<&mut Lugar> {
        self.lugares.iter_mut().find(|l| l.id == id)
    }
    /// Quantos deste tipo já estão prontos.
    pub fn prontos(&self, t: Tipo) -> u32 {
        self.lugares.iter().filter(|l| l.tipo == t && l.pronto()).count() as u32
    }
    pub fn camas(&self) -> usize {
        self.lugares.iter().filter(|l| l.pronto()).map(Lugar::camas).sum()
    }
    pub(crate) fn anotar(&mut self, texto: String) {
        self.cronica.push((self.dia, texto));
    }
    /// Põe na crônica um dos jeitos de contar a mesma coisa, um depois do outro.
    pub(crate) fn contar<const N: usize>(&mut self, vez: usize, jeitos: [String; N]) {
        self.anotar(jeitos.into_iter().nth(vez % N).unwrap_or_default());
    }
    pub(crate) fn avisar(&mut self, texto: impl Into<String>, tom: Tom) {
        self.eventos.push(Evento::Aviso { texto: texto.into(), tom });
    }
    pub(crate) fn faixa(&mut self, titulo: impl Into<String>, sub: impl Into<String>, tom: Tom) {
        self.eventos.push(Evento::Faixa { titulo: titulo.into(), sub: sub.into(), tom });
    }
    /// Faz o gnomo falar. `sempre` fura a espera entre uma fala e outra.
    pub(crate) fn falar(&mut self, i: usize, v: Vez, sempre: bool) {
        if self.gnomos[i].calado > 0.0 && !sempre {
            return;
        }
        let mut d = self.dado();
        let g = &mut self.gnomos[i];
        g.calado = 7.0;
        let (texto, humor) = falas::escolher(g.jeito, v, &mut d);
        self.eventos.push(Evento::Fala { g: g.id, texto: texto.into(), humor });
    }
    pub(crate) fn ganhar(&mut self, r: Recurso, n: u32, p: Vec2, alto: f32) {
        self.estoque[r as usize] += n;
        self.contas.entregue[r as usize] += n;
        self.eventos.push(Evento::Ganhou { r, n, p, alto });
    }
    pub(crate) fn gastar(&mut self, custo: [u32; 5]) -> bool {
        let pode = custo.iter().zip(&self.estoque).all(|(c, e)| c <= e);
        if pode {
            for (e, c) in self.estoque.iter_mut().zip(custo) {
                *e -= c;
            }
        }
        pode
    }

    pub fn dura(&self) -> f32 {
        match (self.dia, self.parte) {
            (1, Parte::Manha) => 15.0,
            (1, Parte::Noite) => 50.0,
            (_, Parte::Servico) if self.prontos(Tipo::Relogio) > 0 => PARTES[1] + 30.0,
            (_, p) => PARTES[p as usize],
        }
    }
    /// Hora no relógio de sol, de 0 a 24.
    pub fn relogio(&self) -> f32 {
        const H: [f32; 5] = [5.4, 9.0, 16.2, 19.2, 29.4];
        let k = self.parte as usize;
        (H[k] + (H[k + 1] - H[k]) * (self.hora / self.dura()).min(1.0)) % 24.0
    }
    /// Lado de onde o bando vem hoje, a partir do meio da tarde: gorros e varal apontam para lá.
    pub fn vento_do_bando(&self) -> Option<usize> {
        let ja = self.parte >= Parte::Tarde || (self.parte == Parte::Servico && self.hora > self.dura() * 0.6);
        (ja && (!self.trama.fila.is_empty() || !self.ladroes.is_empty())).then_some(self.trama.lado)
    }

    /// Avança o jogo. Passo grande é dividido para nada atravessar nada.
    pub fn passar(&mut self, dt: f32) {
        let n = (dt / 0.034).ceil().max(1.0);
        for _ in 0..n as u32 {
            self.quadro(dt / n);
        }
    }

    fn quadro(&mut self, dt: f32) {
        self.t += dt;
        self.hora += dt;
        if self.hora >= self.dura() {
            self.virar();
        }
        self.cuidar_do_tempo(dt);
        for i in 0..self.gnomos.len() {
            self.viver(i, dt);
        }
        self.afastar(dt);
        self.cuidar_dos_lugares(dt);
        self.cuidar_dos_insetos(dt);
        self.cuidar_da_panela(dt);
        self.passar_a_noite(dt);
        self.conferir_desejo(dt);
    }

    fn virar(&mut self) {
        self.hora = 0.0;
        self.parte = match self.parte {
            Parte::Manha => Parte::Servico,
            Parte::Servico => Parte::Tarde,
            Parte::Tarde => Parte::Noite,
            Parte::Noite => Parte::Manha,
        };
        self.eventos.push(Evento::Parte(self.parte));
        match self.parte {
            Parte::Manha => self.amanhecer(),
            Parte::Servico => self.apressar(7.0),
            Parte::Tarde => self.entardecer(),
            Parte::Noite => self.anoitecer(),
        }
    }

    /// Quem está à toa resolve o que fazer dentro dos próximos `s` segundos.
    pub(crate) fn apressar(&mut self, s: f32) {
        for i in 0..self.gnomos.len() {
            let espera = self.dado().f() * s;
            let g = &mut self.gnomos[i];
            if matches!(g.fazer, Fazer::Parado | Fazer::Sentar | Fazer::Comer | Fazer::Conversar(_)) {
                g.ate = g.ate.min(g.t + espera);
            }
        }
    }

    fn entardecer(&mut self) {
        self.apressar(5.0);
        if let Some(i) = self.partida.and_then(|id| self.indice(id)) {
            let nome = self.gnomos[i].nome.clone();
            self.faixa("O último cochilo", format!("Leve {nome} a um canto bonito da vila"), Tom::Calmo);
            if !matches!(self.gnomos[i].fazer, Fazer::Mao | Fazer::Voar) {
                self.decidir(i);
            }
            self.falar(i, Vez::Adeus, true);
        } else if let Some(k) = self.vento_do_bando() {
            self.avisar(format!("Os gorros apontam para o {}. Quem vigia hoje?", LADOS[k].0), Tom::Perigo);
        }
        self.prever();
    }

    fn anoitecer(&mut self) {
        self.apressar(6.0);
        // A janta é em volta da fogueira, antes de ir para casa.
        self.gnomos.iter_mut().for_each(|g| g.comeu = false);
        // Quem cochila no relento acorda aos poucos e vai para casa. Quem está na mata volta com o que achou.
        for i in 0..self.gnomos.len() {
            let espera = self.dado().entre(1.0, 12.0);
            let g = &mut self.gnomos[i];
            if matches!(g.fazer, Fazer::Cochilar | Fazer::Empacar | Fazer::Buscar(_)) {
                g.ate = g.ate.min(g.t + espera);
            } else if matches!(g.fazer, Fazer::Andar(Motivo::Mata(_))) {
                self.decidir(i);
            }
        }
        if let Some(i) = self.partida.and_then(|id| self.indice(id))
            && !matches!(self.gnomos[i].fazer, Fazer::Despedir | Fazer::Mao | Fazer::Voar)
        {
            self.despedir(i);
        }
        // Um vaga-lume por lampião; se sobrar, um por casa.
        for casa in [false, true] {
            for k in 0..self.lugares.len() {
                let l = &self.lugares[k];
                if !l.pronto() || l.tipo == Tipo::Fogueira {
                    continue;
                }
                let de_graca = (matches!(l.tipo, Tipo::Bola | Tipo::CogumeloLuz | Tipo::PosteVela) || l.cara.tem(Adorno::Lanternas)) && !casa;
                let paga = if casa { l.tipo.casa() && !l.aceso } else { l.tipo == Tipo::Lampiao };
                if de_graca || (paga && self.gastar([0, 0, 0, 1, 0])) {
                    self.lugares[k].aceso = true;
                    self.eventos.push(Evento::LampiaoAcendeu(self.lugares[k].id));
                }
            }
        }
        self.acender_contra_o_frio();
        self.trama.tinha = self.estoque;
        let apagados = self.lugares.iter().filter(|l| l.tipo == Tipo::Lampiao && l.pronto() && !l.aceso).count();
        if apagados > 0 {
            self.avisar(format!("Faltou vaga-lume: {apagados} no escuro. Deixe alguém cochilar de dia."), Tom::Perigo);
        }
        if self.dia == QUATRO_MEIAS && !self.trama.fila.is_empty() {
            self.faixa("Noite das Quatro Meias", "O bando inteiro vem de dois lados", Tom::Perigo);
            // Nesta noite só existe um pedido. Quem ainda deve outros volta a eles depois.
            self.chamar_desejo(NOITE_GRANDE);
        } else if self.trama.fila.is_empty() || self.trama.espia {
            self.faixa("Noite calma", "Só grilo e ronco", Tom::Calmo);
        } else {
            self.faixa("Noite", format!("Vem gente do {}", LADOS[self.trama.lado].0), Tom::Perigo);
        }
    }

    fn amanhecer(&mut self) {
        let perdas = falas::porcoes(&self.trama.levado);
        self.contas.noites += 1;
        if self.trama.veio > 0 && perdas.is_empty() {
            self.contas.noites_limpas += 1;
        }
        self.dia += 1;
        self.olhar_o_ceu();
        self.derreter();
        self.praga = Praga::do_dia(self.semente, self.dia);
        self.rever_o_desejo();
        let frio = std::mem::take(&mut self.frio);
        let doce = if self.sob(Efeito::Doce) { 1.0 } else { 0.0 };
        // Quem já caiu na mão, na sua ou na da vila, não escapa só porque o sol nasceu.
        self.ladroes.retain(|l| l.preso() || l.molhado > 0.0 || matches!(l.fazer, Trama::Mao | Trama::Voar | Trama::Tonto));
        self.soltos.clear();
        let boas: Vec<u32> = self.lugares.iter().filter(|l| l.aceso).map(|l| l.id).collect();
        self.lugares.iter_mut().filter(|l| l.tipo != Tipo::Fogueira).for_each(|l| l.aceso = false);
        self.lugares.iter_mut().for_each(|l| l.remendo = false);

        for i in 0..self.gnomos.len() {
            let mut d = self.dado();
            let galo = self.runas[GALO];
            let porta = self.porta_de(&self.gnomos[i].fazer);
            // Enfeite na parede, jardim em volta e barulho do vizinho entram todos no sono.
            let mimo = if let Fazer::Dormir(Some(c)) = self.gnomos[i].fazer { self.lugar(c).map_or(0.0, |l| l.cara.quantos() as f32 * MIMO + l.bonus) } else { 0.0 };
            let g = &mut self.gnomos[i];
            g.dias += 1;
            (g.comeu, g.cedo, g.chamado, g.atraso) = (false, false, None, 0);
            match g.fazer {
                Fazer::Dormir(casa) => {
                    g.t = 0.0;
                    g.ate = if galo { d.entre(0.0, 2.0) } else { d.entre(0.0, 11.0) + if g.jeito == Jeito::Dorminhoco { 9.0 } else { 0.0 } };
                    let boa = casa.is_some_and(|c| boas.contains(&c));
                    g.disposicao = (g.disposicao + if boa { 1.5 } else { 0.5 } + mimo + doce - if frio { 3.0 } else { 0.0 }).clamp(0.0, 10.0);
                    g.p = porta.unwrap_or(g.p);
                }
                Fazer::Fora | Fazer::Levado(_) => self.voltar_da_mata(i),
                Fazer::Mao | Fazer::Voar | Fazer::Castigar(_) => {}
                _ => g.ate = g.ate.min(g.t + d.entre(0.0, 8.0)),
            }
        }

        self.receber();
        let mut d = self.dado();
        self.partida = self.gnomos.iter().find(|g| g.dias >= FIM).map(|g| g.id);
        if let Some(i) = self.gnomos.iter().position(|g| g.dias == FIM - 1) {
            self.falar(i, Vez::Vespera, true);
            let nome = self.gnomos[i].nome.clone();
            self.avisar(format!("{nome} avisou: amanhã é o último cochilo."), Tom::Calmo);
        }
        self.trama = planejar(self.dia, self.partida.is_some(), usize::from(self.runas[LUA]), &mut d);

        let sub = if frio {
            "Faltou lenha na neve: todos acordaram duros".into()
        } else if perdas.is_empty() {
            "Nada sumiu durante a noite".into()
        } else {
            format!("O bando levou {perdas}")
        };
        if !perdas.is_empty() {
            self.contar(self.contas.noites as usize, [
                format!("O bando passou e levou {perdas}."),
                format!("Alguém de meia levou {perdas} enquanto a vila roncava."),
                format!("Amanheceu faltando {perdas}. Ninguém ouviu nada."),
            ]);
        }
        let ceu = ["", ", de chuva", ", de neve"][self.tempo as usize];
        self.faixa(format!("Dia {}{ceu}", self.dia), sub, Tom::Bom);
    }

    fn porta_de(&self, f: &Fazer) -> Option<Vec2> {
        let Fazer::Dormir(Some(casa)) = f else { return None };
        self.lugar(*casa).map(|l| self.moldes.ponto(l, "porta").0)
    }

    /// Fujão e gnomo levado no barril voltam de manhã, sempre com alguma coisa no bolso.
    fn voltar_da_mata(&mut self, i: usize) {
        let mut d = self.dado();
        let lado = LADOS[d.indice(4)].1 * 0.86;
        let ate = d.entre(2.0, 9.0);
        let id = self.gnomos[i].id;
        self.gnomos[i].p = self.grade.perto(lado);
        self.gnomos[i].disposicao = (self.gnomos[i].disposicao + 2.0).min(10.0);
        self.mudar(i, Fazer::Parado, ate);
        self.revelar(i);
        let falta: Vec<Tipo> = [Tipo::Bola, Tipo::Caixinha, Tipo::Relogio].into_iter().filter(|t| !self.achados.contains(t)).collect();
        let nome = self.gnomos[i].nome.clone();
        if let Some(t) = falta.first() {
            self.achados.push(*t);
            self.eventos.push(Evento::Achado(*t));
            let coisa = format!("{} {}", if t.dela() { "uma" } else { "um" }, t.nome().to_lowercase());
            self.avisar(format!("{nome} voltou com {coisa}. Já dá para montar!"), Tom::Bom);
            self.anotar(format!("{nome} sumiu na mata e voltou com {coisa}."));
        } else {
            let p = self.gnomos[i].p;
            self.ganhar(Recurso::Tralha, 4, p, 1.2);
        }
        if self.indice(id).is_some() {
            self.falar(i, Vez::Voltou, true);
        }
    }

    /// Herdeiro no dia seguinte à despedida; morador novo dia sim, dia não, se houver cama. Com quatro camas
    /// sobrando a notícia corre, e chega um por dia.
    fn receber(&mut self) {
        let mut d = self.dado();
        let sobram = self.camas().saturating_sub(self.gnomos.len());
        let vaga = sobram > 0 && self.gnomos.len() < LOTADA;
        let (jeito, dias, gorro, cla) = if let Some((nome, semente, jeito, cla)) = self.herdeiro.take() {
            let j = if d.chance(0.5) { jeito } else { *d.escolhe(&Jeito::TODOS) };
            (j, 0, Some((nome, semente, jeito)), Some(cla))
        } else if vaga && (self.dia.is_multiple_of(2) || sobram >= 4) {
            let quantos = |j: &Jeito| self.gnomos.iter().filter(|g| g.jeito == *j).count();
            // Primeiro as manias que a vila ainda não conhece, nesta ordem; depois, uma das que têm menos gente.
            let nova = [Jeito::Teimoso, Jeito::Caprichoso, Jeito::DoContra].into_iter().find(|j| quantos(j) == 0);
            let menos = Jeito::TODOS.iter().map(quantos).min();
            let raras: Vec<Jeito> = Jeito::TODOS.into_iter().filter(|j| Some(quantos(j)) == menos).collect();
            (nova.unwrap_or_else(|| *d.escolhe(&raras)), if d.chance(0.25) { 0 } else { 3 + d.indice(16) as u32 }, None, None)
        } else {
            return;
        };
        let usados: Vec<String> = self.gnomos.iter().map(|g| g.nome.clone()).collect();
        let (nome, tranca, cla2) = batizar(&usados, &mut d);
        let id = self.proximo;
        self.proximo += 1;
        let mut g = Gnomo::novo(id, jeito, nome, cla.as_deref().unwrap_or(cla2), tranca, dias, self.semente ^ (id as u64 * 7919));
        g.p = self.grade.perto(LADOS[d.indice(4)].1 * 0.9);
        (g.gorro_de, g.gorro_jeito) = gorro.map(|(nome, semente, dono)| ((nome, semente), dono)).unzip();
        let texto = match &g.gorro_de {
            Some((de, _)) => format!("{nome} chegou usando o gorro de {de}. Ficou grande."),
            None => match self.contas.chegadas % 6 {
                0 => format!("{nome} chegou à vila pela mata."),
                1 => format!("{nome} apareceu de trouxa pronta e sono atrasado."),
                2 => format!("{nome} chegou perguntando onde se deita."),
                3 => format!("{nome} disse que era só por uma noite. Já pendurou o gorro."),
                4 => format!("{nome} veio pedir fogo emprestado e ficou."),
                _ => format!("{nome} achou a vila pelo cheiro do caldeirão."),
            },
        };
        self.gnomos.push(g);
        self.contas.chegadas += 1;
        self.eventos.push(Evento::Chegou(id));
        self.avisar(texto.clone(), Tom::Bom);
        self.anotar(texto);
        let i = self.gnomos.len() - 1;
        self.ir(i, rumo(d.f() * 360.0) * 5.0, Motivo::Chegada);
    }

    /// Começa a cena do último cochilo onde o gnomo está; os outros vêm em volta.
    pub(crate) fn despedir(&mut self, i: usize) {
        let p = self.gnomos[i].p;
        self.gnomos[i].posto = None;
        self.gnomos[i].alto = 0.0;
        self.mudar(i, Fazer::Despedir, 34.0);
        self.eventos.push(Evento::Ultimo { g: self.gnomos[i].id, p });
        let n = self.gnomos.len() as f32;
        for k in 0..self.gnomos.len() {
            if k != i && self.gnomos[k].visivel() && !matches!(self.gnomos[k].fazer, Fazer::Mao | Fazer::Voar) {
                self.sair_do_canto(k);
                self.ir(k, self.grade.perto(p + rumo(k as f32 / n * 360.0) * 2.3), Motivo::Despedida);
            }
        }
    }

    /// Fim do último cochilo: nasce o cogumelo de luz e o gnomo vira história.
    pub(crate) fn partir(&mut self, i: usize) {
        let g = self.gnomos.remove(i);
        let id = self.proximo;
        self.proximo += 1;
        let mut l = Lugar::novo(id, Tipo::CogumeloLuz, g.p, g.giro);
        l.de = g.nome.clone();
        l.aceso = self.parte == Parte::Noite;
        self.lugares.push(l);
        self.refazer_grade();
        self.contas.despedidas += 1;
        self.partida = None;
        self.ganhar(Recurso::Vagalume, (g.luz / 2).clamp(5, 25), g.p, 0.8);
        self.faixa(g.nome.clone(), format!("{} anos, {} vaga-lumes sonhados", g.anos(), g.luz), Tom::Calmo);
        self.anotar(format!("{} deu o último cochilo. Nasceu ali um cogumelo que acende sozinho.", g.nome));
        self.herdeiro = Some((g.nome, g.semente, g.jeito, g.cla));
        self.apressar(3.0);
    }
}
