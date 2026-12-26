//! Quem vem comer a vila: a formiga e o besouro-serrote. E o estrago que eles deixam.
//!
//! Os dois olham para +Z e pisam em y = 0. As patas são partes soltas com o eixo no quadril, para a tela andar com
//! elas em trípode: 1, 2 e 3 do lado -X, da frente para trás, e 4, 5 e 6 do outro.
use engenhocas::oficina::{carretel, fio, fosforo, palito, pinta, retalho};
use forja::prelude::*;

const PRETO: Vec3 = cor::hex(0x1C1614);

/// Uma pata em três lances: quadril, joelho alto e pé no chão. `z` é onde nasce e `vai` para onde o pé aponta.
fn pata(nascem: Vec3, abre: f32, alto: f32, vai: f32, g: f32, mat: Mat, c: Vec3) -> Malha {
    let s = nascem.x.signum();
    let joelho = vec3(nascem.x + s * abre * 0.52, alto, nascem.z + vai * 0.45);
    let canela = vec3(nascem.x + s * abre * 0.86, nascem.y * 0.22, nascem.z + vai * 0.88);
    let pe = vec3(nascem.x + s * abre, 0.018, nascem.z + vai * 1.10);
    let perna = tubo(&[nascem, nascem.lerp(joelho, 0.5) + Vec3::Y * 0.02, joelho, joelho.lerp(canela, 0.5) + vec3(s * 0.02, 0.0, 0.0), canela, pe], |t| g * (1.0 - 0.45 * t), 6, Ponta::Redonda);
    perna.com(esfera(g * 1.12, 3).mover_v(joelho)).pintar(mat, c)
}

/// Olho grande de conta, com o brilho no alto.
fn olho(p: Vec3, r: f32) -> Malha {
    let brilho = esfera(r * 0.30, 2).mover_v(p + vec3(p.x.signum() * r * 0.25, r * 0.55, r * 0.72)).pintar(Mat::Cera, Vec3::ONE).brilhar(0.6);
    esfera(r, 5).mover_v(p).pintar(Mat::Louca, PRETO).com(brilho)
}

const CASCA: Vec3 = cor::hex(0x7E2E20);

/// Cabeça de formiga com lenço na testa, centrada na origem e de frente para +Z. Serve também de ícone.
pub fn cabeca_de_formiga() -> Malha {
    let cranio = elipsoide(0.185, 0.165, 0.165, 7).deformar(|p| p * vec3(1.0 - 0.6 * (p.y + 0.1).min(0.0).abs(), 1.0, 1.0)).pintar(Mat::Louca, CASCA);
    let lenco = elipsoide(0.196, 0.178, 0.178, 7).manter(|p| p.y + p.z * 0.30 > 0.075).dois_lados().pintar(Mat::Feltro, cor::hex(0xC9912E));
    let mut m = cranio.com(lenco);
    for (x, y, z) in [(-0.09, 0.145, 0.075), (0.06, 0.165, 0.055), (0.135, 0.115, 0.055), (-0.145, 0.115, -0.02), (0.01, 0.12, 0.128)] {
        let p = vec3(x, y, z);
        m.somar(pinta(0.021, 7).apontar_y(p.normalize()).mover_v(p.normalize() * vec3(0.202, 0.184, 0.184)).pintar(Mat::Feltro, cor::LINHA));
    }
    // O nó atrás, com as duas pontas.
    m.somar(esfera(0.045, 3).mover(0.0, 0.06, -0.185).pintar(Mat::Feltro, cor::hex(0xB07E26)));
    for s in [-1.0f32, 1.0] {
        m.somar(folha(0.17, 0.075, 0.1, 30.0, 3).dois_lados().girar_y(90.0 + s * 28.0).mover(0.0, 0.055, -0.19).pintar(Mat::Feltro, cor::hex(0xC9912E)));
        m.somar(olho(vec3(s * 0.112, 0.005, 0.118), 0.058));
        // Mandíbula curta, em gancho.
        let q = curva(&[vec3(s * 0.075, -0.095, 0.11), vec3(s * 0.085, -0.13, 0.19), vec3(s * 0.02, -0.125, 0.235)], 5);
        m.somar(tubo(&q, |t| 0.026 * (1.0 - 0.65 * t), 5, Ponta::Redonda).pintar(Mat::Louca, cor::hex(0x3E1812)));
    }
    m
}

