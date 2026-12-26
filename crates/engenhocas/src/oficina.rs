//! Oficina: as sobras de gente grande que viram peça de engenhoca e a costura leve, que cabe no
//! orçamento das miudezas.
use forja::prelude::*;

/// Passo final do que não pisa no chão (ícone, ferramenta, carga): é o `acabar` sem o piso em y = 0,
/// que marcaria uma faixa escura no meio da peça.
pub fn acabar_no_ar(mut m: Modelo, aresta: f32, raio: f32) -> Modelo {
    m.malha = m.malha.refinar(aresta).assar_ao(raio, 0.85, false);
    for p in &mut m.partes {
        p.malha = std::mem::take(&mut p.malha).refinar(aresta).assar_ao(raio * 0.6, 0.8, false);
    }
    m
}

// ---------- linha e barbante ----------

/// Arame, haste ou linha por vários pontos, com ponta redonda.
pub fn fio(pts: &[Vec3], r: f32, n: usize, lados: usize, m: Mat, c: Vec3) -> Malha {
    tubo(&curva(pts, n), |_| r, lados, Ponta::Redonda).pintar(m, c)
}

/// Um ponto de costura leve: pontas enterradas no pano, barriga para fora em `n`.
pub fn pontinho(a: Vec3, b: Vec3, n: Vec3, r: f32) -> Malha {
    tubo(&[a - n * r, a.lerp(b, 0.2) + n * r * 0.7, a.lerp(b, 0.8) + n * r * 0.7, b - n * r], |_| r, 5, Ponta::Aberta).mat(Mat::Corda)
}

/// Barbante enrolado em volta de Y, com o meio em y = 0. É um torno só, mais leve que `amarracao`.
pub fn enrolado(r: f32, voltas: usize, g: f32, lados: usize, c: Vec3) -> Malha {
    let y0 = -(voltas as f32) * g;
    let mut p = vec![vec2(r * 0.85, y0)];
    for k in 0..voltas {
        let y = y0 + k as f32 * g * 2.0;
        p.extend([(0.25, 0.2), (1.0, 1.0), (0.25, 1.8)].map(|(fora, sobe)| vec2(r + g * fora, y + g * sobe)));
    }
    p.push(vec2(r * 0.85, -y0));
    torno(&p, lados, 75.0).trocar_uv().pintar(Mat::Corda, c)
}

/// Caminho fechado que abraça a peça no plano z = `z`, como barbante esticado a `folga` u dela.
pub fn cinta(m: &Malha, z: f32, faixa: f32, folga: f32, n: usize) -> Vec<Vec3> {
    let mut p: Vec<Vec2> = m.v.iter().filter(|v| (v.p.z - z).abs() < faixa).map(|v| v.p.truncate()).collect();
    p.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    // Casco convexo: metade de baixo da esquerda para a direita, metade de cima na volta.
    let metade = |l: &mut dyn Iterator<Item = &Vec2>| {
        let mut h: Vec<Vec2> = vec![];
        for &q in l {
            while h.len() > 1 && (h[h.len() - 1] - h[h.len() - 2]).perp_dot(q - h[h.len() - 1]) <= 0.0 {
                h.pop();
            }
            h.push(q);
        }
        h.pop();
        h
    };
    let mut casco = metade(&mut p.iter());
    casco.extend(metade(&mut p.iter().rev()));
    let meio = casco.iter().sum::<Vec2>() / casco.len() as f32;
    let mut volta: Vec<Vec3> = casco.iter().map(|q| (*q + (*q - meio).normalize_or_zero() * folga).extend(z)).collect();
    volta.push(volta[0]);
    reamostrar(&volta, n + 1)
}

/// Amarração em xis por cima de um cruzamento, vista de +Y. `meia` vai do meio aos cantos em x e z,
/// e a linha desce `alt` pelos lados.
pub fn xis(meia: Vec2, alt: f32, g: f32, c: Vec3) -> Malha {
    let lado = vec3(meia.y, 0.0, meia.x).normalize() * g;
    let volta = |s: f32, k: f32| {
        let q = |x: f32, y: f32| vec3(x * meia.x * s, y, x * meia.y) + lado * vec3(-s, 0.0, 1.0) * k;
        let alto = g * (0.8 + 0.5 * s);
        tubo(&[q(-0.98, -alt), q(-1.0, -g), q(-0.88, alto * 0.7), q(0.88, alto * 0.7), q(1.0, -g), q(0.98, -alt)], |_| g, 5, Ponta::Aberta)
    };
    juntar([volta(1.0, 1.0), volta(1.0, -1.0), volta(-1.0, 1.0), volta(-1.0, -1.0)]).pintar(Mat::Corda, c)
}

