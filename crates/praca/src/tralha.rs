//! Toca da tralha: monte de terra e musgo de 4,8 × 3,8 u onde os gnomos guardam o que gente grande perde.
//! Materiais: terra, musgo, galho, lata, latão e louça.
//! História: o despertador parou na hora do cochilo, e um alfinete de fralda segura o tapete de musgo.
use crate::achados::*;
use crate::oficina::*;
use forja::prelude::*;
use std::sync::Arc;

/// Centro e raios do ovo que cava a boca da toca.
const BOCA: (Vec3, Vec3) = (vec3(-1.08, 0.40, 0.95), vec3(0.57, 0.80, 1.35));

/// Distância até o oco da toca (negativa dentro).
fn oco(p: Vec3) -> f32 {
    let q = (p - BOCA.0) / BOCA.1;
    (q.length() - 1.0) * BOCA.1.x
}

/// Distância até o barranco cavado na frente (negativa dentro).
fn barranco(p: Vec3) -> f32 {
    // Parede inclinada, chão raso e os dois lados abrindo.
    let parede = (p - vec3(0.95, 0.0, 1.02)).dot(vec3(0.10, -0.34, -0.93));
    let lado = (p.x - 0.98).abs() - 1.02 - (p.z - 1.0) * 0.25;
    smax(smax(parede, lado, 0.25), p.y - 1.55, 0.2)
}

fn morro() -> Barro {
    let mut b = Barro::novo();
    b.elipsoide(vec3(0.30, 0.0, -0.25), vec3(2.00, 1.80, 1.55));
    b.elipsoide(vec3(-1.10, 0.0, 0.10), vec3(1.28, 1.52, 1.35)).fundir(0.45);
    b.elipsoide(vec3(1.45, -0.1, 0.05), vec3(0.98, 1.10, 1.35)).fundir(0.45);
    // Terra que sobrou de cavar.
    b.elipsoide(vec3(0.35, 0.0, 1.55), vec3(0.55, 0.16, 0.34)).fundir(0.2);
    b.livre(Vec3::ZERO, 4.0, barranco).fundir(0.16).cavar();
    b.livre(Vec3::ZERO, 4.0, oco).fundir(0.12).cavar();
    b.amassar(0.10, 1.6, 7).amassar(0.045, 5.0, 8);
    b
}

fn terra(base: &Barro) -> Malha {
    let (clara, escura) = (cor::hex(0x92714F), cor::hex(0x4E3B2E));
    base.esculpir(0.075).manter(|p| p.y > -0.14).simplificar(6000, 0.022).pintar(Mat::Terra, Vec3::ONE).cada(|v| {
        // Camadas de barro no barranco, como fatia de bolo.
        let onda = v.p.y + 0.12 * ruido3(v.p * 1.1, 3);
        let camada = degrau(0.32, 0.40, onda) * degrau(0.62, 0.55, onda) + degrau(0.95, 1.02, onda) * 0.6;
        v.cor = cor::TERRA.lerp(clara, camada * 0.9).lerp(escura, degrau(0.25, 0.0, v.p.y) * 0.5);
        // O fundo da toca é escuro.
        v.cor *= 1.0 - 0.80 * degrau(0.10, -0.06, oco(v.p)) * degrau(1.60, 0.85, v.p.z);
    })
}

/// O tapete de musgo: cobre o alto e as costas e enrola a beirada no barranco e na boca.
fn musgo(base: &Arc<Barro>) -> Malha {
    tapete(base, vec3(0.2, 0.95, -0.1), 2.9, 0.085, 0.075, |p| {
        let alto = 0.66 - p.y - 0.30 * (-p.z).max(0.0) + 0.42 * ruido3(p * 1.2, 5) + 0.12 * ruido3(p * 4.0, 6);
        let clareira = (ruido3(p * 0.95, 16) - 0.40) * 0.9;
        smax(smax(smax(alto, clareira, 0.05), 0.02 - barranco(p), 0.05), 0.10 - oco(p), 0.05)
    })
    .simplificar(6600, 0.018)
}

