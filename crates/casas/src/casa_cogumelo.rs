//! Casa de cogumelo para dois.
//! Medidas: pé de 1,8 u, chapéu de 3,6 u com o topo a 4,1 u, boca do dedal a 4,7 u.
//! Materiais: cogumelo, louça dos botões, madeira pintada, metal e um tico de musgo.
//! Contam história: o batente é um bastidor de bordado, a janela de cima tem pálpebra de quem está
//! com sono e o capacho é uma etiqueta de roupa tamanho G.
//! São três irmãs, para a vila não ter casa repetida: o que muda de uma para a outra mora em `gosto`.
use crate::comum::*;
use forja::prelude::*;
use gosto::{AMEIXA, Botao, Gosto, MEL, TERRACOTA};

pub mod andares;
mod gosto;

/// Nomes das três irmãs no catálogo. Planta, luzes e pontos são iguais: dá para pôr uma no lugar da outra.
pub const CASAS_COGUMELO: [&str; 3] = [TERRACOTA.nome, MEL.nome, AMEIXA.nome];

pub fn casa_cogumelo() -> Modelo {
    erguer(&TERRACOTA)
}
pub fn casa_cogumelo_b() -> Modelo {
    erguer(&MEL)
}
pub fn casa_cogumelo_c() -> Modelo {
    erguer(&AMEIXA)
}

/// Centro da porta redonda na face do pé.
const PORTA: Vec3 = vec3(0.12, 0.98, 0.97);
const R_PORTA: f32 = 0.54;

/// As três têm o mesmo pé: quem precisa encostar nele esculpe outro igual.
fn parede_do_pe() -> Parede {
    Parede::nova(&pe())
}

fn erguer(gosto: &Gosto) -> Modelo {
    let chapeu = gosto.chapeu();
    let anexo = Aba { centro: vec3(1.60, 1.30, 0.66), giro: Quat::from_rotation_z(-0.13) * Quat::from_rotation_x(0.08), r: 0.80, alt: 0.62, bico: 0.0, sorte: 4.0, botoes: &[] };
    let pe = pe();
    let parede = Parede::nova(&pe);
    let pele = chapeu.pele(72, 22, gosto.tons);

    // Janela do pé e janela do chapéu, as duas viradas para quem olha de cima.
    let rumo = vec3(-0.86, 0.0, 0.50).normalize();
    let (pj, nj) = parede.tocar(vec3(0.0, 1.42, 0.0) + rumo * 4.0, -rumo);
    let janela_pe = janelinha(0.23, Mat::Madeira, cor::MADEIRA_CLARA, 4).girar(olhar(nj, Vec3::Y)).mover_v(pj + nj * 0.03);
    let (po, no) = chapeu.em(gosto.olho.0, gosto.olho.1);
    let palpebra = palpebra(0.27, gosto.sono).pintar(Mat::Cogumelo, cor::hex(gosto.palpebra));
    let olho = janelinha(0.27, Mat::Madeira, cor::hex(0xD2AE78), 6).mover(0.0, 0.0, 0.05).com(palpebra).girar(olhar(no, Vec3::Y)).mover_v(po);

    let (chamine, fumaca) = (gosto.chamine)(&chapeu);
    let (bolota, chama) = lanterna(&chapeu);
    let (g, v, remendo) = &gosto.remendo;
    let (p, n) = chapeu.em(*g, *v);
    let remendo = remendo.em(&Parede::nova(&pele), p + n * 2.0, -n, Vec3::Y);

    // Os números de `osso` separam o que o jogador pinta: 1 = telhado, 2 = parede, 3 = porta.
    let m = juntar([
        pe.osso(2),
        pele.osso(1),
        chapeu.lamelas(70, 0.70, cor::hex(0xE6CDA2)),
        saia(),
        juntar(gosto.botoes.iter().enumerate().map(|(k, b)| {
            let (p, n) = chapeu.em(b.g, b.v);
            botao_de_casaco(b.r, if k % 3 == 1 { 2 } else { 4 }, cor::hex(b.cor), cor::hex(b.linha), k as u64).apontar_y(n).mover_v(p + n * 0.05 * b.r)
        })),
        olho,
        remendo,
        chamine,
        bolota,
        porta_redonda(cor::hex(gosto.porta)).mover_v(PORTA),
        janela_pe,
        degraus(),
        capacho(gosto.letra).girar_y(7.0).mover(0.20, 0.0, 2.18),
        anexo.pele(30, 12, gosto.tons_anexo).osso(1),
        anexo.lamelas(34, 0.30, cor::hex(0xE0CCA6)),
        porta_do_deposito(),
        filhotes(gosto.filhotes),
        musgo(&parede, [&chapeu, &anexo], &gosto.musgo),
    ]);
    let m = Modelo::novo(gosto.nome, m)
        .ponto("porta", vec3(PORTA.x, 0.0, 2.75), 180.0)
        .ponto("fumaca", fumaca, 0.0)
        .ponto("adorno_floreira", vec3(-1.12, 0.0, 1.42), -24.0)
        .ponto("adorno_catavento", chapeu.em(42.0, 0.24).0, 20.0)
        .ponto("adorno_guirlanda", PORTA + vec3(0.0, 0.06, 0.13), 0.0)
        .ponto("adorno_correio", vec3(1.12, 0.0, 2.22), 8.0)
        .ponto("adorno_laco", chapeu.em(88.0, 0.87).0, 0.0)
        .luz(chama, cor::hex(0xFFB45A), 5.0, 2.2, 0.4)
        .luz(pj + nj * 0.3, cor::JANELA_ACESA, 3.0, 1.2, 0.0)
        .luz(po + no * 0.35, cor::JANELA_ACESA, 3.0, 1.2, 0.0)
        .ocupa(0.0, 0.0, 1.05)
        .ocupa(1.60, 0.64, 0.52)
        .ocupa(0.12, 1.35, 0.50)
        .acabar(0.32, 1.0);
    clarear_vidros(m).repartir(&["telhado", "parede", "porta"])
}

