//! Predinho de caixas de fósforo, três camas por andar.
//!
//! Ficha: cada andar tem 2,5 × 1,7 u de chão e 1,28 de altura. Papel pintado manda; cartão cru, a tira de riscar e o linho das camas temperam.
//! Conta história: cada caixa veio de uma cozinha diferente. De um lado a gaveta puxada mostra a cama, com cortina de retalho; do outro,
//! no vão que ela deixou, há uma sacada com as coisas de quem mora ali. O telhado é uma carteira de fósforos aberta, com os palitos ainda
//! dentro. O jogo empilha: um modelo por andar e o telhado por último.
use casas::comum::*;
use engenhocas::oficina::{carretel, crescente, enrolado, flor};
use forja::prelude::*;

/// Altura de um andar.
pub const ANDAR: f32 = 1.28;
/// Uma caixa: comprimento em X, altura e fundura em Z, e a grossura do cartão.
const L: f32 = 2.46;
const H: f32 = 1.26;
const F: f32 = 1.70;
const E: f32 = 0.05;
/// Quanto a gaveta sai para o lado, e a altura dela.
const SAI: f32 = 0.56;
const GAVETA: f32 = 0.60;
/// Meio do rótulo, que guarda a porta ou a janela grande.
const MEIO: f32 = 0.20;
const CARTAO: Vec3 = cor::hex(0xD8C7A2);
const LIXA: Vec3 = cor::hex(0x463129);

struct Caixinha {
    nome: &'static str,
    papel: u32,
    risco: u32,
    /// Para que lado a gaveta abre.
    lado: f32,
    /// Quanto quem empilhou errou: giro e passo.
    torto: (f32, f32, f32),
    manta: [u32; 2],
    /// O desenho do rótulo, em volta de uma janela de raio 0,17 na origem.
    desenho: fn() -> Malha,
    /// O que há na sacada: o chão dela é y = 0, e a rua fica para +Z.
    mora: fn() -> Malha,
}

pub fn predio() -> Modelo {
    let c = Caixinha { nome: "predio", papel: 0xC28F33, risco: 0xE9DFC4, lado: 1.0, torto: (0.0, 0.0, 0.0), manta: [0xA3402C, 0xE4D8B8], desenho: Malha::nova, mora: banco_e_vaso };
    let mut m = caixa_de_fosforo(&c);
    // A porta fura o rótulo; na frente, uma moeda de degrau e um pedaço de canudo de toldo.
    m.somar(porta().mover(MEIO, 0.03, F * 0.5 + 0.02));
    let moeda = torno(&[vec2(0.0, 0.0), vec2(0.40, 0.0), vec2(0.42, 0.02), vec2(0.42, 0.06), vec2(0.39, 0.075), vec2(0.35, 0.055), vec2(0.0, 0.055)], 26, 40.0).pintar(Mat::Metal, cor::hex(0xB98A4A));
    m.somar(moeda.com(rosca(0.20, 0.012, 16, 4).mover(0.0, 0.056, 0.0).pintar(Mat::Metal, cor::hex(0xB98A4A))).girar_z(1.5).mover(MEIO + 0.03, -0.01, F * 0.5 + 0.44));
    m.somar(toldo().mover(MEIO, 1.02, F * 0.5));
    let m = Modelo::novo("predio", m)
        .ponto("porta", vec3(MEIO, 0.0, F * 0.5 + 0.95), 180.0)
        .ponto("adorno_floreira", vec3(1.02, 0.0, F * 0.5 + 0.30), 0.0)
        .ponto("adorno_guirlanda", vec3(MEIO, 0.60, F * 0.5 + 0.10), 0.0)
        .ponto("adorno_correio", vec3(-1.78, 0.0, F * 0.5 + 0.55), -14.0)
        .ponto("adorno_laco", vec3(MEIO + 0.72, 1.13, F * 0.5 + 0.06), 0.0)
        .ocupa(-0.72, 0.0, 0.88)
        .ocupa(0.0, 0.0, 0.92)
        .ocupa(0.72, 0.0, 0.88)
        .ocupa(1.38, 0.0, 0.62);
    acender(m, &c).repartir(&["telhado", "parede", "porta"])
}
pub fn predio_2() -> Modelo {
    andar(&Caixinha { nome: "predio_2", papel: 0x3B7F7B, risco: 0xE9DFC4, lado: -1.0, torto: (3.5, 0.03, -0.04), manta: [0xC9973A, 0x6B4A39], desenho: chama, mora: roupa_no_varal })
}
pub fn predio_3() -> Modelo {
    andar(&Caixinha { nome: "predio_3", papel: 0xA2412E, risco: 0xE9DFC4, lado: 1.0, torto: (-3.0, -0.05, 0.03), manta: [0x3E506E, 0xCDBF9C], desenho: peixe, mora: vara_de_pesca })
}
pub fn predio_4() -> Modelo {
    andar(&Caixinha { nome: "predio_4", papel: 0x5E4668, risco: 0xE9DFC4, lado: -1.0, torto: (2.5, 0.05, 0.02), manta: [0x5D7A45, 0xE4D8B8], desenho: lua, mora: luneta })
}

