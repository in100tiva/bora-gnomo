//! Ícones das novidades, na regra dos antigos: 1 u, meio na origem, de frente para +Z, volume gordo e até quatro cores.
use crate::insetos::cabeca_de_formiga;
use engenhocas::oficina::*;
use forja::prelude::*;

/// Tomba a peça (graus em x, y e z), centra na origem e ajusta ao quadro de 0,95 × 0,78 u.
fn icone(nome: &'static str, m: Malha, giro: [f32; 3]) -> Modelo {
    let m = m.girar_z(giro[2]).girar_y(giro[1]).girar_x(giro[0]);
    let (a, b) = m.limites();
    let t = b - a;
    let k = (0.95 / t.x).min(0.78 / t.y);
    acabar_no_ar(Modelo::novo(nome, m.mover_v((a + b) * -0.5).escalar_t(k)), 0.3, 0.3)
}
fn pts(l: &[(f32, f32)]) -> Vec<Vec2> {
    l.iter().map(|&(x, y)| vec2(x, y)).collect()
}
/// Recorte de feltro gordo com o canto redondo.
fn feltro(l: &[(f32, f32)], canto: f32, esp: f32, c: Vec3) -> Malha {
    Fofo::novo(arredondar(&pts(l), canto, 2, true), esp, esp * 0.5).malha(0.055, c).simplificar(620, 0.005)
}
/// Seta gorda apontando para +Y, com o meio na origem e 1 de altura.
fn seta(c: Vec3) -> Malha {
    feltro(&[(-0.15, -0.50), (0.15, -0.50), (0.15, 0.02), (0.38, 0.02), (0.0, 0.50), (-0.38, 0.02), (-0.15, 0.02)], 0.05, 0.20, c)
}

const VERDE: Vec3 = cor::hex(0x7E9A3A);
const BARRO: Vec3 = cor::hex(0x9A6A42);
const OURO: Vec3 = cor::hex(0xE9AE3A);
const MADEIRA: Vec3 = cor::hex(0xC98F55);

// ---------- o que se cata na mata ----------

pub fn ico_bolota() -> Modelo {
    let fruto = noz(0.26, 18, cor::hex(0xB9803F));
    let folha = |g: f32, x: f32, y: f32| {
        // Folha de carvalho: a borda faz ondas.
        let l: Vec<Vec2> = (0..28).map(|k| TAU * k as f32 / 28.0).map(|a| vec2(a.cos() * 0.34, a.sin() * (0.155 + 0.045 * (a * 7.0).cos()))).collect();
        let nervo = fio(&[vec3(-0.40, 0.0, 0.03), vec3(0.28, 0.0, 0.035)], 0.014, 3, 4, Mat::Folha, cor::hex(0x55702A));
        chapa(&l, &[], 0.045, 0.014).pintar(Mat::Folha, VERDE).com(nervo).girar_z(g).mover(x, y, -0.10)
    };
    icone("ico_bolota", juntar([fruto.girar_z(-14.0), folha(148.0, -0.30, 0.25), folha(28.0, 0.34, 0.27)]), [14.0, -10.0, 0.0])
}

pub fn ico_urtiga() -> Modelo {
    let folha = |t: f32, g: f32, x: f32, y: f32, z: f32| {
        // Borda de serra, que é como se conhece urtiga de longe.
        let meia = |u: f32| 0.23 * (u * PI).sin().max(0.0).powf(0.75) * (1.15 - 0.5 * u);
        let lado = |s: f32| (1..12).map(move |k| k as f32 / 12.0).map(move |u| vec2(u + if (u * 12.0) as i32 % 2 == 0 { 0.045 } else { -0.01 }, s * meia(u) * if (u * 12.0) as i32 % 2 == 0 { 1.12 } else { 0.80 }));
        let l: Vec<Vec2> = std::iter::once(Vec2::ZERO).chain(lado(-1.0)).chain([vec2(1.02, 0.0)]).chain(lado(1.0).collect::<Vec<_>>().into_iter().rev()).map(|p| p * t).collect();
        let nervo = fio(&[vec3(0.02, 0.0, 0.028), vec3(0.86 * t, 0.0, 0.03)], 0.013, 3, 4, Mat::Folha, cor::hex(0xA9C06A));
        chapa(&l, &[], 0.040, 0.010).pintar(Mat::Folha, cor::hex(0x4F7A32)).com(nervo).girar_y(-14.0).girar_z(g).mover(x, y, z)
    };
    let caule = tubo(&curva(&[vec3(0.03, -0.60, 0.0), vec3(-0.02, -0.2, 0.0), vec3(0.0, 0.22, 0.0)], 6), |t| 0.045 - 0.014 * t, 7, Ponta::Plana).pintar(Mat::Folha, cor::hex(0x6C8A3C));
    // Os pelinhos que queimam.
    let espinho = |p: Vec3, para: Vec3| cone(0.013, 0.085, 4).apontar_y(para.normalize()).mover_v(p).pintar(Mat::Cera, cor::hex(0xF4F1DE));
    let pelos = juntar((0..7).map(|k| espinho(vec3(0.0, -0.50 + 0.10 * k as f32, 0.02), vec3(if k % 2 == 0 { 1.0 } else { -1.0 }, 0.35, 0.4))));
    icone("ico_urtiga", juntar([caule, pelos, folha(0.52, 200.0, -0.02, -0.18, 0.03), folha(0.52, -20.0, 0.02, -0.14, 0.03), folha(0.46, 152.0, -0.02, 0.10, 0.02), folha(0.46, 30.0, 0.02, 0.12, 0.02), folha(0.46, 92.0, 0.0, 0.18, 0.05)]), [6.0, -8.0, 4.0])
}

