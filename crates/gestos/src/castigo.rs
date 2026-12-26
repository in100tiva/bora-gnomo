//! O castigo de quem é pego roubando: três gestos de quem castiga e dois do ladrão, que fica amarrado na
//! estaca, 0,95 u à frente de cada gnomo.
use crate::Gesto;
use crate::corpo::{Jeito, base, em, filme, no_cabo, pe};
use crate::ritmo::Ritmo::{Arranca, Estala, Freia, Macio, Reto};
use crate::ritmo::{Instante, lombada, onda, sobe, treme};
use forja::esqueleto::Osso::{Peito, Raiz};
use glam::{Vec3, vec2, vec3};

/// Corda: calcanhar cravado no chão e o corpo todo jogado para trás. Dois trancos por volta, trocando a mão da frente.
pub fn amarrar(c: &Instante) -> Jeito {
    // A corda vai reta até o ladrão, a 0,46 u do chão em qualquer corpo, e passa entre as palmas.
    let y = 0.46 * 0.68 / (0.28 * c.perna + 0.40 * c.tronco);
    // Cotovelo aberto: caído, o braço some dentro da barriga de quem é gordo.
    let palma = |z: f32| em(Raiz, 0.025, y, z).cotovelo(1.0, -0.2, 0.0);
    // `s` = +1 com a esquerda na frente.
    let corda = |s: f32, z: f32| [palma(z + 0.045 * s), palma(z - 0.045 * s)];
    let folga = |s: f32| Jeito {
        quadril: vec3(0.0, -0.040, -0.07),
        quadril_g: vec3(8.0, -8.0 * s, 0.0),
        barriga: vec3(-4.0, -4.0 * s, 0.0),
        peito: vec3(8.0, -6.0 * s, 0.0),
        cabeca: vec3(6.0, 0.0, 0.0),
        mao: corda(s, 0.31),
        pe: [pe(0.05, 0.0, 0.02).ponta(-10.0), pe(0.05, 0.0, -0.17).abre(26.0)],
        boca: vec2(1.1, 0.16),
        olho: [0.2; 2],
        testa: vec2(-0.005, 20.0),
        ..base()
    };
    let tranco = |s: f32| Jeito {
        quadril: vec3(0.0, -0.100, -0.19),
        quadril_g: vec3(-28.0, -10.0 * s, 0.0),
        barriga: vec3(-4.0, -6.0 * s, 0.0),
        peito: vec3(4.0, -8.0 * s, 0.0),
        cabeca: vec3(-4.0, 0.0, 10.0 * s),
        ombros: 0.03,
        mao: corda(s, -0.03),
        ponta: vec3(-20.0, 0.0, -10.0 * s),
        boca: vec2(1.2, 0.25),
        olho: [0.4; 2],
        testa: vec2(-0.01, 26.0),
        ..folga(s)
    };
    let segura = |s: f32| Jeito {
        quadril: vec3(0.0, -0.085, -0.17),
        quadril_g: vec3(-22.0, -9.0 * s, 0.0),
        mao: corda(s, 0.0),
        ponta: vec3(12.0, 0.0, 6.0 * s),
        ..tranco(s)
    };
    let mut j = filme(c.q, &[
        (0.0, Reto, folga(1.0)), (2.0, Arranca, tranco(1.0)), (3.0, Freia, segura(1.0)), (5.0, Reto, segura(1.0)),
        (8.0, Macio, folga(-1.0)), (10.0, Arranca, tranco(-1.0)), (11.0, Freia, segura(-1.0)), (13.0, Reto, segura(-1.0)),
        (c.fim, Macio, folga(1.0)),
    ]);
    j.quadril.x += 0.006 * treme(c.q) * (lombada(c.q, 2.0, 6.0) + lombada(c.q, 10.0, 14.0));
    if c.canhoto() { j.espelho() } else { j }
}

