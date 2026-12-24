//! Árvores gigantes vistas por um gnomo: só os 26 u de baixo, o resto some na neblina.
use crate::adorno::*;
use crate::lenho::*;
use forja::prelude::*;
use std::sync::Arc;

const FUNDO: f32 = -0.6;
const ALTO: f32 = 26.0;
const CELULA: f32 = 0.11;

/// Raiz no rumo `g`: pontos (distância do centro, altura, desvio para o lado, raio).
fn raiz(g: f32, emenda: f32, pts: &[(f32, f32, f32, f32)]) -> Membro {
    let (fora, lado) = (rumo(g), rumo(g + 90.0));
    Membro::novo(&pts.iter().map(|&(d, y, l, r)| (fora * d + lado * l + Vec3::Y * y).extend(r)).collect::<Vec<_>>(), emenda)
}

/// Contraforte: desce colado no tronco, corre no chão aos solavancos e mergulha. `finas` = raízes que
/// brotam dele.
fn contraforte(l: &mut Vec<Membro>, g: f32, sai: f32, alcance: f32, grosso: f32, finas: usize, d: &mut Dado) {
    const DIST: [f32; 8] = [1.4, 2.2, 3.0, 3.8, 4.6, 5.4, 6.1, 6.8];
    const RAIO: [f32; 8] = [0.55, 0.82, 0.78, 0.62, 0.50, 0.42, 0.32, 0.15];
    let k = alcance / 6.8;
    let mut lado = 0.0;
    let pts: Vec<(f32, f32, f32, f32)> = (0..8)
        .map(|i| {
            if i > 2 {
                lado += d.mm(0.55);
            }
            let r = RAIO[i] * grosso * d.entre(0.93, 1.07);
            let y = match i {
                0 => sai,
                1 => sai * 0.60,
                2 => sai * 0.26 + 0.45,
                3 => 0.62,
                // No chão: ora meio enterrada, ora um lombo; a ponta entra na terra bem deitada.
                4 | 5 => r * d.entre(-0.2, 0.7),
                6 => -0.12,
                _ => -0.42,
            };
            (DIST[i] * k, y, lado, r)
        })
        .collect();
    let m = raiz(g, 0.7, &pts);
    for f in 0..finas {
        // Uma sai cedo e a outra tarde, para o fim da raiz não virar pata.
        let (p, r) = m.em([0.42, 0.66][f % 2] + d.mm(0.05));
        let para = rumo(g + if f % 2 == 0 { 1.0 } else { -1.0 } * d.entre(28.0, 55.0));
        l.push(rasteira(p, para, r, d.entre(2.0, 3.2), d));
    }
    l.push(m);
}

/// Raiz fina que sai de outra e some no chão.
fn rasteira(p: Vec3, para: Vec3, r: f32, comp: f32, d: &mut Dado) -> Membro {
    let lado = para.cross(Vec3::Y) * d.mm(0.35);
    let q = |t: f32, y: f32, k: f32| (vec3(p.x, y, p.z) + para * comp * t + lado * (t * PI).sin()).extend(r * k);
    Membro::novo(&[p.extend(r * 0.62), q(0.38, 0.20, 0.52), q(0.72, 0.04, 0.38), q(1.0, -0.22, 0.20)], 0.35)
}

/// Raiz que salta: sai alta do tronco, faz um arco por onde passa um gnomo e se abre em dedos no chão.
fn arco(l: &mut Vec<Membro>, g: f32, crista: f32, alcance: f32, grosso: f32, torto: f32, d: &mut Dado) {
    l.push(raiz(
        g,
        0.7,
        &[
            (1.3, crista + 2.0, 0.0, 0.66 * grosso),
            (2.6, crista + 0.95, 0.0, 0.84 * grosso),
            (alcance * 0.64, crista + 0.05, torto * 0.4, 0.66 * grosso),
            (alcance * 0.83, crista * 0.66, torto * 0.8, 0.52 * grosso),
            (alcance * 0.93, 0.45, torto, 0.55 * grosso),
            (alcance, -0.8, torto, 0.62 * grosso),
        ],
    ));
    let pe = rumo(g) * alcance * 0.94 + rumo(g + 90.0) * torto + Vec3::Y * 0.4;
    for (desvio, comp) in [(-58.0, 1.5), (4.0, 1.9), (66.0, 1.3)] {
        l.push(rasteira(pe, rumo(g + desvio + d.mm(12.0)), 0.62 * grosso, comp, d));
    }
}

/// Cicatriz de raio: a casca se foi numa tira comprida e a madeira por baixo ficou lisa e prateada.
struct Cicatriz(Vec<(Vec3, f32)>);