pub fn ico_mel() -> Modelo {
    let p = pts(&[(0.0, -0.36), (0.24, -0.36), (0.34, -0.22), (0.37, 0.0), (0.31, 0.20), (0.25, 0.27), (0.29, 0.33), (0.26, 0.36), (0.21, 0.31), (0.0, 0.30)]);
    let pote = torno(&p, 22, 60.0).pintar(Mat::Louca, cor::hex(0xC9784A)).tingir(|v| Vec3::splat(1.0 + 0.12 * (v.p.y * 30.0).sin()));
    let mel = cor::hex(0xF2A21C);
    // O mel transborda e escorre em três línguas.
    let cobre = elipsoide(0.265, 0.075, 0.265, 6).mover(0.0, 0.325, 0.0).pintar(Mat::Cera, mel);
    let lingua = |a: f32, ate: f32, g: f32| {
        let (s, c) = a.to_radians().sin_cos();
        let l = [(0.24, 0.35), (0.305, 0.32), (0.295, 0.20), (0.375, 0.02), (0.37, ate)].map(|(r, y)| vec3(s * r, y, c * r));
        tubo(&curva(&l, 9), |t| g * (0.85 + 0.35 * t), 7, Ponta::Redonda).pintar(Mat::Cera, mel)
    };
    let colher = {
        let cabo = tubo(&[vec3(0.0, 0.10, 0.0), vec3(0.0, 0.74, 0.0)], |_| 0.034, 7, Ponta::Redonda);
        let anel = |y: f32, r: f32| torno(&pts(&[(0.0, -0.028), (r, -0.028), (r, 0.028), (0.0, 0.028)]), 12, 40.0).mover(0.0, y, 0.0);
        juntar([cabo, anel(0.04, 0.10), anel(0.12, 0.12), anel(-0.04, 0.08)]).pintar(Mat::Madeira, MADEIRA)
    };
    icone("ico_mel", juntar([pote, cobre, lingua(-22.0, -0.10, 0.055), lingua(18.0, 0.03, 0.045), lingua(48.0, -0.16, 0.05), colher.girar_z(-27.0).mover(0.10, 0.34, -0.02)]), [14.0, 0.0, -5.0])
}