fn andar(c: &Caixinha) -> Modelo {
    let mut m = caixa_de_fosforo(c);
    m.somar((c.desenho)().mover(MEIO, H * 0.52, F * 0.5 + 0.022));
    let vidro = janelinha(0.175, Mat::Madeira, cor::hex(0xB98C58), 30).mover(MEIO, H * 0.52, F * 0.5 + 0.045);
    let (giro, x, z) = c.torto;
    let torta = m.com(vidro).girar_y(giro).mover(x, 0.0, z);
    acender(Modelo::novo(c.nome, torta), c).repartir(&["telhado", "parede"])
}

/// Uma luz por andar: três janelas coladas viram um clarão só.
fn acender(m: Modelo, c: &Caixinha) -> Modelo {
    let (giro, x, z) = c.torto;
    let p = Quat::from_rotation_y(giro.to_radians()) * vec3(MEIO, H * 0.52, F * 0.5 + 0.35) + vec3(x, 0.0, z);
    clarear_vidros(m.luz(p, cor::JANELA_ACESA, 3.4, 1.3, 0.0).acabar(0.9, 0.7))
}

fn ret(l: f32, a: f32) -> Vec<Vec2> {
    vec![vec2(-l, -a), vec2(l, -a), vec2(l, a), vec2(-l, a)].into_iter().map(|p| p * 0.5).collect()
}

/// A caixa, com a capa de papel, a gaveta puxada com a cama dentro, duas janelas e o lance de escada.
fn caixa_de_fosforo(c: &Caixinha) -> Malha {
    let papel = cor::hex(c.papel);
    let mut d = Dado::novo(c.papel as u64);
    // A quina de papel gasta clareia, e o lado de dentro é cartão cru na sombra.
    let folha = |x: f32, y: f32, z: f32, fora: Vec3| {
        caixa(x, y, z, 0.0118).refinar(0.6).pintar(Mat::Papel, papel).cada(move |v| {
            let n = v.n.dot(fora);
            if n < -0.7 {
                v.cor = CARTAO * 0.42;
            } else if n < 0.95 && v.n.abs().max_element() < 0.97 {
                v.cor = v.cor.lerp(CARTAO * 1.05, 0.55);
            }
        })
    };
    let capa = juntar([
        folha(L, H, E, Vec3::Z).mover(0.0, H * 0.5, (F - E) * 0.5),
        folha(L, H, E, -Vec3::Z).mover(0.0, H * 0.5, (E - F) * 0.5),
        folha(L, E, F - E, Vec3::Y).mover(0.0, H - E * 0.5, 0.0),
        folha(L, E, F - E, -Vec3::Y).mover(0.0, E * 0.5, 0.0),
    ]);
    let mut m = capa.osso(2);
    // Frente e costas: tira de riscar embaixo, um filete em volta e o rótulo claro.
    for s in [1.0, -1.0] {
        let mut face = caixa(L * 0.985, 0.20, 0.016, 0.006).mover(0.0, 0.125, 0.0).refinar(0.4).pintar(Mat::Terra, LIXA);
        let risco = |l: f32, a: f32| chapa(&arredondar(&ret(l, a), 0.07, 2, true), &[arredondar(&ret(l - 0.055, a - 0.055), 0.05, 2, true)], 0.012, 0.004);
        face.somar(risco(L * 0.93, H * 0.74).mover(0.0, H * 0.585, 0.0).pintar(Mat::Papel, cor::hex(c.risco)));
        let rotulo = chapa(&arredondar(&ret(1.06, 0.80), 0.12, 3, true), &[], 0.014, 0.005).pintar(Mat::Papel, cor::hex(0xE6DAB8));
        face.somar(rotulo.mover(MEIO * s, H * 0.53, 0.0));
        m.somar(face.girar_y(if s > 0.0 { 0.0 } else { 180.0 }).mover(0.0, 0.0, s * (F * 0.5 + 0.004)));
    }
    m.somar((c.desenho)().girar_y(180.0).mover(MEIO, H * 0.53, -F * 0.5 - 0.022));
    for (k, (x, z)) in [(-0.60, 1.0), (0.98, 1.0), (-0.86, -1.0)].into_iter().enumerate() {
        let w = janelinha(0.155, Mat::Madeira, cor::hex(0xB98C58), 31 + k as u64).mover(0.0, 0.0, 0.02);
        m.somar(w.girar_y(if z > 0.0 { 0.0 } else { 180.0 }).mover(x, H * 0.56, z * F * 0.5));
    }
    m.somar(gaveta(c));
    m.somar(cortina(c).girar_y(90.0 * c.lado).mover(c.lado * (L * 0.5 - 0.06), E + GAVETA, 0.0));
    m.somar(sacada(c).girar_y(-90.0 * c.lado).mover(-c.lado * 0.945, E, 0.0));
    // Lance de escada na quina da esquerda: um andar emenda no de cima.
    for x in [-0.15, 0.15] {
        m.somar(tubo(&[vec3(x, -0.03, 0.0), vec3(x + d.mm(0.012), ANDAR * 0.5, d.mm(0.01)), vec3(x, ANDAR + 0.02, 0.0)], |_| 0.030, 5, Ponta::Plana).mover(-1.02, 0.0, F * 0.5 + 0.10).pintar(Mat::Madeira, cor::hex(0xC9A672)));
    }
    for k in 0..4 {
        let y = ANDAR * (k as f32 + 0.5) / 4.0;
        m.somar(caixa(0.40, 0.05, 0.05, 0.010).girar_z(d.mm(4.0)).mover(-1.02, y, F * 0.5 + 0.125).pintar(Mat::Madeira, cor::variar(cor::hex(0xB98C58), &mut d, 0.12)));
    }
    m
}

