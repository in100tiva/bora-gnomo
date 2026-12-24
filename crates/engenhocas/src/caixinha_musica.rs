//! Caixinha de música esquecida na mata: noite pintada na tampa, veludo, pente e cilindro à mostra, e
//! um gnomo barbudo de saiote que ainda dança quando alguém gira a manivela.
use crate::oficina::*;
use forja::prelude::*;

/// Largura, altura da borda e fundura da caixa.
const CAIXA: Vec3 = vec3(1.70, 0.74, 1.16);
/// Altura do veludo e lugar do bailarino.
const VELUDO: f32 = 0.56;
const PALCO: Vec3 = vec3(0.34, VELUDO + 0.055, 0.06);
const MANIVELA: Vec3 = vec3(-CAIXA.x * 0.5 - 0.02, 0.40, 0.12);

const NOGUEIRA: Vec3 = cor::hex(0x8A4A30);
/// Madeira clara da marchetaria.
const BORDO: Vec3 = cor::hex(0xE8C98F);
const OURO: Vec3 = cor::hex(0xF0BE4E);
const CREME: Vec3 = cor::hex(0xF6E8C8);

/// Estrela chata de cinco pontas, no plano XY olhando para +Z.
fn estrela(r: f32, giro: f32, p: Vec2) -> Malha {
    pinta(r, 10).girar_x(90.0).cada(|v| if (v.p.y.atan2(v.p.x) / TAU * 10.0).round() as i32 % 2 != 0 { v.p *= 0.42 }).girar_z(giro).mover(p.x, p.y, 0.0)
}

