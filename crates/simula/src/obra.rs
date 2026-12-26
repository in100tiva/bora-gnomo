//! O que existe na vila e o que dá para construir: tamanho, custo, níveis, postos e pontos de uso.
use crate::casa::{Adorno, Cara};
use crate::{Recurso, rumo};
use glam::{Vec2, Vec3, vec2, vec3};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Tipo {
    Fogueira,
    Bota,
    Galpao,
    Lenheiro,
    Canteiro,
    Toca,
    Pedra,
    Rede,
    Ponte,
    Barril,
    BarrilDeitado,
    Moita,
    Lampiao,
    CasaCogumelo,
    Estilingue,
    Sineta,
    Banquinho,
    Cama,
    Moinho,
    Cesto,
    Catapulta,
    Mirante,
    Caixinha,
    Relogio,
    Bola,
    CogumeloLuz,
    Predio,
    Cerca,
    Sombrinha,
    Pires,
    Dedal,
    BancoLapis,
    PosteVela,
    Bandeirinhas,
    Catavento,
    Espantalho,
    Flores,
    Boneco,
}

const QUANTOS: usize = 38;

/// Nome na tela, modelo 3D, raio ocupado, vagas de trabalho e se o chão em volta é batido.
type Linha = (&'static str, &'static str, f32, u8, bool);
const TABELA: [(Tipo, Linha); QUANTOS] = [
    (Tipo::Fogueira, ("Fogueira", "fogueira", 3.0, 0, true)),
    (Tipo::Bota, ("Bota Velha", "bota", 4.2, 0, true)),
    (Tipo::Galpao, ("Galpão", "galpao", 3.6, 0, true)),
    (Tipo::Lenheiro, ("Lenheiro", "lenheiro", 3.0, 2, true)),
    (Tipo::Canteiro, ("Lata de cogumelos", "canteiro", 2.7, 2, true)),
    (Tipo::Toca, ("Toca da tralha", "toca_tralha", 3.0, 2, true)),
    (Tipo::Pedra, ("Pedra das runas", "pedra_runa", 1.7, 1, true)),
    (Tipo::Rede, ("Rede de calça", "rede", 2.2, 0, false)),
    (Tipo::Ponte, ("Ponte de régua", "ponte_regua", 3.0, 0, false)),
    (Tipo::Barril, ("Barril", "barril", 0.9, 0, false)),
    (Tipo::BarrilDeitado, ("Barril deitado", "barril_deitado", 1.0, 0, false)),
    (Tipo::Moita, ("Moita", "moita_tunel", 1.4, 0, false)),
    (Tipo::Lampiao, ("Lampião", "lampiao", 0.7, 0, false)),
    (Tipo::CasaCogumelo, ("Casa-cogumelo", "casa_cogumelo", 2.3, 0, false)),
    (Tipo::Estilingue, ("Estilingue", "estilingue", 1.2, 1, false)),
    (Tipo::Sineta, ("Sineta", "sineta", 1.0, 0, false)),
    (Tipo::Banquinho, ("Banquinho do velho", "banquinho", 1.1, 1, false)),
    (Tipo::Cama, ("Cama de estojo", "cama_estojo", 1.9, 0, false)),
    (Tipo::Moinho, ("Moinho de corda", "moinho", 2.3, 0, false)),
    (Tipo::Cesto, ("Cesto na roldana", "cesto_roldana", 1.4, 0, false)),
    (Tipo::Catapulta, ("Catapulta de colher", "catapulta", 1.9, 1, false)),
    (Tipo::Mirante, ("Mirante de carretel", "mirante", 1.5, 1, false)),
    (Tipo::Caixinha, ("Caixinha de música", "caixinha_musica", 1.0, 0, false)),
    (Tipo::Relogio, ("Relógio de bolso", "relogio_bolso", 1.0, 0, false)),
    (Tipo::Bola, ("Bola de gude", "bola_gude", 0.9, 0, false)),
    (Tipo::CogumeloLuz, ("Cogumelo de luz", "cogumelo_luz", 0.8, 0, false)),
    (Tipo::Predio, ("Predinho de caixinhas", "predio", 1.7, 0, false)),
    (Tipo::Cerca, ("Cerca de fósforo", "cerca_fosforo", 0.5, 0, false)),
    (Tipo::Sombrinha, ("Sombrinha de papel", "sombrinha", 0.6, 0, false)),
    (Tipo::Pires, ("Pires d'água", "pires", 1.1, 0, false)),
    (Tipo::Dedal, ("Dedal de flor", "dedal_flor", 0.5, 0, false)),
    (Tipo::BancoLapis, ("Banco de lápis", "banco_lapis", 0.9, 0, false)),
    (Tipo::PosteVela, ("Poste de vela", "poste_vela", 0.4, 0, false)),
    (Tipo::Bandeirinhas, ("Bandeirinhas", "bandeirinhas", 0.7, 0, false)),
    (Tipo::Catavento, ("Cata-vento", "catavento", 0.5, 0, false)),
    (Tipo::Espantalho, ("Espantalho", "espantalho", 0.7, 0, false)),
    (Tipo::Flores, ("Canteirinho de flor", "flores", 0.8, 0, false)),
    (Tipo::Boneco, ("Boneco de neve", "boneco_neve", 0.8, 0, false)),
];

