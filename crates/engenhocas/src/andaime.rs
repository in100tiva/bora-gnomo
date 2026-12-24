//! Andaimes de graveto e palito em volta do que está sendo erguido. O meio fica livre, e o vão que
//! dá para a câmera do jogo não leva trave, para a obra aparecer.
use crate::oficina::*;
use forja::prelude::*;

/// Para onde a câmera do jogo olha de fora, em graus de +X para +Z: aqui fica o vão aberto.
const CAMERA: f32 = 125.0;
/// O estrado fica à esquerda de quem olha e o balde à direita: nenhum dos dois tapa a obra.
const ESTRADO: f32 = CAMERA + 90.0;
const BALDE: f32 = CAMERA - 90.0;

const VIVA: Vec3 = cor::hex(0xC4392B);

/// Direção horizontal para fora no ângulo `g`, em graus.
fn fora(g: f32) -> Vec3 {
    let (s, c) = g.to_radians().sin_cos();
    vec3(c, 0.0, s)
}

/// Graveto sem casca, claro, que se separa dos postes na vista de cima.
fn vara(a: Vec3, b: Vec3, r: f32, s: u64) -> Malha {
    graveto(a, b, r, s).cada(|v| if v.mat == Mat::Casca { (v.mat, v.cor) = (Mat::Madeira, cor::hex(0xC99C66)) })
}

/// Balde de dedal com alça de arame, cheio de barro de assentar. A origem é onde a corda pega.
fn balde() -> Malha {
    let perfil = [(0.0, -0.52), (0.135, -0.52), (0.185, -0.22), (0.205, -0.20), (0.190, -0.175), (0.165, -0.20), (0.150, -0.25), (0.0, -0.23)].map(|(x, y)| vec2(x, y));
    let copo = torno(&perfil, 14, 50.0).pintar(Mat::Louca, cor::hex(0x3F7FA8)).cada(|v| if v.p.y > -0.255 && v.n.y > 0.8 && v.p.x.hypot(v.p.z) < 0.16 { (v.mat, v.cor) = (Mat::Barro, cor::hex(0xB08A66)) });
    let friso = torno(&[vec2(0.158, -0.42), vec2(0.172, -0.41), vec2(0.176, -0.38), vec2(0.168, -0.37)], 14, 50.0).pintar(Mat::Louca, cor::hex(0xF1E4C8));
    let alca = fio(&[vec3(-0.19, -0.21, 0.0), vec3(-0.17, -0.06, 0.0), vec3(0.0, 0.01, 0.0), vec3(0.17, -0.06, 0.0), vec3(0.19, -0.21, 0.0)], 0.014, 9, 5, Mat::Metal, cor::hex(0xE4E8E8));
    juntar([copo, friso, alca])
}