/// Laço de barbante no plano XY olhando para +Z. `t` é a largura total.
pub fn lacinho(t: f32, r: f32, c: Vec3) -> Malha {
    let alca = |s: f32| fio(&[(0.0, 0.0, 0.0), (0.30, 0.21, 0.06), (0.50, 0.08, 0.09), (0.30, -0.09, 0.07), (0.0, 0.0, 0.02)].map(|(x, y, z)| vec3(x * s, y, z) * t), r, 11, 5, Mat::Corda, c);
    let ponta = |x: f32, y: f32| fio(&[Vec3::ZERO, vec3(x * 0.5, y * 0.6, 0.07) * t, vec3(x, y, 0.03) * t], r, 5, 5, Mat::Corda, c);
    juntar([alca(1.0), alca(-1.0), ponta(-0.20, -0.42), ponta(0.24, -0.36), elipsoide(r * 1.9, r * 1.7, r * 1.7, 3).mover(0.0, 0.0, r).pintar(Mat::Corda, c)])
}

// ---------- pano ----------

/// Distância de um ponto à borda de um polígono fechado; negativa do lado de dentro.
fn ate_borda(p: Vec2, l: &[Vec2]) -> f32 {
    let (mut d, mut fora) = (f32::MAX, true);
    let mut a = l[l.len() - 1];
    for &b in l {
        let (e, w) = (b - a, p - a);
        d = d.min(w.distance_squared(e * (w.dot(e) / e.length_squared()).clamp(0.0, 1.0)));
        if (a.y <= p.y) != (b.y <= p.y) && a.x + (p.y - a.y) / e.y * e.x > p.x {
            fora = !fora;
        }
        a = b;
    }
    if fora { d.sqrt() } else { -d.sqrt() }
}

/// Recorte de feltro estofado, no plano XY olhando para +Z.
pub struct Fofo {
    borda: Vec<Vec2>,
    /// Espessura no meio e largura da beirada que arredonda.
    esp: f32,
    aba: f32,
}

impl Fofo {
    pub fn novo(mut borda: Vec<Vec2>, esp: f32, aba: f32) -> Self {
        let n = borda.len();
        if (0..n).map(|k| borda[k].perp_dot(borda[(k + 1) % n])).sum::<f32>() < 0.0 {
            borda.reverse();
        }
        Fofo { borda, esp, aba }
    }
    pub fn malha(&self, celula: f32, c: Vec3) -> Malha {
        let (l, aba) = (self.borda.clone(), self.aba);
        let env = l.iter().map(|p| p.length()).fold(0.0, f32::max) + self.esp;
        // Quarto de elipse na beirada: `k` é o quanto ela é mais larga que alta.
        let k = 2.0 * aba / self.esp;
        let mut b = Barro::novo();
        b.livre(Vec3::ZERO, env, move |p| (vec2((ate_borda(p.truncate(), &l) + aba).max(0.0), p.z * k).length() - aba) / k.max(1.0));
        b.esculpir(celula).pintar(Mat::Feltro, c)
    }
    /// Ponto da face da frente em (x, y).
    pub fn em(&self, p: Vec2) -> Vec3 {
        let t = (1.0 + ate_borda(p, &self.borda) / self.aba).clamp(0.0, 1.0);
        p.extend(self.esp * 0.5 * (1.0 - t * t).sqrt())
    }
    /// A borda em passos iguais: posição e direção para fora.
    fn volta(&self, passo: f32) -> Vec<(Vec2, Vec2)> {
        let mut l: Vec<Vec3> = self.borda.iter().map(|p| p.extend(0.0)).collect();
        l.push(l[0]);
        let n = (comprimento(&l) / passo).round() as usize;
        let p = reamostrar(&l, n * 4 + 1);
        (0..n).map(|k| k * 4 + 2).map(|k| (p[k].truncate(), -(p[k + 1] - p[k - 1]).truncate().normalize_or(Vec2::X).perp())).collect()
    }
    /// Ponto caseado: a linha abraça a beirada a cada `passo`, entrando `alc` u no pano.
    pub fn casear(&self, passo: f32, alc: f32, r: f32, c: Vec3) -> Malha {
        let fim = (1.0 - alc / self.aba).clamp(-1.0, 1.0).acos();
        juntar(self.volta(passo).into_iter().map(|(p, fora)| {
            // A beirada é meia elipse; `a` anda por ela, do lado para a face.
            let q = [(-0.5, -0.8), (0.15, 0.7), (0.65, 0.7), (1.0, -0.8)].map(|(t, sai)| {
                let (s, co) = (fim * t).sin_cos();
                let n = (fora * co / self.aba).extend(s * 2.0 / self.esp).normalize();
                (p - fora * self.aba * (1.0 - co)).extend(s * self.esp * 0.5) + n * r * sai
            });
            tubo(&q, |_| r, 5, Ponta::Aberta)
        }))
        .pintar(Mat::Corda, c)
    }
    /// Pespunte que acompanha a borda a `e` u dela.
    pub fn pespunte(&self, e: f32, passo: f32, r: f32, c: Vec3) -> Malha {
        let v = self.volta(passo);
        let meio = passo * 0.32;
        juntar(v.into_iter().filter_map(|(p, fora)| {
            let (q, t) = (p - fora * e, fora.perp() * meio);
            // Em canto fechado o recuo cai perto da outra borda: pula.
            (ate_borda(q, &self.borda) < -e * 0.8).then(|| pontinho(self.em(q - t), self.em(q + t), Vec3::Z, r))
        }))
        .cor(c)
    }
}

