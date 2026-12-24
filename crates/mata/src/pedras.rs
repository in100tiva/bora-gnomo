//! Pedras da mata e as do rio.
use crate::adorno::*;
use crate::folhas::*;
use forja::prelude::*;

/// Pedra de campo: bloco lascado em planos, meio enterrado. `mais` faz os cortes próprios de cada uma.
/// Devolve a pedra com as gretas e a forma lisa, de onde nasce o musgo: em cima das gretas ele espetaria.
fn rocha(tam: Vec3, planos: usize, gretas: usize, tri: usize, semente: u64, mais: impl Fn(&mut Barro)) -> (Malha, Malha) {
    let mut d = Dado::novo(semente);
    let r = tam * 0.5;
    let (menor, s) = (r.min_element(), semente as u32);
    let mut b = Barro::novo();
    b.caixa(Vec3::ZERO, r, menor * 0.35).graus(d.mm(9.0), 0.0, d.mm(9.0));
    for _ in 0..planos {
        let n = (d.vec3(1.0) + Vec3::Y * 0.25).normalize_or(Vec3::Y);
        b.livre(n * (n * r).length() * d.entre(0.84, 1.06), menor * 8.0, move |p| -p.dot(n)).cavar().fundir(menor * 0.05);
    }
    mais(&mut b);
    b.amassar(menor * 0.07, 1.5 / menor, s).amassar(menor * 0.025, 4.5 / menor, s + 1);
    let celula = (menor * 0.065).max(0.016);
    let y = -r.y * 0.68;
    let assentada = |m: Malha| m.manter(|p| p.y > y).mover(0.0, -y - 0.05, 0.0);
    let lisa = assentada(b.esculpir(celula * 2.2));
    // Gretas em V, por onde a pedra vai se partir um dia: fecham no fundo e somem onde o ruído deixa.
    for _ in 0..gretas {
        let (n, o) = (vec3(d.mm(1.0), d.mm(0.25), d.mm(1.0)).normalize_or(Vec3::X), d.mm(0.35) * menor);
        b.livre(Vec3::ZERO, menor * 8.0, move |p| {
            let folha = (p.dot(n) - o + ruido3(p * 1.4 / menor, s) * menor * 0.35).abs();
            let boca = menor * (0.050 + 0.07 * ruido3(p * 1.1 / menor, s + 5));
            (folha - boca * degrau(0.78, 0.98, (p / r).length())) * 0.7
        })
        .cavar();
    }
    let c = cor::variar(cor::hex(0x79746B), &mut d, 0.08);
    let m = assentada(b.esculpir(celula).simplificar(tri, menor * 0.03)).normais(42.0).pintar(Mat::Pedra, c).cada(|v| {
        // Clara em cima, encardida de terra embaixo, com manchas largas.
        let mancha = fbm3(v.p * 1.1 / menor, 3, s + 2);
        v.cor *= mistura(0.45, 1.0, degrau(-0.02, r.y * 0.8, v.p.y)) * (1.0 + 0.35 * mancha);
        v.cor *= Vec3::ONE.lerp(vec3(1.08, 1.04, 0.84), degrau(0.0, 0.4, mancha));
        v.tri = true;
    });
    (m, lisa)
}

/// Musgo do lado de cima e da sombra (rumo -X). `falta`: 0,4 = quase tudo coberto, 0,9 = só manchas.
fn musgo((pedra, lisa): (Malha, Malha), aresta: f32, tufo: f32, grosso: f32, falta: f32, semente: u32) -> Malha {
    let esp = move |p: Vec3, n: Vec3| {
        let e = degrau(0.10, 0.85, n.y - n.x * 0.25) + fbm3(p * 0.45 / tufo, 3, semente) * 1.1 + ruido3(p * 1.6 / tufo, semente + 1) * 0.12 - falta;
        if e > 0.0 { (e * grosso * 2.5).min(grosso) } else { e * 0.6 }
    };
    esverdear(pedra, esp).com(manta(&lisa, aresta, tufo, semente, esp))
}

/// A pequena, partida em duas pelo gelo de algum inverno.
pub fn pedra_a() -> Modelo {
    let inteira = |lado: f32, s: u64| {
        rocha(vec3(0.70, 0.58, 0.60), 7, 0, 700, s, move |b| {
            b.livre(Vec3::X * 0.10, 2.0, move |p| lado * (p.x + p.z * 0.30 + 0.06 * ruido3(p * 6.0, 9))).cavar();
        })
        .0
    };
    let m = inteira(1.0, 306).com(inteira(-1.0, 306).girar_z(-9.0).mover(0.06, 0.0, 0.03));
    pronta("pedra_a", 0.4, [m]).ocupa(0.0, 0.0, 0.34).acabar(0.4, 0.35)
}

