//! A vila em números: mapa, dia, gnomos, preguiça, ladrões, obras e desejos.
//!
//! Não sabe nada de janela, desenho ou som. O jogo chama `Mundo::passar(dt)` e as ações da mão
//! (`cutucar`, `pegar`, `soltar`, `construir`…) e lê de volta o estado e a lista de `Evento`.
//! Com a mesma semente e as mesmas ações, o resultado é sempre o mesmo.
pub mod bonus;
pub mod caminho;
pub mod casa;
pub mod castigo;
pub mod desejo;
pub mod falas;
pub mod gente;
pub mod inseto;
pub mod ladrao;
pub mod mao;
pub mod mapa;
pub mod mundo;
pub mod noite;
pub mod obra;
pub mod robo;
pub mod sopa;
pub mod tempo;
pub mod terreno;
pub mod vida;
pub mod volta;

pub use bonus::Bonus;
pub use casa::{Adorno, Cara, Pintura, TINTAS};
pub use castigo::Ato;
pub use desejo::{DESEJOS, Desejo};
pub use gente::{Fase, Fazer, Gnomo, Jeito, Motivo};
pub use inseto::{Bichos, Bote, Inseto, Praga};
pub use ladrao::{Ladrao, Meia, Noite, Trama};
pub use mapa::{Enfeite, Mapa};
pub use mundo::{Mundo, Parte, Preso, RUNAS, Runa};
pub use obra::{ENFEITES, Ficha, Lugar, Molde, Moldes, OBRAS, Posto, Tipo};
pub use sopa::{Efeito, Ingrediente, RECEITAS};
pub use tempo::Tempo;
pub use terreno::{Coisa, Pincel};

use glam::Vec2;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Recurso {
    Lenha,
    Cogumelo,
    Tralha,
    Vagalume,
    Fe,
}
impl Recurso {
    pub const TODOS: [Recurso; 5] = [Recurso::Lenha, Recurso::Cogumelo, Recurso::Tralha, Recurso::Vagalume, Recurso::Fe];
    pub fn nome(self) -> &'static str {
        ["Lenha", "Cogumelos", "Tralha", "Vaga-lumes", "Fé"][self as usize]
    }
}

/// O que o jogo mostra, toca ou escreve. Some depois de lido.
#[derive(Clone, Debug, PartialEq)]
pub enum Evento {
    Cutucou { g: u32, certo: bool },
    Achou { g: u32 },
    Acordou { g: u32 },
    Pegou { g: u32 },
    Soltou { g: u32, posto: bool },
    Caiu { g: u32 },
    Molhou { g: u32, p: Vec2 },
    Fala { g: u32, texto: String, humor: Humor },
    /// Algo entrou no estoque; `alto` é a altura de onde saiu.
    Ganhou { r: Recurso, n: u32, p: Vec2, alto: f32 },
    Produziu { g: u32, r: Recurso },
    Faixa { titulo: String, sub: String, tom: Tom },
    Aviso { texto: String, tom: Tom },
    Parte(mundo::Parte),
    /// Pegaram no martelo: obra nova, melhoria ou conserto.
    ObraNova(u32),
    ObraPronta(u32),
    /// Enfeite novo na vila.
    Enfeitou(u32),
    /// Uma coisa mudou para este ponto.
    Mudou(Vec2),
    /// Varreram a neve deste posto.
    Varreu(u32),
    Desejo(usize),
    Chegou(u32),
    Revelou(u32),
    Ultimo { g: u32, p: Vec2 },
    LadraoChegou(u32),
    CutucouLadrao(u32),
    LadraoPegou { l: u32, r: Recurso, n: u32 },
    LadraoRoubou { l: u32, r: Recurso, n: u32 },
    /// Perdeu a coragem e foi pego.
    LadraoCaiu { l: u32, largou: bool },
    /// A vila fincou a estaca e pôs o ladrão nela.
    Estaca { l: u32, p: Vec2 },
    /// Acabou o castigo.
    LadraoSolto(u32),
    LampiaoApagou(u32),
    LampiaoAcendeu(u32),
    Tiro { de: Vec2, para: Vec2, grande: bool },
    Sino(u32),
    Corda(u32),
    Runa(usize),
    Achado(Tipo),
    Recusou(String),
    Praga { praga: Praga, lado: usize },
    CutucouInseto(u32),
    /// Perdeu a coragem e foge, largando o que levava.
    InsetoFugiu { i: u32, p: Vec2, largou: u32 },
    InsetoPegou { i: u32, n: u32 },
    InsetoLevou { i: u32, n: u32 },
    /// Mais uma mordida nesta construção.
    Roeu(u32),
    Quebrou(u32),
    /// Costuraram um pano por cima da mordida.
    Remendou(u32),
    /// O espantalho deste número deu um susto.
    Espantou(u32),
    /// O toque arrumou o espantalho.
    Arrumou(u32),
    /// Um ingrediente chegou à despensa.
    Colheu { q: Ingrediente, p: Vec2 },
    PanelaNoFogo,
    /// A sopa desta receita está servida.
    Sopa(u8),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Humor {
    Neutro,
    Feliz,
    Bravo,
    Sonolento,
    Assustado,
    Triste,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Tom {
    Bom,
    Calmo,
    Perigo,
}

/// Direção no chão (0 = +Z, 90 = +X) a partir de graus.
pub fn rumo(graus: f32) -> Vec2 {
    let (s, c) = graus.to_radians().sin_cos();
    Vec2::new(s, c)
}

/// Graus de uma direção no chão, na mesma convenção de `rumo`.
pub fn graus(d: Vec2) -> f32 {
    d.x.atan2(d.y).to_degrees()
}