/// Remendo leve no plano XY olhando para +Z (o `remendo` da forja gasta mil triângulos).
pub fn retalho(larg: f32, alt: f32, m: Mat, c: Vec3, linha: Vec3, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let t = larg.min(alt);
    let q: Vec<Vec2> = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, y)| vec2(x * larg * d.entre(0.44, 0.54), y * alt * d.entre(0.44, 0.54))).to_vec();
    let borda = arredondar(&q, t * 0.2, 2, true);
    let esp = t * 0.10;
    let mut volta: Vec<Vec3> = borda.iter().map(|p| p.extend(esp * 0.5)).collect();
    volta.push(volta[0]);
    let n = ((comprimento(&volta) / (t * 0.42)).round() as usize).max(6);
    let p = reamostrar(&volta, n * 2 + 1);
    let pontos = juntar((0..n).map(|k| {
        let fora = p[k * 2 + 1].truncate().normalize_or(Vec2::X).rotate(Vec2::from_angle(d.mm(0.3))).extend(0.0) * t * d.entre(0.11, 0.15);
        pontinho(p[k * 2 + 1] - fora, p[k * 2 + 1] + fora - Vec3::Z * esp * 0.8, Vec3::Z, t * 0.035)
    }));
    chapa(&borda, &[], esp, esp * 0.4).pintar(m, c).com(pontos.cor(linha))
}

// ---------- metal e louça ----------

/// Mola em volta de Y, de y = 0 a `alt`.
pub fn mola(r: f32, alt: f32, voltas: f32, g: f32, c: Vec3) -> Malha {
    let n = (voltas * 9.0) as usize;
    let p: Vec<Vec3> = (0..=n).map(|k| k as f32 / n as f32).map(|t| Quat::from_rotation_y(TAU * voltas * t) * Vec3::X * r + Vec3::Y * alt * t).collect();
    tubo(&p, |_| g, 5, Ponta::Redonda).pintar(Mat::Metal, c)
}

/// Risco de luz na frente de um vidro redondo de raio `r`, em graus em volta do meio dele. Faz o
/// papel da parede da frente, que não é desenhada para deixar ver lá dentro.
pub fn reflexo(meio: Vec3, r: f32, volta: f32, larg: f32, baixo: f32, alto: f32, c: Vec3) -> Malha {
    superficie(3, 8, |u, v| {
        let sobe = (baixo + (alto - baixo) * v).to_radians();
        let a = (volta + (u - 0.5) * larg * (1.0 - (2.0 * v - 1.0).powi(4) * 0.85)).to_radians();
        meio + vec3(a.sin() * sobe.cos(), sobe.sin(), a.cos() * sobe.cos()) * (r + 0.008)
    })
    .pintar(Mat::Cera, c)
}

/// Contorno de lua: círculo de raio `r` mordido por outro, de centro `c` e raio `q`.
pub fn crescente(r: f32, c: Vec2, q: f32) -> Vec<Vec2> {
    let d = c.length();
    let (meio, abre) = (c.to_angle(), ((r * r + d * d - q * q) / (2.0 * r * d)).acos());
    let na_mordida = |lado: f32| (Vec2::from_angle(meio + lado * abre) * r - c).to_angle();
    let (i, f) = (na_mordida(-1.0), na_mordida(1.0) - TAU);
    let fora = (0..=18).map(|k| meio + abre + (TAU - 2.0 * abre) * k as f32 / 18.0).map(|a| Vec2::from_angle(a) * r);
    fora.chain((1..12).map(|k| c + Vec2::from_angle(i + (f - i) * k as f32 / 12.0) * q)).collect()
}

/// Disco simples virado para cima, para furo, olho e pinta.
pub fn pinta(r: f32, lados: usize) -> Malha {
    torno(&[vec2(r, 0.0), vec2(0.0, 0.0)], lados, 50.0)
}

/// Topo serrado virado para cima, com os anéis da madeira. Mais leve que o `disco` da forja.
pub fn rodela(r: f32, lados: usize, c: Vec3) -> Malha {
    pinta(r, lados).cada(|v| v.uv = vec2(v.p.x, v.p.z) / r * 0.445 + 0.5).pintar(Mat::Corte, c)
}

/// Botão gordo no plano XY olhando para +Z, com a linha atravessando os furos.
pub fn botao_gordo(r: f32, furos: usize, c: Vec3, linha: Vec3) -> Malha {
    let perfil = [(0.0, -0.10), (0.90, -0.10), (1.0, 0.0), (1.0, 0.10), (0.91, 0.20), (0.76, 0.20), (0.66, 0.08), (0.0, 0.06)].map(|(x, y)| vec2(x, y) * r);
    let mut m = torno(&perfil, if r < 0.12 { 14 } else { 24 }, 50.0).girar_x(90.0).pintar(Mat::Louca, c);
    let lugar = |k: usize| (Vec2::from_angle(TAU * (k as f32 + 0.5) / furos as f32) * r * 0.30).extend(r * 0.075);
    for k in 0..furos {
        m.somar(pinta(r * 0.14, 8).girar_x(90.0).mover_v(lugar(k)).pintar(Mat::Barro, cor::hex(0x2B2220)));
    }
    for k in 0..furos / 2 {
        m.somar(pontinho(lugar(k), lugar(k + furos / 2), Vec3::Z, r * 0.06).cor(linha));
    }
    m
}

