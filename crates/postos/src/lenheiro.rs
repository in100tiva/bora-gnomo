//! Canto do lenheiro: telheiro de casca sobre a pilha de lenha, cepo com o machado teimoso e cavalete.
//!
//! Ficha: 4,6 × 3,3 u, 2,8 de altura. Casca escura manda, com o miolo claro da madeira cortada; aço, couro
//! e uma folha de outono temperam. Conta história: o machado é uma lâmina de apontador amarrada num
//! graveto, a tora ficou serrada pela metade e a melhor cama da vila fica em cima da lenha.
use crate::oficina::*;
use forja::prelude::*;

/// Pilares do telheiro: x da esquerda e da direita, z da frente e de trás, topo de cada viga.
const PX: [f32; 2] = [-0.95, 2.0];
const PZ: [f32; 2] = [-0.02, -1.62];
const PY: [f32; 2] = [2.52, 1.92];
/// O machado bate a 0,66 de altura e 0,87 à frente de quem racha: no meio do rolo em pé no cepo.
const POSTO1: Vec3 = vec3(-1.68, 0.0, 0.05);
const CEPO: Vec3 = vec3(-1.62, 0.47, 0.92);
/// O serrote corta a 0,50 de altura e 0,70 à frente de quem serra.
const POSTO2: Vec3 = vec3(0.60, 0.0, 0.36);
const TORA: Vec3 = vec3(1.18, 0.52, 1.06);

pub fn lenheiro() -> Modelo {
    let pilha = pilha();
    let arv = Arvore::nova(&pilha);
    let cama = cama(&arv);
    let alto = topo(&Arvore::nova(&cama), 0.55, -0.82);
    let m = juntar([telheiro(), cama, pilha, cepo(), cavalete(), do_chao()]);
    Modelo::novo("lenheiro", m)
        .ponto("posto1", POSTO1, 0.0)
        .ponto("posto2", POSTO2, 0.0)
        .ponto("cama1", vec3(0.55, alto, -0.82), 90.0)
        .ocupa(CEPO.x, CEPO.z, 0.48)
        .ocupa(-0.35, -0.85, 0.62)
        .ocupa(0.57, -0.85, 0.62)
        .ocupa(1.50, -0.85, 0.62)
        .ocupa(0.75, TORA.z, 0.32)
        .ocupa(1.65, TORA.z, 0.32)
        .acabar(0.6, 0.9)
}

// ---------- telheiro ----------

/// Topo do vigamento em z, já com a queda para trás e um tombo para a direita.
fn viga(x: f32, z: f32) -> f32 {
    mistura(PY[0], PY[1], (z - PZ[0]) / (PZ[1] - PZ[0])) - 0.035 * x - 0.06 * (1.0 - ((x - 0.56) / 1.9).powi(2))
}

