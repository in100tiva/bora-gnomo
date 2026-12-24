//! Ponte feita de uma régua escolar quebrada no 13. 5,4 u de comprido, 0,95 u de largo, 0,45 u no meio.
//! Materiais: madeira, latão, pedra, palito de fósforo e barbante.
//! História: alguém deixou a vara pescando sozinha, e uma criança rabiscou um gnomo na régua.
use crate::achados::PRETO;
use crate::oficina::*;
use forja::prelude::*;

const LARG: f32 = 0.95;
const ESP: f32 = 0.085;
/// Um centímetro da régua, e onde fica o zero.
const CM: f32 = 0.40;
const ZERO: f32 = -2.56;

/// Altura de quem anda na ponte em `x`: chega ao chão em x = ±2,9.
fn piso(x: f32) -> f32 {
    0.45 * (1.0 - (x / 2.9).powi(2))
}

/// Verga a régua: de reta em y = 0 para o arco da ponte.
fn vergar(p: Vec3) -> Vec3 {
    vec3(p.x, p.y + piso(p.x), p.z)
}

pub fn ponte_regua() -> Modelo {
    let malha = juntar([regua(), pilares(), corrimao(), vara_de_pesca()]);
    let mut m = Modelo::novo("ponte_regua", malha).ponto("lado1", vec3(-2.9, 0.0, 0.0), 90.0).ponto("lado2", vec3(2.9, 0.0, 0.0), 270.0);
    // Serve para o mato não furar a régua; o caminho dos gnomos passa por cima.
    for k in -3..=3 {
        m = m.ocupa(0.8 * k as f32, 0.0, 0.52);
    }
    m.acabar(0.35, 0.6)
}

/// Onde a parte inteira acaba e começam as lascas.
const EMENDA: f32 = 2.16;

/// A ponta partida vista de cima (Y para o fundo), em sentido anti-horário.
fn lascas() -> Vec<Vec2> {
    let z = LARG * 0.5;
    [(EMENDA, -z), (2.36, -z), (2.70, -0.41), (2.47, -0.34), (2.84, -0.25), (2.55, -0.15), (2.69, -0.07), (2.42, 0.02), (2.76, 0.11), (2.52, 0.19), (2.62, 0.29), (2.33, 0.37), (2.44, z), (EMENDA, z)].map(|(x, y)| vec2(x, y)).to_vec()
}

/// Se o ponto cai dentro do contorno.
fn dentro(p: Vec2, borda: &[Vec2]) -> bool {
    let n = borda.len();
    let cruza = |k: usize| {
        let (a, b) = (borda[k], borda[(k + 1) % n]);
        (a.y > p.y) != (b.y > p.y) && p.x < a.x + (b.x - a.x) * (p.y - a.y) / (b.y - a.y)
    };
    (0..n).filter(|k| cruza(*k)).count() % 2 == 1
}

