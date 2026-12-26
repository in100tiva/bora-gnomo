//! Enfeites de casa que servem em qualquer uma: nascem na origem, de frente para +Z, e o jogo os põe nos pontos `adorno_*` de cada moradia.
use casas::comum::*;
use engenhocas::oficina::{capim, enrolado, flor, prancheta};
use forja::prelude::*;

/// Jardineira de palito de sorvete, cheia de flor.
pub fn floreira() -> Modelo {
    let mut d = Dado::novo(3);
    let (l, a, p) = (1.02, 0.27, 0.30);
    let mut m = Malha::nova();
    for (s, tom) in [(1.0, 0xC9A06A), (-1.0, 0xB98C58)] {
        for k in 0..2 {
            m.somar(prancheta(l + d.mm(0.05), a * 0.52, 0.035, cor::hex(tom), 5 + k + (s as i64 + 1) as u64).mover(d.mm(0.02), a * (0.27 + 0.50 * k as f32), s * p * 0.5));
        }
        m.somar(prancheta(p, a * 0.98, 0.035, cor::hex(0xA87F50), 9).girar_y(90.0).mover(s * l * 0.46, a * 0.5, 0.0));
    }
    m.somar(caixa(l * 0.92, 0.05, p * 0.92, 0.012).refinar(0.2).tremer(0.02, 6.0, 4).mover(0.0, a * 0.86, 0.0).pintar(Mat::Terra, cor::hex(0x54402F)));
    let tons = [0xC8483A, 0xE8DCC0, 0xD9A23E, 0xD98AA0, 0xC8483A, 0xE8DCC0, 0x8A6AA8].map(cor::hex);
    for (k, tom) in tons.into_iter().enumerate() {
        let x = mistura(-0.41, 0.41, k as f32 / 6.0) + d.mm(0.03);
        let (z, h) = (if k % 2 == 0 { 0.055 } else { -0.05 }, a + d.entre(0.16, 0.34));
        let topo = vec3(x + d.mm(0.05), h, z + 0.05);
        m.somar(tubo(&[vec3(x, a * 0.8, z), vec3(x, (a + h) * 0.5, z), topo], |_| 0.014, 4, Ponta::Aberta).pintar(Mat::Folha, cor::FOLHA));
        m.somar(flor(d.entre(0.095, 0.13), cor::variar(tom, &mut d, 0.06)).girar_x(d.entre(20.0, 42.0)).girar_z(d.mm(14.0)).mover_v(topo + Vec3::Y * 0.01));
        if k % 2 == 1 {
            m.somar(capim(5, 0.22, 60 + k as u64).mover(x + 0.05, a * 0.84, 0.04));
        }
    }
    // Um ramo que já passou da borda.
    let cai: Trilho = curva(&[vec3(0.30, a * 0.95, 0.16), vec3(0.34, a * 0.70, 0.185), vec3(0.28, a * 0.35, 0.185), vec3(0.33, 0.04, 0.19)], 8).into_iter().map(|p| (p, Vec3::Z)).collect();
    m.somar(cipo(&cai, cor::hex(0xE9E1F0), 7));
    Modelo::novo("adorno_floreira", m).acabar(0.5, 0.4)
}

/// Cata-vento de papel num palito. A parte `pas` gira em volta de Z.
pub fn catavento() -> Modelo {
    let topo = vec3(0.0, 0.98, 0.0);
    let pau = fosforo(vec3(0.0, -0.12, -0.07), topo + vec3(0.0, 0.0, -0.07), false);
    com_pas(Modelo::novo("adorno_catavento", pau), topo, 0.42).acabar(0.4, 0.3)
}

/// Põe as pás em `p`, viradas um pouco para cima: a câmera do jogo olha do alto, e de pé elas somem de perfil.
pub fn com_pas(m: Modelo, p: Vec3, r: f32) -> Modelo {
    let deita = Quat::from_rotation_x(-0.5);
    m.parte("pas", pas(r).girar(deita), p, deita * Vec3::Z)
}

