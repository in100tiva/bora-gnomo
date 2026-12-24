//! Moitas de folhas de verdade, uma por cima da outra, e a samambaia grande.
use crate::achados::chapeu_de_bolota;
use crate::folhas::*;
use forja::prelude::*;
use glam::Mat3;

/// Miolo escuro: só para a moita não ficar transparente.
const SOMBRA: Vec3 = cor::hex(0x161D0E);

/// Assenta a folha `f` (deitada, ponta em +X) na copa: o verso olha para dentro, a ponta sai para o lado
/// `para` e levanta `sobe` graus. As normais puxam para fora, para a copa ler como um volume só.
fn assentar(f: Malha, p: Vec3, fora: Vec3, para: Vec3, sobe: f32) -> Malha {
    let t = (para - fora * para.dot(fora)).normalize_or(fora.any_orthonormal_vector());
    let q = Quat::from_mat3(&Mat3::from_cols(t, fora, t.cross(fora)));
    f.girar_z(sobe).girar(q).mover_v(p).cada(|v| {
        let n = (v.n * 0.6 + fora * 0.6).normalize_or(v.n);
        v.n = if n.dot(v.n) > 0.2 { n } else { v.n };
    })
}

/// Sol no alto, sombra embaixo.
fn claro(p: Vec3) -> f32 {
    mistura(0.50, 1.12, degrau(0.1, 1.5, p.y))
}

/// Cobre a copa com `n` folhas de `comp` u (de, até) em três camadas: as de dentro são escuras, simples e
/// de um lado só; as de fora têm contorno redondo.
fn folhagem(copa: &Malha, n: usize, semente: u64, aceita: impl Fn(Vec3, Vec3) -> bool, (de, ate): (f32, f32), tons: &[Vec3]) -> Malha {
    juntar([(0.22, 0.14, 0.42), (0.33, 0.06, 0.72), (0.45, -0.01, 1.0)].into_iter().enumerate().map(|(k, (parte, fundo, luz))| {
        espalhar(copa, (n as f32 * parte) as usize, semente + k as u64, &aceita, |p, nn, d| {
            let fora = (nn + Vec3::Y * 0.30 + d.vec3(0.35)).normalize();
            let para = vec3(p.x, 0.0, p.z).normalize_or_zero() * 0.6 - Vec3::Y * 0.4 + d.vec3(1.0);
            let (l, c) = (d.entre(de, ate), cor::variar(*d.escolhe(tons), d, 0.14) * luz * claro(p));
            let f = if k == 2 { folha6(l, l * 0.60, 0.35, 0.18, c) } else { folha4(l, l * 0.62, 0.35, 0.18, c) };
            let f = assentar(f, p - nn * fundo, fora, para, d.entre(4.0, 34.0));
            if k == 0 { f } else { f.dois_lados() }
        })
    }))
}

/// Cachinhos de frutas redondas, meio escondidos na copa.
fn frutas(copa: &Malha, cachos: usize, r: f32, c: Vec3, semente: u64, aceita: impl Fn(Vec3, Vec3) -> bool) -> Malha {
    espalhar(copa, cachos, semente, aceita, |p, nn, d| {
        juntar((0..3).map(|_| {
            let o = p + nn * d.entre(0.02, 0.07) + d.vec3(0.075);
            esfera(r * d.entre(0.8, 1.15), 2).mover_v(o).pintar(Mat::Cera, cor::variar(c, d, 0.25))
        }))
    })
}

/// Hastes que saem do chão e somem dentro da copa.
fn hastes(n: usize, abre: f32, alto: f32, r: f32, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    juntar((0..n).map(|k| {
        let a = TAU * (k as f32 + d.mm(0.3)) / n as f32;
        let (x, z) = (a.cos(), a.sin());
        let p = curva(&[vec3(x * abre * 0.25, -0.12, z * abre * 0.25), vec3(x * abre * 0.45, alto * 0.45, z * abre * 0.45), vec3(x * abre + d.mm(0.1), alto, z * abre + d.mm(0.1))], 5);
        tubo(&p, |t| r * (1.0 - 0.6 * t), 5, Ponta::Aberta).pintar(Mat::Casca, cor::variar(cor::CASCA, &mut d, 0.15) * 0.8)
    }))
}