pub fn formiga() -> Modelo {
    // Abdome listrado, cintura de vespa e tórax.
    let abdome = elipsoide(0.205, 0.185, 0.285, 9).girar_x(-10.0).pintar(Mat::Louca, CASCA).cada(|v| {
        let t = v.p.z / 0.285;
        if [-0.62f32, -0.18, 0.26].iter().any(|k| (t - k).abs() < 0.055) {
            v.cor = CASCA * 0.45;
        }
    });
    let mut m = juntar([
        abdome.mover(0.0, 0.37, -0.44),
        esfera(0.060, 4).mover(0.0, 0.32, -0.16).pintar(Mat::Louca, CASCA * 0.8),
        elipsoide(0.115, 0.115, 0.185, 6).mover(0.0, 0.345, 0.03).pintar(Mat::Louca, CASCA),
        tubo(&[vec3(0.0, 0.36, 0.16), vec3(0.0, 0.40, 0.27)], |_| 0.050, 7, Ponta::Aberta).pintar(Mat::Louca, CASCA * 0.8),
    ]);
    m.somar(cabeca_de_formiga().girar_x(8.0).mover(0.0, 0.435, 0.38));
    // Trouxa de retalho nas costas: quem vem roubar comida traz onde pôr.
    let trouxa = elipsoide(0.115, 0.10, 0.12, 5).tremer(0.012, 9.0, 3).mover(0.0, 0.50, -0.06).pintar(Mat::Linho, cor::hex(0xC8B58C));
    m.somar(trouxa.com(retalho(0.09, 0.08, Mat::Feltro, cor::FELTRO_AZUL, cor::LINHA, 3).girar_x(-62.0).mover(0.02, 0.59, 0.01)));
    let mut f = Modelo::novo("formiga", m).ponto("carga", vec3(0.0, 0.66, -0.02), 0.0);
    let escura = CASCA * 0.62;
    for (k, (z, vai, abre)) in [(0.13, 0.26, 0.36), (0.03, 0.02, 0.42), (-0.07, -0.28, 0.40)].into_iter().enumerate() {
        for (lado, nomes) in [(-1.0, ["pata1", "pata2", "pata3"]), (1.0, ["pata4", "pata5", "pata6"])] {
            let q = vec3(0.085 * lado, 0.31, z);
            f = f.parte(nomes[k], pata(q, abre, 0.50, vai, 0.031, Mat::Louca, escura).mover_v(-q), q, Vec3::Y);
        }
    }
    let base = vec3(0.0, 0.565, 0.47);
    let antenas = juntar([-1.0f32, 1.0].map(|s| {
        let l = [vec3(s * 0.065, -0.03, -0.01), vec3(s * 0.12, 0.15, 0.06), vec3(s * 0.15, 0.17, 0.15), vec3(s * 0.19, 0.10, 0.31)];
        tubo(&curva(&l, 8), |_| 0.019, 5, Ponta::Redonda).pintar(Mat::Louca, escura).com(esfera(0.034, 3).mover_v(l[3]).pintar(Mat::Louca, CASCA))
    }));
    f.parte("antenas", antenas, base, Vec3::X).acabar(0.3, 0.3)
}

