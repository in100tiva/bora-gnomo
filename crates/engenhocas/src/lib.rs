//! O que se constrói, o que se acha na mata, ferramentas, cargas e ícones.
use forja::prelude::*;

mod andaime;
mod banquinho;
mod bola_gude;
mod caixinha_musica;
mod cargas;
mod castigo;
mod catapulta;
mod cesto_roldana;
mod cogumelo_luz;
mod estilingue;
mod ferramentas;
mod icones;
mod lampiao;
mod mirante;
mod moinho;
pub mod oficina;
mod relogio_bolso;
mod sineta;

/// Nome e função de cada modelo, para a vitrine e para o jogo.
pub const CATALOGO: &[Verbete] = &[
    // O que o jogador constrói.
    ("lampiao", lampiao::lampiao),
    ("lampiao_b", lampiao::lampiao_b),
    ("lampiao_c", lampiao::lampiao_c),
    ("sineta", sineta::sineta),
    ("estilingue", estilingue::estilingue),
    ("moinho", moinho::moinho),
    ("cesto_roldana", cesto_roldana::cesto_roldana),
    ("catapulta", catapulta::catapulta),
    ("mirante", mirante::mirante),
    ("banquinho", banquinho::banquinho),
    ("andaime_p", andaime::andaime_p),
    ("andaime_m", andaime::andaime_m),
    ("andaime_g", andaime::andaime_g),
    ("bancada", andaime::bancada),
    // O que se acha na mata.
    ("caixinha_musica", caixinha_musica::caixinha_musica),
    ("relogio_bolso", relogio_bolso::relogio_bolso),
    ("bola_gude", bola_gude::bola_gude),
    ("cogumelo_luz", cogumelo_luz::cogumelo_luz),
    // Ferramentas: origem na mão, cabo em +Y, fio para +Z.
    ("machado", ferramentas::machado),
    ("serrote", ferramentas::serrote),
    ("martelo", ferramentas::martelo),
    ("regador", ferramentas::regador),
    ("enxada", ferramentas::enxada),
    ("concha", ferramentas::concha),
    ("vassoura", ferramentas::vassoura),
    ("agulha", ferramentas::agulha),
    ("luneta_mao", ferramentas::luneta_mao),
    ("galao", castigo::galao),
    // Cargas: origem no meio.
    ("feixe_lenha", cargas::feixe_lenha),
    ("cesto_cogumelo", cargas::cesto_cogumelo),
    ("saco_tralha", cargas::saco_tralha),
    ("saco_ladrao", cargas::saco_ladrao),
    ("bola_algodao", cargas::bola_algodao),
    ("vagalume", cargas::vagalume),
    ("bolota", cargas::bolota),
    ("carta", cargas::carta),
    // O castigo de quem rouba: a estaca e as voltas de corda de cada meia.
    ("estaca", castigo::estaca),
    ("corda_fina", castigo::corda_fina),
    ("corda_meiao", castigo::corda_meiao),
    ("corda_pefrio", castigo::corda_pefrio),
    ("corda_chule", castigo::corda_chule),
    ("puxada", castigo::puxada),
    // Ícones: meio na origem, de frente para +Z.
    ("ico_cogumelo", icones::ico_cogumelo),
    ("ico_vagalume", icones::ico_vagalume),
    ("ico_sol", icones::ico_sol),
    ("ico_lua", icones::ico_lua),
    ("ico_cadeado", icones::ico_cadeado),
    ("ico_z", icones::ico_z),
    ("ico_exclama", icones::ico_exclama),
    ("ico_pausa", icones::ico_pausa),
    ("ico_engrenagem", icones::ico_engrenagem),
];

#[cfg(test)]
mod testes {
    use super::*;

    /// Teto de triângulos e os nomes que o jogo procura na peça: pontos e depois partes móveis.
    fn contrato(nome: &str) -> (usize, &'static str) {
        match nome {
            "lampiao" | "lampiao_b" | "lampiao_c" => (14_000, "vaga bulbo"),
            "sineta" => (14_000, "posto1 sino"),
            "estilingue" => (14_000, "posto1 elastico"),
            "moinho" => (28_000, "posto1 saida pas chave serra"),
            "cesto_roldana" => (16_000, "entrega roldana cesto"),
            "catapulta" => (18_000, "posto1 braco"),
            "mirante" => (22_000, "posto1 escada sobe chega luneta"),
            "banquinho" => (14_000, "senta1"),
            "andaime_p" => (7_000, "posto1 posto2"),
            "andaime_m" => (9_000, "posto1 posto2"),
            "andaime_g" => (12_000, "posto1 posto2"),
            "caixinha_musica" => (9_000, "bailarina manivela"),
            "relogio_bolso" => (9_000, "ponteiro pendulo"),
            "bola_gude" | "cogumelo_luz" => (9_000, ""),
            "vagalume" => (1_500, "asa_e asa_d"),
            "bancada" => (2_600, ""),
            "galao" => (1_500, "bico"),
            n if n.starts_with("corda_") => (1_500, "estaca"),
            n if n.starts_with("ico_") => (3_000, ""),
            _ => (1_500, ""),
        }
    }

    #[test]
    fn tudo_inteiro_no_chao_e_no_orcamento() {
        for (nome, faz) in CATALOGO {
            let m = faz();
            let (teto, nomes) = contrato(nome);
            let cheia = m.montada(0.0);
            let problemas = cheia.inspecionar(0.4).problemas();
            assert!(problemas.is_empty(), "{nome}: {problemas:?}");
            let base = cheia.limites().0.y;
            assert!((-0.4..=0.05).contains(&base), "{nome}: base em {base} u");
            assert!(m.triangulos() <= teto, "{nome}: {} triângulos", m.triangulos());
            let achados: Vec<&str> = m.pontos.iter().map(|p| p.nome).chain(m.partes.iter().map(|p| p.nome)).collect();
            assert_eq!(achados.join(" "), nomes, "{nome}");
        }
    }
}
