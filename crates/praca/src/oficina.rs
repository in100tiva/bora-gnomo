//! Miudezas de bancada que mais de uma peça usa: tinta, barbante, palito, vela, almofada e musgo.
use forja::prelude::*;
use std::sync::Arc;

// ---------- tinta e pontos ----------

/// Pincelada: fita sem espessura no plano XY, olhando para +Z.
pub fn traco(linha: &[Vec2], larg: f32) -> Malha {
    let n = linha.len();
    let mut m = Malha::nova();
    for k in 0..n {
        let antes = (linha[k] - linha[k.saturating_sub(1)]).normalize_or_zero();
        let depois = (linha[(k + 1).min(n - 1)] - linha[k]).normalize_or_zero();
        let lado = (antes + depois).normalize_or(Vec2::X).perp();
        // No canto a fita alarga, para os dois lados continuarem paralelos.
        let canto = lado.dot(antes.perp() + depois.perp()) / (antes.length() + depois.length()).max(1.0);
        for s in [1.0, -1.0] {
            let p = linha[k] + lado * (s * larg * 0.5 / canto.max(0.5));
            m.v.push(Vert { p: p.extend(0.0), n: Vec3::Z, uv: p, ..Default::default() });
        }
    }
    for a in (0..n as u32 - 1).map(|k| k * 2) {
        m.i.extend([a, a + 1, a + 3, a, a + 3, a + 2]);
    }
    m
}

/// Bolinha chapada no plano XY, olhando para +Z.
pub fn pinta(r: f32, lados: usize) -> Malha {
    mancha(&contorno(lados, |_| r))
}

/// Mancha chapada de contorno livre (sentido anti-horário), no plano XY, olhando para +Z.
pub fn mancha(borda: &[Vec2]) -> Malha {
    let (pts, tri) = triangular(borda, &[]);
    Malha { v: pts.iter().map(|p| Vert { p: p.extend(0.0), n: Vec3::Z, uv: *p, ..Default::default() }).collect(), i: tri.iter().flatten().map(|k| *k as u32).collect() }
}

/// Arco de círculo em graus, do ângulo `a` ao `b`, em `n` trechos.
pub fn arco(c: Vec2, r: Vec2, a: f32, b: f32, n: usize) -> Vec<Vec2> {
    (0..=n).map(|k| c + Vec2::from_angle((a + (b - a) * k as f32 / n as f32).to_radians()) * r).collect()
}

/// Algarismo de régua escolar, com altura 1 e o meio em x = 0. Cada um sai em uma pincelada só.
pub fn algarismo(d: usize, larg: f32) -> Malha {
    let l: Vec<Vec2> = match d {
        0 => arco(vec2(0.0, 0.5), vec2(0.27, 0.46), 90.0, 450.0, 12),
        1 => vec![vec2(-0.17, 0.76), vec2(0.05, 0.96), vec2(0.05, 0.04)],
        2 => [arco(vec2(0.0, 0.70), vec2(0.26, 0.26), 165.0, -35.0, 6), vec![vec2(-0.27, 0.04), vec2(0.29, 0.04)]].concat(),
        3 => [vec![vec2(-0.23, 0.94), vec2(0.22, 0.94), vec2(-0.05, 0.58)], arco(vec2(-0.02, 0.31), vec2(0.28, 0.27), 72.0, -150.0, 7)].concat(),
        4 => vec![vec2(0.12, 0.04), vec2(0.12, 0.96), vec2(-0.28, 0.32), vec2(0.30, 0.32)],
        5 => [vec![vec2(0.25, 0.94), vec2(-0.20, 0.94), vec2(-0.24, 0.54)], arco(vec2(-0.02, 0.32), vec2(0.28, 0.28), 110.0, -150.0, 7)].concat(),
        6 => [vec![vec2(0.16, 0.95), vec2(-0.12, 0.66)], arco(vec2(0.0, 0.30), vec2(0.27, 0.26), 160.0, 520.0, 10)].concat(),
        7 => vec![vec2(-0.27, 0.94), vec2(0.27, 0.94), vec2(-0.06, 0.04)],
        8 => [arco(vec2(0.0, 0.74), vec2(0.21, 0.21), -90.0, 270.0, 9), arco(vec2(0.0, 0.28), vec2(0.27, 0.25), 54.0, -270.0, 9)].concat(),
        _ => [arco(vec2(0.0, 0.69), vec2(0.27, 0.26), -20.0, 340.0, 10), vec![vec2(0.10, 0.30), vec2(-0.12, 0.05)]].concat(),
    };
    traco(&l, larg)
}