/// Roda dentada maciça no plano XY olhando para +Z, com furo no meio.
pub fn roda(r: f32, dentes: usize, esp: f32, furo: f32, m: Mat, c: Vec3, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let passo = TAU / dentes as f32;
    let mut p = vec![];
    for k in 0..dentes {
        let (a, f) = (passo * (k as f32 + d.mm(0.05)), d.entre(0.95, 1.03));
        p.extend([(-0.27, 0.74), (-0.19, f), (0.19, f), (0.27, 0.74)].map(|(da, q)| Vec2::from_angle(a + passo * da) * r * q));
    }
    chapa(&p, &[contorno(14, |_| furo)], esp, esp * 0.16).pintar(m, c)
}

// ---------- sobras de gente grande ----------

/// Haste chata (cabo de talher, colher de pau, tira de couro) varrida por uma curva no plano XY.
/// `meia(t)` devolve a meia largura, que fica em Z, e a meia espessura.
pub fn fita(pts: &[Vec3], n: usize, lados: usize, meia: impl Fn(f32) -> Vec2) -> Malha {
    let p = curva(pts, n + 1);
    let em = |t: f32| {
        let x = t * n as f32;
        let k = (x as usize).min(n - 1);
        p[k].lerp(p[k + 1], x - k as f32)
    };
    superficie(n, lados, |u, v| {
        let d = (em((u + 0.01).min(1.0)) - em((u - 0.01).max(0.0))).normalize();
        let (m, a) = (meia(u).max(Vec2::splat(1e-4)), TAU * v);
        em(u) + Vec3::Z * m.x * a.cos() + vec3(-d.y, d.x, 0.0) * m.y * a.sin()
    })
}

/// 1 no meio do caminho, caindo em arco até 0 nas duas pontas ao longo de `c`.
pub fn boleado(t: f32, c: f32) -> f32 {
    let d = 1.0 - (t.min(1.0 - t) / c).min(1.0);
    (1.0 - d * d).sqrt()
}

/// Carretel de madeira em pé, base em y = 0, com linha da cor `c` até `cheio` (0..1) da aba.
pub fn carretel(r: f32, alt: f32, madeira: Vec3, c: Vec3, cheio: f32) -> Malha {
    let (aba, miolo, furo) = ((alt * 0.13).min(r * 0.3), r * 0.55, r * 0.23);
    let perfil = [(0.0, 0.0), (r, 0.0), (r, aba * 0.75), (miolo, aba * 1.6), (miolo, alt - aba * 1.6), (r, alt - aba * 0.75), (r, alt), (furo * 1.25, alt), (furo, alt - furo * 0.4), (furo, alt * 0.6), (0.0, alt * 0.6)].map(|(x, y)| vec2(x, y));
    let corpo = torno(&arredondar(&perfil, aba * 0.28, 1, false), 20, 40.0).pintar(Mat::Madeira, madeira).cada(|v| {
        if v.n.y.abs() > 0.8 {
            v.uv = vec2(v.p.x, v.p.z);
        }
        if v.p.x.hypot(v.p.z) < furo * 1.1 {
            v.cor *= 0.45;
        }
    });
    let (y0, y1, grosso) = (aba * 1.25, alt - aba * 1.25, miolo + (r - miolo) * cheio);
    let voltas = ((y1 - y0) / 0.075).round() as usize;
    let g = (y1 - y0) / voltas as f32;
    let mut p = vec![vec2(miolo * 0.9, y0)];
    for k in 0..voltas {
        let bojo = grosso * (1.0 - 0.06 * (2.0 * (k as f32 + 0.5) / voltas as f32 - 1.0).powi(2));
        p.extend([(0.0, 0.12), (g * 0.42, 0.5), (0.0, 0.88)].map(|(fora, t)| vec2(bojo - g * 0.4 + fora, y0 + (k as f32 + t) * g)));
    }
    p.push(vec2(miolo * 0.9, y1));
    corpo.com(torno(&p, 18, 80.0).trocar_uv().pintar(Mat::Corda, c))
}

/// Tampinha de garrafa de boca para baixo, base em y = 0 e altura 0,38 r.
pub fn tampinha(r: f32, m: Mat, c: Vec3) -> Malha {
    let perfil = [(0.0, 0.20), (0.84, 0.20), (0.95, 0.0), (1.0, 0.01), (0.97, 0.11), (0.90, 0.28), (0.80, 0.37), (0.64, 0.38), (0.0, 0.38)].map(|(x, y)| vec2(x, y) * r);
    torno(&perfil, 42, 40.0)
        .deformar(|p| {
            // As vinte e uma pregas da saia somem ao chegar no tampo.
            let k = 1.0 + 0.045 * (p.z.atan2(p.x) * 21.0).cos() * degrau(0.32 * r, 0.10 * r, p.y) * degrau(0.6 * r, 0.9 * r, p.x.hypot(p.z));
            vec3(p.x * k, p.y, p.z * k)
        })
        .pintar(m, c)
}