/// Dois panos listrados presos no alto da boca da caixa e abertos embaixo, em cima da cama. Nascem em y = 0, na beira da gaveta.
fn cortina(c: &Caixinha) -> Malha {
    const N: usize = 5;
    let (alto, meia) = (H - 2.0 * E - GAVETA, F * 0.5 - E - 0.01);
    let [a, b] = c.manta.map(cor::hex);
    let mut m = tubo(&[vec3(-meia, alto - 0.035, 0.0), vec3(meia, alto - 0.035, 0.0)], |_| 0.022, 6, Ponta::Plana).pintar(Mat::Madeira, cor::hex(0xC9A672));
    for s in [-1.0, 1.0] {
        for k in 0..N {
            let tira = superficie(2, 4, |u, v| {
                let q = (k as f32 + u) / N as f32;
                let larg = mistura(0.74, 0.34, v.powf(1.6));
                vec3(s * (meia - q * larg), (alto - 0.02) * (1.0 - v), 0.026 * (q * 21.0).sin())
            });
            m.somar(tira.normais(70.0).dois_lados().pintar(Mat::Linho, if k % 2 == 0 { a } else { b }));
        }
    }
    m
}

/// O vão que a gaveta deixou: parede de papel com uma janela, grade de palito e as coisas do morador.
fn sacada(c: &Caixinha) -> Malha {
    let (larg, alto, fundo, frente) = (F - 2.0 * E, H - 2.0 * E, -0.27, 0.24);
    let mut d = Dado::novo(c.papel as u64 + 5);
    let mut m = caixa(larg, alto, 0.03, 0.010).refinar(0.6).mover(0.0, alto * 0.5, fundo).pintar(Mat::Papel, cor::hex(c.papel).lerp(CARTAO, 0.55));
    m.somar(janelinha(0.165, Mat::Madeira, cor::hex(0xB98C58), 47).mover(0.40, 0.70, fundo + 0.035));
    for k in 0..7 {
        let x = (k as f32 / 6.0 - 0.5) * (larg - 0.08);
        m.somar(caixa(0.045, 0.37, 0.045, 0.010).girar_z(d.mm(2.5)).mover(x, 0.175, frente).pintar(Mat::Madeira, cor::variar(cor::hex(0xD9BC88), &mut d, 0.10)));
    }
    m.somar(fosforo(vec3(-larg * 0.5 + 0.01, 0.37, frente), vec3(larg * 0.5 - 0.07, 0.385, frente), false));
    m.com((c.mora)())
}

fn banco_e_vaso() -> Malha {
    let almofada = elipsoide(0.15, 0.05, 0.15, 5).mover(-0.40, 0.27, 0.0).pintar(Mat::Trico, cor::hex(0xA3402C));
    let banco = carretel(0.15, 0.24, cor::hex(0xC9A672), cor::hex(0x3B7F7B), 0.6).mover(-0.40, -0.01, 0.0);
    juntar([banco, almofada, vasinho(0xB8652F, 0xE9E1F0).escalar_t(1.25).mover(0.62, -0.01, -0.02), vasinho(0x3F6E74, 0xD98AA0).mover(0.34, -0.01, 0.06)])
}