/// Surra com o que estiver na mão, uma pancada de cima para baixo e outra de lado, como quem bate tapete.
pub fn surrar(c: &Instante) -> Jeito {
    // Quem segura a ferramenta é sempre a mão direita. No canhoto ela vai atrás da esquerda, e o resto espelha.
    let (lado, pegada) = if c.canhoto() { (-1.0, -0.17) } else { (1.0, 0.0) };
    let arma = |j: Jeito, pega: Vec3, cabo: Vec3| {
        let j = if c.canhoto() { j.espelho() } else { j };
        let p = pega + pegada * cabo.normalize();
        // Cotovelos para a frente: para o lado, o braço de trás atravessava o peito na pancada.
        let mao = [no_cabo(-0.17 - pegada).cotovelo(0.5, -0.3, 1.0), em(Raiz, -lado * p.x, p.y, p.z).cotovelo(0.5, -0.3, 1.0)];
        Jeito { mao, cabo: cabo * vec3(lado, 1.0, 1.0), pegada, ..j }
    };
    let b = Jeito {
        // Meio passo atrás: a palha da vassoura vai mais longe que a concha e o martelo.
        raiz: vec3(0.0, 0.0, -0.05),
        quadril: vec3(0.0, -0.035, -0.20),
        quadril_g: vec3(6.0, -6.0, 0.0),
        peito: vec3(6.0, -8.0, 0.0),
        cabeca: vec3(6.0, 0.0, 0.0),
        pe: [pe(0.05, 0.0, -0.08), pe(0.05, 0.0, -0.28).abre(26.0)],
        testa: vec2(-0.005, 18.0),
        ..base()
    };
    let guarda = arma(b, vec3(-0.12, 0.50, 0.12), vec3(-0.06, 0.92, 0.36));
    let toma = Jeito { pe: [pe(0.05, 0.08, -0.05).ponta(-14.0), b.pe[1].ponta(12.0)], boca: vec2(0.9, 0.3), ar: 0.6, ..b };
    let grita = Jeito { quadril: vec3(0.0, -0.085, -0.23), cabeca: vec3(12.0, 0.0, 0.0), boca: vec2(1.1, 0.9), ..b };
    let [ergue, auge, bate, quica] = if c.variante(2) == 0 {
        let ergue = Jeito {
            quadril: vec3(0.0, 0.0, -0.18),
            quadril_g: vec3(-8.0, -8.0, 0.0),
            barriga: vec3(-10.0, -4.0, 0.0),
            peito: vec3(-8.0, -12.0, 0.0),
            cabeca: vec3(-6.0, 5.0, -10.0),
            ombros: 0.05,
            ..toma
        };
        let auge = Jeito {
            quadril_g: vec3(-14.0, -8.0, 0.0),
            barriga: vec3(-13.0, -4.0, 0.0),
            cabeca: vec3(-12.0, 6.0, -12.0),
            ponta: vec3(-10.0, 0.0, -6.0),
            ..ergue
        };
        let bate = Jeito {
            quadril_g: vec3(16.0, 0.0, 0.0),
            barriga: vec3(10.0, 0.0, 0.0),
            peito: vec3(4.0, 0.0, 0.0),
            ponta: vec3(28.0, 0.0, 0.0),
            ..grita
        };
        let quica = Jeito {
            quadril_g: vec3(-4.0, -4.0, 0.0),
            cabeca: vec3(-2.0, 0.0, 0.0),
            ponta: vec3(-16.0, 0.0, 0.0),
            boca: vec2(0.7, 0.3),
            ..b
        };
        [
            arma(ergue, vec3(-0.17, 0.96, -0.15), vec3(-0.25, 0.75, -0.50)),
            arma(auge, vec3(-0.16, 0.95, -0.19), vec3(-0.28, 0.40, -0.86)),
            arma(bate, vec3(-0.16, 0.54, 0.12), vec3(0.30, 0.20, 0.93)),
            arma(quica, vec3(-0.14, 0.60, 0.12), vec3(-0.08, 0.97, 0.10)),
        ]
    } else {
        // A cara do martelo vai na frente da varrida.
        let deitada = vec3(0.0, lado, 0.0);
        let ergue = Jeito {
            quadril_g: vec3(0.0, -24.0, 0.0),
            barriga: vec3(-4.0, -14.0, 0.0),
            peito: vec3(2.0, -18.0, 0.0),
            cabo_x: deitada,
            ..toma
        };
        let auge = Jeito {
            quadril_g: vec3(-2.0, -30.0, 0.0),
            barriga: vec3(-4.0, -16.0, 0.0),
            peito: vec3(2.0, -20.0, 0.0),
            ponta: vec3(0.0, 0.0, 12.0),
            ..ergue
        };
        let bate = Jeito {
            quadril_g: vec3(10.0, 6.0, 0.0),
            barriga: vec3(8.0, 4.0, 0.0),
            peito: vec3(4.0, 4.0, 0.0),
            cabeca: vec3(8.0, 0.0, 6.0),
            ponta: vec3(6.0, 0.0, -22.0),
            cabo_x: deitada,
            ..grita
        };
        let quica = Jeito {
            quadril_g: vec3(0.0, -8.0, 0.0),
            peito: vec3(4.0, -10.0, 0.0),
            cabeca: vec3(0.0, 0.0, -4.0),
            ponta: vec3(0.0, 0.0, 14.0),
            cabo_x: deitada,
            boca: vec2(0.7, 0.3),
            ..b
        };
        [
            arma(ergue, vec3(-0.32, 0.60, -0.04), vec3(-0.80, 0.45, -0.35)),
            arma(auge, vec3(-0.33, 0.61, -0.06), vec3(-0.70, 0.35, -0.62)),
            arma(bate, vec3(-0.13, 0.56, 0.12), vec3(0.24, 0.08, 0.97)),
            arma(quica, vec3(-0.25, 0.60, 0.17), vec3(-0.90, 0.28, 0.34)),
        ]
    };
    filme(c.q, &[
        (0.0, Reto, guarda), (3.5, Freia, ergue), (6.0, Macio, auge), (8.0, Arranca, bate), (9.0, Reto, bate), (10.5, Freia, quica),
        (c.fim, Macio, guarda),
    ])
}

