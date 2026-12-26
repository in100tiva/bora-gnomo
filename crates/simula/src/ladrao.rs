//! O Bando da Meia-Noite: quem são, por onde vêm e o plano de cada noite.
use crate::Recurso;
use forja::ruido::Dado;
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Meia {
    Fina,
    Meiao,
    PeFrio,
    Chule,
}

impl Meia {
    pub const TODAS: [Meia; 4] = [Meia::Fina, Meia::Meiao, Meia::PeFrio, Meia::Chule];
    pub fn nome(self) -> &'static str {
        ["Meia-Fina", "Meião", "Pé-Frio", "Chulé"][self as usize]
    }
    /// Como espantar, para o livro e para a dica.
    pub fn truque(self) -> &'static str {
        match self {
            Meia::Fina => "Rápida. Um cutucão e ela larga tudo.",
            Meia::Meiao => "Pesado. Cutucão não resolve: pegue e arremesse.",
            Meia::PeFrio => "Apaga lampião. Solte um vaga-lume no Pé-Frio com o botão direito.",
            Meia::Chule => "Fede e espanta todo mundo. Abane com a mão.",
        }
    }
    pub fn vel(self) -> f32 {
        match self {
            Meia::Fina => 3.0,
            Meia::Meiao => 1.5,
            Meia::PeFrio => 2.0,
            Meia::Chule => 1.8,
        }
    }
    /// Quantos sustos aguenta antes de fugir.
    pub fn coragem(self) -> f32 {
        match self {
            Meia::Fina => 1.0,
            Meia::Meiao => 6.0,
            Meia::PeFrio | Meia::Chule => 3.0,
        }
    }
}

/// O que o ladrão está aprontando.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Trama {
    /// Só olha da borda e vai embora.
    Espiar,
    Chegar,
    /// Enchendo o saco, apagando a luz ou empesteando.
    Aprontar,
    Fugir,
    Mao,
    Voar,
    /// Caiu do arremesso e está vendo estrela.
    Tonto,
    /// Foi pego: no chão, à espera da turma.
    Pego,
    /// Amarrado, levando a surra. As partes estão em `Ladrao::ato`.
    Estaca,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Ladrao {
    pub id: u32,
    pub meia: Meia,
    pub p: Vec2,
    pub alto: f32,
    pub giro: f32,
    pub vel: f32,
    pub v: Vec3,
    pub fazer: Trama,
    pub t: f32,
    pub rota: Vec<Vec2>,
    pub saque: Option<(Recurso, u32)>,
    /// Sustos que ainda aguenta.
    pub coragem: f32,
    /// Quanto dele se enxerga: 0 = só os olhos, 1 = inteiro.
    pub visto: f32,
    pub lado: usize,
    /// Lampião que vai apagar.
    pub alvo: Option<u32>,
    pub apagou: u8,
    /// Gnomo escondido no barril que ele carrega.
    pub refem: Option<u32>,
    /// A vila já deu o alarme por causa dele.
    pub percebido: bool,
    pub foi: bool,
    /// Onde fincam a estaca dele, e para onde ele fica virado. Continua aqui quando ele foge dela.
    #[serde(default)]
    pub estaca: Option<(Vec2, f32)>,
    /// Quanto já levou de gasolina, 0 a 1. Foge pingando.
    #[serde(default)]
    pub molhado: f32,
}

/// Plano da noite: por onde vêm, quem e quando.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Noite {
    pub lado: usize,
    pub outro: Option<usize>,
    /// Segundos depois do anoitecer, quem e de que lado.
    pub fila: Vec<(f32, Meia, usize)>,
    pub espia: bool,
    /// Quantos já vieram nesta noite.
    pub veio: u32,
    /// Estoque no começo da noite e o que já foi levado: ninguém leva mais de um quinto.
    pub tinha: [u32; 5],
    pub levado: [u32; 5],
}

/// Noite do ataque grande da história.
pub const QUATRO_MEIAS: u32 = 10;

/// Quem vem na noite do dia `dia`.
pub fn planejar(dia: u32, tregua: bool, menos: usize, d: &mut Dado) -> Noite {
    use Meia::*;
    let mut quem: Vec<Meia> = match dia {
        _ if tregua => vec![],
        1 => vec![Fina],
        2 => vec![Fina],
        3 => vec![Fina, Fina],
        4 => vec![Fina, PeFrio],
        5 => vec![Fina, Meiao, Fina],
        7 => vec![Fina, PeFrio, Chule, Fina],
        9 => vec![Fina, Meiao, PeFrio, Fina, Fina],
        QUATRO_MEIAS => vec![Fina, PeFrio, Fina, Chule, Meiao, Fina, PeFrio, Meiao],
        6 | 8 | 11 => vec![],
        // Depois da história: cresce devagar, com folga de quatro em quatro noites.
        _ if dia % 4 == 3 => vec![],
        _ => (0..(4 + (dia - 12) / 3).min(12)).map(|_| *d.escolhe(&[Fina, Fina, Fina, PeFrio, Meiao, Chule])).collect(),
    };
    if dia > 1 {
        quem.truncate(quem.len().saturating_sub(menos).max(usize::from(!quem.is_empty())));
    }
    let lado = d.indice(4);
    let outro = (quem.len() >= 4).then(|| (lado + 1 + d.indice(3)) % 4);
    let n = quem.len().max(1) as f32;
    let fila = quem
        .iter()
        .enumerate()
        .map(|(k, m)| {
            let de = if k % 3 == 1 { outro.unwrap_or(lado) } else { lado };
            (9.0 + 34.0 * k as f32 / n + d.f() * 3.0, *m, de)
        })
        .collect();
    Noite { lado, outro, fila, espia: dia == 1, ..Default::default() }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn noites_crescem_e_tem_folga() {
        let mut d = Dado::novo(9);
        assert!(planejar(1, false, 0, &mut d).espia);
        assert_eq!(planejar(6, false, 0, &mut d).fila.len(), 0);
        let grande = planejar(QUATRO_MEIAS, false, 0, &mut d);
        assert!(Meia::TODAS.iter().all(|m| grande.fila.iter().any(|f| f.1 == *m)));
        assert_eq!(planejar(QUATRO_MEIAS, true, 0, &mut d).fila.len(), 0);
        assert_eq!(planejar(3, false, 1, &mut d).fila.len(), 1);
        for dia in 12..60 {
            let n = planejar(dia, false, 0, &mut d);
            assert!(n.fila.len() <= 12 && n.fila.iter().all(|f| f.0 < 60.0));
        }
    }
}
