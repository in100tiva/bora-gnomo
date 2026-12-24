//! Rede da soneca, feita de uma perna de calça.
//! Medidas: 3,9 u de estaca a estaca, 1,9 u até a ponta das forquilhas, pano a 0,58 u do chão.
//! Materiais: brim, casca de galho, barbante e madeira descascada.
//! Contam história: o bolso de trás caiu para a frente e virou varanda, com "zz" bordado; a máscara
//! de dormir espera na forquilha; uma folha seca pousou no pano e ninguém se levantou para tirar.
use crate::comum::*;
use forja::prelude::*;

/// Do meio da rede até a forquilha e até a ponta do pano, que passa um pouco dela.
const FORQUILHA: f32 = 1.42;
const PONTA: f32 = 1.74;
const LARANJA: Vec3 = cor::hex(0xDB8B3C);
const AVESSO: Vec3 = cor::hex(0xA3B4C4);

pub fn rede() -> Modelo {
    let mut m = juntar([tecido(), bolso(), forquilha(-1.0, 3), forquilha(1.0, 8), travesseiro(), mascara()]);
    // A folha deita na ladeira do pano, atrás de onde fica o gorro.
    let (x, v) = (0.62, -0.54);
    let chao = (pano(x, v + 0.05) - pano(x, v - 0.05)).cross(pano(x + 0.05, v) - pano(x - 0.05, v)).normalize();
    m.somar(folha(0.36, 0.20, 0.35, -18.0, 6).pintar(Mat::Folha, cor::hex(0xB9672F)).mover(-0.18, 0.0, 0.0).girar_y(152.0).girar_x(90.0).girar(olhar(chao, Vec3::X)).mover_v(pano(x, v) + chao * 0.055));
    let mut d = Dado::novo(5);
    for (x, z, r) in [(-1.36, 0.12, 0.17), (-1.16, 0.15, 0.10), (-1.40, -0.13, 0.12), (1.38, 0.10, 0.12), (1.20, -0.14, 0.17)] {
        m.somar(tufo(r, d.f()).mover(x, -0.01, z));
    }
    // Quem dorme deita reto, de braços abertos: o ponto fica acima do pano para a mão e o gorro não furarem.
    Modelo::novo("rede", m)
        .ponto("cama1", pano(-0.25, 0.0) + Vec3::Y * 0.17, 90.0)
        .ocupa(0.0, 0.0, 0.62)
        .ocupa(-0.95, 0.0, 0.45)
        .ocupa(0.95, 0.0, 0.45)
        .ocupa(-1.62, 0.0, 0.32)
        .ocupa(1.62, 0.0, 0.32)
        .acabar(0.4, 0.7)
}

// ---------- pano ----------

/// Folha do meio do pano: `x` ao longo da rede, `v` de -1 (costas) a 1 (frente).
fn pano(x: f32, v: f32) -> Vec3 {
    // Cada curva passa por meio, coxa, fim da barriga, pescoço, forquilha e ponta solta.
    let em = |k: [f32; 6]| chaves(x.abs(), &[(-0.55, k[1]), (0.0, k[0]), (0.55, k[1]), (1.0, k[2]), (1.24, k[3]), (FORQUILHA, k[4]), (PONTA, k[5])]);
    let fundo = em([0.58, 0.62, 0.92, 1.24, 1.43, 1.15]);
    let meia = em([0.69, 0.63, 0.35, 0.14, 0.12, 0.31]);
    let sobe = em([0.37, 0.33, 0.19, 0.08, 0.05, -0.12]);
    let prega = em([0.004, 0.018, 0.050, 0.050, 0.050, 0.026]);
    // Barriga chata e beira em pé: cabe um gnomo de braços abertos.
    let chato = em([4.0, 3.8, 2.6, 2.0, 2.0, 2.0]);
    let z = (v * 1.25).sin() / 1.25f32.sin();
    let dobra = (v * 14.0 + (x * 2.3).sin()).sin() + 0.4 * (v * 23.0 + x * 3.0).sin();
    let mole = 0.045 * ruido3(vec3(x * 2.4, 0.0, v * 1.5), 4);
    vec3(x, fundo + sobe * z.abs().powf(chato) + prega * dobra + mole, meia * z)
}

/// Cor de brim usado: mais claro onde a dobra roça, mais escuro no fundo dela.
fn desbotar(m: Malha, c: Vec3) -> Malha {
    m.pintar(Mat::Jeans, c).cada(|v| {
        let n = fbm3(v.p * vec3(1.6, 3.0, 3.0), 2, 11);
        v.cor = v.cor * (1.0 + 0.22 * n) + Vec3::splat(0.05) * degrau(0.1, 0.6, n);
    })
}

