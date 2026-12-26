//! A bota: primeira casa da vila, uma botina de trabalho perdida onde moram seis gnomos.
//! Medidas: sola de 6,7 u por 2,7 u, boca do cano a 4,1 u, alto do telhado a 6,5 u.
//! Materiais: couro em três tons, telha de barro, linha grossa; madeira, latão e brim de tempero.
//! Contam história: o telhado é um gorro de gnomo caindo para o lado, com guizo de coleira de gato; o
//! degrau é um dominó 6 e 3 (seis moradores, três janelas); o bico virou cama de retalhos com
//! travesseiro de rolha, e a escada até ela tem um degrau quebrado que ninguém consertou.
pub mod andares;
mod costuras;
mod couro;
mod enfeites;
mod entrada;
mod telhado;

use crate::comum::{Parede, clarear_vidros, janelinha, so_a_tinta};
use couro::{Assento, encostar};
use forja::prelude::*;
use std::sync::Arc;

/// Centro da porta em X, meia largura do batente, topo e Z da face.
const PORTA: [f32; 4] = [-1.72, 0.66, 2.46, 1.10];
const SOLEIRA: f32 = 0.86;

pub fn bota() -> Modelo {
    let forma = Arc::new(couro::forma());
    let assento = |o: Vec3, d: Vec3, r: f32, cor: Vec3| {
        let (p, n) = encostar(&forma, o, d);
        Assento { p, n, r, cor }
    };
    let g = 134f32.to_radians();
    let fora = vec3(g.cos(), 0.0, g.sin());
    let janelas = [assento(vec3(2.42, 1.26, 5.0), -Vec3::Z, 0.36, couro::BICO), assento(vec3(couro::eixo(3.0), 3.0, 0.0) + fora * 5.0, -fora, 0.40, couro::QUARTO)];
    let couro = couro::cabedal(&forma, PORTA, &janelas);
    let parede = Parede::nova(&couro);
    let sola = couro::contorno_da_sola(&forma);
    let chapeu = telhado::Chapeu::novo();
    let [px, _, _, pz] = PORTA;
    let beira = sola.iter().filter(|q| q.y > 0.0 && (q.x - px).abs() < 0.4).map(|q| q.y).fold(0.0, f32::max);

    let porta = so_a_tinta(entrada::porta(0.92, 1.50, 2), 3).com(entrada::moldura(0.92, 1.50).mover(0.0, 0.0, 0.03)).mover(px, SOLEIRA, pz);
    let (lampiao, chama) = entrada::lampiao(&parede, 140.0, 2.38);
    let (furtada, luz_furtada) = telhado::agua_furtada(&chapeu);
    let (chamine, fumaca) = telhado::chamine(&chapeu);
    let (alca, laco) = costuras::alca(&parede);
    let (cama, cochilo) = enfeites::cama(&parede);
    let vidros = [(0.25, Mat::Metal, cor::LATAO), (0.28, Mat::Madeira, cor::MADEIRA_CLARA)];
    let janelinhas = juntar(janelas.iter().zip(vidros).enumerate().map(|(k, (j, (r, m, c)))| janelinha(r, m, c, 3 + k as u64).girar(olhar(j.n, Vec3::Y)).mover_v(j.p + j.n * 0.10)));

    // Os números de `osso` separam o que o jogador pinta: 1 = telhado, 2 = parede, 3 = porta.
    let partes = [
        couro.osso(2),
        couro::solado(&sola),
        costuras::pespontos(&parede, &sola),
        costuras::ilhoses(&parede),
        costuras::cadarco(&parede),
        costuras::gola(&parede),
        alca,
        costuras::remendos(&parede),
        telhado::telhas(&chapeu).osso(1),
        telhado::ponta(&chapeu),
        telhado::forro(&chapeu),
        telhado::musgo(&chapeu),
        enfeites::musgo_da_sola(&sola),
        furtada,
        chamine,
        porta,
        entrada::marquise(px, 2.82, 1.14),
        entrada::degraus(px, beira),
        lampiao,
        janelinhas,
        cama,
        enfeites::escada_do_bico(),
        enfeites::varal(laco),
        enfeites::botinhas(vec3(px - 0.72, 0.27, beira + 0.55)),
    ];
    let mut m = Modelo::novo("bota", juntar(partes))
        .ponto("porta", vec3(px, 0.0, 2.6), 180.0)
        .ponto("cama1", cochilo, -90.0)
        .ponto("fumaca", fumaca, 0.0)
        .ponto("adorno_floreira", vec3(-0.22, 0.0, 1.72), 6.0)
        .ponto("adorno_catavento", encostar(&forma, vec3(2.86, 6.0, 0.42), -Vec3::Y).0, 14.0)
        .ponto("adorno_guirlanda", vec3(px, SOLEIRA + 0.94, pz + 0.12), 0.0)
        .ponto("adorno_correio", vec3(-3.12, 0.0, 1.62), -14.0)
        .ponto("adorno_laco", chapeu.em(102.0, 0.10, 0.0, 0.12), 0.0)
        .luz(chama, cor::hex(0xFFB45A), 6.0, 2.6, 0.4)
        .luz(luz_furtada, cor::JANELA_ACESA, 3.0, 1.2, 0.0);
    for j in &janelas {
        m = m.luz(j.p + j.n * 0.3, cor::JANELA_ACESA, 3.0, 1.2, 0.0);
    }
    // Pé, degraus, pé da escada e pau do varal.
    for (x, z, r) in [(-1.9, 0.0, 1.35), (-0.4, 0.0, 1.1), (0.9, 0.0, 1.3), (2.1, 0.0, 1.2), (px, 1.75, 0.6), (1.03, 1.65, 0.38), (-4.36, 0.62, 0.2)] {
        m = m.ocupa(x, z, r);
    }
    clarear_vidros(m.acabar(0.4, 0.9)).repartir(&["telhado", "parede", "porta"])
}
