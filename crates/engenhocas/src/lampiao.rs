//! Lampião de vagalume: um garfo entortado, fincado num carretel, segura pela rosca uma lâmpada
//! queimada onde os vagalumes vieram morar.
use crate::oficina::*;
use forja::prelude::*;

/// Eixo do carretel e eixo da lâmpada, em x.
const PE: f32 = -0.42;
const LAMPADA: f32 = 0.40;
/// Meio e raio do vidro.
const MEIO: Vec3 = vec3(LAMPADA, 1.42, 0.0);
const VIDRO: f32 = 0.47;
/// Topo e raio da rosca de latão.
const ROSCA: Vec2 = vec2(0.19, 2.44);

/// O garfo sobe do carretel, dobra como poste de rua e fecha os dentes na rosca da lâmpada.
fn garfo() -> Malha {
    let ombro = vec3(LAMPADA - 0.42, 2.555, 0.0);
    let cabo = fita(&[vec3(PE, 0.32, 0.0), vec3(PE - 0.03, 0.95, 0.0), vec3(PE - 0.10, 1.65, 0.0), vec3(PE + 0.04, 2.24, 0.0), ombro], 26, 14, |t| {
        let cabo = 0.098 - 0.052 * degrau(0.15, 0.72, t);
        vec2(cabo + 0.150 * degrau(0.76, 0.97, t), 0.040 - 0.006 * t)
    });
    let fora = |s: f32| [ombro + vec3(-0.16, -0.035, s * 0.110), ombro + vec3(0.10, -0.02, s * 0.200), vec3(LAMPADA - 0.02, ROSCA.y - 0.05, s * (ROSCA.x + 0.055)), vec3(LAMPADA + 0.03, ROSCA.y - 0.24, s * (ROSCA.x + 0.026)), vec3(LAMPADA + 0.07, ROSCA.y - 0.40, s * (ROSCA.x + 0.075))];
    let cima = |s: f32| [ombro + vec3(-0.16, -0.035, s * 0.045), vec3(LAMPADA - 0.10, ROSCA.y + 0.07, s * 0.060), vec3(LAMPADA + 0.13, ROSCA.y + 0.055, s * 0.062), vec3(LAMPADA + ROSCA.x + 0.028, ROSCA.y - 0.13, s * 0.062), vec3(LAMPADA + ROSCA.x + 0.035, ROSCA.y - 0.28, s * 0.062), vec3(LAMPADA + ROSCA.x + 0.09, ROSCA.y - 0.38, s * 0.066)];
    let dente = |p: &[Vec3]| tubo(&curva(p, 13), |t| (0.040 - 0.020 * t * t) * (0.45 + 0.55 * degrau(0.0, 0.18, t)), 8, Ponta::Redonda);
    // Friso gravado no cabo, dos dois lados da haste.
    let friso = |s: f32| fio(&[vec3(PE + s * 0.040, 0.86, 0.0), vec3(PE - 0.055 + s * 0.041, 1.22, 0.0), vec3(PE - 0.085 + s * 0.040, 1.56, 0.0)], 0.013, 9, 5, Mat::Metal, Vec3::ONE);
    juntar([cabo, dente(&fora(1.0)), dente(&fora(-1.0)), dente(&cima(1.0)), dente(&cima(-1.0)), friso(1.0), friso(-1.0)]).pintar(Mat::Metal, cor::hex(0xF6F7F2))
}

/// Rosca de latão, com os fios da rosca, a cola escura e o pingo de solda.
fn soquete() -> Malha {
    let (r, y) = (ROSCA.x, ROSCA.y);
    let mut p = vec![vec2(0.0, y - 0.42), vec2(r * 0.98, y - 0.42)];
    p.extend((0..4).flat_map(|k| [vec2(r * 1.06, y - 0.385 + 0.075 * k as f32), vec2(r * 0.90, y - 0.35 + 0.075 * k as f32)]));
    p.extend([vec2(r * 0.95, y - 0.08), vec2(r * 0.62, y - 0.03)]);
    let latao = torno(&p, 20, 70.0).pintar(Mat::Metal, cor::hex(0xE0B45A));
    let cola = torno(&[vec2(r * 0.64, y - 0.035), vec2(r * 0.36, y), vec2(0.0, y)], 16, 50.0).pintar(Mat::Barro, cor::hex(0x39332F));
    let solda = elipsoide(0.055, 0.035, 0.055, 3).mover(0.0, y + 0.005, 0.0).pintar(Mat::Metal, cor::hex(0xC9CDCB));
    juntar([latao, cola, solda]).mover(LAMPADA, 0.0, 0.0)
}

