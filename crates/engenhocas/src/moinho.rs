//! Moinho-serraria: lata de chá com telhado de escamas, pás de palito de sorvete e pano, chave de
//! corda no costado e uma correia de linha que leva a força até a serra de tampinha.
use crate::oficina::*;
use forja::prelude::*;

/// Meia largura, altura e meia fundura da lata, que fica em volta da origem até o fim da montagem.
const LATA: Vec3 = vec3(0.95, 2.52, 0.85);
const PAS: Vec3 = vec3(0.0, 2.88, 1.62);
const SERRA: Vec3 = vec3(1.98, 1.19, 0.52);
const CHAVE: Vec3 = vec3(-0.95, 0.98, 0.0);
/// Plano da correia, entre as pás e a lata.
const CORREIA: f32 = 1.30;
/// A bancada pesa para +X; isto recentra o conjunto.
const DESLOCA: Vec3 = vec3(-0.55, 0.0, 0.0);

const LINHA_VIVA: Vec3 = cor::hex(0xC4392B);
const OURO: Vec3 = cor::hex(0xE3BC5C);
const COBRE: Vec3 = cor::hex(0xD98F5A);

/// Costado varrido em volta da lata. Cada ponto do perfil é (folga para fora, altura).
fn saia(perfil: &[(f32, f32)], m: Mat, c: Vec3) -> Malha {
    let n = perfil.len() - 1;
    superficie(32, n, |u, v| {
        let k = ((v * n as f32) as usize).min(n - 1);
        let t = v * n as f32 - k as f32;
        let (folga, y) = (mistura(perfil[k].0, perfil[k + 1].0, t), mistura(perfil[k].1, perfil[k + 1].1, t));
        // Junta os vértices nos cantos, que são redondos, e poupa nos lados, que são planos.
        let a = -TAU * u;
        let a = a + 0.14 * (4.0 * a).sin();
        let q = (a.cos().abs().powi(6) + a.sin().abs().powi(6)).powf(-1.0 / 6.0);
        vec3(a.cos() * q * (LATA.x + folga), y, a.sin() * q * (LATA.z + folga))
    })
    .pintar(m, c)
}

fn lata() -> Malha {
    let amassado = [(vec3(-0.95, 1.95, 0.55), 0.38, 0.09), (vec3(0.95, 0.55, 0.60), 0.34, 0.08), (vec3(-0.45, 0.35, 0.85), 0.30, 0.05), (vec3(0.60, 0.45, -0.85), 0.34, 0.08)];
    let amassa = |m: Malha| m.deformar(|p| amassado.iter().fold(p, |q, (c, r, f)| q - (*c * vec3(1.0, 0.0, 1.0)).normalize() * *f * (-(p.distance(*c) / r).powi(2)).exp()));
    let corpo = saia(&[0.05, 0.20, 0.46, 0.84, 1.22, 1.58, 1.93, 2.20, 2.50].map(|y| (0.0, y)), Mat::Louca, cor::hex(0x2F7F78)).cada(|v| {
        // Ferrugem que sobe do chão e desce da emenda da tampa.
        let baixo = degrau(0.75, 0.05, v.p.y) + 0.5 * degrau(2.2, 2.5, v.p.y);
        let k = degrau(0.45, 0.85, baixo + 0.55 * ruido3(v.p * 2.6, 7));
        v.cor = v.cor.lerp(cor::hex(0x8A4A2B), k * 0.85);
    });
    let faixa = |y: f32, alt: f32, c: u32| saia(&[(0.0, y), (0.016, y + 0.012), (0.016, y + alt - 0.012), (0.0, y + alt)], Mat::Louca, cor::hex(c));
    let borda = |y0: f32, y1: f32| saia(&[(0.0, y0), (0.045, y0 + 0.03), (0.045, y1 - 0.03), (0.0, y1)], Mat::Metal, cor::hex(0xE0B45A));
    amassa(juntar([corpo, faixa(0.30, 0.11, 0xE3BC5C), faixa(0.44, 0.06, 0xF1E4C8), faixa(2.18, 0.11, 0xE3BC5C), faixa(2.08, 0.06, 0xF1E4C8)])).com(borda(2.38, 2.57)).com(borda(-0.02, 0.12))
}