impl Cicatriz {
    /// No tronco `m`, entre as alturas `y0` e `y1`, no rumo `g`; `larg` é a meia largura no meio.
    fn nova(l: &Lenho, m: usize, (y0, y1): (f32, f32), g: f32, larg: f32) -> Self {
        Cicatriz(
            (0..=8)
                .map(|k| {
                    let t = k as f32 / 8.0;
                    let (p, n) = l.pele(m, mistura(y0, y1, t), g + 9.0 * (t * 5.0).sin());
                    (p + n * larg * 0.45, larg * (0.25 + 0.9 * (t * PI).sin().powf(0.6)))
                })
                .collect(),
        )
    }
    fn cavar(&self, b: &mut Barro) {
        linha(b, self.0.clone()).cavar().fundir(0.05);
    }
    fn dentro(&self, p: Vec3) -> bool {
        ate_linha(p, &self.0) < 0.05
    }
}

/// Musgo nas costas das raízes e subindo a parede do tronco virada para `lado` (graus) até `sobe` u.
/// `falta` regula as falhas: 0,6 = quase tudo coberto, 0,9 = só manchas. Devolve o corpo já com o musgo.
fn musgo(corpo: Malha, semente: u32, lado: f32, sobe: f32, falta: f32, pode: impl Fn(Vec3) -> bool) -> Malha {
    let norte = rumo(lado);
    let esp = move |p: Vec3, n: Vec3| {
        if !pode(p) {
            return -0.12;
        }
        let mancha = fbm3(p * vec3(0.75, 0.50, 0.75), 3, semente) * 1.25 + ruido3(p * 2.6, semente + 4) * 0.22;
        let cima = degrau(0.25, 0.85, n.y) * degrau(7.5, 2.0, p.y) * degrau(0.30, 1.0, p.y);
        let parede = degrau(0.0, 0.9, vec3(n.x, 0.0, n.z).dot(norte)) * degrau(sobe, sobe * 0.2, p.y);
        ((cima * 0.85 + parede * 0.70 + mancha - falta) * 0.30).min(0.16)
    };
    cobrir(corpo, 0.40, 0.55, semente, esp)
}

/// Escadinha de orelhas-de-pau no tronco `m`: (altura, rumo, tamanho) de cada uma.
fn orelhas(l: &Lenho, m: usize, lista: &[(f32, f32, f32)], semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    juntar(lista.iter().enumerate().map(|(k, &(y, g, r))| {
        let (p, n) = l.pele(m, y, g);
        encaixar(orelha_de_pau(r, semente + k as u64), p, n, d.mm(8.0))
    }))
}

/// A avó: gorda, de muitas raízes que saltam.
pub fn arvore_a() -> Modelo {
    let mut d = Dado::novo(11);
    let mut membros = vec![Membro::de(&[(0.0, -0.9, 0.0, 3.1), (0.0, 1.0, 0.0, 2.8), (0.05, 2.5, 0.0, 2.55), (0.2, 5.5, -0.1, 2.35), (0.55, 9.0, -0.3, 2.3), (0.45, 13.0, -0.35, 2.15), (0.05, 19.0, 0.0, 2.05), (-0.35, 27.0, 0.2, 1.9)], 0.8)];
    for (g, sai, alc, gr, f) in [(14.0, 5.0, 6.8, 1.05, 2), (50.0, 3.2, 5.4, 0.75, 1), (128.0, 5.4, 6.9, 1.10, 2), (164.0, 3.2, 5.4, 0.75, 1), (240.0, 4.6, 6.6, 1.0, 2), (274.0, 3.0, 5.6, 0.75, 1), (344.0, 3.4, 5.2, 0.75, 1)] {
        contraforte(&mut membros, g, sai, alc, gr, f, &mut d);
    }
    arco(&mut membros, 88.0, 2.75, 6.0, 1.1, 0.6, &mut d);
    arco(&mut membros, 203.0, 2.55, 5.7, 1.0, -0.5, &mut d);
    arco(&mut membros, 314.0, 2.85, 6.1, 1.15, 0.7, &mut d);
    let mut l = Lenho { membros, sulcos: Sulcos { fundura: 0.20, largura: 0.85, quebra: 0.16, gomos: 0.17, torce: 0.008, semente: 3 } };
    let toco = Quebrado::novo(l.pele(0, 9.2, 62.0), 1.5, 0.62, &mut l.membros);
    let l = Arc::new(l);
    let no = Oco::em(l.pele(0, 6.9, 350.0), 0.52, 0.80);
    let cicatriz = Cicatriz::nova(&l, 0, (3.4, 9.5), 122.0, 0.42);
    let caroco = l.pele(0, 5.4, 268.0);
    let corpo = l.esculpir(
        CELULA,
        FUNDO,
        ALTO,
        11_500,
        |b| {
            b.esfera(caroco.0 - caroco.1 * 0.35, 0.95).fundir(0.6);
            b.esfera(caroco.0 - caroco.1 * 0.2 + vec3(0.0, 1.0, 0.35), 0.62).fundir(0.5);
            no.cavar(b);
            cicatriz.cavar(b);
            toco.cortar(b);
        },
        |p, _| if toco.no_corte(p) { Mat::Madeira } else if no.dentro(p) { Mat::Terra } else if cicatriz.dentro(p) { Mat::MadeiraVelha } else { Mat::Casca },
    );
    let corpo = encardir(&l, corpo, cor::hex(0x6B5440), 71, 1.5);
    let corpo = musgo(corpo, 81, 150.0, 7.5, 0.62, |p| !no.dentro(p) && !cicatriz.dentro(p));
    let cogu = orelhas(&l, 0, &[(3.7, 26.0, 0.66), (4.3, 37.0, 0.52), (4.9, 24.0, 0.76), (5.6, 34.0, 0.48), (6.9, 214.0, 0.62), (7.5, 226.0, 0.50), (6.2, 223.0, 0.74)], 91);
    pronta("arvore_a", 0.9, [corpo, cogu, toco.lascas(5)]).ocupa(0.0, 0.0, 3.1).acabar(0.9, 1.6)
}