/// Besouro de chifre serrilhado. As asas (`asa_e`, `asa_d`) só aparecem no voo, com os élitros abertos.
pub fn besouro() -> Modelo {
    let verde = cor::hex(0x2F5A48);
    let (escuro, marrom) = (cor::hex(0x1E332B), cor::hex(0x40291E));
    let mut m = juntar([
        // Barriga, que fica de fora quando ele cai de costas.
        elipsoide(0.40, 0.20, 0.52, 7).mover(0.0, 0.30, -0.20).pintar(Mat::Louca, cor::hex(0x6E4A30)).cada(|v| if (v.p.z * 9.0).rem_euclid(1.0) < 0.2 { v.cor *= 0.6 }),
        elipsoide(0.37, 0.235, 0.22, 7).mover(0.0, 0.40, 0.32).pintar(Mat::Louca, verde * 0.82),
        rosca(0.30, 0.030, 20, 5).escalar(1.0, 1.0, 0.62).girar_x(82.0).mover(0.0, 0.40, 0.16).pintar(Mat::Louca, cor::hex(0xC9912E)),
        elipsoide(0.215, 0.155, 0.17, 6).mover(0.0, 0.355, 0.57).pintar(Mat::Louca, escuro),
    ]);
    for s in [-1.0f32, 1.0] {
        m.somar(olho(vec3(s * 0.165, 0.43, 0.63), 0.066));
        // Sobrancelha de quem não veio fazer amizade.
        m.somar(capsula(vec3(s * 0.07, 0.485, 0.70), vec3(s * 0.225, 0.535, 0.645), 0.024, 6).pintar(Mat::Louca, cor::hex(0xC9912E)));
        let a = [vec3(s * 0.09, 0.42, 0.70), vec3(s * 0.20, 0.52, 0.86), vec3(s * 0.33, 0.50, 0.94)];
        m.somar(tubo(&curva(&a, 6), |_| 0.017, 5, Ponta::Redonda).pintar(Mat::Louca, marrom).com(esfera(0.036, 3).mover_v(a[2]).pintar(Mat::Louca, cor::hex(0xC9912E))));
    }
    let mut b = Modelo::novo("besouro", m).ponto("carga", vec3(0.0, 0.86, -0.12), 0.0);
    for (k, (z, vai, abre)) in [(0.34, 0.30, 0.42), (0.04, 0.02, 0.52), (-0.28, -0.32, 0.46)].into_iter().enumerate() {
        for (lado, nomes) in [(-1.0, ["pata1", "pata2", "pata3"]), (1.0, ["pata4", "pata5", "pata6"])] {
            let q = vec3(0.24 * lado, 0.28, z);
            let mut p = pata(q, abre, 0.42, vai, 0.050, Mat::Louca, marrom);
            // Espinho na canela.
            let e = vec3(q.x + lado * abre * 0.80, 0.13, q.z + vai * 0.80);
            p.somar(cone(0.022, 0.09, 5).apontar_y(vec3(lado, 0.2, vai.signum() * 0.4).normalize()).mover_v(e).pintar(Mat::Louca, marrom));
            b = b.parte(nomes[k], p.mover_v(-q), q, Vec3::Y);
        }
    }
    // Mandíbulas de serra, em aço, com os dentes para dentro.
    for (s, nome) in [(-1.0f32, "mandibula_e"), (1.0, "mandibula_d")] {
        let q = vec3(0.10 * s, 0.33, 0.68);
        let fora = curva(&[vec3(0.03, 0.0, 0.0), vec3(0.20, 0.0, 0.16), vec3(0.235, 0.0, 0.38), vec3(0.10, 0.0, 0.60), vec3(-0.035, 0.0, 0.66)], 11);
        let dentro = curva(&[vec3(-0.035, 0.0, 0.66), vec3(0.055, 0.0, 0.52), vec3(0.115, 0.0, 0.36), vec3(0.09, 0.0, 0.18), vec3(-0.055, 0.0, 0.02)], 15);
        let mut l: Vec<Vec2> = fora.iter().map(|p| vec2(p.x * s, -p.z)).collect();
        for (k, p) in dentro.iter().enumerate().skip(1) {
            let recua = if k % 2 == 1 { 0.050 } else { 0.0 };
            l.push(vec2((p.x - recua) * s, -p.z));
        }
        if s < 0.0 {
            l.reverse();
        }
        let lamina = chapa(&l, &[], 0.050, 0.012).girar_x(-90.0).pintar(Mat::Metal, cor::hex(0xC4C8C8)).cada(|v| if v.p.z < 0.10 { (v.mat, v.cor) = (Mat::Louca, escuro) });
        b = b.parte(nome, lamina, q, Vec3::Y);
    }
    // Élitros: meia casca de cada lado, com a emenda no meio e três riscos.
    for (s, nome) in [(-1.0f32, "elitro_e"), (1.0, "elitro_d")] {
        let q = vec3(0.10 * s, 0.50, 0.12);
        let casca = elipsoide(0.445, 0.33, 0.62, 11).manter(|p| p.x * s > 0.0 && p.y > -0.12).cada(|v| {
            let (a, t) = (v.p.x.abs() / 0.445, v.p.z);
            v.cor = if a < 0.045 { escuro } else if [0.36f32, 0.66].iter().any(|k| (a - k * (1.0 - (t / 0.62).powi(2)).max(0.0).sqrt()).abs() < 0.026) { verde * 0.55 } else { verde };
        });
        let mancha = |x: f32, z: f32, r: f32| {
            let n = vec3(x / 0.445f32.powi(2), 0.33 * (1.0 - (x / 0.445).powi(2) - (z / 0.62).powi(2)).max(0.0).sqrt() / 0.33f32.powi(2), z / 0.62f32.powi(2)).normalize();
            pinta(r, 12).apontar_y(n).mover(x, 0.33 * (1.0 - (x / 0.445).powi(2) - (z / 0.62).powi(2)).max(0.0).sqrt() + 0.006, z).pintar(Mat::Louca, cor::hex(0xC9912E))
        };
        let m = casca.mat(Mat::Louca).dois_lados().com(mancha(s * 0.20, 0.22, 0.075)).com(mancha(s * 0.24, -0.20, 0.095));
        b = b.parte(nome, m.mover_v(vec3(0.0, 0.36, -0.20) - q), q, vec3(0.0, 0.92, 0.38).normalize());
    }
    for (s, nome) in [(-1.0f32, "asa_e"), (1.0, "asa_d")] {
        let q = vec3(0.12 * s, 0.58, 0.02);
        // A asa nasce para trás; abrir é trabalho de quem anima.
        let asa = superficie(9, 5, |u, v| {
            let larg = 0.27 * (u * PI).sin().max(0.0).powf(0.6) * (0.55 + 0.45 * u);
            vec3(s * (0.02 + 0.10 * u + larg * v), 0.03 * (v * 9.0).sin() * u, -1.02 * u)
        });
        b = b.parte(nome, asa.dois_lados().pintar(Mat::Cera, cor::hex(0xDCE7D8)).cada(|v| if (v.uv.y * 4.0).rem_euclid(1.0) < 0.16 { v.cor = cor::hex(0x8FA596) }), q, Vec3::Y);
    }
    b.acabar(0.35, 0.4)
}

