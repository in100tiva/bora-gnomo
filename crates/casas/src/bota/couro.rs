//! O calçado em si: cabedal esculpido no barro e solado em camadas.
use crate::comum::chaves;
use forja::prelude::*;
use std::f32::consts::FRAC_1_SQRT_2;
use std::sync::Arc;

/// Altura da vira (onde o couro encontra a sola) ao longo do pé: salto alto, bico levantado.
pub fn vira(x: f32) -> f32 {
    chaves(x, &[(-3.4, 0.82), (-1.3, 0.80), (-0.2, 0.60), (0.9, 0.48), (2.0, 0.49), (3.3, 0.68)])
}

/// O volume da bota, sem recorte nem costura.
pub fn forma() -> Barro {
    let mut b = Barro::novo();
    // Bico bojudo.
    b.elipsoide(vec3(1.95, 0.98, 0.05), vec3(1.20, 1.04, 1.20));
    b.elipsoide(vec3(0.75, 1.02, 0.06), vec3(1.75, 1.02, 1.12)).fundir(0.30);
    // Meio do pé e calcanhar.
    b.elipsoide(vec3(-0.7, 1.15, 0.0), vec3(1.7, 1.05, 0.95)).fundir(0.30);
    b.elipsoide(vec3(-1.95, 1.15, 0.0), vec3(1.20, 1.10, 1.02)).fundir(0.35);
    // Peito do pé subindo para o cano.
    b.toco(vec3(0.75, 1.30, 0.02), vec3(-1.2, 2.45, 0.0), 0.72, 0.95).fundir(0.45);
    b.livre(vec3(0.0, 0.0, 0.0), 4.8, cano).fundir(0.35);
    b
}

/// X do meio do cano em cada altura: ele cai um pouco para trás.
pub fn eixo(y: f32) -> f32 {
    chaves(y, &[(1.0, -1.85), (2.2, -1.70), (3.2, -1.82), (4.3, -2.06)])
}

/// Cano: elipse que abre na boca.
fn cano(p: Vec3) -> f32 {
    let cx = eixo(p.y);
    let a = chaves(p.y, &[(1.0, 1.25), (2.2, 1.27), (3.2, 1.32), (4.3, 1.40)]);
    let c = chaves(p.y, &[(1.0, 0.98), (2.2, 0.99), (3.2, 1.10), (4.3, 1.22)]);
    let q = vec2((p.x - cx) / a, p.z / c);
    let r = q.length();
    // Distância aproximada até a elipse: a mesma conta do elipsoide.
    let d = if r < 1e-4 { -c } else { r * (r - 1.0) / vec2(q.x / a, q.y / c).length() };
    d.max(1.0 - p.y).max(p.y - 4.1)
}

/// Rugas de tanto andar: gomos largos com vale estreito, abrindo em leque a partir da dobra do pé.
fn rugas(p: Vec3) -> f32 {
    let leque = |cx: f32, cy: f32, lado: f32, frente: f32, abre: f32, n: f32| {
        let q = vec2((p.x - cx) * lado, p.y - cy);
        let a = q.y.atan2(q.x) + ruido3(p * 1.3, 5) * 0.10;
        let perto = degrau(0.7, 2.0, q.length()) * degrau(abre, abre * 0.45, (a - frente).abs());
        perto * (0.45 - ((a - frente) * n).sin().abs())
    };
    let tornozelo = leque(-2.75, 1.75, 1.0, 0.42, 0.52, 11.0) * 0.085;
    let tras = leque(-0.75, 2.55, -1.0, 0.02, 0.36, 9.0) * 0.06;
    let peito = degrau(0.55, 0.15, (p.x - 0.95 + 0.12 * p.z * p.z).abs()) * degrau(1.3, 1.7, p.y) * (0.4 - ((p.x + 0.12 * p.z * p.z + ruido3(p * 1.5, 8) * 0.08) * 11.0).sin().abs()) * 0.05;
    tornozelo + tras + peito
}