/// Número inteiro centrado em x = 0, com altura `alt`.
pub fn numero(n: usize, alt: f32, larg: f32) -> Malha {
    let casas: Vec<usize> = n.to_string().bytes().map(|b| (b - b'0') as usize).collect();
    let meio = (casas.len() - 1) as f32 * 0.5;
    juntar(casas.iter().enumerate().map(|(k, d)| algarismo(*d, larg / alt).mover((k as f32 - meio) * 0.72, 0.0, 0.0))).escalar(alt, alt, 1.0)
}

// ---------- barbante e madeira ----------

/// Barbante, arame ou cabo por uma curva suave, em `n` trechos.
pub fn fio(pts: &[Vec3], r: f32, n: usize, lados: usize) -> Malha {
    tubo(&curva(pts, n + 1), |_| r, lados, Ponta::Redonda).pintar(Mat::Corda, cor::LINHO)
}

/// Barbante enrolado em volta do trecho de `a` até `b`, a `r` do eixo.
pub fn enrolado(a: Vec3, b: Vec3, r: f32, voltas: f32, g: f32) -> Malha {
    let (u, v) = (b - a).normalize_or(Vec3::Y).any_orthonormal_pair();
    let n = (voltas * 9.0).ceil() as usize;
    let p: Vec<Vec3> = (0..=n)
        .map(|k| {
            let t = k as f32 / n as f32;
            let (s, c) = (t * voltas * TAU).sin_cos();
            a.lerp(b, t) + (u * c + v * s) * (r + g * 0.6)
        })
        .collect();
    tubo(&p, |_| g, 5, Ponta::Redonda).pintar(Mat::Corda, cor::LINHO)
}

/// Haste quadrada de quinas gastas, em pé em Y a partir de 0. Um terço do preço da `caixa` da Forja.
pub fn haste(g: f32, comp: f32, c: Vec3, semente: u64) -> Malha {
    const Q: f32 = 0.34;
    let secao = [(0.5, -Q), (0.5, Q), (Q, 0.5), (-Q, 0.5), (-0.5, Q), (-0.5, -Q), (-Q, -0.5), (Q, -0.5)].map(|(x, y)| vec2(x, y) * g);
    let n = (comp / 0.22).ceil() as usize;
    let lados = superficie(8, n, |u, v| {
        let s = secao[(8 - (u * 8.0).round() as usize) % 8];
        vec3(s.x, comp * v, s.y)
    });
    let topo = mancha(&secao);
    let mut d = Dado::novo(semente);
    let (tom, uv) = (cor::variar(c, &mut d, 0.12), vec2(d.f(), d.f()) * 3.0);
    let lados = lados.normais(50.0).cada(|v| v.uv = vec2(v.uv.y, v.uv.x) + uv).pintar(Mat::Madeira, tom);
    lados.com(topo.clone().girar_x(-90.0).mover(0.0, comp, 0.0).com(topo.girar_x(90.0)).pintar(Mat::Madeira, tom * 1.1))
}