/// Folga da impressão: menos que a do raio que assa a sombra, para a tinta não manchar a lata por trás.
const TINTA: f32 = 0.009;

/// Medalhão creme com um desenho no meio, na face que olha para +Z.
fn medalhao(desenho: Malha) -> Malha {
    let oval = |k: f32| contorno(24, |a| k / (a.cos().powi(2) + (a.sin() / 1.28).powi(2)).sqrt());
    // O anel de dentro prende a sombra da moldura na beirada, e o meio do leque desce para um ponto que
    // o desenho não cobre: vértice tapado escureceria o oval inteiro.
    let leque = torno(&[vec2(0.48, 0.0), vec2(0.42, 0.0), vec2(0.0, 0.0)], 24, 50.0).escalar(1.0, 1.0, 1.28).girar_x(90.0).mover(0.0, 0.0, TINTA * 0.5);
    let fundo = leque.cada(|v| {
        if v.p.truncate().length() < 0.01 {
            v.p.y = -0.42;
        }
        v.uv = v.p.truncate();
    });
    let moldura = chapa(&oval(0.53), &[oval(0.455)], 0.07, 0.0115).pintar(Mat::Louca, OURO);
    juntar([fundo.pintar(Mat::Louca, cor::hex(0xF3E7CB)), moldura, desenho.mover(0.0, 0.0, 0.022)]).mover(0.0, 1.22, LATA.z)
}

/// Desenho do rótulo de trás: xícara fumegando.
fn xicara() -> Malha {
    let corpo = chapa(&arredondar(&[vec2(-0.25, 0.06), vec2(-0.22, -0.12), vec2(-0.11, -0.25), vec2(0.11, -0.25), vec2(0.22, -0.12), vec2(0.25, 0.06)], 0.05, 1, true), &[], 0.045, 0.0115);
    let asa = chapa(&contorno(12, |_| 0.115), &[contorno(9, |_| 0.062)], 0.04, 0.0115).mover(0.255, -0.06, 0.0);
    let pires = caixa(0.58, 0.05, 0.045, 0.0115).mover(0.0, -0.285, 0.0);
    // Fita chata: tubo fino assim o simplificador do motor quebra em pontinhos.
    let fumo = |x: f32, alt: f32| superficie(1, 9, move |u, v| vec3(x + 0.040 * (TAU * v).sin() + 0.052 * (u - 0.5), 0.10 + alt * v, 0.005));
    juntar([corpo, asa, pires]).pintar(Mat::Louca, LINHA_VIVA).com(juntar([fumo(-0.11, 0.33), fumo(0.02, 0.42), fumo(0.13, 0.30)]).pintar(Mat::Louca, cor::hex(0x2F7F78)))
}

/// Leques de losangos impressos nos quatro cantos de cada face da lata.
fn cantoneiras() -> Malha {
    let leque = juntar([-42.0, 0.0, 42.0].map(|g| pinta(1.0, 4).escalar(0.040, 1.0, 0.095).mover(0.0, 0.0, 0.12).girar_y(g))).girar_x(90.0).pintar(Mat::Louca, OURO);
    let parede = Arvore::nova(&saia(&[(0.0, 0.3), (0.0, 2.2)], Mat::Louca, OURO));
    juntar((0..16).map(|k| {
        let (sx, sy) = ([1.0, -1.0][k % 2], [1.0, -1.0][k / 2 % 2]);
        let giro = (k / 4) as f32 * 90.0;
        let x = if k / 4 % 2 == 0 { LATA.x } else { LATA.z } - 0.24;
        leque.clone().girar_z(-sx * (90.0 - sy * 45.0)).mover(sx * x, 1.27 + sy * 0.70, 1.2).girar_y(giro).grudar_em(&parede, Quat::from_rotation_y(giro.to_radians()) * Vec3::NEG_Z, 1.0, TINTA)
    }))
}

