//! Madeira que já foi árvore: raiz em arco, tronco oco, toco velho e galho caído.
use crate::adorno::*;
use crate::folhas::*;
use crate::lenho::*;
use forja::prelude::*;
use std::sync::Arc;

/// Musgo no lado de cima. `falta`: 0,5 = quase tudo coberto, 0,9 = só manchas.
fn musgo(corpo: Malha, semente: u32, falta: f32, pode: impl Fn(Vec3) -> bool) -> Malha {
    cobrir(corpo, 0.32, 0.40, semente, move |p, n| {
        if !pode(p) {
            return -0.12;
        }
        let mancha = fbm3(p * 0.9, 3, semente) * 1.2 + ruido3(p * 3.0, semente + 4) * 0.2;
        ((degrau(0.15, 0.85, n.y) * degrau(0.15, 0.6, p.y) + mancha - falta) * 0.24).min(0.12)
    })
}

/// Raiz que saiu da terra, fez uma ponte e voltou: o gnomo passa por baixo.
pub fn raiz_arco() -> Modelo {
    let membros = vec![
        Membro::de(&[(-2.85, -0.55, 0.35, 0.50), (-2.45, 0.30, 0.28, 0.47), (-1.90, 1.15, 0.10, 0.39), (-1.0, 1.72, -0.12, 0.33), (0.1, 1.82, -0.08, 0.30), (1.10, 1.58, 0.12, 0.29), (1.85, 0.90, 0.24, 0.30), (2.25, 0.15, 0.20, 0.35), (2.55, -0.55, 0.12, 0.34)], 0.4),
        // Uma raiz mais nova abraça a velha e desce por fora.
        Membro::de(&[(-2.8, -0.4, -0.35, 0.22), (-2.30, 0.65, -0.28, 0.19), (-1.55, 1.52, 0.25, 0.16), (-0.6, 2.05, 0.12, 0.14), (0.3, 1.95, -0.28, 0.14), (0.62, 1.30, -0.62, 0.12), (1.02, 0.72, -0.60, 0.115), (0.98, 0.20, -0.86, 0.12), (1.25, -0.35, -1.0, 0.11)], 0.12),
        Membro::de(&[(-2.5, 0.25, 0.3, 0.33), (-2.6, 0.20, 0.85, 0.23), (-2.7, 0.04, 1.30, 0.15), (-2.85, -0.22, 1.75, 0.08)], 0.3),
        Membro::de(&[(-2.6, 0.25, 0.2, 0.31), (-2.85, 0.18, -0.30, 0.21), (-2.92, 0.02, -0.85, 0.14), (-2.85, -0.22, -1.35, 0.07)], 0.3),
        Membro::de(&[(2.2, 0.25, 0.2, 0.28), (2.55, 0.18, 0.60, 0.19), (2.78, 0.02, 1.00, 0.12), (2.9, -0.22, 1.40, 0.07)], 0.25),
        Membro::de(&[(2.2, 0.25, 0.2, 0.27), (2.55, 0.16, -0.20, 0.18), (2.85, 0.0, -0.50, 0.12), (3.1, -0.22, -0.75, 0.07)], 0.25),
        // Toquinho de raiz partida na crista.
        Membro::de(&[(-0.75, 1.7, -0.1, 0.22), (-0.85, 2.02, -0.32, 0.17), (-0.80, 2.24, -0.48, 0.14)], 0.2),
    ];
    let l = Arc::new(Lenho { membros, sulcos: Sulcos { fundura: 0.16, largura: 0.38, quebra: 0.16, gomos: 0.16, torce: 0.05, semente: 41 } });
    let corpo = encardir(&l, l.esculpir(0.055, -0.35, 9.0, 6_000, |_| {}, |_, _| Mat::Casca), cor::hex(0x6A543F), 51, 0.7);
    let corpo = musgo(corpo, 61, 0.66, |_| true);
    let mut d = Dado::novo(62);
    // Três cogumelos no pé e uma samambaia que se agarrou na crista.
    let cogu = juntar([(-1.95, 0.75, 0.42, 0.17), (-1.78, 0.98, 0.30, 0.12), (-2.10, 1.08, 0.24, 0.10)].map(|(x, z, h, r)| cogumelinho(h, r, 14, cor::hex(0x9C5A30), 63 + (h * 100.0) as u64).mover(x, 0.0, z)));
    let feto = juntar((0..4).map(|k| fronde(d.entre(0.50, 0.70), 0.25, 64.0, 110.0, 8, cor::hex(0x4E6A2C), &mut d).girar_y(90.0 * k as f32 + d.mm(30.0)))).mover(0.55, 2.02, -0.02);
    pronta("raiz_arco", 0.6, [corpo, cogu, feto]).ocupa(-2.45, 0.2, 0.62).ocupa(2.3, 0.2, 0.52).acabar(0.6, 0.8)
}

