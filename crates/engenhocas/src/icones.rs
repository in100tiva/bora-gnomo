//! Ícones da interface: 1 u, meio na origem, de frente para +Z, feitos para a foto de 64 pontos.
//! Regra da casa: volume gordo, até quatro cores, tombados de leve e com um detalhe só nosso.
use crate::oficina::*;
use forja::prelude::*;

const LINHA_ESCURA: Vec3 = cor::hex(0x3A2A24);
const OURO: Vec3 = cor::hex(0xFFD35E);
const ACO: Vec3 = cor::hex(0xC9CDCB);

/// Tomba a peça (graus em x, y e z), centra na origem e ajusta ao quadro de 0,95 × 0,78 u.
fn icone(nome: &'static str, m: Malha, giro: [f32; 3]) -> Modelo {
    let m = m.girar_z(giro[2]).girar_y(giro[1]).girar_x(giro[0]);
    let (a, b) = m.limites();
    let t = b - a;
    let k = (0.95 / t.x).min(0.78 / t.y);
    acabar_no_ar(Modelo::novo(nome, m.mover_v((a + b) * -0.5).escalar_t(k)), 0.3, 0.3)
}

/// Olho fechado de quem cochila: um arco de linha de largura `l` caído para baixo.
fn olho_dormindo(l: f32, p: Vec3) -> Malha {
    fio(&[vec3(-l * 0.5, 0.0, 0.0), vec3(0.0, -l * 0.34, 0.012), vec3(l * 0.5, 0.0, 0.0)], l * 0.11, 7, 5, Mat::Corda, LINHA_ESCURA).mover_v(p)
}

// ---------- recursos ----------

/// Cogumelo gordo com uma mordida: aqui ele é comida.
pub fn ico_cogumelo() -> Modelo {
    let (laranja, creme) = (cor::hex(0xD9702B), cor::hex(0xF0DDB8));
    let mordidas = [(0.37, 0.27, 0.13), (0.29, 0.10, 0.10), (0.43, 0.12, 0.10)].map(|(x, y, r)| (vec3(x, y, 0.14), r));
    let mut b = Barro::novo();
    b.elipsoide(vec3(0.0, 0.08, 0.0), vec3(0.40, 0.31, 0.38)).cor(laranja);
    b.elipsoide(vec3(0.0, -0.13, 0.0), vec3(0.42, 0.19, 0.40)).fundir(0.05).cavar();
    b.toco(vec3(0.02, -0.36, 0.0), vec3(-0.01, -0.18, 0.0), 0.16, 0.125).fundir(0.03).cor(creme);
    b.toco(vec3(-0.01, -0.18, 0.0), vec3(0.0, 0.05, 0.0), 0.125, 0.125).fundir(0.03);
    for (p, r) in mordidas {
        b.esfera(p, r).fundir(0.02).cavar();
    }
    b.amassar(0.012, 3.0, 4);
    let corpo = b.esculpir(0.036).simplificar(1300, 0.005).mat(Mat::Cogumelo).cada(|v| {
        let mordido = mordidas.iter().any(|(p, r)| v.p.distance(*p) < r + 0.02);
        if mordido || (v.p.y > -0.12 && v.n.y < -0.3) {
            v.cor = creme * if mordido { 1.05 } else { 0.78 };
        }
    });
    let alvo = Arvore::nova(&corpo);
    let mut m = corpo;
    for (x, y, r) in [(-0.20, 0.17, 0.075), (0.02, 0.30, 0.065), (-0.03, 0.09, 0.060), (-0.32, 0.03, 0.045)] {
        let t = alvo.acertar(vec3(x, y, 2.0), Vec3::NEG_Z, 4.0).expect("a pinta cai no chapéu");
        let p = vec3(x, y, 2.0 - t.t);
        m.somar(elipsoide(r, r * 0.35, r, 3).apontar_y((p - vec3(0.0, 0.0, -0.05)).normalize()).mover_v(p).pintar(Mat::Cogumelo, creme * 1.1));
    }
    let filhote = cogumelo(0.40, 0.17, 0.3, laranja * 0.95, false, 5).girar_z(-10.0).mover(0.30, -0.49, 0.16);
    icone("ico_cogumelo", m.com(filhote), [10.0, -8.0, 6.0])
}