/// Meia largura da abertura onde passam os cadarços: abre para cima, porque ninguém amarrou até o fim.
pub fn abertura(y: f32) -> f32 {
    0.19 + 0.16 * degrau(2.6, 3.9, y)
}
/// Quanto se subiu pelo dorso, na diagonal do peito do pé. A abertura começa em `GARGANTA`.
pub fn dorso(p: Vec3) -> f32 {
    (p.y - p.x) * FRAC_1_SQRT_2
}
pub const GARGANTA: f32 = 1.20;
/// Distância até a abertura em U da frente (negativa dentro, onde se vê a língua).
fn na_abertura(p: Vec3) -> f32 {
    const R: f32 = 0.16;
    let q = vec2(p.z.abs() - abertura(p.y), GARGANTA - dorso(p)) + R;
    (q.max(Vec2::ZERO).length() + q.max_element().min(0.0) - R).max(-1.4 - p.x)
}
/// Emenda do bico: arco que recua dos lados.
pub fn emenda_bico(z: f32) -> f32 {
    1.62 - 0.20 * (z / 1.1) * (z / 1.1)
}
/// Emenda da gáspea: desce da boca dos cadarços até a vira.
pub fn emenda_lateral(y: f32) -> f32 {
    chaves(y, &[(0.4, -0.55), (1.0, -0.38), (1.6, -0.02), (2.05, 0.42), (2.45, 0.60), (2.8, 0.60)])
}
/// Meias medidas da curva do contraforte, com centro em (-3.25, 0.55).
pub const CONTRAFORTE: Vec2 = vec2(1.75, 1.62);
fn no_contraforte(p: Vec3) -> f32 {
    ((vec2(p.x + 3.25, p.y - 0.55) / CONTRAFORTE).length() - 1.0) * 1.6
}

/// Calombo achatado onde assenta uma janela: ponto na parede, direção e raio.
pub struct Assento {
    pub p: Vec3,
    pub n: Vec3,
    pub r: f32,
    pub cor: Vec3,
}

/// Couro do quarto: a cor que manda na bota.
pub const QUARTO: Vec3 = cor::hex(0x87593A);
pub const BICO: Vec3 = cor::hex(0x7C5138);

/// Onde o raio encosta na forma lisa, e a normal ali.
pub fn encostar(forma: &Barro, o: Vec3, d: Vec3) -> (Vec3, Vec3) {
    let (mut p, d) = (o, d.normalize());
    for _ in 0..80 {
        p += d * forma.distancia(p) * 0.8;
    }
    let e = |v: Vec3| forma.distancia(p + v * 0.02) - forma.distancia(p - v * 0.02);
    (p, vec3(e(Vec3::X), e(Vec3::Y), e(Vec3::Z)).normalize())
}

/// Batente: arco chato que nasce do couro para a porta não ficar no ar. `z` é a face.
fn batente(p: Vec3, larg: f32, topo: f32, z: f32) -> f32 {
    let q = vec2(p.x, (p.y - topo + larg).max(0.0));
    let d = vec2(q.length() - larg, (p.z - z + 0.45).abs() - 0.45) + 0.05;
    d.max(Vec2::ZERO).length() + d.max_element().min(0.0) - 0.05
}

/// Couro montado: cada painel é uma segunda pele por cima da forma, cortada pela própria emenda.
/// `porta` = (centro x, meia largura, topo, z da face).
pub fn cabedal(forma: &Arc<Barro>, porta: [f32; 4], janelas: &[Assento]) -> Malha {
    const MEIO: Vec3 = vec3(0.0, 1.5, 0.0);
    let mut b = Barro::novo();
    let pele = |grossa: f32| {
        let f = forma.clone();
        move |p: Vec3| f.distancia(p + MEIO) - rugas(p + MEIO) - grossa
    };
    let base = pele(0.0);
    b.livre(MEIO, 4.4, base).cor(cor::hex(0xA3734B));
    // Língua: um degrau abaixo, mais escura.
    b.livre(MEIO, 4.4, |p| na_abertura(p + MEIO)).fundir(0.04).cavar();
    let lingua = pele(-0.07);
    b.livre(MEIO, 4.4, move |p| lingua(p)).cor(cor::hex(0x7A5237));
    let quarto = pele(0.045);
    b.livre(MEIO, 4.4, move |p| {
        let q = p + MEIO;
        quarto(p).max(q.x - emenda_lateral(q.y)).max(-na_abertura(q))
    })
    .cor(QUARTO);
    let bico = pele(0.05);
    b.livre(MEIO, 4.4, move |p| bico(p).max(emenda_bico(p.z) - p.x)).cor(BICO);
    let contra = pele(0.085);
    b.livre(MEIO, 4.4, move |p| contra(p).max(no_contraforte(p + MEIO))).cor(cor::hex(0x5E3D2B));
    // Tira que segura os ilhoses.
    let tira = pele(0.095);
    b.livre(MEIO, 4.4, move |p| {
        let l = na_abertura(p + MEIO);
        tira(p).max(l - 0.35).max(-l)
    })
    .cor(cor::hex(0x5E3D2B));
    let [px, larg, topo, z] = porta;
    b.livre(vec3(px, 1.4, 1.0), 1.5, move |p| batente(p + vec3(0.0, 1.4, 1.0), larg, topo, z)).fundir(0.12).cor(QUARTO);
    // Apara o couro que passar da face, senão ele fura as tábuas da porta.
    b.livre(vec3(px, 1.4, z + 0.3), 1.5, move |p| (vec2(p.x, (p.y + 1.4 - topo + larg).max(0.0)).length() - larg).max(p.z.abs() - 0.3)).cavar();
    for j in janelas {
        b.pastilha(j.p - j.n * 0.04, j.r, 0.26, 0.05).girar(Quat::from_rotation_arc(Vec3::Y, j.n)).fundir(0.10).cor(j.cor);
    }
    b.livre(Vec3::ZERO, 9.0, |p| p.y - vira(p.x) + 0.10).cavar();
    let m = b.esculpir(0.055).manter(|c| c.y < 4.05 && c.y > vira(c.x) - 0.07).simplificar(10_300, 0.014);
    envelhecer(m, &b).mat(Mat::Couro)
}