fn telheiro() -> Malha {
    let mut m = Malha::nova();
    for (i, x) in PX.into_iter().enumerate() {
        for (j, z) in PZ.into_iter().enumerate() {
            let k = (i * 2 + j) as u64;
            let fora = (i as f32 - 0.5) * 0.10;
            let y = viga(x, z);
            // Forquilha: o galho abraça a viga por trás.
            let pe = vec3(x + fora, -0.04, z + 0.03);
            let garfo = vec3(x, y - 0.26, z);
            m.somar(galho(&[pe, vec3(x + fora * 0.2, y * 0.5, z - 0.03), garfo, vec3(x - 0.02, y + 0.10, z + 0.14)], 0.095, 0.06, 1, 10 + k));
            m.somar(galho(&[garfo - Vec3::Y * 0.05, vec3(x + 0.01, y - 0.10, z - 0.11), vec3(x + 0.02, y + 0.06, z - 0.17)], 0.06, 0.04, 0, 20 + k));
        }
    }
    for (j, z) in PZ.into_iter().enumerate() {
        m.somar(tora(vec3(-1.36, 0.0, z), vec3(2.38, 0.0, z), 0.085, 31 + j as u64).deformar(|p| p + Vec3::Y * (viga(p.x, z) - 0.085)));
    }
    // Calhas de miolo para cima e, por cima das juntas, calhas de lombo para cima.
    let deita = |x: f32, a: f32, b: f32, y: f32, torto: f32, t: Malha| {
        let p = |z: f32, dx: f32| vec3(x + dx, viga(x, z) + y, z);
        deitar(t, p(a, -torto), p(b, torto), vec3(0.03, 1.0, -0.38))
    };
    for k in 0..6 {
        let x = -0.90 + 0.56 * k as f32;
        let (a, b) = (-1.88 + 0.08 * (k * 3 % 4) as f32, 0.30 - 0.08 * (k * 5 % 3) as f32);
        m.somar(deita(x, a, b, 0.15, 0.03, calha(b - a, 0.52, 0.13, false, cor::CASCA, 40 + k as u64)));
    }
    // Duas calhas são de bétula, brancas.
    for (k, c) in [0x5E4A38, 0x7A6650, 0xC4B9A6, 0x54402F, 0x6B5038, 0xAFA591, 0x5A4634].into_iter().enumerate() {
        let x = -1.18 + 0.56 * k as f32 + 0.03 * (k as f32 * 2.1).sin();
        let (a, b) = (-1.94 + 0.12 * (k * 2 % 3) as f32, 0.40 - 0.10 * (k * 2 % 5) as f32 * 0.8);
        let torto = [0.03, -0.05, 0.02, 0.06, -0.04, 0.05, -0.02][k];
        m.somar(deita(x, a, b, 0.085, torto, calha(b - a, 0.50, 0.19, true, cor::hex(c), 50 + k as u64)));
    }
    let arv = Arvore::nova(&m);
    let em = |x: f32, z: f32, f: f32| vec3(x, topo(&arv, x, z) + f, z);
    // Vara atravessada que segura as cascas, com pedra em cima.
    let alto = |x: f32| (-4..=4).map(|k| topo(&arv, x + 0.06 * k as f32, -1.12)).fold(0.0, f32::max) + 0.03;
    let vara: Vec<Vec3> = [-1.38, -0.5, 0.45, 1.4, 2.30].map(|x| vec3(x, alto(x), -1.12 + 0.05 * (x * 2.0).sin())).to_vec();
    m.somar(galho(&vara, 0.05, 0.035, 3, 61));
    m.somar(seixo(0.19, cor::PEDRA, 62).mover_v(em(-0.10, -0.86, -0.03)));
    m.somar(seixo(0.12, cor::PEDRA_ESCURA, 63).mover_v(em(0.16, -0.72, -0.03)));
    // Folha de outono tapando uma goteira: encosta nos lombos e fica esticada por cima dos vãos.
    let lombo = |x: f32, z: f32| (-4i32..=4).map(|k| topo(&arv, x + 0.08 * k as f32, z) - 0.025 * k.abs() as f32).fold(0.0, f32::max);
    let folha = folha(1.22, 0.90, 0.12, 0.0, 9).refinar(0.15).girar_y(-58.0).mover(1.06, 0.0, -0.82).deformar(|p| p + Vec3::Y * (lombo(p.x, p.z) + 0.03));
    m.somar(folha.pintar(Mat::Folha, cor::hex(0x9A6426)));
    m.somar(seixo(0.11, cor::PEDRA, 64).mover(1.30, lombo(1.30, -0.44) + 0.02, -0.44));
    // Musgo em família: uma almofada grande com as menores encostadas.
    let musgos = [(-1.14, -1.42, 0.21), (-0.92, -1.62, 0.14), (-1.22, -1.14, 0.12), (0.55, -1.52, 0.18), (0.36, -1.66, 0.11), (2.06, -0.92, 0.20), (2.17, -0.62, 0.13), (1.99, -1.20, 0.12), (-0.60, -0.02, 0.12)];
    for (k, (x, z, r)) in musgos.into_iter().enumerate() {
        m.somar(musgo(em(x, z, 0.0), vec3(0.0, 1.0, -0.38), r, 70 + k as u64));
    }
    m
}