/// Vagalume aceso dentro de um potinho com tampa de pano.
pub fn ico_vagalume() -> Modelo {
    // Só a metade de trás do vidro existe: a da frente some, como vidro limpo, e deixa entrar o sol.
    let perfil = [vec2(0.0, -0.36), vec2(0.30, -0.36), vec2(0.35, -0.27), vec2(0.35, 0.10), vec2(0.24, 0.22), vec2(0.24, 0.27)];
    let vidro = torno(&arredondar(&perfil, 0.07, 3, false), 24, 60.0).virar().manter(|p| p.z < 0.12).pintar(Mat::Cera, cor::hex(0x7DB5AB));
    // Reflexo comprido rente à silhueta, de um lado só.
    let reflexo = |a: f32, larg: f32, y0: f32, y1: f32| superficie(2, 6, |u, v| Quat::from_rotation_y((a + (u - 0.5) * larg * (1.0 - (v * 2.0 - 1.0).powi(4) * 0.8)).to_radians()) * vec3(0.0, y0 + (y1 - y0) * v, 0.358)).pintar(Mat::Cera, cor::hex(0xF4FFF8));
    let fundo = rosca(0.30, 0.028, 22, 6).mover(0.0, -0.345, 0.0).pintar(Mat::Cera, cor::hex(0xBFE0D6));
    let tampa = Fofo::novo(contorno(28, |a| 0.32 + 0.022 * (a * 9.0).sin()), 0.17, 0.12).malha(0.05, cor::FELTRO_VERMELHO).girar_x(-90.0).mover(0.0, 0.31, 0.0);
    let amarra = enrolado(0.255, 2, 0.024, 14, cor::LINHA).mover(0.0, 0.235, 0.0);
    // O bicho paira inclinado, com a barriga acesa ocupando quase todo o pote.
    let barriga = elipsoide(0.155, 0.185, 0.15, 5).mover(0.0, -0.13, 0.0).pintar(Mat::Cera, cor::hex(0xFFF46B)).brilhar(1.0);
    let anel = |y: f32, r: f32| rosca(r, 0.012, 16, 4).mover(0.0, y, 0.0).pintar(Mat::Cera, cor::hex(0xC9A92E));
    let casca = elipsoide(0.115, 0.085, 0.11, 4).mover(0.0, 0.05, 0.0).pintar(Mat::Louca, cor::hex(0x5B3A2C)).com(esfera(0.075, 4).mover(0.0, 0.14, 0.03).pintar(Mat::Louca, cor::hex(0xD0552C)));
    let asa = |s: f32| elipsoide(0.15, 0.016, 0.065, 3).girar_x(70.0).girar_z(s * 32.0).mover(s * 0.17, 0.10, -0.03).pintar(Mat::Cera, cor::hex(0xEEF7EC));
    let bicho = juntar([barriga, anel(-0.08, 0.148), anel(-0.18, 0.146), casca, asa(1.0), asa(-1.0)]).girar_x(-8.0).girar_z(-16.0).mover(0.01, -0.05, 0.03);
    icone("ico_vagalume", juntar([vidro, reflexo(-74.0, 15.0, -0.26, 0.08), reflexo(74.0, 9.0, -0.05, 0.08), fundo, tampa, amarra, bicho]), [8.0, 0.0, -6.0])
}

// ---------- dia e noite ----------

