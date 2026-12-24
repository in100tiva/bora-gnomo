//! Catapulta de colher de pau: trilhos de lápis sobre rodas de botão, pregadores segurando o eixo e
//! um carretel de guincho atrás. Atira para +Z.
use crate::oficina::*;
use forja::prelude::*;

/// Eixo do braço, onde as bocas dos pregadores mordem.
const EIXO: Vec3 = vec3(0.0, 1.70, 0.20);
/// Os dois trilhos, em x, e a altura do meio deles.
const TRILHO: f32 = 0.56;
const ALTURA: f32 = 0.50;
/// Inclinação do braço em repouso, em graus abaixo da horizontal.
const REPOUSO: f32 = 33.0;

const VIVA: Vec3 = cor::hex(0xC4392B);

/// Pregador de roupa em pé, pernas em y = 0 e boca para cima. O perfil fica no plano YZ.
fn pregador(c: Vec3, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    // Meia peça: por fora de baixo para cima, por dentro na volta, com a mordida redonda na boca.
    let perfil = [(0.150, 0.0), (0.265, 0.02), (0.250, 0.22), (0.160, 0.66), (0.140, 1.02), (0.062, 1.26), (0.012, 1.26), (0.012, 1.19), (0.048, 1.165), (0.062, 1.12), (0.048, 1.075), (0.012, 1.05), (0.012, 0.84), (0.055, 0.74), (0.045, 0.66)].map(|(x, y)| vec2(x, y));
    // O veio corre no comprido: só as faces largas da chapa precisam trocar a UV.
    let metade = |s: f32, c: Vec3, o: Vec2| chapa(&perfil, &[], 0.23, 0.022).pintar(Mat::Madeira, c).cada(|v| v.uv = o + if v.n.z.abs() > 0.7 { vec2(v.uv.y, v.uv.x) } else { v.uv }).girar_y(-90.0).escalar(1.0, 1.0, s);
    let (o1, o2) = (d.vec3(5.0).truncate(), d.vec3(5.0).truncate());
    let paus = metade(1.0, cor::variar(c, &mut d, 0.07), o1).com(metade(-1.0, cor::variar(c, &mut d, 0.07), o2));
    let aco = cor::hex(0xD9DDDB);
    let espiral = mola(0.062, 0.20, 3.2, 0.020, aco).girar_z(90.0).mover(0.10, 0.715, 0.0);
    // Os braços da mola abraçam a madeira por fora.
    let braco = |s: f32| fio(&[vec3(s * 0.10, 0.71, s * 0.06), vec3(s * 0.135, 0.80, s * 0.12), vec3(s * 0.12, 0.86, s * 0.170), vec3(-s * 0.12, 0.86, s * 0.170), vec3(-s * 0.135, 0.82, s * 0.10)], 0.020, 14, 6, Mat::Metal, aco);
    juntar([paus, espiral, braco(1.0), braco(-1.0)])
}

/// Colher de pau com a pedra no ponto. Desenhada deitada em −Z e depois tombada para o repouso.
fn braco() -> Malha {
    let pau = cor::hex(0xD29E63);
    let (bojo, longo) = (0.335, 0.43);
    let meio = 1.42;
    // Cabo no plano XY (corre em +X), que depois vira para −Z.
    let cabo = fita(&[vec3(-0.36, 0.0, 0.0), vec3(0.2, 0.015, 0.0), vec3(0.7, 0.0, 0.0), vec3(meio - longo * 0.75, -0.015, 0.0)], 14, 12, |t| vec2(0.105 - 0.040 * degrau(0.0, 0.5, t) + 0.05 * degrau(0.85, 1.0, t), 0.062 + 0.012 * t) * boleado(t.min(0.5), 0.05).max(0.05));
    // Concha: casca de elipse, funda por dentro e de beirada grossa.
    let casca = |r: f32, sobe: f32| move |u: f32, v: f32| {
        let (a, b) = (TAU * u, v * PI * 0.5);
        vec3(a.cos() * b.sin() * longo * r, sobe - b.cos() * 0.235 * r, a.sin() * b.sin() * bojo * r)
    };
    let fora = superficie(22, 5, casca(1.0, 0.05));
    let dentro = superficie(22, 5, casca(0.84, 0.05)).virar().cor(Vec3::splat(0.78));
    let beira = superficie(22, 2, |u, v| {
        let (a, r) = (TAU * u, 1.0 - 0.16 * v);
        vec3(a.cos() * longo * r, 0.05 + 0.018 * (PI * v).sin(), a.sin() * bojo * r)
    })
    .virar();
    let concha = juntar([fora, dentro, beira]).mover(meio, 0.0, 0.0);
    let colher = cabo.com(concha).pintar(Mat::Madeira, pau).tingir(|v| Vec3::splat(1.0 - 0.25 * degrau(meio - 0.2, meio + 0.4, v.p.x)));
    let pedra_ = seixo(vec3(0.36, 0.30, 0.33), 5).mover(meio - 0.02, 0.03, 0.02);
    // Cueiro de couro onde a colher atravessa o eixo, e a argola que o guincho puxa.
    let couro = caixa(0.34, 0.165, 0.27, 0.04).pintar(Mat::Couro, cor::COURO).com(juntar([-0.09f32, 0.09].map(|x| enrolado(0.112, 2, 0.017, 12, VIVA).girar_z(90.0).escalar(1.0, 0.72, 1.22).mover(x, 0.0, 0.0))));
    let argola = rosca(0.075, 0.018, 14, 5).girar_z(90.0).mover(meio + longo + 0.03, 0.03, 0.0).pintar(Mat::Metal, cor::LATAO * 1.5);
    juntar([colher, pedra_, couro, argola]).girar_y(90.0).girar_x(-REPOUSO)
}