/// Calha de casca deitada em X. `capa` = lombo para cima; senão, o miolo claro fica para cima.
fn calha(comp: f32, larg: f32, alto: f32, capa: bool, c: Vec3, semente: u64) -> Malha {
    const M: usize = 6;
    let mut d = Dado::novo(semente);
    let s = semente as u32;
    let c = cor::variar(c, &mut d, 0.10);
    let miolo = cor::variar(cor::hex(0xB48A5C), &mut d, 0.10);
    let sinal = if capa { 1.0 } else { -1.0 };
    let passos = (comp / 0.30) as usize;
    let anel = |x: f32, esp: f32| -> Vec<Vec3> {
        let (w, h) = (larg * (1.0 + 0.12 * ruido3(vec3(x, 1.0, 0.0), s)), alto * (1.0 + 0.3 * ruido3(vec3(x * 0.9, 5.0, 0.0), s)));
        let ponto = |i: usize, e: f32| {
            let t = i as f32 / M as f32 * 2.0 - 1.0;
            // Farpas compridas nas duas pontas.
            let farpa = |lado: f32| 0.16 * (0.5 + ruido3(vec3(t * 2.6, lado * 4.0, 7.0), s)).max(0.0);
            let px = (x * comp).clamp(farpa(-1.0) - comp * 0.5, comp * 0.5 - farpa(1.0));
            vec3(px, sinal * h * (1.0 - t * t).sqrt() + e * esp + 0.02 * ruido3(vec3(x * 6.0, t, 3.0), s), t * w * 0.5)
        };
        (0..=M).map(|i| ponto(i, 0.5)).chain((0..=M).rev().map(|i| ponto(i, -0.5))).chain([ponto(0, 0.5)]).collect()
    };
    let x = |k: usize| k as f32 / passos as f32 - 0.5;
    let mut aneis = vec![anel(-0.5, 0.004)];
    aneis.extend((0..=passos).map(|k| anel(x(k), 0.045)));
    aneis.push(anel(0.5, 0.004));
    let o = vec2(d.f() * 9.0, d.f() * 9.0);
    let ultimo = aneis.len() - 1;
    varrer(&aneis, |k, j, p| {
        let de_cima = !(M..=M * 2 + 1).contains(&j);
        let (mat, cor) = if de_cima == capa { (Mat::Casca, c) } else { (Mat::Madeira, miolo) };
        // Na ponta quebrada aparece a madeira nova.
        let cor = if k == 0 || k == ultimo { cor::MADEIRA_CLARA } else { cor * (1.0 + 0.2 * ruido3(p * 1.7, s ^ 5)) };
        let v = if j <= M { j as f32 } else { (M * 2 + 1) as f32 - j as f32 } / M as f32 * larg * 1.15;
        Vert { uv: vec2(p.x * 1.25, v * 1.6) + o, mat, cor, ..Default::default() }
    })
    .normais(60.0)
    .torcer(Vec3::X, d.mm(5.0))
}

// ---------- pilha de lenha ----------

/// Deixa cair rolos entre duas paredes: cada um para no ponto mais baixo que acha.
fn assentar_rolos(x0: f32, x1: f32, alto: f32, d: &mut Dado) -> Vec<(Vec2, f32)> {
    let mut l: Vec<(Vec2, f32)> = vec![];
    let mut recusas = 0;
    while recusas < 14 {
        let r = d.entre(0.115, 0.205) * if recusas > 5 { 0.75 } else { 1.0 };
        let cai = |x: f32| l.iter().map(|&(c, q)| ((r + q).powi(2) - (x - c.x).powi(2), c.y)).filter(|p| p.0 > 0.0).map(|(h2, y)| y + h2.sqrt()).fold(r, f32::max);
        let n = ((x1 - x0 - 2.0 * r) / 0.02) as usize;
        let ini = d.indice(n);
        let x = (0..n).map(|k| x0 + r + 0.02 * ((k + ini) % n) as f32).min_by(|a, b| cai(*a).total_cmp(&cai(*b))).unwrap();
        let y = cai(x);
        if y + r > alto {
            recusas += 1;
        } else {
            l.push((vec2(x, y), r));
        }
    }
    l
}

fn pilha() -> Malha {
    let mut d = Dado::novo(77);
    let (x0, x1, base) = (PX[0] + 0.13, PX[1] - 0.13, 0.11);
    let mut m = Malha::nova();
    for z in [-0.42, -1.22] {
        m.somar(deitar(lenha(x1 - x0 + 0.1, 0.062, 360.0, (z * -100.0) as u64), vec3(x0 - 0.05, 0.05, z), vec3(x1 + 0.05, 0.05, z), Vec3::Y));
    }
    for (k, (c, r)) in assentar_rolos(x0, x1, 1.06, &mut d).into_iter().enumerate() {
        let comp = d.entre(1.06, 1.20);
        // Um terço da pilha é lenha rachada: ocupa o mesmo lugar de um rolo.
        let (abre, q) = *d.escolhe(&[(360.0, 1.0), (360.0, 1.0), (360.0, 1.0), (184.0, 1.24), (122.0, 1.50)]);
        let meio = if abre < 359.0 { r * q * 0.667 * f32::to_radians(abre * 0.5).sin() / f32::to_radians(abre * 0.5) } else { 0.0 };
        let giro = d.f() * 360.0;
        m.somar(lenha(comp, r * q, abre, 200 + k as u64).mover(0.0, -meio, 0.0).girar_y(-90.0).girar_z(giro).girar_y(d.mm(1.5)).mover(c.x, c.y + base, -0.82 + d.mm(0.06)));
    }
    m
}