/// Trilho sobre a face de cima do pano, na altura `v`.
fn trilho(v: f32, de: f32, ate: f32) -> Trilho {
    (0..=30).map(|k| mistura(de, ate, k as f32 / 30.0)).map(|x| (pano(x, v) + Vec3::Y * 0.03, (pano(x, v + 0.03) - pano(x, v - 0.03)).cross(Vec3::X).normalize())).collect()
}

fn tecido() -> Malha {
    let mut d = Dado::novo(2);
    let folha = desbotar(grosso(54, 20, 0.030, |u, v| pano(mistura(-PONTA, PONTA, u), v * 2.0 - 1.0)), cor::JEANS);
    let mut m = juntar([folha, pesponto(&trilho(-0.88, -1.12, 1.12), 0.17, 0.021, LARANJA, 1), pesponto(&trilho(0.88, -1.12, 1.12), 0.17, 0.021, LARANJA, 2)]);
    // Barra dobrada de um lado, fio desfiado do outro.
    m.somar(desbotar(grosso(4, 20, 0.062, |u, v| pano(mistura(-PONTA - 0.02, -PONTA + 0.15, u), v * 2.0 - 1.0)), AVESSO));
    for k in 0..11 {
        let p = pano(PONTA - 0.03, (k as f32 + d.f()) / 5.5 - 1.0);
        let cai = vec3(d.entre(0.05, 0.12), -d.entre(0.08, 0.18), d.mm(0.05));
        m.somar(tubo(&[p, p + cai * vec3(0.8, 0.4, 0.5), p + cai], |t| 0.015 * (1.0 - t * 0.5), 4, Ponta::Aberta).pintar(Mat::Corda, AVESSO * 1.2));
    }
    m
}

// ---------- bolso ----------

/// Aba que passa por cima da beira da frente e cai: `a` de -X para +X, `b` desce.
fn aba(a: f32, b: f32) -> Vec3 {
    let x = mistura(-0.80, 0.10, a);
    let (dentro, beira) = (pano(x, 0.82), pano(x, 1.0));
    let em = |k: [f32; 6]| chaves(b, &[(0.0, k[0]), (0.13, k[1]), (0.22, k[2]), (0.45, k[3]), (0.72, k[4]), (1.0, k[5])]);
    let y = beira.y + em([dentro.y - beira.y + 0.055, 0.065, 0.01, -0.22, -0.47, -0.72]);
    let z = beira.z + em([dentro.z - beira.z, 0.0, 0.07, 0.085, 0.07, 0.03]);
    let solto = degrau(0.25, 1.0, b);
    vec3(x + 0.03 * solto, y + 0.05 * solto * (a * 2.0 - 1.0).powi(4), z + solto * (0.035 * (a * 11.0 + 0.4).sin() + 0.02 * (a * 21.0).sin()))
}

/// Ponto `h` para fora da aba, com a normal.
fn sobre_a_aba(a: f32, b: f32, h: f32) -> (Vec3, Vec3) {
    let e = 0.02;
    let n = (aba(a, b + e) - aba(a, b - e)).cross(aba(a + e, b) - aba(a - e, b)).normalize_or(Vec3::Z);
    (aba(a, b) + n * h, n)
}

/// Bolso de trás: `s` de -1 a 1 na largura, `t` da boca (0) ao bico (1).
fn no_bolso(s: f32, t: f32, h: f32) -> (Vec3, Vec3) {
    let folga = 0.05 * (1.0 - t).powi(4) * (1.0 - s * s);
    sobre_a_aba(0.50 + s * mistura(0.36, 0.33, t), mistura(0.29, 0.77, t) + 0.09 * t * (1.0 - s.abs()), h + folga)
}

