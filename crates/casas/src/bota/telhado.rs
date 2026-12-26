//! O telhado: chapéu de gnomo torto, telhado de barro e sobra de couro, com água-furtada e chaminé.
use super::couro::eixo;
use crate::comum::*;
use forja::prelude::*;

// A espinha do chapéu, do beiral (0) até a ponta (1): ela cai para o lado do bico.
const EX: [(f32, f32); 7] = [(0.0, -2.00), (0.2, -2.0), (0.4, -1.97), (0.59, -1.87), (0.75, -1.64), (0.88, -1.27), (1.0, -0.96)];
const EY: [(f32, f32); 7] = [(0.0, 3.96), (0.2, 4.56), (0.4, 5.16), (0.59, 5.70), (0.75, 6.12), (0.88, 6.26), (1.0, 5.98)];
const EZ: [(f32, f32); 7] = [(0.0, 0.0), (0.2, 0.0), (0.4, 0.02), (0.59, 0.05), (0.75, 0.11), (0.88, 0.19), (1.0, 0.30)];
const RAIO: [(f32, f32); 7] = [(0.0, 1.78), (0.2, 1.30), (0.4, 0.86), (0.59, 0.51), (0.75, 0.28), (0.88, 0.16), (1.0, 0.07)];

/// A encosta do telhado, medida em ângulo (graus: 0 = bico, 90 = porta) e subida em unidades a
/// partir do beiral.
pub struct Chapeu {
    /// Posição na espinha a cada passo igual de subida.
    mapa: Vec<f32>,
    pub total: f32,
}

fn anel(g: f32, h: f32) -> Vec3 {
    let c = |h: f32| vec3(chaves(h, &EX), chaves(h, &EY), chaves(h, &EZ));
    let eixo = Quat::from_rotation_arc(Vec3::Y, (c((h + 0.03).min(1.0)) - c((h - 0.03).max(0.0))).normalize());
    let (s, k) = g.to_radians().sin_cos();
    // O telhado selou com o peso: a volta não é redonda nem o beiral é reto.
    let selado = 1.0 + 0.035 * (g.to_radians() * 3.0 + h * 4.0).sin() + 0.02 * (g.to_radians() * 5.0 - 1.0).sin();
    let p = c(h) + eixo * vec3(k, 0.0, s * 0.92) * chaves(h, &RAIO) * selado - Vec3::Y * 0.07 * (1.0 - h) * (g.to_radians() * 2.0 + 0.8).sin();
    // Empurrado para trás, como o chapéu de quem cochila: a testa da casa fica de fora.
    let pino = vec3(-2.0, 3.95, 0.0);
    pino + Quat::from_rotation_x(-0.075) * Quat::from_rotation_z(0.03) * (p - pino)
}

impl Chapeu {
    pub fn novo() -> Self {
        const N: usize = 160;
        let mut ac = vec![0.0];
        for k in 1..=N {
            let passo = |g: f32| anel(g, k as f32 / N as f32).distance(anel(g, (k - 1) as f32 / N as f32));
            ac.push(ac[k - 1] + (passo(0.0) + passo(90.0) + passo(180.0) + passo(270.0)) / 4.0);
        }
        let total = ac[N];
        let mapa = (0..=N).map(|k| total * k as f32 / N as f32).map(|s| (ac.partition_point(|a| *a < s) as f32 / N as f32).min(1.0)).collect();
        Chapeu { mapa, total }
    }
    fn h(&self, sobe: f32) -> f32 {
        let x = (sobe / self.total).clamp(0.0, 1.0) * (self.mapa.len() - 1) as f32;
        let i = (x as usize).min(self.mapa.len() - 2);
        mistura(self.mapa[i], self.mapa[i + 1], x - i as f32)
    }
    pub fn raio(&self, sobe: f32) -> f32 {
        chaves(self.h(sobe), &RAIO)
    }
    fn liso(&self, g: f32, sobe: f32) -> Vec3 {
        // Abaixo do beiral, a encosta segue reto.
        let p = anel(g, self.h(sobe));
        if sobe < 0.0 { p + (p - anel(g, self.h(0.1))) * (-sobe / 0.1) } else { p }
    }
    pub fn normal(&self, g: f32, sobe: f32) -> Vec3 {
        let s = sobe.clamp(0.06, self.total - 0.06);
        (self.liso(g, s + 0.05) - self.liso(g, s - 0.05)).cross(self.liso(g + 2.0, s) - self.liso(g - 2.0, s)).normalize()
    }
    /// Ponto na encosta: anda `lado` em volta e fica `alto` acima da superfície.
    pub fn em(&self, g: f32, sobe: f32, lado: f32, alto: f32) -> Vec3 {
        let g = g + (lado / self.raio(sobe).max(0.12)).to_degrees();
        self.liso(g, sobe) + self.normal(g, sobe) * alto
    }
}

