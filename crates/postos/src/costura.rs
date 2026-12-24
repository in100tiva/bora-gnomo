//! Mesa de costura: um carretel de madeira em pé, com a linha ainda enrolada.
//!
//! Ficha: 2,4 × 1,6 u com o mastro, tampo a 0,62. Madeira clara e linha vermelha mandam; o gorro azul, o
//! tomate de alfinetes e o latão temperam. Conta história: o gorro está pela metade, com a agulha presa no
//! último ponto; o banquinho é um dedal e o alfinete de segurança aberto virou o mastro da oficina.
use crate::oficina::*;
use forja::prelude::*;

const MESA: Vec3 = vec3(-0.25, 0.62, -0.15);
/// Raio do tampo.
const R: f32 = 0.62;
const LINHA_VERMELHA: Vec3 = vec3(0.52, 0.060, 0.055);
/// Onde o alfinete-mastro se finca e onde fica o banquinho.
const MASTRO: Vec3 = vec3(0.60, 0.0, -0.38);
const BANQUINHO: Vec3 = vec3(0.74, 0.0, 0.38);

pub fn mesa_costura() -> Modelo {
    let na_mesa = juntar([
        gorro().mover(-0.25, 0.0, -0.17),
        tomate().girar_y(20.0).mover(0.33, 0.0, -0.24),
        retalho().girar_y(24.0).mover(0.10, 0.004, 0.24),
        fita(),
    ]);
    let m = juntar([carretel(), na_mesa.mover_v(MESA), mastro().girar_y(-22.0).mover_v(MASTRO), banquinho().mover_v(BANQUINHO), aparas()]);
    Modelo::novo("mesa_costura", m)
        .ponto("posto1", vec3(MESA.x, 0.0, 0.90), 180.0)
        .ocupa(MESA.x, MESA.z, R)
        .ocupa(MASTRO.x + 0.08, MASTRO.z, 0.20)
        .ocupa(BANQUINHO.x, BANQUINHO.z, 0.24)
        .acabar(0.5, 0.6)
}

// ---------- carretel ----------

fn carretel() -> Malha {
    let volta = |p: &[(f32, f32)]| torno(&p.iter().map(|&(x, y)| vec2(x, y)).collect::<Vec<_>>(), 34, 42.0);
    let pe = volta(&[(0.55, 0.0), (0.605, 0.012), (R + 0.01, 0.045), (R, 0.085), (0.56, 0.115), (0.44, 0.135)]);
    let tampo = volta(&[(0.44, 0.480), (0.56, 0.495), (R, 0.525), (R + 0.01, 0.565), (0.60, 0.605), (0.555, 0.620), (0.15, 0.622), (0.125, 0.60), (0.115, 0.48)]);
    let fundo = disco(0.125, 14).mover(0.0, 0.50, 0.0).pintar(Mat::Barro, cor::hex(0x2A1C12));
    let madeira = pe.com(tampo).pintar(Mat::Madeira, cor::hex(0xCC9F68)).tremer(0.010, 2.0, 5).cada(|v| {
        // Beira escurecida de mão e o tampo com o veio reto, serrado de uma tábua só.
        let r = vec2(v.p.x, v.p.z).length();
        v.cor *= 1.0 - 0.24 * degrau(0.57, 0.63, r) + 0.10 * ruido3(v.p * 3.0, 4);
        if v.p.y > 0.60 {
            v.uv = vec2(v.p.x, v.p.z);
        }
    });
    // Rótulo redondo do fabricante, comido na beira.
    let rotulo = superficie(26, 1, |u, v| {
        let (a, r) = (-u * TAU, mistura(0.37, 0.16, v));
        let r = r * (1.0 + 0.05 * (1.0 - v) * ruido3(vec3(a.cos(), a.sin(), 0.0) * 4.0, 7));
        vec3(r * a.cos(), 0.630, r * a.sin())
    })
    .pintar(Mat::Papel, cor::hex(0xE2D3AC));
    let aro = superficie(26, 1, |u, v| {
        let (a, r) = (-u * TAU, mistura(0.335, 0.315, v));
        vec3(r * a.cos(), 0.634, r * a.sin())
    })
    .pintar(Mat::Papel, LINHA_VERMELHA);
    juntar([madeira, fundo, rotulo, aro, linha()]).mover(MESA.x, 0.0, MESA.z)
}

