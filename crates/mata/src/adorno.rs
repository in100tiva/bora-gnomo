//! O que cresce em cima da madeira e da pedra: musgo, orelha-de-pau, cogumelinho, lasca.
use forja::prelude::*;

/// Musgo de sombra, no mesmo tom da relva da clareira.
const MUSGO_FUNDO: Vec3 = cor::hex(0x2C3519);
const MUSGO_ALTO: Vec3 = cor::hex(0x545C2A);

/// Relevo de almofadas: 1 no meio de cada tufo, 0 na fresta entre eles. `tam` é o tamanho do tufo em u.
fn almofada(p: Vec3, tam: f32, s: u32) -> f32 {
    let q = p / tam;
    let c = q.floor();
    let mut d = 9.0f32;
    for k in 0..27 {
        let o = c + vec3((k % 3) as f32, (k / 3 % 3) as f32, (k / 9) as f32) - 1.0;
        d = d.min(q.distance(o + 0.5 + ruido_vec(o * 1.7, s) * 0.45));
    }
    (1.0 - d * d * 1.25).max(0.0)
}

/// Manta de musgo: copia a pele da peça, refina e estufa em almofadas conforme `esp` (ponto, normal → u).
/// Onde `esp` fica negativo a manta mergulha na peça: a borda é uma linha solta, sem dente de triângulo.
pub fn manta(corpo: &Malha, aresta: f32, tufo: f32, semente: u32, esp: impl Fn(Vec3, Vec3) -> f32) -> Malha {
    let filtra = |m: Malha, lim: f32| {
        let e: Vec<f32> = m.v.iter().map(|v| esp(v.p, v.n)).collect();
        let i = m.i.as_chunks::<3>().0.iter().filter(|t| t.iter().any(|&k| e[k as usize] > lim)).flatten().copied().collect();
        Malha { i, ..m }.compactar()
    };
    let m = filtra(filtra(corpo.clone(), -0.06).refinar(aresta), 0.0);
    let m = m.cada(|v| {
        let e = esp(v.p, v.n);
        let a = almofada(v.p, tufo, semente);
        let mancha = ruido3(v.p * 0.7, semente + 1);
        v.p += v.n * if e > 0.0 { e * (0.45 + 1.1 * a) } else { e };
        v.cor = MUSGO_FUNDO.lerp(MUSGO_ALTO, (a * 0.95 + mancha * 0.35).clamp(0.0, 1.0)) * vec3(1.0 + mancha * 0.22, 1.0, 1.0);
        v.mat = Mat::Musgo;
        v.tri = true;
    });
    m.normais(180.0)
}

/// Em volta de onde a manta nasce a peça esverdeia: o musgo começa como uma mancha rala.
pub fn esverdear(corpo: Malha, esp: impl Fn(Vec3, Vec3) -> f32) -> Malha {
    corpo.cada(|v| v.cor = v.cor.lerp(MUSGO_ALTO * (0.4 + v.cor.y * 2.5), 0.75 * degrau(-0.16, 0.0, esp(v.p, v.n))))
}

/// Peça já com a mancha e a manta de musgo por cima.
pub fn cobrir(corpo: Malha, aresta: f32, tufo: f32, semente: u32, esp: impl Fn(Vec3, Vec3) -> f32) -> Malha {
    let verde = manta(&corpo, aresta, tufo, semente, &esp);
    esverdear(corpo, esp).com(verde)
}

/// Junta as partes e deixa a malha na medida que a inspeção e o assado pedem.
pub fn pronta(nome: &'static str, aresta: f32, partes: impl IntoIterator<Item = Malha>) -> Modelo {
    Modelo::novo(nome, desvirar(juntar(partes).refinar(aresta)))
}

/// Primeiro ponto da peça na linha que sai de `o` na direção `d`.
pub fn tocar(alvo: &Arvore, o: Vec3, d: Vec3) -> Vec3 {
    o + d * alvo.acertar(o, d, 50.0).map_or(0.0, |t| t.t)
}

/// Face dobrada numa fresta ganha vértices só dela, com a normal dela, em vez de ficar do avesso.
pub fn desvirar(mut m: Malha) -> Malha {
    for f in (0..m.i.len()).step_by(3) {
        let v: [Vert; 3] = std::array::from_fn(|k| m.v[m.i[f + k] as usize]);
        let n = (v[1].p - v[0].p).cross(v[2].p - v[0].p).normalize_or_zero();
        if n.dot((v[0].n + v[1].n + v[2].n).normalize_or_zero()) < 0.05 {
            for (k, x) in v.into_iter().enumerate() {
                m.i[f + k] = m.v.len() as u32;
                m.v.push(Vert { n, ..x });
            }
        }
    }
    m
}

