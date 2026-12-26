//! Ferramentas desta oficina: o que a Forja ainda não tem e mais de um lugar daqui usa.
//! As peças compridas (`prancha`, `lenha`) nascem deitadas em X com o topo em +Y; `deitar` as leva.
use forja::prelude::*;
use glam::Mat3;

// ---------- montagem ----------

/// Leva uma peça comprida em X para o vão de `a` até `b`, com o topo virado para `cima`.
pub fn deitar(m: Malha, a: Vec3, b: Vec3, cima: Vec3) -> Malha {
    let x = (b - a).normalize_or(Vec3::X);
    let z = x.cross(cima).normalize_or(Vec3::Z);
    m.girar(Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z))).mover_v((a + b) * 0.5)
}

/// Altura do que estiver por cima em (x, z); 0 se ali só houver chão.
pub fn topo(alvo: &Arvore, x: f32, z: f32) -> f32 {
    alvo.acertar(vec3(x, 50.0, z), Vec3::NEG_Y, 60.0).map_or(0.0, |t| 50.0 - t.t)
}

/// Ponto na fração `t` de uma linha de pontos, para desenhar perfis dentro de `superficie`.
pub fn no_perfil(p: &[Vec3], t: f32) -> Vec3 {
    let k = (t * (p.len() - 1) as f32).clamp(0.0, p.len() as f32 - 1.001);
    p[k as usize].lerp(p[k as usize + 1], k.fract())
}

/// Pele entre anéis de mesma conta de pontos. Os anéis andam em +X e cada um dá a volta passando pelo
/// topo em direção a +Z. As normais ficam para `normais`.
pub fn varrer(aneis: &[Vec<Vec3>], vert: impl Fn(usize, usize, Vec3) -> Vert) -> Malha {
    let n = aneis[0].len();
    let mut m = Malha::nova();
    for (k, a) in aneis.iter().enumerate() {
        m.v.extend(a.iter().enumerate().map(|(j, &p)| Vert { p, ..vert(k, j, p) }));
    }
    for (k, anel) in aneis[..aneis.len() - 1].iter().enumerate() {
        for j in (0..n - 1).filter(|&j| anel[j] != anel[j + 1]) {
            let a = (k * n + j) as u32;
            let n = n as u32;
            m.i.extend([a, a + 1, a + n + 1, a, a + n + 1, a + n]);
        }
    }
    m
}

/// Fecha a ponta de `varrer` com um leque. `frente` = a ponta que olha para +X.
fn tampar(anel: &[Vec3], frente: bool, vert: impl Fn(Vec3) -> Vert) -> Malha {
    let centro = anel.iter().sum::<Vec3>() / anel.len() as f32;
    let mut m = Malha::nova();
    m.v.extend(std::iter::once(&centro).chain(anel).map(|&p| Vert { p, ..vert(p) }));
    for j in (0..anel.len() - 1).filter(|&j| anel[j] != anel[j + 1]) {
        let (a, b) = (j as u32 + 1, j as u32 + 2);
        m.i.extend(if frente { [0, a, b] } else { [0, b, a] });
    }
    m
}

// ---------- madeira ----------