/// Colchão de saco recheado de palha, almofada de feltro e a caneca ao alcance da mão.
fn cama(arv: &Arvore) -> Malha {
    // O recheio acompanha os rolos, mas não afunda nos vãos.
    let leito = |x: f32| (-3i32..=3).flat_map(|i| [-0.2, 0.0, 0.2].map(|z| topo(arv, x + 0.07 * i as f32, -0.82 + z) - 0.02 * i.abs() as f32)).fold(0.0, f32::max);
    let ponto = |a: f32, t: f32, f: f32| {
        let ((s, c), x) = (a.sin_cos(), 0.60 + 0.76 * t);
        let gordo = (1.0 - t.powi(6)).max(0.0).sqrt() * (0.88 + 0.12 * (t * 9.0).cos());
        vec3(x, leito(x) + 0.05 + (0.09 * gordo + f) * s.abs().powf(0.7).copysign(s), -0.82 + 0.34 * (0.55 + 0.45 * gordo) * c.abs().powf(0.6).copysign(c))
    };
    let saco = superficie(14, 15, |u, v| ponto(-u * TAU, v * 2.0 - 1.0, 0.0)).pintar(Mat::Linho, cor::hex(0xCDB990));
    // Duas listras desbotadas de saco de açúcar.
    let listras = juntar([1.02, 2.12].map(|a| superficie(1, 15, |u, v| ponto(a + 0.17 * (0.5 - u), (v * 2.0 - 1.0) * 0.94, 0.014)))).pintar(Mat::Linho, cor::hex(0x9C4A3C));
    let mut d = Dado::novo(12);
    let palhas = juntar((0..9).map(|k| {
        let p = ponto(-0.3 + 0.44 * k as f32, -0.96, 0.0);
        let q = p + vec3(-d.entre(0.09, 0.20), d.mm(0.05), d.mm(0.07));
        tubo(&[p + Vec3::X * 0.05, q], |_| 0.011, 3, Ponta::Aberta)
    }))
    .pintar(Mat::Madeira, cor::hex(0xE0BC62));
    // Travesseiro de quatro bicos, com a beira costurada e a cova da cabeça.
    let bico = |p: Vec3| {
        let q = 1.0 + 1.3 * (p.x * p.z).powi(2);
        vec3(p.x * q * 0.21, p.y.abs().powf(1.3).copysign(p.y) * 0.13 - 0.05 * (-4.0 * (p.x * p.x + p.z * p.z)).exp() * degrau(-0.2, 0.6, p.y), p.z * q * 0.31)
    };
    let beira: Vec<Vec3> = (0..=20).map(|k| TAU * k as f32 / 20.0).map(|a| bico(vec3(a.cos(), 0.0, a.sin()))).collect();
    let almofada = esfera(1.0, 6).deformar(bico).pintar(Mat::Feltro, cor::FELTRO_VERDE * 0.85).triplanar().com(barbante(&beira, 0.014, cor::LINHA));
    let y = ponto(1.57, 0.70, 0.0).y;
    juntar([saco, listras, palhas, almofada.girar_z(5.0).girar_y(9.0).mover(1.12, y + 0.085, -0.82), caneca().girar_y(215.0).mover(-0.42, topo(arv, -0.42, -0.52) - 0.01, -0.52)])
}