fn andaime(nome: &'static str, raio: f32, alto: f32, postes: usize, semente: u64) -> Modelo {
    let mut d = Dado::novo(semente);
    let (anel, grosso) = (raio + 0.22, 0.052 + 0.008 * alto);
    let passo = 360.0 / postes as f32;
    // O vão zero tem o meio virado para a câmera.
    let ang = |k: usize| CAMERA + passo * (k as f32 - 0.5);
    let perto = |alvo: f32| (0..postes).min_by_key(|&k| (((ang(k) - alvo + 540.0).rem_euclid(360.0) - 180.0).abs() * 10.0) as i32).unwrap();
    let em = |k: usize, r: f32, y: f32| fora(ang(k)) * r + Vec3::Y * y;
    let (y1, y2) = (alto * 0.50, alto * 0.90);
    let mut m = Malha::nova();
    // Barbante que abraça o poste e a trave juntos.
    let no = |p: Vec3, g: f32, r: f32, c: Vec3| enrolado(r, 2, 0.022, 8, c).escalar(1.45, 1.0, 1.0).girar_y(-g).mover_v(p);
    for k in 0..postes {
        let topo = alto * d.entre(0.97, 1.07);
        m.somar(graveto(em(k, anel + 0.05, -0.10), em(k, anel - 0.03 * alto, topo), grosso, semente + k as u64));
        m.somar(seixo(vec3(0.24, 0.17, 0.20) * d.entre(0.8, 1.2), semente + k as u64).mover_v(em(k, anel + 0.17, 0.03)));
        for (y, c) in [(y1, cor::LINHA), (y2, if k % 2 == 0 { VIVA } else { cor::LINHA })] {
            m.somar(no(em(k, anel + 0.045 - 0.02 * y, y), ang(k), grosso + 0.022, c));
        }
    }
    let trave = |k: usize, y: f32, d: &mut Dado| {
        let r = anel + 0.09 - 0.02 * y;
        let (a, b) = (em(k, r, y + d.mm(0.05)), em(k + 1, r, y + d.mm(0.05)));
        let sobra = (b - a).normalize() * d.entre(0.10, 0.20);
        vara(a - sobra, b + sobra, grosso * 0.72, 40 + k as u64)
    };
    for k in 0..postes {
        m.somar(trave(k, y2, &mut d));
        if k > 0 {
            m.somar(trave(k, y1, &mut d));
        }
    }
    // Xis de travamento: um de cada lado do vão aberto e, nos grandes, mais um nas costas.
    let xis_em: &[usize] = if postes > 6 { &[1, postes - 1, postes / 2] } else { &[1, postes - 1] };
    for &k in xis_em {
        let r = anel - grosso - 0.03;
        let (a, b, c, e) = (em(k, r, 0.10), em(k + 1, r, y1 - 0.08), em(k + 1, r, 0.10), em(k, r, y1 - 0.08));
        m.somar(vara(a, b, grosso * 0.62, 60).com(vara(c, e, grosso * 0.62, 61)));
        m.somar(enrolado(grosso * 1.05, 2, 0.020, 8, VIVA).apontar_y(fora(ang(k) + passo * 0.5)).mover_v((a + b) * 0.5));
    }

    // Estrado do lado de fora: postes curtos, duas travessas por poste e o tabuado de palito.
    let meio = perto(ESTRADO);
    let (longe, y) = (anel + 0.66, y1 + 0.05);
    let ks = [meio, meio + 1];
    for &k in &ks {
        m.somar(graveto(em(k, longe + 0.05, -0.10), em(k, longe - 0.02, y + 0.72), grosso * 0.9, 80 + k as u64));
        m.somar(vara(em(k, anel - 0.12, y), em(k, longe + 0.16, y), grosso * 0.72, 90 + k as u64));
        m.somar(no(em(k, longe, y), ang(k), grosso + 0.012, cor::LINHA));
        m.somar(no(em(k, longe, y + 0.58), ang(k), grosso + 0.012, VIVA));
    }
    let (a, b) = (em(ks[0], longe + 0.05, y + 0.58), em(ks[1], longe + 0.05, y + 0.60));
    let ao_longo = (b - a).normalize();
    m.somar(vara(a - ao_longo * 0.16, b + ao_longo * 0.14, grosso * 0.62, 95));
    let tabuas = ((longe - anel - 0.04) / 0.20).round() as usize;
    for i in 0..tabuas {
        let r = anel + 0.12 + (longe - anel - 0.24) * i as f32 / (tabuas - 1) as f32;
        let (p, q) = (em(ks[0], r, y + 0.075), em(ks[1], r, y + 0.075));
        let giro = (-(q - p).z).atan2((q - p).x).to_degrees();
        m.somar(palito(p.distance(q) + d.entre(0.26, 0.44), 0.20, 0.055, cor::hex(0xE0BE8A), semente * 10 + i as u64).girar_y(giro + d.mm(2.5)).mover_v((p + q) * 0.5 + ao_longo * d.mm(0.06)));
    }

    // Subida pela cabeceira do estrado que dá para a câmera: escada, ou um toco de rolha no menor.
    let boca = em(ks[0], anel + 0.40, 0.0);
    if y < 1.0 {
        m.somar(rolha(0.24, 0.44, 4).mover_v(boca - ao_longo * 0.52 - Vec3::Y * 0.04));
    } else {
        m.somar(escadinha(boca - ao_longo * (0.24 + y * 0.42) - Vec3::Y * 0.03, boca - ao_longo * 0.13 + Vec3::Y * (y + 0.42), fora(ang(ks[0])) * 0.20, 0.30, semente));
    }

    // Pau de carga com o balde, amarrado no poste da direita.
    let k = perto(BALDE);
    let (raiz, bico) = (em(k, anel - 0.34, y2 + 0.02), em(k, anel + 0.72, y2 + 0.24));
    let gancho = bico.lerp(raiz, 0.08);
    let pende = vec3(gancho.x, y2 * 0.52 + 0.30, gancho.z);
    m.somar(graveto(raiz, bico, grosso * 0.85, 99));
    m.somar(enrolado(grosso * 0.85 + 0.012, 3, 0.022, 8, cor::LINHA).apontar_y((bico - raiz).normalize()).mover_v(gancho));
    m.somar(tubo(&[gancho, pende], |_| 0.022, 5, Ponta::Aberta).pintar(Mat::Corda, cor::LINHO));
    m.somar(balde().girar_y(ang(k) + 40.0).mover_v(pende));
    // A outra ponta da corda desce enrolada no poste e sobra no chão.
    let pe = em(k, anel + 0.10, 0.0);
    let lado = fora(ang(k) + 90.0);
    m.somar(fio(&[gancho + Vec3::Y * 0.04, em(k, anel + 0.12, y2 * 0.62), pe + Vec3::Y * 0.55, pe + lado * 0.16 + Vec3::Y * 0.04, pe + lado * 0.42 + fora(ang(k)) * 0.16 + Vec3::Y * 0.02, pe + lado * 0.30 + fora(ang(k)) * 0.36 + Vec3::Y * 0.02], 0.022, 18, 5, Mat::Corda, cor::LINHO));

    let posto = |g: f32| (fora(g) * (anel + 0.85), 270.0 - g);
    let (p1, g1) = posto(CAMERA - 38.0);
    let (p2, g2) = posto(CAMERA + 38.0);
    let estrado = fora(ang(meio) + passo * 0.5) * (anel + 0.40);
    Modelo::novo(nome, m).ponto("posto1", p1, g1).ponto("posto2", p2, g2).ocupa(0.0, 0.0, anel + 0.12).ocupa(estrado.x, estrado.z, 0.55).acabar(4.0, 0.45)
}