/// Copa feita de bolas (x, y, z, raio) fundidas.
fn copa(bolas: &[(f32, f32, f32, f32)], encolhe: f32) -> Barro {
    let mut b = Barro::novo();
    for &(x, y, z, r) in bolas {
        b.esfera(vec3(x, y, z), r - encolhe).fundir(0.10);
    }
    b
}

/// Moita redonda de folha miúda, com frutinhas vermelhas.
pub fn moita_a() -> Modelo {
    let bolas = [(0.0, 0.62, 0.0, 0.60), (0.40, 0.46, 0.20, 0.40), (-0.38, 0.52, 0.22, 0.40), (-0.12, 0.44, -0.42, 0.42), (0.28, 0.86, -0.16, 0.36), (-0.24, 0.94, 0.08, 0.34)];
    let pele = copa(&bolas, 0.0).esculpir(0.10);
    let miolo = copa(&bolas, 0.17).esculpir(0.12).simplificar(260, 0.1).manter(|p| p.y > 0.05).pintar(Mat::Musgo, SOMBRA);
    let folhas = folhagem(&pele, 760, 101, |p, _| p.y > 0.14, (0.20, 0.31), &[cor::hex(0x3F5529), cor::hex(0x354A25), cor::hex(0x4C5E2A)]);
    let frutas = frutas(&pele, 8, 0.044, cor::hex(0x7A211A), 102, |p, n| p.y > 0.35 && n.y > 0.0);
    Modelo::novo("moita_a", juntar([miolo, folhas, frutas, hastes(6, 0.42, 0.50, 0.05, 103)])).ocupa(0.0, 0.0, 0.70).acabar(0.8, 0.45)
}

/// Moita de folha comprida, em rosetas na ponta dos ramos, com bagas azuis.
pub fn moita_b() -> Modelo {
    let bolas = [(0.0, 0.70, 0.0, 0.62), (0.36, 0.54, 0.18, 0.44), (-0.38, 0.58, 0.10, 0.44), (0.04, 0.46, -0.38, 0.44), (-0.10, 0.50, 0.37, 0.40), (0.22, 1.02, -0.05, 0.36), (-0.27, 0.98, -0.14, 0.33)];
    let pele = copa(&bolas, 0.0).esculpir(0.12);
    let miolo = copa(&bolas, 0.22).esculpir(0.12).simplificar(260, 0.1).manter(|p| p.y > 0.05).pintar(Mat::Musgo, SOMBRA);
    let tons = [cor::hex(0x364E31), cor::hex(0x405834), cor::hex(0x2E442B)];
    let roseta = |p: Vec3, nn: Vec3, d: &mut Dado, luz: f32, n: usize| {
        let fora = (nn + Vec3::Y * 0.45 + d.vec3(0.20)).normalize();
        let (x, y) = fora.any_orthonormal_pair();
        let (giro, c) = (d.f() * TAU, cor::variar(*d.escolhe(&tons), d, 0.14) * luz * claro(p));
        juntar((0..n).map(|k| {
            let a = giro + TAU * (k as f32 + d.mm(0.18)) / n as f32;
            assentar(folha6(d.entre(0.36, 0.48), d.entre(0.14, 0.18), 0.45, 0.30, c), p, fora, x * a.cos() + y * a.sin(), d.entre(18.0, 40.0))
        }))
    };
    let dentro = espalhar(&pele, 40, 111, |p, _| p.y > 0.16, |p, nn, d| roseta(p - nn * 0.13, nn, d, 0.45, 5));
    let fora = espalhar(&pele, 84, 112, |p, _| p.y > 0.18, |p, nn, d| {
        // O broto novo no meio da roseta é mais claro.
        let broto = juntar((0..3).map(|k| folha4(0.19, 0.08, 0.6, 0.0, cor::hex(0x5E7038) * claro(p)).girar_z(58.0).girar_y(120.0 * k as f32 + 40.0))).apontar_y(nn).mover_v(p);
        roseta(p, nn, d, 1.0, 6).com(broto).dois_lados()
    });
    let frutas = frutas(&pele, 11, 0.056, cor::hex(0x4A5384), 113, |p, n| p.y > 0.45 && n.y > 0.0);
    Modelo::novo("moita_b", juntar([miolo, dentro, fora, frutas, hastes(7, 0.55, 0.60, 0.06, 114)])).ocupa(0.0, 0.0, 0.85).acabar(0.8, 0.5)
}