/// Caneca de ágata lascada.
fn caneca() -> Malha {
    let corpo = torno(&[(0.0, 0.0), (0.085, 0.0), (0.098, 0.015), (0.10, 0.19), (0.107, 0.20), (0.10, 0.207), (0.088, 0.195), (0.085, 0.13), (0.0, 0.125)].map(|(x, y)| vec2(x, y)), 14, 50.0);
    let alca = tubo(&curva(&[vec3(0.09, 0.165, 0.0), vec3(0.165, 0.16, 0.0), vec3(0.17, 0.08, 0.0), vec3(0.09, 0.05, 0.0)], 8), |_| 0.017, 6, Ponta::Plana);
    corpo.com(alca).pintar(Mat::Louca, cor::hex(0xE9E4D6)).cada(|v| {
        if v.p.y > 0.192 {
            v.cor = cor::hex(0x2F4A6E);
        } else if v.p.y > 0.12 && vec2(v.p.x, v.p.z).length() < 0.086 {
            (v.mat, v.cor) = (Mat::Cera, cor::hex(0x4A2A16));
        }
    })
}

// ---------- cepo e machado ----------

fn cepo() -> Malha {
    let (r, h) = (0.40, CEPO.y);
    let perto = |a: f32| 0.5 + 0.5 * (a * 5.0 + 0.7 * (a * 2.0).sin()).cos();
    let volta = |a: f32, y: f32| {
        let t = y / h;
        // Raízes que abrem perto do chão.
        let raiz = degrau(0.62, -0.05, t).powi(2) * (0.10 + 0.52 * perto(a).powi(2));
        r * (1.0 + raiz + 0.07 * ruido3(vec3(a.cos() * 1.6, t, a.sin() * 1.6), 3))
    };
    let casca = superficie(30, 7, |u, v| {
        let (a, y) = (-u * TAU, mistura(-0.05, h - 0.01, v));
        vec3(volta(a, y) * a.cos(), y, volta(a, y) * a.sin())
    })
    .trocar_uv()
    .pintar(Mat::Casca, cor::hex(0x65503C));
    let raios = [1.0, 0.985, 0.90, 0.62, 0.30, 0.01].map(|k| vec3(k, 0.0, 0.0));
    let tampo = superficie(30, 5, |u, v| {
        let (a, k) = (-u * TAU, no_perfil(&raios, v).x);
        let q = volta(a, h) * k;
        vec3(q * a.cos(), h - 0.012 + 0.024 * degrau(1.0, 0.90, k) + 0.02 * ruido3(vec3(q * a.cos(), 0.0, q * a.sin()) * 4.0, 5) * degrau(0.98, 0.7, k), q * a.sin())
    })
    .cada(|v| {
        // Anéis no miolo e a casca aparecendo em volta.
        (v.mat, v.uv, v.cor) = (Mat::Corte, vec2(v.p.x, v.p.z) / (2.04 * r) + 0.5, cor::hex(0xBC925E));
    });
    // Golpes antigos: riscos escuros no tampo.
    let arv = Arvore::nova(&tampo);
    let riscos = juntar([(-0.20, 0.17, 20.0, 0.20), (0.06, 0.26, -12.0, 0.17), (0.24, 0.08, 64.0, 0.14), (-0.26, -0.10, -38.0, 0.16), (0.16, -0.24, 8.0, 0.18)].map(|(x, z, giro, l): (f32, f32, f32, f32)| {
        pintura(&[vec2(-l * 0.5, 0.0), vec2(0.0, -0.013), vec2(l * 0.5, 0.0), vec2(0.0, 0.013)], Mat::Barro, cor::hex(0x4A3220)).girar_x(-90.0).girar_y(giro).mover(x, h + 0.2, z)
    }))
    .grudar_em(&arv, Vec3::NEG_Y, 1.0, 0.005);
    // Rolo em pé, já aberto por uma machadada, no lugar da próxima.
    let metade = |lado: f32| lenha(0.40, 0.17, 178.0, if lado > 0.0 { 5 } else { 6 }).girar_z(90.0).girar_y(-90.0 * lado).girar_x(7.0 * lado).mover(0.0, h + 0.19, 0.022 * lado);
    let rolo = metade(1.0).com(metade(-1.0)).girar_y(97.0).mover(-0.06, 0.0, 0.0);
    let m = juntar([casca, tampo, riscos, rolo, machado()]);
    let orelhas = juntar([(0.4, 0.20, 0.10), (0.75, 0.29, 0.075), (0.18, 0.33, 0.065)].map(|(a, y, q): (f32, f32, f32)| {
        superficie(8, 3, |u, v| {
            let b = u * PI;
            let p = no_perfil(&[vec3(0.01, 0.03, 0.0), vec3(0.8, 0.02, 0.0), vec3(1.0, 0.0, 0.0), vec3(0.01, -0.04, 0.0)], v);
            vec3(p.x * q * b.sin(), p.y, p.x * q * 1.2 * b.cos())
        })
        .virar()
        .cada(|v| (v.mat, v.cor) = (Mat::Cogumelo, cor::hex(0xB9672E).lerp(cor::hex(0xE8C58A), degrau(0.6, 1.0, v.p.length() / q))))
        .mover(volta(-a, y) - 0.01, y, 0.0)
        .girar_y(a.to_degrees())
    }));
    m.com(orelhas).mover(CEPO.x, 0.0, CEPO.z)
}