/// Caixa de nogueira: tábuas, friso claro, cantoneiras, fechadura e pezinhos.
fn caixa_madeira() -> Malha {
    let (x, y, z) = (CAIXA.x, CAIXA.y, CAIXA.z);
    // Parede de face dupla. A malha de três por três põe vértices à luz, entre a marchetaria e a
    // fechadura: vértice só debaixo de moldura assaria a tábua inteira de preto.
    let parede = |l: f32, longe: f32, giro: f32| {
        let face = |n: usize, z: f32| superficie(n, n, move |u, v| vec3((u - 0.5) * l, 0.08 + (y - 0.12) * v, z));
        face(3, longe).com(face(2, longe - 0.08).virar()).girar_y(giro)
    };
    let coluna = |a: f32, b: f32| tubo(&[vec3(a * (x * 0.5 - 0.015), 0.10, b * (z * 0.5 - 0.015)), vec3(a * (x * 0.5 - 0.015), y - 0.05, b * (z * 0.5 - 0.015))], |_| 0.034, 8, Ponta::Aberta);
    let paredes = juntar([parede(x, z * 0.5, 0.0), parede(x, z * 0.5, 180.0), parede(z, x * 0.5, 90.0), parede(z, x * 0.5, -90.0), coluna(1.0, 1.0), coluna(1.0, -1.0), coluna(-1.0, 1.0), coluna(-1.0, -1.0)]).pintar(Mat::Madeira, NOGUEIRA);
    // Rodapé e boca são molduras inteiras, um tico para fora das paredes.
    let quadro = |f: f32| arredondar(&[vec2(-x * 0.5 - f, -z * 0.5 - f), vec2(x * 0.5 + f, -z * 0.5 - f), vec2(x * 0.5 + f, z * 0.5 + f), vec2(-x * 0.5 - f, z * 0.5 + f)], 0.05, 2, true);
    let deitar = |m: Malha, y: f32| m.girar_x(-90.0).mover(0.0, y, 0.0);
    let rodape = deitar(chapa(&quadro(0.055), &[], 0.10, 0.0115), 0.10).pintar(Mat::Madeira, NOGUEIRA * 0.72);
    let boca = deitar(chapa(&quadro(0.03), &[quadro(-0.09)], 0.07, 0.0115), y - 0.03).pintar(Mat::Madeira, NOGUEIRA * 0.82);
    let mut volta: Vec<Vec3> = quadro(0.0).iter().map(|p| vec3(p.x, 0.0, p.y)).collect();
    volta.push(volta[0]);
    let friso = juntar([0.215, y - 0.125].map(|y| tubo(&volta, |_| 0.015, 4, Ponta::Aberta).mover(0.0, y, 0.0))).pintar(Mat::Madeira, BORDO);
    let pes = juntar([(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)].map(|(a, b)| elipsoide(0.085, 0.075, 0.085, 2).mover(a * (x * 0.5 - 0.06), 0.035, b * (z * 0.5 - 0.06)))).pintar(Mat::Metal, OURO);
    // Marchetaria: losangos claros de cada lado da fechadura e uma fileira deles atrás.
    let frente = z * 0.5 + 0.004;
    let losango = |x: f32| {
        let lamina = |k: f32, dz: f32, c: Vec3| pinta(k, 4).escalar(0.17, 1.0, 0.095).girar_x(90.0).cada(|v| v.uv = v.p.truncate()).mover(x, 0.41, frente + dz).pintar(Mat::Madeira, c);
        lamina(1.0, 0.004, BORDO).com(lamina(0.5, 0.010, NOGUEIRA * 0.6))
    };
    let marchetaria = juntar([losango(-0.50), losango(0.50), juntar([-0.50, 0.0, 0.50].map(losango)).girar_y(180.0)]);
    let espelho = chapa(&contorno(16, |a| 0.085 + 0.018 * (a * 4.0).cos()), &[], 0.03, 0.008).mover(0.0, 0.45, frente).pintar(Mat::Metal, OURO);
    let furo = juntar([pinta(0.024, 8).girar_x(90.0).mover(0.0, 0.462, frente + 0.018), chapa(&[vec2(-0.010, 0.0), vec2(0.010, 0.0), vec2(0.018, -0.055), vec2(-0.018, -0.055)], &[], 0.006, 0.001).mover(0.0, 0.456, frente + 0.016)]).pintar(Mat::Barro, cor::hex(0x2B2220));
    let canto = |sx: f32| chapa(&[vec2(0.0, 0.0), vec2(0.15, 0.0), vec2(0.11, 0.11), vec2(0.0, 0.15)], &[], 0.026, 0.008).escalar(-sx, 1.0, 1.0).mover(sx * (x * 0.5 + 0.004), 0.145, frente);
    juntar([paredes, rodape, boca, friso, pes, marchetaria, espelho, furo, canto(1.0).com(canto(-1.0)).pintar(Mat::Metal, OURO)])
}

/// Marchetaria do lado de fora da tampa, no plano XY olhando para +Z: o sol que nasce da dobradiça
/// ainda cochilando, par da noite pintada por dentro. `a` é a meia largura e `b` a altura do leque.
fn sol_nascente(a: f32, b: f32) -> Malha {
    const RAIOS: usize = 9;
    // Cada raio é uma lasca que alarga até um retângulo de cantos redondos.
    let raio = |k: usize| {
        superficie(2, 1, move |u, v| {
            let (s, c) = (PI * (k as f32 + 0.75 - 0.5 * u) / RAIOS as f32).sin_cos();
            let r = mistura(0.38, ((c / a).powi(6) + (s / b).powi(6)).powf(-1.0 / 6.0), v);
            vec3(c * r, s * r, 0.0)
        })
    };
    let raios = juntar((0..RAIOS).map(raio)).trocar_uv().pintar(Mat::Madeira, BORDO);
    let disco = pinta(0.32, 28).girar_x(90.0).manter(|p| p.y > 0.0).cada(|v| v.uv = v.p.truncate()).pintar(Mat::Louca, OURO);
    let risco = |x: f32, y: f32, l: f32| tubo(&[(-1.0, 0.0), (-0.55, -0.36), (0.0, -0.48), (0.55, -0.36), (1.0, 0.0)].map(|(p, q)| vec3(x + p * l, y + q * l, 0.0)), |_| 0.013, 4, Ponta::Aberta);
    let cara = juntar([risco(-0.115, 0.165, 0.055), risco(0.115, 0.165, 0.055), risco(0.0, 0.085, 0.045)]).pintar(Mat::Louca, NOGUEIRA * 0.6);
    let bochecha = |x: f32| pinta(0.034, 9).girar_x(90.0).mover(x, 0.085, 0.007).pintar(Mat::Louca, cor::hex(0xE0703F));
    juntar([raios, disco, cara, bochecha(-0.17), bochecha(0.17)])
}