/// O que um posto rende: recurso, segundos por peça e quantas peças o gnomo junta antes de entregar.
#[derive(Clone, Copy, Debug)]
pub struct Rende {
    pub r: Recurso,
    pub tempo: f32,
    pub lote: u32,
}

impl Tipo {
    pub const TODOS: [Tipo; QUANTOS] = {
        let mut t = [Tipo::Fogueira; QUANTOS];
        let mut k = 0;
        while k < QUANTOS {
            t[k] = TABELA[k].0;
            k += 1;
        }
        t
    };
    fn linha(self) -> Linha {
        TABELA[self as usize].1
    }
    pub fn nome(self) -> &'static str {
        self.linha().0
    }
    /// É "a sineta" e não "o sineta"?
    pub fn dela(self) -> bool {
        use Tipo::*;
        matches!(self, Fogueira | Bota | Canteiro | Toca | Pedra | Rede | Ponte | Moita | CasaCogumelo | Sineta | Cama | Catapulta | Caixinha | Bola | Cerca | Sombrinha | Bandeirinhas)
    }
    /// Nome do modelo 3D nos catálogos.
    pub fn modelo(self) -> &'static str {
        self.linha().1
    }
    /// O que o jogador ergue várias vezes tem três feitios, para a vila não ficar cheia de gêmeos.
    pub fn no_feitio(self, n: u8) -> &'static str {
        match (self, n) {
            (Tipo::CasaCogumelo, 1) => "casa_cogumelo_b",
            (Tipo::CasaCogumelo, 2) => "casa_cogumelo_c",
            (Tipo::Canteiro, 1) => "canteiro_b",
            (Tipo::Canteiro, 2) => "canteiro_c",
            (Tipo::Lampiao, 1) => "lampiao_b",
            (Tipo::Lampiao, 2) => "lampiao_c",
            _ => self.modelo(),
        }
    }
    pub fn raio(self) -> f32 {
        self.linha().2
    }
    pub fn vagas(self) -> u8 {
        self.linha().3
    }
    pub fn batido(self) -> bool {
        self.linha().4
    }
    pub fn rende(self) -> Option<Rende> {
        let (r, tempo, lote) = match self {
            Tipo::Lenheiro => (Recurso::Lenha, 11.0, 3),
            Tipo::Canteiro => (Recurso::Cogumelo, 11.0, 3),
            Tipo::Toca => (Recurso::Tralha, 17.0, 2),
            Tipo::Pedra => (Recurso::Fe, 45.0, 1),
            _ => return None,
        };
        Some(Rende { r, tempo, lote })
    }
    /// Posto que só vale do fim da tarde em diante.
    pub fn vigia(self) -> bool {
        matches!(self, Tipo::Estilingue | Tipo::Catapulta | Tipo::Mirante)
    }
    /// Gente dorme aqui à noite?
    pub fn casa(self) -> bool {
        matches!(self, Tipo::Bota | Tipo::CasaCogumelo | Tipo::Predio)
    }
    /// Só enfeita: fica pronto na hora, e quem dorme por perto acorda mais disposto.
    pub fn enfeite(self) -> bool {
        self as usize >= Tipo::Cerca as usize
    }
    /// Quanto custa e demora passar para o nível `n` (1 é a primeira melhoria).
    pub fn nivel(self, n: u8) -> Option<Nivel> {
        let (dia, custo, obra) = match (self, n) {
            // Lenha é o que mais falta na vila e cogumelo é o que mais sobra: casa cresce de cogumelo.
            (Tipo::Lenheiro, 1) => (3, [14, 0, 8, 0, 0], 26.0),
            (Tipo::Lenheiro, 2) => (5, [26, 0, 18, 0, 0], 38.0),
            (Tipo::Canteiro, 1) => (3, [12, 6, 8, 0, 0], 26.0),
            (Tipo::Canteiro, 2) => (5, [22, 14, 16, 0, 0], 38.0),
            (Tipo::CasaCogumelo, 1) => (3, [8, 14, 6, 0, 0], 26.0),
            (Tipo::CasaCogumelo, 2) => (5, [14, 24, 11, 0, 0], 36.0),
            (Tipo::Bota, 1) => (3, [14, 14, 10, 0, 0], 36.0),
            (Tipo::Bota, 2) => (5, [24, 26, 20, 0, 0], 50.0),
            // Cada andar tem de subir mais alto que o de baixo.
            (Tipo::Predio, 1) => (4, [8, 12, 7, 0, 0], 24.0),
            (Tipo::Predio, 2) => (4, [9, 15, 9, 0, 0], 26.0),
            (Tipo::Predio, 3) => (4, [10, 19, 11, 0, 0], 28.0),
            _ => return None,
        };
        Some(Nivel { dia, custo, obra })
    }
    /// Lugar bom de cochilo, com ponto `cama1`.
    pub fn cochilo(self) -> bool {
        matches!(self, Tipo::Rede | Tipo::Cama | Tipo::Bota | Tipo::Lenheiro | Tipo::Galpao)
    }
    /// Cochilo aqui rende metade a mais.
    pub fn macio(self) -> bool {
        matches!(self, Tipo::Rede | Tipo::Cama)
    }
    pub fn esconde(self) -> bool {
        matches!(self, Tipo::Barril | Tipo::BarrilDeitado | Tipo::Moita)
    }
    /// Alcance da luz à noite, em u; 0 = não ilumina.
    pub fn luz(self) -> f32 {
        match self {
            Tipo::Fogueira => 7.0,
            Tipo::Lampiao | Tipo::Bola => 6.0,
            Tipo::CogumeloLuz => 5.0,
            Tipo::PosteVela => 3.0,
            _ => 0.0,
        }
    }
    pub fn ficha(self) -> Option<&'static Ficha> {
        OBRAS.iter().chain(&ENFEITES).find(|f| f.tipo == self)
    }
}