/// Moita com um túnel de varas vergadas: o esconderijo preferido na hora do serviço.
pub fn moita_tunel() -> Modelo {
    // Vão da boca, visto de frente: menor que 1 = dentro.
    let vao = |p: Vec3| vec2(p.x / 0.50, (p.y - 0.28) / 0.74).length();
    // As bolas baixas (y perto de 0,3), atrás e dos lados, descem até o chão: sem elas entra luz no túnel.
    let bolas = [(0.0, 0.74, -0.08, 0.74), (0.52, 0.60, 0.10, 0.50), (-0.52, 0.62, 0.05, 0.50), (0.31, 0.66, -0.46, 0.52), (-0.28, 0.62, -0.48, 0.50), (0.32, 0.30, -0.54, 0.44), (-0.32, 0.30, -0.54, 0.44), (0.0, 0.34, -0.62, 0.48), (0.60, 0.27, -0.05, 0.43), (-0.60, 0.27, -0.05, 0.43), (0.38, 0.92, 0.32, 0.43), (-0.34, 0.96, 0.34, 0.43), (0.05, 1.13, 0.42, 0.44), (0.0, 1.12, -0.18, 0.47), (0.64, 0.32, 0.52, 0.40), (-0.65, 0.32, 0.50, 0.40)];
    let pele = copa(&bolas, 0.0).esculpir(0.11);
    let mut b = copa(&bolas, 0.16);
    b.elipsoide(vec3(0.0, 0.28, 0.62), vec3(0.52, 0.74, 1.15)).cavar().fundir(0.05);
    let miolo = b.esculpir(0.09).simplificar(900, 0.03).manter(|p| p.y > -0.05).pintar(Mat::Musgo, SOMBRA).cada(|v| {
        // As paredes do túnel são palha pisada, sem luz no fundo.
        if vao(v.p) < 1.12 && v.p.z > -0.55 {
            v.mat = Mat::Palha;
            v.cor = cor::hex(0x4A3A26) * mistura(0.12, 0.70, degrau(0.0, 1.0, v.p.z));
        }
    });
    let aberto = |p: Vec3| p.y > 0.12 && (p.z < 0.2 || vao(p) > 1.10);
    let folhas = folhagem(&pele, 840, 121, |p, _| aberto(p), (0.25, 0.35), &[cor::hex(0x455C2A), cor::hex(0x394F26), cor::hex(0x52662C)]);

    let mut d = Dado::novo(122);
    let vara = |z: f32, abre: f32, r: f32, d: &mut Dado| {
        let p: Vec<Vec3> = [(-0.52, -0.08), (-0.56, 0.36), (-0.40, 0.80), (0.0, 1.03), (0.40, 0.82), (0.55, 0.38), (0.52, -0.08)].iter().map(|&(x, y)| vec3(x * abre + d.mm(0.05), y * abre + d.mm(0.04), z + d.mm(0.08) + (y - 0.4) * 0.10)).collect();
        tubo(&curva(&p, 13), |t| r * (1.0 - 0.35 * t), 5, Ponta::Redonda)
    };
    let mut varas = juntar([(0.90, 1.03, 0.050), (0.82, 0.97, 0.036), (0.64, 1.00, 0.045), (0.42, 0.98, 0.040), (0.18, 0.96, 0.040)].map(|(z, a, r)| vara(z, a, r, &mut d)));
    // Varas compridas trançadas por cima das vergadas, com a ponta sobrando para fora.
    for (x0, y0, x1, y1) in [(-0.50, 0.62, -0.42, 0.75), (-0.20, 0.99, -0.26, 0.92), (0.24, 0.98, 0.14, 0.97), (0.52, 0.58, 0.46, 0.70)] {
        varas.somar(tubo(&curva(&[vec3(x0, y0, 1.12), vec3(x0 * 1.04, y0 + 0.04, 0.7), vec3(x1, y1, 0.1)], 6), |t| 0.026 + 0.014 * t, 6, Ponta::Redonda));
    }
    let varas = varas.pintar(Mat::Casca, cor::hex(0x6E5A46));

    // Rosas-bravas de um lado só, que é onde bate o sol.
    let rosas = espalhar(&pele, 13, 123, |p, n| p.x > 0.15 && p.y > 0.55 && n.y > 0.1 && aberto(p), |p, nn, d| flor(d.entre(0.10, 0.14), 5, cor::variar(cor::hex(0xCDB3A6), d, 0.08), cor::hex(0xA87A2A)).apontar_y((nn + d.vec3(0.3)).normalize()).mover_v(p + nn * 0.11));
    // Folhas secas na soleira e o copinho de quem anda se escondendo ali.
    let chao = juntar((0..9).map(|_| {
        let c = *d.escolhe(&[cor::hex(0x7A4A2C), cor::hex(0x76592F), cor::hex(0x5C3C27)]);
        folha6(d.entre(0.24, 0.34), d.entre(0.14, 0.20), d.entre(0.1, 0.5), d.entre(-0.1, 0.1), c).dois_lados().girar_y(d.f() * 360.0).mover(d.mm(0.38), 0.03 + d.entre(0.0, 0.03), d.entre(0.45, 1.25))
    }));
    let copo = chapeu_de_bolota(0.13, 124).girar_x(180.0).mover(0.62, 0.11, 1.28);
    Modelo::novo("moita_tunel", juntar([miolo, folhas, varas, rosas, chao, copo]))
        .ponto("esconde", vec3(0.0, 0.02, 0.30), 0.0)
        .ocupa(0.0, -0.22, 0.85)
        .ocupa(-0.68, 0.45, 0.38)
        .ocupa(0.68, 0.45, 0.38)
        .acabar(0.8, 0.5)
}