/// As irmãs: dois troncos que nascem juntos, se afastam e voltam a se encostar.
pub fn arvore_b() -> Modelo {
    let mut d = Dado::novo(22);
    let mut membros = vec![
        Membro::de(&[(-0.7, -0.9, 0.0, 2.1), (-0.95, 1.0, 0.0, 1.85), (-1.5, 3.0, 0.0, 1.58), (-2.2, 6.0, 0.1, 1.42), (-1.65, 9.5, 0.1, 1.38), (-0.95, 13.0, 0.0, 1.42), (-1.3, 19.0, -0.1, 1.38), (-1.9, 27.0, 0.0, 1.3)], 0.8),
        Membro::de(&[(0.9, -0.9, 0.1, 1.8), (1.15, 1.0, 0.1, 1.5), (1.65, 3.0, 0.2, 1.18), (2.15, 6.0, 0.35, 1.05), (1.45, 9.5, 0.5, 1.02), (1.35, 13.0, 0.45, 1.0), (2.6, 19.0, 0.1, 0.96), (4.1, 27.0, -0.2, 0.9)], 0.6),
    ];
    for (g, sai, alc, gr, f) in [(18.0, 3.2, 5.8, 0.8, 1), (62.0, 3.6, 6.6, 0.85, 2), (140.0, 3.0, 5.8, 0.75, 1), (178.0, 3.0, 5.2, 0.7, 1), (222.0, 3.8, 6.6, 0.9, 2), (300.0, 4.0, 6.4, 0.9, 2), (338.0, 2.6, 5.0, 0.65, 0)] {
        contraforte(&mut membros, g, sai, alc, gr, f, &mut d);
    }
    arco(&mut membros, 100.0, 2.3, 6.0, 0.85, 0.4, &mut d);
    arco(&mut membros, 262.0, 2.6, 5.9, 0.95, -0.5, &mut d);
    let mut l = Lenho { membros, sulcos: Sulcos { fundura: 0.17, largura: 0.75, quebra: 0.18, gomos: 0.16, torce: -0.012, semente: 14 } };
    let toco = Quebrado::novo(l.pele(1, 7.6, 118.0), 1.3, 0.45, &mut l.membros);
    let l = Arc::new(l);
    let no = Oco::em(l.pele(0, 6.4, 318.0), 0.42, 0.62);
    let corpo = l.esculpir(
        CELULA,
        FUNDO,
        ALTO,
        11_500,
        |b| {
            no.cavar(b);
            toco.cortar(b);
        },
        |p, _| if toco.no_corte(p) { Mat::Madeira } else if no.dentro(p) { Mat::Terra } else { Mat::Casca },
    );
    let corpo = encardir(&l, corpo, cor::hex(0x685848), 72, 1.5);
    let corpo = musgo(corpo, 82, 200.0, 8.0, 0.70, |p| !no.dentro(p));
    let cogu = orelhas(&l, 0, &[(3.4, 330.0, 0.60), (4.1, 342.0, 0.72), (4.8, 328.0, 0.48), (7.6, 248.0, 0.55), (8.2, 236.0, 0.66)], 92).com(orelhas(&l, 1, &[(4.6, 60.0, 0.42), (5.1, 74.0, 0.52)], 192));
    pronta("arvore_b", 0.9, [corpo, cogu, toco.lascas(6)]).ocupa(0.0, 0.0, 2.9).acabar(0.9, 1.6)
}

