//! O estoque ao lado do galpão. Cada um tem uma base sempre à vista e seis montes, n1 a n6, que o jogo
//! mostra conforme a vila guarda. O pivô de cada monte fica no meio da base dele.
//!
//! Lenha: feixes rachados sobre palitos de picolé, um deles ainda sujo de framboesa.
//! Cogumelo: cesto de palha forrado com pano de prato. Tralha: tampa de geleia virada com achados.
use crate::cogumelo::*;
use crate::oficina::*;
use forja::prelude::*;

/// Põe os seis montes como partes, com o pivô no meio da base de cada um.
fn empilhar(m: Modelo, montes: [Malha; 6]) -> Modelo {
    ["n1", "n2", "n3", "n4", "n5", "n6"].into_iter().zip(montes).fold(m, |m, (nome, monte)| {
        let (a, b) = monte.limites();
        let pivo = vec3((a.x + b.x) * 0.5, a.y, (a.z + b.z) * 0.5);
        m.parte(nome, monte.mover_v(-pivo), pivo, Vec3::Y)
    })
}

// ---------- lenha ----------

pub fn lenha() -> Modelo {
    let mut base = Malha::nova();
    for (k, x) in [-0.72f32, 0.02, 0.74].into_iter().enumerate() {
        base.somar(deitar(crate::oficina::lenha(1.12, 0.062, 360.0, 70 + k as u64), vec3(x, 0.05, -0.56), vec3(x + 0.03, 0.05, 0.56), Vec3::Y));
    }
    for (k, z) in [-0.45, -0.22, 0.01, 0.24, 0.46].into_iter().enumerate() {
        let framboesa = if k == 4 { 1.0 } else { 0.0 };
        let torto = [0.02, -0.03, 0.01, 0.04, -0.02][k];
        base.somar(deitar(palito(2.12, 0.20, framboesa, k as u64), vec3(-1.06, 0.13, z - torto), vec3(1.06, 0.13, z + torto), Vec3::Y));
    }
    // De baixo para cima: três, dois, um.
    let lugar = [(-0.67, 0.15, 0.02, 3.0), (0.0, 0.15, -0.05, -4.0), (0.66, 0.15, 0.04, 2.0), (-0.34, 0.49, -0.02, -6.0), (0.35, 0.49, 0.05, 5.0), (0.02, 0.83, 0.0, -9.0)];
    let mut k = 0;
    let montes = lugar.map(|(x, y, z, giro)| {
        k += 1;
        feixe(k as usize % 3, 1.10 + 0.06 * ((k * 5 % 3) as f32 - 1.0), k).girar_z([2.0, -2.0, 1.0][k as usize % 3]).girar_y(giro).mover(x, y, z)
    });
    empilhar(Modelo::novo("estoque_lenha", base), montes).ocupa(-0.55, 0.0, 0.62).ocupa(0.55, 0.0, 0.62).acabar(0.5, 0.6)
}

/// Palito de picolé deitado em X. `suco` pinta a ponta que segurava o sorvete.
fn palito(comp: f32, larg: f32, suco: f32, semente: u64) -> Malha {
    let mut d = Dado::novo(semente + 300);
    let c = cor::variar(cor::hex(0xCDAE80), &mut d, 0.12);
    let (l, r) = (comp * 0.5 - larg * 0.5, larg * 0.5);
    let volta: Vec<Vec2> = (0..12).map(|k| Vec2::from_angle(PI * (k as f32 + 0.5) / 6.0 - PI * 0.5) * r).map(|q| q + vec2(l * q.x.signum(), 0.0)).collect();
    chapa(&volta, &[], 0.045, 0.011)
        .refinar(0.6)
        .pintar(Mat::Madeira, c)
        .deslocar_uv(d.f() * 5.0, d.f() * 5.0)
        .girar_x(-90.0)
        .tingir(|v| Vec3::ONE.lerp(vec3(0.95, 0.42, 0.44), suco * degrau(0.10, 0.75, 0.2 * ruido3(v.p * 4.0, 3) - v.p.x)))
        .deformar(|p| p + Vec3::Y * 0.02 * (p.x * 2.2 + semente as f32).sin())
}

