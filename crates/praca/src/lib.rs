//! Fogueira, toca da tralha, pedra das runas, ponte e mobília da clareira.
use forja::prelude::*;

mod achados;
mod bancos;
mod barril;
mod caminho;
mod fogueira;
mod oficina;
mod pedra_runa;
mod ponte;
mod tralha;
mod varal;

pub use fogueira::chamas;

/// Nome e função de cada modelo, para a vitrine e para o jogo.
pub const CATALOGO: &[(&str, fn() -> Modelo)] = &[
    ("fogueira", fogueira::fogueira),
    ("fogueira_acesa", fogueira::fogueira_acesa),
    ("toca_tralha", tralha::toca_tralha),
    ("pedra_runa", pedra_runa::pedra_runa),
    ("ponte_regua", ponte::ponte_regua),
    ("barril", barril::barril),
    ("barril_deitado", barril::barril_deitado),
    ("banco_toco", bancos::banco_toco),
    ("banco_botao", bancos::banco_botao),
    ("banco_carretel", bancos::banco_carretel),
    ("banco_tora", bancos::banco_tora),
    ("banco_lapis", bancos::banco_lapis),
    ("cerca_fosforo", caminho::cerca_fosforo),
    ("placa", caminho::placa),
    ("varal", varal::varal),
    ("poste_vela", caminho::poste_vela),
];

#[cfg(test)]
mod testes {
    use super::*;

    /// Teto de triângulos de cada peça.
    fn teto(nome: &str) -> usize {
        match nome {
            "toca_tralha" => 40_000,
            "fogueira" | "fogueira_acesa" => 26_000,
            "pedra_runa" => 22_000,
            "ponte_regua" => 16_000,
            "varal" => 10_000,
            "barril" | "barril_deitado" => 8_000,
            "placa" => 6_000,
            "cerca_fosforo" | "poste_vela" => 3_000,
            _ => 4_000,
        }
    }

    #[test]
    fn tudo_inteiro_no_chao_e_no_orcamento() {
        for (nome, faz) in CATALOGO {
            let m = faz().montada(0.0);
            let r = m.inspecionar(0.4);
            assert!(r.problemas().is_empty(), "{nome}: {:?}", r.problemas());
            assert!((-0.4..=0.05).contains(&r.min.y), "{nome}: base em {}", r.min.y);
            assert!(m.triangulos() <= teto(nome), "{nome}: {} triângulos", m.triangulos());
            let outra = faz().montada(0.0);
            assert!(m.i == outra.i && m.v.iter().zip(&outra.v).all(|(a, b)| a.p == b.p && a.cor == b.cor), "{nome}: não sai igual duas vezes");
        }
        let chamas = chamas();
        assert_eq!(chamas.len(), 6);
        assert!(chamas.iter().all(|c| c.triangulos() <= 900), "chama pesada demais");
    }
}