/// Tampa aberta para trás, com a noite pintada por dentro.
fn tampa() -> Malha {
    let (x, z) = (CAIXA.x + 0.06, CAIXA.z + 0.04);
    let moldura = |f: f32| [vec2(-x * 0.5 + f, f), vec2(x * 0.5 - f, f), vec2(x * 0.5 - f, z - f), vec2(-x * 0.5 + f, z - f)];
    // De pé no plano XY: a dobradiça em y = 0 e o lado de dentro para +Z.
    let costas = chapa(&arredondar(&moldura(0.0), 0.05, 2, true), &[], 0.07, 0.03).pintar(Mat::Madeira, NOGUEIRA);
    let borda = chapa(&arredondar(&moldura(0.0), 0.05, 2, true), &[moldura(0.11).to_vec()], 0.06, 0.02).mover(0.0, 0.0, 0.055).pintar(Mat::Madeira, NOGUEIRA * 0.86);
    let filete = chapa(&moldura(0.105), &[moldura(0.13).to_vec()], 0.03, 0.006).mover(0.0, 0.0, 0.052).pintar(Mat::Metal, OURO);
    let ceu = superficie(6, 4, |u, v| vec3(-x * 0.5 + 0.12 + (x - 0.24) * u, 0.12 + (z - 0.24) * v, 0.042)).pintar(Mat::Louca, cor::hex(0x2C4F8C)).cada(|v| v.cor = v.cor.lerp(cor::hex(0x5C4A8E), 1.0 - v.p.y / z));
    let mut d = Dado::novo(6);
    let vagas = [(-0.62, 0.92), (-0.34, 0.66), (-0.52, 0.38), (-0.12, 0.98), (-0.08, 0.46), (0.16, 0.74), (0.26, 1.02), (0.62, 0.48), (0.36, 0.40), (0.66, 0.98), (-0.68, 0.64)];
    let estrelas = juntar(vagas.map(|(a, b)| estrela(d.entre(0.034, 0.060), d.f() * 70.0, vec2(a, b)))).mover(0.0, 0.0, 0.050).pintar(Mat::Louca, cor::hex(0xFFE9A8));
    let lua = chapa(&crescente(0.15, vec2(0.075, 0.045), 0.120), &[], 0.024, 0.008).mover(0.46, 0.78, 0.054).pintar(Mat::Louca, cor::hex(0xF6D98A));
    let dobradica = |s: f32| tubo(&[vec3(s * 0.52 - 0.10, 0.0, 0.03), vec3(s * 0.52 + 0.10, 0.0, 0.03)], |_| 0.035, 8, Ponta::Plana).pintar(Mat::Metal, OURO);
    let filete_fora = chapa(&moldura(0.065), &[moldura(0.095).to_vec()], 0.02, 0.004).mover(0.0, 0.0, -0.035).pintar(Mat::Madeira, BORDO);
    let sol = sol_nascente(x * 0.5 - 0.15, z - 0.28).girar_y(180.0).mover(0.0, 0.13, -0.043);
    juntar([costas, borda, filete, ceu, estrelas, lua, dobradica(1.0), dobradica(-1.0), filete_fora, sol]).girar_x(-14.0).mover(0.0, CAIXA.y + 0.005, -CAIXA.z * 0.5 - 0.02)
}

