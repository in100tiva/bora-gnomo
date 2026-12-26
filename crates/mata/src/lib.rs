//! Árvores gigantes, raízes, pedras, moitas e o mato miúdo.
use forja::prelude::*;

mod achados;
mod adorno;
mod arvores;
mod caidos;
mod folhas;
mod lenho;
mod miudo;
mod moitas;
mod pedras;

/// Nome e função de cada modelo, para a vitrine e para o jogo.
pub const CATALOGO: &[Verbete] = &[
    ("arvore_a", arvores::arvore_a),
    ("arvore_b", arvores::arvore_b),
    ("arvore_c", arvores::arvore_c),
    ("arvore_d", arvores::arvore_d),
    ("raiz_arco", caidos::raiz_arco),
    ("tronco_oco", caidos::tronco_oco),
    ("toco_velho", caidos::toco_velho),
    ("galho_caido", caidos::galho_caido),
    ("moita_tunel", moitas::moita_tunel),
    ("moita_a", moitas::moita_a),
    ("moita_b", moitas::moita_b),
    ("samambaia_grande", moitas::samambaia_grande),
    ("pedra_a", pedras::pedra_a),
    ("pedra_b", pedras::pedra_b),
    ("pedra_c", pedras::pedra_c),
    ("pedras_rio", pedras::pedras_rio),
    ("pinha", achados::pinha),
    ("bolotas", achados::bolotas),
    ("pena", achados::pena),
    ("casca_ovo", achados::casca_ovo),
];

/// Nome, malha e quantos nascem por u² de clareira.
pub type Mato = (&'static str, fn() -> Malha, f32);
/// Mato miúdo, desenhado aos milhares. O motor mostra os dois lados de cada triângulo, então não use `dois_lados`.
pub const MIUDO: &[Mato] = &[
    ("grama_a", miudo::grama_a, 3.0),
    ("grama_b", miudo::grama_b, 3.4),
    ("grama_c", miudo::grama_c, 1.6),
    ("capim", miudo::capim, 0.35),
    ("trevo", miudo::trevo, 1.8),
    ("folhagem", miudo::folhagem, 0.24),
    ("samambaia", miudo::samambaia, 0.14),
    ("flor_branca", miudo::flor_branca, 0.20),
    ("flor_azul", miudo::flor_azul, 0.16),
    ("flor_amarela", miudo::flor_amarela, 0.14),
    ("folha_seca_a", miudo::folha_seca_a, 0.18),
    ("folha_seca_b", miudo::folha_seca_b, 0.16),
    ("folha_seca_c", miudo::folha_seca_c, 0.14),
    ("graveto", miudo::graveto, 0.15),
    ("cogumelinhos_a", miudo::cogumelinhos_a, 0.03),
    ("cogumelinhos_b", miudo::cogumelinhos_b, 0.04),
];

#[cfg(test)]
mod testes {
    use super::*;

    /// Teto de triângulos de cada planta miúda, na ordem de `MIUDO`.
    const MIUDOS: [(&str, usize); 16] = [
        ("grama_a", 30),
        ("grama_b", 30),
        ("grama_c", 30),
        ("capim", 40),
        ("trevo", 60),
        ("folhagem", 220),
        ("samambaia", 160),
        ("flor_branca", 90),
        ("flor_azul", 90),
        ("flor_amarela", 90),
        ("folha_seca_a", 16),
        ("folha_seca_b", 16),
        ("folha_seca_c", 16),
        ("graveto", 24),
        ("cogumelinhos_a", 150),
        ("cogumelinhos_b", 150),
    ];

    #[test]
    fn tudo_inteiro_no_chao_e_no_orcamento() {
        for (nome, faz) in CATALOGO {
            let m = faz();
            let (fundo, teto) = match *nome {
                n if n.starts_with("arvore") => (-0.8, 20_000),
                "raiz_arco" | "tronco_oco" | "toco_velho" | "galho_caido" | "moita_tunel" | "moita_a" | "moita_b" => (-0.4, 12_000),
                "samambaia_grande" => (-0.4, 7_000),
                _ => (-0.4, 4_000),
            };
            let cheia = m.montada(0.0);
            let problemas = cheia.inspecionar(0.4).problemas();
            assert!(problemas.is_empty(), "{nome}: {problemas:?}");
            let base = cheia.limites().0.y;
            assert!((fundo..=0.05).contains(&base), "{nome}: base em {base} u");
            assert!(m.triangulos() <= teto, "{nome}: {} triângulos", m.triangulos());
        }
        let mut campo = 0.0;
        for ((nome, faz, por_u2), (esperado, teto)) in MIUDO.iter().zip(MIUDOS) {
            let m = faz();
            assert_eq!(*nome, esperado);
            assert!(m.triangulos() <= teto, "{nome}: {} triângulos", m.triangulos());
            // O que encosta no chão não balança.
            assert!(m.v.iter().all(|v| v.p.y > 0.01 || v.vento < 0.05), "{nome}: pé solto ao vento");
            campo += m.triangulos() as f32 * por_u2;
        }
        assert!(campo * 28.0 * 28.0 < 450_000.0, "campo de {campo} triângulos por u²");
    }
}