/// Sol de feltro que ainda não acordou.
pub fn ico_sol() -> Modelo {
    let mut d = Dado::novo(4);
    let raios: Vec<Vec2> = (0..20).map(|k| Vec2::from_angle(TAU * (k as f32 + d.mm(0.12)) / 20.0) * if k % 2 == 0 { d.entre(0.41, 0.47) } else { 0.27 }).collect();
    let coroa = Fofo::novo(arredondar(&raios, 0.05, 2, true), 0.10, 0.06).malha(0.042, cor::hex(0xE07B2A)).simplificar(700, 0.004).mover(0.0, 0.0, -0.05);
    let rosto = Fofo::novo(contorno(28, |a| 0.275 + 0.008 * (a * 3.0).sin()), 0.24, 0.20);
    let bochecha = |x: f32| pinta(0.042, 9).girar_x(74.0).girar_y(x.signum() * 26.0).mover_v(rosto.em(vec2(x, -0.055)) + Vec3::Z * 0.008).pintar(Mat::Feltro, cor::hex(0xE2694A));
    let cara = juntar([
        rosto.malha(0.048, cor::hex(0xF3B73C)),
        olho_dormindo(0.105, rosto.em(vec2(-0.10, 0.03)) + Vec3::Z * 0.006),
        olho_dormindo(0.105, rosto.em(vec2(0.10, 0.03)) + Vec3::Z * 0.006),
        fio(&[rosto.em(vec2(-0.05, -0.10)), rosto.em(vec2(0.01, -0.125)) + Vec3::Z * 0.008, rosto.em(vec2(0.065, -0.09))], 0.011, 6, 5, Mat::Corda, LINHA_ESCURA),
        bochecha(-0.165),
        bochecha(0.165),
        rosto.casear(0.115, 0.055, 0.012, cor::hex(0xFFF0CC)),
    ]);
    icone("ico_sol", coroa.com(cara), [4.0, -10.0, 8.0])
}

/// Lua gorda de feltro com gorro de dormir.
pub fn ico_lua() -> Modelo {
    let lua = Fofo::novo(arredondar(&crescente(0.40, vec2(0.22, 0.13), 0.30), 0.04, 1, true), 0.24, 0.15);
    let azul = cor::hex(0x4C79B8);
    let gorro = tubo(&curva(&[vec3(-0.125, 0.285, 0.0), vec3(-0.02, 0.43, 0.0), vec3(0.14, 0.50, 0.01), vec3(0.29, 0.40, 0.02)], 10), |t| 0.175 * (1.0 - t).powf(0.8) + 0.024, 12, Ponta::Redonda).pintar(Mat::Feltro, azul);
    let barra = rosca(0.160, 0.040, 16, 7).apontar_y(vec3(0.58, 0.82, 0.0)).mover(-0.115, 0.30, 0.0).pintar(Mat::Feltro, azul * 0.75);
    let pompom = esfera(0.070, 4).tremer(0.012, 14.0, 3).mover(0.305, 0.365, 0.02).pintar(Mat::Trico, cor::hex(0xF0A03C));
    let rosto = juntar([
        olho_dormindo(0.12, lua.em(vec2(-0.20, 0.045)) + Vec3::Z * 0.008),
        fio(&[lua.em(vec2(-0.16, -0.13)), lua.em(vec2(-0.105, -0.165)) + Vec3::Z * 0.008, lua.em(vec2(-0.045, -0.14))], 0.013, 5, 5, Mat::Corda, LINHA_ESCURA),
        pinta(0.046, 9).girar_x(82.0).girar_y(-12.0).mover_v(lua.em(vec2(-0.265, -0.065)) + Vec3::Z * 0.010).pintar(Mat::Feltro, cor::hex(0xE8907C)),
    ]);
    icone("ico_lua", juntar([lua.malha(0.046, cor::hex(0xF6E3A6)), lua.casear(0.15, 0.05, 0.013, cor::hex(0xD2AE62)), gorro, barra, pompom, rosto]), [4.0, -8.0, 4.0])
}

// ---------- avisos ----------

/// Cadeado de latão martelado.
pub fn ico_cadeado() -> Modelo {
    let corpo = caixa(0.60, 0.48, 0.24, 0.075).refinar(0.16).tremer(0.012, 3.0, 5).pintar(Mat::Metal, OURO);
    let alca = tubo(&curva(&[vec3(-0.18, 0.15, 0.0), vec3(-0.185, 0.36, 0.0), vec3(-0.10, 0.50, 0.0), vec3(0.06, 0.52, 0.0), vec3(0.18, 0.40, 0.0), vec3(0.185, 0.15, 0.0)], 16), |_| 0.052, 9, Ponta::Aberta).pintar(Mat::Metal, ACO);
    let escuro = cor::hex(0x2A1C16);
    let chave = juntar([pinta(0.068, 12).girar_x(90.0).mover(0.0, 0.02, 0.0), chapa(&[vec2(-0.028, 0.0), vec2(-0.045, -0.135), vec2(0.045, -0.135), vec2(0.028, 0.0)], &[], 0.01, 0.002)]).mover(0.0, 0.01, 0.128).pintar(Mat::Barro, escuro);
    let espelho = chapa(&contorno(18, |a| 0.155 + 0.02 * (a * 2.0).cos()), &[], 0.03, 0.01).girar_z(90.0).mover(0.0, -0.01, 0.112).pintar(Mat::Metal, cor::hex(0xD98F3A));
    let rebite = juntar([(-0.23, 0.17), (0.23, 0.17), (-0.23, -0.17), (0.23, -0.17)].map(|(x, y)| prego(0.036).girar_x(90.0).mover(x, y, 0.118)));
    icone("ico_cadeado", juntar([corpo, alca, espelho, chave, rebite]), [8.0, -16.0, -6.0])
}

