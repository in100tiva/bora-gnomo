//! Galpão da vila: um caixote de fruta deitado sobre rolhas, com um telhado remendado em cima.
//!
//! Ficha: 5,4 × 4 u, 4,4 de altura. Madeira velha manda; amarelo de lápis, lata e o vermelho da carta
//! temperam. Conta história: carta de baralho no lugar de uma tábua, régua quebrada segurando o telhado,
//! borracha de degrau, luva perdida que virou colchão.
use crate::oficina::*;
use forja::prelude::*;

mod escora;
mod telhado;
use telhado::TINTA_CREME;

pub fn galpao() -> Modelo {
    let telhado = telhado::telhado();
    let arv = Arvore::nova(&telhado);
    let (cx, cz) = (-1.08, -0.74);
    let cama = vec3(cx, topo(&arv, cx, cz) - 0.02, cz);
    let m = juntar([
        caixote(),
        recheio(),
        telhado::em_cima(&arv),
        telhado,
        telhado::luva().girar_x(-8.0).girar_z(4.0).girar_y(9.0).mover_v(cama),
        escora::lapis_do_telhado(),
        escora::talha(),
        escora::lampiao(),
        escora::escadinha(3.30, 0.52, 8, 5).girar_y(90.0).girar_z(-7.0).mover(-3.0, 0.0, -1.0),
        borracha().girar_y(-5.0).mover(-0.42, 0.0, 1.06),
        do_lado_de_fora(),
    ]);
    Modelo::novo("galpao", m)
        .ponto("entrega", vec3(-0.4, 0.0, 2.0), 180.0)
        .ponto("cama1", cama + vec3(-0.20, 0.22, 0.0), 90.0)
        .ponto("esconde", vec3(2.34, 0.0, -0.22), 0.0)
        .luz(escora::LAMPIAO, cor::JANELA_ACESA, 6.0, 3.0, 0.4)
        .ocupa(-1.15, -0.4, 1.2)
        .ocupa(0.0, -0.4, 1.2)
        .ocupa(1.0, -0.4, 1.2)
        .ocupa(-2.32, 1.67, 0.3)
        .ocupa(2.16, 1.53, 0.3)
        .ocupa(-2.46, 0.70, 0.42)
        .ocupa(-2.95, -1.0, 0.35)
        .ocupa(2.40, 0.85, 0.5)
        .acabar(0.75, 1.1)
}

// ---------- caixote ----------

fn caixote() -> Malha {
    let mut m = Malha::nova();
    let (pinho, claro) = (cor::hex(0xB98F5F), cor::hex(0xC7A878));
    // Testeiras grossas (esquerda, meio, direita), de três tábuas cada.
    for (k, x) in [-1.92f32, 0.12, 1.80].into_iter().enumerate() {
        for i in 0..3 {
            let y = 0.78 + 0.71 * i as f32;
            let t = prancha(2.2, 0.69, 0.10, Mat::Madeira, pinho, 0.0, 11 + 7 * k as u64 + i);
            m.somar(deitar(t, vec3(x, y, -1.5), vec3(x, y, 0.7), Vec3::X * x.signum()));
        }
    }
    // Sarrafos que prendem as tábuas da testeira por fora.
    for (x, z, s) in [(-1.99, 0.56, 31), (-1.99, -1.34, 32), (1.87, 0.56, 33), (1.87, -1.34, 34)] {
        m.somar(deitar(prancha(2.12, 0.20, 0.07, Mat::Madeira, pinho * 0.9, 0.0, s), vec3(x, 0.44, z), vec3(x, 2.56, z), Vec3::X * f32::signum(x)));
    }
    let ripa = |larg: f32, a: Vec3, b: Vec3, cima: Vec3, quebra: f32, s: u64| {
        let mat = if s.is_multiple_of(3) { Mat::MadeiraVelha } else { Mat::Madeira };
        deitar(prancha(a.distance(b), larg, 0.07, mat, claro, quebra, s), a, b, cima)
    };
    for i in 0..5 {
        let z = -1.3 + 0.45 * i as f32;
        m.somar(ripa(0.42, vec3(-2.0, 0.40, z), vec3(1.88, 0.40, z), Vec3::Y, 0.0, 40 + i));
        if i < 4 {
            let y = 0.68 + 0.47 * i as f32;
            // A terceira ripa de trás quebrou e deixa entrar luz.
            let (fim, quebra) = if i == 2 { (0.95, 0.4) } else { (1.88, 0.0) };
            m.somar(ripa(0.40, vec3(-2.0, y, -1.56), vec3(fim, y, -1.56), Vec3::NEG_Z, quebra, 50 + i));
            // Em cima só as ripas das beiras: o telhado esconde o resto.
            if i % 3 == 0 {
                m.somar(ripa(0.42, vec3(-2.0, 2.57, z), vec3(1.88, 2.57, z), Vec3::Y, 0.0, 60 + i));
            }
            for x in [-1.92, 0.12, 1.80] {
                if x < fim {
                    m.somar(cabeca_de_prego(0.034).girar_x(-90.0).mover(x, y + 0.07, -1.60));
                }
            }
        }
    }
    for (k, (x, z)) in [(-1.7, 0.42), (0.08, 0.5), (1.6, 0.4), (-1.72, -1.2), (0.1, -1.25), (1.62, -1.2)].into_iter().enumerate() {
        m.somar(rolha(0.23, 0.40, k as u64 + 1).mover(x, -0.02, z));
    }
    // Rótulo de um lado; do outro, só o carimbo direto na madeira.
    m.somar(rotulo().girar_z(-3.0).girar(olhar(Vec3::NEG_X, Vec3::Y)).mover(-1.985, 1.52, -0.30));
    m.somar(cogumelo_pintado(cor::hex(0x8C3A2A), cor::hex(0x8C3A2A), None).escalar_t(0.8).girar_z(4.0).girar(olhar(Vec3::X, Vec3::Y)).mover(1.862, 1.45, -0.40));
    m.tingir(|v| Vec3::splat(0.70 + 0.30 * degrau(0.2, 1.1, v.p.y)))
}