/// Roda de botão olhando para +X, com um palito de fósforo de eixo.
fn rodas() -> Malha {
    let cores = [cor::hex(0x3F7FA8), cor::hex(0xE0A233), cor::hex(0xE0A233), cor::hex(0x3F7FA8)];
    juntar([(1.0, 1.02), (-1.0, 1.02), (1.0, -1.08), (-1.0, -1.08)].iter().zip(cores).enumerate().map(|(k, (&(s, z), c))| {
        let roda = botao_gordo(0.35, 4, c, cor::LINHA).girar_z(25.0 * k as f32).girar_y(s * 90.0).mover(s * 0.80, 0.345, z);
        let meio_eixo = capsula(vec3(0.0, 0.345, z), vec3(s * 0.93, 0.345, z), 0.046, 8).pintar(Mat::Madeira, cor::hex(0xE6C592)).cada(|v| if v.p.x.abs() > 0.87 { (v.mat, v.cor) = (Mat::Barro, VIVA) });
        roda.com(meio_eixo)
    }))
}

/// Carretel deitado que puxa a colher, com manivelas de fósforo.
fn guincho() -> Malha {
    let (y, z) = (ALTURA + 0.33, -1.52);
    let rolo = carretel(0.225, 0.74, cor::hex(0xE0BE8A), VIVA, 0.45).mover(0.0, -0.37, 0.0).girar_z(90.0);
    let eixo = capsula(Vec3::X * -0.80, Vec3::X * 0.80, 0.045, 8).pintar(Mat::Madeira, cor::hex(0xE6C592));
    let punho = |s: f32, g: f32| juntar([0.0, 90.0].map(|q| capsula(Vec3::Y * -0.27, Vec3::Y * 0.27, 0.034, 7).pintar(Mat::Madeira, cor::hex(0xE6C592)).cada(|v| if v.p.y.abs() > 0.215 { (v.mat, v.cor) = (Mat::Barro, VIVA) }).girar_x(g + q).mover(s * (0.73 + q * 0.0006), 0.0, 0.0)));
    // Orelhas de palito que seguram o eixo sobre os trilhos.
    let orelha = |s: f32| palito(0.62, 0.20, 0.06, cor::hex(0xD9B27C), 7).girar_x(90.0).girar_z(90.0).girar_y(90.0).mover(s * (TRILHO - 0.01), -0.13, 0.0);
    juntar([rolo, eixo, punho(1.0, 20.0), punho(-1.0, 58.0), orelha(1.0), orelha(-1.0)]).mover(0.0, y, z)
}