/// Tábua econômica: bordas tortas, quinas gastas, anéis nas pontas, leve empeno. `quebra` > 0 lasca a
/// ponta +X até essa fundura. Fica com um terço dos triângulos da `tabua` da Forja.
pub fn prancha(comp: f32, larg: f32, esp: f32, mat: Mat, c: Vec3, quebra: f32, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let s = semente as u32;
    let c = cor::variar(c, &mut d, 0.10);
    let (h, w) = (esp * 0.5, larg * 0.5);
    let b = (esp * 0.30).min(0.035);
    let passos = ((comp / 0.36).ceil() as usize).clamp(2, 14);
    let faixas = if quebra > 0.0 { 7 } else { ((larg / 0.24).ceil() as usize).clamp(1, 4) };
    let corte = [d.mm(0.09), d.mm(0.09)];
    let ponta = |z: f32, sinal: f32| {
        let farpa = if sinal > 0.0 { quebra * (0.45 + 1.1 * ruido3(vec3(z * 8.0 / larg, 2.0, 0.5), s ^ 3)).clamp(0.0, 1.0) } else { 0.0 };
        sinal * (comp * 0.5 - farpa) + corte[usize::from(sinal > 0.0)] * z
    };
    let borda = |x: f32, lado: f32| w * (1.0 + 0.10 * ruido3(vec3(x * 1.1, lado * 7.0, 0.3), s));
    let anel = |t: f32, recuo: f32, avanco: f32| -> Vec<Vec3> {
        let x = comp * (t - 0.5);
        let (e, f) = (-borda(x, -1.0), borda(x, 1.0));
        let mut p: Vec<(f32, f32)> = (0..=faixas).map(|i| (mistura(e + b, f - b, i as f32 / faixas as f32), h)).collect();
        p.extend([(f, h - b), (f, b - h), (f - b, -h), (e + b, -h), (e, b - h), (e, h - b), (e + b, h)]);
        p.iter().map(|&(z, y)| (z.clamp(e + recuo, f - recuo), y.clamp(recuo - h, h - recuo))).map(|(z, y)| vec3(mistura(ponta(z, -1.0), ponta(z, 1.0), t) + avanco, y, z)).collect()
    };
    let mut aneis = vec![anel(0.0, b, 0.0), anel(0.0, 0.0, b)];
    aneis.extend((1..passos).map(|k| anel(k as f32 / passos as f32, 0.0, 0.0)));
    aneis.extend([anel(1.0, 0.0, -b), anel(1.0, b, 0.0)]);
    // Quanto se andou em volta da seção até cada ponto: é o V da textura.
    let mut volta = vec![0.0];
    for l in aneis[passos / 2 + 1].windows(2) {
        volta.push(volta[volta.len() - 1] + l[0].distance(l[1]));
    }
    let o = vec2(d.f() * 9.0, d.f() * 9.0);
    let pele = varrer(&aneis, |_, j, p| {
        let gasto = if j == 0 || (j >= faixas && j != faixas + 3 && j != faixas + 4) { 1.16 } else { 1.0 };
        let mancha = 1.0 + 0.16 * ruido3(vec3(p.x * 1.1, p.z * 5.0, 4.0), s ^ 7);
        Vert { uv: vec2(p.x, volta[j]) + o, mat, cor: c * gasto * mancha, ..Default::default() }
    });
    let topo_serrado = |p: Vec3| Vert { uv: vec2(p.z / larg * 0.7 + 0.5, p.y / larg * 0.7 + 0.30), mat: Mat::Corte, cor: c * 1.12, ..Default::default() };
    let (arco, giro) = (d.mm(0.016) * comp, d.mm(3.0));
    pele.com(tampar(&aneis[0], false, topo_serrado))
        .com(tampar(aneis.last().unwrap(), true, topo_serrado))
        .normais(50.0)
        .deformar(|p| p + Vec3::Y * arco * ((p.x / comp).powi(2) * 4.0 - 0.33))
        .torcer(Vec3::X, giro)
}