/// Tronco que caiu faz anos e apodreceu por dentro: dá para ver o outro lado.
pub fn tronco_oco() -> Modelo {
    let eixo = |x: f32| vec3(x, 0.87 + 0.04 * (x * 0.9).sin(), 0.10 * (x * 0.5 + 0.7).cos());
    let raio = |x: f32| 0.94 + 0.05 * (x * 0.8 + 1.0).sin();
    // Vetor do eixo até o ponto, visto pela boca.
    let raial = move |p: Vec3| (p - eixo(p.x)).truncate().extend(0.0) * Vec3::Y + Vec3::Z * (p.z - eixo(p.x).z);
    let miolo = move |p: Vec3| {
        let v = raial(p);
        v.length() - 0.70 - 0.07 * ruido3(vec3(p.x * 0.7, v.y * 1.6, v.z * 1.6), 9)
    };
    let pele = move |x: f32, g: f32| {
        let n = vec3(0.0, g.to_radians().sin(), g.to_radians().cos());
        (eixo(x) + n * raio(x), n)
    };
    let mut l = Lenho {
        membros: vec![Membro::novo(&(0..=8).map(|k| mistura(-4.0, 4.0, k as f32 / 8.0)).map(|x| eixo(x).extend(raio(x))).collect::<Vec<_>>(), 0.3)],
        sulcos: Sulcos { fundura: 0.13, largura: 0.42, quebra: 0.13, gomos: 0.10, torce: 0.03, semente: 45 },
    };
    let toco = Quebrado::novo(pele(-2.2, 58.0), 0.62, 0.24, &mut l.membros);
    let l = Arc::new(l);
    // O que já caiu, negativo do lado de fora: os dentes das duas bocas, a janela podre no alto e a
    // rachadura que corre dela até a ponta.
    let boca = move |p: Vec3| {
        let v = raial(p).normalize_or(Vec3::Y);
        let dente = 0.34 * ruido3(vec3(v.y * 1.5, v.z * 1.5, p.x.signum() * 3.0), 10) + 0.42 * ruido3(vec3(v.y * 5.5, v.z * 5.5, p.x.signum() * 7.0), 11).abs();
        (3.35 + dente - p.x.abs()) * 0.5
    };
    let janela = |p: Vec3| ((p - vec3(0.75, 1.80, 0.05)) / vec3(0.95, 0.60, 0.46)).length() - 1.0 + 0.22 * ruido3(p * 2.6, 12);
    let racha = |p: Vec3| ((p.z - 0.05 - 0.13 * (p.x * 2.1).sin()).abs() - 0.035 * (p.x - 0.4)).max(0.9 - p.y).max(1.2 - p.x);
    let corpo = l.esculpir(
        0.06,
        -0.06,
        9.0,
        5_600,
        |b| {
            toco.cortar(b);
            b.livre(Vec3::Y * 0.9, 5.0, move |q| miolo(q + Vec3::Y * 0.9)).cavar().fundir(0.04);
            b.livre(Vec3::ZERO, 5.0, boca).cavar();
            b.livre(Vec3::ZERO, 5.0, move |p| janela(p) * 0.42).cavar().fundir(0.04);
            b.livre(Vec3::ZERO, 5.0, racha).cavar();
        },
        |p, _| {
            if miolo(p) < 0.07 || boca(p).min(janela(p) * 0.42).min(racha(p)) < 0.03 || toco.no_corte(p) {
                Mat::MadeiraVelha
            } else {
                Mat::Casca
            }
        },
    );
    let corpo = encardir(&l, corpo, cor::hex(0x68543F), 55, 0.7).cada(|v| {
        // Por dentro escurece longe da luz: das bocas e da janela. A parede partida é clara no meio da
        // grossura, e só na cor: o material troca de triângulo em triângulo e faria dente.
        if v.mat == Mat::MadeiraVelha {
            let casca = raio(v.p.x) - raial(v.p).length();
            let partida = (degrau(0.0, 0.10, miolo(v.p)) * degrau(0.0, 0.10, casca)).max(toco.cerne(v.p));
            let luz = degrau(1.6, 3.4, v.p.x.abs()).max(0.6 * degrau(1.6, 0.4, (v.p.x - 0.75).abs())).max(partida);
            v.cor *= vec3(0.80, 0.68, 0.55).lerp(vec3(1.25, 1.04, 0.76), partida) * mistura(0.30, 1.0, luz);
        }
    });
    // Longe dos dentes das bocas e da janela: ali a parede é mais fina que o mergulho da manta.
    let corpo = musgo(corpo, 65, 0.60, |p| miolo(p) > 0.12 && p.x.abs() < 2.95 && janela(p) > 0.22 && !toco.no_corte(p));
    let mut d = Dado::novo(66);
    let mut orelha = |x: f32, g: f32, r: f32| {
        let (p, n) = pele(x, g);
        encaixar(orelha_de_pau(r, 660 + (x * 10.0 + 50.0) as u64), p - n * 0.05, n, d.mm(9.0))
    };
    let lado = juntar([orelha(-1.35, 8.0, 0.36), orelha(-0.95, 27.0, 0.27), orelha(-0.72, 3.0, 0.31), orelha(-1.70, 30.0, 0.22), orelha(2.1, 14.0, 0.28), orelha(2.45, 30.0, 0.21), orelha(1.9, 172.0, 0.33), orelha(1.5, 155.0, 0.25), orelha(-2.7, 170.0, 0.30)]);
    let arv = Arvore::nova(&corpo);
    let topo = |x: f32, z: f32| tocar(&arv, vec3(x, 4.0, z), Vec3::NEG_Y) - Vec3::Y * 0.03;
    let em_pe = juntar([(-0.55, 0.22, 0.40, 0.15), (-0.38, 0.02, 0.28, 0.11), (-0.72, -0.05, 0.22, 0.09), (2.75, -0.35, 0.30, 0.12)].map(|(x, z, h, r)| cogumelinho(h, r, 14, cor::hex(0xA06438), 70 + (h * 100.0) as u64).mover_v(topo(x, z))));
    let feto = juntar((0..5).map(|k| fronde(d.entre(0.60, 0.90), 0.30, 64.0, 112.0, 9, cor::hex(0x4E6A2C), &mut d).girar_y(72.0 * k as f32 + d.mm(24.0)))).mover_v(topo(-2.85, -0.1));
    let lascas = toco.lascas(8).mat(Mat::MadeiraVelha).tingir(|_| vec3(0.85, 0.80, 0.72));
    let m = pronta("tronco_oco", 0.6, [corpo, lado, em_pe, feto, lascas]).ponto("esconde", vec3(0.0, 0.18, 0.05), 90.0);
    [-2.7, -0.9, 0.9, 2.7].iter().fold(m, |m, &x| m.ocupa(x, 0.05, 0.95)).acabar(0.6, 0.8)
}