/// Cama de veludo capitonê, o palco e o mecanismo: cilindro de pinos raspando no pente de aço.
fn miolo() -> Malha {
    let (l, f) = (CAIXA.x - 0.16, CAIXA.z - 0.16);
    let veludo = superficie(16, 12, |u, v| {
        let (x, z) = ((u - 0.5) * l, (0.5 - v) * f);
        let gomo = ((x * 9.0 + z * 9.0).sin() * (x * 9.0 - z * 9.0).sin()).abs().sqrt();
        vec3(x, VELUDO - 0.05 + 0.05 * gomo, z)
    })
    .pintar(Mat::Feltro, cor::hex(0x96293A));
    let palco = torno(&[vec2(0.27, -0.06), vec2(0.27, -0.015), vec2(0.25, 0.0), vec2(0.0, 0.002)], 24, 50.0).mover_v(PALCO).pintar(Mat::Louca, CREME);
    let anel = rosca(0.262, 0.020, 24, 5).mover_v(PALCO - Vec3::Y * 0.018).pintar(Mat::Metal, OURO);
    let (cx, cz) = (-0.42, 0.06);
    let base = caixa(0.66, 0.05, 0.62, 0.011).mover(cx, VELUDO + 0.005, cz).pintar(Mat::Metal, cor::hex(0xD9A84C));
    let y = VELUDO + 0.13;
    let rolo = cilindro(0.115, 0.50, 0.012, 16).mover(0.0, -0.25, 0.0).girar_z(90.0).mover(cx, y, cz + 0.12);
    let mancais = juntar([-0.285, 0.285].map(|dx| caixa(0.035, 0.18, 0.13, 0.011).mover(cx + dx, VELUDO + 0.10, cz + 0.12)));
    let mut d = Dado::novo(9);
    let pinos = juntar((0..26).map(|k| {
        let a = d.entre(-0.3, 1.0) * PI;
        tubo(&[vec3(0.0, 0.10, 0.0), vec3(0.0, 0.142, 0.0)], |t| 0.011 - 0.005 * t, 4, Ponta::Aberta).girar_x(a.to_degrees() - 60.0).mover(cx - 0.215 + 0.0172 * k as f32, y, cz + 0.12)
    }));
    // Dentes do pente, do grave ao agudo.
    let dentes: Vec<Vec2> = (0..12).flat_map(|k| {
        let (x0, l) = (-0.23 + 0.0385 * k as f32, 0.17 - 0.007 * k as f32);
        [vec2(x0, 0.0), vec2(x0 + 0.004, l), vec2(x0 + 0.026, l), vec2(x0 + 0.030, 0.0)]
    }).collect();
    let mut perfil = vec![vec2(-0.25, -0.10), vec2(0.25, -0.10), vec2(0.25, 0.0)];
    perfil.extend(dentes.into_iter().rev());
    perfil.push(vec2(-0.25, 0.0));
    let pente = chapa(&perfil, &[], 0.022, 0.005).girar_x(90.0).mover(cx, y + 0.075, cz - 0.205).pintar(Mat::Metal, cor::hex(0xE4E8E8));
    let calco = caixa(0.50, 0.12, 0.10, 0.011).mover(cx, VELUDO + 0.10, cz - 0.255).pintar(Mat::Metal, cor::hex(0xD9A84C));
    let parafusos = juntar([-0.16, 0.16].map(|dx| prego(0.034).mover(cx + dx, y + 0.086, cz - 0.255)));
    // Pinos claros e de louça: em metal sobre metal pareceriam furos.
    juntar([veludo, palco, anel, base, rolo.com(mancais).pintar(Mat::Metal, OURO), pinos.pintar(Mat::Louca, cor::hex(0xFFEDB0)), pente, calco, parafusos])
}

