//! Monta o gnomo inteiro a partir da ficha dele: uma malha só, com os ossos em cada vértice.
use crate::aparencia::Aparencia;
use crate::bancada::{Pano, assar};
use crate::boneco::Boneco;
use crate::traje::{Prova, Tecido, Traje};
use crate::{corpo, gorro, pelo, rosto};
use forja::prelude::*;

/// Gnomo pronto para o jogo, na pose de repouso de `Medidas`.
pub fn gnomo(a: &Aparencia) -> Malha {
    let b = Boneco::novo(a);
    let t = Traje::de(&b);
    let de = |m: Malha, (mat, cor): Tecido| m.pintar(mat, cor);
    let tronco = de(corpo::tronco(&b), t.tronco);
    let mangas = de(corpo::manga(&b, 1.0).com(corpo::manga(&b, -1.0)), t.manga);
    let calca = corpo::calca(&b);
    let cranio = rosto::cranio(&b);
    let no_rosto = Pano::novo(&cranio);
    let prova = Prova { b: &b, t: &t, corpo: Pano::novo(&tronco), mangas: Pano::novo(&mangas), calca: Pano::novo(&calca) };
    let inteiro = juntar([
        rosto::olhos(&b),
        rosto::palpebras(&b),
        rosto::sobrancelhas(&b, &no_rosto),
        rosto::boca(&b, &no_rosto),
        rosto::oculos(&b),
        rosto::esparadrapo(&b, &no_rosto),
        pelo::pelos(&b, &no_rosto, &prova.corpo),
        gorro::gorro(&b),
        prova.enfeites(),
        tronco,
        mangas,
        calca,
        cranio,
        de(corpo::mao(&b.r, b.k, 1.0, 1.0).com(corpo::mao(&b.r, b.k, 1.0, -1.0)), t.mao),
        corpo::bota(&b, 1.0, &t.pes[0]),
        corpo::bota(&b, -1.0, &t.pes[1]),
    ]);
    assar(inteiro.refinar(0.2))
}