// ---------- pé ----------

/// Pé bojudo e fibroso, com o pé do depósito nascendo colado nele.
fn pe() -> Malha {
    let mut b = Barro::novo();
    let creme = cor::hex(0xDCC9A4);
    b.livre(Vec3::ZERO, 3.0, |p| {
        let r = chaves(p.y, &[(0.0, 1.02), (0.3, 0.93), (0.9, 0.90), (1.5, 0.84), (2.1, 0.75), (2.8, 0.72)]);
        let q = vec2(p.x - chaves(p.y, &[(0.0, 0.0), (1.2, -0.04), (2.6, 0.03)]), p.z);
        let a = q.y.atan2(q.x);
        // Fibras em pé, mais fundas perto do chão, e raízes que abrem embaixo.
        let fibra = (a * 13.0 + ruido3(vec3(q.x, p.y * 0.5, q.y) * 1.8, 3) * 2.4).sin().abs() - 0.6;
        let raiz = 0.10 * degrau(0.55, 0.0, p.y) * (a * 5.0 + 0.6).cos();
        (q.length() - r - raiz + fibra * mistura(0.026, 0.045, degrau(1.2, 0.0, p.y))).max(-0.12 - p.y).max(p.y - 2.75)
    })
    .cor(creme);
    b.pastilha(PORTA - Vec3::Z * 0.36, R_PORTA + 0.15, 0.68, 0.05).graus(90.0, 0.0, 0.0).fundir(0.10);
    let anexo = cor::hex(0xD3BE97);
    b.toco(vec3(1.60, -0.05, 0.66), vec3(1.57, 1.45, 0.64), 0.47, 0.35).fundir(0.16).cor(anexo);
    b.toco(vec3(1.05, 0.12, 0.30), vec3(1.35, 0.20, 0.50), 0.32, 0.30).fundir(0.22);
    b.pastilha(vec3(1.60, 0.60, 0.92), 0.34, 0.50, 0.04).graus(90.0, 0.0, 0.0).fundir(0.06);
    b.livre(Vec3::ZERO, 6.0, |p| p.y + 0.10).cavar();
    b.amassar(0.030, 1.3, 7);
    b.esculpir(0.052).simplificar(6_500, 0.008).mat(Mat::Barro).cada(|v| {
        let n = fbm3(v.p * 1.5, 3, 5);
        let sulco = (-b.distancia(v.p + v.n * 0.07) / 0.07 + 1.0).clamp(0.0, 1.0);
        let sujo = degrau(0.70, 0.0, v.p.y + n * 0.55);
        let limo = degrau(1.5, 0.1, v.p.y + n * 0.6) * degrau(0.0, -0.8, v.n.z);
        let veio = ruido3(v.p * vec3(5.0, 0.7, 5.0), 12);
        v.cor = (v.cor * (1.0 + 0.16 * n + 0.14 * veio) * (1.0 - 0.60 * sulco)).lerp(cor::hex(0x4E3826), 0.86 * sujo).lerp(cor::hex(0x6F7844), 0.50 * limo);
    })
}