pub fn ico_amora() -> Modelo {
    let mut d = Dado::novo(6);
    let cacho = |x: f32, y: f32, z: f32, k: f32, n: usize, tom: Vec3, d: &mut Dado| {
        let bagos = juntar((0..n).map(|i| {
            // Espiral de girassol em volta de um ovo.
            let (h, a) = (1.0 - 2.0 * (i as f32 + 0.5) / n as f32, i as f32 * 2.4);
            let r = (1.0 - h * h).sqrt();
            let p = vec3(a.cos() * r * 0.24, h * 0.30, a.sin() * r * 0.24);
            esfera(0.096, 2).normais(180.0).mover_v(p).pintar(Mat::Louca, cor::variar(tom, d, 0.20))
        }));
        bagos.com(elipsoide(0.20, 0.26, 0.20, 3).pintar(Mat::Louca, tom * 0.5)).escalar_t(k).mover(x, y, z)
    };
    let verde = |x: f32, y: f32, z: f32, k: f32| juntar((0..5).map(|i| folha(0.20 * k, 0.10 * k, 0.1, 34.0, 3).dois_lados().girar_y(72.0 * i as f32 + 15.0))).pintar(Mat::Folha, VERDE).mover(x, y, z);
    let m = juntar([
        cacho(-0.15, -0.04, 0.05, 1.0, 26, cor::hex(0x4A2450), &mut d),
        cacho(0.29, 0.02, -0.12, 0.80, 18, cor::hex(0x8A2A48), &mut d),
        verde(-0.15, 0.27, 0.05, 1.15),
        verde(0.29, 0.27, -0.12, 0.95),
        fio(&[vec3(-0.15, 0.27, 0.05), vec3(-0.10, 0.42, 0.0), vec3(0.03, 0.50, -0.02)], 0.024, 6, 5, Mat::Folha, cor::hex(0x6C8A3C)),
        fio(&[vec3(0.29, 0.27, -0.12), vec3(0.22, 0.42, -0.06), vec3(0.03, 0.50, -0.02)], 0.022, 6, 5, Mat::Folha, cor::hex(0x6C8A3C)),
    ]);
    icone("ico_amora", m, [10.0, -8.0, 4.0])
}

/// Corpo de uma pimenta ao longo de `l`, do cabo para a ponta.
pub(crate) fn pimenta(l: &[Vec3], r: f32, c: Vec3) -> Malha {
    tubo(&curva(l, 14), |t| r * (1.0 - t).max(0.0).powf(0.62) * (0.80 + 0.6 * (t * 2.6).min(1.0)) + 0.008, 12, Ponta::Redonda).pintar(Mat::Louca, c)
}
pub fn ico_pimenta() -> Modelo {
    let vermelha = pimenta(&[vec3(-0.18, 0.25, 0.05), vec3(-0.17, -0.02, 0.07), vec3(-0.04, -0.27, 0.05), vec3(0.22, -0.40, 0.02)], 0.135, cor::hex(0xC92A1E));
    let laranja = pimenta(&[vec3(0.12, 0.28, -0.08), vec3(0.18, 0.06, -0.06), vec3(0.30, -0.12, -0.07), vec3(0.50, -0.19, -0.08)], 0.110, cor::hex(0xE07A22));
    let chapeu = |x: f32, y: f32, z: f32, r: f32| juntar([elipsoide(r, r * 0.62, r, 4).manter(|p| p.y > -r * 0.2).dois_lados().mover(x, y, z), tubo(&curva(&[vec3(x, y + 0.04, z), vec3(x + 0.02, y + 0.15, z), vec3(x + 0.10, y + 0.24, z)], 6), |t| 0.034 - 0.006 * t, 6, Ponta::Plana)]).pintar(Mat::Folha, cor::hex(0x5E8A34));
    icone("ico_pimenta", juntar([vermelha, laranja, chapeu(-0.18, 0.25, 0.05, 0.130), chapeu(0.12, 0.28, -0.08, 0.108)]), [6.0, -10.0, 0.0])
}

pub fn ico_azul() -> Modelo {
    let azul = cor::hex(0x2F62B8);
    let um = |k: f32, x: f32, y: f32, z: f32, g: f32| {
        let copa = torno(&pts(&[(0.0, -0.04), (0.16, -0.05), (0.33, -0.09), (0.37, -0.05), (0.33, 0.10), (0.20, 0.27), (0.07, 0.34), (0.0, 0.35)]), 20, 70.0).pintar(Mat::Cogumelo, azul).cada(|v| if v.n.y < -0.3 { v.cor = cor::hex(0xB9DCEC) });
        let pe = torno(&pts(&[(0.0, -0.46), (0.12, -0.46), (0.135, -0.36), (0.085, -0.15), (0.08, 0.0)]), 12, 70.0).pintar(Mat::Cogumelo, cor::hex(0xCFE4EA));
        // Pintas que brilham sozinhas.
        let pintas = juntar([(0.0, 0.62, 0.070), (0.9, 0.85, 0.050), (-0.95, 0.80, 0.055), (0.45, 1.20, 0.040), (-0.40, 1.22, 0.046)].map(|(a, b, r): (f32, f32, f32)| {
            let n = vec3(a.sin() * b.sin(), b.cos(), a.cos() * b.sin());
            let q = vec3(n.x * 0.355, -0.05 + 0.385 * n.y.powf(0.9), n.z * 0.355);
            elipsoide(r, r * 0.45, r, 3).apontar_y(n).mover_v(q).pintar(Mat::Cera, cor::hex(0x9FF2F6)).brilhar(0.9)
        }));
        juntar([copa, pe, pintas]).escalar_t(k).girar_z(g).mover(x, y, z)
    };
    icone("ico_azul", um(1.0, 0.0, 0.0, 0.0, 6.0).com(um(0.55, 0.40, -0.18, 0.10, -14.0)), [12.0, -6.0, 0.0])
}

