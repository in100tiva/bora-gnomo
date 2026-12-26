//! Mato miúdo: plantas de poucos triângulos, semeadas aos milhares. O motor mostra os dois lados de cada
//! triângulo e balança o vértice conforme `vento` (0 no chão, 1 na ponta).
use crate::folhas::*;
use forja::prelude::*;

/// Tons da relva da clareira. O pé tem a cor do gramado na sombra: o tufo sai do chão em vez de pousar nele. A ponta
/// pega sol. O motor ainda puxa tudo o que é verde para o tom de cada lugar.
const PE: Vec3 = cor::hex(0x364822);
const PONTA: Vec3 = cor::hex(0x6E8C3A);
/// Lâmina que já secou: aparece uma aqui, outra ali.
const PALHA: Vec3 = cor::hex(0x868C46);

/// Normal puxada para cima: o tufo pega a mesma luz do chão e se mistura com ele.
fn deitar_luz(m: Malha, quanto: f32) -> Malha {
    m.cada(|v| v.n = v.n.lerp(Vec3::Y, quanto).normalize_or(Vec3::Y))
}

/// Acabamento de planta viva: sombra no pé e balanço que cresce até a altura `alt`.
fn viva(m: Malha, alt: f32) -> Malha {
    m.cada(|v| {
        let t = (v.p.y / alt).clamp(0.0, 1.0);
        v.ao = mistura(0.42, 1.0, degrau(0.0, 0.5, t));
        v.vento = t;
    })
}

/// Vértice de capim: `t` é a altura na lâmina (0 = pé escuro, 1 = ponta clara) e `lado` o desvio em u.
/// Da textura só entra a nervura: as veias de lado virariam hachura numa lâmina estreita.
fn fio(p: Vec3, lado: f32, t: f32, pe: Vec3, ponta: Vec3) -> Vert {
    Vert { p: p + Vec3::Z * lado, uv: vec2(0.3 + t * 0.2, 0.5 + lado), cor: pe.lerp(ponta, t.powf(1.25)), mat: Mat::Folha, ..Default::default() }
}

/// Meio e ponta do arco de uma lâmina que sobe `alt` e anda `vai` u para +X. Quanto mais longe ela vai
/// para a altura que tem, mais a ponta despenca.
fn arco(alt: f32, vai: f32) -> (Vec3, Vec3) {
    let cai = (vai / alt).min(1.4);
    (vec3(vai * 0.47, alt * (0.72 + 0.13 * cai), 0.0), vec3(vai, alt * (1.0 - 0.13 * cai), 0.0))
}

/// Lâmina em arco, 3 triângulos.
fn lamina(alt: f32, vai: f32, larg: f32, pe: Vec3, ponta: Vec3) -> Malha {
    let (meio, fim) = arco(alt, vai);
    let v = [(Vec3::ZERO, 0.38, 0.0), (Vec3::ZERO, -0.38, 0.0), (meio, 0.5, 0.55), (meio, -0.5, 0.55), (fim, 0.0, 1.0)].map(|(p, l, t)| fio(p, l * larg, t, pe, ponta));
    deitar_luz(Malha { v: v.to_vec(), i: vec![1, 0, 2, 1, 2, 3, 3, 2, 4] }.normais(180.0), 0.5)
}

/// Lâmina em lança, 2 triângulos: nasce fina, engorda antes do meio e afina devagar até a ponta, em arco. A dobra do
/// meio deixa um lado mais claro que o outro.
fn lanca(alt: f32, vai: f32, larg: f32, pe: Vec3, ponta: Vec3) -> Malha {
    let (meio, fim) = arco(alt, vai);
    let v = [(Vec3::ZERO, 0.0, 0.0), (meio * 0.62, 0.5, 0.42), (meio * 0.62, -0.5, 0.42), (fim, 0.0, 1.0)].map(|(p, l, t)| fio(p, l * larg, t, pe, ponta));
    deitar_luz(Malha { v: v.to_vec(), i: vec![2, 0, 1, 2, 1, 3] }.normais(180.0), 0.6).cada(|v| {
        let lado = v.p.z / larg;
        v.n = (v.n + Vec3::Z * lado * 0.7).normalize();
        v.cor *= 1.0 + lado * 0.24;
    })
}