/// Machado teimoso: lâmina de apontador amarrada num graveto. Cravou na beira do cepo e não sai mais.
fn machado() -> Malha {
    let cabo = galho(&[vec3(0.0, -0.80, 0.0), vec3(0.03, -0.5, 0.01), vec3(-0.01, -0.2, 0.0), vec3(0.0, 0.10, 0.0)], 0.032, 0.042, 0, 3).pintar(Mat::Madeira, cor::hex(0x8E6238));
    let lamina = [(-0.10, -0.085), (0.10, -0.105), (0.24, -0.15), (0.265, 0.0), (0.24, 0.15), (0.10, 0.105), (-0.10, 0.085)].map(|(x, y)| vec2(x, y));
    let aco = chapa(&lamina, &[contorno(9, |_| 0.034).iter().map(|p| *p + vec2(0.12, 0.0)).collect()], 0.045, 0.011)
        .deformar(|p| vec3(p.x, p.y, p.z * (1.0 - 0.85 * degrau(0.10, 0.25, p.x))))
        .pintar(Mat::Metal, cor::hex(0xD5D6D2));
    let no = juntar([-0.055f32, 0.0, 0.055].map(|y| {
        let p: Vec<Vec3> = (0..=8).map(|k| Vec2::from_angle(TAU * k as f32 / 8.0)).map(|q| vec3(q.x * 0.075 + 0.01, y + q.y * 0.02, q.y * 0.062)).collect();
        barbante(&p, 0.017, cor::LINHO)
    }));
    // O cabo sobe para a frente, longe do braço de quem racha.
    let cabo_para = vec3(0.70, 0.56, 0.48).normalize();
    let fio = (Vec3::NEG_Y - cabo_para * -cabo_para.y).normalize();
    juntar([cabo, aco, no]).girar(Quat::from_mat3(&glam::Mat3::from_cols(fio, -cabo_para, fio.cross(-cabo_para)))).mover(0.17, CEPO.y + 0.15, 0.19)
}

// ---------- cavalete e serra ----------

fn cavalete() -> Malha {
    let mut m = Malha::nova();
    for (k, dx) in [-0.44f32, 0.46].into_iter().enumerate() {
        let x = TORA.x + dx;
        // Pernas em X: cruzam em y = 0,25 e a tora deita na forquilha.
        for lado in [-1.0, 1.0] {
            let p = |y: f32| vec3(x + 0.035 * lado, y, TORA.z + lado * (0.25 - y) * 1.11);
            m.somar(galho(&[p(-0.03), p(0.30) + Vec3::X * 0.02, p(0.68)], 0.046, 0.038, 0, 90 + k as u64 * 2 + u64::from(lado > 0.0)));
        }
        m.somar(cruzada(vec3(x, 0.25, TORA.z), vec3(0.0, 0.67, 0.74), vec3(0.0, 0.67, -0.74), 0.042, 0.016, cor::LINHO, 95 + k as u64));
    }
    m.somar(galho(&[vec3(TORA.x - 0.56, 0.185, TORA.z), vec3(TORA.x, 0.175, TORA.z + 0.02), vec3(TORA.x + 0.60, 0.19, TORA.z)], 0.034, 0.030, 0, 98).cor(cor::hex(0x7A5F45)));
    // O corte já passou do meio: o toco da esquerda cede e só a parte de baixo ainda segura.
    let corte = TORA.x - 0.60;
    m.somar(lenha(1.42, 0.15, 360.0, 100).mover(corte + 0.71 + 0.018, TORA.y, TORA.z));
    m.com(lenha(0.30, 0.147, 360.0, 101).mover(-0.15, 0.13, 0.0).girar_z(7.0).mover(corte - 0.004, TORA.y - 0.13, TORA.z))
}

