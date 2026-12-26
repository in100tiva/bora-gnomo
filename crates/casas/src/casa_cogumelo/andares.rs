//! O que a casa-cogumelo ganha: os andares que brotam do chapéu a cada melhoria e os enfeites que seguem a volta dela.
use super::*;

/// Onde cada andar brota no chapéu: ângulo, descida, altura do pé e raio do chapéu dele. O primeiro fica na frente, à esquerda; o segundo,
/// atrás, à direita. Entre eles sobra a chaminé.
const BROTO: [(f32, f32, f32, f32); 2] = [(152.0, 0.33, 0.66, 0.80), (354.0, 0.45, 0.66, 0.64)];

const BOTOES: [&[Botao]; 2] = [
    &[Botao { g: 30.0, v: 0.52, r: 0.15, cor: 0xE3D6B8, linha: 0xB5342B }, Botao { g: 190.0, v: 0.50, r: 0.17, cor: 0x3F6E74, linha: 0xEADFC4 }, Botao { g: 285.0, v: 0.55, r: 0.15, cor: 0xC99A3E, linha: 0x6B432A }],
    &[Botao { g: 60.0, v: 0.55, r: 0.13, cor: 0xC99A3E, linha: 0x6B432A }, Botao { g: 180.0, v: 0.45, r: 0.12, cor: 0xE3D6B8, linha: 0x3C628C }, Botao { g: 310.0, v: 0.55, r: 0.14, cor: 0xE3D6B8, linha: 0xB5342B }],
];

/// Um cogumelo menor em cima do chapéu, com janela e quarto para mais um. `qual`: 0 = a primeira melhoria, 1 = a segunda.
fn andar(gosto: &Gosto, nome: &'static str, qual: usize) -> Modelo {
    let casa = gosto.chapeu();
    let (g, v, alto, r) = BROTO[qual];
    let (p, _) = casa.em(g, v);
    let fora = (p - casa.centro).with_y(0.0).normalize_or(Vec3::X);
    let topo = p + Vec3::Y * alto + fora * 0.10;
    let aba = Aba { centro: topo, giro: Quat::from_axis_angle(Vec3::Y.cross(fora), 0.16), r, alt: r * 0.88, bico: 0.0, sorte: gosto.sorte + 3.0 + qual as f32, botoes: BOTOES[qual] };
    let grosso = r * 0.52;
    let talo = tubo(&curva(&[p - Vec3::Y * 0.42, p + Vec3::Y * alto * 0.35, topo + Vec3::Y * 0.10], 9), |t| grosso * (1.12 - 0.30 * t + 0.10 * (t * 9.0).sin() * (1.0 - t)), 18, Ponta::Aberta)
        .pintar(Mat::Barro, cor::hex(0xDCC9A4))
        .triplanar()
        .tingir(|v| Vec3::splat(1.0 + 0.16 * ruido3(v.p * vec3(5.0, 0.7, 5.0), 12)));
    let tons = if qual == 0 { gosto.tons_anexo } else { gosto.tons };
    let olho = |g: f32, r: f32| {
        let (po, no) = aba.em(g, 0.60);
        let janela = janelinha(r, Mat::Madeira, cor::hex(0xD2AE78), 6 + qual as u64).mover(0.0, 0.0, 0.03);
        let tampa = palpebra(r, 0.18).pintar(Mat::Cogumelo, cor::hex(tons[1]) * 0.86);
        (janela.com(tampa).girar(olhar(no, Vec3::Y)).mover_v(po), po + no * 0.3)
    };
    let (janela, luz) = olho(if qual == 0 { 98.0 } else { 74.0 }, if qual == 0 { 0.20 } else { 0.17 });
    let mut d = Dado::novo(40 + qual as u64);
    // Musgo na junta: o broto nasceu ali, não foi colado.
    let junta = juntar((0..7).map(|k| {
        let a = TAU * (k as f32 + d.mm(0.3)) / 7.0;
        let q = p + vec3(a.cos(), 0.0, a.sin()) * grosso * 1.12;
        let (s, n) = casa.em((q.z - casa.centro.z).atan2(q.x - casa.centro.x).to_degrees(), perto(&casa, q));
        tufo(d.entre(0.08, 0.15), d.f()).escalar(1.0, 0.7, 1.0).apontar_y(n).mover_v(s)
    }));
    let mut m = juntar([talo.osso(2), aba.pele(34, 13, tons).osso(1), aba.lamelas(36, grosso * 0.92, cor::hex(0xE0CCA6)), janela, junta]);
    if qual == 1 {
        m.somar(bandeira(aba.em(0.0, 0.02).0));
    }
    clarear_vidros(Modelo::novo(nome, m).luz(luz, cor::JANELA_ACESA, 2.6, 1.1, 0.0).acabar(0.32, 0.8)).repartir(&["telhado", "parede"])
}

/// Descida no chapéu que fica embaixo de `q`, por busca simples.
fn perto(c: &Aba, q: Vec3) -> f32 {
    let r = (q - c.centro).with_y(0.0).length();
    (0..=50).map(|k| k as f32 / 50.0 * 0.92).min_by(|a, b| {
        let f = |v: f32| ((c.liso(0.0, v) - c.centro).with_y(0.0).length() - r).abs();
        f(*a).total_cmp(&f(*b))
    }).unwrap_or(0.3)
}