pub fn toca_tralha() -> Modelo {
    let base = Arc::new(morro());
    // Altura do morro em (x, z), já com a grossura do musgo.
    let topo = |x: f32, z: f32| bate(&base, vec3(x, 3.0, z), Vec3::NEG_Y);
    let parede = |x: f32, y: f32| bate(&base, vec3(x, y, 2.6), Vec3::NEG_Z);

    let mut m = terra(&base).com(musgo(&base));
    // Os três grandes: relógio, colher e engrenagem.
    m.somar(relogio(0.72, cor::FELTRO_VERMELHO).girar_z(9.0).girar_x(-22.0).girar_y(8.0).mover(0.78, 1.70, 0.42));
    m.somar(colher(2.3).escalar_t(0.92).girar_z(15.0).girar_y(24.0).mover(-0.42, 0.92, -0.45));
    m.somar(engrenagem(0.60, 12, 0.15, cor::LATAO).girar_z(12.0).girar_x(-24.0).girar_y(50.0).mover(2.02, 0.50, 0.90));
    // Os médios, na frente. O pente virou a escada de dar corda no relógio.
    m.somar(chave().girar_z(7.0).girar_x(-17.0).girar_y(-12.0).mover(0.08, 0.02, 1.70));
    m.somar(pente(1.42, 7, cor::hex(0xE3C99A), 4).girar_z(-5.0).girar_x(-21.0).girar_y(6.0).mover(0.82, 0.0, 1.62));
    m.somar(botao(0.34, 4, cor::AZUL_PETROLEO).girar_x(-24.0).girar_y(-38.0).mover(-2.05, 0.29, 1.18));
    m.somar(domino(0.38, 0.78, 0.11, 3, 5).girar_y(82.0).mover(-1.10, 0.0, 1.84));
    // Presos na parede, como fóssil.
    m.somar(dado(0.32).girar_z(17.0).girar_x(20.0).girar_y(-28.0).mover_v(parede(1.50, 0.66) + vec3(0.0, 0.0, 0.05)));
    m.somar(botaozinho(0.18, 2, cor::FELTRO_MOSTARDA).girar_x(-8.0).girar_y(14.0).mover_v(parede(0.42, 0.62)));
    // Nas costas: a lâmpada deitada, a mola que saltou e o carretel que desenrolou morro abaixo.
    m.somar(lampada(0.80).mover(0.0, -0.40, 0.0).girar_z(62.0).girar_y(-28.0).mover_v(topo(1.50, -0.42) + vec3(0.0, 0.14, 0.0)));
    m.somar(mola(0.14, 0.70, 5.0, 0.032).dobrar(Vec3::Y, Vec3::X, 26.0).girar_y(50.0).mover_v(topo(0.35, -0.95) - vec3(0.0, 0.03, 0.0)));
    m.somar(carretel(0.27, 0.50, cor::FELTRO_AZUL, 6).mover(0.0, -0.25, 0.0).girar_z(90.0).girar_y(28.0).mover_v(topo(-1.25, -0.42) + vec3(0.0, 0.26, 0.0)));
    let risco = [(-1.38, -0.60), (-1.62, -0.74), (-1.42, -0.98), (-1.30, -1.24), (-1.62, -1.44), (-1.90, -1.50), (-1.64, -1.74), (-1.28, -1.62)].map(|(x, z)| vec3(x, 0.0, z));
    let linha: Vec<Vec3> = curva(&risco, 52).iter().map(|p| *p + Vec3::Y * (0..190).map(|k| 1.9 - 0.01 * k as f32).find(|y| base.distancia(*p + Vec3::Y * *y) < 0.12).unwrap_or(0.02)).collect();
    m.somar(tubo(&linha, |_| 0.020, 5, Ponta::Redonda).pintar(Mat::Barba, cor::FELTRO_AZUL));
    // O alfinete de fralda que prende o musgo na beira do barranco.
    m.somar(alfinete(0.86).girar_x(-62.0).girar_y(18.0).girar_z(-22.0).mover_v(topo(1.62, 0.70) + vec3(0.0, 0.09, 0.0)));
    m.somar(cogumelo(0.40, 0.19, 0.6, cor::COGUMELO_LARANJA, true, 3).mover_v(topo(-1.42, 0.50)));
    m.somar(cogumelo(0.26, 0.12, 0.3, cor::COGUMELO_LARANJA, false, 5).mover_v(topo(-1.12, 0.62)));
    m.somar(moldura()).somar(raizes(&base)).somar(pe_do_morro(&base));
    let luz = vec3(-0.25, 0.86, 1.86);
    m.somar(lampiao().mover_v(luz));
    Modelo::novo("toca_tralha", m)
        .ponto("posto1", vec3(0.40, 0.0, 1.95), 180.0)
        .ponto("posto2", vec3(1.40, 0.0, 1.95), 180.0)
        .ponto("esconde", vec3(-1.08, 0.0, 1.05), 0.0)
        .luz(luz, cor::hex(0xFFB860), 4.0, 1.6, 0.5)
        .ocupa(-1.0, 0.0, 1.35)
        .ocupa(0.9, 0.0, 1.5)
        .acabar(0.3, 1.1)
}