/// Jeito de um tufo de capim.
struct Tufo {
    /// Altura e alcance: das lâminas do meio até as da beira.
    alt: (f32, f32),
    vai: (f32, f32),
    larg: f32,
    /// Raio do pedaço de chão de onde as lâminas saem.
    abre: f32,
    ponta: Vec3,
    /// O tufo inteiro pende para +X.
    pende: f32,
    semente: u64,
}

impl Tufo {
    /// `n` lâminas: em pé no meio, em arco na beira.
    fn nascer(&self, n: usize) -> Malha {
        let mut d = Dado::novo(self.semente);
        let m = juntar((0..n).map(|k| {
            let t = (k as f32 + 0.5) / n as f32;
            let (alt, vai) = (mistura(self.alt.0, self.alt.1, t) * d.entre(0.72, 1.12), mistura(self.vai.0, self.vai.1, t) * d.entre(0.7, 1.25));
            let ponta = cor::variar(if d.chance(0.06) { PALHA } else { self.ponta }, &mut d, 0.12) * d.entre(0.78, 1.15);
            let torta = d.mm(0.9);
            // Cada uma sai do seu canto e nem sempre para fora: assim os tufos se emendam, sem cara de pé plantado.
            lanca(alt, vai, self.larg * d.entre(0.75, 1.2), PE * d.entre(0.85, 1.15), ponta)
                .cada(|v| v.p.z += torta * v.p.x * v.p.x)
                .girar_y(d.mm(55.0))
                .mover(self.abre * t.sqrt(), 0.0, 0.0)
                .girar_y(137.508 * k as f32 + d.mm(22.0))
        }));
        viva(m.cada(|v| v.p.x += self.pende * v.p.y * v.p.y), self.alt.0)
    }
}

/// Tufo cheio, de lâminas em arco.
pub fn grama_a() -> Malha {
    Tufo { alt: (0.52, 0.30), vai: (0.07, 0.38), larg: 0.050, abre: 0.15, ponta: PONTA, pende: 0.10, semente: 401 }.nascer(15)
}

/// Tapete baixo e aberto, mais verde: fecha o vão entre os tufos.
pub fn grama_b() -> Malha {
    Tufo { alt: (0.28, 0.17), vai: (0.08, 0.24), larg: 0.048, abre: 0.32, ponta: cor::hex(0x5F8236), pende: -0.10, semente: 402 }.nascer(15)
}

/// Tufo alto e ralo, pendendo para um lado, já amarelando.
pub fn grama_c() -> Malha {
    Tufo { alt: (0.60, 0.40), vai: (0.10, 0.40), larg: 0.040, abre: 0.12, ponta: cor::hex(0x82943F), pende: 0.32, semente: 403 }.nascer(14)
}

/// Capim alto de semente: hastes finas com espiga.
pub fn capim() -> Malha {
    let mut d = Dado::novo(404);
    let palha = cor::hex(0x92844C);
    let mut m = juntar((0..4).map(|k| {
        let (alt, vai) = (d.entre(0.68, 0.90), d.entre(0.10, 0.24));
        let haste = lamina(alt, vai, 0.018, PE, palha);
        // Espiga: grãos dos dois lados do trecho de cima, apontando para a ponta.
        let (meio, fim) = arco(alt, vai);
        let mut graos = Malha::nova();
        for j in 0..5 {
            let t = 0.10 + 0.19 * j as f32;
            let s = if j % 2 == 0 { 1.0 } else { -1.0 };
            let v = |t: f32, z: f32, c: f32| Vert { p: meio.lerp(fim, t) + Vec3::Z * z * s, uv: vec2(0.5, 0.45), cor: palha * c, mat: Mat::Folha, ..Default::default() };
            let i = graos.v.len() as u32;
            graos.v.extend([v(t, 0.0, 0.75), v(t + 0.26, 0.0, 1.0), v(t + 0.34, 0.050, 1.2)]);
            graos.i.extend([i, i + 1, i + 2]);
        }
        haste.com(deitar_luz(graos.normais(180.0), 0.6)).mover(0.03, 0.0, 0.0).girar_y(90.0 * k as f32 + d.mm(30.0))
    }));
    m.somar(juntar((0..2).map(|k| lamina(0.34, 0.30, 0.04, PE, PONTA).girar_y(180.0 * k as f32 + 50.0))));
    viva(m, 0.85)
}