/// Anel franzido do cogumelo, que aqui serve de toldo para a porta.
fn saia() -> Malha {
    let perfil = [(0.70, 2.20), (0.90, 2.17), (1.08, 2.06), (1.16, 1.93), (1.14, 1.90), (1.02, 2.02), (0.74, 2.10)];
    let n = perfil.len() - 1;
    superficie(54, n, |u, v| {
        let a = u * TAU;
        let i = ((v * n as f32) as usize).min(n - 1);
        let f = v * n as f32 - i as f32;
        let (r, y) = (mistura(perfil[i].0, perfil[i + 1].0, f), mistura(perfil[i].1, perfil[i + 1].1, f));
        let solta = degrau(0.75, 1.15, r);
        let franzido = solta * (0.05 * (a * 9.0 + (a * 2.0).sin()).sin() + 0.03 * (a * 4.0 + 1.0).sin());
        let (s, c) = a.sin_cos();
        vec3(c * (r + franzido), y + franzido * 0.6 + 0.05 * solta * (a * 3.0).cos(), s * (r + franzido))
    })
    .normais(60.0)
    .pintar(Mat::Barro, cor::hex(0xE0C290))
    .tingir(|v| Vec3::splat(0.84 + 0.20 * v.n.y + 0.14 * (v.p.z.atan2(v.p.x) * 31.0).sin()))
}

// ---------- chapéu ----------

/// Chapéu de cogumelo: molde de raio 1 e altura 1 levado ao lugar com a beira ondulada.
struct Aba {
    centro: Vec3,
    giro: Quat,
    r: f32,
    alt: f32,
    bico: f32,
    sorte: f32,
    botoes: &'static [Botao],
}