/// A bailarina: fina, inclinada, com um oco no pé onde cabe um gnomo.
pub fn arvore_c() -> Modelo {
    let mut d = Dado::novo(33);
    let mut membros = vec![Membro::de(&[(0.4, -0.9, 0.0, 2.35), (0.35, 0.8, 0.0, 2.05), (0.2, 2.2, 0.0, 1.75), (-0.35, 5.0, 0.1, 1.48), (-1.5, 10.0, 0.25, 1.34), (-2.6, 15.0, 0.1, 1.28), (-3.3, 20.0, -0.1, 1.22), (-3.7, 27.0, -0.1, 1.2)], 0.8)];
    for (g, sai, alc, gr, f) in [(44.0, 3.0, 5.6, 0.72, 1), (76.0, 4.4, 7.0, 0.95, 2), (108.0, 4.2, 6.8, 0.9, 2), (150.0, 2.8, 5.6, 0.7, 1), (205.0, 2.6, 5.2, 0.68, 1), (250.0, 2.4, 4.8, 0.7, 1), (322.0, 2.4, 5.2, 0.7, 1)] {
        contraforte(&mut membros, g, sai, alc, gr, f, &mut d);
    }
    arco(&mut membros, 284.0, 2.3, 5.5, 0.85, 0.5, &mut d);
    let mut l = Lenho { membros, sulcos: Sulcos { fundura: 0.15, largura: 0.65, quebra: 0.14, gomos: 0.15, torce: 0.03, semente: 25 } };
    let toco = Quebrado::novo(l.pele(0, 8.4, 75.0), 1.2, 0.42, &mut l.membros);
    let l = Arc::new(l);
    // Boca em gota, com o oco mais largo por dentro.
    let boca = |p: Vec3| {
        let y = p.y - 1.05;
        vec2((p.x - 0.12) / if y > 0.0 { 0.80 - y * 0.24 } else { 0.80 }, y / if y > 0.0 { 1.75 } else { 1.7 }).length()
    };
    let no_oco = move |p: Vec3| p.z > -1.2 && p.z < 1.92 && vec2(p.x - 0.2, p.z * 0.8).length() < 1.42 && p.y < 3.0 && (boca(p) < 1.05 || p.z < 1.0);
    let corpo = l.esculpir(
        CELULA,
        FUNDO,
        ALTO,
        11_500,
        |b| {
            b.elipsoide(vec3(0.2, 1.0, 0.25), vec3(1.22, 1.9, 1.35)).cavar().fundir(0.1);
            b.livre(vec3(0.12, 1.05, 1.9), 2.4, move |q| ((boca(q + vec3(0.12, 1.05, 1.9)) - 1.0) * 0.7).max(q.z.abs() - 1.5)).cavar().fundir(0.14);
            toco.cortar(b);
        },
        |p, _| if toco.no_corte(p) { Mat::Madeira } else if no_oco(p) { Mat::MadeiraVelha } else { Mat::Casca },
    );
    let corpo = encardir(&l, corpo, cor::hex(0x6E503A), 73, 1.5).tingir(|v| if v.mat == Mat::MadeiraVelha { Vec3::splat(mistura(0.22, 0.75, degrau(0.6, 1.9, v.p.z))) } else { Vec3::ONE });
    let corpo = musgo(corpo, 83, 100.0, 6.0, 0.78, |p| !no_oco(p));
    let cogu = orelhas(&l, 0, &[(3.5, 8.0, 0.62), (3.9, 340.0, 0.46), (4.5, 356.0, 0.54), (6.6, 200.0, 0.60), (7.1, 212.0, 0.46), (5.9, 210.0, 0.50)], 93);
    pronta("arvore_c", 0.9, [corpo, cogu, toco.lascas(7)]).ocupa(0.3, 0.0, 2.3).acabar(0.9, 1.6)
}