/// O que fica de um conserto até o dia seguinte: duas tábuas novas com um retalho xadrez costurado de cada lado, e o
/// carretel com a agulha ao pé delas. A parede fica para o lado de -Z. Onde não há parede, o fósforo de trás escora.
pub fn remendo() -> Modelo {
    let deita = 14.0;
    let tabua = |x: f32, alto: f32, tom: u32, k: u64| palito(alto, 0.34, 0.055, cor::hex(tom), k).girar_x(90.0).girar_z(90.0).mover(x, alto * 0.5 - 0.02, 0.0);
    let mut parede = tabua(-0.17, 1.12, 0xE3BE86, 3).com(tabua(0.18, 0.96, 0xD2A66C, 5));
    let (vinho, creme) = (cor::hex(0xB23A2C), cor::hex(0xF0E2C0));
    // A face que encosta na tábua não se vê, e refinada custava mil triângulos em cada pano.
    let pano = retalho(0.60, 0.50, Mat::Linho, vinho, cor::hex(0xF2C14E), 9).manter(|p| p.z > -0.024).refinar(0.06).cada(|v| {
        if v.mat == Mat::Linho {
            let faixa = |a: f32| (a * 6.5 + 0.25).rem_euclid(1.0) < 0.5;
            v.cor = match (faixa(v.p.x), faixa(v.p.y)) {
                (true, true) => vinho,
                (false, false) => creme,
                _ => vinho.lerp(creme, 0.45),
            };
        }
    });
    parede.somar(pano.clone().girar_y(180.0).girar_z(6.0).mover(0.0, 0.58, -0.045));
    parede.somar(pano.girar_z(-7.0).mover(0.0, 0.60, 0.045));
    let mut m = parede.girar_x(-deita);
    m.somar(fosforo(vec3(0.0, 0.0, -0.50), vec3(0.0, 0.86, -0.31), 0.035, 7));
    m.somar(carretel(0.135, 0.25, cor::hex(0xC9A06A), cor::hex(0xF2C14E), 0.85).mover(0.40, 0.0, 0.22));
    m.somar(tubo(&[vec3(0.30, 0.02, 0.36), vec3(0.62, 0.30, 0.10)], |t| 0.017 * (1.0 - 0.75 * t), 6, Ponta::Redonda).pintar(Mat::Metal, cor::hex(0xEDF0EE)));
    m.somar(fio(&[vec3(0.42, 0.14, 0.34), vec3(0.20, 0.03, 0.40), vec3(0.04, 0.05, 0.30), vec3(0.12, 0.40, 0.02)], 0.011, 12, 4, Mat::Corda, cor::hex(0xF2C14E)));
    Modelo::novo("remendo", m).acabar(0.4, 0.3)
}