/// Dois galhos vergados que seguram a boca da toca, amarrados onde se cruzam.
fn moldura() -> Malha {
    let esq = [vec3(-1.78, -0.06, 1.52), vec3(-1.76, 0.55, 1.48), vec3(-1.50, 1.06, 1.40), vec3(-1.02, 1.33, 1.36), vec3(-0.52, 1.52, 1.22)];
    let dir = [vec3(-0.40, -0.06, 1.62), vec3(-0.40, 0.50, 1.58), vec3(-0.62, 1.02, 1.50), vec3(-1.10, 1.34, 1.42), vec3(-1.66, 1.50, 1.20)];
    let mut m = galho(&esq, 0.095, 0.05, 2, 3).com(galho(&dir, 0.085, 0.045, 2, 4));
    // Varas finas por trás, que seguram a terra.
    m.somar(galho(&[vec3(-1.62, 0.75, 1.36), vec3(-1.10, 1.16, 1.26), vec3(-0.46, 1.30, 1.18)], 0.045, 0.030, 1, 8));
    m.somar(galho(&[vec3(-1.92, 0.30, 1.32), vec3(-1.80, 0.95, 1.20), vec3(-1.40, 1.36, 1.10)], 0.045, 0.030, 1, 9));
    m.somar(enrolado(vec3(-1.17, 1.28, 1.40), vec3(-0.93, 1.33, 1.42), 0.115, 5.0, 0.022));
    m.somar(fio(&[vec3(-0.95, 1.26, 1.52), vec3(-0.90, 1.12, 1.58), vec3(-0.93, 0.96, 1.57)], 0.018, 6, 5));
    // O gancho do lampião.
    m.com(tubo(&curva(&[vec3(-0.42, 0.92, 1.52), vec3(-0.34, 1.10, 1.70), vec3(-0.25, 1.17, 1.88), vec3(-0.22, 1.13, 1.94)], 8), |t| 0.038 - 0.016 * t, 6, Ponta::Redonda).pintar(Mat::Casca, cor::CASCA))
}

/// Lampião: uma conta de vidro acesa entre duas tampinhas de garrafa. Centro da luz na origem.
fn lampiao() -> Malha {
    let vidro = torno(&[vec2(0.0, -0.10), vec2(0.075, -0.10), vec2(0.105, -0.02), vec2(0.100, 0.05), vec2(0.070, 0.10), vec2(0.0, 0.10)], 10, 80.0).pintar(Mat::Cera, cor::hex(0xEDB65A)).brilhar(1.0);
    let mut m = vidro.com(tampinha(0.125, cor::FELTRO_VERMELHO, cor::LATA).mover(0.0, 0.085, 0.0)).com(tampinha(0.115, cor::LATA, cor::LATA).girar_x(180.0).mover(0.0, -0.085, 0.0));
    for k in 0..3 {
        let a = TAU * k as f32 / 3.0 + 0.5;
        m.somar(tubo(&[vec3(a.cos() * 0.112, -0.10, a.sin() * 0.112), vec3(a.cos() * 0.120, 0.0, a.sin() * 0.120), vec3(a.cos() * 0.112, 0.10, a.sin() * 0.112)], |_| 0.012, 4, Ponta::Aberta).pintar(Mat::Metal, cor::FERRO));
    }
    m.com(tubo(&curva(&[vec3(-0.07, 0.13, 0.0), vec3(-0.06, 0.22, 0.0), vec3(0.0, 0.29, 0.0), vec3(0.06, 0.22, 0.0), vec3(0.07, 0.13, 0.0)], 9), |_| 0.013, 5, Ponta::Aberta).pintar(Mat::Metal, cor::FERRO))
}

/// Raízes que ficaram penduradas quando cavaram o barranco.
fn raizes(base: &Barro) -> Malha {
    let mut d = Dado::novo(15);
    juntar([(0.18, 1.25), (0.34, 1.10), (1.30, 1.18), (1.52, 1.05), (1.74, 1.00)].map(|(x, y)| {
        let p = bate(base, vec3(x, y, 2.6), Vec3::NEG_Z);
        let l = d.entre(0.22, 0.42);
        let cai = [p - Vec3::Z * 0.06, p + vec3(d.mm(0.05), -l * 0.35, 0.10), p + vec3(d.mm(0.10), -l * 0.8, 0.08), p + vec3(d.mm(0.14), -l, 0.13)];
        tubo(&curva(&cai, 8), |t| 0.024 * (1.0 - t * 0.7), 5, Ponta::Redonda).pintar(Mat::Casca, cor::hex(0xA07F5C))
    }))
}

/// Pedras e torrões que rolaram para o pé do morro.
fn pe_do_morro(base: &Barro) -> Malha {
    let mut d = Dado::novo(23);
    let mut m = Malha::nova();
    // Ângulo em volta do morro e tamanho.
    for (k, (g, t)) in [(20.0f32, 0.16), (38.0, 0.30), (64.0, 0.42), (74.0, 0.20), (118.0, 0.34), (170.0, 0.22), (196.0, 0.44), (210.0, 0.20), (262.0, 0.38), (276.0, 0.18), (312.0, 0.22)].into_iter().enumerate() {
        let (s, c) = g.to_radians().sin_cos();
        let p = bate(base, vec3(s * 3.4, 0.06, c * 3.4), vec3(-s, 0.0, -c));
        let tam = vec3(t, t * d.entre(0.6, 0.8), t * d.entre(0.7, 0.9));
        m.somar(seixo(tam, 60 + k as u64).girar_y(g).mover(p.x + s * 0.03, 0.0, p.z + c * 0.03));
    }
    for _ in 0..14 {
        let (x, z, t) = (d.entre(0.1, 1.8), d.entre(1.30, 1.85), d.entre(0.03, 0.07));
        let s = d.u();
        m.somar(esfera(t, 2).deformar(|p| p + ruido_vec(p * 1.2 / t, s) * t * 0.5).mover(x, t * 0.4, z).pintar(Mat::Terra, cor::TERRA));
    }
    m
}