/// Bailarino de louça na ponta do pé: barba, gorro e saiote. A origem é a ponta do sapato.
fn bailarino() -> Malha {
    let louca = |m: Malha, c: Vec3| m.pintar(Mat::Louca, c);
    let (rosa, vivo) = (cor::hex(0xF09DB0), cor::hex(0xD23B2A));
    let em = |l: &[(f32, f32, f32)]| l.iter().map(|&(x, y, z)| vec3(x, y, z)).collect::<Vec<_>>();
    let perna = tubo(&curva(&em(&[(0.0, 0.0, 0.0), (0.0, 0.07, 0.0), (0.0, 0.25, 0.0)]), 6), |t| 0.012 + 0.034 * t.sqrt(), 8, Ponta::Redonda);
    let dobrada = tubo(&curva(&em(&[(0.01, 0.125, 0.045), (0.09, 0.15, 0.05), (0.145, 0.195, 0.045), (0.09, 0.235, 0.02), (0.02, 0.26, 0.0)]), 9), |t| 0.016 + 0.024 * t, 7, Ponta::Redonda);
    let meia = |m: Malha, y: f32| louca(m, CREME).cada(|v| if v.p.y < y { v.cor = vivo });
    let pernas = meia(perna, 0.055).com(meia(dobrada, 0.137));
    let saiote = torno(&[(0.045, 0.235), (0.17, 0.225), (0.232, 0.250), (0.225, 0.268), (0.15, 0.272), (0.05, 0.300)].map(|(x, y)| vec2(x, y)), 26, 60.0).deformar(|p| p + Vec3::Y * 0.020 * (p.z.atan2(p.x) * 9.0).sin() * degrau(0.10, 0.23, p.x.hypot(p.z)));
    let corpo = louca(elipsoide(0.076, 0.095, 0.068, 3).mover(0.0, 0.345, 0.0), cor::hex(0x3F7FA8));
    let cabeca = louca(esfera(0.078, 4).mover(0.0, 0.475, 0.0), cor::PELE);
    let nariz = louca(esfera(0.026, 2).mover(0.0, 0.473, 0.078), cor::PELE_ROSADA);
    let olho = |s: f32| louca(esfera(0.012, 2).mover(s * 0.031, 0.494, 0.068), cor::hex(0x241A16));
    let barba = louca(elipsoide(0.066, 0.082, 0.042, 3).deformar(|p| vec3(p.x * (0.75 + 3.0 * p.y.max(-0.08)), p.y, p.z)).mover(0.0, 0.405, 0.050), cor::BARBA_BRANCA);
    let gorro = louca(tubo(&curva(&em(&[(0.0, 0.545, -0.010), (0.0, 0.61, -0.020), (0.015, 0.68, -0.040), (0.045, 0.73, -0.048)]), 7), |t| 0.076 * (1.0 - t).powf(0.8) + 0.010, 10, Ponta::Redonda), vivo);
    let aba = louca(rosca(0.070, 0.020, 14, 5).girar_x(-8.0).mover(0.0, 0.530, -0.006), CREME);
    // Os braços sobem em arco e as mãos ladeiam a ponta do gorro.
    let braco = |s: f32| {
        let p = em(&[(s * 0.06, 0.385, 0.0), (s * 0.155, 0.455, 0.015), (s * 0.185, 0.575, 0.025), (s * 0.115, 0.700, 0.035)]);
        louca(tubo(&curva(&p, 8), |t| 0.025 - 0.007 * t, 7, Ponta::Redonda), cor::hex(0x3F7FA8)).com(louca(esfera(0.025, 2).mover_v(p[3]), cor::PELE))
    };
    juntar([pernas, louca(saiote, rosa), corpo, cabeca, nariz, olho(1.0), olho(-1.0), barba, gorro, aba, braco(1.0), braco(-1.0)])
}