/// Paus de um feixe: centro (x, y), raio, abertura e giro.
type Pau = (f32, f32, f32, f32, f32);
const FEIXES: [[Pau; 5]; 3] = [
    [(-0.21, 0.12, 0.12, 360.0, 0.0), (0.02, 0.12, 0.20, 118.0, 176.0), (0.23, 0.115, 0.115, 360.0, 60.0), (-0.11, 0.30, 0.20, 112.0, 24.0), (0.13, 0.305, 0.11, 360.0, 200.0)],
    [(-0.21, 0.12, 0.20, 128.0, 196.0), (0.03, 0.11, 0.11, 360.0, 0.0), (0.23, 0.12, 0.20, 110.0, 158.0), (-0.07, 0.31, 0.12, 360.0, 90.0), (0.16, 0.30, 0.20, 104.0, -32.0)],
    [(-0.21, 0.12, 0.19, 150.0, 168.0), (0.02, 0.12, 0.20, 112.0, 188.0), (0.24, 0.12, 0.12, 360.0, 30.0), (-0.09, 0.31, 0.20, 130.0, 8.0), (0.15, 0.31, 0.19, 108.0, -14.0)],
];

/// Feixe de lenha ao longo de Z, com o corte para +Z, base em y = 0 e dois barbantes justos.
fn feixe(tipo: usize, comp: f32, semente: u64) -> Malha {
    let mut d = Dado::novo(semente + 50);
    let mut m = Malha::nova();
    for (k, (x, y, r, abre, giro)) in FEIXES[tipo].into_iter().enumerate() {
        // Meio da fatia, para girar em torno dele.
        let meio = if abre < 359.0 { r * 0.667 * (abre * 0.5).to_radians().sin() / (abre * 0.5).to_radians() } else { 0.0 };
        let pau = crate::oficina::lenha(comp * d.entre(0.90, 1.04), r, abre, semente * 10 + k as u64);
        m.somar(pau.mover(0.0, -meio, 0.0).girar_y(-90.0).girar_z(giro + d.mm(8.0)).mover(x, y, d.mm(0.05)));
    }
    let volta = |z: f32| {
        // Contorno mais apertado que abraça os paus nesta altura do feixe.
        let perto: Vec<Vec2> = m.v.iter().filter(|v| (v.p.z - z).abs() < 0.2).map(|v| v.p.truncate()).collect();
        let mut p: Vec<Vec3> = (0..20)
            .map(|k| Vec2::from_angle(TAU * k as f32 / 20.0))
            .map(|u| *perto.iter().max_by(|a, b| a.dot(u).total_cmp(&b.dot(u))).unwrap() + u * 0.012)
            .map(|q| q.extend(z + 0.10 * q.x))
            .collect();
        p.dedup_by(|a, b| a.distance(*b) < 0.02);
        p.push(p[0]);
        let no = p.iter().copied().max_by(|a, b| a.y.total_cmp(&b.y)).unwrap();
        barbante(&p, 0.026, cor::LINHO).com(elipsoide(0.05, 0.035, 0.045, 2).mover_v(no).pintar(Mat::Corda, cor::LINHO))
    };
    let cordas = volta(-0.27 * comp).com(volta(0.25 * comp));
    m.com(cordas)
}

// ---------- cogumelo ----------