/// Fósforo fincado no topo com uma bandeirola de feltro, que balança.
fn bandeira(p: Vec3) -> Malha {
    let pau = fosforo(p - Vec3::Y * 0.12, p + vec3(0.04, 0.78, 0.0), false);
    let pano = superficie(8, 3, |u, v| vec3(0.05 + 0.44 * u, 0.70 - 0.13 * u - 0.26 * v * (1.0 - u * 0.96), 0.045 * (u * 7.0).sin() * u)).dois_lados().pintar(Mat::Feltro, cor::FELTRO_VERMELHO).mover_v(p).vento(|q| (q.x - p.x) * 1.2);
    pau.com(pano)
}

/// Ponto na beira do chapéu, por baixo, onde cabe um prego.
fn beira(c: &Aba, g: f32) -> Vec3 {
    let p = c.liso(g, 0.965);
    p + (p - c.centro).with_y(0.0).normalize_or(Vec3::X) * 0.03 - Vec3::Y * 0.03
}

fn lanternas(gosto: &Gosto, nome: &'static str) -> Modelo {
    let c = gosto.chapeu();
    let pregos: Vec<Vec3> = [-14.0, 12.0, 38.0, 64.0, 90.0, 116.0, 142.0].map(|g| beira(&c, g)).to_vec();
    let m = Modelo::novo(nome, varal_de(&pregos, 0.13, 1, |k| lanterninha(k as u64)));
    luzes_do_varal(m, &pregos).acabar(0.3, 0.4)
}

fn bandeirinhas(gosto: &Gosto, nome: &'static str) -> Modelo {
    let c = gosto.chapeu();
    let mut m = Malha::nova();
    for (g, pe) in [(152.0, vec3(-2.02, 0.0, 1.95)), (24.0, vec3(2.34, 0.0, 1.98))] {
        let topo = pe + vec3(0.0, 1.62, 0.0);
        m.somar(fosforo(pe - Vec3::Y * 0.10, topo + Vec3::Y * 0.06, false));
        m.somar(varal_de(&[beira(&c, g), topo], 0.22, 6, bandeirola));
    }
    Modelo::novo(nome, m).acabar(0.3, 0.3)
}

fn trepadeira(gosto: &Gosto, nome: &'static str) -> Modelo {
    let c = gosto.chapeu();
    let pe = parede_do_pe();
    let sobe = |g0: f32, g1: f32, ate: f32| {
        // Do chão pela parede, passa por baixo da beira e segue pelo chapéu.
        let mut l: Vec<(Vec3, Vec3)> = (0..=9).map(|k| k as f32 / 9.0).map(|t| (mistura(g0, g1, t * 0.5).to_radians(), 0.04 + 1.95 * t)).map(|(a, y)| {
            let e = vec3(a.cos(), 0.0, a.sin());
            pe.tocar(e * 4.0 + Vec3::Y * y, -e)
        }).collect();
        let b = beira(&c, mistura(g0, g1, 0.55));
        l.push((b - Vec3::Y * 0.05, (b - c.centro).with_y(0.0).normalize_or(Vec3::X)));
        l.extend((0..=9).map(|k| k as f32 / 9.0).map(|t| c.em(mistura(g0, g1, 0.55 + 0.45 * t), mistura(0.93, ate, t))));
        l
    };
    let m = juntar([cipo(&sobe(131.0, 158.0, 0.44), cor::hex(0xD98AA0), 5), cipo(&sobe(186.0, 172.0, 0.60), cor::hex(0xE9E1F0), 9), cipo(&sobe(332.0, 12.0, 0.62), cor::hex(0xD98AA0), 14)]);
    Modelo::novo(nome, m).acabar(0.4, 0.3)
}

macro_rules! irmas {
    ($($faz:ident($($extra:expr),*): $a:ident $na:literal, $b:ident $nb:literal, $c:ident $nc:literal;)*) => {
        $(pub fn $a() -> Modelo { $faz(&TERRACOTA, $na $(, $extra)*) }
          pub fn $b() -> Modelo { $faz(&MEL, $nb $(, $extra)*) }
          pub fn $c() -> Modelo { $faz(&AMEIXA, $nc $(, $extra)*) })*
    };
}
irmas! {
    andar(0): casa_n2 "casa_n2", casa_n2_b "casa_n2_b", casa_n2_c "casa_n2_c";
    andar(1): casa_n3 "casa_n3", casa_n3_b "casa_n3_b", casa_n3_c "casa_n3_c";
    lanternas(): lanternas_a "adorno_lanternas_casa_cogumelo", lanternas_b "adorno_lanternas_casa_cogumelo_b", lanternas_c "adorno_lanternas_casa_cogumelo_c";
    bandeirinhas(): bandeirinhas_a "adorno_bandeirinhas_casa_cogumelo", bandeirinhas_b "adorno_bandeirinhas_casa_cogumelo_b", bandeirinhas_c "adorno_bandeirinhas_casa_cogumelo_c";
    trepadeira(): trepadeira_a "adorno_trepadeira_casa_cogumelo", trepadeira_b "adorno_trepadeira_casa_cogumelo_b", trepadeira_c "adorno_trepadeira_casa_cogumelo_c";
}