/// A do musgo, com uma samambaia nascida na greta.
pub fn pedra_b() -> Modelo {
    let m = musgo(rocha(vec3(1.22, 0.98, 1.00), 7, 2, 1_300, 306, |_| {}), 0.16, 0.24, 0.07, 0.62, 312);
    let mut d = Dado::novo(322);
    let topo = tocar(&Arvore::nova(&m), vec3(0.16, 3.0, 0.14), Vec3::NEG_Y) - Vec3::Y * 0.03;
    let feto = juntar((0..5).map(|k| fronde(d.entre(0.42, 0.60), 0.24, d.entre(58.0, 74.0), 120.0, 7, cor::hex(0x4E6A2C), &mut d).girar_y(72.0 * k as f32 + d.mm(18.0)))).mover_v(topo);
    pronta("pedra_b", 0.5, [m, feto]).ocupa(0.0, 0.0, 0.56).acabar(0.5, 0.45)
}

/// A grande: rachou e deixou um assento, já gasto de tanto gnomo descansar ali.
pub fn pedra_c() -> Modelo {
    let grande = rocha(vec3(1.95, 1.45, 1.55), 7, 2, 2_200, 309, |b| {
        // Assento virado para +Z: encosto quase em pé, piso um pouco cavado.
        b.livre(vec3(0.18, 0.02, 0.28), 4.0, |p| (-p.z - p.y * 0.15 - 0.03 * ruido3(p * 4.0, 7)).max(0.05 * (p.x * 2.2).powi(2) - p.y).max(-p.x - 0.62 + p.y * 0.1)).cavar().fundir(0.05);
    });
    let caco = rocha(vec3(0.62, 0.40, 0.50), 6, 0, 350, 304, |_| {}).0.girar_y(35.0).mover(-0.98, -0.02, 0.62);
    let m = musgo(grande, 0.22, 0.30, 0.07, 0.86, 313);
    pronta("pedra_c", 0.5, [m, caco]).ocupa(-0.05, -0.05, 0.86).ocupa(-0.98, 0.62, 0.28).acabar(0.5, 0.6)
}

/// Sete seixos molhados, gastos pela água, com uma folha grudada no maior.
pub fn pedras_rio() -> Modelo {
    let mut d = Dado::novo(331);
    let lista: [(f32, f32, f32, f32, f32, u32); 7] = [(-0.28, 0.10, 0.44, 0.24, 0.36, 0x3F4547), (0.36, 0.22, 0.35, 0.20, 0.27, 0x543F34), (0.14, -0.34, 0.31, 0.17, 0.25, 0x33393C), (-0.52, -0.36, 0.23, 0.13, 0.19, 0x5E503C), (0.66, -0.16, 0.21, 0.13, 0.17, 0x40473B), (0.02, 0.54, 0.19, 0.11, 0.15, 0x6A5F52), (-0.62, 0.48, 0.15, 0.09, 0.12, 0x3A4146)];
    let m = juntar(lista.into_iter().enumerate().map(|(k, (x, z, a, h, b, c))| {
        let s = 340 + k as u32;
        let c = cor::variar(cor::hex(c), &mut d, 0.08);
        let veio = (d.vec3(1.0) * vec3(1.0, 0.4, 1.0)).normalize_or(Vec3::X);
        let m = esfera(1.0, [10, 7, 7, 5, 5, 5, 4][k]).cada(|v| v.p *= vec3(1.0, if v.p.y < 0.0 { 0.75 } else { 1.0 }, 1.0)).escalar(a, h, b).tremer(b * 0.16, 1.6 / a, s);
        m.pintar(Mat::Cera, c)
            .cada(|v| {
                // Um fio de quartzo atravessa algumas; embaixo tem limo.
                let q = (v.p.dot(veio) / b + 0.12 + 0.35 * ruido3(v.p * 4.0, s)).abs();
                let limo = degrau(h * 0.15, -h * 0.45, v.p.y);
                v.cor = v.cor * (1.0 + 0.95 * fbm3(v.p * 4.5, 3, s)) + Vec3::splat(0.08) * if k % 3 == 0 { degrau(0.14, 0.03, q) } else { 0.0 };
                v.cor = v.cor.lerp(cor::hex(0x333D22), limo * 0.75);
                v.tri = true;
            })
            .girar_y(d.f() * 360.0)
            .mover(x, h * 0.42, z)
    }));
    let arv = Arvore::nova(&m);
    let folha = folha_fina(0.32, 0.18, 0.0, 0.0, cor::hex(0x6B4226)).girar_y(38.0).mover(-0.42, 0.6, 0.16).grudar_em(&arv, Vec3::NEG_Y, 1.4, 0.008).dois_lados();
    pronta("pedras_rio", 0.5, [m, folha]).ocupa(0.0, 0.0, 0.72).acabar(0.5, 0.3)
}