/// Samambaia grande: frondes em arco, das velhas deitadas às novas ainda enroladas.
pub fn samambaia_grande() -> Modelo {
    let mut d = Dado::novo(131);
    let mut m = Malha::nova();
    for k in 0..14 {
        // As de fora, mais velhas, deitam; as de dentro sobem.
        let velha = k % 2 == 0;
        let (comp, sobe, cai) = if velha { (d.entre(1.44, 1.61), d.entre(56.0, 66.0), d.entre(88.0, 104.0)) } else { (d.entre(1.40, 1.57), d.entre(76.0, 84.0), d.entre(104.0, 124.0)) };
        let c = if velha { cor::hex(0x3E5829) } else { cor::hex(0x4F6A2E) };
        let f = fronde(comp, comp * 0.36, sobe, cai, 20, cor::variar(c, &mut d, 0.10), &mut d);
        m.somar(f.girar_x(d.mm(9.0)).mover(0.05, 0.0, 0.0).girar_y(360.0 * k as f32 / 14.0 + d.mm(10.0)));
    }
    // Brotos enrolados como cabo de violino.
    let brotos = juntar([(25.0, 0.62), (150.0, 0.50), (265.0, 0.40)].map(|(g, h): (f32, f32)| {
        let mut p = vec![Vec3::ZERO, vec3(0.02, h * 0.5, 0.0), vec3(0.05, h * 0.85, 0.0)];
        p.extend((0..=9).map(|k| k as f32 / 9.0).map(|t| {
            let (a, r) = (PI - t * 7.5, 0.10 * (1.0 - t * 0.78));
            vec3(0.15 + a.cos() * r, h + a.sin() * r, 0.0)
        }));
        tubo(&p, |t| 0.028 * (1.0 - t * 0.40), 5, Ponta::Redonda).pintar(Mat::Folha, cor::hex(0x5E6E30)).cada(|v| v.uv = vec2(0.5, 0.40)).mover(0.10, 0.0, 0.0).girar_y(g)
    }));
    let pe = juntar((0..7).map(|k| elipsoide(0.13, 0.10, 0.09, 2).mover(0.12, 0.05, 0.0).girar_y(51.0 * k as f32 + d.mm(12.0)))).pintar(Mat::Casca, cor::hex(0x4A3826));
    Modelo::novo("samambaia_grande", juntar([m, brotos, pe])).ocupa(0.0, 0.0, 0.35).acabar(0.8, 0.5)
}
