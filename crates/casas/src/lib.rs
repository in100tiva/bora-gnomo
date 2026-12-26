//! Moradias: a bota, a casa de cogumelo, a rede e a cama de estojo.
use forja::prelude::*;

mod bota;
mod cama_estojo;
mod casa_cogumelo;
pub mod comum;
mod rede;

use bota::andares as na_bota;
pub use bota::bota;
pub use cama_estojo::cama_estojo;
use casa_cogumelo::andares as na_casa;
pub use casa_cogumelo::{CASAS_COGUMELO, casa_cogumelo, casa_cogumelo_b, casa_cogumelo_c};
pub use rede::rede;

/// Nome e função de cada modelo, para a vitrine e para o jogo.
pub const CATALOGO: &[Verbete] = &[
    ("bota", bota),
    ("casa_cogumelo", casa_cogumelo),
    ("casa_cogumelo_b", casa_cogumelo_b),
    ("casa_cogumelo_c", casa_cogumelo_c),
    ("rede", rede),
    ("cama_estojo", cama_estojo),
    // O que se soma por cima: melhorias, e os enfeites que seguem a volta de cada casa.
    ("bota_n2", na_bota::bota_n2),
    ("bota_n3", na_bota::bota_n3),
    ("casa_n2", na_casa::casa_n2),
    ("casa_n2_b", na_casa::casa_n2_b),
    ("casa_n2_c", na_casa::casa_n2_c),
    ("casa_n3", na_casa::casa_n3),
    ("casa_n3_b", na_casa::casa_n3_b),
    ("casa_n3_c", na_casa::casa_n3_c),
    ("adorno_lanternas_bota", na_bota::lanternas),
    ("adorno_lanternas_casa_cogumelo", na_casa::lanternas_a),
    ("adorno_lanternas_casa_cogumelo_b", na_casa::lanternas_b),
    ("adorno_lanternas_casa_cogumelo_c", na_casa::lanternas_c),
    ("adorno_bandeirinhas_bota", na_bota::bandeirinhas),
    ("adorno_bandeirinhas_casa_cogumelo", na_casa::bandeirinhas_a),
    ("adorno_bandeirinhas_casa_cogumelo_b", na_casa::bandeirinhas_b),
    ("adorno_bandeirinhas_casa_cogumelo_c", na_casa::bandeirinhas_c),
    ("adorno_trepadeira_bota", na_bota::trepadeira),
    ("adorno_trepadeira_casa_cogumelo", na_casa::trepadeira_a),
    ("adorno_trepadeira_casa_cogumelo_b", na_casa::trepadeira_b),
    ("adorno_trepadeira_casa_cogumelo_c", na_casa::trepadeira_c),
];

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn toda_moradia_sai_inteira_e_dentro_do_orcamento() {
        const ADORNOS: [&str; 5] = ["adorno_floreira", "adorno_catavento", "adorno_guirlanda", "adorno_correio", "adorno_laco"];
        let com = |nossos: &[&'static str], enfeita: bool| [nossos, if enfeita { &ADORNOS } else { &[] }].concat();
        let contrato = [
            ("bota", 60_000, 4, com(&["porta", "cama1", "fumaca"], true)),
            ("casa_cogumelo", 32_000, 3, com(&["porta", "fumaca"], true)),
            ("casa_cogumelo_b", 32_000, 3, com(&["porta", "fumaca"], true)),
            ("casa_cogumelo_c", 32_000, 3, com(&["porta", "fumaca"], true)),
            ("rede", 14_000, 0, com(&["cama1"], false)),
            ("cama_estojo", 10_890, 0, com(&["cama1"], false)),
        ];
        for ((nome, fazer), (esperado, teto, luzes, pontos)) in CATALOGO.iter().zip(contrato) {
            assert_eq!(*nome, esperado);
            let m = fazer();
            let r = m.montada(0.0).inspecionar(0.4);
            assert!(r.problemas().is_empty(), "{nome}: {:?}", r.problemas());
            assert!((-0.4..=0.05).contains(&r.min.y), "{nome}: base em {}", r.min.y);
            assert!(m.triangulos() <= teto, "{nome}: {} triângulos, o teto é {teto}", m.triangulos());
            assert_eq!(m.luzes.len(), luzes, "{nome}: luzes");
            assert_eq!(m.pontos.iter().map(|p| p.nome).collect::<Vec<_>>(), pontos, "{nome}: pontos");
            assert!(!m.pegada.is_empty(), "{nome}: sem pegada");
            let pinta: &[&str] = if m.luzes.is_empty() { &[] } else { &["telhado", "parede", "porta"] };
            assert_eq!(m.partes.iter().map(|p| p.nome).collect::<Vec<_>>(), pinta, "{nome}: o que se pinta");
            assert!(m.partes.iter().all(|p| p.malha.triangulos() > 40), "{nome}: parte vazia");
        }
    }

    /// Melhoria e enfeite se somam à casa pronta: juntos não pode sobrar nada no ar, e cada um cabe no orçamento.
    #[test]
    fn todo_acrescimo_encosta_na_casa_dele() {
        let achar = |nome: &str| CATALOGO.iter().find(|x| x.0 == nome).unwrap_or_else(|| panic!("falta {nome}")).1();
        for casa in ["bota", CASAS_COGUMELO[0], CASAS_COGUMELO[1], CASAS_COGUMELO[2]] {
            let inteira = achar(casa).montada(0.0);
            let (raiz, irma) = if casa == "bota" { ("bota", "") } else { ("casa", &casa["casa_cogumelo".len()..]) };
            let niveis = ["n2", "n3"].map(|n| (format!("{raiz}_{n}{irma}"), 10_000));
            let enfeites = ["lanternas", "bandeirinhas", "trepadeira"].map(|n| (format!("adorno_{n}_{casa}"), 8_000));
            for (nome, teto) in niveis.into_iter().chain(enfeites) {
                let m = achar(&nome);
                assert!(m.triangulos() <= teto, "{nome}: {} triângulos", m.triangulos());
                let p = inteira.clone().com(m.montada(0.0)).inspecionar(0.12).problemas();
                assert!(p.is_empty(), "{nome}: {p:?}");
            }
        }
    }

    /// O jogo mede a casa pela primeira das irmãs: as outras têm de caber no lugar dela.
    #[test]
    fn casas_cogumelo_cabem_uma_no_lugar_da_outra() {
        let [a, b, c] = CASAS_COGUMELO.map(|nome| CATALOGO.iter().find(|x| x.0 == nome).unwrap().1());
        for m in [b, c] {
            assert_eq!(m.pegada, a.pegada, "{}", m.nome);
            assert_eq!(m.pontos[0].p, a.pontos[0].p, "{}: porta", m.nome);
            assert!(m.pontos[1].p.distance(a.pontos[1].p) < 0.3, "{}: fumaça em {}, a da primeira sai de {}", m.nome, m.pontos[1].p, a.pontos[1].p);
        }
    }
}