/// A bisavó: plantada num monte de raízes, com a terra lavada por baixo e uma toca na frente.
pub fn arvore_d() -> Modelo {
    let mut d = Dado::novo(44);
    // Lombo do monte: alto junto do tronco, deitado perto do chão.
    let lombo = |x: f32| 3.7 * (0.5 + 0.5 * (PI * (x / 6.7).min(1.0)).cos()).powf(0.8);
    let mut membros = vec![Membro::de(&[(0.0, 4.2, -0.2, 1.9), (0.0, 5.0, -0.1, 2.2), (0.05, 6.8, 0.0, 2.15), (0.25, 10.0, 0.2, 2.0), (-0.1, 15.0, 0.4, 1.9), (-0.5, 20.0, 0.3, 1.85), (-0.7, 27.0, 0.2, 1.7)], 0.9)];
    let mut tira = |g: f32, r: f32, alc: f32, sobe: f32, d: &mut Dado| {
        let (fase, amp) = (d.f() * TAU, d.entre(0.25, 0.75));
        let pts: Vec<(f32, f32, f32, f32)> = (0..=8)
            .map(|k| {
                let t = k as f32 / 8.0;
                let x = mistura(1.5, alc, t);
                let y = lombo(x * 6.7 / alc) + sobe * (1.0 - t) + mistura(1.9, 0.0, (t * 3.0).min(1.0)) - degrau(0.75, 1.0, t) * 0.5;
                (x, y, amp * (fase + t * 5.5).sin() * (t * 2.0).min(1.0), r * mistura(1.15, 0.45, t) * d.entre(0.9, 1.1))
            })
            .collect();
        membros.push(raiz(g, 0.22, &pts));
    };
    // As grossas deixam a frente aberta: é a boca da toca.
    for k in 0..11 {
        let g = 30.0 + 300.0 * (k as f32 + d.mm(0.25)) / 10.0;
        let (r, alc) = (d.entre(0.50, 0.72), d.entre(5.8, 7.0));
        tira(g, r, alc, 0.0, &mut d);
    }
    for k in 0..15 {
        let g = 24.0 + 312.0 * (k as f32 + d.mm(0.4)) / 14.0;
        let (r, alc, sobe) = (d.entre(0.20, 0.34), d.entre(5.0, 6.9), d.entre(0.2, 0.5));
        tira(g, r, alc, sobe, &mut d);
    }
    membros.push(raiz(0.0, 0.3, &[(2.0, 3.6, -2.3, 0.5), (3.1, 2.7, -1.5, 0.44), (3.6, 2.45, -0.2, 0.42), (3.5, 2.2, 1.1, 0.40), (3.7, 1.1, 1.9, 0.38), (3.9, -0.8, 2.2, 0.36)]));
    let l = Arc::new(Lenho { membros, sulcos: Sulcos { fundura: 0.18, largura: 0.75, quebra: 0.2, gomos: 0.18, torce: 0.02, semente: 36 } });
    let corpo = encardir(&l, l.esculpir(CELULA, FUNDO, ALTO, 11_800, |_| {}, |_, _| Mat::Casca), cor::hex(0x5F5144), 74, 1.5);
    let corpo = musgo(corpo, 84, 60.0, 9.0, 0.86, |_| true);
    // Terra presa entre as raízes; some no chão antes da ponta delas.
    let mut b = Barro::novo();
    b.elipsoide(vec3(0.0, -0.3, 0.0), vec3(4.3, 3.3, 4.3));
    b.elipsoide(vec3(-0.1, 0.4, 3.0), vec3(1.25, 2.0, 2.9)).cavar().fundir(0.15);
    b.amassar(0.14, 0.9, 7);
    let terra = b.esculpir(0.22).manter(|p| p.y > -0.4).simplificar(700, 0.06).pintar(Mat::Terra, cor::hex(0x40352A)).tingir(|v| Vec3::splat(if v.p.z > 0.2 && v.p.x.abs() < 1.3 { 0.35 } else { 1.0 }));
    // Barbas de raiz penduradas no teto da toca.
    let barbas = juntar((0..7).map(|k| {
        let (x, z, c) = (-0.95 + 0.3 * k as f32, d.entre(1.6, 3.0), d.entre(0.5, 1.2));
        let y = 2.35 - x * x * 0.6;
        tubo(&curva(&[vec3(x, y + 0.6, z), vec3(x + d.mm(0.1), y - c * 0.5, z + d.mm(0.1)), vec3(x + d.mm(0.25), y - c, z + d.mm(0.2))], 5), |t| 0.055 * (1.0 - t * 0.8), 4, Ponta::Aberta)
    }))
    .pintar(Mat::Casca, cor::hex(0x5F5144));
    let cogu = orelhas(&l, 0, &[(6.0, 20.0, 0.62), (6.6, 32.0, 0.48), (7.2, 18.0, 0.56), (6.6, 200.0, 0.62), (7.3, 212.0, 0.48)], 94);
    pronta("arvore_d", 0.9, [corpo, terra, barbas, cogu]).ocupa(0.0, 0.0, 3.4).acabar(0.9, 1.6)
}