/// Remendo de cobre pregado no costado da serra, onde a lata furou.
fn remendo_de_cobre() -> Malha {
    let placa = chapa(&arredondar(&[vec2(-0.30, -0.22), vec2(0.31, -0.24), vec2(0.28, 0.23), vec2(-0.32, 0.21)], 0.04, 1, true), &[], 0.04, 0.0115).pintar(Mat::Metal, COBRE);
    let pregos = juntar([(-0.24, -0.16), (0.24, -0.18), (0.22, 0.17), (-0.25, 0.15), (0.0, 0.17), (-0.02, -0.17)].map(|(x, y)| prego(0.034).girar_x(90.0).mover(x, y, 0.022)));
    placa.com(pregos).girar_z(-11.0).girar_y(90.0).mover(LATA.x + 0.012, 1.60, -0.08)
}

/// Desenho do rótulo da frente: broto de chá.
fn broto() -> Malha {
    let verde = |m: Malha| m.pintar(Mat::Louca, cor::hex(0x4F9A56));
    let folhinha = |g: f32, k: f32, y: f32| {
        let lado = |s: f32| (0..5).map(move |i| i as f32 / 5.0).map(move |t| vec2(0.36 * t, s * 0.085 * (PI * t.powf(0.8)).sin()));
        let p: Vec<Vec2> = lado(-1.0).chain([vec2(0.36, 0.0)]).chain(lado(1.0).skip(1).collect::<Vec<_>>().into_iter().rev()).collect();
        verde(chapa(&p, &[], 0.045, 0.0115).escalar(k, k, 1.0).girar_z(g).mover(0.0, y, 0.0))
    };
    let talo = verde(caixa(0.032, 0.30, 0.03, 0.008).mover(0.0, -0.20, 0.0));
    juntar([folhinha(90.0, 1.15, -0.08), folhinha(38.0, 1.0, -0.08), folhinha(142.0, 1.0, -0.08), folhinha(18.0, 0.7, -0.21), folhinha(162.0, 0.7, -0.21), talo])
}

/// Escama de pinha deitada no XZ, ponta redonda em +Z. Nove pontos bastam para ela.
fn escama(c: Vec3, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let (w, l) = (0.225 * d.entre(0.92, 1.1), 0.27);
    let p = [(-0.85, -1.0), (0.85, -1.0), (1.0, 0.15), (0.80, 0.62), (0.38, 0.93), (-0.05, 1.0), (-0.45, 0.90), (-0.82, 0.60), (-1.0, 0.1)].map(|(x, y)| vec2(x * w, y * l * d.entre(0.95, 1.05)));
    chapa(&p, &[], 0.055, 0.0115).girar_x(90.0).trocar_uv().pintar(Mat::Madeira, c).tingir(|v| Vec3::splat(0.78 + 0.34 * degrau(-l, l, v.p.z))).dobrar(Vec3::X, Vec3::Y, d.entre(-26.0, -10.0))
}

/// Telhado de escamas: quadrado no beiral, redondo na ponta.
fn telhado() -> Malha {
    let casco = |folga: f32| {
        move |u: f32, v: f32| {
            let a = -u * TAU;
            let n = mistura(2.0, 4.5, v);
            let q = (a.cos().abs().powf(n) + a.sin().abs().powf(n)).powf(-1.0 / n);
            let r = 0.07 + 1.10 * v - folga;
            vec3(a.cos() * q * r * 1.02, 4.06 - 1.72 * v + 0.24 * v * v - folga * 0.8, a.sin() * q * r * 0.93)
        }
    };
    let telhas = escamas(casco(0.0), 6, 0.40, &[cor::hex(0xB4633A), cor::hex(0xA3522F), cor::hex(0xC27846), cor::hex(0x9A5A3A)], 17, escama);
    let forro = superficie(24, 4, casco(0.05)).pintar(Mat::Madeira, cor::hex(0x6B4A30));
    let beiral = saia(&[(-0.35, 2.54), (0.10, 2.54), (0.10, 2.62), (-0.35, 2.66)], Mat::Madeira, cor::MADEIRA_ESCURA);
    // Cúpula de bolota fechando a cumeeira, com um alfinete de costura espetado.
    let cupula = torno(&[vec2(0.27, 3.84), vec2(0.285, 3.92), vec2(0.22, 4.06), vec2(0.10, 4.14), vec2(0.0, 4.16)], 14, 80.0).tremer(0.02, 6.0, 4).pintar(Mat::Casca, cor::hex(0x9A7148));
    let alfinete = esfera(0.135, 6).mover(0.02, 4.40, 0.0).pintar(Mat::Louca, cor::hex(0xEDB13A)).com(capsula(vec3(0.0, 4.05, 0.0), vec3(0.02, 4.34, 0.0), 0.028, 6).pintar(Mat::Metal, cor::hex(0xE4E8E8)));
    let musgo = musgo_em(&telhas, 6, 0.21, 5, |p, _| p.z < 0.2 && p.y < 3.5);
    juntar([telhas, forro, beiral, cupula, alfinete, musgo])
}