impl Aba {
    fn por(&self, g: f32, r: f32, y: f32) -> Vec3 {
        let a = g.to_radians();
        let onda = r * r * (0.030 * (a * 3.0 + self.sorte).sin() + 0.018 * (a * 5.0 + self.sorte * 2.0).sin());
        let r = r * (1.0 + 0.03 * (a * 2.0 + self.sorte).sin());
        self.centro + self.giro * vec3(a.cos() * r * self.r, y * self.alt + onda * self.r, a.sin() * r * self.r)
    }
    fn liso(&self, g: f32, v: f32) -> Vec3 {
        let r = chaves(v, &[(0.0, 0.0), (0.2, 0.31), (0.4, 0.58), (0.6, 0.80), (0.8, 0.95), (0.93, 1.0), (1.0, 0.965)]);
        let y = chaves(v, &[(0.0, 1.0), (0.2, 0.96), (0.4, 0.825), (0.6, 0.60), (0.8, 0.29), (0.93, 0.07), (1.0, -0.02)]);
        // O bico sobe no meio e tomba para um lado, como ponta de gorro.
        let bico = (1.0 - r / 0.42).max(0.0).powi(2);
        self.por(g, r, y + self.bico * bico) + self.giro * vec3(0.9, 0.0, 0.6) * self.bico * bico * bico
    }
    /// Ponto e normal na pele. O fio puxado afunda o chapéu embaixo de cada botão.
    fn em(&self, g: f32, v: f32) -> (Vec3, Vec3) {
        let v0 = v.clamp(0.02, 0.98);
        let n = (self.liso(g + 1.5, v0) - self.liso(g - 1.5, v0)).cross(self.liso(g, v0 + 0.015) - self.liso(g, v0 - 0.015)).normalize_or(self.giro * Vec3::Y);
        let p = self.liso(g, v);
        let fundo: f32 = self.botoes.iter().map(|b| (p.distance(self.liso(b.g, b.v)) / b.r, b.r)).map(|(d, r)| 0.24 * r * (-d * d * 0.8).exp()).sum();
        (p - n * fundo, n)
    }
    /// `tons` = cor do topo, do meio e da beira.
    fn pele(&self, nu: usize, nv: usize, tons: [u32; 3]) -> Malha {
        let [topo, meio, beira] = tons.map(cor::hex);
        let eixo = self.giro * Vec3::Y;
        let base = self.centro;
        let alt = self.alt;
        superficie(nu, nv, |u, v| self.em(u * 360.0, v).0)
            .normais(80.0)
            .mat(Mat::Cogumelo)
            .triplanar()
            .cada(|v| {
                let h = (v.p - base).dot(eixo) / alt + 0.10 * fbm3(v.p * 1.4, 3, 8);
                let c = if h > 0.5 { meio.lerp(topo, degrau(0.5, 0.95, h)) } else { beira.lerp(meio, degrau(0.02, 0.45, h)) };
                // Riscos finos que descem do topo para a beira, como na pele de um cogumelo de verdade.
                let q = v.p - base;
                let risco = ruido3(vec3(q.x, 0.0, q.z).normalize_or(Vec3::X) * 9.0, 15) * degrau(0.95, 0.45, h);
                v.cor = c * (1.0 + 0.14 * ruido3(v.p * 2.6, 3) + 0.17 * risco);
            })
    }
    /// Saia de lamelas embaixo do chapéu, da beira até o pé de raio `r_pe`.
    fn lamelas(&self, n: usize, r_pe: f32, c: Vec3) -> Malha {
        superficie(n * 2, 4, |u, v| {
            let k = (u * (n * 2) as f32).round() as usize;
            let r = mistura(r_pe / self.r, 0.965, v);
            let barriga = 0.17 * (1.0 - v) - 0.03 * (v * PI).sin();
            // Uma coluna desce e a vizinha some na sombra; na beira as duas morrem na pele do chapéu.
            let dobra = if k.is_multiple_of(2) { -0.055 } else { 0.03 } * (v * PI).sin().max(0.0).powf(0.5);
            self.por(-u * 360.0, r, barriga + dobra - 0.02)
        })
        .normais(25.0)
        .pintar(Mat::Barba, c)
        .trocar_uv()
        .tingir(|v| Vec3::splat(0.78 - 0.30 * v.n.y))
    }
}

/// Botão de casaco com beira alta, fundo raso e fio passado nos furos. Olha para +Y.
fn botao_de_casaco(r: f32, furos: usize, c: Vec3, linha: Vec3, semente: u64) -> Malha {
    let mut d = Dado::novo(semente + 90);
    let p = [(1.0, -0.05), (1.02, 0.08), (0.94, 0.17), (0.84, 0.165), (0.74, 0.085), (0.0, 0.075)].map(|(x, y)| vec2(x, y) * r);
    let mut m = torno(&p, 22, 65.0).pintar(Mat::Louca, c);
    let gira = d.f() * TAU;
    let furo = |k: usize| {
        let q = Vec2::from_angle(gira + TAU * k as f32 / furos as f32) * 0.25 * r;
        vec3(q.x, 0.085 * r, q.y)
    };
    for k in 0..furos {
        m.somar(rodela(r * 0.105, 7).girar_x(-90.0).mover_v(furo(k)).pintar(Mat::Barro, cor::hex(0x3A2E28)));
    }
    let fio = |a: Vec3, b: Vec3, alto: f32| {
        let s = Vec3::Y * r;
        tubo(&[a - s * 0.03, a.lerp(b, 0.2) + s * alto, a.lerp(b, 0.8) + s * alto, b - s * 0.03], |_| r * 0.075, 4, Ponta::Aberta).pintar(Mat::Corda, linha)
    };
    m.somar(fio(furo(0), furo(furos / 2), 0.08));
    if furos == 4 {
        m.somar(fio(furo(1), furo(3), 0.13));
    }
    m
}