/// Linha enrolada: doze voltas em carreira e três que o preguiçoso passou atravessadas.
fn linha() -> Malha {
    const VOLTAS: usize = 12;
    let bojo = |y: f32| 0.505 + 0.035 * (PI * ((y - 0.13) / 0.36)).sin();
    let novelo = superficie(34, VOLTAS * 2, |u, v| {
        let a = -u * TAU;
        let y = 0.125 + 0.37 * v;
        let r = bojo(y) - 0.016 * (v * VOLTAS as f32 * TAU + a).cos() + 0.008 * ruido3(vec3(a.cos(), y * 6.0, a.sin()) * 2.0, 3);
        vec3(r * a.cos(), y, r * a.sin())
    })
    .pintar(Mat::Corda, LINHA_VERMELHA * 0.80);
    let atravessadas = [(0.31, 0.12, 0.4), (0.28, -0.10, 2.0), (0.36, 0.07, 4.1)].map(|(y, sobe, fase)| {
        let p: Vec<Vec3> = (0..=26).map(|k| TAU * k as f32 / 26.0).map(|a| (a, y + sobe * (a + fase).cos())).map(|(a, y)| vec3(a.cos() * (bojo(y) + 0.020), y, a.sin() * (bojo(y) + 0.020))).collect();
        barbante(&p, 0.021, LINHA_VERMELHA * 0.95)
    });
    novelo.com(juntar(atravessadas))
}

// ---------- em cima da mesa ----------

/// Gorro alinhavado, com a ponta caída, a agulha no último ponto e a linha descendo até o carretel.
fn gorro() -> Malha {
    let azul = cor::FELTRO_AZUL;
    let eixo = curva(&[vec3(0.0, 0.0, 0.0), vec3(0.01, 0.20, 0.0), vec3(-0.02, 0.38, 0.01), vec3(-0.12, 0.51, 0.05), vec3(-0.25, 0.49, 0.13), vec3(-0.31, 0.36, 0.17)], 15);
    let raio = [0.275, 0.285, 0.272, 0.246, 0.222, 0.200, 0.172, 0.142, 0.112, 0.084, 0.056, 0.012].map(|r| vec3(r, 0.0, 0.0));
    let pele = |u: f32, v: f32| {
        let (c, a) = (no_perfil(&eixo, v), -u * TAU);
        let rumo = (no_perfil(&eixo, (v + 0.04).min(1.0)) - no_perfil(&eixo, (v - 0.04).max(0.0))).normalize();
        // Pregas onde a ponta dobra.
        let r = no_perfil(&raio, v).x * (1.0 + 0.05 * (v * 34.0).sin() * degrau(0.35, 0.6, v) + 0.05 * ruido3(vec3(a.cos(), v * 3.0, a.sin()) * 1.3, 2));
        c + Quat::from_rotation_arc(Vec3::Y, rumo) * vec3(a.cos() * r, 0.0, a.sin() * r)
    };
    let feltro = superficie(22, 15, pele).pintar(Mat::Feltro, azul).tingir(|v| Vec3::splat(0.86 + 0.14 * degrau(0.0, 0.14, v.p.y)));
    // Beira crua, ainda sem virar.
    let beira: Vec<Vec3> = (0..=22).map(|k| pele(k as f32 / 22.0, 0.0) + Vec3::Y * 0.018).collect();
    let beira = tubo(&beira, |_| 0.026, 6, Ponta::Aberta).pintar(Mat::Feltro, azul * 1.25);
    // Emenda da frente, com os pontos em zigue-zague que vão afrouxando.
    let meio = 0.655;
    let normal = |v: f32| {
        let p = pele(meio, v);
        (p - no_perfil(&eixo, v)).normalize()
    };
    let emenda: Vec<Vec3> = (0..=7).map(|k| 0.02 + 0.075 * k as f32).map(|v| pele(meio, v) + normal(v) * 0.004).collect();
    let emenda = tubo(&emenda, |_| 0.014, 4, Ponta::Aberta).pintar(Mat::Feltro, azul * 0.35);
    let pontos = juntar((0..6).map(|k| {
        let (v, abre) = (0.10 + 0.075 * k as f32, 0.052 - 0.005 * k as f32);
        ponto(pele(meio - abre, v), pele(meio + abre, v + 0.030), normal(v), 0.019)
    }))
    .cor(LINHA_VERMELHA * 1.1);
    // A agulha entra na beira da emenda; o fio sai do buraco e desce para a mesa.
    let (ponta, buraco) = (pele(meio + 0.03, 0.09), vec3(0.34, 0.24, 0.52));
    let haste = tubo(&[ponta - (buraco - ponta) * 0.1, ponta.lerp(buraco, 0.5), buraco], |t| 0.008 + 0.012 * t, 6, Ponta::Redonda);
    let olho = rosca(0.030, 0.011, 12, 5).escalar(1.0, 1.0, 2.0).mover(0.0, 0.0, 0.055).girar(olhar((buraco - ponta).normalize(), Vec3::Y)).mover_v(buraco);
    let agulha = haste.com(olho).pintar(Mat::Metal, cor::hex(0xE4E4E0));
    let b = buraco + (buraco - ponta).normalize() * 0.05;
    let fio = barbante(&curva(&[b + vec3(0.02, 0.03, -0.05), b, b + vec3(0.02, -0.12, 0.04), vec3(0.50, 0.015, 0.50), vec3(0.64, 0.012, 0.42), vec3(0.76, 0.012, 0.52), vec3(0.80, -0.06, 0.56), vec3(0.73, -0.20, 0.48)], 26), 0.013, LINHA_VERMELHA * 1.12);
    juntar([feltro, beira, emenda, pontos, agulha, fio])
}