/// Banho de gasolina: balança o galão para trás, joga com o corpo inteiro e sacode para sair o resto.
pub fn encharcar(c: &Instante) -> Jeito {
    // A direita vai na alça e a esquerda por baixo, no fundo, com o braço cruzando por fora do peito.
    let galao = |x: f32, y: f32, z: f32| [no_cabo(-0.385).cotovelo(0.5, 0.0, 1.0), em(Raiz, -x, y, z).cotovelo(0.9, -0.4, -0.3)];
    let segura = Jeito {
        quadril: vec3(0.0, -0.025, -0.03),
        quadril_g: vec3(-6.0, 0.0, 0.0),
        barriga: vec3(-6.0, 0.0, 0.0),
        cabeca: vec3(4.0, 0.0, 0.0),
        mao: galao(-0.39, 0.81, 0.19),
        cabo: vec3(-0.70, 0.71, 0.10),
        pe: [pe(0.04, 0.0, 0.09), pe(0.05, 0.0, -0.12).abre(30.0)],
        testa: vec2(0.0, 14.0),
        ..base()
    };
    let balanca = Jeito {
        quadril: vec3(0.03, -0.080, -0.07),
        quadril_g: vec3(12.0, -30.0, 4.0),
        barriga: vec3(8.0, -18.0, 0.0),
        peito: vec3(10.0, -24.0, 0.0),
        cabeca: vec3(4.0, -6.0, 0.0),
        mao: galao(-0.36, 0.42, -0.20),
        cabo: vec3(-0.15, 0.55, -0.80),
        pe: [pe(0.04, 0.0, 0.09).ponta(-16.0), segura.pe[1]],
        ponta: vec3(0.0, 0.0, 14.0),
        boca: vec2(0.9, 0.3),
        ar: 0.6,
        ..segura
    };
    // Na ida e na volta o galão contorna a barriga.
    let contorna = Jeito {
        quadril: vec3(0.02, -0.060, -0.02),
        quadril_g: vec3(12.0, -14.0, 2.0),
        barriga: vec3(6.0, -10.0, 0.0),
        peito: vec3(8.0, -14.0, 0.0),
        mao: galao(-0.45, 0.77, 0.16),
        cabo: vec3(-0.47, 0.85, -0.23),
        ..balanca
    };
    let joga = Jeito {
        quadril: vec3(0.0, 0.0, 0.05),
        quadril_g: vec3(12.0, 0.0, 0.0),
        barriga: vec3(4.0, 0.0, 0.0),
        peito: vec3(4.0, 2.0, 0.0),
        cabeca: vec3(-4.0, 0.0, 0.0),
        ombros: 0.04,
        mao: galao(-0.22, 0.88, 0.46),
        cabo: vec3(-0.30, 0.82, 0.50),
        cabo_x: vec3(0.80, 0.50, -0.30),
        pe: [segura.pe[0], pe(0.05, 0.0, -0.12).abre(20.0).ponta(36.0)],
        ponta: vec3(-20.0, 0.0, 0.0),
        boca: vec2(1.1, 1.0),
        ..segura
    };
    let sobra = Jeito {
        quadril: vec3(0.0, 0.010, 0.04),
        quadril_g: vec3(6.0, 4.0, 0.0),
        barriga: vec3(-2.0, 2.0, 0.0),
        mao: galao(-0.21, 0.93, 0.43),
        cabo: vec3(-0.23, 0.76, 0.61),
        ponta: vec3(18.0, 0.0, 0.0),
        ..joga
    };
    // Curvado, com o fundo para o alto e o bico para baixo.
    let vira = Jeito {
        quadril: vec3(0.0, -0.030, -0.02),
        quadril_g: vec3(16.0, 0.0, 0.0),
        barriga: vec3(4.0, 0.0, 0.0),
        peito: vec3(8.0, 0.0, 0.0),
        cabeca: vec3(8.0, 0.0, 10.0),
        mao: galao(-0.30, 0.70, 0.44),
        cabo: vec3(-0.20, 0.44, 0.87),
        cabo_x: vec3(0.95, 0.30, 0.0),
        boca: vec2(0.6, 0.2),
        ..segura
    };
    let mut j = filme(c.q, &[
        (0.0, Reto, segura), (2.5, Arranca, contorna), (5.0, Freia, balanca), (6.5, Reto, balanca), (8.5, Arranca, contorna),
        (10.0, Reto, joga), (14.0, Freia, sobra), (16.0, Macio, vira), (20.0, Reto, vira), (c.fim, Macio, segura),
    ]);
    let sacode = treme(c.q) * lombada(c.q, 15.0, 21.0);
    j.mao[1] = j.mao[1].mais(0.0, 0.05 * sacode, 0.0);
    j.cabo.y += 0.2 * sacode;
    j
}