fn armacao() -> Malha {
    let trilho = |s: f32, m: Malha| m.mover(0.0, -1.5, 0.0).girar_x(90.0).mover(s * TRILHO, ALTURA, -0.10);
    let lapis_ = trilho(1.0, lapis(3.10, 0.115, cor::hex(0xE8B02E), true, true)).com(trilho(-1.0, lapis(3.02, 0.115, cor::hex(0x4F8A57), false, true).girar_y(30.0)));
    let pau = cor::hex(0xD9B27C);
    let topo = ALTURA + 0.115;
    let mut m = lapis_;
    for (z, s) in [(-1.12, 1u64), (-0.18, 2), (0.78, 3)] {
        m.somar(palito(1.52, 0.23, 0.065, pau, s).girar_y([3.0, -2.0, 2.0][s as usize - 1]).mover(0.0, topo + 0.012, z));
        for l in [-1.0, 1.0] {
            m.somar(xis(vec2(0.13, 0.13), 0.13, 0.019, cor::LINHA).mover(l * TRILHO, topo + 0.055, z));
        }
    }
    let base = topo - 0.05;
    for s in [-1.0, 1.0] {
        m.somar(pregador(cor::hex(0xE3BE8A), if s > 0.0 { 5 } else { 6 }).mover(s * TRILHO, base, EIXO.z));
        // Linha que prende as pernas do pregador ao trilho.
        for dz in [-0.21, 0.21] {
            m.somar(enrolado(0.135, 2, 0.019, 12, VIVA).girar_x(90.0).mover(s * TRILHO, ALTURA + 0.015, EIXO.z + dz));
        }
        // Escora de fósforo até o batente.
        m.somar(capsula(vec3(s * 0.46, topo, 1.02), vec3(s * 0.40, 2.13, 0.50), 0.052, 8).pintar(Mat::Madeira, cor::hex(0xE6C592)));
    }
    // Batente: rolha vestida com um pedaço de meia, para a pancada não acordar ninguém.
    let batente = rolha(0.135, 1.10, 3).mover(0.0, -0.55, 0.0).girar_z(90.0);
    let meia = tubo(&[-0.27, -0.24, -0.1, 0.1, 0.24, 0.27].map(|x| vec3(x, 0.0, 0.0)), |t| if t < 0.05 || t > 0.95 { 0.155 } else { 0.185 }, 14, Ponta::Aberta).pintar(Mat::Trico, cor::LINHA).cada(|v| if (0.10..0.17).contains(&v.p.x.abs()) || v.p.x.abs() < 0.035 { v.cor = VIVA });
    m.somar(batente.com(meia).mover(0.0, 2.14, 0.49));
    // Eixo do braço: prego comprido com novelo de linha torcida dos dois lados.
    let eixo = capsula(vec3(-0.80, 0.0, 0.0), vec3(0.80, 0.0, 0.0), 0.055, 9).pintar(Mat::Metal, cor::hex(0xC9CDCB)).com(torno(&[vec2(0.12, 0.0), vec2(0.12, 0.05), vec2(0.0, 0.07)], 14, 50.0).girar_z(90.0).mover(-0.78, 0.0, 0.0).pintar(Mat::Metal, cor::hex(0xC9CDCB)));
    let novelo = |s: f32| enrolado(0.105, 5, 0.024, 12, VIVA).girar_z(90.0).mover(s * 0.29, 0.0, 0.0);
    m.com(juntar([eixo, novelo(1.0), novelo(-1.0)]).mover_v(EIXO))
}

/// Tampinha de boca para cima, cheia de pedra.
fn municao() -> Malha {
    let mut d = Dado::novo(14);
    let prato = tampinha(0.44, Mat::Louca, cor::hex(0xC4392B)).girar_x(180.0).mover(0.0, 0.44 * 0.38, 0.0);
    let monte = juntar((0..11).map(|k| {
        let (a, q, y) = if k < 7 { (TAU * k as f32 / 7.0, 0.235, 0.17) } else if k < 10 { (TAU * k as f32 / 3.0 + 0.4, 0.11, 0.29) } else { (0.0, 0.0, 0.41) };
        let t = d.entre(0.18, 0.25);
        seixo(vec3(t, t * 0.8, t * 0.9), 60 + k).girar_y(d.f() * 360.0).mover(a.cos() * q, y, a.sin() * q)
    }));
    prato.com(monte)
}

/// Bandeirinha de palito de dente que marca o lado do vento.
fn bandeira() -> Malha {
    let mastro = capsula(Vec3::ZERO, Vec3::Y * 0.78, 0.022, 6).pintar(Mat::Madeira, cor::hex(0xE6C592));
    let pano = superficie(8, 3, |u, v| vec3(0.015 + 0.44 * u, 0.76 - 0.30 * v * (1.0 - u) - 0.15 * u, 0.045 * (u * 6.0).sin() * u)).dois_lados().pintar(Mat::Feltro, cor::hex(0xE0A233)).vento(|p| p.x * 1.2);
    mastro.com(pano)
}

pub fn catapulta() -> Modelo {
    // O fio do guincho termina num gancho de alfinete perto da colher.
    let puxa = fio(&[vec3(0.05, ALTURA + 0.44, -1.44), vec3(0.03, ALTURA + 0.40, -1.36), vec3(0.0, ALTURA + 0.33, -1.27)], 0.022, 6, 6, Mat::Corda, VIVA);
    let calco = |x: f32, z: f32, g: f32| rolha(0.14, 0.28, 8).girar_x(90.0).girar_y(90.0 + g).mover(x, 0.13, z);
    let m = juntar([armacao(), rodas(), guincho(), puxa, municao().mover(-1.32, 0.0, -0.62), bandeira().girar_z(5.0).mover(-TRILHO - 0.06, 1.74, EIXO.z), calco(0.66, 1.46, 4.0), calco(-0.66, 1.46, -6.0)]);
    let solta = seixo(vec3(0.20, 0.15, 0.17), 3).mover(-1.02, 0.06, -1.10).com(seixo(vec3(0.15, 0.12, 0.13), 4).mover(-1.72, 0.05, -0.30));
    Modelo::novo("catapulta", m.com(solta))
        .parte("braco", braco(), EIXO, Vec3::X)
        .ponto("posto1", vec3(0.0, 0.0, -2.25), 0.0)
        .ocupa(0.0, 0.75, 0.95)
        .ocupa(0.0, -0.80, 0.95)
        .ocupa(-1.32, -0.62, 0.45)
        .acabar(0.75, 0.5)
}