/// Uma pá: palito, pano costurado nele e duas travessas. O palito corre em +X a partir do cubo.
fn pa(k: u64) -> Malha {
    let mut d = Dado::novo(40 + k);
    let vara = palito(1.80, 0.21, 0.06, cor::hex(0xE6C592), 30 + k).girar_x(90.0).mover(0.82, 0.0, 0.0);
    let (x0, y0, larg, alt) = (0.40, 0.09, 1.27, 0.64);
    // Barriga de vento no meio e a beirada solta caída para trás.
    let fundo = |x: f32, y: f32| {
        let (u, v) = (((x - x0) / larg).clamp(0.0, 1.0), ((y0 - y) / alt).clamp(0.0, 1.0));
        -0.045 - 0.10 * v + 0.10 * (PI * u).sin() * (PI * v).sin()
    };
    let pano = superficie(12, 4, |u, v| {
        let rasgo = v * (0.045 * (u * 23.0 + k as f32).sin() + 0.04 * ruido3(vec3(u * 6.0, v * 3.0, 2.0), k as u32));
        let (x, y) = (x0 + larg * u, y0 - alt * v);
        vec3(x + 0.05 * u * (v * 11.0 + k as f32).sin(), y - rasgo, fundo(x, y))
    })
    .pintar(Mat::Linho, cor::variar(cor::hex(0xFBF0D6), &mut d, 0.05));
    let retalhos = [(0.32, 0.27, 0.74, -0.28, 0xC4392B), (0.28, 0.30, 1.32, -0.25, 0x3F78A0), (0.35, 0.25, 1.02, -0.32, 0xE0A233), (0.25, 0.25, 0.82, -0.24, 0x4F8A57)];
    let (l, a, x, y, c) = retalhos[k as usize % 4];
    let remendo = retalho(l, a, Mat::Feltro, cor::hex(c), cor::hex(0x5A3A28), 9 + k).escalar(1.0, 1.0, 1.4).girar_z(d.mm(14.0)).mover(x, y, 0.024).deformar(|p| p + Vec3::Z * fundo(p.x, p.y));
    let travessa = |x: f32| graveto(vec3(x, 0.13, 0.0), vec3(x + 0.02, -0.59, -0.085), 0.026, 70 + k);
    // Linha que abraça o palito e fura o pano, em diagonal.
    let pontos = juntar((0..8).map(|i| 0.46 + 0.155 * i as f32).map(|x| tubo(&[vec3(x, 0.125, -0.05), vec3(x + 0.02, 0.10, 0.045), vec3(x + 0.05, -0.10, 0.045), vec3(x + 0.07, -0.135, -0.06)], |_| 0.014, 4, Ponta::Aberta))).pintar(Mat::Corda, LINHA_VIVA);
    juntar([vara, pano.dois_lados(), remendo, travessa(0.50), travessa(1.55), pontos]).girar_x(-9.0)
}

/// Catavento inteiro: quatro pás, o botão do cubo, o prego do eixo e a polia da correia.
fn pas() -> Malha {
    let rodas = juntar((0..4).map(|k| pa(k).mover(0.0, 0.0, if k % 2 == 0 { 0.0 } else { 0.05 }).girar_z(90.0 * k as f32 + 28.0)));
    let cubo = cilindro(0.21, 0.16, 0.03, 14).girar_x(90.0).mover(0.0, 0.0, -0.13).pintar(Mat::Madeira, cor::MADEIRA);
    let botao = botao_gordo(0.31, 4, cor::hex(0xD24A32), cor::LINHA).mover(0.0, 0.0, 0.10);
    let eixo = capsula(vec3(0.0, 0.0, -0.75), vec3(0.0, 0.0, 0.05), 0.055, 8).pintar(Mat::Metal, cor::hex(0xB9BDBA));
    juntar([rodas, cubo, botao, eixo, polia(0.17, 0.17, Mat::Madeira, cor::MADEIRA_CLARA).girar_x(90.0).mover(0.0, 0.0, CORREIA - PAS.z)])
}