/// Só a parede de trás do vidro: a da frente some, como vidro limpo, e mostra quem mora dentro.
fn vidro() -> Malha {
    let mut p: Vec<Vec3> = (0..=9).map(|k| (-90.0 + 14.5 * k as f32).to_radians()).map(|a| vec3(a.cos() * VIDRO, MEIO.y + a.sin() * VIDRO, 0.0)).collect();
    p.extend([vec3(0.255, 1.885, 0.0), vec3(0.185, 2.02, 0.0), vec3(0.175, 2.08, 0.0)]);
    let perfil: Vec<Vec2> = curva(&p, 18).iter().map(|q| vec2(q.x.max(0.0), q.y)).collect();
    // A fuligem de quando queimou ainda escurece o gargalo.
    torno(&perfil, 30, 80.0).virar().mover(LAMPADA, 0.0, 0.0).pintar(Mat::Cera, cor::hex(0xC3CF63)).brilhar(1.0).tingir(|v| Vec3::splat(1.0 - 0.55 * degrau(1.72, 2.05, v.p.y)))
}

/// O jardim de dentro: musgo, um cogumelo, o filamento partido e os moradores.
fn dentro() -> Malha {
    let r = VIDRO - 0.02;
    let mut p: Vec<Vec2> = (0..=6).map(|k| (-90.0 + 9.5 * k as f32).to_radians()).map(|a| vec2(a.cos(), a.sin()) * r).collect();
    p.extend([vec2(r * 0.62, -r * 0.46), vec2(r * 0.30, -r * 0.36), vec2(0.0, -r * 0.34)]);
    let chao = torno(&p, 20, 80.0).pintar(Mat::Musgo, cor::MUSGO);
    let topo = musgo_em(&chao, 9, 0.085, 5, |p, n| n.y > 0.6 && p.x.hypot(p.z) < r * 0.72);
    // Cada morador voa de costas para quem olha, com a barriga acesa à mostra.
    let mora = |x: f32, y: f32, z: f32, giro: f32, k: f32| crate::cargas::vagalume().montada(-18.0).simplificar(430, 0.003).escalar_t(k).girar_x(-32.0).girar_y(giro).mover(x, y, z);
    let cogu = cogumelo(0.25, 0.10, 0.4, cor::COGUMELO_LARANJA, false, 2).simplificar(380, 0.004).mover(0.10, -0.17, 0.08);
    let folhinha = capim(5, 0.22, 4).mover(-0.17, -0.18, 0.06);
    let bichos = juntar([mora(-0.08, 0.17, 0.12, 128.0, 1.55), mora(0.19, 0.02, 0.05, 205.0, 1.35), mora(-0.21, -0.05, 0.10, 170.0, 1.2)]);
    // O filamento partiu: dois arames que já não se encontram.
    let arame = |s: f32, y: f32| fio(&[vec3(s * 0.045, 0.62, 0.0), vec3(s * 0.05, 0.42, 0.0), vec3(s * 0.13, 0.30, 0.0), vec3(s * 0.05, y, 0.02)], 0.011, 9, 5, Mat::Metal, cor::hex(0x9A9488));
    juntar([chao, topo, cogu, folhinha, bichos, arame(1.0, 0.25), arame(-1.0, 0.33)]).mover_v(MEIO)
}

/// Rede de caçar vagalume, encostada no garfo: é daqui que vem a luz.
fn rede(fita: Vec3) -> Malha {
    let (pe, topo) = (vec3(-0.86, 0.0, 0.50), vec3(-0.56, 1.28, 0.10));
    let dir = (topo - pe).normalize();
    let aro = rosca(0.175, 0.016, 18, 5).pintar(Mat::Casca, cor::CASCA * 1.5);
    let saco = torno(&[(0.0, -0.36), (0.055, -0.34), (0.115, -0.20), (0.150, -0.08), (0.172, 0.0)].map(|(x, y)| vec2(x, y)), 14, 80.0).dois_lados().tremer(0.022, 6.0, 8).pintar(Mat::Linho, cor::hex(0xEDE3C8));
    let cabeca = aro.com(saco).girar_z(24.0).girar_x(-14.0).mover_v(topo + dir * 0.02 + vec3(-0.02, 0.10, 0.165));
    juntar([graveto(pe - dir * 0.03, topo + dir * 0.10, 0.030, 12), cabeca, enrolado(0.034, 3, 0.012, 8, fita).apontar_y(dir).mover_v(topo + dir * 0.03)])
}