/// O ladrão na estaca. A corda é um modelo parado em volta dele: o tronco mal se mexe, e quem se debate são a
/// cabeça, a ponta da meia, os ombros e os pés. A volta começa e termina de frente, igual dos dois lados.
pub fn amarrado(c: &Instante) -> Jeito {
    let murcho = Jeito {
        barriga: vec3(-2.0, 0.0, 0.0),
        peito: vec3(2.0, 0.0, 0.0),
        cabeca: vec3(16.0, 0.0, 0.0),
        mao: [em(Peito, 0.335, -0.38, 0.02).cotovelo(0.3, -0.4, -1.0); 2],
        ponta: vec3(12.0, 0.0, 0.0),
        boca: vec2(0.7, 0.15),
        testa: vec2(0.02, -14.0),
        ..base()
    };
    let olha = |s: f32| Jeito {
        peito: vec3(0.0, 3.5 * s, 2.5 * s),
        cabeca: vec3(-2.0, 54.0 * s, -6.0 * s),
        pescoco: vec3(0.0, 0.02, 0.01),
        ponta: vec3(-4.0, 0.0, 14.0 * s),
        testa: vec2(0.03, -14.0),
        ..murcho
    };
    let forca = Jeito {
        // Queixo no peito: para trás, o capuz da meia entraria na estaca.
        cabeca: vec3(18.0, 0.0, 0.0),
        pescoco: vec3(0.0, 0.02, 0.0),
        ombros: 0.03,
        ponta: vec3(14.0, 0.0, 0.0),
        boca: vec2(1.1, 0.25),
        olho: [1.0; 2],
        testa: vec2(0.0, 20.0),
        ..murcho
    };
    let mut j = filme(c.q, &[
        (0.0, Reto, murcho), (3.0, Estala, olha(1.0)), (8.0, Reto, olha(1.0)), (10.0, Estala, olha(-1.0)), (15.0, Reto, olha(-1.0)),
        (18.0, Freia, forca), (28.0, Reto, forca), (31.0, Macio, murcho), (c.fim, Reto, murcho),
    ]);
    // Pezinho batendo enquanto olha em volta.
    j.pe[0].ponta -= 34.0 * lombada(c.q, 3.0, 15.0) * onda(c.q, 6.0).abs();
    // Um ombro de cada vez, a cabeça para o outro lado e um pisão para cada tranco.
    let (s, k) = (onda(c.q, 4.0), sobe(c.q, 17.0, 19.0) - sobe(c.q, 27.0, 29.0));
    j.peito += vec3(0.0, 4.5, 3.5) * (s * k);
    j.cabeca.z -= 18.0 * s * k;
    j.ponta.z += 26.0 * k * onda(c.q - 1.0, 4.0);
    j.pe[0].p.y += 0.07 * k * s.max(0.0);
    j.pe[1].p.y += 0.07 * k * (-s).max(0.0);
    if c.canhoto() { j.espelho() } else { j }
}

