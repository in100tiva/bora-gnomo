//! Ferramentas que as moradias dividem: parede onde se encosta detalhe, linha grossa, remendo moldado.
use forja::prelude::*;

/// Superfície pronta onde se encostam costura, remendo, janela e prego.
pub struct Parede {
    malha: Malha,
    arv: Arvore,
}

impl Parede {
    pub fn nova(malha: &Malha) -> Self {
        Parede { arv: Arvore::nova(malha), malha: malha.clone() }
    }
    /// Ponto e normal onde o raio que sai de `o` na direção `d` encosta. Errar a parede é erro de quem chama.
    pub fn tocar(&self, o: Vec3, d: Vec3) -> (Vec3, Vec3) {
        let d = d.normalize();
        let t = self.arv.acertar(o, d, 30.0).unwrap_or_else(|| panic!("o raio de {o} para {d} passou longe da parede"));
        let v = [0, 1, 2].map(|k| self.malha.v[self.malha.i[t.tri as usize * 3 + k] as usize].n);
        (o + d * t.t, (v[0] * (1.0 - t.u - t.v) + v[1] * t.u + v[2] * t.v).normalize())
    }
}

/// Linha pousada numa parede: ponto e normal de cada passo.
pub type Trilho = Vec<(Vec3, Vec3)>;

/// Ponto e normal a `s` unidades do começo do trilho.
fn no_trilho(t: &[(Vec3, Vec3)], s: f32) -> (Vec3, Vec3) {
    let mut falta = s.max(0.0);
    for w in t.windows(2) {
        let l = w[0].0.distance(w[1].0);
        if falta <= l {
            let f = falta / l.max(1e-6);
            return (w[0].0.lerp(w[1].0, f), w[0].1.lerp(w[1].1, f).normalize_or(w[0].1));
        }
        falta -= l;
    }
    t[t.len() - 1]
}

/// Um ponto de linha grossa pousado no trilho, com as pontas enfiadas no material.
fn ponto_em(t: &[(Vec3, Vec3)], s0: f32, s1: f32, r: f32) -> Malha {
    let p: Vec<Vec3> = [-1.0, 0.65, 0.95, 0.65, -1.0]
        .iter()
        .enumerate()
        .map(|(k, h)| {
            let (p, n) = no_trilho(t, mistura(s0, s1, k as f32 / 4.0));
            p + n * r * h
        })
        .collect();
    tubo(&p, |t| r * (0.62 + 0.38 * (t * PI).sin()), if r > 0.031 { 5 } else { 4 }, Ponta::Aberta)
}

/// Pesponto ao longo de um trilho: pontos de 65% do passo, com tamanho um pouco desigual.
pub fn pesponto(t: &[(Vec3, Vec3)], passo: f32, r: f32, c: Vec3, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let l: f32 = t.windows(2).map(|w| w[0].0.distance(w[1].0)).sum();
    let n = (l / passo).round().max(1.0);
    juntar((0..n as usize).map(|k| {
        let meio = (k as f32 + 0.5 + d.mm(0.06)) * l / n;
        let m = l / n * d.entre(0.29, 0.36);
        ponto_em(t, meio - m, meio + m, r * d.entre(0.9, 1.1))
    }))
    .pintar(Mat::Corda, c)
}

/// Fita chata de quinas redondas. `lado` é o vetor da meia largura; `e` a meia espessura.
pub fn fita(caminho: &[Vec3], lado: Vec3, e: f32) -> Malha {
    let n = caminho.len() - 1;
    superficie(n, 8, |u, v| {
        let x = u * n as f32;
        let i = (x as usize).min(n - 1);
        let (c, t) = (caminho[i].lerp(caminho[i + 1], x - i as f32), caminho[(i + 2).min(n)] - caminho[i.saturating_sub(1)]);
        let (s, k) = (v * TAU).sin_cos();
        let chato = |x: f32| x.signum() * x.abs().powf(0.45);
        c + lado * chato(k) + lado.cross(t).normalize_or(Vec3::Y) * e * chato(s)
    })
    .normais(60.0)
}