/// Almofada de alfinetes em forma de tomate, com a coroa de feltro.
fn tomate() -> Malha {
    let pele = |a: f32, v: f32| {
        let t = PI * mistura(0.04, 1.0, v);
        let gomo = 1.0 - 0.09 * (a * 3.0).cos().abs().powi(6) * t.sin();
        let r = 0.205 * t.sin().max(0.0).powf(0.85) * gomo;
        // O miolo de cima afunda onde a linha puxa.
        vec3(r * a.cos(), 0.135 - 0.135 * t.cos() - 0.05 * degrau(0.12, 0.0, r) * degrau(0.6, 1.0, v), r * a.sin())
    };
    let corpo = superficie(30, 10, |u, v| pele(-u * TAU, v)).pintar(Mat::Feltro, cor::hex(0xB8412A));
    let arv = Arvore::nova(&corpo);
    let coroa = contorno(24, |a| 0.050 + 0.075 * (0.5 + 0.5 * (a * 6.0).cos()).powf(1.6));
    let coroa = pintura(&coroa, Mat::Feltro, cor::FELTRO_VERDE).refinar(0.06).girar_x(-90.0).mover(0.0, 0.5, 0.0).grudar_em(&arv, Vec3::NEG_Y, 1.0, 0.012);
    let mut d = Dado::novo(8);
    let alfinetes = juntar([(-2.4, 0.66, 0xE8E2D0), (-0.7, 0.62, 0x3F6E86), (0.9, 0.70, 0xD9A648), (2.2, 0.58, 0xE8E2D0), (3.5, 0.72, 0x3F6E86)].map(|(a, v, c): (f32, f32, u32)| {
        let p = pele(a, v);
        let fora = (vec3(p.x, (p.y - 0.10) * 1.6, p.z).normalize() + vec3(d.mm(0.25), 0.3, d.mm(0.25))).normalize();
        let cabeca = p + fora * d.entre(0.16, 0.24);
        capsula(p - fora * 0.03, cabeca, 0.010, 4).pintar(Mat::Metal, cor::hex(0xD8D8D2)).com(esfera(0.038, 3).mover_v(cabeca).pintar(Mat::Louca, cor::hex(c)))
    }));
    juntar([corpo, coroa, alfinetes])
}

/// Molde de feltro riscado de giz e o botão que vai nele.
fn retalho() -> Malha {
    let molde = arredondar(&[vec2(-0.21, -0.13), vec2(0.20, -0.15), vec2(0.03, 0.22)], 0.02, 2, true);
    let feltro = chapa(&molde, &[], 0.022, 0.006).pintar(Mat::Feltro, cor::FELTRO_AZUL * 1.15);
    let giz = costura(&reamostrar(&[vec3(-0.15, -0.10, 0.013), vec3(0.145, -0.115, 0.013), vec3(0.027, 0.155, 0.013), vec3(-0.15, -0.10, 0.013)], 24), |_| Vec3::Z, 0.075, 0.008, cor::LINHA);
    let furos = [vec2(-0.032, 0.0), vec2(0.032, 0.0)].map(|q| contorno(6, |_| 0.015).iter().map(|v| *v + q).collect());
    let botao = chapa(&contorno(16, |_| 0.092), &furos, 0.036, 0.0115).pintar(Mat::Louca, cor::hex(0xE0C58E)).mover(0.25, -0.12, 0.012);
    juntar([feltro, giz, botao]).girar_x(-90.0).mover(0.0, 0.014, 0.0)
}