/// Touceira de trevos: folhinhas de três em três, formando uma almofada.
pub fn trevo() -> Malha {
    let mut d = Dado::novo(405);
    let m = juntar((0..10).map(|k| {
        let t = (k as f32 + 0.3) / 10.0;
        let (a, r) = (k as f32 * 2.399_963 + d.mm(0.25), 0.21 * t.sqrt());
        let o = vec3(a.cos() * r, 0.17 * (1.0 - t * 0.55) + d.mm(0.015), a.sin() * r);
        let c = cor::variar(cor::hex(0x466B2E), &mut d, 0.14) * mistura(1.12, 0.78, t);
        let giro = d.f() * 120.0;
        let trio = juntar((0..3).map(|j| {
            let q = |x: f32, y: f32, z: f32, luz: f32| Vert { p: vec3(x, y, z), uv: vec2(0.2 + x * 4.0, 0.5 + z * 1.6), cor: c * luz, mat: Mat::Folha, ..Default::default() };
            let l = d.entre(0.105, 0.135);
            // Coração: larga perto da ponta, com a dobra no meio um pouco mais clara.
            Malha { v: vec![q(0.004, 0.0, 0.0, 0.70), q(l * 0.72, 0.012, l * 0.52, 0.95), q(l, -0.006, 0.0, 1.20), q(l * 0.72, 0.012, -l * 0.52, 0.95)], i: vec![0, 1, 2, 0, 2, 3] }.normais(180.0).girar_y(120.0 * j as f32 + giro)
        }));
        // Inclina para fora, seguindo a almofada.
        trio.girar(Quat::from_rotation_arc(Vec3::Y, vec3(a.cos() * t * 0.8, 1.0, a.sin() * t * 0.8).normalize())).mover_v(o)
    }));
    viva(deitar_luz(m, 0.35), 0.17).cada(|v| v.vento *= 0.5)
}

/// Folha larga de 18 triângulos: sobe, arqueia, cai; beiras em V, onduladas, e nervura clara no meio.
fn folha_larga(comp: f32, larg: f32, sobe: f32, cai: f32, fase: f32, c: Vec3) -> Malha {
    // (posição no comprimento, largura)
    const T: [(f32, f32); 6] = [(0.0, 0.16), (0.22, 0.62), (0.46, 1.0), (0.70, 0.90), (0.89, 0.50), (1.0, 0.0)];
    let p = nervura(comp, sobe, cai, 24);
    let mut k = 0;
    superficie(2, 5, |u, v| {
        let (t, w) = T[(v * 5.0).round() as usize];
        let s = u * 2.0 - 1.0;
        let i = (t * 24.0) as usize;
        let dir = (p[(i + 1).min(24)] - p[i.saturating_sub(1)]).normalize();
        p[i] + (Vec3::Z * s + Vec3::Z.cross(dir) * s.abs() * (0.38 + 0.30 * (t * 9.0 + fase + s).sin())) * w * larg * 0.5
    })
    .mat(Mat::Folha)
    .normais(180.0)
    .cada(|x| {
        let (s, t) = ((k % 3) as f32 - 1.0, T[k / 3].0);
        k += 1;
        x.uv = vec2(t, 0.5 + s * 0.19);
        x.cor = c.lerp(cor::hex(0x9AA468), if s == 0.0 { 0.55 } else { 0.0 }) * mistura(0.62, 1.12, t);
    })
}

/// Roseta de folhas largas.
pub fn folhagem() -> Malha {
    let mut d = Dado::novo(406);
    let m = juntar((0..12).map(|k| {
        // Do meio para fora: novas em pé, velhas quase deitadas.
        let t = k as f32 / 11.0;
        let comp = mistura(0.36, 0.66, degrau(0.0, 0.7, t)) * d.entre(0.92, 1.08);
        let c = cor::variar(cor::hex(0x5C7434).lerp(cor::hex(0x3C5328), t), &mut d, 0.10);
        folha_larga(comp, comp * 0.46, mistura(74.0, 24.0, t) + d.mm(5.0), mistura(66.0, 46.0, t), d.f() * TAU, c).mover(0.02, 0.0, 0.0).girar_y(137.508 * k as f32 + d.mm(8.0))
    }));
    viva(deitar_luz(m, 0.25), 0.40).cada(|v| v.vento *= 0.5)
}