// ---------- tempo ----------

/// Nuvem de feltro costurada.
fn nuvem(c: Vec3) -> Malha {
    let l: Vec<Vec2> = (0..44).map(|k| TAU * k as f32 / 44.0).map(|a| {
        let p = Vec2::from_angle(a);
        // Quatro bolas encostadas: vale a mais distante em cada direção.
        let bolas = [(0.0, 0.10, 0.25), (-0.26, 0.0, 0.18), (0.27, 0.01, 0.17), (0.0, -0.03, 0.18)];
        let r = bolas.iter().filter_map(|&(x, y, r)| {
            let (o, b) = (vec2(x, y), p.dot(vec2(x, y)));
            let q = b * b - o.length_squared() + r * r;
            (q > 0.0).then(|| b + q.sqrt())
        }).fold(0.10, f32::max);
        p * r
    }).collect();
    let f = Fofo::novo(l, 0.24, 0.14);
    f.malha(0.055, c).simplificar(900, 0.005).com(f.pespunte(0.045, 0.12, 0.011, cor::hex(0x8796A4)))
}
fn gota(x: f32, y: f32, k: f32, c: Vec3) -> Malha {
    torno(&pts(&[(0.0, -0.10), (0.055, -0.085), (0.082, -0.035), (0.07, 0.03), (0.035, 0.10), (0.0, 0.17)]), 12, 70.0).escalar_t(k).girar_z(-12.0).mover(x, y, 0.03).pintar(Mat::Louca, c)
}
pub fn ico_chuva() -> Modelo {
    let azul = cor::hex(0x3E86C0);
    icone("ico_chuva", juntar([nuvem(cor::hex(0xC3CCD4)), gota(-0.24, -0.34, 1.0, azul), gota(0.0, -0.42, 1.15, azul), gota(0.24, -0.33, 1.0, azul)]), [6.0, -8.0, 0.0])
}
/// Floco de lã com botão no meio.
pub fn ico_neve() -> Modelo {
    let branco = cor::hex(0xEAF2F7);
    let braco = |g: f32| {
        let f = |a: Vec3, b: Vec3, r: f32| tubo(&[a, b], |_| r, 6, Ponta::Redonda);
        juntar([f(Vec3::ZERO, vec3(0.0, 0.47, 0.0), 0.046), f(vec3(0.0, 0.25, 0.0), vec3(0.135, 0.385, 0.0), 0.038), f(vec3(0.0, 0.25, 0.0), vec3(-0.135, 0.385, 0.0), 0.038)]).girar_z(g)
    };
    let m = juntar((0..6).map(|k| braco(60.0 * k as f32))).pintar(Mat::Trico, branco);
    icone("ico_neve", m.com(botao_gordo(0.115, 4, cor::hex(0x4F8FC4), cor::LINHA).mover(0.0, 0.0, 0.05)), [6.0, -14.0, 8.0])
}

// ---------- ferramentas da vila ----------

pub fn ico_mover() -> Modelo {
    let cruz: Vec<(f32, f32)> = (0..4).flat_map(|k| {
        let (s, c) = (k as f32 * PI * 0.5).sin_cos();
        [(0.085, 0.085), (0.085, 0.27), (0.19, 0.27), (0.0, 0.48), (-0.19, 0.27), (-0.085, 0.27)].map(|(x, y): (f32, f32)| (x * c - y * s, x * s + y * c))
    }).collect();
    icone("ico_mover", feltro(&cruz, 0.022, 0.17, OURO).com(botao_gordo(0.115, 4, cor::hex(0xB23A2C), cor::LINHA).mover(0.0, 0.0, 0.10)), [6.0, -14.0, 0.0])
}

