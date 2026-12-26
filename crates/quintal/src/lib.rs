//! O que a vila ganhou depois de pronta: prédio, melhorias, enfeites de casa e de chão, insetos e o que se cata na mata.
use forja::prelude::*;

mod adornos;
mod enfeites;
mod icones;
mod insetos;
mod melhorias;
mod predio;

pub use predio::ANDAR;

/// Nome e função de cada modelo, para a vitrine e para o jogo.
pub const CATALOGO: &[Verbete] = &[
    // Prédio: um modelo por andar, e o telhado.
    ("predio", predio::predio),
    ("predio_2", predio::predio_2),
    ("predio_3", predio::predio_3),
    ("predio_4", predio::predio_4),
    ("predio_teto", predio::predio_teto),
    // Melhorias dos postos, desenhadas por cima deles.
    ("lenheiro_n2", melhorias::lenheiro_n2),
    ("lenheiro_n3", melhorias::lenheiro_n3),
    ("canteiro_n2", melhorias::canteiro_n2),
    ("canteiro_n3", melhorias::canteiro_n3),
    // Enfeites de casa.
    ("adorno_lanternas_predio", predio::lanternas),
    ("adorno_bandeirinhas_predio", predio::bandeirinhas),
    ("adorno_trepadeira_predio", predio::trepadeira),
    ("adorno_floreira", adornos::floreira),
    ("adorno_catavento", adornos::catavento),
    ("adorno_guirlanda", adornos::guirlanda),
    ("adorno_correio", adornos::correio),
    ("adorno_laco", adornos::laco),
    // Enfeites de chão.
    ("sombrinha", enfeites::sombrinha),
    ("pires", enfeites::pires),
    ("dedal_flor", enfeites::dedal_flor),
    ("bandeirinhas", enfeites::bandeirinhas),
    ("catavento", enfeites::catavento),
    ("espantalho", enfeites::espantalho),
    ("flores", enfeites::flores),
    ("boneco_neve", enfeites::boneco_neve),
    ("monte_neve", enfeites::monte_neve),
    ("seta_frente", enfeites::seta_frente),
    // Quem come a vila, e o que sobra dela.
    ("formiga", insetos::formiga),
    ("besouro", insetos::besouro),
    ("estrago", insetos::estrago),
    ("remendo", insetos::remendo),
    // Ícones: meio na origem, de frente para +Z.
    ("ico_bolota", icones::ico_bolota),
    ("ico_urtiga", icones::ico_urtiga),
    ("ico_mel", icones::ico_mel),
    ("ico_amora", icones::ico_amora),
    ("ico_pimenta", icones::ico_pimenta),
    ("ico_azul", icones::ico_azul),
    ("ico_chuva", icones::ico_chuva),
    ("ico_neve", icones::ico_neve),
    ("ico_mover", icones::ico_mover),
    ("ico_caminho", icones::ico_caminho),
    ("ico_relva", icones::ico_relva),
    ("ico_subir", icones::ico_subir),
    ("ico_cavar", icones::ico_cavar),
    ("ico_aplainar", icones::ico_aplainar),
    ("ico_pintar", icones::ico_pintar),
    ("ico_melhorar", icones::ico_melhorar),
    ("ico_consertar", icones::ico_consertar),
    ("ico_panela", icones::ico_panela),
    ("ico_inseto", icones::ico_inseto),
    ("ico_lanternas", icones::ico_lanternas),
    ("ico_bandeirinhas", icones::ico_bandeirinhas),
    ("ico_trepadeira", icones::ico_trepadeira),
    ("ico_casa", icones::ico_casa),
    ("ico_enfeite", icones::ico_enfeite),
];

#[cfg(test)]
mod testes {
    use super::*;