/// Fita métrica que atravessa a mesa, cai pela beira esquerda e se enrola no chão.
fn fita() -> Malha {
    let p = curva(&[vec3(-0.02, 0.018, 0.06), vec3(-0.28, 0.020, 0.16), vec3(-0.54, 0.016, 0.20), vec3(-0.665, -0.02, 0.21), vec3(-0.70, -0.16, 0.21), vec3(-0.71, -0.42, 0.22), vec3(-0.75, -0.585, 0.24), vec3(-0.85, -0.60, 0.29), vec3(-0.92, -0.52, 0.32), vec3(-0.86, -0.46, 0.30), vec3(-0.80, -0.53, 0.28)], 34);
    let em = |t: f32, w: f32, f: f32| {
        let (c, q) = (no_perfil(&p, t), no_perfil(&p, (t + 0.02).min(1.0)) - no_perfil(&p, (t - 0.02).max(0.0)));
        let atravessa = vec3(0.24, 0.0, 0.97);
        c + atravessa * w + q.cross(atravessa).normalize() * f
    };
    let tira = superficie(1, 33, |u, v| em(v, (0.5 - u) * 0.13, 0.0)).pintar(Mat::Papel, cor::hex(0xE0B94E)).dois_lados();
    let riscos = juntar((1..24).map(|k| {
        let (t, fim) = (k as f32 / 24.0 * 0.76, if k % 4 == 0 { -0.03 } else { 0.022 });
        superficie(1, 1, |u, v| em(t + 0.0085 * (v - 0.5), mistura(0.062, fim, u), 0.005))
    }))
    .pintar(Mat::Papel, cor::hex(0x3A2A20));
    tira.com(riscos)
}

// ---------- em volta ----------

/// Alfinete de segurança aberto, fincado no plano XY entre duas pedras, com a flâmula da oficina na ponta.
fn mastro() -> Malha {
    const FIO: f32 = 0.034;
    /// A haste presa cai para o lado da mesa, e o V abre para os dois lados.
    const TOMBO: f32 = 16.0;
    let (c, r, abre) = (vec2(0.115, 0.14), 0.115, 28.0f32.to_radians());
    let mut arame = vec![vec3(0.0, 1.36, 0.0), vec3(0.0, 0.95, 0.0), vec3(0.0, 0.50, 0.0)];
    // Uma volta e meia de mola embaixo, de lado para não se cruzar.
    arame.extend((0..=16).map(|k| k as f32 / 16.0).map(|t| (PI + t * (TAU + PI - abre), t)).map(|(a, t)| (c + Vec2::from_angle(a) * r).extend(0.09 * t)));
    let sobe = vec3(abre.sin(), abre.cos(), 0.0);
    let solta = *arame.last().unwrap();
    let braco = tubo(&[solta, solta + sobe * 0.6, solta + sobe * 1.02, solta + sobe * 1.20], |t| if t > 0.99 { 0.004 } else { FIO }, 7, Ponta::Aberta);
    let arame = tubo(&arame, |_| FIO, 7, Ponta::Redonda);
    // Capa com o bico que devia prender a ponta.
    let capa = [(-0.065, 1.22), (0.065, 1.22), (0.085, 1.33), (0.185, 1.36), (0.215, 1.27), (0.285, 1.26), (0.320, 1.37), (0.260, 1.50), (0.120, 1.57), (-0.030, 1.55), (-0.085, 1.44)].map(|(x, y)| vec2(x, y));
    let latao = juntar([arame, braco, chapa(&arredondar(&capa, 0.035, 2, true), &[], 0.11, 0.030)]).pintar(Mat::Metal, cor::hex(0xFFDB94));
    // Flâmula espetada pela ponta, com um gorro recortado.
    let pano = arredondar(&[vec2(-0.17, 0.0), vec2(-0.16, -0.46), vec2(0.0, -0.36), vec2(0.17, -0.47), vec2(0.17, 0.02)], 0.02, 2, true);
    let pano = chapa(&pano, &[], 0.020, 0.006).refinar(0.16).pintar(Mat::Feltro, cor::FELTRO_MOSTARDA);
    let gorro = pintura(&arredondar(&[vec2(-0.09, -0.27), vec2(0.09, -0.28), vec2(0.045, -0.16), vec2(-0.05, -0.05)], 0.02, 2, true), Mat::Feltro, LINHA_VERMELHA).mover(0.0, 0.0, 0.014);
    let barra = pintura(&arredondar(&[vec2(-0.105, -0.315), vec2(0.105, -0.325), vec2(0.105, -0.27), vec2(-0.105, -0.26)], 0.02, 2, true), Mat::Feltro, cor::LINHA).mover(0.0, 0.0, 0.018);
    let flamula = juntar([pano, gorro, barra])
        .deformar(|p| p + Vec3::Z * 0.045 * (p.x * 13.0 + p.y * 3.0).sin() * degrau(0.0, -0.3, p.y))
        .mover(0.09, 0.0, 0.0)
        .girar_z(-TOMBO - 5.0)
        .mover_v(solta + sobe * 1.04 + Vec3::Z * 0.01);
    let calcos = seixo(0.085, cor::PEDRA, 21).mover(0.02, 0.0, 0.17).com(seixo(0.070, cor::PEDRA, 22).mover(0.17, 0.0, -0.09));
    latao.com(flamula).girar_z(TOMBO).girar_x(-8.0).mover(0.0, -0.07, 0.0).com(calcos)
}