/// Lenha: rolo inteiro (`abre` = 360) ou rachado em cunha com a casca para cima e o miolo na origem.
pub fn lenha(comp: f32, r: f32, abre: f32, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let s = semente as u32;
    // Tora grossa ganha mais lados: o corte fica virado para quem olha.
    let lados = ((abre.to_radians() * r / 0.075).round() as usize).clamp(if abre > 359.0 { 8 } else { 3 }, 16);
    let arco = |i: usize| {
        let a = (90.0 + abre * (0.5 - i as f32 / lados as f32)).to_radians();
        Vec2::from_angle(a) * r * (1.0 + 0.10 * ruido3(vec3(a.cos() * 1.3, a.sin() * 1.3, 5.0), s))
    };
    let mut sec: Vec<Vec2> = (0..=lados).map(arco).collect();
    if abre < 359.0 {
        // Faces rachadas: a aresta se repete para a casca acabar em quina viva.
        let meio = |q: Vec2| q * 0.5 + q.perp() * d.clone().mm(0.10);
        sec.extend([sec[lados], meio(sec[lados]), Vec2::ZERO, meio(sec[0]), sec[0]]);
    }
    let passos = ((comp / 0.32).ceil() as usize).clamp(2, 8);
    let g = sec.iter().sum::<Vec2>() / sec.len() as f32;
    let b = r * 0.09;
    let torto = [d.mm(0.12), d.mm(0.12)];
    let anel = |x: f32, k: f32| -> Vec<Vec3> {
        let ponta = torto[usize::from(x > 0.0)] * (x.abs() / comp * 2.0).powi(4);
        sec.iter().map(|q| g + (*q - g) * k).map(|q| vec3(x + ponta * q.y, q.y, q.x)).collect()
    };
    let l = comp * 0.5;
    let mut aneis = vec![anel(-l, 1.0 - b / r), anel(b - l, 1.0)];
    aneis.extend((1..passos).map(|k| anel(comp * (k as f32 / passos as f32 - 0.5), 1.0 + d.mm(0.05))));
    aneis.extend([anel(l - b, 1.0), anel(l, 1.0 - b / r)]);
    let casca = cor::variar(cor::CASCA, &mut d, 0.16);
    let cerne = cor::variar(cor::MADEIRA_CLARA, &mut d, 0.10);
    let o = vec2(d.f() * 9.0, d.f() * 9.0);
    let pele = varrer(&aneis, |_, j, p| {
        let (mat, c, v) = if j <= lados { (Mat::Casca, casca, j as f32 * abre.to_radians() * r / lados as f32) } else { (Mat::Madeira, cerne, vec2(p.z, p.y).length()) };
        Vert { uv: vec2(p.x, v) + o, mat, cor: c, ..Default::default() }
    });
    let giro = Vec2::from_angle(d.f() * TAU);
    let serrado = |p: Vec3| Vert { uv: vec2(p.z, p.y).rotate(giro) / (2.14 * r) + 0.5, mat: Mat::Corte, cor: cerne * 1.08, ..Default::default() };
    let m = pele.com(tampar(&aneis[0], false, serrado)).com(tampar(aneis.last().unwrap(), true, serrado)).normais(52.0);
    m.tremer(r * 0.10, 0.7 / r, s)
}

// ---------- corda e pano ----------

/// Barbante de uma perna só, para amarra e corda fina. Volta fechada não leva ponta.
pub fn barbante(p: &[Vec3], r: f32, c: Vec3) -> Malha {
    let ponta = if p[0].distance(p[p.len() - 1]) < r { Ponta::Aberta } else { Ponta::Redonda };
    tubo(p, |_| r, 5, ponta).pintar(Mat::Corda, c)
}

/// Amarra cruzada de duas varas encostadas: `p` = onde se tocam, `e1` e `e2` = para onde correm.
pub fn cruzada(p: Vec3, e1: Vec3, e2: Vec3, r: f32, g: f32, c: Vec3, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let fora = e1.cross(e2).normalize_or(Vec3::Y);
    juntar([(1.0, -0.9), (1.0, 0.9), (-1.0, 0.0)].map(|(lado, passo)| {
        let u = (e1 + e2 * lado).normalize();
        let o = p + u.cross(fora) * (passo * g + d.mm(g * 0.3));
        // Volta achatada: justa por fora das varas, folgada na diagonal.
        let laco: Vec<Vec3> = (0..=12)
            .map(|k| Vec2::from_angle(TAU * k as f32 / 12.0))
            .map(|q| o + fora * q.x.signum() * q.x.abs().powf(0.7) * (r * 2.0 + g * 0.6) + u * q.y.signum() * q.y.abs().powf(0.7) * r * 1.42)
            .collect();
        barbante(&laco, g, c)
    }))
}