/// Torrão redondo de chão visto de cima, com 0,46 de raio e a borda de terra.
fn torrao(topo: Vec3) -> Malha {
    let tampa = torno(&pts(&[(0.42, -0.16), (0.47, -0.08), (0.46, -0.01), (0.40, 0.02), (0.0, 0.03)]), 24, 60.0);
    let fundo = pinta(0.42, 24).girar_x(180.0).mover(0.0, -0.16, 0.0);
    tampa.com(fundo).pintar(Mat::Terra, BARRO).cada(|v| if v.p.y > -0.03 { (v.mat, v.cor) = (Mat::Feltro, topo) })
}
const DEITA: [f32; 3] = [48.0, 0.0, 0.0];

pub fn ico_caminho() -> Modelo {
    // O caminho serpenteia de uma beirada à outra.
    let s = curva(&[vec3(-0.10, 0.0, 0.46), vec3(0.12, 0.0, 0.22), vec3(-0.14, 0.0, -0.08), vec3(0.06, 0.0, -0.44)], 16);
    let trilha = superficie(4, 15, |u, v| {
        let k = (v * 15.0).round() as usize;
        let (p, q) = (s[k.min(15)], s[(k + 1).min(15)] - s[k.max(1) - 1]);
        let n = vec3(-q.z, 0.0, q.x).normalize();
        p + n * (u - 0.5) * mistura(0.30, 0.20, v) + Vec3::Y * (0.048 + 0.028 * (u * PI).sin())
    });
    let pegada = |x: f32, z: f32| elipsoide(0.032, 0.012, 0.052, 3).mover(x, 0.080, z).pintar(Mat::Terra, cor::hex(0x8A5C36));
    let m = juntar([torrao(VERDE), trilha.pintar(Mat::Terra, cor::hex(0xE2B77E)), pegada(-0.01, 0.30), pegada(0.09, 0.18), pegada(-0.06, 0.07), pegada(-0.05, -0.10), pegada(-0.01, -0.26)]);
    icone("ico_caminho", m, DEITA)
}
pub fn ico_relva() -> Modelo {
    let lamina = |a: f32, r: f32, alto: f32, tom: Vec3| {
        let (s, c) = a.sin_cos();
        let pe = vec3(s * r, 0.02, c * r);
        tubo(&curva(&[pe, pe + vec3(s * 0.04, alto * 0.6, c * 0.04), pe + vec3(s * 0.16, alto, c * 0.10)], 5), |t| 0.050 * (1.0 - t) + 0.006, 5, Ponta::Redonda).pintar(Mat::Folha, tom)
    };
    let mut m = torrao(VERDE);
    for k in 0..13 {
        let r = if k < 5 { 0.10 } else { 0.27 };
        m.somar(lamina(k as f32 * 2.4, r, 0.40 - 0.35 * r, cor::hex(if k % 2 == 0 { 0x6C9A2E } else { 0x8FB84A })));
    }
    for (x, z) in [(-0.22, 0.24), (0.27, 0.14)] {
        m.somar(flor(0.105, cor::hex(0xF1E8D2)).mover(x, 0.13, z));
    }
    icone("ico_relva", m, [38.0, 0.0, 0.0])
}
/// Morrinho ou buraco com a seta do que vai acontecer.
fn relevo(nome: &'static str, sobe: bool) -> Modelo {
    let h = |r: f32| if sobe { 0.24 * (1.0 - degrau(0.10, 0.36, r)) } else { -0.12 * (1.0 - degrau(0.16, 0.33, r)) };
    let topo = superficie(26, 7, |u, v| {
        let (a, r) = (-u * TAU, 0.42 * (1.0 - v).max(0.01));
        vec3(a.cos() * r, 0.03 + h(r), a.sin() * r)
    });
    let corpo = topo.pintar(Mat::Feltro, VERDE).cada(|v| if !sobe && v.p.y < -0.01 { (v.mat, v.cor) = (Mat::Terra, BARRO * 0.8) });
    let borda = torno(&pts(&[(0.0, -0.20), (0.40, -0.20), (0.46, -0.10), (0.46, -0.01), (0.41, 0.032)]), 26, 60.0).pintar(Mat::Terra, BARRO);
    let s = seta(OURO).escalar_t(0.62);
    let s = if sobe { s.mover(0.0, 0.66, 0.0) } else { s.girar_z(180.0).mover(0.0, 0.44, 0.0) };
    icone(nome, corpo.com(borda).com(s), [30.0, 0.0, 0.0])
}
pub fn ico_subir() -> Modelo {
    relevo("ico_subir", true)
}
pub fn ico_cavar() -> Modelo {
    relevo("ico_cavar", false)
}
/// Rolo de massa em cima da relva: aplaina.
pub fn ico_aplainar() -> Modelo {
    let rolo = torno(&pts(&[(0.0, -0.34), (0.15, -0.34), (0.165, -0.31), (0.165, 0.31), (0.15, 0.34), (0.0, 0.34)]), 18, 40.0).pintar(Mat::Madeira, cor::hex(0xDDB27A));
    let cabo = |s: f32| tubo(&[vec3(0.0, s * 0.33, 0.0), vec3(0.0, s * 0.52, 0.0)], |t| 0.050 + 0.018 * (t * PI).sin(), 9, Ponta::Redonda).pintar(Mat::MadeiraPintada, cor::hex(0xB23A2C));
    let barra = juntar([rolo, cabo(1.0), cabo(-1.0)]).girar_z(90.0).mover(0.0, 0.18, 0.08);
    let liso = elipsoide(0.36, 0.015, 0.16, 4).mover(0.0, 0.036, 0.25).pintar(Mat::Feltro, cor::hex(0xA9BF5C));
    icone("ico_aplainar", juntar([torrao(VERDE), liso, barra]), [36.0, -10.0, 0.0])
}