fn roupa_no_varal() -> Malha {
    let pano = |l: &[(f32, f32)], mat: Mat, c: u32| {
        let l: Vec<Vec2> = l.iter().map(|&(x, y)| vec2(x, y)).collect();
        chapa(&arredondar(&l, 0.025, 2, true), &[], 0.024, 0.006).pintar(mat, cor::hex(c)).vento(|p| -p.y * 1.2)
    };
    let camisa = [(-0.13, 0.01), (-0.05, 0.01), (0.0, -0.03), (0.05, 0.01), (0.13, 0.01), (0.23, -0.11), (0.16, -0.17), (0.12, -0.12), (0.12, -0.36), (-0.12, -0.36), (-0.12, -0.12), (-0.16, -0.17), (-0.23, -0.11)];
    let meia = [(-0.05, 0.01), (0.05, 0.01), (0.05, -0.21), (0.16, -0.24), (0.18, -0.31), (0.12, -0.34), (-0.02, -0.33), (-0.06, -0.25)];
    let lenco = [(-0.13, 0.01), (0.13, 0.01), (0.12, -0.24), (-0.12, -0.24)];
    let x = F * 0.5 - E;
    varal_de(&[vec3(x, 1.06, 0.08), vec3(-x, 1.02, 0.08)], 0.07, 3, |k| match k {
        0 => pano(&meia, Mat::Trico, 0xC58F35),
        1 => pano(&camisa, Mat::Feltro, 0xA2412E),
        _ => pano(&lenco, Mat::Linho, 0xE4D8B8),
    })
}

/// Quem mora no andar do peixe pesca na cama do vizinho de baixo.
fn vara_de_pesca() -> Malha {
    let ponta = vec3(-0.18, 0.98, 0.78);
    let vara = tubo(&curva(&[vec3(-0.34, 0.02, -0.12), vec3(-0.30, 0.42, 0.20), vec3(-0.24, 0.76, 0.52), ponta], 8), |t| 0.026 - 0.014 * t, 5, Ponta::Redonda).pintar(Mat::Madeira, cor::hex(0xB98C58));
    let boia = ponta - Vec3::Y * 0.98;
    let linha = tubo(&[ponta, boia], |_| 0.010, 4, Ponta::Aberta).pintar(Mat::Corda, cor::LINHO);
    let bola = |c: u32, y: f32| elipsoide(0.055, 0.045, 0.055, 4).mover_v(boia + Vec3::Y * y).pintar(Mat::Louca, cor::hex(c));
    let balde = torno(&[vec2(0.0, 0.0), vec2(0.10, 0.0), vec2(0.14, 0.20), vec2(0.12, 0.20), vec2(0.09, 0.05), vec2(0.0, 0.05)], 14, 40.0).pintar(Mat::Metal, cor::hex(0x8C9296)).mover(0.36, -0.01, 0.02);
    let rabo = chapa(&arredondar(&[vec2(-0.03, -0.06), vec2(0.03, -0.06), vec2(0.03, 0.08), vec2(0.10, 0.19), vec2(0.0, 0.15), vec2(-0.10, 0.19), vec2(-0.03, 0.08)], 0.015, 2, true), &[], 0.03, 0.006).mover(0.36, 0.18, 0.02).pintar(Mat::Papel, cor::hex(0x3E6E88));
    juntar([vara, linha, bola(0xB8432F, 0.0), bola(0xEDE4CC, -0.045), balde, rabo])
}

/// Do último andar se olham as estrelas: três canos de caneta num tripé de fósforo.
fn luneta() -> Malha {
    let cano = |r: f32, de: f32, ate: f32, c: Vec3| {
        let p = [(r, de), (r, ate), (r * 0.78, ate), (r * 0.70, ate - 0.03), (0.0, ate - 0.03)].map(|(x, y)| vec2(x, y));
        torno(&p, 14, 40.0).pintar(Mat::Metal, c)
    };
    let corpo = juntar([cano(0.060, -0.24, 0.02, cor::LATAO), cano(0.074, 0.0, 0.26, cor::hex(0x35506E)), cano(0.090, 0.24, 0.42, cor::LATAO)]);
    let meio = vec3(-0.22, 0.56, 0.02);
    let mut m = corpo.apontar_y(vec3(0.10, 0.62, 0.78)).mover_v(meio);
    for (x, z) in [(-0.20, -0.14), (0.20, -0.10), (0.0, 0.16)] {
        m.somar(tubo(&[meio - Vec3::Y * 0.03, vec3(meio.x + x, -0.01, meio.z + z)], |_| 0.024, 5, Ponta::Plana).pintar(Mat::Madeira, cor::hex(0xD9BC88)));
    }
    m.com(vasinho(0x74496B, 0xE9D9A0).mover(0.58, -0.01, 0.0))
}