/// Samambaia pequena: cada pena é um dente.
pub fn samambaia() -> Malha {
    let mut d = Dado::novo(407);
    const DENTES: usize = 11;
    let m = juntar((0..7).map(|k| {
        let comp = d.entre(0.50, 0.66);
        let c = cor::variar(cor::hex(0x4E6830), &mut d, 0.12);
        let p = nervura(comp, d.entre(52.0, 74.0), d.entre(84.0, 108.0), DENTES);
        let mut m = Malha::nova();
        for j in 0..DENTES {
            let (a, b, t) = (p[j], p[j + 1], (j as f32 + 0.5) / DENTES as f32);
            let dir = (b - a).normalize();
            let cima = Vec3::Z.cross(dir);
            let l = comp * 0.27 * mistura(0.35, 1.0, degrau(0.0, 0.30, t)) * ((1.0 - t) / 0.65).min(1.0).powf(0.7);
            for s in [1.0, -1.0] {
                let i = m.v.len() as u32;
                let n = (cima + Vec3::Z * s * 0.35).normalize();
                let v = |p: Vec3, luz: f32| Vert { p, n, uv: vec2(t, 0.5 - s * luz * 0.12), cor: c * (0.62 + 0.40 * t + 0.25 * luz), mat: Mat::Folha, ..Default::default() };
                m.v.extend([v(a - dir * 0.006, 0.0), v(a.lerp(b, 0.5) + (Vec3::Z * s + dir * (0.35 + t * 0.5) - cima * 0.25) * l, 1.0), v(b, 0.0)]);
                m.i.extend(if s > 0.0 { [i, i + 1, i + 2] } else { [i, i + 2, i + 1] });
            }
        }
        m.girar_x(d.mm(8.0)).girar_y(360.0 * k as f32 / 7.0 + d.mm(14.0))
    }));
    viva(deitar_luz(m, 0.2), 0.42)
}

/// Roda de `n` pétalas de um triângulo, com vão entre elas: largas na beira ou, com `bico`, pontudas.
/// `sobe` levanta a beira, em frações do raio.
fn roda(r: f32, n: usize, bico: bool, sobe: f32, giro: f32, c: Vec3) -> Malha {
    let meia = PI / n as f32 * 0.74;
    // Raio do vértice sozinho, raio do par e meio ângulo do par (negativo mantém a frente para cima).
    let (so, par, meia) = if bico { (1.0, 0.25, -meia) } else { (0.10, 1.0, meia) };
    let mut m = Malha::nova();
    for k in 0..n {
        let i = m.v.len() as u32;
        let v = |a: f32, q: f32| Vert { p: vec3(a.cos() * q, q * sobe, a.sin() * q) * r, n: Vec3::Y, uv: vec2(q * 0.3, 0.5), cor: c * mistura(0.62, 1.05, q), mat: Mat::Cera, ..Default::default() };
        let a = giro + TAU * k as f32 / n as f32;
        m.v.extend([v(a, so), v(a + meia, par), v(a - meia, par)]);
        m.i.extend([i, i + 1, i + 2]);
    }
    m
}

/// Miolo: botãozinho de 5 lados.
fn miolo(r: f32, alto: f32, c: Vec3) -> Malha {
    let v = |a: f32, q: f32, y: f32| Vert { p: vec3(a.cos() * q, y, a.sin() * q), n: Vec3::Y, cor: c, mat: Mat::Cogumelo, ..Default::default() };
    let mut p = vec![v(0.0, 0.0, alto)];
    p.extend((0..5).map(|k| v(TAU * k as f32 / 5.0, r, alto * 0.3)));
    Malha { v: p, i: (0..5).flat_map(|k| [0, 1 + (k + 1) % 5, 1 + k]).collect() }
}