/// Contorno de roda com dentes de serra: `perfil` são (fração do passo, raio) de cada dente.
fn dentada<const N: usize>(dentes: usize, perfil: [(f32, f32); N]) -> Vec<Vec2> {
    (0..dentes).flat_map(|k| perfil.map(|(t, r)| Vec2::from_angle(TAU * (k as f32 + t) / dentes as f32) * r)).collect()
}

/// Tampinha aberta a martelo: a saia virou dentes. Gira em Z com o eixo e a polia dela.
fn serra() -> Malha {
    let folha = chapa(&dentada(20, [(0.0, 0.385), (0.62, 0.480), (0.78, 0.475)]), &[], 0.045, 0.010).pintar(Mat::Metal, cor::hex(0xE4E8E8));
    let tampo = torno(&[vec2(0.335, 0.0), vec2(0.320, 0.036), vec2(0.0, 0.05)], 20, 60.0).pintar(Mat::Louca, LINHA_VIVA);
    let anel = torno(&[vec2(0.235, 0.0), vec2(0.225, 0.056), vec2(0.165, 0.056), vec2(0.155, 0.0)], 20, 60.0).pintar(Mat::Louca, cor::hex(0xF6EBCF));
    let cara = tampo.com(anel).girar_x(90.0).mover(0.0, 0.0, 0.015);
    let eixo = capsula(vec3(0.0, 0.0, -0.80), vec3(0.0, 0.0, CORREIA - SERRA.z + 0.12), 0.045, 8).pintar(Mat::Metal, cor::hex(0xB9BDBA));
    let porca = chapa(&contorno(6, |_| 0.085), &[], 0.07, 0.015).pintar(Mat::Metal, cor::LATAO * 1.5);
    juntar([folha, cara.clone(), cara.girar_y(180.0), eixo, porca.mover(0.0, 0.0, 0.085), polia(0.21, 0.17, Mat::Madeira, cor::hex(0xE0A64A)).girar_x(90.0).mover(0.0, 0.0, CORREIA - SERRA.z)])
}

/// Chave de brinquedo de corda, com a roda de catraca no pé. A origem é o furo no costado.
fn chave() -> Malha {
    let furo = |y: f32| contorno(12, |_| 0.125).into_iter().map(|p| p + vec2(0.0, y)).collect::<Vec<_>>();
    let asa = chapa(&contorno(28, |a| 0.20 + 0.29 * a.sin().powi(2)), &[furo(0.265), furo(-0.265)], 0.11, 0.035).mover(-0.66, 0.0, 0.0);
    let haste = tubo(&[vec3(0.12, 0.0, 0.0), vec3(-0.30, 0.0, 0.0), vec3(-0.50, 0.0, 0.0)], |t| 0.070 + 0.02 * t, 10, Ponta::Aberta);
    let anel = |x: f32, r: f32| rosca(r, 0.026, 14, 5).girar_z(90.0).mover(x, 0.0, 0.0);
    let latao = juntar([asa, haste, anel(-0.30, 0.080), anel(-0.40, 0.086)]).pintar(Mat::Metal, cor::hex(0xF0BE4E));
    let catraca = chapa(&dentada(12, [(0.0, 0.225), (0.80, 0.300), (0.95, 0.295)]), &[], 0.06, 0.0115).girar_y(-90.0).mover(-0.10, 0.0, 0.0).pintar(Mat::Metal, cor::hex(0xC9CDCB));
    latao.com(catraca)
}