/// Tampa de pasta de dente com uma flor teimosa. A base fica em y = 0.
fn vasinho(pote: u32, petala: u32) -> Malha {
    let vaso = torno(&[vec2(0.0, 0.0), vec2(0.085, 0.0), vec2(0.125, 0.17), vec2(0.105, 0.17), vec2(0.09, 0.14), vec2(0.0, 0.14)], 12, 40.0).pintar(Mat::Louca, cor::hex(pote));
    let caule = tubo(&[Vec3::Y * 0.10, vec3(0.02, 0.28, 0.02), vec3(-0.01, 0.42, 0.05)], |_| 0.014, 4, Ponta::Aberta).pintar(Mat::Folha, cor::FOLHA);
    juntar([vaso, caule, flor(0.115, cor::hex(petala)).girar_x(28.0).mover(-0.01, 0.43, 0.05)])
}

/// Gaveta de cartão puxada para fora, com colchão, manta de duas listras e travesseiro.
fn gaveta(c: &Caixinha) -> Malha {
    let s = c.lado;
    let (alto, comp, fundo) = (GAVETA, L - 0.10, F - 2.0 * E - 0.03);
    let meio = s * SAI;
    let parede = |x: f32, y: f32, z: f32, p: Vec3| caixa(x, y, z, 0.0115).refinar(0.8).pintar(Mat::Papel, CARTAO).mover_v(p);
    let y = E + alto * 0.5;
    let mut m = juntar([
        parede(comp, 0.04, fundo, vec3(meio, E + 0.02, 0.0)),
        parede(comp, alto, 0.04, vec3(meio, y, fundo * 0.5)),
        parede(comp, alto, 0.04, vec3(meio, y, -fundo * 0.5)),
        parede(0.04, alto, fundo, vec3(meio + s * comp * 0.5, y, 0.0)),
        parede(0.04, alto, fundo, vec3(meio - s * comp * 0.5, y, 0.0)),
        // O fundo escuro da caixa, para não se ver o outro lado por cima da gaveta.
        caixa(0.03, H - 0.10, F - 0.10, 0.010).mover(s * 0.62, H * 0.5, 0.0).pintar(Mat::Papel, cor::hex(0x2C231C)),
    ]);
    let x = s * (L * 0.5 + SAI * 0.5 - 0.07);
    let (cama, larg) = (fundo - 0.14, 0.50);
    // Daqui para cima a forja dobra as voltas da quina, e a cama pesaria mais que a caixa.
    const FOFO: f32 = 0.049;
    m.somar(caixa(larg, 0.20, cama, FOFO).mover(x, 0.22, 0.0).pintar(Mat::Linho, cor::hex(0xD9CDB0)));
    let onda = |v: &mut Vert| v.p.y += 0.018 * (v.p.z * 9.0).sin() * (v.p.x * 5.0).cos();
    let [a, b] = c.manta.map(cor::hex);
    for (k, tom) in [a, b, a, b, a].into_iter().enumerate() {
        let w = cama * 0.70 / 5.0;
        m.somar(caixa(larg + 0.05, 0.17, w + 0.015, FOFO).mover(x, 0.285, cama * 0.5 - w * (k as f32 + 0.5) + 0.01).cada(onda).pintar(Mat::Trico, tom));
    }
    m.somar(elipsoide(0.20, 0.085, 0.13, 6).mover(x, 0.36, -cama * 0.5 + 0.17).pintar(Mat::Linho, cor::hex(0xEDE4CC)));
    // Argola de barbante no lugar do puxador.
    m.somar(rosca(0.085, 0.018, 12, 4).girar_z(90.0).mover(meio + s * (comp * 0.5 + 0.035), 0.36, 0.12).pintar(Mat::Corda, cor::LINHO));
    m
}

/// Porta de tábua em arco, com a base em y = 0.
fn porta() -> Malha {
    let mut d = Dado::novo(77);
    let (r, alt) = (0.29, 0.94);
    let topo = |x: f32| alt - r + (r * r - x * x).max(0.0).sqrt();
    let mut m = Malha::nova();
    for w in [-r, -0.10, 0.09, r].windows(2) {
        let (a, b) = (w[0] + 0.006, w[1] - 0.006);
        let q = [vec2(a, 0.0), vec2(b, 0.0), vec2(b, topo(b)), vec2((a + b) * 0.5, topo((a + b) * 0.5)), vec2(a, topo(a))];
        m.somar(chapa(&q, &[], 0.07, 0.0118).trocar_uv().escala_uv(2.2, 2.2).deslocar_uv(d.f() * 9.0, d.f() * 9.0).pintar(Mat::MadeiraPintada, cor::variar(cor::hex(0x3E6E78), &mut d, 0.12)));
    }
    let mut m = so_a_tinta(escurecer_frestas(m), 3);
    let arco: Vec<Vec3> = [vec3(-r - 0.03, -0.02, 0.0), vec3(-r - 0.03, alt - r, 0.0)].into_iter().chain((1..8).map(|k| PI - PI * k as f32 / 8.0).map(|a| vec3(a.cos() * (r + 0.03), alt - r + a.sin() * (r + 0.03), 0.0))).chain([vec3(r + 0.03, alt - r, 0.0), vec3(r + 0.03, -0.02, 0.0)]).collect();
    m.somar(tubo(&arco, |_| 0.042, 6, Ponta::Plana).pintar(Mat::Madeira, cor::hex(0xC9A672)));
    m.somar(botao(0.055, 2, cor::hex(0xE3D6B8)).girar_x(90.0).mover(0.16, 0.42, 0.045));
    m
}