/// Hastes que saem do pé, com a flor de `cabeca` na ponta de cada uma: (altura, abertura) (de, até).
fn ramalhete(n: usize, alt: (f32, f32), abre: f32, talo: Vec3, d: &mut Dado, cabeca: impl Fn(&mut Dado) -> Malha) -> Malha {
    juntar((0..n).map(|k| {
        let (h, a) = (d.entre(alt.0, alt.1), 137.508f32.to_radians() * k as f32 + d.mm(0.4));
        let para = vec3(a.cos(), 0.0, a.sin()) * abre * ((k as f32 + 0.4) / n as f32).sqrt();
        let topo = para + Vec3::Y * h;
        let lado = para.cross(Vec3::Y).normalize_or(Vec3::Z) * 0.011;
        let v = |p: Vec3, luz: f32| Vert { p, n: Vec3::Y, uv: vec2(0.5, 0.45), cor: talo * luz, mat: Mat::Folha, ..Default::default() };
        let haste = Malha { v: vec![v(para * 0.25 - lado, 0.6), v(para * 0.25 + lado, 0.6), v(topo, 1.1)], i: vec![0, 1, 2] };
        // A flor olha para cima e um pouco para fora.
        let olha = (Vec3::Y + para * 1.6 + d.vec3(0.18)).normalize();
        haste.com(cabeca(d).girar(Quat::from_rotation_arc(Vec3::Y, olha)).mover_v(topo))
    }))
}

/// Folhinhas em volta do pé das flores.
fn pezinho(n: usize, alt: f32, vai: f32, larg: f32, c: Vec3, d: &mut Dado) -> Malha {
    juntar((0..n).map(|k| lamina(alt * d.entre(0.8, 1.2), vai * d.entre(0.8, 1.2), larg, PE, cor::variar(c, d, 0.12)).girar_y(360.0 * k as f32 / n as f32 + d.mm(20.0))))
}

/// Margaridas: quatro, em alturas diferentes.
pub fn flor_branca() -> Malha {
    let mut d = Dado::novo(408);
    let m = ramalhete(4, (0.30, 0.46), 0.20, cor::hex(0x5A6B34), &mut d, |d| roda(d.entre(0.088, 0.112), 10, false, 0.10, d.f(), cor::hex(0xCFCBBC)).com(miolo(0.034, 0.030, cor::hex(0xB98A26))));
    viva(m.com(pezinho(6, 0.13, 0.17, 0.075, cor::hex(0x56692F), &mut d)), 0.44)
}

/// Miosótis: florzinhas azuladas em cacho.
pub fn flor_azul() -> Malha {
    let mut d = Dado::novo(409);
    let tons = [cor::hex(0x6F72B4), cor::hex(0x7E6CB0), cor::hex(0x8B88C6)];
    let m = ramalhete(8, (0.20, 0.36), 0.19, cor::hex(0x4F6032), &mut d, |d| {
        let c = *d.escolhe(&tons);
        let olho = Vert { cor: cor::hex(0xC9B65A), mat: Mat::Cera, n: Vec3::Y, ..Default::default() };
        let q = [vec3(0.016, 0.012, 0.0), vec3(-0.010, 0.012, -0.014), vec3(-0.010, 0.012, 0.014)];
        roda(d.entre(0.052, 0.068), 5, false, 0.22, d.f(), cor::variar(c, d, 0.1)).com(Malha { v: q.map(|p| Vert { p, ..olho }).to_vec(), i: vec![0, 1, 2] })
    });
    viva(m.com(pezinho(8, 0.15, 0.15, 0.065, cor::hex(0x4C6231), &mut d)), 0.36)
}