/// O preço de uma melhoria: a partir de que dia, material e segundos de trabalho.
#[derive(Clone, Copy, Debug)]
pub struct Nivel {
    pub dia: u32,
    pub custo: [u32; 5],
    pub obra: f32,
}

/// O que aparece no menu de construir.
#[derive(Clone, Copy, Debug)]
pub struct Ficha {
    pub tipo: Tipo,
    /// A partir de que dia aparece; 0 = só depois de achado na mata.
    pub dia: u32,
    /// Lenha, cogumelo, tralha, vaga-lume, fé.
    pub custo: [u32; 5],
    /// Segundos de trabalho de um gnomo.
    pub obra: f32,
    pub max: u32,
    pub linha: &'static str,
}

const fn ficha(tipo: Tipo, dia: u32, custo: [u32; 5], obra: f32, max: u32, linha: &'static str) -> Ficha {
    Ficha { tipo, dia, custo, obra, max, linha }
}

pub const OBRAS: [Ficha; 16] = [
    ficha(Tipo::Lampiao, 1, [5, 0, 2, 0, 0], 12.0, 12, "Guarda um vaga-lume por noite. Ladrão detesta luz."),
    ficha(Tipo::CasaCogumelo, 2, [14, 6, 5, 0, 0], 36.0, 5, "Mais duas camas, mais dois preguiçosos."),
    ficha(Tipo::Estilingue, 2, [8, 0, 5, 0, 0], 20.0, 4, "Ponha um vigia. À noite ele derruba ladrão."),
    ficha(Tipo::Sineta, 3, [8, 0, 10, 0, 0], 18.0, 2, "Um toque acorda todo mundo em volta."),
    ficha(Tipo::Banquinho, 3, [12, 0, 4, 0, 0], 14.0, 2, "O velho senta aqui e cutuca por você."),
    ficha(Tipo::Cama, 3, [10, 0, 9, 0, 0], 22.0, 3, "Cochilo aqui rende metade a mais."),
    ficha(Tipo::Canteiro, 4, [16, 0, 8, 0, 0], 30.0, 3, "Outra lata, mais dois postos de comida."),
    ficha(Tipo::Moinho, 4, [24, 0, 16, 0, 0], 45.0, 2, "Dê corda uma vez por dia. Ele não cochila."),
    ficha(Tipo::Cesto, 5, [22, 0, 18, 0, 0], 28.0, 2, "Quem trabalha perto entrega aqui."),
    ficha(Tipo::Catapulta, 5, [30, 0, 22, 0, 0], 40.0, 1, "Manda gnomo pelo ar. À noite, manda pedra."),
    ficha(Tipo::Mirante, 6, [28, 0, 20, 0, 0], 40.0, 1, "O vigia avisa cedo e mostra o ladrão no escuro."),
    ficha(Tipo::Caixinha, 0, [4, 0, 2, 0, 0], 12.0, 1, "Cochilo em volta rende o dobro."),
    ficha(Tipo::Relogio, 0, [4, 0, 2, 0, 0], 12.0, 1, "O dia ganha meio minuto."),
    ficha(Tipo::Bola, 0, [4, 0, 2, 0, 0], 12.0, 1, "Acende sozinha, toda noite."),
    ficha(Tipo::Barril, 2, [4, 0, 1, 0, 0], 8.0, 4, "Alguém vai se esconder aqui. Melhor saber onde."),
    ficha(Tipo::Predio, 4, [12, 10, 9, 0, 0], 34.0, 3, "Três camas por andar. Solte outra caixinha em cima."),
];