/// Banquinho: dedal emborcado com uma almofada de botão.
fn banquinho() -> Malha {
    let almofada = |p: Vec3| {
        let r = vec2(p.x, p.z).length();
        vec3(p.x * 0.215, p.y * 0.062 * (1.0 - 0.75 * degrau(0.30, 0.0, r)) + 0.45, p.z * 0.215)
    };
    let pano = esfera(1.0, 6).deformar(almofada).pintar(Mat::Feltro, cor::FELTRO_MOSTARDA).triplanar();
    let volta: Vec<Vec3> = (0..=20).map(|k| TAU * k as f32 / 20.0).map(|a| almofada(vec3(a.cos(), 0.0, a.sin()))).collect();
    let botao = torno(&[vec2(0.050, 0.0), vec2(0.054, 0.016), vec2(0.0, 0.026)], 10, 40.0).mover(0.0, 0.468, 0.0).pintar(Mat::Louca, cor::hex(0xE0C58E));
    juntar([dedal().girar_x(180.0).mover(0.0, 0.425, 0.0), pano, barbante(&volta, 0.014, cor::LINHA), botao])
}

/// Sobras no chão: aparas de feltro, fiapos e o mato da beirada.
fn aparas() -> Malha {
    // Canto, tira e meia-lua: o que a tesoura deixa.
    let canto = vec![vec2(-0.075, -0.05), vec2(0.07, -0.035), vec2(0.01, 0.07)];
    let tira = vec![vec2(-0.13, -0.025), vec2(0.0, -0.045), vec2(0.13, -0.01), vec2(0.12, 0.03), vec2(0.0, -0.002), vec2(-0.12, 0.02)];
    let lua: Vec<Vec2> = (0..=5).map(|k| Vec2::from_angle(PI * k as f32 / 5.0) * 0.085).collect();
    let mut m = Malha::nova();
    for (forma, c, x, y, z, giro) in [
        (&canto, cor::FELTRO_AZUL, 0.36, 0.012, 0.30, 20.0),
        (&tira, cor::FELTRO_MOSTARDA, 0.42, 0.030, 0.35, 70.0),
        (&lua, LINHA_VERMELHA, 0.10, 0.012, 0.62, 200.0),
        (&canto, cor::FELTRO_VERDE, 0.24, 0.012, 0.50, 130.0),
        (&tira, cor::FELTRO_AZUL, -0.66, 0.012, 0.66, -25.0),
    ] {
        m.somar(chapa(forma, &[], 0.018, 0.005).pintar(Mat::Feltro, c).girar_x(-90.0).girar_y(giro).mover(x, y, z));
    }
    m.somar(barbante(&curva(&[vec3(0.30, 0.012, 0.66), vec3(0.38, 0.012, 0.76), vec3(0.50, 0.012, 0.70), vec3(0.46, 0.012, 0.60), vec3(0.60, 0.012, 0.72)], 14), 0.012, LINHA_VERMELHA));
    for (k, (x, z, r)) in [(-0.86, -0.46, 0.14), (0.20, -0.74, 0.12), (0.92, 0.10, 0.10)].into_iter().enumerate() {
        m.somar(musgo(vec3(x, 0.0, z), Vec3::Y, r, 90 + k as u64));
    }
    m.com(seixo(0.10, cor::PEDRA, 5).mover(-0.72, -0.02, -0.66))
}