/// Pálpebra caída por cima da janela redonda de raio `r`, no plano XY olhando para +Z. `sono` diz quanto
/// ela desce sobre o vidro, em raios.
fn palpebra(r: f32, sono: f32) -> Malha {
    superficie(18, 5, |u, v| {
        let a = mistura(-1.9, 1.9, u);
        let w = (a * 0.80).cos().max(0.0);
        let l = [(r * 1.02, 0.13 * w + 0.02), (r * 1.06, 0.21 * w + 0.03), (r * 1.30, 0.23 * w + 0.02), (r * 1.62, 0.16 * w - 0.02), (r * 1.95, 0.02 * w - 0.06), (r * 2.2, -0.20)];
        let i = ((v * 5.0) as usize).min(4);
        let (q, z) = (mistura(l[i].0, l[i + 1].0, v * 5.0 - i as f32), mistura(l[i].1, l[i + 1].1, v * 5.0 - i as f32));
        // A borda de baixo desce sobre o vidro; os cantos mergulham na pele do chapéu.
        let desce = if v < 0.25 { sono * r * w } else { 0.0 };
        vec3(a.sin() * q, a.cos() * q - desce, z - 0.20 * (1.0 - w).powi(2))
    })
    .normais(70.0)
    .triplanar()
}

/// Bolota oca pendurada na beira do chapéu por um alfinete torto. Devolve também a chama.
fn lanterna(c: &Aba) -> (Malha, Vec3) {
    let beira = c.liso(158.0, 0.95);
    let fora = (beira - c.centro).with_y(0.0).normalize();
    let p = beira + fora * 0.05 - Vec3::Y * 0.10;
    let alfinete = tubo(&curva(&[beira - fora * 0.12 + Vec3::Y * 0.02, beira + fora * 0.04 + Vec3::Y * 0.02, p - Vec3::Y * 0.03, p - fora * 0.07 - Vec3::Y * 0.03], 9), |_| 0.018, 5, Ponta::Redonda).pintar(Mat::Metal, cor::LATA);
    let fio = tubo(&[Vec3::Y * 0.02, -Vec3::Y * 0.28], |_| 0.018, 5, Ponta::Aberta).pintar(Mat::Corda, cor::LINHO);
    let perfil = |l: &[(f32, f32)]| l.iter().map(|&(x, y)| vec2(x, y)).collect::<Vec<_>>();
    let fruto = torno(&perfil(&[(0.0, -0.86), (0.022, -0.83), (0.045, -0.80), (0.12, -0.72), (0.165, -0.58), (0.165, -0.44)]), 14, 70.0).pintar(Mat::Cera, cor::hex(0xF2B45C)).brilhar(1.0);
    let cupula = torno(&perfil(&[(0.13, -0.47), (0.195, -0.475), (0.205, -0.43), (0.165, -0.34), (0.08, -0.285), (0.0, -0.27)]), 14, 50.0).tremer(0.012, 9.0, 3).pintar(Mat::Casca, cor::hex(0x8A6A48));
    let corpo = juntar([fio, fruto, cupula]).girar_z(4.0).vento(|p| -p.y * 0.35).mover_v(p);
    (alfinete.com(corpo), p - Vec3::Y * 0.62)
}

// ---------- entrada ----------