/// Serrote de arco pendurado por uma ponta: origem no prego, frente para +Z, arco para +X. Quem serra traz
/// o seu; este não pode ficar no talho.
fn serra() -> Malha {
    let l = 0.50;
    let mut fio = vec![vec2(l, 0.0), vec2(l, 0.085), vec2(-l, 0.085), vec2(-l, 0.0)];
    fio.extend((0..13).flat_map(|k| {
        let x = 0.05 - l + 0.075 * k as f32;
        [vec2(x, 0.0), vec2(x + 0.022, -0.036)]
    }));
    let lamina = chapa(&fio, &[], 0.016, 0.004).pintar(Mat::Metal, cor::hex(0xC9CAC6)).girar_y(90.0);
    let arco: Vec<Vec3> = [(-0.52, 0.0), (-0.53, 0.14), (-0.42, 0.33), (0.0, 0.44), (0.42, 0.34), (0.53, 0.14), (0.52, 0.0)].iter().map(|&(z, y)| vec3(0.0, y, z)).collect();
    let arco = galho(&arco, 0.036, 0.030, 1, 7).cor(cor::hex(0x8A6A48));
    let nos = juntar([-0.505f32, 0.505].map(|z| voltas(0.034, 3, 0.013, cor::LINHA, 4).mover(0.0, 0.045, z)));
    // Montado em pé no plano YZ; o prego segura o arco por dentro, perto da ponta.
    juntar([lamina, arco, nos]).mover(0.0, -0.17, 0.475).girar_x(90.0).girar_y(90.0).girar_z(-5.0).com(prego_na_parede())
}

/// Prego comprido fincado para -Z, com a ponta livre um tico levantada.
fn prego_na_parede() -> Malha {
    capsula(vec3(0.0, 0.0, -0.10), vec3(0.0, 0.015, 0.09), 0.016, 6).pintar(Mat::Ferrugem, cor::FERRO)
}

// ---------- chão, avental ----------

/// Lasca de machado: caco chato e curvo de madeira nova.
fn lasca(t: f32, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let (l, w) = (t * d.entre(0.9, 1.4), t * d.entre(0.34, 0.6));
    let mut q = |x: f32, y: f32| vec2(l * (x + d.mm(0.09)), w * (y + d.mm(0.12)));
    let volta = [q(-0.5, -0.34), q(0.24, -0.5), q(0.5, -0.12), q(0.36, 0.44), q(-0.42, 0.5)];
    chapa(&volta, &[], t * 0.13, t * 0.04)
        .deformar(|p| p + Vec3::Z * 1.1 * p.x * p.x / t)
        .pintar(Mat::Madeira, cor::variar(cor::MADEIRA_CLARA * 0.92, &mut d, 0.18))
        .girar_x(-90.0)
}