/// O chão em volta do que quebrou: lascas, serragem, um prego torto e tábuas caídas. Feito para raio 1.
pub fn estrago() -> Modelo {
    let mut d = Dado::novo(23);
    let mut m = Malha::nova();
    let nova = cor::hex(0xE3BE86);
    for k in 0..22 {
        let a = TAU * (k as f32 + d.mm(0.4)) / 22.0;
        let q = d.entre(0.66, 1.04);
        let (l, w) = (d.entre(0.12, 0.30), d.entre(0.035, 0.07));
        let lasca = chapa(&[vec2(-l, -w * 0.6), vec2(l * 0.5, -w), vec2(l, w * 0.2), vec2(-l * 0.3, w), vec2(-l * 0.8, w * 0.4)].map(|p| p * 0.6), &[], 0.032, 0.008).girar_x(-90.0);
        m.somar(lasca.girar_z(d.mm(14.0)).girar_y(d.f() * 360.0).mover(a.cos() * q, 0.022, a.sin() * q).pintar(Mat::Madeira, cor::variar(nova, &mut d, 0.22)));
    }
    for k in 0..6 {
        let (a, r) = (TAU * k as f32 / 6.0 + d.mm(0.3), d.entre(0.10, 0.19));
        let monte = torno(&[vec2(r, -0.02), vec2(r * 0.6, 0.028), vec2(0.0, 0.05)], 12, 70.0).tremer(0.007, 5.0, k);
        m.somar(monte.mover(a.cos() * 0.86, 0.0, a.sin() * 0.86).pintar(Mat::Terra, cor::hex(0xF2CE96)));
    }
    // Três tábuas roídas, uma encostada na outra, com a mordida redonda na ponta.
    let roida = |comp: f32, tom: u32| {
        let w = 0.085;
        let mut l = vec![vec2(-comp * 0.5, -w), vec2(comp * 0.5 - 0.03, -w), vec2(comp * 0.5, -w * 0.62)];
        l.extend((0..=4).map(|k| PI * (1.5 - k as f32 / 4.0)).map(|a| vec2(comp * 0.5 - 0.01 + a.cos() * 0.042, w * 0.1 + a.sin() * 0.042)));
        l.extend([vec2(comp * 0.5 - 0.03, w), vec2(-comp * 0.5, w)]);
        chapa(&l, &[], 0.050, 0.011).girar_x(-90.0).pintar(Mat::Madeira, cor::hex(tom))
    };
    m.somar(roida(0.86, 0xB98C58).girar_y(24.0).mover(0.30, 0.03, 0.92));
    m.somar(roida(0.72, 0xC9A06A).girar_z(16.0).girar_y(-38.0).mover(0.22, 0.12, 0.84));
    m.somar(roida(0.66, 0xA87F50).girar_y(74.0).mover(-0.88, 0.03, 0.30));
    let prego = |x: f32, z: f32, g: f32| {
        let l = curva(&[vec3(0.0, 0.0, 0.0), vec3(0.0, 0.0, 0.12), vec3(0.05, 0.02, 0.21)], 5);
        tubo(&l, |_| 0.014, 5, Ponta::Redonda).com(cilindro(0.036, 0.014, 0.003, 8).girar_x(90.0)).pintar(Mat::Ferrugem, cor::FERRO).girar_y(g).mover(x, 0.030, z)
    };
    m.somar(prego(-0.42, 0.86, 40.0));
    m.somar(prego(0.92, 0.18, 160.0));
    Modelo::novo("estrago", m).acabar(0.5, 0.3)
}