/// Porta redonda de tábuas num bastidor de bordado, com uma moeda de cobre no lugar da maçaneta.
fn porta_redonda(tinta: Vec3) -> Malha {
    let mut d = Dado::novo(12);
    let r = R_PORTA;
    let arco = |x: f32| (r * r - x * x).max(0.0).sqrt();
    let corte = [-1.0, -0.62, -0.18, 0.24, 0.64, 1.0].map(|x: f32| x * r * 0.995);
    let mut m = Malha::nova();
    for w in corte.windows(2) {
        let (a, b) = (w[0] + 0.007, w[1] - 0.007);
        let xs: Vec<f32> = (0..=3).map(|k| mistura(a, b, k as f32 / 3.0)).collect();
        let p: Vec<Vec2> = xs.iter().map(|&x| vec2(x, -arco(x))).chain(xs.iter().rev().map(|&x| vec2(x, arco(x)))).collect();
        m.somar(chapa(&p, &[], 0.09, 0.0118).trocar_uv().escala_uv(2.2, 2.2).deslocar_uv(d.f() * 9.0, d.f() * 9.0).mover(0.0, 0.0, d.mm(0.012)).pintar(Mat::MadeiraPintada, cor::variar(tinta, &mut d, 0.14)));
    }
    let mut m = so_a_tinta(escurecer_frestas(m), 3);
    // Dobradiças de ferro com a ponta batida em folha.
    for y in [-0.24, 0.24] {
        let tira = [vec2(-0.50, -0.04), vec2(-0.02, -0.03), vec2(0.06, -0.06), vec2(0.15, 0.0), vec2(0.06, 0.06), vec2(-0.02, 0.03), vec2(-0.50, 0.04)];
        m.somar(chapa(&tira, &[], 0.035, 0.0118).girar_z(d.mm(3.0)).mover(0.0, y, 0.058).pintar(Mat::Ferrugem, cor::FERRO));
        for x in [-0.36, -0.12] {
            m.somar(prego(0.024).girar_x(90.0).mover(x, y, 0.08));
        }
    }
    let moeda = torno(&[vec2(0.165, 0.0), vec2(0.17, 0.045), vec2(0.145, 0.05), vec2(0.135, 0.035), vec2(0.0, 0.035)], 20, 40.0).com(rosca(0.075, 0.012, 14, 4).mover(0.0, 0.036, 0.0)).pintar(Mat::Metal, cor::hex(0xB8683C));
    m.somar(moeda.girar_x(90.0).mover(0.30, -0.03, 0.05));
    // Bastidor: dois aros de madeira e o parafuso de latão em cima.
    let aro = |r: f32, l: f32, z: f32, c: u32| {
        let p = [(-l, -0.10), (l, -0.10), (l, 0.10), (-l, 0.10), (-l, -0.10)];
        superficie(44, 4, move |u, v| {
            let (a, i) = (-u * TAU, ((v * 4.0) as usize).min(3));
            let (q, h) = (mistura(p[i].0, p[i + 1].0, v * 4.0 - i as f32), mistura(p[i].1, p[i + 1].1, v * 4.0 - i as f32));
            vec3(a.sin() * (r + q), a.cos() * (r + q), z + h)
        })
        .normais(40.0)
        .pintar(Mat::Madeira, cor::hex(c))
    };
    m.somar(aro(r + 0.035, 0.030, 0.0, 0xB98E5C));
    m.somar(aro(r + 0.105, 0.034, 0.015, 0xD0A86F));
    let latao = |m: Malha| m.pintar(Mat::Metal, cor::LATAO);
    let topo = r + 0.18;
    m.somar(latao(caixa(0.05, 0.13, 0.13, 0.0118).mover(-0.055, topo, 0.02)).com(latao(caixa(0.05, 0.13, 0.13, 0.0118).mover(0.055, topo, 0.02))));
    m.somar(latao(capsula(vec3(-0.17, topo + 0.01, 0.02), vec3(0.14, topo + 0.01, 0.02), 0.024, 6)).com(latao(caixa(0.035, 0.12, 0.05, 0.0118).mover(0.17, topo + 0.01, 0.02))));
    m
}