/// Toldo de papel listrado, preso na parede em y = 0 e caído para a frente.
fn toldo() -> Malha {
    const N: usize = 6;
    let (l, sai) = (0.98, 0.40);
    juntar((0..N).map(|k| {
        let x = |u: f32| (k as f32 + u) / N as f32 * l - l * 0.5;
        let faixa = superficie(3, 5, |u, v| {
            // Na beirada cada listra acaba num babado redondo.
            let (z, y) = if v < 0.75 { (v / 0.75 * sai, -0.20 * v / 0.75) } else { (sai + 0.012, -0.20 - (v - 0.75) / 0.25 * 0.13 * (0.35 + 0.65 * (u * PI).sin())) };
            vec3(x(u), y + 0.12, z)
        });
        faixa.dois_lados().pintar(Mat::Papel, if k % 2 == 0 { cor::hex(0xB8432F) } else { cor::hex(0xEDE4CC) })
    }))
}

// ---------- os desenhos do rótulo ----------

fn papel(p: &[(f32, f32)], alto: f32, c: u32) -> Malha {
    let l: Vec<Vec2> = p.iter().map(|&(x, y)| vec2(x, y)).collect();
    chapa(&arredondar(&l, 0.035, 2, true), &[], 0.018, 0.005).mover(0.0, 0.0, alto).pintar(Mat::Papel, cor::hex(c))
}
fn chama() -> Malha {
    let fora = [(-0.02, -0.34), (0.20, -0.29), (0.31, -0.10), (0.25, 0.08), (0.14, 0.02), (0.13, 0.22), (0.0, 0.36), (-0.07, 0.16), (-0.18, 0.05), (-0.25, 0.14), (-0.31, -0.08), (-0.23, -0.28)];
    papel(&fora, 0.0, 0xB8432F).com(papel(&fora.map(|(x, y)| (x * 0.74, y * 0.70 - 0.06)), 0.008, 0xDB9A35))
}
fn peixe() -> Malha {
    let corpo: Vec<(f32, f32)> = (0..18).map(|k| TAU * k as f32 / 18.0).map(|a| (a.cos() * 0.33 - 0.05, a.sin() * 0.25)).collect();
    let rabo = [(0.22, 0.0), (0.44, 0.22), (0.38, 0.0), (0.44, -0.22)];
    let onda = |y: f32| papel(&[(-0.46, y), (-0.20, y + 0.04), (0.05, y), (0.30, y + 0.04), (0.46, y), (0.46, y - 0.045), (0.30, y - 0.005), (0.05, y - 0.045), (-0.20, y - 0.005), (-0.46, y - 0.045)], 0.0, 0x3B7F7B);
    juntar([papel(&corpo, 0.004, 0x3E6E88), papel(&rabo, 0.002, 0x3E6E88), onda(-0.31)])
}
fn lua() -> Malha {
    let c: Vec<(f32, f32)> = crescente(0.35, vec2(0.17, 0.07), 0.27).into_iter().map(|p| (p.x, p.y)).collect();
    let estrela = |x: f32, y: f32, r: f32| {
        let l: Vec<Vec2> = (0..10).map(|k| Vec2::from_angle(TAU * k as f32 / 10.0 + 0.3) * r * if k % 2 == 0 { 1.0 } else { 0.45 } + vec2(x, y)).collect();
        chapa(&l, &[], 0.018, 0.004).pintar(Mat::Papel, cor::hex(0xDB9A35))
    };
    let l: Vec<Vec2> = c.iter().map(|&(x, y)| vec2(x, y)).collect();
    juntar([chapa(&l, &[], 0.018, 0.005).pintar(Mat::Papel, cor::hex(0x3E506E)), estrela(0.37, 0.25, 0.09), estrela(0.40, -0.20, 0.06)])
}

// ---------- telhado ----------

