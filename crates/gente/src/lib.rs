//! Gnomos, ladrões de meia e a mão do céu.
use forja::prelude::*;

mod aparencia;
mod bancada;
mod boneco;
mod corpo;
mod gnomo;
mod gorro;
mod ladrao;
mod mao;
mod pelo;
mod rosto;
mod traje;
mod tralha;

pub use aparencia::{Aparencia, Fase, Jeito, Pelo};
pub use gnomo::gnomo;
pub use ladrao::{Meia, ladrao};
pub use mao::{Dedos, mao};

/// Nome e função de cada modelo, para a vitrine e para o jogo.
pub const CATALOGO: &[(&str, fn() -> Modelo)] = &[
    ("gnomo_dorminhoco", || retrato(0)),
    ("gnomo_teimoso", || retrato(1)),
    ("gnomo_fingido", || retrato(2)),
    ("gnomo_fujao", || retrato(3)),
    ("gnomo_tagarela", || retrato(4)),
    ("gnomo_caprichoso", || retrato(5)),
    ("gnomo_docontra", || retrato(6)),
    ("gnomo_medroso", || retrato(7)),
    ("gnomo_crianca", || retrato(8)),
    ("gnomo_velha", || retrato(9)),
    ("ladrao_fina", || pronto("ladrao_fina", ladrao(Meia::Fina))),
    ("ladrao_meiao", || pronto("ladrao_meiao", ladrao(Meia::Meiao))),
    ("ladrao_pefrio", || pronto("ladrao_pefrio", ladrao(Meia::PeFrio))),
    ("ladrao_chule", || pronto("ladrao_chule", ladrao(Meia::Chule))),
    ("mao_aponta", || luva("mao_aponta", Dedos::Aponta)),
    ("mao_cutuca", || luva("mao_cutuca", Dedos::Cutuca)),
    ("mao_aberta", || luva("mao_aberta", Dedos::Aberta)),
    ("mao_pinca", || luva("mao_pinca", Dedos::Pinca)),
    ("mao_punho", || luva("mao_punho", Dedos::Punho)),
];

/// Os dez gnomos de vitrine: um de cada mania, uma criança e uma velha.
pub fn elenco() -> [(&'static str, Aparencia); 10] {
    use {Fase::*, Jeito::*, Pelo::*};
    [
        ("gnomo_dorminhoco", Dorminhoco, Adulto, Longa, 15),
        ("gnomo_teimoso", Teimoso, Adulto, Curta, 2),
        ("gnomo_fingido", Fingido, Adulto, Curta, 7),
        ("gnomo_fujao", Fujao, Adulto, Tranca, 7),
        ("gnomo_tagarela", Tagarela, Adulto, Curta, 5),
        ("gnomo_caprichoso", Caprichoso, Adulto, Bigode, 6),
        ("gnomo_docontra", DoContra, Adulto, Longa, 51),
        ("gnomo_medroso", Medroso, Adulto, Nenhum, 8),
        ("gnomo_crianca", Fujao, Crianca, Nenhum, 9),
        ("gnomo_velha", Dorminhoco, Velho, Tranca, 12),
    ]
    .map(|(nome, jeito, fase, pelo, semente)| (nome, Aparencia { pelo, ..Aparencia::sortear(jeito, fase, semente) }))
}

fn retrato(k: usize) -> Modelo {
    let (nome, a) = elenco()[k];
    pronto(nome, gnomo(&a))
}

/// Sem `acabar`: quem dobra já vem refinado e com a sombra assada parte por parte.
fn pronto(nome: &'static str, m: Malha) -> Modelo {
    Modelo::novo(nome, m).ocupa(0.0, 0.0, 0.25)
}

/// A mão com o ponto `toque`: a ponta do indicador, o meio da pinça ou a palma.
fn luva(nome: &'static str, d: Dedos) -> Modelo {
    Modelo::novo(nome, mao(d)).ponto("toque", mao::toque(d), 0.0).acabar(0.2, 0.5)
}

#[cfg(test)]
mod testes {
    use super::*;
    use forja::esqueleto::Osso;

    #[test]
    fn catalogo_cumpre_o_contrato() {
        for (nome, fazer) in CATALOGO {
            let m = fazer();
            assert_eq!(m.nome, *nome);
            assert_eq!(m.malha.inspecionar(0.4).problemas(), Vec::<String>::new(), "{nome}");
            let base = m.malha.limites().0.y;
            assert!((-0.4..=0.05).contains(&base), "{nome}: base em y = {base}");
            let teto = match nome.split('_').next() {
                Some("gnomo") => 15_000,
                Some("ladrao") => 8_000,
                _ => 9_000,
            };
            assert!(m.triangulos() <= teto, "{nome}: {} triângulos, teto {teto}", m.triangulos());
        }
    }

    /// Do céu, a cor do gorro diz quem é quem: manias diferentes nunca se confundem, nem com o desbotado da idade.
    #[test]
    fn cada_mania_tem_a_sua_cor() {
        use {Fase::*, Jeito::*};
        let olho = |c: Vec3| c.map(f32::sqrt);
        let gorros: Vec<(Jeito, Vec3)> = [Dorminhoco, Teimoso, Fingido, Fujao, Tagarela, Caprichoso, DoContra, Medroso]
            .into_iter()
            .flat_map(|j| (0..60).map(move |k| (j, olho(Aparencia::sortear(j, [Crianca, Adulto, Velho][k % 3], k as u64).gorro_cor))))
            .collect();
        let perto = gorros.iter().flat_map(|a| gorros.iter().filter(|b| a.0 != b.0).map(|b| a.1.distance(b.1))).fold(f32::MAX, f32::min);
        assert!(perto > 0.12, "dois gorros a {perto} um do outro");
    }

    /// Braço e barba não podem deixar no tronco uma sombra que fica para trás quando eles se mexem.
    #[test]
    fn a_sombra_assada_nao_viaja() {
        let tronco = || esfera(0.3, 3).mover(0.0, 0.6, 0.0).osso(Osso::Barriga as u8);
        let ao = |m: Malha| -> Vec<f32> { bancada::assar(m).v.iter().filter(|v| v.ossos[0] == Osso::Barriga as u8).map(|v| v.ao).collect() };
        for o in [Osso::BracoE, Osso::Barba] {
            assert_eq!(ao(tronco().com(esfera(0.1, 2).mover(0.32, 0.6, 0.0).osso(o as u8))), ao(tronco()));
        }
    }

    #[test]
    fn mesma_semente_mesma_malha() {
        let igual = |fazer: &dyn Fn() -> Malha| {
            let (a, b) = (fazer(), fazer());
            a.i == b.i && a.v.iter().zip(&b.v).all(|(a, b)| a.p == b.p && a.ossos == b.ossos && a.cor == b.cor)
        };
        assert!(igual(&|| gnomo(&elenco()[3].1)));
        assert!(igual(&|| ladrao(Meia::Chule)));
        assert!(igual(&|| mao(Dedos::Pinca)));
    }
}