/// Dente-de-leão: duas flores fofas sobre folhas em serra, rentes ao chão.
pub fn flor_amarela() -> Malha {
    let mut d = Dado::novo(410);
    let m = ramalhete(2, (0.24, 0.34), 0.13, cor::hex(0x75764A), &mut d, |d| {
        let r = d.entre(0.105, 0.122);
        roda(r, 12, true, 0.10, d.f(), cor::hex(0xB59228)).com(roda(r * 0.60, 8, true, 0.55, d.f(), cor::hex(0x9A741C)).mover(0.0, r * 0.06, 0.0))
    });
    let folhas = juntar((0..6).map(|k| {
        // Dois dentes de cada lado, o da ponta mais largo, com um recorte entre eles.
        let l = d.entre(0.29, 0.36);
        let c = cor::variar(cor::hex(0x4B6130), &mut d, 0.12);
        let v = |x: f32, z: f32, luz: f32| Vert { p: vec3(x, 0.04 + 0.70 * x * (1.0 - x) + z.abs() * 0.10, z * 0.42) * l, uv: vec2(x, 0.5 + z * 0.4), cor: c * luz, mat: Mat::Folha, ..Default::default() };
        let mut m = Malha { v: vec![v(0.03, 0.0, 0.6), v(1.0, 0.0, 1.2)], i: vec![] };
        for s in [1.0f32, -1.0] {
            let i = m.v.len() as u32;
            m.v.extend([v(0.40, 0.50 * s, 0.95), v(0.48, 0.24 * s, 0.75), v(0.76, 0.66 * s, 1.1)]);
            let t = [[0, i, i + 1], [0, i + 1, 1], [i + 1, i + 2, 1]];
            m.i.extend(t.iter().flat_map(|&[a, b, c]| if s > 0.0 { [a, b, c] } else { [a, c, b] }));
        }
        deitar_luz(m.normais(180.0), 0.4).girar_y(60.0 * k as f32 + d.mm(14.0))
    }));
    viva(m.com(folhas), 0.34)
}

/// Folha caída de 16 triângulos. `beira`: meia largura a cada quinto do comprimento; `enrola`: quanto as
/// beiras e as pontas levantam.
fn caida(comp: f32, beira: [f32; 4], enrola: f32, torce: f32, c: Vec3) -> Malha {
    let mut k = 0;
    let m = superficie(2, 5, |u, v| {
        let i = (v * 5.0).round() as usize;
        let w = if i == 0 || i == 5 { 0.0 } else { beira[i - 1] };
        let (s, x) = (u * 2.0 - 1.0, v - 0.5);
        vec3(x, enrola * (1.3 * x * x + 0.9 * w * s.abs()) + torce * x * s * w + 0.02, w * s + 0.10 * (v * 3.2).sin() - 0.05) * comp
    });
    m.mat(Mat::Folha).normais(180.0).cada(|v| {
        let (s, t) = ((k % 3) as f32 - 1.0, (k / 3) as f32 / 5.0);
        k += 1;
        v.uv = vec2(t, 0.5 + s * 0.19);
        v.cor = c * (0.72 + 0.36 * s.abs() + 0.14 * (t - 0.5));
        v.ao = 0.75;
    })
}

/// Faia: oval, cor de ferrugem.
pub fn folha_seca_a() -> Malha {
    caida(0.52, [0.19, 0.28, 0.25, 0.14], 0.50, 0.9, cor::hex(0x5F3A26))
}

/// Carvalho: beira em lóbulos, ocre.
pub fn folha_seca_b() -> Malha {
    caida(0.60, [0.21, 0.13, 0.29, 0.15], 0.42, -0.8, cor::hex(0x6A5232))
}

/// Bordo: cinco pontas, castanha.
pub fn folha_seca_c() -> Malha {
    // Pontas e reentrâncias em volta do meio, a partir do cabo: (graus, raio).
    const VOLTA: [(f32, f32); 16] = [(0.0, 0.10), (28.0, 0.20), (52.0, 0.36), (72.0, 0.20), (92.0, 0.26), (112.0, 0.44), (132.0, 0.22), (156.0, 0.30), (180.0, 0.50), (204.0, 0.30), (228.0, 0.22), (248.0, 0.44), (268.0, 0.26), (288.0, 0.20), (308.0, 0.36), (332.0, 0.20)];
    let c = cor::hex(0x523A2A);
    let v = |g: f32, r: f32| {
        let (s, k) = g.to_radians().sin_cos();
        Vert { p: vec3(-k * r, 0.012 + 0.62 * r * r * (1.0 + 0.7 * (g * 0.035).sin()), s * r) * 0.62, uv: vec2(0.5 - k * r * 0.6, 0.5 + s * r * 0.35), cor: c * (0.72 + 0.9 * r), mat: Mat::Folha, ao: 0.75, ..Default::default() }
    };
    let mut p = vec![v(0.0, 0.0)];
    p.extend(VOLTA.map(|(g, r)| v(g, r)));
    Malha { v: p, i: (0..16).flat_map(|k| [0, 1 + k, 1 + (k + 1) % 16]).collect() }.normais(180.0)
}