pub fn cogumelos() -> Modelo {
    // Receita, altura, x, y, z, quanto tomba para fora.
    type Pe = (&'static Receita, f32, f32, f32, f32, f32);
    const VERMELHO: Receita = Receita { pinta: Pinta::Bolotas(6), anel: false, ..AMANITA };
    const PARDO: Receita = Receita { pinta: Pinta::Bolotas(4), anel: false, ..PARASSOL };
    // Um grande na diagonal, um pequeno no vão da beira e outro no miolo; os dois últimos coroam.
    let montes: [[Pe; 3]; 6] = [
        [(&PORCINI, 0.48, -0.25, 0.07, 0.22, 27.0), (&SININHO, 0.38, -0.44, 0.09, -0.02, 31.0), (&BOTAO, 0.30, -0.10, 0.07, 0.10, 8.0)],
        [(&BOTAO, 0.45, 0.27, 0.07, 0.22, 27.0), (&AMEIXA, 0.34, 0.0, 0.09, 0.38, 29.0), (&PORCINI, 0.32, 0.12, 0.07, 0.08, 8.0)],
        [(&AMEIXA, 0.45, 0.25, 0.07, -0.22, 27.0), (&CANTARELO, 0.36, 0.43, 0.09, 0.0, 28.0), (&BOTAO, 0.30, 0.10, 0.07, -0.12, 8.0)],
        [(&CANTARELO, 0.45, -0.25, 0.07, -0.22, 25.0), (&PARDO, 0.34, 0.0, 0.09, -0.34, 24.0), (&SININHO, 0.32, -0.12, 0.07, -0.08, 8.0)],
        [(&PORCINI, 0.48, -0.20, 0.27, 0.08, 16.0), (&BOTAO, 0.36, -0.30, 0.28, -0.20, 26.0), (&CANTARELO, 0.38, 0.03, 0.28, 0.27, 24.0)],
        [(&VERMELHO, 0.52, 0.16, 0.32, -0.07, 12.0), (&AMEIXA, 0.34, 0.36, 0.28, 0.14, 26.0), (&PARDO, 0.36, 0.0, 0.32, -0.29, 22.0)],
    ];
    let mut s = 0;
    let montes = montes.map(|monte| {
        juntar(monte.map(|(r, alto, x, y, z, tomba)| {
            s += 1;
            let fora = vec3(x, 0.0, z).normalize();
            let (sn, cs) = f32::to_radians(tomba).sin_cos();
            brotar(r, alto, 12, s).girar_y(s as f32 * 77.0).apontar_y(Vec3::Y * cs + fora * sn).mover(x, y, z)
        }))
    });
    empilhar(Modelo::novo("estoque_cogumelo", cesto()), montes).ocupa(0.0, 0.0, 0.92).acabar(0.4, 0.5)
}

/// Cesto oval de palha com borda trançada, duas alças e um pano de prato forrando.
fn cesto() -> Malha {
    let oval = |r: f32, a: f32, y: f32| vec3(r * 1.06 * a.cos(), y + 0.02 * (a * 2.0 + 0.6).cos() * y / 0.5, r * 0.94 * a.sin());
    let raio = |t: f32| 0.60 + 0.24 * t.powf(0.6);
    let fora = superficie(28, 5, |u, v| oval(raio(v) * (1.0 + 0.02 * ruido3(vec3(u * 9.0, v * 2.0, 1.0), 4)), -u * TAU, 0.50 * v)).pintar(Mat::Palha, cor::hex(0xB98A4E));
    let forro = superficie(24, 5, |u, t| {
        let a = u * TAU;
        let r = if t < 0.4 { 0.01 + 0.545 * t / 0.4 } else { raio((t - 0.4) / 0.6) - 0.045 };
        oval(r, a, 0.05 + 0.46 * ((t - 0.4) / 0.6).max(0.0) + 0.012 * (a * 7.0).sin() * t)
    })
    .pintar(Mat::Linho, cor::hex(0xE4DAC4));
    // Trança da borda: dois fios que se enroscam.
    let tranca = juntar([0.0, PI].map(|f| {
        let p: Vec<Vec3> = (0..=44)
            .map(|k| TAU * k as f32 / 44.0)
            .map(|a| oval(0.84 + 0.030 * (a * 13.0 + f).cos(), a, 0.50 + 0.030 * (a * 13.0 + f).sin()))
            .collect();
        tubo(&p, |_| 0.040, 5, Ponta::Aberta)
    }))
    .pintar(Mat::Corda, cor::hex(0xC79A5C));
    let alca = juntar([-1.0f32, 1.0].map(|s| {
        let p = [vec3(0.80, 0.34, -0.24), vec3(0.99, 0.62, -0.20), vec3(1.05, 0.72, 0.0), vec3(0.99, 0.62, 0.20), vec3(0.80, 0.34, 0.24)].map(|p| vec3(p.x * s, p.y, p.z));
        barbante(&curva(&p, 13), 0.042, cor::hex(0xB4834A))
    }));
    let roda = superficie(24, 3, |u, v| oval(0.605 + 0.028 * (PI * v).sin(), -u * TAU, 0.09 * v)).pintar(Mat::Corda, cor::hex(0x9A6E3C));
    juntar([fora, forro, tranca, alca, roda, pano_de_prato()])
}

/// Ponta do pano que escapa por cima da borda, com uma barra vermelha rente a cada beira.
fn pano_de_prato() -> Malha {
    let mut k = 0;
    superficie(9, 9, |u, v| {
        // Começa dentro do cesto, passa por cima da borda e cai em bico do lado de fora.
        let larg = 0.44 * (1.0 - 0.86 * degrau(0.42, 1.0, v));
        let a = 2.30 + (u - 0.5) * -2.0 * larg + 0.10 * v;
        let p = no_perfil(&[vec3(0.74, 0.36, 0.0), vec3(0.80, 0.50, 0.0), vec3(0.85, 0.565, 0.0), vec3(0.915, 0.51, 0.0), vec3(0.90, 0.38, 0.0), vec3(0.885, 0.24, 0.0), vec3(0.88, 0.14, 0.0)], v);
        let prega = 0.024 * (u * 17.0).sin() * degrau(0.45, 0.8, v);
        vec3((p.x + prega) * 1.06 * a.cos(), p.y, (p.x + prega) * 0.94 * a.sin())
    })
    .cada(|v| {
        let barra = matches!(k % 10, 1 | 8);
        k += 1;
        (v.mat, v.cor) = (Mat::Linho, if barra { cor::hex(0xA8402F) } else { cor::hex(0xE4DAC4) });
    })
    .dois_lados()
}

// ---------- tralha ----------

const FERRUGEM: Vec3 = cor::hex(0x8A5A3C);

pub fn tralha() -> Modelo {
    let engrenagem = roda_dentada(0.52, 13, 0.07, 4, cor::LATAO).girar(olhar(vec3(0.155, 0.98, 0.115), Vec3::NEG_Z)).mover(-0.36, 0.175, -0.27);
    let catraca = roda_dentada(0.30, 9, 0.17, 0, cor::hex(0x86807A)).girar_z(12.0).girar(olhar(vec3(-0.18, 0.33, 0.93), Vec3::Y)).mover(0.42, 0.345, 0.01);
    // Um lado no fundo da tampa, o outro nos dentes da engrenagem.
    let botao = botao_de_casaco(0.35).girar(olhar(vec3(-0.06, 0.965, 0.25), Vec3::NEG_Z)).mover(-0.38, 0.167, 0.30);
    let montes = [engrenagem, mola().girar_z(-4.0).girar_x(-3.0).mover(0.42, 0.05, -0.36), botao, chave(), catraca, parafuso()];
    empilhar(Modelo::novo("estoque_tralha", tampa_de_geleia()), montes).ocupa(0.0, 0.0, 0.95).acabar(0.4, 0.5)
}

/// Tampa de vidro de geleia virada para cima: esmalte vermelho por fora, dourado por dentro.
fn tampa_de_geleia() -> Malha {
    let perfil = [(0.86, 0.0), (0.925, 0.03), (0.935, 0.07), (0.935, 0.19), (0.955, 0.225), (0.95, 0.255), (0.915, 0.255), (0.90, 0.20), (0.895, 0.09), (0.86, 0.055), (0.45, 0.05), (0.005, 0.045)].map(|(x, y)| vec3(x, y, 0.0));
    let amassado = |a: f32| 1.0 - 0.05 * (-((a - 1.2) / 0.22).powi(2)).exp() - 0.03 * (-((a - 4.4) / 0.3).powi(2)).exp();
    let (lados, linhas) = (44, perfil.len() - 1);
    let mut k = 0;
    superficie(lados, linhas, |u, v| {
        let q = no_perfil(&perfil, v);
        let a = -u * TAU;
        // Serrilha só na parede de fora.
        let serra = 1.0 + 0.012 * (a * 22.0).cos() * degrau(0.03, 0.08, q.y) * degrau(0.22, 0.17, q.y) * degrau(0.91, 0.93, q.x);
        let r = q.x * serra * amassado(-a);
        vec3(r * a.cos(), q.y, r * a.sin())
    })
    .cada(|v| {
        let linha = k / (lados + 1);
        k += 1;
        let velho = degrau(0.0, 0.45, ruido3(v.p * 1.8, 6));
        let (esmalte, dourado) = (cor::hex(0xA3352A), cor::hex(0xC9AE74));
        // A ferrugem come o pé inteiro por fora e encarde o canto por dentro. No resto é só cor: o material
        // é chapado por triângulo e viraria bloco.
        let (mat, tinta, suja) = match linha {
            0 | 1 => (Mat::Ferrugem, esmalte, 1.0),
            2..=4 => (Mat::Louca, esmalte, 0.5 * velho),
            8 | 9 => (Mat::Louca, dourado, 0.35 + 0.3 * velho),
            _ => (Mat::Louca, dourado, 0.4 * velho),
        };
        (v.mat, v.cor) = (mat, tinta.lerp(FERRUGEM, suja));
    })
    .normais(50.0)
}

/// Roda dentada de metal no plano XY olhando para +Z. `furos` = janelas em volta do eixo.
fn roda_dentada(r: f32, dentes: usize, esp: f32, furos: usize, c: Vec3) -> Malha {
    let volta: Vec<Vec2> = (0..dentes)
        .flat_map(|k| [(0.02, 0.78), (0.15, 0.985), (0.43, 1.0), (0.56, 0.78)].map(|(da, q)| Vec2::from_angle((k as f32 + da) * TAU / dentes as f32) * r * q))
        .collect();
    let mut miolo = vec![contorno(8, |_| r * 0.13)];
    miolo.extend((0..furos).map(|k| {
        let q = Vec2::from_angle(TAU * k as f32 / furos as f32) * r * 0.47;
        contorno(9, |_| r * 0.165).iter().map(|v| *v + q).collect()
    }));
    let cubo = |lado: f32| {
        let z = esp * 0.5;
        torno(&[vec2(r * 0.31, z - 0.01), vec2(r * 0.27, z + r * 0.07), vec2(r * 0.15, z + r * 0.07), vec2(r * 0.13, z - 0.01)], 12, 35.0).girar_x(90.0 * lado)
    };
    chapa(&volta, &miolo, esp, 0.0115).com(cubo(1.0)).com(cubo(-1.0)).pintar(Mat::Metal, c).tingir(|v| Vec3::splat(mistura(0.70, 1.05, degrau(0.25, 0.8, v.p.truncate().length() / r))))
}

/// Mola de aço em pé, com as duas pontas deitadas.
fn mola() -> Malha {
    let (voltas, por_volta) = (6, 10);
    let n = voltas * por_volta;
    let p: Vec<Vec3> = (0..=n)
        .map(|k| k as f32 / n as f32)
        .map(|t| {
            let (sn, cs) = (t * voltas as f32 * TAU).sin_cos();
            // A primeira e a última volta quase não sobem.
            vec3(0.165 * cs, 0.03 + 0.58 * degrau(0.0, 1.0, t).mul_add(0.55, t * 0.45), 0.165 * sn)
        })
        .collect();
    tubo(&p, |_| 0.030, 6, Ponta::Redonda).pintar(Mat::Metal, cor::hex(0xC9CBC8))
}

/// Botão de casaco no plano XY olhando para +Z, ainda com a linha que o prendia.
fn botao_de_casaco(r: f32) -> Malha {
    let furos: Vec<Vec<Vec2>> = (0..4).map(|k| Vec2::from_angle(TAU * (k as f32 + 0.5) / 4.0) * r * 0.27).map(|q| contorno(7, |_| r * 0.105).iter().map(|v| *v + q).collect()).collect();
    let disco = chapa(&contorno(24, |_| r), &furos, r * 0.20, 0.0115);
    let aro = rosca(r * 0.85, r * 0.13, 24, 6).girar_x(90.0).mover(0.0, 0.0, r * 0.08);
    let linha = [(0.785, 0.02), (2.356, 0.045)].map(|(a, z)| {
        let q = Vec2::from_angle(a) * r * 0.27;
        barbante(&curva(&[(-q).extend(0.0), (-q * 0.6).extend(r * 0.13 + z), (q * 0.6).extend(r * 0.13 + z), q.extend(0.0)], 7), 0.020, cor::LINHA)
    });
    let fiapo = barbante(&curva(&[vec3(0.06, 0.07, 0.03), vec3(0.14, 0.10, 0.11), vec3(0.15, 0.0, 0.09), vec3(0.20, -0.10, 0.10), vec3(0.14, -0.24, 0.09)], 10), 0.014, cor::LINHA);
    disco.com(aro).pintar(Mat::Louca, cor::hex(0x3F6E86)).com(juntar(linha)).com(fiapo)
}

/// Chave de ferro atravessada: a argola passa da beira da tampa, o segredo descansa na engrenagem.
fn chave() -> Malha {
    // Argola em trevo: três anéis que se encostam.
    let argola = juntar([90.0f32, 210.0, 330.0].map(|g| rosca(0.105, 0.036, 14, 6).girar_x(90.0).mover_v((Vec2::from_angle(g.to_radians()) * 0.125).extend(0.0))));
    let haste = torno(&[(0.0, -0.02), (0.052, 0.0), (0.050, 0.72), (0.075, 0.74), (0.075, 0.79), (0.052, 0.81), (0.052, 0.86), (0.08, 0.885), (0.07, 0.93), (0.04, 0.95)].map(|(x, y)| vec2(x, y)), 9, 50.0);
    let segredo = [(0.02, 0.06), (0.28, 0.05), (0.28, 0.14), (0.20, 0.14), (0.20, 0.19), (0.28, 0.19), (0.28, 0.31), (0.12, 0.31), (0.12, 0.26), (0.02, 0.26)].map(|(x, y)| vec2(x, y));
    let ferro = cor::hex(0x77706A);
    let m = argola.mover(0.0, 1.12, 0.0).com(haste).com(chapa(&segredo, &[], 0.06, 0.011)).mat(Mat::Metal).cada(|v| v.cor = ferro.lerp(FERRUGEM, degrau(0.10, 0.40, ruido3(v.p * 7.0, 3))));
    let (ponta, topo) = (vec3(-0.06, 0.285, -0.04), vec3(0.88, 0.315, 0.55));
    let y = (topo - ponta).normalize();
    let z = vec3(0.12, 0.98, -0.1).cross(y).cross(y).normalize() * -1.0;
    m.girar(Quat::from_mat3(&glam::Mat3::from_cols(y.cross(z), y, z))).mover_v(ponta)
}

/// Parafuso de fenda deitado em rampa, da engrenagem até o topo da mola.
fn parafuso() -> Malha {
    let l = 0.98;
    let raio = |y: f32| 0.058 * degrau(-0.02, 0.24, y).max(0.12);
    let alma = superficie(9, 7, |u, v| {
        let (a, y) = (-u * TAU, v * l);
        vec3(raio(y) * a.cos(), y, raio(y) * a.sin())
    });
    let n = 72;
    let filete: Vec<Vec3> = (0..=n)
        .map(|k| k as f32 / n as f32)
        .map(|t| (t * TAU * 8.0, 0.02 + 0.64 * t))
        .map(|(a, y)| vec3(a.cos() * (raio(y) + 0.008), y, a.sin() * (raio(y) + 0.008)))
        .collect();
    let rosca = tubo(&filete, |t| 0.021 * degrau(0.0, 0.10, t).max(0.2), 4, Ponta::Aberta);
    let fenda = [vec2(-0.13, -0.024), vec2(0.13, -0.024), vec2(0.13, 0.024), vec2(-0.13, 0.024)].to_vec();
    let cabeca = chapa(&contorno(18, |_| 0.17), &[fenda], 0.05, 0.011).girar_x(-90.0).mover(0.0, l + 0.075, 0.0);
    let bojo = torno(&[vec2(0.058, l - 0.10), vec2(0.10, l - 0.02), vec2(0.165, l + 0.052), vec2(0.0, l + 0.053)], 18, 40.0);
    let (ponta, topo) = (vec3(-0.40, 0.24, -0.27), vec3(0.50, 0.835, -0.36));
    juntar([alma, rosca, cabeca, bojo]).pintar(Mat::Metal, cor::hex(0xB9B6AC)).apontar_y((topo - ponta).normalize()).mover_v(ponta)
}