// ---------- telhas ----------

/// Telha de ponta redonda moldada na encosta. `pousar(lado, desce, alto)` leva ao lugar.
fn telha_em(larg: f32, comp: f32, esp: f32, pousar: impl Fn(f32, f32, f32) -> Vec3) -> Malha {
    const NU: usize = 6;
    const NV: usize = 3;
    let w = larg * 0.5;
    let col = |i: usize| (PI * (i as f32 / NU as f32 - 0.5)).sin();
    // Fim da telha em cada coluna, para a ponta sair redonda.
    let fim = |x: f32| comp * 0.5 - (1.0 - (1.0 - x * x).max(0.0).sqrt()) * w * 0.85;
    let ponto = |i: usize, j: usize, recuo: f32| {
        let x = col(i);
        let z = mistura(-comp * 0.5, fim(x) - recuo, j as f32 / NV as f32);
        vec2(x * (w - recuo), z)
    };
    let mut m = Malha::nova();
    let mut por = |q: Vec2, y: f32, claro: f32| {
        m.v.push(Vert { p: pousar(q.x, q.y, y), uv: q, cor: Vec3::splat(claro), ..Default::default() });
    };
    for j in 0..=NV {
        for i in 0..=NU {
            // Miolo mais alto que as beiradas: telha moldada na coxa, não recortada.
            let barriga = 0.022 * (1.0 - col(i) * col(i)) * (j as f32 / NV as f32 * 2.4).sin();
            por(ponto(i, j, 0.032), esp + barriga, 0.70 + 0.30 * j as f32 / NV as f32);
        }
    }
    let volta: Vec<(usize, usize)> = (0..=NV).map(|j| (0, j)).chain((1..NU).map(|i| (i, NV))).chain((0..=NV).rev().map(|j| (NU, j))).collect();
    for (recuo, y, claro) in [(0.032, esp, 1.0), (0.0, esp * 0.55, 1.20), (0.0, -0.02, 0.80)] {
        for &(i, j) in &volta {
            por(ponto(i, j, recuo), y, claro);
        }
    }
    let l = NU as u32 + 1;
    for j in 0..NV as u32 {
        for a in (0..NU as u32).map(|i| j * l + i) {
            m.i.extend([a, a + 1, a + l + 1, a, a + l + 1, a + l]);
        }
    }
    let n = volta.len() as u32;
    for r in 0..2 {
        for a in (0..n - 1).map(|k| l * (NV as u32 + 1) + r * n + k) {
            m.i.extend([a, a + n, a + n + 1, a, a + n + 1, a + 1]);
        }
    }
    m.normais(60.0)
}

const FILEIRA: f32 = 0.335;

pub fn telhas(c: &Chapeu) -> Malha {
    let barro = [0x9A5631, 0x78432B, 0x9A7146, 0x874A30, 0x6B4A39].map(cor::hex);
    let mut d = Dado::novo(23);
    let mut m = Malha::nova();
    let mut j = 0;
    loop {
        let sobe = 0.13 + FILEIRA * j as f32;
        let r = c.raio(sobe - 0.15);
        if r < 0.40 {
            return m;
        }
        let n = (TAU * r * 0.97 / 0.445).round();
        for i in 0..n as usize {
            let g = (i as f32 + 0.5 * (j % 2) as f32 + d.mm(0.10)) / n * 360.0;
            let larg = TAU * r * 0.97 / n * d.entre(0.97, 1.13);
            let (gira, ergue, pende, desce) = (d.mm(0.10), d.entre(0.055, 0.095), d.mm(0.05), d.mm(0.03));
            let comp = 0.52 * d.entre(0.94, 1.06);
            let pousar = |x: f32, z: f32, y: f32| {
                let q = vec2(x, z).rotate(Vec2::from_angle(gira));
                c.em(g, sobe - desce - q.y, q.x, y + ergue * (z / comp + 0.5) + pende * x)
            };
            let t = telha_em(larg, comp, 0.075, pousar).deslocar_uv(d.f() * 7.0, d.f() * 7.0);
            // Uma palheta de violão tapa o lugar de uma telha que quebrou; sobra de couro tapa outras.
            let (mat, tom) = if (j, i) == (1, 6) {
                (Mat::Louca, cor::hex(0xD98A2B))
            } else if d.chance(0.17) {
                (Mat::Couro, cor::variar(cor::hex(0x5F4331), &mut d, 0.12))
            } else {
                (Mat::Barro, cor::variar(*d.escolhe(&barro), &mut d, 0.12))
            };
            m.somar(t.tingir(|_| tom).mat(mat));
        }
        j += 1;
    }
}