fn do_chao() -> Malha {
    let mut d = Dado::novo(400);
    let mut m = Malha::nova();
    // Monte de serragem embaixo do corte, com a saia esparramada.
    let monte = |x: f32, z: f32, r: f32, h: f32, s: u32| {
        superficie(26, 6, |u, v| {
            let a = -u * TAU;
            let beira = 0.40 * ruido3(vec3(a.cos(), a.sin(), 0.0) * 1.7, s) + 0.22 * ruido3(vec3(a.cos(), a.sin(), 3.0) * 4.0, s);
            let q = (1.0 - v).max(0.01) * r * (1.0 + beira * (1.0 - v));
            vec3(x + q * a.cos(), h * v.powi(3) + 0.03 * (1.0 - v) * v * 4.0 - 0.016, z + q * a.sin())
        })
        .pintar(Mat::Terra, cor::hex(0xF2CE96))
        .cada(|v| v.cor = v.cor.lerp(cor::TERRA, degrau(0.022, -0.012, v.p.y)))
        .triplanar()
    };
    m.somar(monte(TORA.x - 0.58, TORA.z + 0.05, 0.40, 0.17, 1));
    m.somar(monte(CEPO.x + 0.60, CEPO.z + 0.26, 0.30, 0.02, 2));
    // Lascas em leque em volta do cepo e algumas perto do cavalete.
    for k in 0..34 {
        let (c, r0, r1) = if k < 26 { (CEPO, 0.50, 1.0) } else { (TORA - Vec3::X * 0.5, 0.25, 0.65) };
        let (a, r) = (d.f() * TAU, d.entre(r0, r1));
        let p = vec3(c.x + r * a.cos(), 0.0, c.z + r * a.sin());
        // Deixa livre o lugar de quem trabalha.
        if p.distance(POSTO1) > 0.42 && p.distance(POSTO2) > 0.42 && p.z < 1.55 {
            m.somar(lasca(d.entre(0.10, 0.22), 500 + k).girar_x(d.mm(12.0)).girar_y(d.f() * 360.0).assentar().mover(p.x, -0.004, p.z));
        }
    }
    m.somar(avental().girar_y(-68.0).mover(PX[0] - 0.09, 1.74, PZ[0] + 0.05));
    m.somar(serra().girar_y(-12.0).mover(PX[1] + 0.02, 2.02, PZ[0] + 0.13));
    // Rolos esperando a vez, encostados no cepo.
    m.somar(lenha(0.52, 0.15, 360.0, 120).girar_y(28.0).mover(-0.98, 0.14, 1.18));
    m.somar(lenha(0.44, 0.19, 176.0, 121).girar_y(-50.0).mover(-0.74, 0.02, 0.80));
    for (k, (x, z, r)) in [(-2.02, 1.18, 0.15), (-1.02, -1.66, 0.18), (2.2, -1.55, 0.20), (2.20, 0.10, 0.14), (-1.30, 0.62, 0.10)].into_iter().enumerate() {
        m.somar(musgo(vec3(x, 0.0, z), Vec3::Y, r, 80 + k as u64));
    }
    for (x, z, r, s) in [(2.32, 0.02, 0.14, 1), (-1.16, 0.02, 0.12, 2), (-1.12, -1.5, 0.15, 3)] {
        m.somar(seixo(r, cor::PEDRA, s).mover(x, -0.02, z));
    }
    m
}

/// Avental de couro pendurado pela alça num prego; origem no prego, frente para +Z.
fn avental() -> Malha {
    let meia = |t: f32| no_perfil(&[0.15, 0.155, 0.165, 0.27, 0.30, 0.305, 0.31, 0.315, 0.315, 0.30].map(|x| vec3(x, 0.0, 0.0)), t).x;
    let couro = |u: f32, v: f32| {
        let x = (u - 0.5) * 2.0 * meia(v);
        let prega = 0.022 * (x * 15.0 + 0.6).sin() * degrau(0.35, 1.0, v);
        vec3(x, -0.20 - 0.82 * v + 0.02 * (u * 9.0).sin() * v, 0.06 + prega + 0.03 * v)
    };
    // V desce, então a frente sai com U para trás.
    let pano = superficie(9, 9, |u, v| couro(1.0 - u, v)).trocar_uv().pintar(Mat::Couro, cor::COURO_CLARO).dois_lados();
    let bolso = superficie(4, 3, |u, v| couro(0.70 - u * 0.40, 0.42 + 0.26 * v) + Vec3::Z * 0.018).pintar(Mat::Couro, cor::COURO);
    let borda: Vec<Vec3> = [(0.70, 0.43), (0.70, 0.68), (0.30, 0.68), (0.30, 0.43)].iter().map(|&(u, v)| couro(u, v) + Vec3::Z * 0.026).collect();
    let pontos = costura(&reamostrar(&borda, 12), |_| Vec3::Z, 0.10, 0.011, cor::LINHA);
    let alca = barbante(&curva(&[vec3(-0.11, -0.20, 0.06), vec3(-0.07, -0.08, 0.05), vec3(0.0, 0.012, 0.03), vec3(0.07, -0.08, 0.05), vec3(0.11, -0.20, 0.06)], 11), 0.018, cor::COURO_ESCURO).mat(Mat::Couro);
    // Cadarços da cintura, soltos.
    let lacos = juntar([(-1.0f32, 0.30), (1.0, 0.42)].map(|(s, c)| barbante(&curva(&[vec3(0.26 * s, -0.46, 0.06), vec3(0.34 * s, -0.52, 0.08), vec3(0.33 * s, -0.46 - c, 0.09)], 7), 0.014, cor::COURO_ESCURO))).mat(Mat::Couro);
    juntar([pano, bolso, pontos, alca, lacos, prego_na_parede()])
}