/// Leva uma pancada: a cabeça estala para um lado e volta pelo outro, e os pés saltam do chão. O lado vem da
/// `fase`, porque o gesto não repete.
pub fn apanhar(c: &Instante) -> Jeito {
    let preso = amarrado(&c.no_comeco(Gesto::Amarrado));
    let leva = Jeito {
        quadril: vec3(0.0, -0.012, 0.0),
        peito: vec3(5.0, 4.0, 3.0),
        cabeca: vec3(8.0, 34.0, -40.0),
        pescoco: vec3(0.0, -0.06, 0.0),
        ombros: 0.05,
        pe: [pe(0.05, 0.10, 0.05).ponta(-24.0), pe(0.03, 0.08, 0.02).ponta(20.0)],
        ponta: vec3(12.0, 0.0, 30.0),
        boca: vec2(1.1, 1.2),
        olho: [1.0; 2],
        testa: vec2(0.02, 20.0),
        ..preso
    };
    let estala = Jeito {
        cabeca: vec3(2.0, -12.0, 42.0),
        pescoco: vec3(0.0, 0.01, 0.0),
        pe: [pe(0.06, 0.13, 0.03).ponta(20.0), pe(0.05, 0.15, 0.07).ponta(-20.0)],
        ponta: vec3(0.0, 0.0, -34.0),
        ..leva
    };
    let pisa = Jeito {
        cabeca: vec3(16.0, 6.0, -10.0),
        ombros: 0.0,
        pe: preso.pe,
        ponta: vec3(14.0, 0.0, 18.0),
        olho: [0.7; 2],
        boca: vec2(0.9, 0.5),
        ..leva
    };
    let j = filme(c.q, &[(0.0, Reto, leva), (1.5, Freia, estala), (3.5, Arranca, pisa), (c.fim, Macio, preso)]);
    if c.variante(2) == 1 { j.espelho() } else { j }
}