/// Palito de fósforo de `a` até `b`, com a cabeça em `b`. O queimado fica preto, fino e torto na ponta.
pub fn palito(a: Vec3, b: Vec3, queimado: bool, semente: u64) -> Malha {
    const G: f32 = 0.085;
    let mut d = Dado::novo(semente);
    let l = a.distance(b);
    let (torto, giro) = (vec3(d.mm(0.5), 0.0, d.mm(0.5)), d.f() * 90.0);
    let carvao = cor::hex(0x35302E);
    let madeira = cor::hex(0xD8B684);
    let haste = haste(G * d.entre(0.94, 1.06), l, madeira, semente);
    let cabeca = elipsoide(G * 0.88, G * 1.35, G * 0.88, 3).tremer(0.012, 9.0, semente as u32).mover(0.0, l - G * 0.35, 0.0);
    let m = if queimado {
        let chama = |v: &Vert| Vec3::ONE.lerp(carvao / madeira, degrau(l * 0.52, l * 0.80, v.p.y + ruido3(v.p * 9.0, 3) * 0.12));
        haste.tingir(chama).com(cabeca.escalar(0.82, 1.0, 0.82).pintar(Mat::Barro, carvao)).deformar(|p| {
            let t = degrau(l * 0.55, l, p.y);
            vec3(p.x, p.y - t * 0.05, p.z) * vec3(1.0 - 0.25 * t, 1.0, 1.0 - 0.25 * t) + torto * t * t * 0.28
        })
    } else {
        haste.com(cabeca.pintar(Mat::Barro, cor::variar(cor::hex(0xB8392C), &mut d, 0.12)))
    };
    m.girar_y(giro).apontar_y(b - a).mover_v(a)
}

// ---------- vela ----------

/// Chama miúda de vela, base em y = 0.
pub fn chaminha(h: f32) -> Malha {
    let perfil = [(0.02, 0.0), (0.15, 0.10), (0.21, 0.27), (0.15, 0.54), (0.06, 0.80), (0.0, 1.0)].map(|(x, y)| vec2(x, y) * h);
    torno(&perfil, 8, 90.0)
        .pintar(Mat::Cera, Vec3::ONE)
        .cada(|v| {
            let t = v.p.y / h;
            v.cor = cor::hex(0xFF9A35).lerp(cor::hex(0xFFEBA6), degrau(0.0, 0.25, t) * degrau(0.95, 0.35, t));
        })
        .deformar(|p| p + Vec3::X * (p.y / h).powi(2) * h * 0.12)
        .brilhar(1.0)
}

/// Toco de vela acesa com cera escorrida; base em y = 0. Com `listra`, vira vela de bolo.
pub fn vela(r: f32, h: f32, c: Vec3, listra: Option<Vec3>, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    // Uma faixa por vez, para a listra sair nítida.
    let faixas = 6;
    let corpo = juntar((0..faixas).map(|k| {
        let tom = if k % 2 == 0 { c } else { listra.unwrap_or(c) };
        superficie(2, 6, move |u, v| {
            let a = -((k as f32 + u) / faixas as f32 * TAU + v * if listra.is_some() { 2.4 } else { 0.0 });
            vec3(a.cos() * r, v * h, a.sin() * r)
        })
        .pintar(Mat::Cera, tom)
    }));
    let topo = torno(&[vec2(r * 0.9, h - r * 0.3), vec2(r * 1.06, h - r * 0.12), vec2(r * 0.98, h + r * 0.10), vec2(r * 0.72, h + r * 0.06), vec2(r * 0.45, h - r * 0.10), vec2(0.0, h - r * 0.14)], 12, 70.0).pintar(Mat::Cera, c * 1.05);
    let poca = torno(&[vec2(r * 1.75, 0.0), vec2(r * 1.6, r * 0.20), vec2(r * 1.1, r * 0.34), vec2(r * 0.9, r * 0.5)], 12, 80.0).pintar(Mat::Cera, c);
    let mut m = corpo.com(topo).com(poca.tremer(r * 0.25, 2.0 / r, semente as u32));
    let ini = d.f() * TAU;
    for k in 0..4 {
        let a = ini + k as f32 * 1.7 + d.mm(0.4);
        let fora = vec3(a.cos(), 0.0, a.sin());
        let desce = h * d.entre(0.25, 0.8);
        m.somar(tubo(&[fora * r * 0.9 + Vec3::Y * h, fora * r * 1.04 + Vec3::Y * (h - desce * 0.4), fora * r * 1.06 + Vec3::Y * (h - desce)], |t| r * (0.15 + 0.13 * t), 5, Ponta::Redonda).pintar(Mat::Cera, c * 1.05));
    }
    m.somar(tubo(&[vec3(0.0, h - r * 0.2, 0.0), vec3(r * 0.06, h + r * 0.5, 0.0)], |_| r * 0.13, 5, Ponta::Redonda).pintar(Mat::Corda, cor::hex(0x3A302A)));
    m.com(chaminha(r * 2.3).mover(r * 0.06, h + r * 0.22, 0.0))
}