/// Dá espessura a uma folha: `f` por cima e por baixo, fechada nas quatro beiras. `e` é a meia espessura.
pub fn grosso(nu: usize, nv: usize, e: f32, f: impl Fn(f32, f32) -> Vec3) -> Malha {
    let h = 0.01;
    superficie(nu, nv * 2, |u, w| {
        let (v, lado) = if w <= 0.5 { (w * 2.0, 1.0) } else { (2.0 - w * 2.0, -1.0) };
        let n = (f(u + h, v) - f(u - h, v)).cross(f(u, v + h) - f(u, v - h)).normalize_or(Vec3::Y);
        let borda = (u * 2.0 - 1.0).abs().max((v * 2.0 - 1.0).abs());
        f(u, v) + n * lado * e * (1.0 - borda.powi(12))
    })
    .normais(75.0)
}

/// Palito de fósforo de `a` até `b`, com a cabeça em `b`.
pub fn fosforo(a: Vec3, b: Vec3, queimado: bool) -> Malha {
    let l = a.distance(b);
    let (pau, cabeca) = if queimado { (cor::hex(0x9C8058), cor::hex(0x3A3230)) } else { (cor::hex(0xD9BC88), cor::FELTRO_VERMELHO) };
    let corpo = caixa(0.072, l, 0.072, 0.0118).mover(0.0, l * 0.5, 0.0).pintar(Mat::Madeira, pau).tingir(move |v| if queimado && v.p.y > l * 0.6 { Vec3::splat(0.35) } else { Vec3::ONE });
    corpo.com(elipsoide(0.066, 0.10, 0.066, 3).mover(0.0, l, 0.0).pintar(Mat::Barro, cabeca)).apontar_y(b - a).mover_v(a)
}

/// Fresta escura entre tábuas em pé, de frente para Z: nos lados não há tinta, só madeira na sombra.
/// Pintados como a face, eles viravam listras claras com o lampião de lado.
pub fn escurecer_frestas(tabuas: Malha) -> Malha {
    tabuas.cada(|v| {
        if v.n.x.abs() > 0.7 {
            (v.mat, v.cor) = (Mat::Madeira, cor::hex(0x2B211A));
        }
    })
}

/// Disco chato de poucos triângulos no plano XY, de frente para +Z, com o meio um fio mais alto.
pub fn rodela(r: f32, lados: usize) -> Malha {
    let mut m = Malha::nova();
    m.v.push(Vert { p: Vec3::Z * r * 0.04, n: Vec3::Z, uv: Vec2::splat(0.5), ..Default::default() });
    for k in 0..=lados {
        let q = Vec2::from_angle(TAU * k as f32 / lados as f32);
        m.v.push(Vert { p: (q * r).extend(0.0), n: Vec3::Z, uv: q * 0.45 + 0.5, ..Default::default() });
    }
    m.i = (1..=lados as u32).flat_map(|k| [0, k, k + 1]).collect();
    m
}

/// Voltas de barbante em torno de um pau em pé de raio `r`, leves: seis lados por volta.
pub fn amarrado(r: f32, voltas: usize, g: f32, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    juntar((0..voltas).map(|k| {
        let (ix, iz) = (d.mm(0.16), d.mm(0.16));
        let y = (k as f32 - (voltas - 1) as f32 * 0.5) * g * 1.7;
        let p: Vec<Vec3> = circulo(r + g * 0.5, 11).iter().map(|q| vec3(q.x, y + q.x * ix + q.z * iz, q.z)).collect();
        tubo(&p, |_| g, 5, Ponta::Aberta)
    }))
    .pintar(Mat::Corda, cor::LINHO)
}