fn regua() -> Malha {
    let (z, q) = (LARG * 0.5, 0.016);
    let (madeira, viva) = (cor::hex(0xCFA362), cor::hex(0xEBD0A0));
    // Seção da régua, com as quinas gastas; varre da cabeceira até a emenda.
    let secao = [(z, -q), (z - q, 0.0), (0.24, 0.0), (0.02, 0.0), (-0.16, 0.0), (-0.32, 0.0), (q - z, 0.0), (-z, -q), (-z, q - ESP), (0.0, -ESP), (z, q - ESP), (z, -q)];
    let corpo = superficie(secao.len() - 1, 20, |u, v| {
        let (zz, y) = secao[(u * (secao.len() - 1) as f32).round() as usize];
        vec3(EMENDA - (EMENDA + 2.70) * v, y, zz)
    })
    .normais(35.0);
    let testa = chapa(&[vec2(-z, -ESP), vec2(z, -ESP), vec2(z, -q), vec2(z - q, 0.0), vec2(q - z, 0.0), vec2(-z, -q)], &[], 0.01, 0.001).girar_y(-90.0).mover(-2.70, 0.0, 0.0);
    let ponta = chapa(&lascas(), &[], ESP, 0.011).girar_x(-90.0).mover(0.0, -ESP * 0.5, 0.0);
    let mut m = juntar([corpo, testa, ponta]).cada(|v| v.uv = if v.n.y.abs() > 0.5 { vec2(v.p.x, v.p.z) } else { vec2(v.p.x, v.p.y) }).pintar(Mat::Madeira, madeira);
    // Lascas soltas, umas para cima e outras para baixo.
    let mut d = Dado::novo(13);
    for k in 0..9 {
        let zz = -0.40 + 0.095 * k as f32;
        let (x0, l, sobe) = (d.entre(2.28, 2.42), d.entre(0.20, 0.42), d.mm(0.09));
        m.somar(tubo(&[vec3(x0, -ESP * 0.5, zz), vec3(x0 + l * 0.6, -ESP * 0.5 + sobe * 0.4, zz + d.mm(0.02)), vec3(x0 + l, -ESP * 0.5 + sobe, zz + d.mm(0.03))], |t| 0.030 * (1.0 - t * 0.85), 5, Ponta::Redonda).pintar(Mat::Madeira, viva));
    }
    let m = m.tingir(|v| {
        // Trilha gasta de tanto passar, ponta partida ainda clara e barro nas duas cabeceiras.
        let trilha = degrau(0.24, 0.0, (v.p.z + 0.16).abs()) * (0.16 + 0.10 * ruido3(v.p * 2.0, 2));
        let mancha = degrau(0.05, 0.45, ruido3(v.p * 1.6, 7)) * 0.38;
        let partido = degrau(2.25, 2.50, v.p.x + 0.12 * ruido3(v.p * 6.0, 4)) * f32::from(v.cor.x < 0.8);
        let barro = degrau(1.7, 2.7, v.p.x.abs() + 0.40 * ruido3(v.p * 2.2, 5)) * (1.0 - partido) * 0.65;
        (Vec3::ONE * (1.0 + trilha - mancha)).lerp(viva / madeira, partido).lerp(vec3(0.50, 0.40, 0.31), barro)
    });
    let borda = lascas();
    let tinta = marcas().com(rabisco()).manter(|p| p.x < EMENDA || dentro(vec2(p.x, -p.z), &borda)).mover(0.0, 0.009, 0.0);
    juntar([m, tinta, fita_de_latao(), percevejo().mover(-2.52, 0.0, -0.27), tala()]).deformar(vergar)
}

/// Barbante enrolado na régua para a rachadura não andar.
fn tala() -> Malha {
    const VOLTAS: usize = 5;
    let (z, g) = (LARG * 0.5 + 0.045, 0.021);
    let volta = [(z, 0.012), (z * 0.5, 0.017), (-z * 0.5, 0.017), (-z, 0.012), (-z, -ESP - 0.012), (0.0, -ESP - 0.017), (z, -ESP - 0.012)];
    let linha: Vec<Vec3> = (0..VOLTAS * volta.len() + 1)
        .map(|k| {
            let (zz, y) = volta[k % volta.len()];
            let t = k as f32 / volta.len() as f32;
            vec3(EMENDA - 0.10 + 0.043 * t + 0.018 * (k as f32 * 1.7).sin(), y, zz)
        })
        .collect();
    tubo(&linha, |_| g, 5, Ponta::Redonda).pintar(Mat::Corda, cor::LINHO)
}

/// Riscos e números, de 0 a 13, para quem lê da beira de latão.
fn marcas() -> Malha {
    let beira = LARG * 0.5 - 0.075;
    let mut m = Malha::nova();
    for k in 0..=52 {
        let x = ZERO + k as f32 * CM * 0.25;
        let (l, w) = if k % 4 == 0 { (0.28, 0.030) } else if k % 2 == 0 { (0.22, 0.022) } else { (0.12, 0.020) };
        m.somar(traco(&[vec2(x, -beira), vec2(x, l - beira)], w));
    }
    for n in 0..=13 {
        m.somar(numero(n, 0.20, 0.036).mover(ZERO + n as f32 * CM, 0.30 - beira, 0.0));
    }
    // A tinta falhou onde mais se pisa.
    let m = m.refinar(0.09).manter(|p| ruido3(p * 5.0, 34) + 0.5 * ruido3(p * 17.0, 32) < 0.60);
    m.girar_x(-90.0).pintar(Mat::Barro, PRETO)
}

