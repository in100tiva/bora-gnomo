//! Lugares de serviço: galpão, estoques, lenheiro, canteiro na lata e mesa de costura.
use forja::prelude::*;

mod canteiro;
mod cogumelo;
mod costura;
mod estoque;
mod galpao;
mod lenheiro;
mod oficina;

pub use canteiro::CANTEIROS;

/// Nome e função de cada modelo, para a vitrine e para o jogo.
pub const CATALOGO: &[(&str, fn() -> Modelo)] = &[
    ("galpao", galpao::galpao),
    ("estoque_lenha", estoque::lenha),
    ("estoque_cogumelo", estoque::cogumelos),
    ("estoque_tralha", estoque::tralha),
    ("lenheiro", lenheiro::lenheiro),
    ("canteiro", canteiro::canteiro),
    ("canteiro_b", canteiro::canteiro_b),
    ("canteiro_c", canteiro::canteiro_c),
    ("mesa_costura", costura::mesa_costura),
];

#[cfg(test)]
mod testes {
    use super::*;

    /// Teto de triângulos, partes móveis, pontos e luzes de cada peça, na ordem do catálogo.
    const COMBINADO: [(usize, usize, &[&str], usize); 9] = [
        (36_000, 0, &["entrega", "cama1", "esconde"], 1),
        (9_000, 6, &[], 0),
        (9_000, 6, &[], 0),
        (9_000, 6, &[], 0),
        (34_000, 0, &["posto1", "posto2", "cama1"], 0),
        (26_000, 8, &["posto1", "posto2"], 0),
        (26_000, 8, &["posto1", "posto2"], 0),
        (26_000, 8, &["posto1", "posto2"], 0),
        (12_000, 0, &["posto1"], 0),
    ];

    #[test]
    fn catalogo_no_combinado() {
        assert_eq!(CATALOGO.len(), COMBINADO.len());
        for (&(nome, faz), (teto, partes, pontos, luzes)) in CATALOGO.iter().zip(COMBINADO) {
            let m = faz();
            let r = m.montada(0.0).inspecionar(0.4);
            assert!(r.problemas().is_empty(), "{nome}: {:?}", r.problemas());
            assert!((-0.4..=0.05).contains(&r.min.y), "{nome}: base em {}", r.min.y);
            assert!(m.triangulos() <= teto, "{nome}: {} triângulos", m.triangulos());
            let raiz = if CANTEIROS.contains(&nome) { "muda" } else { "n" };
            let nomes: Vec<String> = (1..=partes).map(|k| format!("{raiz}{k}")).collect();
            assert_eq!(m.partes.iter().map(|p| p.nome).collect::<Vec<_>>(), nomes, "{nome}");
            assert_eq!(m.pontos.iter().map(|p| p.nome).collect::<Vec<_>>(), pontos, "{nome}");
            assert_eq!(m.luzes.len(), luzes, "{nome}");
            assert!(!m.pegada.is_empty(), "{nome} sem pegada");
        }
    }
}