/// Rolha de cortiça em pé, base em y = 0.
pub fn rolha(r: f32, alt: f32, semente: u64) -> Malha {
    let s = semente as u32;
    let corpo = cilindro(r, alt, r * 0.12, 13).refinar(r * 1.8).pintar(Mat::Barro, cor::hex(0xCFA06C)).tingir(|v| Vec3::splat(0.92 + 0.22 * ruido3(v.p * 9.0, s)));
    let mut d = Dado::novo(semente);
    // Os furinhos escuros da cortiça.
    let furos = juntar((0..12).map(|_| {
        let a = d.f() * TAU;
        let t = r * d.entre(0.05, 0.11);
        pinta(t, 5).escalar(1.0, 1.0, 1.9).girar_x(90.0).mover(0.0, alt * d.entre(0.12, 0.88), r * 1.004).girar_y(a.to_degrees())
    }));
    corpo.com(furos.pintar(Mat::Barro, cor::hex(0x7A5636)))
}

/// Polia torneada com sulco, em volta de Y e centrada na origem.
pub fn polia(r: f32, larg: f32, m: Mat, c: Vec3) -> Malha {
    let h = larg * 0.5;
    let perfil = [(0.0, -h), (r * 1.22, -h), (r * 1.22, -h * 0.62), (r * 0.94, -h * 0.12), (r * 0.94, h * 0.12), (r * 1.22, h * 0.62), (r * 1.22, h), (0.0, h)].map(|(x, y)| vec2(x, y));
    torno(&perfil, 18, 45.0).pintar(m, c)
}

/// Palito de sorvete deitado em X, espessura em Y, pontas redondas.
pub fn palito(comp: f32, larg: f32, esp: f32, c: Vec3, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let q = larg * 0.5;
    let meia_volta = |s: f32| (0..=4).map(move |k| (k as f32 / 4.0 - 0.5) * PI + if s > 0.0 { 0.0 } else { PI }).map(move |a| vec2(s * (comp * 0.5 - q), 0.0) + Vec2::from_angle(a) * q);
    let borda: Vec<Vec2> = meia_volta(1.0).chain(meia_volta(-1.0)).collect();
    let (c, o) = (cor::variar(c, &mut d, 0.08), d.vec3(9.0).truncate());
    chapa(&borda, &[], esp, 0.0115).girar_x(-90.0).pintar(Mat::Madeira, c).cada(|v| v.uv += o)
}

/// Tabuinha em pé no plano XY, de frente para +Z: comprimento, altura e grossura.
pub fn prancheta(comp: f32, alt: f32, esp: f32, c: Vec3, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let (c, o) = (cor::variar(c, &mut d, 0.10), d.vec3(9.0).truncate());
    caixa(comp, alt, esp, 0.0115).pintar(Mat::Madeira, c).cada(|v| v.uv += o)
}

/// Palito de fósforo quadrado de `a` até `b`, com a cabeça vermelha em `b`. `r` é a meia largura.
pub fn fosforo(a: Vec3, b: Vec3, r: f32, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let l = a.distance(b);
    let pau = tubo(&[Vec3::ZERO, Vec3::Y * (l - r)], |_| r * 1.35, 4, Ponta::Aberta).normais(40.0).pintar(Mat::Madeira, cor::variar(cor::hex(0xE6C592), &mut d, 0.08));
    let cabeca = elipsoide(r * 1.45, r * 2.1, r * 1.45, 3).mover(0.0, l - r * 1.4, 0.0).pintar(Mat::Barro, cor::hex(0xC4392B));
    pau.com(cabeca).girar_y(d.f() * 90.0).apontar_y(b - a).mover_v(a)
}

/// Lápis em pé, base em y = 0: borracha embaixo e ponta feita em cima, ou só o toco pintado.
pub fn lapis(comp: f32, r: f32, c: Vec3, borracha: bool, ponta: bool) -> Malha {
    let y0 = if borracha { r * 2.6 } else { 0.0 };
    let cone = if ponta { r * 3.6 } else { 0.0 };
    let quina = |a: f32| r * (TAU / 12.0).cos() / ((a.rem_euclid(TAU / 6.0)) - TAU / 12.0).cos();
    // O apontador é um cone que morde o prisma: a beirada da tinta sai em ondas sozinha.
    let feito = |y: f32| if ponta { r * 0.16 + (comp - y) * 0.92 * r / cone } else { r };
    let anel = |v: f32| if !ponta { y0 + (comp - y0) * v } else if v < 0.25 { y0 + (comp - cone * 1.12 - y0) * v * 4.0 } else { comp - cone * 1.12 * (1.0 - (v - 0.25) / 0.75) };
    let mut m = superficie(18, if ponta { 8 } else { 2 }, |u, v| {
        let (a, y) = (-TAU * u, anel(v));
        let q = quina(a).min(feito(y));
        vec3(a.cos() * q, y, a.sin() * q)
    })
    .normais(28.0)
    .trocar_uv()
    .cada(|v| {
        let q = v.p.x.hypot(v.p.z);
        (v.mat, v.cor) = if q < r * 0.30 { (Mat::Barro, cor::hex(0x3B3A3D)) } else if feito(v.p.y) < quina(v.p.z.atan2(v.p.x)) - r * 0.02 { (Mat::Madeira, cor::hex(0xE3BE8A)) } else { (Mat::Louca, c) };
    });
    let topo = |y: f32| rodela(r * 0.93, 12, cor::hex(0xE3BE8A)).mover(0.0, y, 0.0).com(pinta(r * 0.30, 8).mover(0.0, y + 0.004, 0.0).pintar(Mat::Barro, cor::hex(0x3B3A3D)));
    m.somar(if ponta { pinta(r * 0.17, 8).mover(0.0, comp, 0.0).pintar(Mat::Barro, cor::hex(0x3B3A3D)) } else { topo(comp) });
    if borracha {
        let virola = [(0.80, 1.0), (1.05, 1.0), (1.05, 1.4), (0.97, 1.5), (1.05, 1.6), (1.05, 2.0), (0.97, 2.1), (1.05, 2.2), (1.05, 2.75), (0.8, 2.75)].map(|(x, y)| vec2(x, y) * r);
        m.somar(torno(&virola, 12, 50.0).pintar(Mat::Metal, cor::LATAO * 1.5));
        m.somar(torno(&arredondar(&[vec2(0.0, 0.0), vec2(r * 0.93, 0.0), vec2(r * 0.93, r * 1.2)], r * 0.3, 2, false), 12, 50.0).pintar(Mat::Barro, cor::BORRACHA_ROSA));
    } else {
        m.somar(topo(0.0).girar_x(180.0));
    }
    m
}