/// Um gnomo desenhado a caneta azul por alguma criança.
fn rabisco() -> Malha {
    let w = 0.020;
    let linhas = [
        vec![vec2(-0.10, 0.0), vec2(0.01, 0.24), vec2(0.11, 0.01), vec2(-0.12, 0.0)],
        arco(vec2(0.0, 0.0), vec2(0.10, 0.12), 180.0, 360.0, 8),
        arco(vec2(0.0, -0.04), vec2(0.045, 0.035), 200.0, 340.0, 4),
        vec![vec2(-0.045, -0.018), vec2(-0.035, -0.030)],
        vec![vec2(0.045, -0.018), vec2(0.035, -0.030)],
    ];
    juntar(linhas.iter().map(|t| traco(t, w))).girar_z(9.0).girar_x(-90.0).mover(1.46, 0.0, -0.27).pintar(Mat::Barro, cor::hex(0x3E5C96))
}

/// Fita de latão da beira, que descolou e enrolou depois da quebra.
fn fita_de_latao() -> Malha {
    let (y, z) = (-0.010, LARG * 0.5 + 0.016);
    let mut linha: Vec<Vec3> = (0..=16).map(|k| vec3(-2.70 + 5.10 * k as f32 / 16.0, y, z)).collect();
    // Sobe em gancho aberto e pende para fora da ponte.
    let c = vec3(2.48, y + 0.30, z);
    linha.extend((1..=9).map(|k| {
        let (a, r) = ((-90.0 + 25.0 * k as f32).to_radians(), 0.30 - 0.020 * k as f32);
        c + vec3(a.cos() * r, a.sin() * r, 0.012 * (k * k) as f32 * 0.3)
    }));
    tubo(&linha, |_| 0.036, 4, Ponta::Plana).normais(40.0).pintar(Mat::Metal, cor::hex(0xC79A3C))
}

/// Percevejo de latão que prende a cabeceira.
fn percevejo() -> Malha {
    torno(&[vec2(0.135, 0.002), vec2(0.13, 0.022), vec2(0.085, 0.050), vec2(0.0, 0.062)], 16, 80.0).pintar(Mat::Metal, cor::LATAO)
}

/// Pedras empilhadas dos dois lados e um cavalete de fósforos no meio.
fn pilares() -> Malha {
    let mut m = Malha::nova();
    // Encosta o topo da pedra em `alto`.
    let ate = |p: Malha, alto: f32| {
        let h = p.limites().1.y;
        p.mover(0.0, alto - h, 0.0)
    };
    for (s, semente) in [(-1.0f32, 70), (1.0, 80)] {
        let x = 1.32 * s;
        let baixo = piso(x + 0.24 * s) - ESP;
        m.somar(ate(calhau(vec3(0.62, 0.28, 1.02), semente).girar_y(8.0 * s), 0.08).mover(x, 0.0, 0.02));
        m.somar(ate(calhau(vec3(0.46, 0.26, 0.88), semente + 1).girar_y(-6.0 * s), baixo + 0.012).mover(x, 0.0, -0.02));
        m.somar(ate(calhau(vec3(0.34, 0.30, 0.36), semente + 2), 0.12).mover(x - 0.44 * s, 0.0, 0.42));
        m.somar(seixo(vec3(0.24, 0.18, 0.22), semente + 3).mover(x + 0.40 * s, -0.06, 0.46));
    }
    let musgo = musgo_em(&m, 4, 0.12, 3, |p, _| p.z > 0.30 || p.y < 0.05);
    m.somar(musgo);
    // Cavalete: fósforos cruzados, com a cabeça no barro.
    let baixo = piso(0.0) - ESP;
    for z in [-0.33, 0.33] {
        m.somar(palito(vec3(0.20, baixo + 0.01, z), vec3(-0.24, -0.28, z), false, 5));
        m.somar(palito(vec3(-0.19, baixo, z + 0.05), vec3(0.25, -0.28, z + 0.07), z > 0.0, 6));
        m.somar(enrolado(vec3(-0.05, 0.05, z + 0.03), vec3(0.06, 0.09, z + 0.03), 0.075, 3.0, 0.016));
    }
    m
}

