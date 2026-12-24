//! Lenha, tralha e fé contadas com o que gente grande perde: fósforo, dedal e fita de pedido. Cada ícone tem
//! 1 u, o meio na origem e a frente para +Z, e se lê a 30 pontos: volume gordo e poucas cores.
use forja::prelude::*;

/// Nome e receita, como o catálogo das crates de modelos. Entram no lugar dos de `engenhocas`.
pub const ICONES: &[(&str, fn() -> Modelo)] = &[("ico_lenha", lenha), ("ico_tralha", tralha), ("ico_fe", fe)];

const VERMELHO: Vec3 = cor::hex(0xD63A26);
const ACO: Vec3 = cor::hex(0xDCE0E0);

/// Tomba a peça (graus em x, y e z), centra na origem e ajusta ao quadro de 0,95 × 0,78 u.
fn icone(nome: &'static str, m: Malha, [x, y, z]: [f32; 3]) -> Modelo {
    let m = m.girar_z(z).girar_y(y).girar_x(x);
    let (a, b) = m.limites();
    let k = (0.95 / (b.x - a.x)).min(0.78 / (b.y - a.y));
    Modelo::novo(nome, m.mover_v((a + b) * -0.5).escalar_t(k).refinar(0.3).assar_ao(0.3, 0.85, false))
}

/// Cinco palitos de fósforo amarrados com barbante, um deles já usado.
fn lenha() -> Modelo {
    const MEIA: f32 = 0.088;
    let mut d = Dado::novo(4);
    let paus = [(-0.19, 0.08), (0.0, 0.11), (0.19, 0.07), (-0.10, -0.10), (0.10, -0.11)];
    let feixe = juntar(paus.into_iter().enumerate().map(|(k, (x, z))| {
        let usado = k == 2;
        let meio = 0.5 + d.mm(0.04);
        let pau = tubo(&reamostrar(&[Vec3::Y * -meio, Vec3::Y * meio], 6), |_| MEIA * 1.41, 4, Ponta::Plana).normais(40.0).girar_y(45.0).pintar(Mat::Madeira, cor::variar(cor::hex(0xEBCB95), &mut d, 0.10));
        let pau = pau.tingir(|v| Vec3::splat(if usado { mistura(1.0, 0.16, degrau(0.05, 0.36, v.p.y)) } else { 1.0 }));
        let cabeca = elipsoide(MEIA * 1.5, MEIA * 2.0, MEIA * 1.5, 4).mover(0.0, meio, 0.0).pintar(Mat::Barro, if usado { cor::hex(0x2C2725) } else { VERMELHO });
        pau.com(cabeca).girar_y(d.mm(14.0)).apontar_y(vec3(x, 1.0, z)).mover(x, 0.0, z)
    }));
    let volta = |y: f32| tubo(&circulo(1.0, 18).iter().map(|p| vec3(p.x * 0.325, y + p.x * 0.03, p.z * 0.24)).collect::<Vec<_>>(), |_| 0.036, 5, Ponta::Aberta).pintar(Mat::Corda, cor::LINHA);
    let laco = laco(0.62, cor::LINHA, Mat::Corda).mover(0.0, 0.0, 0.27);
    icone("ico_lenha", juntar([feixe, volta(-0.035), volta(0.035), laco]), [8.0, -14.0, -32.0])
}