/// Toco de árvore derrubada: anéis à vista, rachaduras, e a marca dos gnomos: um degrau e um remendo.
pub fn toco_velho() -> Modelo {
    let mut membros = vec![Membro::de(&[(0.0, -0.9, 0.0, 1.55), (0.0, 0.0, 0.0, 1.38), (0.0, 0.5, 0.0, 1.22), (0.0, 1.1, 0.0, 1.14), (0.0, 2.4, 0.0, 1.10)], 0.35)];
    let mut d = Dado::novo(81);
    for g in [62.0f32, 104.0, 158.0, 196.0, 243.0, 292.0, 338.0] {
        let g = g + d.mm(8.0);
        let (fora, lado, k) = (rumo(g), rumo(g + 90.0) * d.mm(0.35), d.entre(0.88, 1.12));
        membros.push(Membro::novo(&[(fora * 0.75 + Vec3::Y * 1.05).extend(0.28), (fora * 1.12 + Vec3::Y * 0.55).extend(0.34 * k), (fora * 1.45 * k + Vec3::Y * 0.22 + lado * 0.5).extend(0.27 * k), (fora * 1.80 * k + Vec3::Y * 0.03 + lado).extend(0.18 * k), (fora * 2.15 * k - Vec3::Y * 0.20 + lado * 1.3).extend(0.09)], 0.35));
    }
    let l = Arc::new(Lenho { membros, sulcos: Sulcos { fundura: 0.15, largura: 0.42, quebra: 0.18, gomos: 0.13, torce: 0.02, semente: 47 } });
    // A árvore caiu para trás e arrancou uma crista de lascas daquele lado.
    let dobradica = rumo(212.0);
    let altura = move |p: Vec3| {
        let k = degrau(0.62, 0.95, p.dot(dobradica));
        1.44 + 0.05 * p.x + 0.015 * ruido3(p * vec3(6.0, 0.0, 6.0), 13) + k * (0.26 + 0.34 * ruido3(p * vec3(5.0, 0.0, 5.0), 14))
    };
    let racha = move |p: Vec3| {
        [(150.0, 1.0), (278.0, 0.8), (86.0, 0.65)]
            .iter()
            .map(|&(g, k): &(f32, f32)| {
                let (ao, de) = (p.dot(rumo(g)), p.dot(rumo(g + 90.0)) + 0.05 * (p.dot(rumo(g)) * 6.0).sin());
                (de.abs() - k * (0.02 + 0.075 * ao)).max(0.10 - ao)
            })
            .fold(f32::MAX, f32::min)
            .max(0.95 - p.y)
    };
    // Degrau cortado a machadinha, de frente para quem chega.
    let frente = 16.0;
    let degrau_ = move |p: Vec3| {
        let (ao, de) = (p.dot(rumo(frente)), p.dot(rumo(frente + 90.0)));
        // O fundo é inclinado, os lados se abrem para fora e o piso já está gasto no meio.
        let fundo = 0.62 + 0.16 * (1.4 - p.y) + 0.05 * ruido3(p * 4.0, 15) - ao;
        let lados = de.abs() - 0.42 - 0.75 * (ao - 0.62) - 0.22 * (p.y - 0.75);
        fundo.max(lados * 0.75).max(0.72 + 0.10 * de * de + 0.03 * ruido3(p * 5.0, 16) - p.y)
    };
    let corpo = l.esculpir(
        0.055,
        -0.35,
        9.0,
        7_000,
        |b| {
            b.livre(Vec3::ZERO, 5.0, move |p| (altura(p) - p.y) * 0.7).cavar().fundir(0.02);
            b.livre(Vec3::ZERO, 5.0, racha).cavar();
            b.livre(Vec3::ZERO, 5.0, degrau_).cavar().fundir(0.02);
        },
        |p, n| {
            if racha(p) < 0.02 && p.y < altura(p) - 0.06 {
                Mat::Terra
            } else if degrau_(p) < 0.02 || p.dot(dobradica) > 0.66 && p.y > 1.42 {
                Mat::Madeira
            } else if n.y > 0.6 && p.y > 1.25 {
                Mat::Corte
            } else {
                Mat::Casca
            }
        },
    );
    let corpo = encardir(&l, corpo, cor::hex(0x66523F), 57, 0.7).cada(|v| match v.mat {
        // Anos de sol e chuva deixaram o topo cinzento; o degrau é corte novo.
        Mat::Corte => v.cor *= vec3(0.66, 0.66, 0.66) * mistura(1.0, 0.72, degrau(0.5, 1.15, v.p.x.hypot(v.p.z))),
        Mat::Madeira if v.p.dot(dobradica) > 0.4 => v.cor *= vec3(0.62, 0.56, 0.50),
        Mat::Madeira => v.cor *= mistura(0.70, 1.05, degrau(0.0, 0.45, v.p.dot(rumo(frente + 90.0)).abs())),
        _ => {}
    });
    let corpo = musgo(corpo, 67, 0.72, move |p| degrau_(p) > 0.16 && racha(p) > 0.05 && (p.y < 1.30 || p.y < 1.62 && p.dot(dobradica) > 0.55));
    // Gravata de madeira nova segurando a rachadura maior, com um prego em cada ponta.
    let borda: Vec<Vec2> = [(-0.28, -0.14), (0.0, -0.06), (0.28, -0.13), (0.27, 0.14), (0.0, 0.06), (-0.27, 0.13)].iter().map(|&(x, y)| vec2(x, y)).collect();
    let gravata = juntar([chapa(&arredondar(&borda, 0.03, 2, true), &[], 0.10, 0.02).girar_x(-90.0).pintar(Mat::Madeira, cor::hex(0xD9B27A)), prego(0.035).mover(-0.19, 0.05, 0.0), prego(0.035).mover(0.19, 0.05, 0.01)]).girar_y(150.0);
    let onde = rumo(150.0) * 0.80;
    let gravata = gravata.mover_v(onde + Vec3::Y * (altura(onde) + 0.01));
    let mut orelha = |y: f32, g: f32, r: f32| {
        let (p, n) = l.pele(0, y, g);
        encaixar(orelha_de_pau(r, 810 + (y * 100.0) as u64), p, n, d.mm(9.0))
    };
    let lado = juntar([orelha(0.80, 312.0, 0.30), orelha(1.02, 324.0, 0.24), orelha(1.14, 305.0, 0.20), orelha(0.86, 128.0, 0.27), orelha(1.08, 138.0, 0.20)]);
    let pe = juntar([(1.42, 0.92, 0.50, 0.20), (1.62, 0.70, 0.36, 0.14), (1.24, 1.12, 0.28, 0.11), (1.66, 1.02, 0.22, 0.09)].map(|(x, z, h, r)| cogumelinho(h, r, 14, cor::hex(0x854A36), 85 + (h * 100.0) as u64).mover(x, 0.0, z)));
    let estilhas = juntar([(212.0, 0.50, 82), (234.0, 0.38, 83), (190.0, 0.34, 84)].map(|(g, c, s)| lascas(rumo(g) * 0.80 + Vec3::Y * 1.50, (Vec3::Y + rumo(g) * 0.10).normalize(), 0.17, c, 6, s))).tingir(|_| vec3(0.62, 0.56, 0.50));
    // Pedra chata encostada: o primeiro degrau da escada.
    let calco = pedra(vec3(0.78, 0.30, 0.50), 88).tingir(|_| vec3(0.62, 0.60, 0.56)).girar_y(frente + 6.0).mover_v(rumo(frente) * 1.62);
    pronta("toco_velho", 0.6, [corpo, gravata, lado, pe, estilhas, calco]).ocupa(0.0, 0.0, 1.5).acabar(0.6, 0.8)
}

