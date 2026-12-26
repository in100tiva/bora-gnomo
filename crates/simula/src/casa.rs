//! A cara de cada casa: pintura do telhado, da parede e da porta, e o que se pendura nela.
use crate::mundo::Mundo;
use crate::{Evento, falas};
use serde::{Deserialize, Serialize};

/// O que se pinta. A ordem é a de `Cara::cores`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pintura {
    Telhado,
    Parede,
    Porta,
}

impl Pintura {
    pub const TODAS: [Pintura; 3] = [Pintura::Telhado, Pintura::Parede, Pintura::Porta];
    pub fn nome(self) -> &'static str {
        ["Telhado", "Parede", "Porta"][self as usize]
    }
    /// Nome da parte do modelo 3D que recebe esta tinta.
    pub fn parte(self) -> &'static str {
        ["telhado", "parede", "porta"][self as usize]
    }
}

/// Tintas do pote, em 0xRRGGBB. A 0 é a cor com que a casa nasceu.
pub const TINTAS: [(&str, u32); 10] = [
    ("Como nasceu", 0),
    ("Tomate", 0xB2432F),
    ("Abóbora", 0xC97A33),
    ("Mel", 0xCFA645),
    ("Musgo", 0x71803E),
    ("Riacho", 0x3F7C80),
    ("Anil", 0x47608F),
    ("Ameixa", 0x74496B),
    ("Rosa-pele", 0xC98A7A),
    ("Osso", 0xD8CBAA),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Adorno {
    Lanternas,
    Bandeirinhas,
    Floreira,
    Trepadeira,
    Catavento,
    Guirlanda,
    Correio,
    Laco,
}

impl Adorno {
    pub const TODOS: [Adorno; 8] = [Adorno::Lanternas, Adorno::Bandeirinhas, Adorno::Floreira, Adorno::Trepadeira, Adorno::Catavento, Adorno::Guirlanda, Adorno::Correio, Adorno::Laco];
    /// Nome, modelo e preço.
    fn linha(self) -> (&'static str, &'static str, [u32; 5]) {
        match self {
            Adorno::Lanternas => ("Lanternas de vaga-lume", "adorno_lanternas", [1, 0, 0, 2, 0]),
            Adorno::Bandeirinhas => ("Bandeirinhas", "adorno_bandeirinhas", [0, 0, 2, 0, 0]),
            Adorno::Floreira => ("Floreira", "adorno_floreira", [2, 1, 0, 0, 0]),
            Adorno::Trepadeira => ("Trepadeira", "adorno_trepadeira", [0, 1, 0, 0, 0]),
            Adorno::Catavento => ("Cata-vento", "adorno_catavento", [1, 0, 1, 0, 0]),
            Adorno::Guirlanda => ("Guirlanda", "adorno_guirlanda", [1, 1, 0, 0, 0]),
            Adorno::Correio => ("Caixa de correio", "adorno_correio", [2, 0, 1, 0, 0]),
            Adorno::Laco => ("Laço de fita", "adorno_laco", [0, 0, 1, 0, 0]),
        }
    }
    pub fn nome(self) -> &'static str {
        self.linha().0
    }
    pub fn modelo(self) -> &'static str {
        self.linha().1
    }
    pub fn custo(self) -> [u32; 5] {
        self.linha().2
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Cara {
    /// Tinta do telhado, da parede e da porta: índice em `TINTAS`.
    pub cores: [u8; 3],
    /// Um bit por `Adorno`.
    pub adornos: u8,
}

impl Cara {
    pub fn tem(&self, a: Adorno) -> bool {
        self.adornos & (1 << a as u8) != 0
    }
    pub fn quantos(&self) -> u32 {
        self.adornos.count_ones()
    }
    pub(crate) fn certa(&self) -> bool {
        self.cores.iter().all(|c| usize::from(*c) < TINTAS.len())
    }
}

/// Ânimo que cada enfeite pendurado dá por noite a quem dorme na casa.
pub const MIMO: f32 = 0.15;

impl Mundo {
    /// Pinta uma parte da casa. É de graça.
    pub fn pintar(&mut self, id: u32, parte: Pintura, tinta: u8) -> bool {
        let Some(l) = self.lugar_mut(id).filter(|l| l.tipo.casa() && usize::from(tinta) < TINTAS.len()) else { return false };
        let mudou = std::mem::replace(&mut l.cara.cores[parte as usize], tinta) != tinta;
        self.contas.caras += u32::from(mudou);
        mudou
    }

    /// Pendura o enfeite na casa ou, se já está lá, tira.
    pub fn adornar(&mut self, id: u32, a: Adorno) -> Result<bool, String> {
        let Some(l) = self.lugar(id).filter(|l| l.tipo.casa() && l.obra >= 1.0) else { return Err("Só casa pronta ganha enfeite".into()) };
        let tinha = l.cara.tem(a);
        if !tinha && !self.gastar(a.custo()) {
            let aviso = format!("{}.", falas::falta(&a.custo(), &self.estoque));
            self.eventos.push(Evento::Recusou(aviso.clone()));
            return Err(aviso);
        }
        if let Some(l) = self.lugar_mut(id) {
            l.cara.adornos ^= 1 << a as u8;
        }
        self.contas.caras += u32::from(!tinha);
        Ok(!tinha)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::obra::{Lugar, Moldes, Tipo};
    use glam::vec2;

    #[test]
    fn cada_casa_guarda_a_sua_cara_e_ela_volta_do_arquivo() {
        let mut m = Mundo::novo(1, Moldes::de_teste());
        m.lugares.push(Lugar::novo(900, Tipo::CasaCogumelo, vec2(2.0, 9.0), 0.0));
        assert!(m.pintar(900, Pintura::Telhado, 6) && m.pintar(900, Pintura::Porta, 2));
        assert!(!m.pintar(900, Pintura::Parede, 99) && !m.pintar(1, Pintura::Telhado, 3), "tinta que não existe, ou fogueira pintada");
        m.estoque = [1, 0, 0, 2, 0];
        assert_eq!(m.adornar(900, Adorno::Lanternas), Ok(true));
        assert_eq!(m.estoque, [0; 5]);
        assert!(m.adornar(900, Adorno::Floreira).is_err(), "floreira fiada");
        let n = Mundo::abrir(&m.salvar(), Moldes::de_teste()).expect("abre");
        let l = n.lugar(900).expect("a casa");
        assert_eq!((l.cara.cores, l.cara.quantos()), ([6, 0, 2], 1));
        assert!(l.luz() > 3.0 && l.cara.tem(Adorno::Lanternas), "a lanterna não acende");
        // Tirar é de graça e apaga.
        assert_eq!(m.adornar(900, Adorno::Lanternas), Ok(false));
        assert!(m.lugar(900).is_some_and(|l| l.luz() == 0.0));
    }

    #[test]
    fn quem_dorme_em_casa_enfeitada_acorda_melhor() {
        let animo = |enfeitada: bool| {
            let mut m = Mundo::novo(3, Moldes::de_teste());
            if enfeitada {
                m.lugares[1].cara.adornos = 0xFF;
            }
            m.gnomos.iter_mut().for_each(|g| (g.disposicao, g.fazer) = (3.0, crate::Fazer::Dormir(Some(2))));
            (m.parte, m.hora) = (crate::Parte::Noite, 49.99);
            m.trama.fila.clear();
            m.passar(0.05);
            assert_eq!(m.dia, 2);
            m.gnomos[0].disposicao
        };
        assert!((animo(true) - animo(false) - 8.0 * MIMO).abs() < 1e-3);
    }
}
