//! Moradias: a bota, a casa de cogumelo, a rede e a cama de estojo.
use forja::prelude::*;

mod bota;
mod cama_estojo;
mod casa_cogumelo;
mod comum;
mod rede;

pub use bota::bota;
pub use cama_estojo::cama_estojo;
pub use casa_cogumelo::{CASAS_COGUMELO, casa_cogumelo, casa_cogumelo_b, casa_cogumelo_c};
pub use rede::rede;

/// Nome e função de cada modelo, para a vitrine e para o jogo.
pub const CATALOGO: &[(&str, fn() -> Modelo)] = &[
    ("bota", bota),
    ("casa_cogumelo", casa_cogumelo),
    ("casa_cogumelo_b", casa_cogumelo_b),
    ("casa_cogumelo_c", casa_cogumelo_c),
    ("rede", rede),
    ("cama_estojo", cama_estojo),
];

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn toda_moradia_sai_inteira_e_dentro_do_orcamento() {
        let contrato: [(&str, usize, usize, &[&str]); 6] = [
            ("bota", 60_000, 4, &["porta", "cama1", "fumaca"]),
            ("casa_cogumelo", 32_000, 3, &["porta", "fumaca"]),
            ("casa_cogumelo_b", 32_000, 3, &["porta", "fumaca"]),
            ("casa_cogumelo_c", 32_000, 3, &["porta", "fumaca"]),
            ("rede", 14_000, 0, &["cama1"]),
            ("cama_estojo", 10_890, 0, &["cama1"]),
        ];
        assert_eq!(CATALOGO.len(), contrato.len());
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