fn bolso() -> Malha {
    let pano = desbotar(grosso(16, 11, 0.026, aba), cor::JEANS * 1.05);
    let chapado = desbotar(grosso(12, 7, 0.020, |u, v| no_bolso(1.0 - u * 2.0, v, 0.042).0), cor::hex(0x6E8FB4));
    // Linha dupla que desce por um lado, passa pelo bico e sobe pelo outro.
    let volta = |k: f32| -> Trilho {
        let canto = [(-k, 0.03), (-k, 1.0 - (1.0 - k) * 0.6), (0.0, 1.0 - (1.0 - k) * 0.6), (k, 1.0 - (1.0 - k) * 0.6), (k, 0.03)];
        canto.windows(2).flat_map(|w| (0..6).map(move |i| (mistura(w[0].0, w[1].0, i as f32 / 6.0), mistura(w[0].1, w[1].1, i as f32 / 6.0)))).map(|(s, t)| no_bolso(s, t, 0.062)).collect()
    };
    let reta = |b: f32, h: f32| -> Trilho { (0..=10).map(|i| sobre_a_aba(0.05 + 0.09 * i as f32, b, h)).collect() };
    let boca: Trilho = (0..=6).map(|i| no_bolso(i as f32 * 0.25 - 0.75, 0.10, 0.062)).collect();
    let zz = |cs: f32, ct: f32, k: f32| {
        let p: Vec<Vec3> = [(-1.0, -1.0), (0.0, -1.0), (0.9, -1.0), (0.0, 0.0), (-0.9, 1.0), (0.0, 1.0), (1.0, 1.0)].iter().map(|&(x, y)| no_bolso(cs + x * k * 0.24, ct + y * k * 0.13, 0.066).0).collect();
        tubo(&p, |_| 0.021, 5, Ponta::Redonda).pintar(Mat::Corda, cor::LINHA)
    };
    let rebite = |s: f32| {
        let (p, n) = no_bolso(s * 0.88, 0.05, 0.062);
        prego(0.032).apontar_y(n).mover_v(p).pintar(Mat::Metal, cor::hex(0xB8683C))
    };
    juntar([
        pano,
        chapado,
        pesponto(&volta(0.93), 0.125, 0.015, LARANJA, 3),
        pesponto(&volta(0.74), 0.125, 0.015, LARANJA, 4),
        pesponto(&boca, 0.125, 0.015, LARANJA, 5),
        pesponto(&reta(0.09, 0.028), 0.17, 0.021, LARANJA, 6),
        pesponto(&reta(0.94, 0.028), 0.17, 0.021, LARANJA, 7),
        zz(-0.22, 0.52, 1.0),
        zz(0.36, 0.34, 0.62),
        rebite(-1.0),
        rebite(1.0),
    ])
    .vento(|p| 0.30 * degrau(0.85, 0.25, p.y))
}

// ---------- forquilhas ----------

/// Vara com casca e ponta serrada.
fn vara(pts: &[Vec3], r0: f32, r1: f32, semente: u32) -> Malha {
    let p = curva(pts, 8);
    let rumo = (p[7] - p[6]).normalize();
    let raio = |t: f32| mistura(r0, r1, t) * (1.0 + 0.20 * ruido3(vec3(t * 5.0, 0.5, 0.5), semente));
    let casca = tubo(&p, raio, 8, Ponta::Aberta).pintar(Mat::Casca, cor::hex(0x7B614B));
    casca.com(rodela(raio(1.0) * 1.03, 10).girar(olhar(rumo, Vec3::X)).mover_v(p[7]).pintar(Mat::Corte, cor::hex(0xD3AE7B)))
}

/// Forquilha fincada no chão, com o pano amarrado e espetado nela e uma estaca que a segura por fora.
fn forquilha(lado: f32, semente: u64) -> Malha {
    let s = semente as u32;
    let em = |x: f32, y: f32, z: f32| vec3(x * lado, y, z);
    let no = em(FORQUILHA, 1.27, 0.0);
    let corda = |p: &[Vec3]| tubo(p, |_| 0.025, 5, Ponta::Redonda).pintar(Mat::Corda, cor::LINHO);
    let pescoco = pano(1.24 * lado, 0.0) + Vec3::Y * 0.02;
    let rumo = pano(1.30 * lado, 0.0) - pano(1.18 * lado, 0.0);
    let volta = em(1.405, 1.07, 0.0);
    let pe = em(1.87, 0.24, 0.02);
    juntar([
        vara(&[em(1.22, -0.35, 0.04), em(1.36, 0.45, -0.03), no], 0.135, 0.115, s),
        vara(&[no - Vec3::Y * 0.12, no + em(0.03, 0.22, 0.22), em(1.48, 1.80, 0.31)], 0.092, 0.066, s + 1),
        vara(&[no - Vec3::Y * 0.12, no + em(0.01, 0.24, -0.23), em(1.45, 1.90, -0.30)], 0.092, 0.060, s + 2),
        amarrado(0.125, 3, 0.027, semente).girar_z(-7.0 * lado).mover_v(volta),
        amarrado(0.122, 3, 0.027, semente + 4).apontar_y(rumo.normalize()).mover_v(pescoco),
        corda(&curva(&[pescoco + em(0.0, 0.0, 0.16), em(1.36, 1.19, 0.19), volta + em(0.02, 0.0, 0.14)], 6)),
        corda(&pendurada(volta + em(0.12, 0.0, 0.0), pe + em(-0.05, 0.02, 0.0), 0.04, 7)),
        // Pino que atravessa o pano atrás da forquilha e não deixa ele escorregar.
        tubo(&[em(1.57, 1.41, -0.29), em(1.55, 1.43, 0.0), em(1.57, 1.44, 0.28)], |t| 0.044 - 0.012 * t, 7, Ponta::Redonda).pintar(Mat::Madeira, cor::hex(0xCDA06A)),
        // Estaca deitada para fora, com a corda dando duas voltas.
        vara(&[em(1.76, -0.30, 0.02), em(1.85, 0.12, 0.02), em(1.93, 0.42, 0.02)], 0.055, 0.062, s + 3).mat(Mat::Madeira).cor(cor::hex(0xB98A58)),
        amarrado(0.060, 2, 0.022, semente + 9).girar_z(-14.0 * lado).mover_v(pe),
    ])
}