/// O que só enfeita. Fica pronto na hora e cada cópia custa o mesmo.
pub const ENFEITES: [Ficha; 11] = [
    ficha(Tipo::Cerca, 1, [1, 0, 0, 0, 0], 0.0, 40, "Emenda sozinha na ponta da outra."),
    ficha(Tipo::Flores, 1, [0, 1, 0, 0, 0], 0.0, 12, "Casa perto de flor acorda de bom humor."),
    ficha(Tipo::Dedal, 1, [0, 0, 1, 0, 0], 0.0, 12, "Um dedal, uma flor e muita opinião."),
    ficha(Tipo::BancoLapis, 2, [3, 0, 0, 0, 0], 0.0, 6, "Para sentar e ver os outros trabalharem."),
    ficha(Tipo::PosteVela, 2, [2, 0, 1, 0, 0], 0.0, 10, "Luz pequena, toda noite, sem vaga-lume."),
    ficha(Tipo::Pires, 3, [0, 0, 4, 0, 0], 0.0, 4, "Água para a lata que está longe do riacho."),
    ficha(Tipo::Sombrinha, 3, [3, 0, 3, 0, 0], 0.0, 6, "Faz sombra na lata e segura a neve."),
    ficha(Tipo::Bandeirinhas, 3, [2, 0, 2, 0, 0], 0.0, 8, "Todo dia vira festa. Ninguém sabe de quem."),
    ficha(Tipo::Catavento, 3, [2, 0, 2, 0, 0], 0.0, 6, "Gira e mostra para onde o vento vai."),
    ficha(Tipo::Espantalho, 4, [6, 0, 4, 0, 0], 0.0, 4, "Inseto não chega a seis passos dele."),
    ficha(Tipo::Boneco, 0, [0; 5], 0.0, 3, "Derrete quando o sol volta, e deixa o nariz: pimenta."),
];