/// Rolha de garrafa em pé, com os furinhos escuros da cortiça.
fn rolha(r: f32, h: f32, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let c = cor::variar(cor::hex(0xE2B988), &mut d, 0.08);
    torno(&[vec2(r * 0.96, 0.0), vec2(r, h * 0.3), vec2(r, h * 0.65), vec2(r * 0.97, h - 0.03), vec2(r * 0.86, h), vec2(0.0, h)], 12, 40.0)
        .tremer(0.016, 3.0, semente as u32)
        .girar_y(d.f() * 360.0)
        .triplanar()
        .pintar(Mat::Barro, c)
        .tingir(|v| Vec3::splat(if ruido3(v.p * 9.0, semente as u32) > 0.22 { 0.55 } else { 1.0 }))
}

/// Rótulo de fruta colado na testeira, no plano XY olhando para +Z, com um canto descolando.
fn rotulo() -> Malha {
    let (x, y) = (0.60, 0.52);
    let folha = arredondar(&[vec2(-x, -y), vec2(x, -y * 0.97), vec2(x * 0.98, y), vec2(-x * 0.97, y * 0.98)], 0.05, 2, true);
    let papel = chapa(&folha, &[], 0.02, 0.006).refinar(0.35).pintar(Mat::Papel, cor::hex(0x4F8579));
    let faixa = pintura(&[vec2(-x * 0.98, -y * 0.80), vec2(x * 0.98, -y * 0.74), vec2(x * 0.98, -y * 0.46), vec2(-x * 0.98, -y * 0.52)], Mat::Papel, TINTA_CREME);
    let sol = pintura(&contorno(22, |a| 0.40 * (1.0 + 0.03 * (a * 3.0).sin())), Mat::Papel, cor::hex(0xD9A648));
    let bicho = cogumelo_pintado(cor::FELTRO_VERMELHO, TINTA_CREME, Some(TINTA_CREME)).escalar_t(0.80);
    papel
        .com(faixa.mover(0.0, 0.0, 0.014))
        .com(sol.mover(0.0, 0.05, 0.018))
        .com(bicho.mover(0.0, 0.03, 0.022))
        .deformar(|p| p + Vec3::Z * 1.1 * (p.x + p.y - 0.80).max(0.0).powi(2))
        .tingir(|v| Vec3::splat(1.0 - 0.18 * degrau(0.40, 0.62, v.p.x.abs().max(v.p.y.abs() * 1.15))))
}

/// Borracha de duas cores, gasta nas quinas: o degrau da entrada.
fn borracha() -> Malha {
    let lado = |comp: f32, folga: f32, c: Vec3| caixa(comp, 0.24 + folga, 0.50 + folga, 0.045).refinar(0.45).pintar(Mat::Barro, c);
    let rosa = lado(0.86, 0.0, cor::BORRACHA_ROSA).mover(-0.18, 0.0, 0.0);
    let azul = lado(0.44, 0.008, cor::hex(0x5C7690)).mover(0.36, 0.0, 0.0);
    rosa.com(azul)
        .deformar(|p| vec3(p.x + p.z * 0.22 * degrau(-0.35, 0.15, p.x) * degrau(0.55, 0.2, p.x), p.y - 0.03 * degrau(0.1, 0.0, (p.x + 0.1).abs() * 0.5) * degrau(0.0, 0.1, p.y), p.z))
        .tremer(0.012, 2.4, 3)
        .mover(0.0, 0.11, 0.0)
        .tingir(|v| Vec3::splat(0.72 + 0.28 * degrau(0.0, 0.16, v.p.y)))
}