// ---------- conforto ----------

/// Travesseiro de algodão com vivo vermelho, afundado de tanto uso e perdendo pena.
fn travesseiro() -> Malha {
    let quadrado = |a: f32| (a.cos().powi(4) + a.sin().powi(4)).powf(-0.25);
    let corpo = superficie(24, 9, |u, v| {
        let (a, f) = (u * TAU, v * PI);
        let (q, r) = (quadrado(a), f.sin().max(0.0).powf(0.6));
        let y = f.cos() * (1.0 - 1.9 * (q - 1.0) * r);
        let z = a.sin() * r * q;
        // Fofo dos dois lados e com a cova da cabeça no meio.
        let fofo = if v < 0.5 { 0.15 - 0.12 * (-z * z * 7.0).exp() } else { 0.085 };
        vec3(a.cos() * r * q * 0.24, y * fofo, z * 0.34)
    })
    .deformar(|p| p + ruido_vec(p * 5.0, 3) * 0.018)
    .normais(80.0)
    .escala_uv(2.6, 2.6)
    .pintar(Mat::Linho, cor::hex(0xE9DFC8));
    let vivo: Vec<Vec3> = (0..=24).map(|k| TAU * k as f32 / 24.0).map(|a| vec3(a.cos() * 0.243, 0.0, a.sin() * 0.343) * quadrado(a)).map(|p| p + ruido_vec(p * 5.0, 3) * 0.018).collect();
    let vivo = tubo(&vivo, |_| 0.020, 5, Ponta::Aberta).pintar(Mat::Corda, cor::FELTRO_VERMELHO);
    let pena = folha(0.26, 0.085, 0.3, 40.0, 5).pintar(Mat::Folha, cor::hex(0xF3EEE2)).girar_z(24.0).girar_y(-118.0).mover(-0.20, 0.03, 0.27);
    // Embaixo da nuca de quem deita em `cama1`, baixo para não tapar o rosto.
    let (a, b) = (pano(0.0, 0.0), pano(0.24, 0.0));
    let ladeira = (b - a).normalize();
    juntar([corpo, vivo, pena]).girar_z(ladeira.y.asin().to_degrees()).girar_y(-4.0).mover_v((a + b) * 0.5 + vec3(-ladeira.y, ladeira.x, 0.0) * 0.10)
}

/// Máscara de dormir pendurada pelo elástico no dedo da frente da forquilha direita.
fn mascara() -> Malha {
    let p: Vec<Vec2> = (0..28).map(|k| Vec2::from_angle(TAU * k as f32 / 28.0)).map(|e| vec2(e.x * 0.32, e.y * 0.145 + if e.y < 0.0 { 0.085 * (-(e.x * 0.32 / 0.075).powi(2)).exp() } else { 0.0 })).collect();
    let mut m = chapa(&p, &[], 0.05, 0.0118).pintar(Mat::Feltro, cor::hex(0x704A60));
    // Olhos fechados bordados, com três cílios cada.
    for lado in [-1.0, 1.0] {
        let olho = |a: f32, r: f32| vec3(lado * 0.155 + a.sin() * r, 0.055 - a.cos() * r, 0.032);
        m.somar(tubo(&(0..=6).map(|k| olho(k as f32 * 0.36 - 1.08, 0.095)).collect::<Vec<_>>(), |_| 0.015, 4, Ponta::Redonda).pintar(Mat::Corda, cor::LINHA));
        for a in [-0.8, 0.0, 0.8] {
            m.somar(tubo(&[olho(a, 0.095), olho(a * 1.1, 0.145)], |_| 0.012, 4, Ponta::Redonda).pintar(Mat::Corda, cor::LINHA));
        }
    }
    let gancho = vec3(0.0, 0.40, -0.10);
    let elastico = curva(&[vec3(-0.30, 0.03, 0.0), vec3(-0.17, 0.27, -0.03), gancho + vec3(-0.05, 0.0, 0.0), gancho + vec3(0.05, 0.0, 0.0), vec3(0.17, 0.27, -0.03), vec3(0.30, 0.03, 0.0)], 15);
    m.somar(tubo(&elastico, |_| 0.016, 4, Ponta::Aberta).pintar(Mat::Corda, cor::LINHA));
    m.deformar(|p| p - Vec3::Z * p.x * p.x * 0.9).mover_v(-gancho).girar_z(5.0).girar_y(-24.0).vento(|p| -p.y * 0.5).mover(1.475, 1.70, 0.36)
}