/// Orelha-de-pau: prateleira meio redonda, colada na origem, saindo para +Z. `r` é o quanto ela avança.
pub fn orelha_de_pau(r: f32, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let (f1, f2, largo) = (d.f() * TAU, d.f() * TAU, d.entre(0.95, 1.2));
    // Perfil: do pé por cima até a borda e de volta por baixo (avanço, altura).
    const PERFIL: [(f32, f32); 8] = [(0.02, 0.60), (0.36, 0.50), (0.68, 0.33), (0.90, 0.15), (1.0, 0.0), (0.92, -0.08), (0.50, -0.10), (0.02, -0.30)];
    const NU: usize = 15;
    let m = superficie(NU, 7, |u, v| {
        let a = (0.5 - u) * 3.5;
        let k = (v * 7.0).min(6.999);
        let (i, t) = (k as usize, k.fract());
        let (x, y) = (mistura(PERFIL[i].0, PERFIL[i + 1].0, t), mistura(PERFIL[i].1, PERFIL[i + 1].1, t));
        let aba = r * (1.0 + 0.12 * (a * 3.0 + f1).sin() * x + 0.04 * (a * 5.0 + f2).sin() * x);
        vec3(a.sin() * largo * x * aba, y * r + x * x * 0.17 * r * (a * 2.4 + f2).sin(), a.cos() * x * aba - 0.12 * r)
    });
    let borda = cor::hex(0xDCC79C);
    let (escuro, ocre) = (cor::variar(cor::hex(0x7A4322), &mut d, 0.12), cor::variar(cor::hex(0xB5722E), &mut d, 0.12));
    // Faixas de crescimento: pé escuro, ocre, beira clara, avesso creme.
    let faixas = [escuro * 0.7, escuro, ocre, borda.lerp(ocre, 0.3), borda * 1.1, borda * 0.75, borda * 0.7, borda * 0.45];
    let mut k = 0;
    m.mat(Mat::Cogumelo).cada(|v| {
        v.cor = faixas[k / (NU + 1)];
        k += 1;
    })
}

/// Põe a prateleira numa pele inclinada: sai na direção da normal, mas continua deitada.
pub fn encaixar(m: Malha, p: Vec3, n: Vec3, tomba: f32) -> Malha {
    let fora = vec3(n.x, 0.0, n.z).normalize_or(Vec3::Z);
    m.girar_z(tomba).girar_y(fora.x.atan2(fora.z).to_degrees()).mover_v(p)
}

/// Cogumelo miúdo em pé. `lados` 6 a 14; `aba` é a cor do chapéu.
pub fn cogumelinho(alt: f32, r: f32, lados: usize, aba: Vec3, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let topo = vec3(d.mm(0.25) * alt, alt - r * 0.45, d.mm(0.25) * alt);
    let pe = tubo(&[Vec3::ZERO, topo * vec3(0.3, 0.55, 0.3), topo], |t| r * (0.30 - 0.12 * t), (lados / 2).max(3), Ponta::Aberta).pintar(Mat::Cogumelo, cor::COGUMELO_CREME * 0.85);
    let perfil = [vec2(r * 0.15, 0.0), vec2(r, -r * 0.10), vec2(r * 0.96, r * 0.16), vec2(r * 0.62, r * 0.55), vec2(0.0, r * 0.72)];
    let k = d.mm(0.12);
    let chapeu = torno(&perfil, lados, 75.0).pintar(Mat::Cogumelo, aba).cada(|v| v.cor = if v.n.y < -0.3 { cor::COGUMELO_CREME * 0.6 } else { aba * (1.12 - 0.35 * (v.p.x.hypot(v.p.z) / r) + k) });
    pe.com(chapeu.girar_x(d.mm(14.0)).girar_z(d.mm(14.0)).mover_v(topo))
}

/// Lascas de madeira quebrada saindo de um disco de raio `r` em `c`, na direção `dir`.
pub fn lascas(c: Vec3, dir: Vec3, r: f32, comp: f32, n: usize, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let (x, y) = dir.any_orthonormal_pair();
    juntar((0..n).map(|k| {
        let a = TAU * (k as f32 + d.mm(0.35)) / n as f32;
        let raio = r * d.entre(0.35, 0.92);
        let p = c + (x * a.cos() + y * a.sin()) * raio;
        let l = comp * d.entre(0.35, 1.0) * (0.7 + 0.5 * a.cos());
        let ponta = p + (dir + (x * a.cos() + y * a.sin()) * d.entre(-0.05, 0.22)).normalize() * l;
        let g = r * d.entre(0.16, 0.30);
        tubo(&[p - dir * 0.15, p.lerp(ponta, 0.5), ponta], |t| g * (1.0 - t * t * 0.96), 4, Ponta::Aberta).pintar(Mat::Madeira, cor::variar(cor::MADEIRA_CLARA, &mut d, 0.16) * 0.85)
    }))
}