/// Ponta de couro costurada por cima da última fileira, com um guizo de coleira de gato.
pub fn ponta(c: &Chapeu) -> Malha {
    let barra = |g: f32| c.total - 1.28 + 0.05 * (g.to_radians() * 4.0).sin() + 0.03 * (g.to_radians() * 7.0 + 1.0).sin();
    let em = |g: f32, v: f32| {
        // A barra passa por cima da última fileira: a dobra termina na altura da telha, não na encosta.
        let (sobe, alto) = if v > 0.96 { (barra(g), 0.09) } else { (mistura(c.total, barra(g), v / 0.96), 0.03 + 0.14 * degrau(0.34, 0.72, v)) };
        // Gomos onde o couro dobra, mais fundos do lado de dentro da curva.
        let gomo = -0.055 * (v * 26.0).sin().abs().powf(1.5) * degrau(0.10, 0.22, v) * degrau(0.62, 0.45, v) * (0.55 + 0.45 * g.to_radians().cos());
        c.em(g, sobe, 0.0, alto + gomo + 0.016 * (g.to_radians() * 6.0 + v * 5.0).sin() * degrau(0.2, 0.6, v))
    };
    let couro = superficie(18, 24, |u, v| em(u * 360.0, v)).normais(60.0).pintar(Mat::Couro, cor::hex(0x9C7048)).tingir(|v| Vec3::splat(0.85 + 0.35 * ruido3(v.p * 3.0, 2)));
    let volta: Trilho = (0..=36).map(|k| k as f32 * 10.0).map(|g| (em(g, 0.80), c.normal(g, barra(g) + 0.15))).collect();
    let linha = pesponto(&volta, 0.23, 0.028, cor::LINHA, 31);
    let bico = c.em(0.0, c.total, 0.0, 0.0);
    let guizo = esfera(0.125, 4).com(rosca(0.125, 0.018, 12, 4)).mover(0.0, -0.17, 0.0).com(rosca(0.045, 0.014, 8, 4).girar_x(90.0)).pintar(Mat::Metal, cor::hex(0xC99A3E));
    couro.osso(1).com(linha).com(guizo.girar_z(8.0).mover_v(bico - Vec3::Y * 0.05))
}

/// Tábuas por baixo das telhas e forro de palha que fecha o beiral até entrar na gola.
pub fn forro(c: &Chapeu) -> Malha {
    let tabuado = superficie(28, 7, |u, v| c.em(u * 360.0, mistura(c.total - 1.0, -0.02, v), 0.0, -0.01)).pintar(Mat::Madeira, cor::hex(0x5A4433));
    let palha = superficie(40, 3, |u, v| {
        let g = -u * 360.0;
        let (s, k) = g.to_radians().sin_cos();
        let dentro = vec3(eixo(4.0) + 1.45 * k, 4.05, 1.27 * s);
        dentro.lerp(c.em(g, -0.02, 0.0, -0.03), v) + Vec3::Y * 0.08 * (v * PI).sin()
    });
    tabuado.com(palha.pintar(Mat::Palha, cor::hex(0xA98A55)))
}

pub fn musgo(c: &Chapeu) -> Malha {
    let mut d = Dado::novo(77);
    let mut m = Malha::nova();
    // Tufos em família, na beira de uma fileira: a maior parte nas costas, onde não bate sol; uma ao pé
    // da água-furtada e outra do lado do salto, por onde a água da chuva escorre.
    for (g, fila) in [(97.0, 2.0), (154.0, 1.0), (186.0, 0.0), (214.0, 2.0), (238.0, 1.0), (262.0, 3.0), (284.0, 0.0), (308.0, 2.0), (332.0, 1.0)] {
        // Altura em que a ponta de uma telha descansa na de baixo.
        let beira = (FILEIRA * fila - 0.15).max(-0.08);
        for (lado, r) in [(-0.18, 0.13), (0.0, 0.20), (0.17, 0.11)] {
            let p = c.em(g, beira + d.mm(0.05), lado + d.mm(0.04), 0.085);
            m.somar(tufo(r * d.entre(0.85, 1.15), d.f()).escalar(1.0, 0.7, 1.0).apontar_y(c.normal(g, beira + 0.1)).mover_v(p));
        }
    }
    m
}

// ---------- água-furtada ----------