pub fn ico_pintar() -> Modelo {
    let tinta = cor::hex(0xC8412E);
    let cabo = torno(&pts(&[(0.0, 0.06), (0.052, 0.06), (0.070, 0.20), (0.040, 0.50), (0.034, 0.64), (0.0, 0.67)]), 12, 60.0).pintar(Mat::MadeiraPintada, cor::hex(0x3F7F8E));
    let aro = torno(&pts(&[(0.0, -0.12), (0.095, -0.12), (0.092, 0.0), (0.060, 0.10), (0.0, 0.10)]), 14, 40.0).pintar(Mat::Metal, cor::hex(0xD9C07A));
    let cerda = torno(&pts(&[(0.0, -0.46), (0.030, -0.40), (0.095, -0.27), (0.105, -0.18), (0.088, -0.10), (0.0, -0.10)]), 14, 60.0).tremer(0.006, 22.0, 3).pintar(Mat::Feltro, tinta).cada(|v| if v.p.y > -0.20 { v.cor = cor::hex(0xE6D3AA) });
    let pincel = juntar([cabo, aro, cerda]).girar_z(-38.0);
    // A pincelada que ele acabou de dar.
    let mancha = feltro(&[(-0.52, -0.40), (-0.20, -0.46), (0.10, -0.40), (0.12, -0.30), (-0.14, -0.29), (-0.46, -0.27)], 0.05, 0.07, tinta);
    icone("ico_pintar", pincel.mover(0.02, 0.0, 0.06).com(mancha), [4.0, -10.0, 0.0])
}
pub fn ico_melhorar() -> Modelo {
    let p = [(-0.15, -0.50), (0.15, -0.50), (0.15, 0.02), (0.38, 0.02), (0.0, 0.50), (-0.38, 0.02), (-0.15, 0.02)];
    let f = Fofo::novo(arredondar(&pts(&p), 0.05, 2, true), 0.22, 0.11);
    icone("ico_melhorar", f.malha(0.050, cor::hex(0x7FA63C)).simplificar(900, 0.004).com(f.pespunte(0.060, 0.11, 0.014, cor::hex(0xF4ECCB))), [4.0, -14.0, 0.0])
}
pub fn ico_consertar() -> Modelo {
    let cabo = torno(&pts(&[(0.0, -0.56), (0.060, -0.55), (0.066, -0.36), (0.045, -0.10), (0.050, 0.36), (0.0, 0.36)]), 12, 60.0).pintar(Mat::Madeira, MADEIRA);
    let aco = cor::hex(0xC9CDCB);
    let cabeca = juntar([
        caixa(0.30, 0.17, 0.16, 0.030).mover(-0.02, 0.27, 0.0),
        cilindro(0.105, 0.12, 0.022, 16).girar_z(90.0).mover(0.30, 0.27, 0.0),
        // A unha de arrancar prego.
        chapa(&pts(&[(-0.15, 0.35), (-0.15, 0.19), (-0.34, 0.16), (-0.46, 0.05), (-0.42, 0.20), (-0.30, 0.31)]), &[], 0.13, 0.02),
    ]).pintar(Mat::Metal, aco);
    icone("ico_consertar", cabo.com(cabeca).girar_z(28.0), [6.0, -18.0, 0.0])
}