/// Voltas de corda justas em torno do eixo Y, um pouco inclinadas.
pub fn voltas(r: f32, n: usize, g: f32, c: Vec3, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let (ix, iz) = (d.mm(0.14), d.mm(0.14));
    let alto = n as f32 * g * 1.8;
    superficie(12, n * 3, |u, v| {
        let (sn, cs) = (-u * TAU).sin_cos();
        let q = r + g * (1.75 * (PI * v * n as f32).sin().abs() - 0.15);
        vec3(q * cs, (v - 0.5) * alto + (cs * ix + sn * iz) * r, q * sn)
    })
    .pintar(Mat::Corda, c)
}

/// Saco de pano amarrado, em pé no chão: `r` = raio da barriga, `h` = altura até as orelhas.
pub fn saco(r: f32, h: f32, mat: Mat, c: Vec3, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let s = semente as u32;
    let perfil = [(0.02, 0.0), (0.70, 0.0), (0.97, 0.12), (1.0, 0.36), (0.80, 0.60), (0.40, 0.76), (0.20, 0.82), (0.27, 0.90), (0.42, 1.0), (0.30, 0.985), (0.03, 0.88)];
    let p = curva(&perfil.map(|(x, y)| vec3(x * r, y * h, 0.0)), 15);
    let (fase, pende, achata) = (d.f() * TAU, d.disco(r * 0.30), d.entre(0.86, 1.0));
    let pano = superficie(16, 14, |u, v| {
        let q = no_perfil(&p, v);
        let a = -u * TAU;
        let t = q.y / h;
        // Pregas que nascem na barriga e fecham na amarra.
        let prega = 1.0 + 0.24 * degrau(0.45, 0.80, t) * (a * 5.0 + fase + (a * 2.0).sin()).cos();
        let bojo = 1.0 + 0.14 * ruido3(vec3(a.cos() * 1.1, t * 1.6, a.sin() * 1.1), s) * degrau(0.0, 0.15, t);
        let sobe = degrau(0.3, 1.0, t);
        vec3(q.x * a.cos() * prega * bojo + pende.x * sobe, q.y, q.x * a.sin() * prega * bojo * achata + pende.y * sobe)
    })
    .escala_uv(1.7, 1.7)
    .pintar(mat, cor::variar(c, &mut d, 0.08))
    .tingir(|v| Vec3::splat(0.74 + 0.26 * degrau(0.0, h * 0.45, v.p.y)));
    let gola = degrau(0.3, 1.0, 0.82);
    pano.com(voltas(r * 0.25, 2, r * 0.055, cor::LINHA, semente).mover(pende.x * gola, h * 0.82, pende.y * gola))
}

// ---------- pintura, metal e natureza ----------

/// Dedal de boca para cima, 0,425 de altura, com as covinhas em carreiras desencontradas.
pub fn dedal() -> Malha {
    let perfil = [(0.01, 0.0), (0.11, 0.0), (0.160, 0.035), (0.178, 0.10), (0.187, 0.17), (0.195, 0.24), (0.203, 0.31), (0.208, 0.36), (0.236, 0.375), (0.240, 0.41), (0.215, 0.425), (0.198, 0.40), (0.190, 0.33)].map(|(r, y)| vec3(r, y, 0.0));
    let corpo = superficie(20, perfil.len() - 1, |u, v| {
        let (a, q) = (-u * TAU, no_perfil(&perfil, v));
        vec3(q.x * a.cos(), q.y, q.x * a.sin())
    })
    .normais(48.0)
    .pintar(Mat::Metal, cor::hex(0xECE9DE));
    let covas = (0..56).map(|k| {
        let (linha, y) = (k / 14, 0.115 + 0.062 * (k / 14) as f32);
        let r = mistura(0.180, 0.206, (y - 0.10) / 0.24) + 0.003;
        pintura(&contorno(6, |_| 0.019), Mat::Metal, cor::hex(0x6E6A60)).mover(0.0, y, r).girar_y((k as f32 + 0.5 * (linha % 2) as f32) * 360.0 / 14.0)
    });
    corpo.com(juntar(covas))
}