/// Carteira de fósforos aberta em cima do último andar. A base fica em y = 0: o jogo põe na altura do prédio.
pub fn predio_teto() -> Modelo {
    let (comp, topo, beira) = (2.86, 1.02, 1.12);
    let mut m = Malha::nova();
    let capa = cor::hex(0x8E3C2B);
    // Duas abas de papel grosso com um vinco redondo na cumeeira.
    let em = |u: f32, v: f32, e: f32| {
        let z = (v * 2.0 - 1.0) * beira;
        let y = topo * (1.0 - (z / beira).abs().powf(1.12)) - 0.09 * (-(z / 0.10).powi(2)).exp() + 0.02 * (u * 9.0).sin() * (z / beira).powi(2);
        let n = vec3(0.0, beira, z.signum() * topo * (z.abs() / 0.10).min(1.0)).normalize();
        vec3((u - 0.5) * comp, y, z) + n * e
    };
    m.somar(superficie(10, 22, |u, v| em(u, 1.0 - v, 0.05)).normais(50.0).pintar(Mat::Papel, capa).osso(1));
    m.somar(superficie(6, 14, |u, v| em(u, 1.0 - v, 0.0)).virar().normais(50.0).pintar(Mat::Papel, CARTAO * 0.8));
    for v in [0.0, 1.0] {
        let b = superficie(10, 1, |u, w| em(u, v, 0.05 * w));
        m.somar(b.dois_lados().pintar(Mat::Papel, CARTAO));
    }
    for u in [0.0, 1.0] {
        let b = superficie(22, 1, |v, w| em(u, v, 0.05 * w));
        m.somar(b.dois_lados().pintar(Mat::Papel, CARTAO));
    }
    // Na aba da frente: a tira de riscar, um filete e o cogumelo da marca, deitados no papel.
    let deitar = |p: Malha, x: f32, v: f32| {
        let q = em(0.5 + x / comp, v, 0.062);
        let t = em(0.5, v - 0.03, 0.052) - em(0.5, v + 0.03, 0.052);
        p.girar(olhar(Vec3::X.cross(t.normalize()), t)).mover_v(q)
    };
    // Impresso: faixa que acompanha a curva do papel, de `v0` a `v1` medidos da beirada para a cumeeira.
    let faixa = |frente: bool, v0: f32, v1: f32, larg: f32, mat: Mat, c: Vec3| {
        let de = |v: f32| if frente { 1.0 - v } else { v };
        let f = superficie(10, 2, |u, w| em(0.5 + (u - 0.5) * larg, de(mistura(v0, v1, w)), 0.058));
        if frente { f } else { f.virar() }.pintar(mat, c)
    };
    for frente in [true, false] {
        m.somar(faixa(frente, 0.012, 0.085, 0.975, Mat::Terra, LIXA));
        for (v0, larg) in [(0.115, 0.95), (0.40, 0.95)] {
            m.somar(faixa(frente, v0, v0 + 0.014, larg, Mat::Papel, cor::hex(0xE9DFC4)));
        }
    }
    let marca = {
        let aba: Vec<Vec2> = (0..=10).map(|k| PI * k as f32 / 10.0).map(|a| vec2(a.cos() * 0.25, a.sin() * 0.21)).collect();
        let pe = [vec2(-0.075, 0.02), vec2(-0.10, -0.20), vec2(0.10, -0.20), vec2(0.075, 0.02)];
        let pinta = |x: f32, y: f32, r: f32| chapa(&contorno(10, |_| r).iter().map(|p| *p + vec2(x, y)).collect::<Vec<_>>(), &[], 0.012, 0.004).mover(0.0, 0.0, 0.010).pintar(Mat::Papel, cor::hex(0xA2442F));
        let claro = |l: &[Vec2]| chapa(&arredondar(l, 0.03, 2, true), &[], 0.014, 0.004).pintar(Mat::Papel, cor::hex(0xE9DFC4));
        juntar([claro(&aba), claro(&pe), pinta(-0.10, 0.08, 0.040), pinta(0.03, 0.13, 0.034), pinta(0.12, 0.06, 0.030)])
    };
    m.somar(deitar(marca, 0.0, 0.745));
    // As duas pontas do sótão: cartão com uma janelinha e a fileira de palitos que sobrou na carteira.
    for s in [1.0, -1.0] {
        let empena = [vec2(-beira * 0.90, 0.0), vec2(beira * 0.90, 0.0), vec2(beira * 0.40, topo * 0.56), vec2(0.0, topo * 0.93), vec2(-beira * 0.40, topo * 0.56)];
        let parede = chapa(&empena, &[], 0.04, 0.0115).pintar(Mat::Papel, cor::hex(0xD8C7A2)).com(janelinha(0.15, Mat::Madeira, cor::hex(0xB98C58), 41).mover(0.0, topo * 0.44, 0.035));
        m.somar(parede.girar_y(90.0 * s).mover(s * comp * 0.42, 0.0, 0.0));
        for k in 0..5 {
            let z = -0.56 + 0.28 * k as f32;
            let alto = topo * (1.0 - (z.abs() / beira)) * 0.55;
            if z.abs() > 0.2 {
                m.somar(fosforo(vec3(s * comp * 0.455, -0.02, z), vec3(s * comp * 0.455, alto, z), k == 1));
            }
        }
    }
    // Chaminé: a tampa de uma caneta, com o clipe para fora.
    let tinta = cor::hex(0x35506E);
    let p = [(0.150, -0.45), (0.150, 0.52), (0.135, 0.60), (0.105, 0.62), (0.095, 0.56), (0.0, 0.50)].map(|(x, y)| vec2(x, y));
    let tampa = torno(&p, 16, 40.0).pintar(Mat::Louca, tinta).cada(|v| if v.p.y < 0.565 && v.p.x.hypot(v.p.z) < 0.10 { v.cor = cor::hex(0x26221F) });
    let clipe = caixa(0.055, 0.50, 0.035, 0.0115).mover(0.0, 0.30, 0.185).com(caixa(0.055, 0.05, 0.09, 0.0115).mover(0.0, 0.53, 0.15)).pintar(Mat::Metal, cor::LATAO);
    let onde = vec3(-0.78, topo * 0.80, -0.36);
    m.somar(tampa.com(clipe.girar_y(28.0)).com(enrolado(0.155, 2, 0.022, 12, cor::LINHO).mover(0.0, 0.10, 0.0)).girar_z(4.0).mover_v(onde));
    m.somar(vasinho(0xE4E0D4, 0xD98AA0).mover(0.92, topo, 0.0));
    let m = Modelo::novo("predio_teto", m)
        .ponto("fumaca", onde + Vec3::Y * 0.66, 0.0)
        .ponto("adorno_catavento", vec3(-0.02, topo - 0.04, 0.0), 12.0)
        .acabar(0.8, 0.7);
    clarear_vidros(m).repartir(&["telhado"])
}