/// Galho que caiu no último vento, ainda com umas folhas.
pub fn galho_caido() -> Modelo {
    let grossos = [
        vec![(-2.75, 0.17, 0.10, 0.20), (-1.5, 0.17, -0.10, 0.18), (-0.3, 0.25, 0.04, 0.155), (0.8, 0.21, 0.14, 0.12), (1.7, 0.29, -0.04, 0.085), (2.3, 0.42, -0.20, 0.06)],
        vec![(-1.0, 0.20, -0.06, 0.115), (-0.45, 0.45, -0.50, 0.09), (0.15, 0.60, -0.92, 0.065), (0.55, 0.64, -1.22, 0.05)],
        vec![(0.2, 0.22, 0.08, 0.105), (0.72, 0.32, 0.56, 0.08), (1.30, 0.25, 0.95, 0.06), (1.65, 0.14, 1.12, 0.05)],
        vec![(1.15, 0.24, 0.08, 0.075), (1.42, 0.56, 0.22, 0.06), (1.62, 0.84, 0.32, 0.05)],
        // Toco do lado, partido na queda.
        vec![(-1.72, 0.18, -0.05, 0.13), (-1.80, 0.42, 0.22, 0.10), (-1.78, 0.62, 0.40, 0.09)],
    ];
    let l = Arc::new(Lenho { membros: grossos.iter().map(|p| Membro::de(p, 0.10)).collect(), sulcos: Sulcos { fundura: 0.07, largura: 0.24, quebra: 0.18, gomos: 0.14, torce: 0.08, semente: 48 } });
    let corte = |p: Vec3| p.x + 2.45 - 0.22 * ruido3(p * vec3(0.0, 5.0, 5.0), 17) - p.y * 0.5;
    let corpo = l.esculpir(
        0.04,
        -0.05,
        9.0,
        3_600,
        |b| {
            b.livre(Vec3::ZERO, 5.0, move |p| corte(p) * 0.6).cavar();
        },
        |p, _| if corte(p) < 0.06 { Mat::Madeira } else { Mat::Casca },
    );
    let corpo = encardir(&l, corpo, cor::hex(0x6C5A48), 58, 0.35);
    let corpo = musgo(corpo, 68, 0.78, |p| p.x > -2.2);
    let mut d = Dado::novo(86);
    let mut m = corpo.com(lascas(vec3(-2.36, 0.17, 0.09), Vec3::NEG_X, 0.15, 0.30, 9, 87).tingir(|_| vec3(0.85, 0.78, 0.68)));
    // Raminhos finos: (de onde, para onde, comprimento).
    let ramos = [((2.28, 0.42, -0.20), (1.0, 0.35, -0.3), 0.75), ((2.0, 0.35, -0.10), (0.6, 0.5, 0.7), 0.55), ((0.52, 0.64, -1.20), (0.7, 0.15, -0.7), 0.65), ((0.30, 0.61, -1.02), (0.9, 0.7, 0.1), 0.50), ((1.62, 0.15, 1.10), (0.9, 0.12, 0.5), 0.60), ((1.10, 0.29, 0.82), (0.3, 0.6, 0.8), 0.50), ((1.60, 0.83, 0.32), (0.3, 0.8, 0.4), 0.45), ((1.46, 0.60, 0.24), (0.9, 0.6, -0.4), 0.45), ((-0.30, 0.50, -0.60), (-0.3, 0.7, -0.6), 0.42)];
    for (k, (o, para, c)) in ramos.into_iter().enumerate() {
        let (o, para) = (Vec3::from(o), Vec3::from(para).normalize());
        let p: Vec<Vec3> = (0..5).map(|i| i as f32 / 4.0).map(|t| o + para * c * t + d.vec3(0.03) * t + Vec3::Y * 0.10 * t * t).collect();
        m.somar(tubo(&p, |t| 0.045 * (1.0 - t * 0.65), 5, Ponta::Aberta).pintar(Mat::Casca, cor::hex(0x5C4A3A)));
        // Folhas na ponta: quase todas secas, duas ainda verdes.
        for i in 0..[4, 2, 4, 3, 4, 2, 4, 3, 2][k] {
            let c = if k == 0 || k == 6 { cor::hex(0x5E6C30) } else { *d.escolhe(&[cor::hex(0x8E4F2B), cor::hex(0x8A6230), cor::hex(0x6B4329)]) };
            let f = folha_fina(d.entre(0.38, 0.56), d.entre(0.24, 0.32), d.entre(0.2, 0.7), d.entre(15.0, 70.0), cor::variar(c, &mut d, 0.15)).dois_lados();
            let giro = para.x.atan2(para.z).to_degrees() - 90.0 + [0.0, 62.0, -58.0, 24.0][i] + d.mm(15.0);
            m.somar(f.girar_z(d.entre(-25.0, 25.0)).girar_y(giro).mover_v(p[4 - i.min(2)]));
        }
    }
    pronta("galho_caido", 0.6, [m]).ocupa(-1.6, 0.0, 0.35).ocupa(-0.5, 0.0, 0.35).ocupa(0.7, 0.15, 0.35).acabar(0.6, 0.5)
}