/// Os três feitios trocam a linha do carretel, o quanto sobrou dela e a cor da madeira.
pub fn lampiao() -> Modelo {
    lampiao_de("lampiao", cor::hex(0xB8392B), cor::hex(0xD2A468), 0.72)
}
pub fn lampiao_b() -> Modelo {
    lampiao_de("lampiao_b", cor::hex(0x3F7FA8), cor::hex(0xB98552), 0.86)
}
pub fn lampiao_c() -> Modelo {
    lampiao_de("lampiao_c", cor::hex(0xE0A233), cor::hex(0xE3C08E), 0.58)
}

fn lampiao_de(nome: &'static str, linha: Vec3, madeira: Vec3, cheio: f32) -> Modelo {
    let pe = carretel(0.46, 0.66, madeira, linha, cheio).girar_y(20.0).mover(PE, -0.02, 0.0);
    // Cunha de cortiça que aperta o garfo no furo, e a ponta da linha que escapou e subiu nele.
    let cunha = caixa(0.10, 0.16, 0.12, 0.025).girar_z(-9.0).mover(PE + 0.095, 0.68, 0.0).pintar(Mat::Barro, cor::hex(0xCFA06C));
    let sobra = fio(&[vec3(PE + 0.30, 0.36, 0.26), vec3(PE + 0.44, 0.44, 0.22), vec3(PE + 0.30, 0.72, 0.13), vec3(PE + 0.06, 0.92, 0.06), vec3(PE - 0.10, 0.98, 0.0)], 0.017, 18, 5, Mat::Corda, linha);
    let amarra = enrolado(0.078, 3, 0.018, 12, linha).escalar(0.72, 1.0, 1.25).girar_z(3.0).mover(PE - 0.035, 1.02, 0.0);
    let chao = musgo_em(&cilindro(0.60, 0.05, 0.02, 16), 7, 0.17, 3, |p, _| p.x.hypot(p.z) > 0.44).mover(PE, -0.03, 0.0);
    let pedras = juntar([seixo(vec3(0.30, 0.20, 0.24), 3).mover(PE + 0.52, 0.05, 0.22), seixo(vec3(0.18, 0.13, 0.16), 4).mover(PE + 0.40, 0.04, 0.42), seixo(vec3(0.24, 0.17, 0.20), 6).mover(PE - 0.10, 0.04, -0.54), capim(8, 0.42, 2).mover(PE + 0.36, 0.0, -0.40), capim(6, 0.30, 7).mover(PE - 0.48, 0.0, 0.18)]);
    let m = juntar([pe, garfo(), cunha, sobra, amarra, chao, pedras, rede(linha)]);
    // A lâmpada é parte solta, presa pela rosca: numa obra pela metade ela só entra depois do garfo.
    let preso = vec3(LAMPADA, ROSCA.y, 0.0);
    let mut lampiao = Modelo::novo(nome, m)
        .parte("bulbo", soquete().com(dentro()).mover_v(-preso), preso, Vec3::Y)
        .luz(MEIO, cor::hex(0xE9F56A), 7.0, 3.0, 0.15)
        .ponto("vaga", MEIO, 0.0)
        .ocupa(PE, 0.0, 0.62)
        .acabar(0.35, 0.5);
    // O vidro entra depois da sombra assada, senão apagaria quem está dentro.
    // Reflexos finos e rentes à silhueta, tanto de frente quanto da câmera do jogo.
    let risco = |volta: f32, larg: f32, baixo: f32, alto: f32| reflexo(MEIO, VIDRO, volta, larg, baixo, alto, cor::hex(0xF2F9D2));
    lampiao.partes[0].malha.somar(juntar([vidro(), risco(-82.0, 7.0, -34.0, 36.0), risco(-101.0, 6.0, -24.0, 30.0), risco(43.0, 5.0, -30.0, 22.0), risco(50.0, 3.0, -8.0, 28.0)]).mover_v(-preso));
    lampiao
}