/// Bolacha de tora com casca na volta. Assenta em y = 0.
fn bolacha(r: f32, h: f32, semente: u32) -> Malha {
    const LADOS: usize = 18;
    let torto = move |a: f32| r * (1.0 + 0.09 * ruido3(vec3(a.cos() * 1.5, a.sin() * 1.5, 0.0), semente));
    let perfil = [(0.93, h), (0.99, h - 0.035), (1.02, h * 0.45), (1.0, -0.05)];
    let casca = superficie(LADOS, 3, |u, v| {
        let a = u * TAU;
        let (x, y) = perfil[(v * 3.0).round() as usize];
        vec3(a.cos(), 0.0, a.sin()) * torto(a) * x + Vec3::Y * y
    })
    .normais(50.0)
    .trocar_uv()
    .pintar(Mat::Casca, cor::hex(0x745A43));
    let topo = rodela(1.0, LADOS).girar_x(-90.0).deformar(|p| vec3(p.x, 0.0, p.z) * torto(p.z.atan2(p.x)) * 0.935 + Vec3::Y * (h + p.y * r)).pintar(Mat::Corte, cor::hex(0xC9A376));
    casca.com(topo)
}

fn degraus() -> Malha {
    let alta = bolacha(0.46, 0.36, 3).girar_y(40.0).mover(PORTA.x - 0.05, 0.0, 1.27);
    let baixa = bolacha(0.40, 0.18, 8).girar_y(-70.0).girar_x(1.5).mover(PORTA.x + 0.12, 0.0, 1.68);
    alta.com(baixa)
}

/// Capacho: etiqueta de roupa costurada nas pontas, com a letra do tamanho.
fn capacho(letra: &[(f32, f32)]) -> Malha {
    let onda = |x: f32, z: f32| 0.018 * (x * 5.0 + z * 2.0).sin() + 0.05 * degrau(0.36, 0.50, x);
    let pano = caixa(1.04, 0.045, 0.56, 0.0118).refinar(0.2).deformar(|p| p + Vec3::Y * (0.035 + onda(p.x, p.z))).pintar(Mat::Linho, cor::hex(0xE6DCC4));
    let linha = |x: f32| -> Trilho { (0..=6).map(|k| -0.24 + 0.08 * k as f32).map(|z| (vec3(x, 0.058 + onda(x, z), z), Vec3::Y)).collect() };
    let vermelho = cor::FELTRO_VERMELHO;
    // Um pouco para a frente do meio: o degrau cobre a beira de trás.
    let risco: Vec<Vec3> = letra.iter().map(|&(x, z)| (x, z + 0.06)).map(|(x, z)| vec3(x, 0.068 + onda(x, z), z)).collect();
    let bordado = tubo(&curva(&risco, 22), |_| 0.028, 5, Ponta::Redonda).pintar(Mat::Corda, vermelho);
    juntar([pano, pesponto(&linha(-0.44), 0.16, 0.022, vermelho, 1), pesponto(&linha(0.42), 0.16, 0.022, vermelho, 2), bordado])
}

// ---------- em volta ----------