// ---------- chão ----------

/// Pedrinha rolada e leve, meio na origem.
pub fn seixo(tam: Vec3, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let r = tam * 0.5;
    elipsoide(r.x, r.y, r.z, if tam.max_element() < 0.26 { 2 } else { 3 }).tremer(r.min_element() * 0.35, 0.9 / r.max_element(), semente as u32).normais(60.0).pintar(Mat::Pedra, cor::variar(cor::PEDRA, &mut d, 0.20)).tingir(|v| Vec3::splat(0.85 + 0.2 * v.n.y))
}

/// Tufo de capim: `n` lâminas que se abrem a partir da origem.
pub fn capim(n: usize, alt: f32, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    juntar((0..n).map(|k| {
        let a = TAU * k as f32 / n as f32 + d.mm(0.5);
        let (e, h) = (vec3(a.cos(), 0.0, a.sin()), alt * d.entre(0.6, 1.1));
        let c = cor::variar(cor::FOLHA, &mut d, 0.22);
        tubo(&[e * 0.01 - Vec3::Y * 0.04, e * h * 0.10 + Vec3::Y * h * 0.45, e * h * 0.26 + Vec3::Y * h * 0.80, e * h * 0.52 + Vec3::Y * h * 0.96], |t| alt * 0.055 * (1.0 - t * 0.92), 3, Ponta::Aberta).pintar(Mat::Folha, c)
    }))
    .vento(|p| (p.y / alt).max(0.0) * 0.5)
}

/// Florzinha chata de cinco pétalas, virada para +Y.
pub fn flor(r: f32, c: Vec3) -> Malha {
    let petalas = pinta(r, 30).deformar(|p| p * (0.58 + 0.42 * (p.z.atan2(p.x) * 2.5).cos().abs().sqrt())).pintar(Mat::Folha, c);
    petalas.com(pinta(r * 0.30, 8).mover(0.0, 0.006, 0.0).pintar(Mat::Folha, cor::hex(0xF3B73C)))
}

/// Folha de samambaia que nasce na origem, sobe e se debruça para +X.
pub fn samambaia(comp: f32, pares: usize, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let c = cor::variar(cor::FOLHA_ESCURA * 1.25, &mut d, 0.15);
    let p = curva(&[vec3(0.0, -0.03, 0.0), vec3(0.16, 0.42, 0.0) * comp, vec3(0.48, 0.66, 0.0) * comp, vec3(0.86, 0.58, 0.0) * comp, vec3(1.0, 0.44, 0.0) * comp], pares + 2);
    let mut m = tubo(&p, |t| comp * 0.020 * (1.0 - 0.8 * t), 4, Ponta::Aberta);
    for k in 1..=pares {
        let t = k as f32 / pares as f32;
        let (dir, l) = ((p[k + 1] - p[k - 1]).normalize(), comp * 0.30 * (PI * (0.18 + 0.80 * t)).sin().max(0.12) * d.entre(0.9, 1.1));
        for s in [1.0, -1.0] {
            // Folíolo em losango, apontado para a frente e caído na ponta.
            let eixo = (Vec3::Z * s + dir * 0.45).normalize();
            m.somar(superficie(3, 1, |u, v| p[k] + eixo * l * u + dir * (v - 0.5) * s * l * 0.42 * (PI * u.powf(0.6)).sin().max(0.0) - Vec3::Y * l * 0.30 * u * u).dois_lados());
        }
    }
    m.pintar(Mat::Folha, c).tingir(|v| Vec3::splat(0.80 + 0.35 * v.p.y / comp)).vento(|p| (p.y / comp).max(0.0) * 0.5)
}