    const PATAS: &str = "carga pata1 pata4 pata2 pata5 pata3 pata6";
    /// Teto de triângulos e os nomes que o jogo procura na peça: pontos e depois partes móveis.
    fn contrato(nome: &str) -> (usize, String) {
        let (teto, nomes) = match nome {
            "predio" => (22_000, "porta adorno_floreira adorno_guirlanda adorno_correio adorno_laco telhado parede porta"),
            "predio_2" | "predio_3" | "predio_4" => (22_000, "telhado parede"),
            "predio_teto" => (9_000, "fumaca adorno_catavento telhado"),
            "lenheiro_n3" => (9_000, "serra"),
            "lenheiro_n2" | "canteiro_n2" | "canteiro_n3" => (10_000, ""),
            "adorno_catavento" => (3_000, "pas"),
            "catavento" => (4_000, "pas"),
            "espantalho" => (8_000, "lata"),
            "formiga" => (6_500, "ANTENAS"),
            "besouro" => (9_000, "GARRAS"),
            n if n.starts_with("ico_") => (3_000, ""),
            _ => (8_000, ""),
        };
        let nomes = nomes.replace("ANTENAS", &format!("{PATAS} antenas"));
        (teto, nomes.replace("GARRAS", &format!("{PATAS} mandibula_e mandibula_d elitro_e elitro_d asa_e asa_d")))
    }

    #[test]
    fn tudo_inteiro_no_chao_e_no_orcamento() {
        for (nome, faz) in CATALOGO {
            let m = faz();
            let (teto, nomes) = contrato(nome);
            let cheia = m.montada(0.0);
            // O que anda por cima de outra peça se confere junto com ela, no teste de baixo.
            if !(nome.starts_with("adorno_") || nome.contains("_n") && nome.ends_with(['2', '3'])) {
                let problemas = cheia.inspecionar(0.4).problemas();
                assert!(problemas.is_empty(), "{nome}: {problemas:?}");
                let base = cheia.limites().0.y;
                assert!((-0.4..=0.05).contains(&base), "{nome}: base em {base} u");
            }
            assert!(m.triangulos() <= teto, "{nome}: {} triângulos", m.triangulos());
            let achados: Vec<&str> = m.pontos.iter().map(|p| p.nome).chain(m.partes.iter().map(|p| p.nome)).collect();
            assert_eq!(achados.join(" "), nomes, "{nome}");
        }
    }

    fn acha(nome: &str) -> Modelo {
        CATALOGO.iter().chain(postos::CATALOGO).find(|v| v.0 == nome).unwrap_or_else(|| panic!("falta {nome}")).1()
    }
    /// Andar, melhoria e enfeite não podem ficar no ar: juntos com a obra, nenhuma peça solta.
    #[test]
    fn todo_acrescimo_encosta_na_obra_dele() {
        let inteiro = |nome: &str, m: Malha| {
            let problemas = m.inspecionar(0.12).problemas();
            assert!(problemas.is_empty(), "{nome}: {problemas:?}");
        };
        for (posto, niveis) in [("lenheiro", ["lenheiro_n2", "lenheiro_n3"]), ("canteiro", ["canteiro_n2", "canteiro_n3"])] {
            for n in niveis {
                inteiro(n, acha(posto).montada(0.0).com(acha(n).montada(0.0)));
            }
        }
        let mut torre = acha("predio").montada(0.0);
        for (k, n) in ["predio_2", "predio_3", "predio_4", "predio_teto"].into_iter().enumerate() {
            torre.somar(acha(n).montada(0.0).mover(0.0, ANDAR * (k + 1) as f32, 0.0));
        }
        inteiro("prédio de quatro andares", torre);
        let (terreo, teto) = (acha("predio"), acha("predio_teto"));
        let mut festa = terreo.montada(0.0).com(teto.montada(0.0).mover(0.0, ANDAR, 0.0));
        for n in ["lanternas", "bandeirinhas", "trepadeira"] {
            festa.somar(acha(&format!("adorno_{n}_predio")).montada(0.0));
        }
        for (m, y) in [(&terreo, 0.0), (&teto, ANDAR)] {
            for p in m.pontos.iter().filter(|p| p.nome.starts_with("adorno_")) {
                festa.somar(acha(p.nome).montada(0.0).girar_y(p.giro).mover_v(p.p + Vec3::Y * y));
            }
        }
        inteiro("prédio enfeitado", festa);
    }
}