// ---------- pano ----------

/// Almofada estufada deitada no XZ, com um botão puxando o meio; base em y = 0.
pub fn almofada(x: f32, z: f32, h: f32, m: Mat, c: Vec3, semente: u64) -> Malha {
    let forma = move |a: f32, b: f32, s: f32| {
        let estufa = ((1.0 - a.powi(4)) * (1.0 - b.powi(4))).max(0.0).powf(0.42) - 0.34 * (-(a * a + b * b) * 14.0).exp();
        // As bordas encolhem no meio e as quatro pontas ficam de orelha.
        vec3(a * x * 0.5 * (0.90 + 0.10 * b * b), h * 0.5 * (1.0 + s * estufa), b * z * 0.5 * (0.90 + 0.10 * a * a))
    };
    let cima = superficie(9, 9, |u, v| forma(v * 2.0 - 1.0, u * 2.0 - 1.0, 1.0));
    let baixo = superficie(6, 6, |u, v| forma(u * 2.0 - 1.0, v * 2.0 - 1.0, -0.9));
    let volta: Vec<Vec3> = (0..=28)
        .map(|k| {
            let t = k as f32 / 7.0;
            let s = (t.fract() * 2.0 - 1.0) * 0.98;
            let (a, b) = [(s, -0.98), (0.98, s), (-s, 0.98), (-0.98, -s)][t as usize % 4];
            forma(a, b, 0.0)
        })
        .collect();
    let vivo = tubo(&volta, |_| h * 0.09, 5, Ponta::Aberta).pintar(Mat::Corda, c * 0.72);
    let botao = torno(&[vec2(h * 0.24, 0.0), vec2(h * 0.24, h * 0.07), vec2(h * 0.12, h * 0.11), vec2(0.0, h * 0.10)], 10, 50.0).mover(0.0, h * 0.80, 0.0).pintar(Mat::Louca, cor::LINHA);
    cima.com(baixo).pintar(m, c).com(vivo).com(botao).tremer(h * 0.10, 2.2 / x, semente as u32)
}

// ---------- pedra e musgo ----------

/// Seixo barato (108 triângulos), para encher fresta. Fica apoiado em y = 0, um pouco enterrado.
pub fn seixo(tam: Vec3, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let r = tam * 0.5;
    elipsoide(r.x, r.y, r.z, 3)
        .deformar(|p| p + ruido_vec(p * 1.1 / tam.max_element() + semente as f32 * 3.7, 5) * r.min_element() * 0.55)
        .pintar(Mat::Pedra, cor::variar(cor::PEDRA, &mut d, 0.22))
        .triplanar()
        .assentar()
        .mover(0.0, -tam.y * 0.15, 0.0)
}