/// O que um lugar mordido deixa de render, e quanto leva para remendar.
pub const MORDIDO: f32 = 0.15;
const REMENDA: f32 = 8.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Posto {
    pub lugar: u32,
    pub vaga: u8,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Lugar {
    pub id: u32,
    pub tipo: Tipo,
    pub p: Vec2,
    pub giro: f32,
    /// Quanto da obra já foi feito, 0 a 1.
    pub obra: f32,
    /// Aceso nesta noite.
    pub aceso: bool,
    /// Segundos que faltam: de corda no moinho, de descanso na sineta e na catapulta.
    pub conta: f32,
    /// Pedaço já feito da próxima peça do moinho, 0 a 1.
    pub monte: f32,
    /// Quem deu o último cochilo aqui.
    pub de: String,
    #[serde(default)]
    pub feitio: u8,
    /// Melhorias já feitas, ou andares em cima do primeiro. 0 = como nasceu.
    #[serde(default)]
    pub nivel: u8,
    /// Melhoria em andamento: quanto já foi feito, 0 a 1. O lugar segue funcionando.
    #[serde(default)]
    pub reforma: Option<f32>,
    /// Quanto os insetos já roeram. Em 1 está quebrado e não funciona.
    #[serde(default)]
    pub dano: f32,
    /// Conserto em andamento, 0 a 1.
    #[serde(default)]
    pub conserto: Option<f32>,
    /// O conserto é sem material: vai no barbante e demora o dobro.
    #[serde(default)]
    pub improviso: bool,
    /// Um pano tapa a mordida de hoje. Fica à vista até o sol nascer.
    #[serde(default)]
    pub remendo: bool,
    /// Neve juntada em cima, 0 a 1: atrapalha quem trabalha aqui.
    #[serde(default)]
    pub neve: f32,
    /// Pintura e enfeites que o jogador pôs na casa.
    #[serde(default)]
    pub cara: Cara,
    /// O que o lugar ganha por estar onde está: produção a mais, ou ânimo por noite nas casas.
    #[serde(skip)]
    pub bonus: f32,
    /// Tem sombra por cima: a neve não assenta aqui.
    #[serde(skip)]
    pub coberto: bool,
}

impl Lugar {
    pub fn novo(id: u32, tipo: Tipo, p: Vec2, giro: f32) -> Self {
        Lugar { id, tipo, p, giro, obra: 1.0, aceso: false, conta: 0.0, monte: 0.0, de: String::new(), feitio: 0, nivel: 0, reforma: None, dano: 0.0, conserto: None, improviso: false, remendo: false, neve: 0.0, cara: Cara::default(), bonus: 0.0, coberto: false }
    }
    /// De pé e funcionando.
    pub fn pronto(&self) -> bool {
        self.obra >= 1.0 && !self.quebrado()
    }
    pub fn quebrado(&self) -> bool {
        self.dano >= 1.0
    }
    /// Mordido, mas de pé: rende menos até alguém passar com a agulha.
    pub fn mordido(&self) -> bool {
        self.dano > 0.0 && !self.quebrado()
    }
    /// Quanto uma mordida deixa render.
    pub fn firmeza(&self) -> f32 {
        if self.mordido() { 1.0 - MORDIDO } else { 1.0 }
    }
    /// Predinho com mais que o térreo, contando o andar que ainda está subindo.
    pub fn tem_andar_em_cima(&self) -> bool {
        self.tipo == Tipo::Predio && (self.nivel > 0 || self.reforma.is_some())
    }
    /// Tem serviço de martelo aqui, e quanto dele já foi: obra nova, conserto ou melhoria.
    pub fn em_obra(&self) -> Option<f32> {
        if self.obra < 1.0 { Some(self.obra) } else { self.conserto.or(self.reforma) }
    }
    /// Segundos que um gnomo sozinho leva no serviço de martelo de agora.
    pub fn demora(&self) -> f32 {
        let base = self.tipo.ficha().map_or(30.0, |f| f.obra.max(6.0));
        if self.obra < 1.0 {
            base
        } else if self.conserto.is_some() && self.mordido() {
            REMENDA
        } else if self.conserto.is_some() {
            base * if self.improviso { 0.9 } else { 0.45 }
        } else {
            self.tipo.nivel(self.nivel + 1).map_or(base, |n| n.obra)
        }
    }
    /// O que o posto rende neste nível: cada um é 25% mais ligeiro que o de antes e enche uma carga maior.
    pub fn rende(&self) -> Option<Rende> {
        self.tipo.rende().map(|r| Rende { tempo: r.tempo * 0.8f32.powi(i32::from(self.nivel)), lote: r.lote + u32::from(self.nivel), ..r })
    }
    /// Quantos dormem aqui à noite.
    pub fn camas(&self) -> usize {
        let n = usize::from(self.nivel);
        match self.tipo {
            Tipo::Bota => 6 + 2 * n,
            Tipo::CasaCogumelo => 2 + n,
            Tipo::Predio => 3 * (n + 1),
            _ => 0,
        }
    }
    /// Alcance da luz à noite, com a das lanternas penduradas na casa.
    pub fn luz(&self) -> f32 {
        self.tipo.luz().max(if self.cara.tem(Adorno::Lanternas) { 3.5 } else { 0.0 })
    }
    pub fn modelo(&self) -> &'static str {
        self.tipo.no_feitio(self.feitio)
    }
    /// Do chão do modelo (x, z) para o chão da vila.
    pub fn no_mundo(&self, q: Vec2) -> Vec2 {
        let f = rumo(self.giro);
        self.p + vec2(f.y, -f.x) * q.x + f * q.y
    }
}