/// Janela redonda no plano XY olhando para +Z: aro, cruzeta e vidro que acende.
pub fn janelinha(r: f32, m: Mat, c: Vec3, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let aro = rosca(r, r * 0.19, 22, 7).girar_x(90.0).escalar(1.0, 1.0, 0.85).pintar(m, c);
    let vidro = rodela(r * 0.97, 20).mover(0.0, 0.0, r * 0.05).pintar(Mat::Cera, cor::hex(0xFFE3A2)).brilhar(1.0);
    let barra = |g: f32, z: f32| caixa(r * 1.95, r * 0.15, r * 0.13, 0.011).girar_z(g).mover(0.0, 0.0, z).pintar(m, c * 0.9);
    let (a, b) = (d.mm(4.0), 90.0 + d.mm(4.0));
    juntar([aro, vidro, barra(a, r * 0.10), barra(b, r * 0.13)])
}

/// Depois de `acabar`: tira a sombra de contato dos vidros. O canto do aro os deixava com cor de
/// madeira de dia, quando eles não brilham.
pub fn clarear_vidros(mut m: Modelo) -> Modelo {
    m.malha.v.iter_mut().filter(|v| v.brilho > 0.0).for_each(|v| v.ao = 1.0);
    m
}

/// Tufo de musgo: almofada torta de base chata, apoiada na origem.
pub fn tufo(r: f32, sorte: f32) -> Malha {
    let mut d = Dado::novo((sorte * 1e6) as u64);
    let s = d.u();
    elipsoide(r, r * d.entre(0.34, 0.48), r * d.entre(0.75, 1.0), if r > 0.14 { 3 } else { 2 })
        .deformar(|p| p + ruido_vec(p * 1.4 / r, s) * r * 0.18)
        .girar_y(d.f() * 360.0)
        .pintar(Mat::Musgo, cor::variar(cor::hex(0x4A5430), &mut d, 0.20))
        .triplanar()
}

/// Dedal de costura de boca para baixo, com as fileiras de covinhas. Boca em y = 0.
pub fn dedal(r: f32, alt: f32, c: Vec3) -> Malha {
    let p = [(0.88, 0.02), (1.0, 0.0), (1.06, 0.04), (1.0, 0.10), (0.97, 0.12), (0.86, 0.72), (0.76, 0.90), (0.52, 0.99), (0.0, 1.03)].map(|(x, y)| vec2(x * r, y * alt));
    let corpo = torno(&p, 18, 50.0).pintar(Mat::Metal, c);
    let dentro = torno(&[vec2(r * 0.88, alt * 0.02), vec2(r * 0.70, alt * 0.85), vec2(0.0, alt * 0.88)], 12, 50.0).virar().pintar(Mat::Metal, c * 0.35);
    let mut m = corpo.com(dentro);
    for (f, y) in [0.26, 0.42, 0.58, 0.74].into_iter().enumerate() {
        let x = mistura(0.97, 0.86, (y - 0.12) / 0.60);
        for k in 0..11 {
            let a = TAU * (k as f32 + 0.5 * (f % 2) as f32) / 11.0;
            let n = vec3(a.cos(), 0.18, a.sin()).normalize();
            m.somar(rodela(0.026, 5).girar(olhar(n, Vec3::Y)).mover_v(vec3(a.cos() * x * r, y * alt, a.sin() * x * r) + n * 0.003).pintar(Mat::Metal, c * 0.42));
        }
    }
    m
}

/// Remendo de pano moldado na parede. `o` e `d` dizem de onde e para onde se olha; `cima` põe o pano
/// em pé. A costura atravessa a borda.
pub struct Remendo {
    pub larg: f32,
    pub alt: f32,
    pub mat: Mat,
    pub cor: Vec3,
    pub linha: Vec3,
    pub semente: u64,
}