// ---------- mantimentos ----------

/// Vidro de conserva com tampa de pano amarrada.
fn pote(r: f32, h: f32, dentro: u32, pano: Vec3, semente: u64) -> Malha {
    let p: Vec<Vec2> = [(0.0, 0.0), (0.92, 0.0), (1.0, 0.08), (1.0, 0.62), (0.80, 0.78), (0.76, 0.86)].iter().map(|&(x, y)| vec2(x * r, y * h)).collect();
    let vidro = torno(&p, 12, 50.0).pintar(Mat::Louca, cor::hex(dentro));
    let saia = superficie(14, 4, |u, v| {
        let a = -u * TAU;
        let barra = (1.0 - v).powi(2);
        let q = r * (0.86 * (1.0 - v * v) + barra * (0.24 + 0.10 * (a * 5.0).cos()));
        vec3(q * a.cos(), h * (0.78 + 0.24 * (1.0 - (1.0 - v).powi(2))), q * a.sin())
    });
    vidro.com(saia.pintar(Mat::Linho, pano)).com(voltas(r * 0.80, 1, r * 0.09, cor::LINHA, semente).mover(0.0, h * 0.86, 0.0))
}

/// Barrilzinho de aduelas com aros de ferro e tampa funda.
fn barril(r: f32, h: f32, c: Vec3, semente: u64) -> Malha {
    const ADUELAS: usize = 12;
    let bojo = |t: f32| r * (0.82 + 0.18 * (PI * t).sin());
    let corpo = superficie(ADUELAS * 3, 9, |u, v| {
        let a = -u * TAU;
        let t = (u * ADUELAS as f32).fract();
        let fresta = 0.05 * degrau(0.30, 0.0, t.min(1.0 - t));
        let k = v * 9.0;
        // Sete carreiras por fora, uma na boca, uma descendo por dentro.
        let (q, y) = if k <= 7.0 { (bojo(k / 7.0) * (1.0 - fresta), h * k / 7.0) } else { (bojo(1.0) - r * 0.10, h * (1.0 - 0.12 * (k - 8.0).max(0.0))) };
        vec3(q * a.cos(), y - fresta * h * 0.2 * degrau(0.9, 1.0, y / h), q * a.sin())
    });
    let tom = |a: f32| 0.86 + 0.28 * h2((a.rem_euclid(TAU) / TAU * ADUELAS as f32) as i32, 3, semente as u32);
    let corpo = corpo.trocar_uv().pintar(Mat::Madeira, c).cada(|v| v.cor *= tom(-v.p.z.atan2(v.p.x) + 0.02) * (0.72 + 0.28 * degrau(0.0, h * 0.5, v.p.y)));
    let fundo = disco(r * 0.76, 12).escala_uv(r * 2.0, r * 2.0).mover(0.0, h * 0.90, 0.0).pintar(Mat::Madeira, c * 0.85);
    let aro = |t: f32| {
        superficie(18, 3, |u, v| {
            let a = -u * TAU;
            let q = bojo(t + (v - 0.5) * 0.10) + 0.012 + 0.016 * (PI * v).sin();
            vec3(q * a.cos(), h * (t + (v - 0.5) * 0.10), q * a.sin())
        })
        .pintar(Mat::Ferrugem, cor::FERRO * 1.2)
    };
    juntar([corpo, fundo, aro(0.14), aro(0.50), aro(0.86)])
}