/// Portinha do depósito com uma vassoura de palito encostada.
fn porta_do_deposito() -> Malha {
    let mut d = Dado::novo(31);
    let (r, alt) = (0.23, 0.72);
    let topo = |x: f32| alt - r + (r * r - x * x).max(0.0).sqrt();
    let mut m = Malha::nova();
    for w in [-r, -0.07, 0.08, r].windows(2) {
        let (a, b) = (w[0] + 0.006, w[1] - 0.006);
        let p = [vec2(a, 0.0), vec2(b, 0.0), vec2(b, topo(b)), vec2((a + b) * 0.5, topo((a + b) * 0.5)), vec2(a, topo(a))];
        m.somar(chapa(&p, &[], 0.07, 0.0118).trocar_uv().deslocar_uv(d.f() * 9.0, d.f() * 9.0).pintar(Mat::Madeira, cor::variar(cor::hex(0x8C6A4A), &mut d, 0.16)));
    }
    let mut m = escurecer_frestas(m);
    m.somar(caixa(0.42, 0.075, 0.04, 0.0118).girar_z(-14.0).mover(0.0, 0.32, 0.05).pintar(Mat::Madeira, cor::hex(0xA98258)));
    m.somar(rosca(0.045, 0.012, 10, 4).girar_x(84.0).mover(0.13, 0.42, 0.05).pintar(Mat::Ferrugem, cor::FERRO));
    let m = m.mover(1.60, 0.24, 1.17);
    let cabo = tubo(&[vec3(0.0, 0.16, 0.0), vec3(0.02, 0.6, 0.0), vec3(0.0, 1.12, 0.0)], |_| 0.028, 6, Ponta::Redonda).pintar(Mat::Madeira, cor::hex(0xD9BC88));
    let cerdas = torno(&[vec2(0.14, -0.02), vec2(0.13, 0.05), vec2(0.075, 0.20), vec2(0.03, 0.27)], 9, 60.0).escalar(1.0, 1.0, 0.6).pintar(Mat::Barba, cor::hex(0xC9A05A));
    let vassoura = juntar([cabo, cerdas, amarrado(0.055, 1, 0.022, 3).mover(0.0, 0.215, 0.0)]).girar_x(-14.0).girar_z(-9.0).mover(2.02, 0.0, 1.22);
    m.com(vassoura)
}

/// Dois filhotes de cogumelo no pé da casa.
fn filhotes(cores: [u32; 2]) -> Malha {
    let um = |alt: f32, r: f32, c: u32| {
        let p = |l: &[(f32, f32)]| l.iter().map(|&(x, y)| vec2(x * r, y * alt)).collect::<Vec<_>>();
        let pe = torno(&p(&[(0.42, -0.10), (0.36, 0.25), (0.30, 0.75)]), 9, 60.0).pintar(Mat::Cogumelo, cor::hex(0xDCC9A4));
        let aba = torno(&p(&[(0.28, 0.66), (0.92, 0.58), (1.0, 0.64), (0.86, 0.82), (0.50, 0.97), (0.0, 1.02)]), 18, 60.0).pintar(Mat::Cogumelo, cor::hex(c)).tingir(|v| if v.n.y < -0.5 { vec3(1.1, 1.4, 1.6) } else { Vec3::ONE });
        pe.com(aba)
    };
    juntar([um(0.62, 0.27, cores[0]).girar_z(9.0).mover(-1.05, 0.0, 0.62), um(0.40, 0.19, cores[1]).girar_z(-7.0).girar_x(8.0).mover(-1.28, 0.0, 0.34)])
}

/// Musgo no pé, do lado da sombra e no canto dos filhotes, e umas almofadas nas costas dos chapéus.
fn musgo(parede: &Parede, chapeus: [&Aba; 2], manchas: &[(f32, f32, f32, usize)]) -> Malha {
    let mut d = Dado::novo(17);
    let mut m = Malha::nova();
    for k in 0..12 {
        let g = if k < 8 { d.entre(185.0, 335.0) } else { d.entre(118.0, 172.0) };
        let e = vec3(g.to_radians().cos(), 0.0, g.to_radians().sin());
        let y = if k < 8 { d.entre(0.02, 0.40) } else { 0.05 };
        let (p, n) = parede.tocar(e * 4.0 + Vec3::Y * y, -e);
        m.somar(tufo(d.entre(0.10, 0.22), d.f()).apontar_y((n + Vec3::Y).normalize()).mover_v(p));
    }
    // Nas costas, tufos encavalados: mancha de musgo não sai redonda.
    for &(g, v, r, qual) in manchas {
        let (p, n) = chapeus[qual].em(g, v);
        for k in 0..6 {
            let anda = d.vec3(r * 0.95).reject_from(n) * if k == 0 { 0.0 } else { 1.0 };
            m.somar(tufo(r * d.entre(0.50, 0.85), d.f()).escalar(1.0, 0.5, 1.0).apontar_y(n).mover_v(p + anda - n * 0.02));
        }
    }
    m
}
