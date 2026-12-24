//! Cargas levadas com os dois braços na frente do peito (origem no meio da carga) e miudezas soltas:
//! vagalume, bolota e carta.
use crate::oficina::*;
use forja::prelude::*;

fn carga(nome: &'static str, m: Malha) -> Modelo {
    let (a, b) = m.limites();
    acabar_no_ar(Modelo::novo(nome, m.mover_v((a + b) * -0.5)), 0.3, 0.3)
}

/// Feixe de gravetos amarrado em dois lugares, com um broto que ainda não percebeu que morreu.
pub fn feixe_lenha() -> Modelo {
    let mut d = Dado::novo(5);
    let vagas = [(-0.115, -0.07, 0.078), (0.045, -0.085, 0.080), (0.155, 0.0, 0.060), (-0.165, 0.055, 0.062), (-0.03, 0.055, 0.080), (0.095, 0.10, 0.066), (-0.055, 0.17, 0.052)];
    let feixe = juntar(vagas.iter().enumerate().map(|(k, &(x, y, r))| {
        let (a, b) = (0.275 + d.mm(0.035), 0.275 + d.mm(0.035));
        graveto(vec3(x + d.mm(0.012), y, -a), vec3(x + d.mm(0.012), y + d.mm(0.012), b), r, 20 + k as u64)
    }));
    let volta = |z: f32| tubo(&cinta(&feixe, z, 0.4, 0.008, 18), |_| 0.020, 5, Ponta::Aberta).pintar(Mat::Corda, cor::LINHA);
    let no = lacinho(0.20, 0.016, cor::LINHA).girar_x(-80.0).girar_y(80.0).mover(-0.05, 0.245, 0.09);
    let broto = folha(0.15, 0.08, 0.3, 30.0, 4).pintar(Mat::Folha, cor::FOLHA * 1.2).dois_lados().girar_z(50.0).girar_y(-70.0).mover(-0.07, 0.20, -0.20);
    carga("feixe_lenha", juntar([volta(-0.10), volta(0.09), no, broto]).com(feixe).girar_y(90.0))
}

/// Cesto de vime transbordando de cogumelo.
pub fn cesto_cogumelo() -> Modelo {
    let laranja = cor::hex(0xD9702B);
    let monte = juntar([
        cogu(0.155, cor::COGUMELO_VERMELHO * 1.1, 6, [16.0, 0.0, 12.0], vec3(-0.09, 0.34, 0.03)),
        // Um tombado com o pé para fora, que é o que diz "cogumelo" de longe.
        cogu(0.120, laranja, 0, [-104.0, 28.0, 0.0], vec3(0.10, 0.315, 0.0)),
        cogu(0.105, cor::hex(0xE5BC7E), 0, [-20.0, 0.0, -16.0], vec3(0.03, 0.33, -0.15)),
    ]);
    let alca = fio(&[vec3(-0.235, 0.24, 0.0), vec3(-0.19, 0.49, 0.0), vec3(0.0, 0.59, 0.01), vec3(0.19, 0.49, 0.0), vec3(0.235, 0.24, 0.0)], 0.020, 12, 5, Mat::Casca, cor::CASCA * 1.4);
    carga("cesto_cogumelo", juntar([cesto(0.25, 0.25, 18, cor::hex(0xC99A55)), monte, alca]).girar_y(8.0))
}

/// Saco de juta com engrenagem, chave e botão saindo pela boca.
pub fn saco_tralha() -> Modelo {
    let pano = saco(0.255, 0.60, Mat::Linho, cor::hex(0xB79A6A), 4);
    let engrenagem = roda(0.125, 7, 0.05, 0.035, Mat::Metal, cor::LATAO * 1.6, 3).girar_y(24.0).girar_z(12.0).mover(-0.07, 0.61, 0.02);
    let chave = juntar([rosca(0.050, 0.016, 10, 5).girar_x(90.0).mover(0.0, 0.20, 0.0), capsula(vec3(0.0, 0.15, 0.0), vec3(0.0, -0.06, 0.0), 0.016, 6)]).pintar(Mat::Metal, cor::hex(0xCBD0CE)).girar_z(-26.0).mover(0.05, 0.54, 0.03);
    let nivel = 0.60 * 0.845;
    let amarra = enrolado(0.070, 2, 0.022, 10, cor::FELTRO_VERMELHO).mover(0.0, nivel, 0.0);
    let botao = botao_gordo(0.075, 2, cor::hex(0x3F7FA8), cor::LINHA).girar_x(-12.0).mover(0.05, 0.235, 0.262);
    carga("saco_tralha", juntar([pano, engrenagem, chave, amarra, botao]))
}