/// Cogumelinho leve de chapéu com raio `r`; o pé desce 1,55 r. `g` é o tombo em x, y e z, em volta
/// da beirada do chapéu.
pub fn cogu(r: f32, c: Vec3, pintas: usize, g: [f32; 3], p: Vec3) -> Malha {
    let chapeu = torno(&[(0.22, 0.02), (0.94, -0.16), (1.02, 0.02), (0.78, 0.46), (0.40, 0.68), (0.0, 0.74)].map(|(x, y)| vec2(x, y) * r), 12, 80.0).pintar(Mat::Cogumelo, c).cada(|v| if v.n.y < -0.4 { v.cor = cor::COGUMELO_CREME * 0.75 });
    let pe = tubo(&[vec3(0.05, -1.25, 0.0) * r, vec3(0.0, -0.7, 0.0) * r, vec3(0.0, 0.05, 0.0) * r], |t| r * (0.42 - 0.12 * t), 7, Ponta::Redonda).pintar(Mat::Cogumelo, cor::COGUMELO_CREME * 1.1);
    let verruga = |k: usize| {
        let (a, n, x, y) = if k == 0 { (0.0, vec3(0.12, 1.0, 0.0), 0.08, 0.72) } else { (k as f32 * 360.0 / (pintas - 1) as f32, vec3(0.80, 0.60, 0.0), 0.86, 0.27) };
        elipsoide(0.19, 0.08, 0.19, 2).apontar_y(n).mover(x, y, 0.0).escalar_t(r).girar_y(a)
    };
    juntar([chapeu, pe, juntar((0..pintas).map(verruga)).pintar(Mat::Cogumelo, cor::hex(0xFFF3DC))]).girar_x(g[0]).girar_y(g[1]).girar_z(g[2]).mover_v(p)
}

/// Montinho de terra com seixos, musgo e capim, para fincar uma peça no chão.
pub fn montinho(r: f32, alt: f32, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let s = semente as u32;
    let terra = torno(&[(1.0, -0.3), (0.86, 0.15), (0.55, 0.72), (0.22, 0.98), (0.0, 1.0)].map(|(x, y)| vec2(x * r, y * alt)), 18, 80.0)
        .deformar(|p| p + ruido_vec(p * 1.6 / r, s) * vec3(r * 0.18, alt * 0.22, r * 0.18))
        .pintar(Mat::Terra, cor::hex(0x5C4433));
    let mut m = musgo_em(&terra, 6, r * 0.32, semente, |p, _| p.x.hypot(p.z) > r * 0.3);
    for k in 0..7 {
        let (a, q) = (TAU * (k as f32 + d.mm(0.3)) / 7.0, r * d.entre(0.72, 0.92));
        let t = r * d.entre(0.22, 0.40);
        m.somar(seixo(vec3(t, t * 0.62, t * 0.8), semente + k).girar_y(d.f() * 360.0).mover(a.cos() * q, alt * 0.12, a.sin() * q));
    }
    for k in 0..3 {
        let a = TAU * (k as f32 + d.f()) / 3.0;
        m.somar(capim(6, r * d.entre(0.45, 0.7), semente + 20 + k).mover(a.cos() * r * 0.6, alt * 0.45, a.sin() * r * 0.6));
    }
    m.com(terra)
}

// ---------- sacos e cestos ----------

/// Saco de pano amarrado na boca, base em y = 0. `r` é a meia largura da barriga e `alt` a altura
/// com a boca franzida; o nó fica a 0,83 da altura.
pub fn saco(r: f32, alt: f32, m: Mat, c: Vec3, semente: u64) -> Malha {
    let perfil = [(0.0, 0.0), (0.62, 0.0), (0.93, 0.10), (1.0, 0.30), (0.88, 0.54), (0.58, 0.73), (0.27, 0.82), (0.25, 0.86), (0.40, 0.94), (0.50, 1.0), (0.34, 0.95), (0.0, 0.88)].map(|(x, y)| vec2(x * r, y * alt));
    let s = semente as u32;
    torno(&arredondar(&perfil, r * 0.16, 1, false), 16, 80.0)
        .deformar(|p| {
            // Pregas que nascem no nó e somem na barriga, e um lado mais caído que o outro.
            let prega = 1.0 + 0.10 * degrau(0.35, 0.80, p.y / alt) * (p.z.atan2(p.x) * 7.0).sin();
            vec3(p.x * prega, p.y, p.z * prega) + ruido_vec(p * 1.5 / r, s) * r * 0.13 * degrau(0.0, 0.3, p.y / alt)
        })
        .pintar(m, c)
        .tingir(|v| Vec3::splat(0.80 + 0.25 * degrau(0.0, alt * 0.5, v.p.y)))
}

/// Cesto de vime aberto, base em y = 0, com aro trançado na boca.
pub fn cesto(r: f32, alt: f32, lados: usize, c: Vec3) -> Malha {
    let g = r * 0.09;
    let fora = [vec2(0.0, 0.0), vec2(r * 0.74, 0.0), vec2(r * 0.90, alt * 0.35), vec2(r, alt)];
    let dentro = [vec2(r - g, alt), vec2(r * 0.72, alt * 0.12), vec2(0.0, alt * 0.12)];
    let trama = torno(&fora, lados, 50.0).com(torno(&dentro, lados, 50.0).cor(Vec3::splat(0.7))).pintar(Mat::Palha, c);
    let aro = rosca(r - g * 0.5, g, lados, 6).mover(0.0, alt, 0.0).trocar_uv().pintar(Mat::Corda, c * 0.9);
    trama.com(aro)
}