/// Graveto torto com um toquinho de lado.
pub fn graveto() -> Malha {
    let p = [vec3(-0.36, 0.022, 0.03), vec3(-0.10, 0.034, -0.03), vec3(0.14, 0.024, 0.02), vec3(0.38, 0.040, -0.05)];
    let galho = tubo(&p, |t| 0.026 * (1.0 - 0.55 * t), 3, Ponta::Aberta);
    let lado = tubo(&[p[1], vec3(0.03, 0.075, -0.17)], |t| 0.017 * (1.0 - 0.6 * t), 3, Ponta::Aberta);
    galho.com(lado).pintar(Mat::Casca, cor::hex(0x5B4938)).cada(|v| v.ao = 0.75)
}

/// Cogumelo mínimo (28 triângulos): pé de 3 lados e chapéu de 6.
fn cogu(alt: f32, r: f32, chato: f32, c: Vec3, d: &mut Dado) -> Malha {
    const N: usize = 6;
    let topo = vec3(d.mm(0.18) * alt, alt - r * chato * 0.6, d.mm(0.18) * alt);
    let pe = tubo(&[Vec3::ZERO, topo], |t| r * (0.34 - 0.10 * t), 3, Ponta::Aberta).pintar(Mat::Cogumelo, cor::COGUMELO_CREME * 0.72);
    let anel = |q: f32, y: f32, luz: f32| (0..N).map(move |k| TAU * k as f32 / N as f32).map(move |a| Vert { p: vec3(a.cos() * q, y, a.sin() * q) * r, n: vec3(a.cos() * q, 0.75, a.sin() * q).normalize(), cor: c * luz, mat: Mat::Cogumelo, ..Default::default() });
    let mut v: Vec<Vert> = anel(1.0, 0.0, 0.72).chain(anel(0.66, chato * 0.72, 0.98)).collect();
    v.push(Vert { p: Vec3::Y * chato * r, n: Vec3::Y, cor: c * 1.12, mat: Mat::Cogumelo, ..Default::default() });
    let mut i = vec![];
    for k in 0..N as u32 {
        let (n, j) = (N as u32, (k + 1) % N as u32);
        i.extend([k, k + n, j + n, k, j + n, j, k + n, 2 * n, j + n]);
    }
    // Por baixo do chapéu, creme.
    let baixo = Malha { v: anel(0.98, -0.02, 1.0).map(|v| Vert { cor: cor::COGUMELO_CREME * 0.45, n: Vec3::NEG_Y, ..v }).collect(), i: (1..N as u32 - 1).flat_map(|k| [0, k, k + 1]).collect() };
    pe.com(Malha { v, i }.com(baixo).girar_x(d.mm(12.0)).girar_z(d.mm(12.0)).mover_v(topo)).cada(|v| v.ao *= mistura(0.45, 1.0, degrau(0.0, alt * 0.7, v.p.y)))
}

/// Mata-moscas novinhos.
pub fn cogumelinhos_a() -> Malha {
    let mut d = Dado::novo(411);
    juntar([(0.0, 0.0, 0.30, 0.125), (0.17, 0.07, 0.20, 0.090), (-0.11, 0.14, 0.16, 0.075), (0.04, -0.17, 0.12, 0.058)].map(|(x, z, h, r)| {
        let c = cor::variar(cor::hex(0x8E3626), &mut d, 0.12);
        cogu(h, r, 0.72, c, &mut d).mover(x, 0.0, z)
    }))
}

/// Cogumelos de chapéu chato, cor de mel, amontoados.
pub fn cogumelinhos_b() -> Malha {
    let mut d = Dado::novo(412);
    juntar([(0.02, 0.0, 0.24, 0.110), (0.13, 0.10, 0.18, 0.095), (-0.12, 0.05, 0.20, 0.088), (0.0, -0.14, 0.14, 0.080)].map(|(x, z, h, r)| {
        let c = cor::variar(cor::hex(0x98693A), &mut d, 0.12);
        cogu(h, r, 0.46, c, &mut d).mover(x, 0.0, z)
    }))
}