/// Letra Z de feltro, com a irmã menor atrás.
fn letra_z(k: f32, c: Vec3, linha: Vec3) -> Malha {
    let p = [(-0.32, -0.38), (0.33, -0.37), (0.34, -0.16), (0.0, -0.165), (0.33, 0.19), (0.32, 0.38), (-0.33, 0.37), (-0.32, 0.16), (0.01, 0.165), (-0.33, -0.20)].map(|(x, y)| vec2(x, y) * k);
    let z = Fofo::novo(arredondar(&p, 0.05 * k, 2, true), 0.19 * k, 0.10 * k);
    z.malha(0.052 * k.sqrt(), c).com(z.pespunte(0.052 * k, 0.17 * k, 0.014 * k.sqrt(), linha))
}

/// Sono.
pub fn ico_z() -> Modelo {
    let azul = cor::hex(0x7FA9D6);
    icone("ico_z", letra_z(1.0, azul, cor::LINHA).girar_z(-5.0).com(letra_z(0.50, cor::hex(0xF0C763), cor::hex(0x8A5230)).girar_z(12.0).mover(0.53, 0.33, -0.02)), [4.0, -12.0, 0.0])
}

/// Exclamação de feltro com um botão no lugar do ponto.
pub fn ico_exclama() -> Modelo {
    let p = [vec2(-0.10, -0.07), vec2(0.10, -0.07), vec2(0.215, 0.44), vec2(-0.215, 0.44)];
    let f = Fofo::novo(arredondar(&p, 0.085, 3, true), 0.28, 0.13);
    let barra = f.malha(0.045, cor::hex(0xEB5A2B)).com(f.casear(0.135, 0.06, 0.015, cor::hex(0xFFE7C2)));
    icone("ico_exclama", barra.com(botao_gordo(0.165, 4, cor::hex(0xF7C044), cor::FELTRO_VERMELHO).mover(0.015, -0.265, 0.0)), [4.0, -14.0, -9.0])
}

/// Pausa: dois tocos de palito fincados lado a lado.
pub fn ico_pausa() -> Modelo {
    let toco = |x: f32, g: f32, s: u64| {
        let m = tabua(0.80, 0.25, 0.17, cor::hex(0xE3C08A), s).girar_x(90.0).girar_z(90.0 + g).mover(x, 0.0, 0.0);
        m.com(prego(0.042).girar_x(90.0).mover(x - g * 0.005, 0.27, 0.088)).com(prego(0.042).girar_x(90.0).mover(x + g * 0.005, -0.27, 0.088))
    };
    icone("ico_pausa", toco(-0.20, 1.5, 3).com(toco(0.20, -2.0, 11)), [6.0, -18.0, 0.0])
}

/// Ajustes: roda de moinho em madeira, com cubo de ferro.
pub fn ico_engrenagem() -> Modelo {
    let madeira = roda(0.42, 8, 0.17, 0.10, Mat::Madeira, cor::hex(0xC98F55), 7);
    let cubo = rosca(0.135, 0.045, 16, 7).girar_x(90.0).mover(0.0, 0.0, 0.075).pintar(Mat::Metal, ACO);
    let pregos = juntar((0..4).map(|k| Vec2::from_angle(TAU * (k as f32 + 0.5) / 4.0 + 0.1) * 0.25).map(|p| prego(0.038).girar_x(90.0).mover(p.x, p.y, 0.085)));
    icone("ico_engrenagem", juntar([madeira, cubo, pregos]), [8.0, -20.0, 6.0])
}