/// Dentro do caixote: prateleira de conservas, sacos e o rolo de corda no gancho.
fn recheio() -> Malha {
    let prateleira = deitar(prancha(1.58, 0.74, 0.07, Mat::Madeira, cor::MADEIRA, 0.0, 91), vec3(0.17, 1.36, 0.08), vec3(1.75, 1.33, 0.08), Vec3::Y);
    let (chita, cru, verde) = (cor::FELTRO_VERMELHO, cor::LINHA, cor::hex(0x7C9A6A));
    let conservas = juntar([
        pote(0.17, 0.44, 0xC07A2A, chita, 1).mover(0.42, 1.38, 0.14),
        pote(0.14, 0.34, 0x8F2F2A, cru, 2).mover(0.76, 1.38, 0.24),
        pote(0.19, 0.38, 0x7E8A3C, verde, 3).mover(1.12, 1.37, 0.12),
        pote(0.13, 0.46, 0xD0A64A, cru, 4).mover(1.44, 1.36, 0.22),
    ]);
    let sacos = juntar([
        saco(0.42, 0.95, Mat::Linho, cor::LINHO, 21).mover(-1.42, 0.42, -0.72),
        saco(0.38, 0.80, Mat::Linho, cor::hex(0xA88B63), 22).girar_y(70.0).mover(-0.72, 0.42, -0.86),
        saco(0.34, 0.74, Mat::Linho, cor::hex(0xCDB78F), 23).girar_y(140.0).mover(0.56, 0.42, -0.30),
        saco(0.30, 0.60, Mat::Feltro, cor::hex(0x6F7A58), 24).girar_y(200.0).mover(1.34, 0.42, 0.10),
    ]);
    // Rolo de corda pendurado na testeira do meio, do lado que a câmera enxerga.
    let gancho = vec3(0.02, 1.92, 0.22);
    let espira: Vec<Vec3> = (0..=44)
        .map(|k| k as f32 / 44.0)
        .map(|t| {
            let (a, r) = (t * TAU * 4.0, 0.27 + 0.05 * (t * 21.0).sin());
            gancho + vec3(-0.05 - 0.10 * (0.5 + 0.5 * (t * 17.0).cos()), a.cos() * r * 1.25 - r * 1.1, a.sin() * r)
        })
        .collect();
    let rolo = barbante(&espira, 0.038, cor::LINHO).com(capsula(gancho + vec3(0.08, 0.0, 0.0), gancho + vec3(-0.20, 0.05, 0.0), 0.03, 6).pintar(Mat::Ferrugem, cor::FERRO));
    let avelas = juntar([(-1.52, 0.42, 0.02, 1), (-1.20, 0.42, 0.22, 2), (-1.62, 0.42, 0.36, 3), (-1.44, 0.63, 0.20, 4)].map(|(x, y, z, s)| avela(0.155, s).mover(x, y, z)));
    juntar([prateleira, conservas, sacos, rolo, avelas])
}

/// Avelã tombada de lado, com a base clara e áspera; pousada em y = 0.
fn avela(r: f32, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let casca = cor::variar(cor::hex(0x9A5A2C), &mut d, 0.14);
    superficie(12, 7, |u, v| {
        let (a, t) = (-u * TAU, v * 1.02 - 0.02);
        let q = r * (PI * t.clamp(0.02, 0.98)).sin().powf(0.72);
        vec3(q * a.cos(), r * 2.05 * (t - 0.5), q * a.sin())
    })
    .pintar(Mat::Madeira, casca)
    .cada(|v| {
        if v.p.y < -r * 0.62 {
            (v.mat, v.cor) = (Mat::Barro, cor::hex(0xC9A070));
        }
    })
    .girar_x(d.entre(50.0, 80.0))
    .girar_y(d.f() * 360.0)
    .mover(0.0, r * 0.95, 0.0)
}

/// Barril na esquerda, pilha de sacos na direita, sobras guardadas no vão do telhado.
fn do_lado_de_fora() -> Malha {
    let sacos = juntar([
        saco(0.37, 0.84, Mat::Linho, cor::LINHO, 31).girar_y(30.0).mover(2.34, 0.0, 0.60),
        saco(0.31, 0.64, Mat::Linho, cor::hex(0xA88B63), 32).girar_y(120.0).girar_z(8.0).mover(2.56, 0.0, 1.10),
    ]);
    let sobras = juntar([(-0.30, 0.07, 0xC7A878, 41), (-0.02, 0.055, 0x8A6844, 42), (0.22, 0.06, 0xB08A5C, 43)].map(|(z, r, c, s): (f32, f32, u32, u64)| {
        let mut d = Dado::novo(s);
        tubo(&[vec3(-1.7 + d.mm(0.2), 2.57 + r, z + d.mm(0.1)), vec3(1.0 + d.mm(0.2), 2.57 + r, z + d.mm(0.1))], |_| r, 7, Ponta::Plana).pintar(Mat::Madeira, cor::hex(c))
    }));
    // Calço da viga de trás, onde o caixote é mais baixo que ela.
    let calco = caixa(0.26, 0.17, 0.22, 0.02).girar_y(14.0).mover(1.70, 2.68, telhado::Z_TRAS).pintar(Mat::Madeira, cor::MADEIRA_ESCURA);
    let mut m = barril(0.37, 0.88, cor::hex(0x9C7148), 7).girar_y(20.0).mover(-2.46, 0.0, 0.70).com(sacos).com(sobras).com(calco);
    for (k, (x, z, r)) in [(-2.06, 0.92, 0.17), (-1.95, -1.5, 0.22), (1.9, -1.42, 0.24), (2.05, 1.84, 0.13), (-2.58, 1.74, 0.12)].into_iter().enumerate() {
        m.somar(musgo(vec3(x, 0.0, z), Vec3::Y, r, 40 + k as u64));
    }
    for (x, z, r, s) in [(-2.02, 1.26, 0.13, 11), (1.92, 1.30, 0.15, 12), (0.62, 1.02, 0.10, 13), (-1.98, -0.9, 0.12, 14)] {
        m.somar(seixo(r, cor::PEDRA, s).mover(x, -0.02, z));
    }
    m
}