/// Couro usado: claro onde esfrega, escuro onde dobra, encardido perto da sola.
fn envelhecer(m: Malha, b: &Barro) -> Malha {
    m.cada(|v| {
        let (p, n) = (v.p, v.n);
        let quina = (b.distancia(p - n * 0.16) / 0.16 + 1.0).clamp(0.0, 1.0);
        let fresta = (1.0 - b.distancia(p + n * 0.12) / 0.12).clamp(0.0, 1.0);
        let mancha = fbm3(p * 1.1, 3, 21);
        // O bico topou em muita raiz: o tom sai em placas, mais na frente.
        let ralado = degrau(1.75, 0.35, p.distance(vec3(3.0, 1.35, 0.25))) * degrau(-0.35, 0.25, fbm3(p * 2.6, 3, 4));
        let mut c = v.cor * (1.0 + 0.22 * mancha + 0.55 * quina) * (1.0 - 0.55 * fresta);
        c = c.lerp(cor::hex(0xCDA67C), 0.72 * ralado);
        let barro = degrau(0.45, 0.0, p.y - vira(p.x) + mancha * 0.15);
        v.cor = c.lerp(cor::hex(0x5A4433), 0.55 * barro);
    })
}

// ---------- solado ----------

const PONTOS: usize = 150;

/// Linha de fora da vira vista de cima, em (x, z): o corte do cabedal com uma folga para a costura.
pub fn contorno_da_sola(forma: &Barro) -> Vec<Vec2> {
    let volta: Vec<Vec2> = (0..PONTOS)
        .map(|k| {
            let d = Vec2::from_angle(TAU * k as f32 / PONTOS as f32);
            let mut r = 4.6;
            for _ in 0..60 {
                let q = d * r;
                r -= forma.distancia(vec3(q.x, vira(q.x) + 0.06, q.y)) * 0.7;
            }
            d * r
        })
        .collect();
    afastar(&volta, 0.20)
}

fn normais_2d(c: &[Vec2]) -> Vec<Vec2> {
    let n = c.len();
    (0..n).map(|k| -(c[(k + 1) % n] - c[(k + n - 1) % n]).perp().normalize_or(Vec2::X)).collect()
}

/// Contorno empurrado para fora, com os pontos de novo igualmente espaçados.
pub fn afastar(c: &[Vec2], d: f32) -> Vec<Vec2> {
    let mut fora: Vec<Vec3> = c.iter().zip(normais_2d(c)).map(|(p, n)| (*p + n * d).extend(0.0)).collect();
    fora.push(fora[0]);
    let mut p = reamostrar(&fora, c.len() + 1);
    p.pop();
    p.iter().map(|p| p.truncate()).collect()
}

/// Friso fechado em volta de um contorno. Cada ponto do perfil é (para fora, para cima de `base(x)`).
/// O miolo fica aberto: ninguém vê a sola por dentro.
fn friso(contorno: &[Vec2], perfil: &[(f32, f32)], base: impl Fn(f32) -> f32) -> Malha {
    let n = contorno.len();
    let nn = normais_2d(contorno);
    let mut m = Malha::nova();
    let mut u = 0.0;
    for k in 0..=n {
        if k > 0 {
            u += contorno[k % n].distance(contorno[k - 1]);
        }
        let mut v = 0.0;
        for (j, &(fora, alto)) in perfil.iter().enumerate() {
            if j > 0 {
                v += vec2(fora, alto).distance(perfil[j - 1].into());
            }
            let c = contorno[k % n] + nn[k % n] * fora;
            m.v.push(Vert { p: vec3(c.x, base(c.x) + alto, c.y), uv: vec2(u, v), ..Default::default() });
        }
    }
    let w = perfil.len() as u32;
    for k in 0..n as u32 {
        for j in 0..w - 1 {
            let a = k * w + j;
            m.i.extend([a, a + w, a + w + 1, a, a + w + 1, a + 1]);
        }
    }
    m.normais(40.0)
}