/// Cabeça de prego olhando para +Y. Um quarto dos triângulos do `prego` da Forja.
pub fn cabeca_de_prego(r: f32) -> Malha {
    torno(&[vec2(r, -r * 0.5), vec2(r * 0.92, r * 0.25), vec2(0.0, r * 0.5)], 7, 40.0).pintar(Mat::Ferrugem, cor::FERRO)
}

/// Tinta chapada no plano XY olhando para +Z, para pôr um fio acima de uma tábua. Contorno anti-horário.
pub fn pintura(contorno: &[Vec2], mat: Mat, c: Vec3) -> Malha {
    let (p, t) = triangular(contorno, &[]);
    let v = p.iter().map(|p| Vert { p: p.extend(0.0), n: Vec3::Z, uv: *p, mat, cor: c, ..Default::default() }).collect();
    Malha { v, i: t.iter().flatten().map(|&k| k as u32).collect() }
}

/// Cogumelo de carimbo no plano XY, 1 u de altura: pé, chapéu e, se pedido, pintas.
pub fn cogumelo_pintado(chapeu: Vec3, pe: Vec3, pintas: Option<Vec3>) -> Malha {
    let p = |l: &[(f32, f32)], r: f32| arredondar(&l.iter().map(|&(x, y)| vec2(x, y)).collect::<Vec<_>>(), r, 4, true);
    let haste = p(&[(-0.17, -0.48), (0.19, -0.46), (0.11, 0.06), (-0.10, 0.06)], 0.10);
    let copa = p(&[(-0.47, 0.02), (0.46, 0.05), (0.40, 0.33), (0.05, 0.52), (-0.36, 0.36)], 0.22);
    let mut m = pintura(&haste, Mat::Papel, pe).com(pintura(&copa, Mat::Papel, chapeu).mover(0.0, 0.0, 0.004));
    if let Some(c) = pintas {
        for (x, y, r) in [(-0.22, 0.17, 0.075), (0.06, 0.32, 0.085), (0.27, 0.17, 0.06), (0.03, 0.11, 0.045)] {
            m.somar(pintura(&contorno(9, |a| r * (1.0 + 0.14 * (a * 2.0).sin())), Mat::Papel, c).mover(x, y, 0.008));
        }
    }
    m
}

/// Seixo achatado, meio enterrado em y = 0.
pub fn seixo(r: f32, c: Vec3, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let (x, y, z) = (d.entre(0.85, 1.2), d.entre(0.55, 0.8), d.entre(0.75, 1.0));
    esfera(r, 3)
        .deformar(|p| p * (1.0 + 0.30 * ruido3(p * 1.1 / r, semente as u32)))
        .escalar(x, y, z)
        .girar_y(d.f() * 360.0)
        .mover(0.0, r * y * 0.55, 0.0)
        .pintar(Mat::Pedra, cor::variar(c, &mut d, 0.14))
        .triplanar()
}

/// Mancha de musgo deitada em `p`, olhando para `n`: rente, de borda irregular. Bola de musgo vira alface.
pub fn musgo(p: Vec3, n: Vec3, r: f32, semente: u64) -> Malha {
    let s = semente as u32;
    let alto = r * Dado::novo(semente).entre(0.17, 0.25);
    superficie(16, 4, |u, v| {
        let a = -u * TAU;
        let q = (1.0 - v).max(0.02) * r * 1.15 * (1.0 + 0.6 * ruido3(vec3(a.cos(), a.sin(), 0.4 * v) * 1.5, s));
        let (x, z) = (q * a.cos(), q * a.sin());
        vec3(x, alto * (1.0 - (1.0 - v).powi(3)) * (0.85 + 0.6 * ruido3(vec3(x, 0.0, z) * 2.6 / r, s + 1)) - r * 0.06, z)
    })
    .cada(|v| {
        let fofo = degrau(-0.06 * r, alto * 0.9, v.p.y);
        (v.cor, v.mat) = (verde_musgo(v.p + p, 1.0 - fofo) * (0.60 + 0.38 * fofo), Mat::Musgo);
    })
    .triplanar()
    .apontar_y(n)
    .mover_v(p)
}