/// Água-furtada de rolha de garrafa, com aba de couro. Devolve também onde fica a luz, na frente do vidro.
pub fn agua_furtada(c: &Chapeu) -> (Malha, Vec3) {
    const G: f32 = 72.0;
    const R: f32 = 0.31;
    let fora = vec3(G.to_radians().cos(), 0.02, G.to_radians().sin()).normalize();
    let pe = c.em(G, 0.98, 0.0, 0.0);
    let frente = pe + fora * 0.42;
    let q = olhar(fora, vec3(0.10, 1.0, 0.0));
    let rolha = torno(&[vec2(R * 1.04, -1.0), vec2(R, -0.03), vec2(R - 0.03, 0.0), vec2(0.0, 0.0)], 16, 40.0)
        .girar_x(90.0)
        .pintar(Mat::Terra, cor::hex(0xC39A68))
        .triplanar()
        .tingir(|v| Vec3::splat(1.0 + 0.45 * ruido3(v.p * 7.0, 3)));
    // A aba faz um bico de telhado em cima e avança um pouco sobre o vidro.
    let raio = |a: f32| R + 0.055 + 0.07 * (1.0 - a.abs() / 1.95).powi(2);
    let em = |a: f32, r: f32, z: f32| vec3(-a.sin() * r, a.cos() * r, z + 0.03 * (a * 2.0).cos());
    let aba = superficie(12, 4, |u, v| {
        let a = (2.0 * u - 1.0) * 1.95;
        if v > 0.99 { em(a, R + 0.005, 0.10) } else { em(a, raio(a), mistura(-0.75, 0.13, v / 0.75)) }
    });
    let aba = aba.normais(50.0).pintar(Mat::Couro, cor::hex(0x6F4630));
    let linha: Trilho = (0..=16).map(|k| (1.0 - k as f32 / 8.0) * 1.75).map(|a| (em(a, raio(a) + 0.003, 0.05), vec3(-a.sin(), a.cos(), 0.0))).collect();
    let aba = aba.com(pesponto(&linha, 0.20, 0.024, cor::LINHA, 6));
    let vidro = janelinha(0.19, Mat::Madeira, cor::hex(0xD2AE78), 5).mover(0.0, -0.02, 0.015);
    (juntar([rolha, aba, vidro]).girar(q).mover_v(frente), frente + fora * 0.25)
}

// ---------- chaminé ----------

/// Cano de lata com cotovelo e um dedal de costura no lugar do chapéu. Devolve também a boca.
pub fn chamine(c: &Chapeu) -> (Malha, Vec3) {
    const R: f32 = 0.165;
    let (g, sobe) = (207.0, 1.12);
    let n = c.normal(g, sobe);
    let p0 = c.em(g, sobe, 0.0, -0.2);
    let p1 = p0 + n * 0.62;
    let p2 = p1 + (n + Vec3::Y).normalize() * 0.22;
    let p3 = p2 + vec3(0.05, 0.62, -0.02);
    let lata = |m: Malha| m.pintar(Mat::Metal, cor::hex(0x9C9A92));
    let gomo = |a: Vec3, b: Vec3, r: f32| lata(tubo(&[a, a.lerp(b, 0.45), b], |_| r, 12, Ponta::Aberta));
    let anel = |p: Vec3, d: Vec3| lata(rosca(R + 0.008, 0.024, 14, 5)).apontar_y(d).mover_v(p);
    let boca = disco(R * 0.96, 12).pintar(Mat::Barro, cor::hex(0x33302E)).apontar_y(p3 - p2).mover_v(p3 - Vec3::Y * 0.03);
    // Barro amassado em volta do furo, para não chover dentro.
    let gola = rosca(R + 0.06, 0.085, 12, 6).deformar(|p| p + ruido_vec(p * 5.0, 4) * 0.05).pintar(Mat::Barro, cor::hex(0x8E5B3E)).apontar_y(n).mover_v(p0 + n * 0.25);
    // O cotovelo enferrujou inteiro; nos canos a ferrugem escorre das emendas.
    let cotovelo = tubo(&[p1, p2], |_| R * 1.01, 12, Ponta::Aberta).pintar(Mat::Ferrugem, cor::FERRUGEM);
    let canos = juntar([gomo(p0, p1, R), gomo(p2, p3, R * 0.98), anel(p1, n), anel(p2, p3 - p1), anel(p3, p3 - p2)]).cada(|v| {
        let longe = v.p.distance(p1).min(v.p.distance(p2)) - R + 0.25 * fbm3(v.p * 4.0, 2, 9);
        v.cor = v.cor.lerp(cor::FERRUGEM * 0.8, 0.85 * degrau(0.32, 0.0, longe));
    });
    let q = Quat::from_rotation_z(0.24) * Quat::from_rotation_x(0.10);
    let topo = p3 + vec3(0.03, 0.10, 0.0);
    let pinos = juntar([0.4, 2.5, 4.6].map(|a: f32| {
        let e = vec3(a.cos(), 0.0, a.sin());
        tubo(&[p3 + e * R * 0.9 - Vec3::Y * 0.06, topo + q * (e * 0.17 + Vec3::Y * 0.10)], |_| 0.016, 4, Ponta::Aberta)
    }))
    .pintar(Mat::Metal, cor::LATA);
    (juntar([canos, cotovelo, boca, gola, pinos, dedal(0.215, 0.44, cor::hex(0xD6AE5C)).girar(q).mover_v(topo)]), topo + vec3(-0.22, 0.02, 0.0))
}