/// Espelho da chave e a trava que segura a catraca.
fn trava() -> Malha {
    let espelho = chapa(&contorno(20, |_| 0.38), &[], 0.05, 0.0115).pintar(Mat::Metal, COBRE);
    let pregos = juntar((0..5).map(|k| Vec2::from_angle(TAU * (k as f32 + 0.3) / 5.0) * 0.335).map(|p| prego(0.032).girar_x(90.0).mover(p.x, p.y, 0.027)));
    let pino = fio(&[vec3(0.10, 0.52, 0.0), vec3(0.10, 0.52, 0.12), vec3(0.06, 0.42, 0.13), vec3(-0.03, 0.285, 0.12)], 0.026, 8, 6, Mat::Metal, cor::hex(0xE4E8E8));
    juntar([espelho, pregos, pino]).girar_y(-90.0).mover_v(CHAVE + Vec3::NEG_X * 0.015)
}

/// Bancada de palitos com a tora no corte, os cavaletes do eixo e a serragem.
fn bancada() -> Malha {
    let pau = cor::hex(0xD9B27C);
    let x = SERRA.x;
    let tampo = |dx: f32, s: u64| palito(2.15, 0.27, 0.075, pau, s).girar_y(90.0).mover(x + dx, 0.52, 0.16);
    let perna = |dx: f32, z: f32, s: u64| ramo(&[vec3(x + dx * 1.45, -0.06, z), vec3(x + dx * 1.15, 0.28, z), vec3(x + dx, 0.53, z)], 0.055, 0.046, s);
    let trave = |z: f32, s: u64| palito(0.86, 0.17, 0.06, pau, s).mover(x, 0.45, z);
    // Um par de palitos em pé de cada lado da tora segura o eixo da serra.
    let cavalete = |z: f32, s: u64| {
        let pe = |sx: f32, k: u64| palito(1.30, 0.19, 0.065, pau, s + k).girar_x(90.0).girar_z(90.0 + sx * 3.0).mover(x + sx * 0.35, 0.63, z);
        let alto = palito(0.98, 0.21, 0.065, pau, s + 2).girar_x(90.0).girar_z(1.5).mover(x, SERRA.y, z + 0.055);
        let no = |sx: f32| xis(vec2(0.10, 0.10), 0.09, 0.017, cor::LINHA).girar_x(90.0).mover(x + sx * 0.345, SERRA.y, z + 0.092);
        juntar([pe(1.0, 0), pe(-1.0, 1), alto, no(1.0), no(-1.0)])
    };
    let y = 0.755;
    let corte = SERRA.z;
    let no_corte = tora(vec3(x, y, -0.86), vec3(x, y, corte - 0.03), 0.205, 6);
    // O pedaço da frente já está quase solto: caiu um tico e só o miolo o segura.
    let pedaco = tora(vec3(x + 0.01, y - 0.015, corte + 0.035), vec3(x + 0.02, y - 0.045, 1.06), 0.20, 9);
    let miolo = capsula(vec3(x, y - 0.10, corte - 0.08), vec3(x, y - 0.10, corte + 0.10), 0.08, 8).pintar(Mat::Madeira, cor::MADEIRA_CLARA);
    let po = torno(&[(0.42, -0.02), (0.30, 0.05), (0.13, 0.14), (0.0, 0.17)].map(|(r, y)| vec2(r, y)), 16, 80.0).tremer(0.05, 4.0, 3).pintar(Mat::Terra, cor::hex(0xE3C08A)).mover(x + 0.05, 0.0, corte);
    juntar([tampo(-0.205, 1), tampo(0.205, 2), perna(-0.30, -0.75, 3), perna(0.30, -0.75, 4), perna(-0.30, 1.05, 5), perna(0.30, 1.05, 6), trave(-0.72, 7), trave(1.02, 8), cavalete(-0.18, 50), cavalete(0.90, 60), no_corte, pedaco, miolo, po])
}

/// Linha vermelha que liga as duas polias, tangente por cima e por baixo.
fn correia() -> Malha {
    let (a, b) = (PAS.truncate(), SERRA.truncate());
    let n = (b - a).normalize().perp();
    let (ra, rb) = (0.175, 0.215);
    // Meia volta em cada polia, ligada pelos dois trechos retos: uma linha só, fechada.
    let volta = |c: Vec2, r: f32, ini: f32| (0..=8).map(move |k| ini - PI * k as f32 / 8.0).map(move |g| (c + Vec2::from_angle(g) * r).extend(CORREIA));
    let mut p: Vec<Vec3> = volta(b, rb, n.to_angle()).chain(volta(a, ra, n.to_angle() - PI)).collect();
    p.push(p[0]);
    tubo(&p, |_| 0.026, 6, Ponta::Aberta).pintar(Mat::Corda, LINHA_VIVA)
}