/// Pedra gasta: bloco de faces tortas com as quinas roladas. Mais pesada que o `pedra` da Forja, e com
/// lados chatos que encostam na vizinha. Fica apoiada em y = 0, um pouco enterrada.
pub fn calhau(tam: Vec3, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let r = tam * 0.5;
    let m = r.min_element();
    let mut faces: Vec<(Vec3, f32)> = vec![];
    for n in [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y, Vec3::Z, Vec3::NEG_Z] {
        let n = (n + d.vec3(0.26)).normalize();
        faces.push((n, (n * r).length() * d.entre(0.88, 1.0)));
    }
    for _ in 0..7 {
        let n = d.vec3(1.0).normalize_or(Vec3::Y);
        faces.push((n, (n * r).length() * d.entre(0.94, 1.10)));
    }
    let mut b = Barro::novo();
    b.livre(Vec3::ZERO, r.length() * 1.1, move |p| faces.iter().fold(f32::MIN, |a, &(n, o)| smax(a, p.dot(n) - o, m * 0.34)));
    b.amassar(m * 0.07, 1.1 / m, semente as u32);
    let c = (m * 0.17).clamp(0.014, 0.12);
    let tom = cor::variar(cor::PEDRA, &mut d, 0.20);
    b.esculpir(c).simplificar(540, c * 0.7).pintar(Mat::Pedra, tom).tingir(|v| Vec3::splat(0.80 + 0.28 * v.n.y.max(0.0))).assentar().mover(0.0, -tam.y * 0.08, 0.0)
}

/// Máximo suave: corta uma forma com a outra deixando a quina redonda, de largura `k`.
pub fn smax(a: f32, b: f32, k: f32) -> f32 {
    let h = (0.5 + 0.5 * (a - b) / k).clamp(0.0, 1.0);
    b + (a - b) * h + k * h * (1.0 - h)
}

/// Tapete de musgo que veste uma escultura, com `esp` u de altura, onde `falta(ponto)` é negativo.
/// `centro` e `raio` dizem que pedaço da escultura olhar.
pub fn tapete(base: &Arc<Barro>, centro: Vec3, raio: f32, esp: f32, celula: f32, falta: impl Fn(Vec3) -> f32 + Send + Sync + 'static) -> Malha {
    let dono = base.clone();
    let falta = Arc::new(falta);
    let falta_em = falta.clone();
    let mut b = Barro::novo();
    b.livre(centro, raio, move |q| {
        let p = q + centro;
        smax(dono.distancia(p) - esp, falta(p), esp * 1.6)
    });
    b.amassar(esp * 0.5, 3.4, 41);
    // O que fica dentro da pedra ninguém vê.
    let m = b.esculpir(celula).manter(|p| base.distancia(p) > -esp * 0.6);
    m.cada(|v| (v.cor, v.mat) = (verde_musgo(v.p, degrau(-esp * 1.3, 0.0, falta_em(v.p))), Mat::Musgo))
}

/// Onde a escultura é atingida por quem sai de `o` na direção `dir`.
pub fn bate(base: &Barro, o: Vec3, dir: Vec3) -> Vec3 {
    let mut p = o;
    for _ in 0..90 {
        let d = base.distancia(p);
        if d < 0.003 {
            return p;
        }
        p += dir * d * 0.7;
    }
    // Um ponto perdido no infinito faria o `refinar` fatiar triângulo até acabar a memória.
    panic!("o raio que sai de {o} para {dir} passa longe da escultura");
}

/// Madeira que pegou chuva: escurece e acinzenta em placas.
pub fn curtir(m: Malha, forca: f32, semente: u32) -> Malha {
    m.tingir(|v| {
        let k = degrau(-0.15, 0.45, ruido3(v.p * 2.1, semente) + 0.4 * ruido3(v.p * 7.0, semente ^ 1));
        Vec3::ONE.lerp(vec3(0.56, 0.56, 0.57), k * forca)
    })
}

/// Escurece o pé da peça, onde o barro respinga, até a altura `h`.
pub fn sujar_pe(m: Malha, h: f32) -> Malha {
    m.tingir(|v| Vec3::ONE.lerp(vec3(0.60, 0.52, 0.44), degrau(h, h * 0.1, v.p.y + ruido3(v.p * 4.0, 21) * h * 0.5) * 0.85))
}
