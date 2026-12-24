//! Bola de gude achada na mata, pousada numa tampinha como em trono. O redemoinho acende de noite.
use crate::oficina::*;
use forja::prelude::*;

const R: f32 = 0.56;
const MEIO: Vec3 = vec3(0.0, 0.82, 0.0);

/// Só a parede de trás do vidro, mais escura embaixo: a da frente some e mostra o miolo.
fn vidro() -> Malha {
    let p: Vec<Vec2> = (0..=14).map(|k| (-90.0 + 180.0 * k as f32 / 14.0f32).to_radians()).map(|a| vec2(a.cos().max(0.0), a.sin()) * R).collect();
    torno(&p, 30, 80.0).virar().mover_v(MEIO).pintar(Mat::Cera, cor::hex(0x4F9CC4)).brilhar(0.07).tingir(|v| Vec3::splat(0.62 + 0.50 * degrau(MEIO.y - R, MEIO.y + R * 0.6, v.p.y)))
}

/// Miolo de vidro colorido: um fuso de três gomos torcido como pano molhado, em faixas de cor, com
/// fitas claras acompanhando a torção por fora e umas bolhas de ar.
fn redemoinho() -> Malha {
    // Passo igual em latitude (`g`), para as faixas fecharem redondas nos polos.
    let latitude = |u: f32| (u - 0.5) * PI;
    let torcao = |g: f32| g.sin() * 2.1;
    let gomo = |k: usize, c: Vec3| {
        superficie(22, 4, |u, v| {
            let (g, a) = (latitude(u), TAU * (k as f32 + v) / 6.0);
            let q = 0.285 * g.cos().max(0.0).powf(1.3) * (1.0 + 0.24 * (a * 3.0).cos());
            let a = a + torcao(g);
            vec3(a.cos() * q, g.sin() * 0.46, a.sin() * q)
        })
        .pintar(Mat::Cera, c)
        .brilhar(0.45)
    };
    let fita_ = |k: usize| {
        superficie(34, 1, |u, v| {
            let g = latitude(u);
            let a = TAU * k as f32 / 4.0 + torcao(g) + (v - 0.5) * 0.15;
            vec3(a.cos() * g.cos() * 0.43, g.sin() * 0.47, a.sin() * g.cos() * 0.43)
        })
        .dois_lados()
        .pintar(Mat::Cera, cor::hex(0xCFF2FF))
        .brilhar(0.6)
    };
    let cores = [0x2FB9DC, 0x2A5FD6, 0xEAF6FA, 0x2FB9DC, 0x2A5FD6, 0xF2B53C].map(cor::hex);
    // O eixo cruza o quadro da câmera do jogo em diagonal: assim se vê a torção no comprido.
    let miolo = juntar(cores.into_iter().enumerate().map(|(k, c)| gomo(k, c)).chain((0..4).map(fita_))).apontar_y(vec3(0.80, 0.56, 0.20));
    let bolha = |x: f32, y: f32, z: f32, r: f32| esfera(r, 2).mover(x, y, z).pintar(Mat::Cera, cor::hex(0xE4F7FF));
    miolo.com(juntar([bolha(-0.24, 0.30, 0.18, 0.022), bolha(-0.33, 0.16, 0.20, 0.014), bolha(0.30, -0.24, 0.20, 0.018), bolha(0.10, 0.42, 0.12, 0.013)])).mover_v(MEIO)
}

/// Poça de luz que o vidro junta no fundo. Também esconde a tampinha, que se veria através dele.
fn poca() -> Malha {
    let (borda, meio) = (cor::hex(0x2F6E93), cor::hex(0x8FE0F2));
    torno(&[(0.462, 0.505), (0.34, 0.470), (0.18, 0.452), (0.0, 0.448)].map(|(x, y)| vec2(x, y)), 28, 80.0).pintar(Mat::Cera, Vec3::ONE).brilhar(0.20).cada(|v| v.cor = meio.lerp(borda, degrau(0.05, 0.42, v.p.x.hypot(v.p.z))))
}

pub fn bola_gude() -> Modelo {
    let boca = MEIO.y - (R * R - 0.43f32.powi(2)).sqrt();
    let calota = tampinha(0.52, Mat::Louca, cor::hex(0xEDB13A)).girar_x(180.0).girar_z(2.0).mover(0.0, boca + 0.02, 0.0);
    // Apara o capim que furaria a tampinha.
    let monte = montinho(0.66, boca - 0.10, 7).manter(|p| p.y < boca - 0.06 || p.x.hypot(p.z) > 0.58);
    let mato = juntar([
        samambaia(0.95, 9, 3).girar_y(118.0).mover(0.18, 0.0, -0.46),
        samambaia(0.78, 8, 8).girar_y(62.0).mover(0.42, 0.0, -0.34),
        samambaia(0.66, 7, 5).girar_y(165.0).mover(-0.38, 0.0, -0.40),
        cogu(0.120, cor::hex(0xD9702B), 0, [8.0, 0.0, -14.0], vec3(0.60, 0.21, 0.30)),
        cogu(0.085, cor::hex(0xD9702B) * 1.1, 0, [14.0, 70.0, -8.0], vec3(0.70, 0.13, 0.14)),
        cogu(0.070, cor::hex(0xD9702B) * 1.1, 0, [10.0, 0.0, 10.0], vec3(0.50, 0.12, 0.44)),
    ]);
    // Um caracol que também achou o brilho bonito e subiu na beirada.
    let concha = tubo(&(0..=16).map(|k| k as f32 / 16.0).map(|t| (Vec2::from_angle(-TAU * 1.55 * t) * 0.075 * (1.0 - t).powf(0.7)).extend(0.03 * t)).collect::<Vec<_>>(), |t| 0.044 * (1.0 - 0.55 * t), 7, Ponta::Redonda).pintar(Mat::Louca, cor::hex(0xB5713E));
    let corpo = fio(&[vec3(-0.13, -0.085, 0.015), vec3(0.0, -0.090, 0.015), vec3(0.11, -0.080, 0.015), vec3(0.155, -0.02, 0.015)], 0.030, 9, 6, Mat::Pele, cor::hex(0xD9C08E));
    let chifre = |z: f32| fio(&[vec3(0.150, -0.01, 0.015 + z), vec3(0.185, 0.06, 0.015 + z * 2.4)], 0.008, 2, 4, Mat::Pele, cor::hex(0xD9C08E));
    let caracol = juntar([concha, corpo, chifre(0.012), chifre(-0.012)]).girar_z(8.0).girar_y(-20.0).mover(-0.32, boca - 0.02, 0.50);
    // A luz fica logo acima da bola: no meio dela, lavaria de branco o vidro e o miolo.
    let luz = MEIO + Vec3::Y * (R + 0.10);
    let mut bola = Modelo::novo("bola_gude", juntar([calota, monte, mato, caracol])).luz(luz, cor::hex(0x8FD0FF), 6.0, 2.0, 0.0).ocupa(0.0, 0.0, 0.70).acabar(0.8, 0.4);
    // O vidro e o miolo entram depois da sombra assada, que os apagaria.
    let risco = |volta: f32, larg: f32, baixo: f32, alto: f32| reflexo(MEIO, R, volta, larg, baixo, alto, cor::hex(0xEAF8FF));
    bola.malha.somar(juntar([redemoinho(), poca(), vidro(), risco(-86.0, 8.0, -20.0, 48.0), risco(-103.0, 5.0, -8.0, 34.0), risco(-72.0, 15.0, 56.0, 72.0)]));
    bola
}