/// Morde o contorno de tanto em tanto, para fazer os cravos da sola.
fn morder(c: &[Vec2], passo: f32, fundo: f32) -> Vec<Vec2> {
    let nn = normais_2d(c);
    let mut fechado: Vec<Vec3> = c.iter().map(|p| p.extend(0.0)).collect();
    fechado.push(fechado[0]);
    let n = (comprimento(&fechado) / passo).round() as usize;
    let mut s = vec![];
    for k in 0..n {
        for (t, d) in [(0.0, 0.0), (0.62, 0.0), (0.68, fundo), (0.94, fundo)] {
            let x = (k as f32 + t) / n as f32 * c.len() as f32;
            let (i, f) = (x as usize % c.len(), x.fract());
            let j = (i + 1) % c.len();
            s.push(c[i].lerp(c[j], f) - nn[i].lerp(nn[j], f) * d);
        }
    }
    s
}

/// Pedaço do contorno de um lado de um corte reto em X, com cantos quebrados.
fn cortar(c: &[Vec2], x: f32, frente: bool) -> Vec<Vec2> {
    let fica = |p: &Vec2| (p.x > x) == frente;
    let ini = (0..c.len()).find(|&k| fica(&c[k]) && !fica(&c[(k + c.len() - 1) % c.len()])).unwrap();
    let v: Vec<Vec2> = (0..c.len()).map(|k| c[(ini + k) % c.len()]).take_while(fica).collect();
    let (a, b) = (v[0], v[v.len() - 1]);
    v.into_iter().chain((1..6).map(|k| b.lerp(a, k as f32 / 6.0))).collect()
}

/// Vira costurada, entressola escura, borracha com cravos na frente e salto de camadas empilhadas.
pub fn solado(c: &[Vec2]) -> Malha {
    let borracha = cor::hex(0x51433A);
    let vira_e_entressola = [(-0.34, 0.03), (-0.04, 0.03), (0.03, -0.01), (0.03, -0.09), (-0.015, -0.13), (0.015, -0.16), (0.015, -0.29), (-0.03, -0.33), (-0.38, -0.33)];
    let mut m = friso(c, &vira_e_entressola, vira).pintar(Mat::Couro, cor::hex(0xAD8150)).tingir(|v| if v.p.y < vira(v.p.x) - 0.12 { vec3(0.58, 0.50, 0.44) } else { Vec3::ONE });
    let cravo = |alto: f32| [(-0.06, alto), (0.0, alto), (0.0, 0.0), (-0.20, 0.0)];
    let frente = morder(&cortar(c, -0.1, true), 0.42, 0.10);
    m.somar(friso(&frente, &cravo(0.20), |x| vira(x) - 0.52).pintar(Mat::Barro, borracha));
    let tras = cortar(&afastar(c, -0.03), -1.28, false);
    m.somar(friso(&morder(&tras, 0.42, 0.08), &cravo(0.17), |_| 0.0).pintar(Mat::Barro, borracha));
    // Três solas de couro coladas, nenhuma no prumo da outra.
    let camadas = [(-0.10, 0.50), (0.02, 0.50), (0.02, 0.395), (-0.025, 0.385), (-0.01, 0.375), (-0.01, 0.28), (-0.04, 0.27), (0.015, 0.26), (0.015, 0.16), (-0.08, 0.15)];
    m.somar(friso(&tras, &camadas, |_| 0.0).mat(Mat::Couro).cada(|v| v.cor = cor::hex(if v.p.y > 0.385 { 0x9A7048 } else if v.p.y > 0.27 { 0x64452F } else { 0x8A6240 })));
    // Lama seca que sobe do chão em línguas, e tom de couro que nunca é parelho.
    m.cada(|v| {
        let n = fbm3(v.p * 1.6, 3, 31);
        let lama = degrau(0.34, 0.02, v.p.y + n * 0.22);
        v.cor = (v.cor * (1.0 + 0.30 * n)).lerp(cor::hex(0x6E5A45), 0.65 * lama);
    })
}