/// Manivela de arame grosso com punho de conta. Gira em X, do lado de −X.
fn manivela() -> Malha {
    let arame = tubo(&curva(&[vec3(0.10, 0.0, 0.0), vec3(-0.10, 0.0, 0.0), vec3(-0.17, 0.0, 0.0), vec3(-0.19, -0.05, 0.05), vec3(-0.19, -0.17, 0.17), vec3(-0.21, -0.21, 0.21), vec3(-0.34, -0.21, 0.21)], 18), |_| 0.028, 7, Ponta::Redonda).pintar(Mat::Metal, OURO);
    let conta = torno(&[(0.030, -0.09), (0.058, -0.07), (0.066, 0.0), (0.050, 0.075), (0.0, 0.09)].map(|(x, y)| vec2(x, y)), 12, 70.0).girar_z(90.0).mover(-0.33, -0.21, 0.21).pintar(Mat::MadeiraPintada, cor::hex(0xC4392B));
    let roseta = torno(&[vec2(0.085, 0.0), vec2(0.075, 0.03), vec2(0.0, 0.04)], 14, 50.0).girar_z(90.0).mover(0.015, 0.0, 0.0).pintar(Mat::Metal, OURO);
    juntar([arame, conta, roseta])
}

pub fn caixinha_musica() -> Modelo {
    let (x, z) = (CAIXA.x * 0.5, CAIXA.z * 0.5);
    // Chão em volta da caixa, só para semear o musgo.
    let volta = superficie(1, 1, |u, v| vec3((u - 0.5) * (CAIXA.x + 0.50), 0.0, (0.5 - v) * (CAIXA.z + 0.46)));
    // Uma trepadeira já tomou o canto direito.
    let galhinho = [vec3(x + 0.18, 0.0, z - 0.10), vec3(x + 0.06, 0.28, z - 0.16), vec3(x + 0.07, 0.55, z - 0.34), vec3(x + 0.05, 0.80, z - 0.52), vec3(x - 0.08, 0.83, z - 0.72)];
    let p = curva(&galhinho, 9);
    let hera = |k: usize, g: f32, t: f32| folha(0.19 * t, 0.16 * t, 0.25, 25.0, 4).pintar(Mat::Folha, cor::hex(0x5E9440)).dois_lados().vento(|p| p.x).girar_z(25.0).girar_y(g).mover_v(p[k]);
    let trepadeira = tubo(&p, |t| 0.022 - 0.010 * t, 5, Ponta::Redonda).pintar(Mat::Casca, cor::CASCA * 1.2).com(juntar([hera(1, -40.0, 0.9), hera(2, 30.0, 1.0), hera(3, -75.0, 1.1), hera(4, 20.0, 1.0), hera(5, -30.0, 1.05), hera(6, 70.0, 0.9), hera(7, -10.0, 0.95), hera(8, 170.0, 0.9)]));
    let mato = juntar([
        musgo_em(&volta, 6, 0.17, 5, |p, _| (p.x.abs() > x + 0.06 || p.z.abs() > z + 0.06) && p.z < z),
        samambaia(0.72, 7, 4).girar_y(160.0).mover(-0.72, 0.0, -z - 0.14),
        capim(8, 0.42, 6).mover(x + 0.12, 0.0, -0.30),
        capim(6, 0.30, 8).mover(-x - 0.10, 0.0, -0.36),
        cogu(0.115, cor::hex(0xD9702B), 0, [10.0, 0.0, 12.0], vec3(-0.66, 0.17, z + 0.17)),
        cogu(0.080, cor::hex(0xD9702B) * 1.1, 0, [14.0, 60.0, -8.0], vec3(-0.52, 0.11, z + 0.24)),
        seixo(vec3(0.24, 0.16, 0.20), 7).mover(0.62, 0.03, z + 0.18),
    ]);
    Modelo::novo("caixinha_musica", juntar([caixa_madeira(), tampa(), miolo(), trepadeira, mato]))
        .parte("bailarina", bailarino(), PALCO, Vec3::Y)
        .parte("manivela", manivela(), MANIVELA, Vec3::X)
        .ocupa(-0.40, 0.0, 0.72)
        .ocupa(0.40, 0.0, 0.72)
        .acabar(2.0, 0.4)
}