/// Etiqueta do saquinho de chá, ainda presa na tampa.
fn etiqueta() -> Malha {
    let linha = fio(&[vec3(-0.62, 2.52, 0.92), vec3(-0.68, 2.36, 0.94), vec3(-0.70, 2.05, 0.91), vec3(-0.68, 1.88, 0.905)], 0.014, 7, 5, Mat::Corda, cor::LINHA);
    let papel = chapa(&[vec2(-0.13, -0.32), vec2(0.13, -0.32), vec2(0.13, 0.0), vec2(0.06, 0.07), vec2(-0.06, 0.07), vec2(-0.13, 0.0)], &[], 0.03, 0.008).pintar(Mat::Papel, cor::hex(0xF1D9A0));
    let selo = pinta(0.075, 12).girar_x(90.0).mover(0.0, -0.15, 0.019).pintar(Mat::Papel, LINHA_VIVA);
    linha.com(papel.com(selo).girar_z(-7.0).mover(-0.68, 1.86, 0.905))
}

/// Lenha pronta, empilhada ao lado da saída.
fn pilha() -> Malha {
    let toco = |x: f32, y: f32, s: u64| tora(vec3(x, y, 0.0), vec3(x + 0.02, y, 0.50), 0.17, s);
    juntar([toco(0.0, 0.16, 12), toco(0.35, 0.16, 13), toco(0.17, 0.45, 14)]).girar_y(24.0).mover(2.52, 0.0, 0.55)
}

/// Pedras de calço, musgo e capim em volta da lata.
fn pe() -> Malha {
    let pedras = [(-0.80, 0.70, 0.52), (0.86, 0.66, 0.46), (0.80, -0.72, 0.50), (-0.86, -0.66, 0.54), (-1.08, 0.12, 0.34), (-0.25, 0.98, 0.32), (0.45, 0.95, 0.24)];
    let pedras = juntar(pedras.iter().zip(1..).map(|(&(x, z, t), s)| seixo(vec3(t, t * 0.55, t * 0.8), s).mover(x, 0.02, z)));
    let rampa = saia(&[(0.36, -0.06), (0.02, 0.03)], Mat::Terra, cor::TERRA);
    let mato = juntar([(-1.12, 0.62, 8, 0.5), (-0.55, -1.02, 9, 0.6), (1.10, -0.85, 7, 0.55), (0.62, 1.0, 6, 0.35)].map(|(x, z, n, h)| capim(n, h, n as u64 * 3).mover(x, 0.0, z)));
    juntar([pedras, musgo_em(&rampa, 9, 0.24, 6, |_, _| true), mato])
}

pub fn moinho() -> Modelo {
    let mancal = rolha(0.27, 0.80, 4).girar_x(90.0).mover(PAS.x, PAS.y, 0.38);
    let m = juntar([lata(), medalhao(broto()), medalhao(xicara()).girar_y(180.0), cantoneiras(), remendo_de_cobre(), telhado(), mancal, trava(), bancada(), correia(), etiqueta(), pilha(), pe()]);
    Modelo::novo("moinho", m.mover_v(DESLOCA))
        .parte("pas", pas(), PAS + DESLOCA, Vec3::Z)
        .parte("chave", chave(), CHAVE + DESLOCA, Vec3::X)
        .parte("serra", serra(), SERRA + DESLOCA, Vec3::Z)
        .ponto("posto1", vec3(-2.25, 0.0, 0.0) + DESLOCA, 90.0)
        .ponto("saida", vec3(SERRA.x, 0.0, 1.85) + DESLOCA, 0.0)
        .ocupa(DESLOCA.x, 0.0, 1.25)
        .ocupa(SERRA.x + DESLOCA.x, 0.15, 0.95)
        .acabar(0.8, 0.7)
}