/// O que a simulação precisa saber de um modelo 3D.
#[derive(Clone, Debug, Default)]
pub struct Molde {
    /// Círculos fechados no chão: x, z, raio.
    pub pegada: Vec<Vec3>,
    /// Pontos de uso: nome, posição e direção do olhar em graus.
    pub pontos: Vec<(String, Vec3, f32)>,
}

/// Um molde por tipo de lugar.
#[derive(Clone, Debug, Default)]
pub struct Moldes(Vec<Molde>);

impl Moldes {
    pub fn novo(de: impl FnMut(Tipo) -> Molde) -> Self {
        Moldes(Tipo::TODOS.into_iter().map(de).collect())
    }
    pub fn de(&self, t: Tipo) -> &Molde {
        &self.0[t as usize]
    }
    /// Ponto de uso já no mundo: chão, altura e direção. Se o modelo não tem o ponto, a frente dele.
    pub fn ponto(&self, l: &Lugar, nome: &str) -> (Vec2, f32, f32) {
        match self.de(l.tipo).pontos.iter().find(|x| x.0 == nome) {
            Some((_, p, g)) => (l.no_mundo(vec2(p.x, p.z)), p.y, l.giro + g),
            None => (l.no_mundo(vec2(0.0, l.tipo.raio())), 0.0, l.giro + 180.0),
        }
    }
    /// Moldes simples, para os testes rodarem sem construir nenhum modelo.
    pub fn de_teste() -> Self {
        Moldes::novo(|t| {
            let r = t.raio();
            let mut m = Molde::default();
            if !matches!(t, Tipo::Ponte | Tipo::Rede | Tipo::Flores) {
                m.pegada.push(vec3(0.0, 0.0, if t == Tipo::Fogueira { 1.5 } else { r * 0.72 }));
            }
            let mut por = |nome: &str, x: f32, y: f32, z: f32, g: f32| m.pontos.push((nome.into(), vec3(x, y, z), g));
            let alto = match t {
                Tipo::Canteiro => 0.3,
                Tipo::Mirante => 2.6,
                _ => 0.0,
            };
            por("posto1", -r * 0.35, alto, r * 0.85, 180.0);
            por("posto2", r * 0.35, alto, r * 0.85, 180.0);
            por("entrega", 0.0, 0.0, r * 0.8, 180.0);
            por("porta", 0.0, 0.0, r * 0.8, 180.0);
            por("esconde", 0.0, 0.0, 0.0, 0.0);
            por("cama1", 0.0, 0.6, 0.0, 90.0);
            por("senta1", 0.0, 0.35, r * 0.8, 0.0);
            m
        })
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn tabela_esta_na_ordem_do_enum() {
        for (k, (t, _)) in TABELA.iter().enumerate() {
            assert_eq!(*t as usize, k, "{t:?} fora do lugar");
        }
    }

    /// Subir de nível sempre vale: mais ligeiro ou mais cama, e o preço cresce.
    #[test]
    fn todo_nivel_melhora_e_custa_mais() {
        for t in Tipo::TODOS {
            let mut l = Lugar::novo(1, t, Vec2::ZERO, 0.0);
            let mut antes = (l.camas(), l.rende().map_or(9e9, |r| r.tempo), 0);
            for n in 1..5 {
                let Some(q) = t.nivel(n) else { break };
                l.nivel = n;
                let agora = (l.camas(), l.rende().map_or(9e9, |r| r.tempo), q.custo.iter().sum::<u32>());
                assert!(agora.0 > antes.0 || agora.1 < antes.1, "{t:?} nível {n} não muda nada");
                assert!(agora.2 > antes.2, "{t:?} nível {n} ficou de graça");
                antes = agora;
            }
            assert_eq!(t.ficha().is_some_and(|f| f.obra == 0.0), t.enfeite(), "{t:?}: só enfeite fica pronto na hora");
        }
        assert!(Tipo::Predio.nivel(4).is_none() && Tipo::Moinho.nivel(1).is_none());
    }

    /// O predinho existe para isto: mais gente em menos chão.
    #[test]
    fn predinho_guarda_mais_gente_por_chao_que_a_casa() {
        let (mut casa, mut predio) = (Lugar::novo(1, Tipo::CasaCogumelo, Vec2::ZERO, 0.0), Lugar::novo(2, Tipo::Predio, Vec2::ZERO, 0.0));
        (casa.nivel, predio.nivel) = (2, 3);
        let por_chao = |l: &Lugar| l.camas() as f32 / l.tipo.raio().powi(2);
        assert!(por_chao(&predio) > por_chao(&casa) * 3.0);
        // E a cama nele sai mais barata, mesmo com cada andar subindo de preço.
        let por_cama = |l: &Lugar| (0..=l.nivel).map(|n| if n == 0 { l.tipo.ficha().map_or(0, |f| f.custo.iter().sum::<u32>()) } else { l.tipo.nivel(n).map_or(0, |q| q.custo.iter().sum()) }).sum::<u32>() as f32 / l.camas() as f32;
        assert!(por_cama(&predio) < por_cama(&casa) * 0.7, "{} no predinho, {} na casa", por_cama(&predio), por_cama(&casa));
    }

    #[test]
    fn giro_do_lugar_bate_com_rumo() {
        let l = Lugar::novo(1, Tipo::Bota, vec2(3.0, 4.0), 90.0);
        assert!(l.no_mundo(vec2(0.0, 2.0)).distance(vec2(5.0, 4.0)) < 1e-4);
        assert!(l.no_mundo(vec2(2.0, 0.0)).distance(vec2(3.0, 2.0)) < 1e-4);
    }
}