// ---------- enfeites que seguem o prédio ----------

/// Volta da beirada do primeiro andar, da quina de trás da esquerda à de trás da direita.
fn beirada() -> Vec<Vec3> {
    let (x, z, y) = (L * 0.5 + 0.03, F * 0.5 + 0.05, H - 0.05);
    vec![vec3(-x, y, -0.45), vec3(-x, y, 0.35), vec3(-0.78, y, z), vec3(-0.18, y, z), vec3(0.42, y, z), vec3(1.02, y, z), vec3(x + 0.02, y, z - 0.08)]
}
pub fn lanternas() -> Modelo {
    let b = beirada();
    luzes_do_varal(Modelo::novo("adorno_lanternas_predio", varal_de(&b, 0.07, 1, |k| lanterninha(40 + k as u64))), &b).acabar(0.3, 0.3)
}
pub fn bandeirinhas() -> Modelo {
    let mut m = Malha::nova();
    for (de, pe) in [(vec3(-L * 0.5, H - 0.04, F * 0.5 + 0.04), vec3(-2.05, 0.0, 1.92)), (vec3(L * 0.5, H - 0.04, F * 0.5 + 0.04), vec3(2.25, 0.0, 1.78))] {
        let topo = pe + Vec3::Y * 1.30;
        m.somar(fosforo(pe - Vec3::Y * 0.10, topo + Vec3::Y * 0.06, false));
        m.somar(varal_de(&[de, topo], 0.12, 5, bandeirola));
    }
    Modelo::novo("adorno_bandeirinhas_predio", m).acabar(0.3, 0.3)
}
pub fn trepadeira() -> Modelo {
    let z = F * 0.5 + 0.02;
    let sobe = |pts: &[(f32, f32)]| -> Trilho {
        let l: Vec<Vec3> = pts.iter().map(|&(x, y)| vec3(x, y, z)).collect();
        curva(&l, 16).into_iter().map(|p| (p, Vec3::Z)).collect()
    };
    // Na ponta da caixa ela sobe pela quina: o meio é o vão da sacada.
    let lado: Trilho = curva(&[vec3(-L * 0.5 - 0.02, 0.02, 0.80), vec3(-L * 0.5 - 0.02, 0.5, 0.83), vec3(-L * 0.5 - 0.02, 0.9, 0.79), vec3(-L * 0.5 - 0.02, 1.22, 0.82)], 12).into_iter().map(|p| (p, -Vec3::X)).collect();
    let m = juntar([
        cipo(&sobe(&[(1.16, 0.02), (1.10, 0.36), (1.17, 0.72), (0.98, 1.00), (0.62, 1.16), (0.26, 1.18)]), cor::hex(0xD98AA0), 31),
        cipo(&sobe(&[(-0.62, 0.02), (-0.80, 0.30), (-0.76, 0.66), (-0.80, 1.02), (-0.50, 1.17), (-0.22, 1.15)]), cor::hex(0xE9E1F0), 32),
        cipo(&lado, cor::hex(0xD98AA0), 33),
    ]);
    Modelo::novo("adorno_trepadeira_predio", m).acabar(0.4, 0.3)
}