/// As quatro pás dobradas de um papel só, com um alfinete no meio. De frente para +Z.
pub fn pas(r: f32) -> Malha {
    let tons = [0xB8321F, 0xE9DCB8, 0x23707C, 0xCF8A1C].map(cor::hex);
    let mut m = Malha::nova();
    for (k, tom) in tons.into_iter().enumerate() {
        let giro = 90.0 * k as f32;
        // Do meio até a ponta, o papel deitado; dali ele dobra por cima e volta com o bico preso no alfinete.
        let pa = superficie(8, 4, |u, v| {
            let reta = vec2(1.0, 0.0) * r * v;
            let barriga = Vec2::from_angle(0.95) * r * 0.95 * (u * PI).sin().max(0.0).powf(0.8) * v;
            (reta * (1.0 - u) + barriga).extend((0.24 * (u * PI).sin() + 0.10 * u) * r * v)
        });
        m.somar(pa.dois_lados().pintar(Mat::Feltro, tom).girar_z(giro));
    }
    let cabeca = esfera(r * 0.10, 4).mover(0.0, 0.0, r * 0.14).pintar(Mat::Louca, cor::hex(0xB5342B));
    m.com(cabeca)
}

/// Guirlanda de folhas e frutinhas, com um laço embaixo.
pub fn guirlanda() -> Modelo {
    let mut d = Dado::novo(15);
    let r = 0.225;
    let mut m = rosca(r, 0.034, 20, 5).girar_x(90.0).pintar(Mat::Casca, cor::hex(0x6A4A30));
    for k in 0..26 {
        let a = TAU * (k as f32 + d.mm(0.3)) / 26.0;
        let fora = vec3(a.cos(), a.sin(), 0.0);
        let para = (vec3(-a.sin(), a.cos(), 0.0) + fora * d.mm(0.9) + Vec3::Z * d.entre(0.15, 0.5)).normalize();
        let n = (Vec3::Z - para * para.z).normalize_or(Vec3::Y);
        let q = Quat::from_mat3(&glam::Mat3::from_cols(para, n, para.cross(n)));
        m.somar(folha(0.13, 0.075, 0.3, 20.0, 3).dois_lados().pintar(Mat::Folha, cor::variar(cor::hex(0x3F6A36), &mut d, 0.25)).girar(q).mover_v(fora * (r + d.mm(0.025)) + Vec3::Z * 0.025));
    }
    for k in 0..9 {
        let a = TAU * (k as f32 + d.mm(0.35)) / 9.0;
        m.somar(esfera(d.entre(0.022, 0.032), 3).mover(a.cos() * (r + d.mm(0.03)), a.sin() * (r + d.mm(0.03)), 0.068).pintar(Mat::Louca, cor::hex(0xC2352A)));
    }
    m.somar(laco_de_fita(0.24, cor::hex(0xD0A23E)).mover(0.0, -r - 0.01, 0.06));
    Modelo::novo("adorno_guirlanda", m).acabar(0.4, 0.2)
}