/// Saco de ladrão: pano escuro remendado, gordo de coisa alheia, com uma meia listrada escapando.
pub fn saco_ladrao() -> Modelo {
    let pano = saco(0.29, 0.64, Mat::Linho, cor::hex(0x6E6A86), 9);
    let alvo = Arvore::nova(&pano);
    let remendo = retalho(0.21, 0.18, Mat::Feltro, cor::hex(0xC98F2B), cor::LINHA, 3).girar_z(9.0).mover(0.05, 0.22, 0.5).grudar_em(&alvo, Vec3::NEG_Z, 1.0, 0.004);
    let amarra = enrolado(0.078, 3, 0.019, 12, cor::LINHO).mover(0.0, 0.64 * 0.845, 0.0);
    let meia = tubo(&curva(&[vec3(0.02, 0.55, 0.0), vec3(0.05, 0.67, 0.04), vec3(0.14, 0.66, 0.11), vec3(0.20, 0.55, 0.13)], 10), |t| 0.040 + 0.018 * (t * PI).sin(), 8, Ponta::Redonda).pintar(Mat::Trico, cor::LINHA).cada(|v| if (v.uv.x * 11.0).sin() > 0.0 { v.cor = cor::FELTRO_VERMELHO });
    carga("saco_ladrao", juntar([pano, remendo, amarra, meia]))
}

/// Chumaço de algodão que ainda guarda as folhinhas secas do capulho.
pub fn bola_algodao() -> Modelo {
    let mut d = Dado::novo(8);
    let mut b = Barro::novo();
    b.esfera(vec3(0.0, 0.0, 0.0), 0.185).cor(cor::hex(0xF6F1E6));
    for k in 0..11 {
        let (a, y) = (k as f32 * 2.4, 0.85 - 1.55 * k as f32 / 10.0);
        let s = (1.0 - y * y).max(0.0).sqrt();
        b.esfera(vec3(a.cos() * s, y, a.sin() * s) * 0.145, d.entre(0.095, 0.125)).fundir(0.025);
    }
    b.amassar(0.014, 7.0, 3);
    let nuvem = b.esculpir(0.034).simplificar(1090, 0.004).mat(Mat::Feltro).tingir(|v| Vec3::splat(0.86 + 0.14 * degrau(-0.2, 0.1, v.p.y)));
    // Brácteas que abraçam a nuvem por baixo.
    let sepala = |k: usize| folha(0.36, 0.17, 0.25, -105.0, 5).pintar(Mat::Folha, cor::hex(0x9A7A3C)).dois_lados().girar_z(-14.0).mover(0.02, -0.225, 0.0).girar_y(k as f32 * 72.0 + 54.0);
    let cabinho = fio(&[vec3(0.0, -0.18, 0.0), vec3(0.01, -0.30, 0.01), vec3(0.05, -0.36, 0.02)], 0.026, 4, 6, Mat::Casca, cor::CASCA * 1.3);
    carga("bola_algodao", juntar((0..5).map(sepala)).com(nuvem).com(cabinho))
}

// ---------- miudezas ----------