pub fn ico_panela() -> Modelo {
    let ferro = cor::hex(0x4A4E55);
    let p = pts(&[(0.0, -0.30), (0.22, -0.28), (0.36, -0.14), (0.38, 0.04), (0.32, 0.16), (0.37, 0.21), (0.34, 0.245), (0.29, 0.205), (0.0, 0.15)]);
    let corpo = torno(&p, 24, 60.0).pintar(Mat::Metal, ferro);
    let sopa = elipsoide(0.30, 0.045, 0.30, 6).mover(0.0, 0.185, 0.0).pintar(Mat::Cera, cor::hex(0x8FB63C));
    let bolhas = juntar([(-0.12, 0.05, 0.062), (0.06, -0.10, 0.048), (0.02, 0.13, 0.040), (-0.02, -0.02, 0.034)].map(|(x, z, r)| esfera(r, 4).mover(x, 0.225, z).pintar(Mat::Cera, cor::hex(0xC5DE72))));
    let alca = |s: f32| rosca(0.085, 0.026, 12, 6).girar_x(90.0).mover(s * 0.42, 0.05, 0.0).pintar(Mat::Metal, ferro * 0.8);
    let colher = tubo(&[vec3(0.10, 0.12, 0.02), vec3(0.34, 0.62, -0.10)], |_| 0.034, 8, Ponta::Redonda).pintar(Mat::Madeira, MADEIRA);
    let pes = juntar([-0.20f32, 0.20].map(|x| esfera(0.060, 4).mover(x, -0.31, 0.10).pintar(Mat::Metal, ferro * 0.8)));
    icone("ico_panela", juntar([corpo, sopa, bolhas, alca(1.0), alca(-1.0), colher, pes]), [24.0, 0.0, -3.0])
}
pub fn ico_inseto() -> Modelo {
    let antenas = juntar([-1.0f32, 1.0].map(|s| {
        let l = [vec3(s * 0.065, 0.12, 0.05), vec3(s * 0.11, 0.24, 0.06), vec3(s * 0.21, 0.27, 0.08)];
        fio(&l, 0.019, 7, 5, Mat::Louca, cor::hex(0x4E1C14)).com(esfera(0.036, 4).mover_v(l[2]).pintar(Mat::Louca, cor::hex(0x7E2E20)))
    }));
    icone("ico_inseto", cabeca_de_formiga().com(antenas), [10.0, -12.0, 0.0])
}

// ---------- o que se pendura na casa: no tamanho de um bolso, os de verdade viram linha ----------