impl Remendo {
    pub fn em(&self, parede: &Parede, o: Vec3, d: Vec3, cima: Vec3) -> Malha {
        let mut dado = Dado::novo(self.semente);
        let (centro, n) = parede.tocar(o, d);
        let q = olhar(n, cima);
        let (ex, ey) = (q * Vec3::X, q * Vec3::Y);
        let tortos = [dado.mm(0.10), dado.mm(0.10), dado.mm(0.10), dado.mm(0.10)];
        // Quadrado de cantos redondos, com cada lado cortado a olho.
        let forma = |u: f32, v: f32| {
            let (x, y) = (u * (1.0 - v * v * 0.22).sqrt(), v * (1.0 - u * u * 0.22).sqrt());
            vec2(x * (1.0 + tortos[0] * y + tortos[1] * x), y * (1.0 + tortos[2] * x + tortos[3] * y)) * vec2(self.larg, self.alt) * 0.5
        };
        let pousar = |q: Vec2, h: f32| {
            let (p, nn) = parede.tocar(centro + ex * q.x + ey * q.y + n * 0.8, -n);
            (p + nn * h, nn)
        };
        let esp = 0.05;
        let (nu, nv) = (8, 7);
        let s = self.semente as u32;
        let pano = superficie(nu, nv, |u, v| {
            let (u, v) = (u * 2.0 - 1.0, v * 2.0 - 1.0);
            let borda = u.abs().max(v.abs());
            let q = forma(u, v);
            let h = if borda > 0.999 { -0.02 } else { esp + ruido3(q.extend(0.0) * 4.0, s) * 0.02 };
            // A penúltima volta fica quase na borda, para o canto do pano sair redondo.
            let abre = if borda > 0.999 { 1.02 } else { 1.0 + 0.22 * degrau(0.5, 0.75, borda) };
            pousar(q * abre, h).0
        })
        .normais(70.0)
        .cada(|v| {
            let d = v.p - centro;
            v.uv = vec2(d.dot(ex), d.dot(ey));
        })
        .pintar(self.mat, self.cor);
        let volta: Vec<Vec2> = (0..=48)
            .map(|k| {
                let a = TAU * k as f32 / 48.0;
                let e = Vec2::from_angle(a);
                let e = e / e.abs().max_element();
                forma(e.x, e.y)
            })
            .collect();
        let volta: Vec<Vec3> = volta.iter().map(|p| p.extend(0.0)).collect();
        let n_pontos = (comprimento(&volta) / 0.23).round() as usize;
        let p = reamostrar(&volta, n_pontos + 1);
        let linhas = juntar((0..n_pontos).map(|k| {
            let c = p[k].truncate();
            let fora = c.normalize_or(Vec2::X).rotate(Vec2::from_angle(dado.mm(0.3)));
            let (dentro, sai) = (dado.entre(0.07, 0.11), dado.entre(0.06, 0.10));
            let t: Trilho = [(-dentro, esp), (0.0, esp * 1.1), (sai, 0.01)].iter().map(|&(e, h)| pousar(c + fora * e, h)).collect();
            ponto_em(&t, 0.0, dentro + sai + esp, 0.026)
        }))
        .pintar(Mat::Corda, self.linha);
        pano.com(linhas)
    }
}

/// Valor em `x` de uma curva suave que passa pelas chaves (posição, valor), em ordem crescente.
pub fn chaves(x: f32, k: &[(f32, f32)]) -> f32 {
    let n = k.len();
    if x <= k[0].0 {
        return k[0].1;
    }
    if x >= k[n - 1].0 {
        return k[n - 1].1;
    }
    let i = k.partition_point(|c| c.0 <= x) - 1;
    let rampa = |i: usize| {
        let (a, b) = (k[i.saturating_sub(1)], k[(i + 1).min(n - 1)]);
        (b.1 - a.1) / (b.0 - a.0)
    };
    let (a, b) = (k[i], k[i + 1]);
    let l = b.0 - a.0;
    let t = (x - a.0) / l;
    let (t2, t3) = (t * t, t * t * t);
    a.1 * (2.0 * t3 - 3.0 * t2 + 1.0) + b.1 * (3.0 * t2 - 2.0 * t3) + (rampa(i) * (t3 - 2.0 * t2 + t) + rampa(i + 1) * (t3 - t2)) * l
}