/// Prancha em que o construtor martela: palito de sorvete em cima de duas rolhas, pregado com alfinete de
/// cabeça. O alfinete da vez, ainda em pé, fica 0,06 u à frente do meio, com o topo a 0,30 u.
pub fn bancada() -> Modelo {
    let alfinete = |x: f32, z: f32, y: f32, c: u32| tubo(&[vec3(x, 0.20, z), vec3(x, y - 0.02, z)], |_| 0.011, 5, Ponta::Aberta).pintar(Mat::Metal, cor::hex(0xE4E8E8)).com(esfera(0.034, 7).mover(x, y - 0.02, z).pintar(Mat::Louca, cor::hex(c)));
    let calco = |x: f32, s: u64| rolha(0.125, 0.19, s).girar_y(s as f32 * 40.0).mover(x, 0.0, 0.0);
    let tabua = palito(1.02, 0.30, 0.055, cor::hex(0xE0BE8A), 7).girar_y(2.5).mover(0.0, 0.2125, 0.0);
    // A que já ficou pronta espera encostada no calço.
    let feita = palito(0.80, 0.22, 0.045, cor::hex(0xD2A468), 9).girar_x(-68.0).girar_y(-8.0).mover(0.05, 0.10, 0.26);
    let m = juntar([calco(-0.34, 2), calco(0.33, 5), tabua, feita, alfinete(-0.02, 0.06, 0.32, 0xC4392B), alfinete(-0.36, 0.03, 0.262, 0x3F7FA8), alfinete(0.35, -0.02, 0.262, 0xE0A233)]);
    Modelo::novo("bancada", m).acabar(4.0, 0.3)
}

pub fn andaime_p() -> Modelo {
    andaime("andaime_p", 1.0, 1.6, 5, 3)
}
pub fn andaime_m() -> Modelo {
    andaime("andaime_m", 1.8, 2.6, 6, 5)
}
pub fn andaime_g() -> Modelo {
    andaime("andaime_g", 2.8, 3.6, 8, 8)
}