/// Onde passa a corda que pende de um prego ao outro.
fn em_arco(x: f32) -> Vec3 {
    vec3(x, 0.30 - 0.24 * (1.0 - (x / 0.5).powi(2)), 0.0)
}
fn corda(c: Vec3) -> Malha {
    let l: Vec<Vec3> = (0..=8).map(|k| em_arco(k as f32 / 8.0 - 0.5)).collect();
    let prego = |x: f32| esfera(0.048, 4).mover_v(em_arco(x)).pintar(Mat::Metal, cor::hex(0xD9C07A));
    juntar([fio(&l, 0.022, 12, 5, Mat::Linho, c), prego(-0.5), prego(0.5)])
}
pub fn ico_lanternas() -> Modelo {
    let uma = |x: f32| {
        let tampa = cilindro(0.080, 0.075, 0.015, 12).mover(0.0, -0.06, 0.0).pintar(Mat::Metal, OURO);
        let luz = elipsoide(0.132, 0.165, 0.132, 5).mover(0.0, -0.21, 0.0).pintar(Mat::Cera, cor::hex(0xE4F07A)).brilhar(0.85);
        tampa.com(luz).mover_v(em_arco(x))
    };
    icone("ico_lanternas", juntar([corda(cor::hex(0x5A4634)), uma(-0.33), uma(0.0), uma(0.33)]), [6.0, -8.0, 0.0])
}
pub fn ico_bandeirinhas() -> Modelo {
    // Ponta rombuda: mais fina que o chanfro ela viraria do avesso.
    let pano = arredondar(&pts(&[(-0.122, 0.02), (-0.032, -0.34), (0.032, -0.34), (0.122, 0.02)]), 0.028, 3, true);
    let uma = |x: f32, c: u32| chapa(&pano, &[], 0.055, 0.014).pintar(Mat::Feltro, cor::hex(c)).mover_v(em_arco(x));
    icone("ico_bandeirinhas", juntar([corda(cor::hex(0xEFE3C4)), uma(-0.36, 0xC23B2E), uma(-0.12, 0xE3A92F), uma(0.12, 0x2F8F8B), uma(0.36, 0xF0E4C6)]), [4.0, -8.0, 0.0])
}
pub fn ico_trepadeira() -> Modelo {
    let l = curva(&[vec3(-0.16, -0.48, 0.0), vec3(0.13, -0.25, 0.02), vec3(-0.12, 0.0, 0.0), vec3(0.13, 0.25, 0.02), vec3(-0.04, 0.46, 0.0)], 22);
    let caule = tubo(&l, |t| 0.042 - 0.016 * t, 7, Ponta::Redonda).pintar(Mat::Folha, cor::hex(0x5A6E30));
    // Folha gorda em forma de coração, uma de cada lado do cipó.
    let coracao = pts(&[(0.0, 0.0), (0.03, -0.11), (0.12, -0.145), (0.22, -0.09), (0.33, 0.0), (0.22, 0.09), (0.12, 0.145), (0.03, 0.11)]);
    let folha = |k: usize, g: f32, t: f32| {
        let nervo = fio(&[vec3(0.02, 0.0, 0.026), vec3(0.28, 0.0, 0.028)], 0.012, 3, 4, Mat::Folha, cor::hex(0xB4C97A));
        let tom = cor::hex(if k.is_multiple_of(2) { 0x5E8A34 } else { 0x7FA63C });
        chapa(&coracao, &[], 0.045, 0.012).pintar(Mat::Folha, tom).com(nervo).escalar_t(t).girar_z(g).mover_v(l[k] + Vec3::Z * 0.035)
    };
    let folhas = juntar([(1, 150.0, 0.95), (4, -12.0, 1.0), (7, 28.0, 0.85), (10, 168.0, 1.0), (13, 205.0, 0.85), (15, 14.0, 1.0), (18, -20.0, 0.75), (19, 160.0, 0.85), (21, 80.0, 0.70)].map(|(k, g, t)| folha(k, g, t)));
    let botao = |k: usize, x: f32, c: u32| flor(0.105, cor::hex(c)).girar_x(90.0).mover_v(l[k] + vec3(x, 0.0, 0.085));
    icone("ico_trepadeira", juntar([caule, folhas, botao(6, -0.10, 0xF1E8D2), botao(16, 0.03, 0xD9748E)]), [4.0, -10.0, 0.0])
}

// ---------- as duas abas do rolo ----------

pub fn ico_casa() -> Modelo {
    let parede = feltro(&[(-0.32, -0.40), (0.32, -0.40), (0.32, 0.12), (-0.32, 0.12)], 0.03, 0.18, cor::hex(0xEBDDB9));
    let telhado = feltro(&[(-0.47, 0.06), (0.47, 0.06), (0.10, 0.44), (-0.10, 0.44)], 0.05, 0.26, cor::hex(0xB8402E));
    let porta = feltro(&[(-0.10, -0.38), (0.10, -0.38), (0.10, -0.12), (0.0, -0.04), (-0.10, -0.12)], 0.02, 0.06, cor::hex(0x3F7F8E)).mover(-0.10, 0.0, 0.10);
    icone("ico_casa", juntar([parede, telhado, porta, botao_gordo(0.075, 4, OURO, cor::LINHA).mover(0.17, -0.12, 0.10)]), [6.0, -14.0, 0.0])
}
/// Flor de feltro com botão no meio.
pub fn ico_enfeite() -> Modelo {
    let p: Vec<Vec2> = (0..60).map(|k| TAU * k as f32 / 60.0).map(|a| Vec2::from_angle(a) * (0.31 + 0.12 * (a * 6.0).cos())).collect();
    let f = Fofo::novo(p, 0.16, 0.10);
    let folha = |g: f32| feltro(&[(0.0, 0.0), (0.16, 0.10), (0.40, 0.06), (0.20, -0.08)], 0.03, 0.08, VERDE).girar_z(g).mover(0.0, -0.34, -0.06);
    icone("ico_enfeite", juntar([f.malha(0.055, cor::hex(0xD9748E)).simplificar(900, 0.005), botao_gordo(0.145, 4, OURO, cor::hex(0x9A4A2A)).mover(0.0, 0.0, 0.10), folha(-14.0), folha(194.0)]), [6.0, -12.0, 0.0])
}