/// Vagalume que voa para +Z, com a barriga acesa atrás. As asas batem em volta de Z.
pub fn vagalume() -> Modelo {
    let barriga = elipsoide(0.036, 0.034, 0.050, 4).mover(0.0, -0.004, -0.040).pintar(Mat::Cera, cor::hex(0xF2FF6A)).brilhar(1.0);
    let casaco = elipsoide(0.034, 0.030, 0.034, 3).mover(0.0, 0.004, 0.018).pintar(Mat::Louca, cor::hex(0x5B3A2C));
    let cabeca = esfera(0.026, 3).mover(0.0, 0.004, 0.055).pintar(Mat::Louca, cor::hex(0xD0552C));
    let olho = |s: f32| esfera(0.009, 2).mover(s * 0.016, 0.013, 0.073).pintar(Mat::Louca, cor::hex(0x241A16));
    let antena = |s: f32| fio(&[vec3(s * 0.010, 0.022, 0.066), vec3(s * 0.022, 0.050, 0.085), vec3(s * 0.034, 0.052, 0.100)], 0.004, 4, 4, Mat::Barro, cor::hex(0x3A2A24));
    let asa = |s: f32| chapa(&contorno(12, |a| 0.044 + 0.012 * (a * 2.0).cos()), &[], 0.007, 0.002).girar_x(-90.0).mover(0.052, 0.0, 0.0).girar_y(16.0).escalar(s, 1.0, 1.0).pintar(Mat::Cera, cor::hex(0xF1F7EA));
    let corpo = juntar([barriga, casaco, cabeca, olho(1.0), olho(-1.0), antena(1.0), antena(-1.0)]);
    let ombro = |s: f32| vec3(s * 0.014, 0.030, 0.012);
    acabar_no_ar(Modelo::novo("vagalume", corpo).parte("asa_e", asa(1.0), ombro(1.0), Vec3::Z).parte("asa_d", asa(-1.0), ombro(-1.0), Vec3::Z), 0.3, 0.05)
}

/// Bolota, a munição do estilingue.
pub fn bolota() -> Modelo {
    let r = 0.135;
    acabar_no_ar(Modelo::novo("bolota", noz(r, 14, cor::hex(0xA9713A))), 0.3, 0.12)
}

/// Carta enrolada dentro de uma casca de bolota, lacrada com cera. Fica em pé no chão.
pub fn carta() -> Modelo {
    let r = 0.20;
    let casca = [(0.0, 0.0), (0.42, 0.02), (0.80, 0.30), (0.99, 0.80), (0.97, 1.12), (0.87, 1.10), (0.86, 0.80), (0.0, 0.55)].map(|(x, y)| vec2(x, y) * r);
    let vaso = torno(&arredondar(&casca, 0.012, 1, false), 16, 60.0).pintar(Mat::Louca, cor::hex(0xA9713A)).girar_z(7.0);
    // O papel sai enrolado: uma espiral de volta e meia.
    let rolo = superficie(26, 5, |u, v| {
        let a = -u * TAU * 1.55;
        let q = 0.062 + 0.030 * u;
        vec3(a.cos() * q, 0.13 + 0.40 * v + 0.02 * (u * 5.0).sin(), a.sin() * q)
    });
    let rolo = rolo.pintar(Mat::Papel, cor::hex(0xF3E8CC)).dois_lados().girar_z(-9.0).girar_x(6.0).mover(0.02, 0.0, 0.0);
    let fita = enrolado(0.094, 2, 0.012, 14, cor::FELTRO_VERMELHO).girar_z(-9.0).mover(0.07, 0.385, 0.035);
    let lacre = torno(&[(0.062, -0.01), (0.066, 0.006), (0.050, 0.018), (0.040, 0.010), (0.0, 0.010)].map(|(x, y)| vec2(x, y)), 11, 60.0).tremer(0.006, 16.0, 4).girar_x(84.0).mover(0.075, 0.385, 0.140).pintar(Mat::Cera, cor::hex(0xB8281F));
    let tampa = torno(&[(0.90, -0.10), (1.10, -0.04), (1.12, 0.16), (0.88, 0.52), (0.46, 0.74), (0.0, 0.80)].map(|(x, y)| vec2(x, y) * r), 16, 80.0).pintar(Mat::Palha, cor::hex(0x9A7448));
    // O chapéu da bolota virou tampa e está encostado do lado.
    let tampa = tampa.com(fio(&[vec3(0.0, 0.15, 0.0), vec3(0.01, 0.20, 0.0), vec3(0.03, 0.225, 0.01)], 0.018, 4, 5, Mat::Casca, cor::CASCA)).girar_z(66.0).mover(-0.195, 0.205, 0.04);
    Modelo::novo("carta", juntar([vaso, rolo, fita, lacre, tampa])).ocupa(-0.08, 0.0, 0.3).acabar(0.3, 0.4)
}