/// Caixa de correio: latinha de bala num fósforo, com a carta para fora e a bandeira levantada.
pub fn correio() -> Modelo {
    let y = 0.86;
    let mut m = fosforo(vec3(0.0, -0.12, 0.0), vec3(0.0, y + 0.02, 0.0), true);
    m.somar(enrolado(0.055, 3, 0.020, 8, cor::LINHO).mover(0.0, y - 0.10, 0.0));
    let (l, a, p) = (0.34, 0.20, 0.50);
    let perfil: Vec<Vec2> = [vec2(-l * 0.5, 0.0), vec2(l * 0.5, 0.0)].into_iter().chain((0..=8).map(|k| PI * k as f32 / 8.0).map(|t| vec2(t.cos() * l * 0.5, a + t.sin() * l * 0.5))).collect();
    let azul = cor::hex(0x3F6E88);
    m.somar(chapa(&perfil, &[], p, 0.018).mover(0.0, y, 0.02).refinar(0.3).pintar(Mat::Louca, azul).tingir(|v| Vec3::splat(0.9 + 0.15 * v.n.y)));
    // A tampa abriu para a frente, presa por baixo.
    let tampa: Vec<Vec2> = perfil.iter().map(|q| *q * 0.97).collect();
    m.somar(chapa(&tampa, &[], 0.024, 0.008).girar_x(62.0).mover(0.0, y + 0.01, p * 0.5 + 0.03).pintar(Mat::Louca, azul * 0.85));
    m.somar(rosto_escuro(&perfil).mover(0.0, y + 0.012, p * 0.5 + 0.022));
    let carta = caixa(0.24, 0.17, 0.02, 0.008).pintar(Mat::Papel, cor::hex(0xEDE4CC)).com(rodela(0.032, 10).mover(0.0, 0.0, 0.014).pintar(Mat::Cera, cor::hex(0xB5342B)));
    m.somar(carta.girar_x(-18.0).girar_z(9.0).mover(0.01, y + 0.17, p * 0.5 + 0.08));
    let bandeira = caixa(0.02, 0.30, 0.045, 0.008).mover(0.0, 0.13, 0.0).com(caixa(0.022, 0.12, 0.17, 0.008).mover(0.0, 0.25, 0.08)).pintar(Mat::MadeiraPintada, cor::hex(0xC2412F));
    m.somar(bandeira.mover(l * 0.5 + 0.02, y + 0.14, -0.10));
    // Grama teimosa no pé.
    m.somar(capim(7, 0.26, 5).mover(0.06, 0.0, 0.05));
    Modelo::novo("adorno_correio", m).acabar(0.4, 0.4)
}
fn rosto_escuro(p: &[Vec2]) -> Malha {
    chapa(&p.iter().map(|q| *q * 0.88 + vec2(0.0, 0.012)).collect::<Vec<_>>(), &[], 0.012, 0.004).pintar(Mat::Barro, cor::hex(0x26221F))
}

/// Laçarote de feltro, de frente para +Z, com o nó na origem.
pub fn laco() -> Modelo {
    Modelo::novo("adorno_laco", laco_de_fita(1.10, cor::hex(0xC2412F))).acabar(0.3, 0.3)
}

/// Laço de fita larga: duas alças gordas, duas pontas e o nó. `t` é a largura total.
pub fn laco_de_fita(t: f32, c: Vec3) -> Malha {
    let alca = |s: f32| {
        // A fita sai do nó, dá a volta por cima e volta por trás.
        superficie(14, 4, |u, v| {
            let a = u * TAU;
            let (x, abre) = (0.25 * (1.0 - a.cos()), (u * PI).sin());
            let larg = mistura(0.075, 0.20, abre) * (v * 2.0 - 1.0);
            vec3(s * x, larg + 0.05 * abre, 0.10 * a.sin() * abre + 0.045 - 0.05 * (v * 2.0 - 1.0).powi(2) * abre) * t
        })
    };
    let ponta = |s: f32| {
        superficie(5, 3, |u, v| {
            let larg = mistura(0.06, 0.135, u) * (v * 2.0 - 1.0);
            // Bico de andorinha na ponta.
            let fim = u * (0.46 - 0.09 * (1.0 - (v * 2.0 - 1.0).abs()) * u);
            vec3(s * (fim * 0.55 + larg * 0.8), -fim + larg * 0.35, 0.03 + 0.05 * (u * 4.0).sin()) * t
        })
    };
    let pano = juntar([alca(1.0), alca(-1.0), ponta(1.0), ponta(-1.0)]).normais(70.0).dois_lados().pintar(Mat::Feltro, c);
    let no = caixa(0.15, 0.19, 0.15, 0.06).escalar_t(t).mover(0.0, 0.01 * t, 0.055 * t).pintar(Mat::Feltro, c * 0.82);
    pano.com(no)
}