/// Dedal, alfinete e tampinha: o que cai do bolso de gente grande.
fn tralha() -> Modelo {
    let perfil = [(0.0, 0.0), (0.31, 0.0), (0.35, 0.03), (0.35, 0.10), (0.305, 0.13), (0.30, 0.16), (0.245, 0.56), (0.20, 0.66), (0.10, 0.71), (0.0, 0.72)].map(|(x, y)| vec2(x, y));
    let dedal = torno(&perfil, 28, 45.0).pintar(Mat::Metal, ACO);
    // Os furinhos onde a agulha encosta, em fileiras desencontradas.
    let furos = juntar((0..52).map(|k| {
        let (fila, coluna) = ((k / 13) as f32, (k % 13) as f32 + 0.5 * (k / 13 % 2) as f32);
        let y = 0.23 + 0.098 * fila;
        torno(&[vec2(0.036, 0.0), vec2(0.0, 0.0)], 7, 50.0).apontar_y(Vec3::X).mover(0.302 - (y - 0.16) * 0.137, y, 0.0).girar_y(coluna * 360.0 / 13.0)
    }));
    let alfinete = capsula(vec3(0.0, -0.35, 0.0), vec3(0.0, 0.48, 0.0), 0.034, 6).pintar(Mat::Metal, ACO).com(esfera(0.12, 5).mover(0.0, 0.52, 0.0).pintar(Mat::Cera, VERMELHO));
    // Tampinha de verdade tem 21 pregas; 17 é o que dá para ver neste tamanho.
    let saia = [(0.92, 0.0), (1.0, 0.03), (0.95, 0.16), (0.87, 0.30), (0.74, 0.38), (0.0, 0.40)].map(|(x, y)| vec2(x, y) * 0.27);
    let tampinha = torno(&saia, 68, 40.0).deformar(|p| p * (Vec3::ONE + vec3(1.0, 0.0, 1.0) * 0.045 * (p.z.atan2(p.x) * 17.0).cos() * degrau(0.095, 0.02, p.y))).pintar(Mat::Louca, cor::hex(0x2F8C86));
    let disco = |r: f32, y: f32, c: Vec3| torno(&[vec2(r, 0.0), vec2(0.0, 0.0)], 20, 50.0).mover(0.0, y, 0.0).pintar(Mat::Louca, c);
    let tampinha = tampinha.com(disco(0.15, 0.111, cor::LINHA)).com(disco(0.085, 0.115, VERMELHO)).apontar_y(vec3(0.20, 0.42, 0.88)).mover(0.27, 0.13, 0.32);
    icone("ico_tralha", juntar([dedal, furos.pintar(Mat::Barro, cor::hex(0x3F484E)), alfinete.girar_z(-48.0).mover(-0.01, 0.36, -0.36), tampinha]), [10.0, -10.0, 5.0])
}

/// Fita de pedido, daquelas de amarrar no pulso: três nós, três desejos.
fn fe() -> Modelo {
    const NOS: [f32; 3] = [-0.62, 0.0, 0.62];
    let rosa = cor::hex(0xD8437E);
    // `f` recebe quanto andou (0 a 1) e a beirada (-0,5 a 0,5). A ourela clara é o que diz fita, e não tira de papel.
    let tira = |nu: usize, f: &dyn Fn(f32, f32) -> Vec3| {
        let mut k = 0;
        let fileiras = [-0.5, -0.36, -0.33, 0.0, 0.33, 0.36, 0.5];
        superficie(nu, 6, |u, v| f(u, fileiras[(v * 6.0).round() as usize]))
            .cada(|v| {
                v.cor = if (2..5).contains(&(k / (nu + 1))) { rosa } else { cor::LINHA };
                k += 1;
            })
            .normais(60.0)
            .mat(Mat::Linho)
            .dois_lados()
    };
    let volta = tira(48, &|u, v| {
        let a = (u - 0.5) * TAU;
        // O pano franze ao entrar em cada nó.
        let aperto = NOS.map(|n| (-((a - n) / 0.17).powi(2)).exp()).into_iter().fold(0.0, f32::max);
        vec3(0.46 * a.sin(), v * 0.25 * (1.0 - 0.5 * aperto), 0.40 * a.cos())
    });
    // As duas pontas caem do nó do meio, cortadas em bico.
    let ponta = |x: f32, y: f32| {
        tira(6, &|u, v| {
            let (eixo, u) = (vec2(x, y), u * (0.74 + 0.52 * v.abs()));
            let larg = 0.08 + 0.15 * degrau(0.0, 0.5, u);
            (eixo * u + eixo.perp().normalize() * v * larg).extend(0.42 + 0.04 * (u * 5.0).sin())
        })
    };
    let nos = juntar(NOS.map(|a| {
        let dobra = rosca(0.105, 0.045, 14, 5).escalar(1.0, 1.5, 1.0).girar_z(38.0);
        elipsoide(0.115, 0.135, 0.10, 4).com(dobra).girar_y(a.to_degrees()).mover(0.47 * a.sin(), 0.0, 0.42 * a.cos())
    }));
    icone("ico_fe", juntar([volta, ponta(-0.26, -0.44), ponta(0.22, -0.50), nos.pintar(Mat::Linho, rosa * 1.12)]), [27.0, -8.0, -4.0])
}

#[cfg(test)]
mod testes {
    use super::*;

    /// O contrato dos ícones de `engenhocas`: inteiro, centrado e até 3.000 triângulos.
    #[test]
    fn icones_inteiros_e_no_orcamento() {
        for (nome, faz) in ICONES {
            let m = faz();
            let problemas = m.malha.inspecionar(0.4).problemas();
            assert!(problemas.is_empty(), "{nome}: {problemas:?}");
            let (a, b) = m.malha.limites();
            assert!((a + b).length() < 1e-3 && b.x <= 0.476 && b.y <= 0.391, "{nome}: {a} {b}");
            assert!(m.nome == *nome && m.triangulos() <= 3000, "{nome}: {} triângulos", m.triangulos());
        }
    }
}