// ---------- madeira e casca ----------

/// Graveto roliço de `a` até `b`, com as pontas serradas. Versão leve da `tora`.
pub fn graveto(a: Vec3, b: Vec3, r: f32, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let l = a.distance(b);
    let p: Vec<Vec3> = (0..4).map(|k| vec3(d.mm(r * 0.25), l * k as f32 / 3.0, d.mm(r * 0.25))).collect();
    let raio = r * d.entre(0.92, 1.08);
    let topo = cor::variar(cor::hex(0xDDB57E), &mut d, 0.08);
    let tampa = || rodela(raio * 0.99, 8, topo);
    let casca = tubo(&p, |t| raio * (1.0 - 0.10 * t), 8, Ponta::Aberta).pintar(Mat::Casca, cor::variar(cor::CASCA, &mut d, 0.15) * 1.3);
    juntar([casca, tampa().girar_x(180.0).mover_v(p[0]), tampa().escalar(0.9, 1.0, 0.9).mover_v(p[3])]).apontar_y(b - a).mover_v(a)
}

/// Escada leve de `a` até `b`: pernas de graveto, degraus de fósforo a cada `passo` u e nós de
/// barbante. `lado` vai do meio até a perna; a escada afina um pouco para cima.
pub fn escadinha(a: Vec3, b: Vec3, lado: Vec3, passo: f32, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let eixo = (b - a).normalize();
    let perna = |s: f32, k: u64| graveto(a + lado * s * 1.12, b + lado * s * 0.92, 0.048, semente + k);
    let mut m = juntar([perna(1.0, 1), perna(-1.0, 2)]);
    let n = (a.distance(b) * 0.80 / passo) as usize;
    for k in 0..n {
        let t = 0.09 + 0.80 * k as f32 / n as f32;
        // As cabeças vermelhas se alternam de um lado e do outro.
        let (p, q, e) = (a.lerp(b, t), lado * (1.12 - 0.20 * t), Vec3::Y * d.mm(0.018));
        let q = if k % 2 == 0 { q } else { -q };
        m.somar(fosforo(p + q * 1.32 + e, p - q * 1.55 - e, 0.036, semente + 9 + k as u64));
        for s in [1.0, -1.0] {
            m.somar(enrolado(0.052, 1, 0.024, 7, cor::LINHA).apontar_y(eixo).mover_v(p + q * s));
        }
    }
    m
}

/// Galho grosso por vários pontos, com calombos e a ponta serrada. O começo fica aberto, para
/// enterrar no chão ou em outro galho.
pub fn ramo(pts: &[Vec3], r0: f32, r1: f32, semente: u64) -> Malha {
    let (mut d, s) = (Dado::novo(semente), semente as u32);
    let p = curva(pts, ((comprimento(pts) / (r0 * 1.3)) as usize).clamp(6, 36));
    let c = cor::variar(cor::hex(0x7A5F48), &mut d, 0.12);
    let casca = tubo(&p, |t| (r0 + (r1 - r0) * t) * (1.0 + ruido3(vec3(t * 9.0, 0.5, 0.5), s) * 0.16), 11, Ponta::Aberta).tremer(r1 * 0.12, 1.2 / r0, s).pintar(Mat::Casca, c);
    let (a, b) = (p[p.len() - 2], p[p.len() - 1]);
    let fim = casca.v.iter().rev().take(12).map(|v| v.p.distance(b)).sum::<f32>() / 12.0;
    casca.com(rodela(fim * 1.03, 11, cor::hex(0xDDB57E)).apontar_y(b - a).mover_v(b))
}

/// Bolota com o chapéu para cima, meio na origem; `r` é o raio da noz e a altura dá 2,6 r.
pub fn noz(r: f32, lados: usize, c: Vec3) -> Malha {
    let corpo = [(0.0, -1.42), (0.07, -1.36), (0.16, -1.24), (0.52, -1.02), (0.84, -0.60), (0.99, -0.05), (0.94, 0.30)].map(|(x, y)| vec2(x, y) * r);
    let chapeu = [(0.90, 0.10), (1.10, 0.16), (1.13, 0.38), (0.90, 0.76), (0.48, 0.98), (0.0, 1.04)].map(|(x, y)| vec2(x, y) * r);
    let cabinho = fio(&[vec3(0.0, 0.95, 0.0) * r, vec3(0.05, 1.18, 0.0) * r, vec3(0.16, 1.32, 0.04) * r], r * 0.10, 3, 5, Mat::Casca, cor::CASCA);
    let corpo = torno(&corpo, lados, 80.0).pintar(Mat::Louca, c).tingir(|v| Vec3::splat(0.82 + 0.22 * degrau(-r, r * 0.3, v.p.y)));
    juntar([corpo, torno(&chapeu, lados, 80.0).pintar(Mat::Palha, cor::hex(0x9A7448)), cabinho])
}