/// Cinco fósforos fincados na beira de trás e o barbante que passa por eles.
fn corrimao() -> Malha {
    let z = -LARG * 0.5 - 0.055;
    // Posição, altura, tombo em X e se está queimado.
    let postes = [(-2.15f32, 0.62, -0.05, false), (-1.12, 0.66, 0.03, true), (-0.02, 0.64, -0.02, false), (1.06, 0.68, 0.05, false), (2.02, 0.58, 0.16, true)];
    let mut m = Malha::nova();
    let mut nos = vec![];
    for (k, &(x, h, tomba, queimado)) in postes.iter().enumerate() {
        let (pe, topo) = (vec3(x, -0.24, z), vec3(x + tomba, piso(x) + h, z - 0.03));
        m.somar(palito(pe, topo, queimado, 90 + k as u64));
        // Amarrado na régua e no corrimão.
        let eixo = (topo - pe).normalize();
        let beira = pe + eixo * (piso(x) - ESP * 0.5 - pe.y);
        m.somar(enrolado(beira - eixo * 0.035, beira + eixo * 0.035, 0.062, 2.6, 0.018));
        let no = topo - eixo * 0.17;
        m.somar(enrolado(no - eixo * 0.03, no + eixo * 0.03, 0.062, 2.0, 0.020));
        nos.push(no + Vec3::Z * 0.055);
    }
    for (k, w) in nos.windows(2).enumerate() {
        m.somar(tubo(&pendurada(w[0], w[1], [0.05, 0.03, 0.08, 0.04][k], 11), |_| 0.024, 5, Ponta::Aberta).pintar(Mat::Corda, cor::LINHO));
    }
    // Pontas que sobraram, uma de cada lado.
    let (a, b) = (nos[0], nos[4]);
    m.somar(fio(&[a, a + vec3(-0.12, -0.10, 0.04), a + vec3(-0.13, -0.32, 0.05), a + vec3(-0.18, -0.46, 0.08)], 0.024, 9, 5));
    m.com(fio(&[b, b + vec3(0.13, -0.04, 0.03), b + vec3(0.22, -0.24, 0.02), b + vec3(0.36, -0.40, 0.06)], 0.024, 9, 5))
}

/// Vara de graveto pescando sozinha, com o cabo preso numa pedra.
fn vara_de_pesca() -> Malha {
    let p0 = vec3(-0.62, piso(-0.62) + 0.03, 0.10);
    let ponta = vec3(-0.30, 1.05, 1.36);
    let vara = tubo(&curva(&[p0, vec3(-0.52, 0.66, 0.62), vec3(-0.40, 0.92, 1.06), ponta], 12), |t| 0.030 - 0.018 * t, 6, Ponta::Redonda).pintar(Mat::Casca, cor::hex(0x9A7A52));
    let agua = vec3(-0.27, -0.06, 1.42);
    let linha = tubo(&[ponta, ponta.lerp(agua, 0.5) + vec3(0.02, 0.0, 0.03), agua], |_| 0.009, 4, Ponta::Redonda).pintar(Mat::Corda, cor::LINHA);
    let boia = |de: f32, ate: f32, c: Vec3| {
        let perfil: Vec<Vec2> = (0..=4).map(|k| (de + (ate - de) * k as f32 / 4.0).to_radians()).map(|a| vec2(a.cos() * 0.075, a.sin() * 0.075)).collect();
        torno(&perfil, 10, 90.0).pintar(Mat::Louca, c)
    };
    let boia = boia(-90.0, 0.0, cor::LINHA).com(boia(0.0, 90.0, cor::FELTRO_VERMELHO)).girar_z(14.0).mover_v(agua);
    juntar([vara, linha, boia, seixo(vec3(0.24, 0.17, 0.20), 7).mover(-0.60, piso(-0.6), 0.20)])
}
