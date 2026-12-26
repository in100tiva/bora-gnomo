//! A vila sem os moradores: chão, água, mato, árvores, casas e as peças que se mexem sozinhas.
use crate::acervo::{Acervo, Luz, Peca};
use crate::atores::{self, QPS};
use crate::mao::{Objeto, Previa, na_caixa};
use crate::montagem::{self, montar};
use forja::cor;
use forja::ruido::{Dado, degrau, fbm2};
use glam::{Affine3A, IVec2, Quat, Vec2, Vec3, ivec2, vec2, vec3, vec4};
use motor::{Camera, Cena, Corpo, Id, Lampada, Marca, Motor, Planta, Terreno};
use rayon::prelude::*;
use simula::mapa::{AGUA, COMECO, LADO, MARGEM};
use simula::{Adorno, Cara, Coisa, Evento, Fazer, Lugar, Mapa, Mundo, Tipo, Trama};
use std::collections::HashMap;
use std::f32::consts::TAU;

/// Pontos por lado da grade de alturas e da máscara do chão.
const N: u32 = 321;
const M: u32 = 1024;
/// Até onde nasce mato; dali em diante a neblina e as árvores tapam.
const MATO: f32 = 34.0;
/// A sombra pintada mais escura que o chão recebe, de 0 a 255: debaixo da casa é penumbra, não buraco.
const PENUMBRA: f32 = 84.0;
/// Segundos entre uma acertada do chão e outra, com o pincel passando.
const CADA: f32 = 1.0 / 12.0;

/// Quanto a tampa do barril sobe para quem está dentro espiar, de 0 a 1. Antes disso o barril treme.
pub fn espia(t: f32) -> f32 {
    let c = t % CICLO;
    degrau(2.0, 2.2, c) * (1.0 - degrau(3.6, 3.75, c))
}
const CICLO: f32 = 4.2;
/// Quanto some a casa na frente de quem interessa. Na frente da estaca some inteira.
const VIDRO: f32 = 0.6;

/// Em pé no chão, virado para `giro` graus.
pub fn onde(p: Vec3, giro: f32, escala: f32) -> Affine3A {
    Affine3A::from_scale_rotation_translation(Vec3::splat(escala), Quat::from_rotation_y(giro.to_radians()), p)
}

/// Luz de um modelo já no mundo, com o tremor de fogo de cada uma.
pub fn lampada(l: &Luz, m: &Affine3A, forca: f32, t: f32) -> Lampada {
    let p = m.transform_point3(l.p);
    let f = p.x * 3.1 + p.z * 1.7;
    let treme = 1.0 - l.tremula * (0.16 + 0.12 * (t * 9.0 + f).sin() + 0.09 * (t * 23.0 + f * 2.0).sin());
    Lampada { p, cor: l.cor * forca * treme, raio: l.raio * (0.94 + 0.06 * treme) }
}

struct Fixo {
    corpo: Corpo,
    nome: &'static str,
    p: Vec2,
    giro: f32,
    escala: f32,
    raio: f32,
    /// Raio do que sai da frente da câmera: a copa da árvore, a raiz, o tronco caído. Zero para o resto.
    copa: f32,
    alta: bool,
}

impl Fixo {
    /// Está entre a câmera e o que se olha? E algum pedaço aparece na tela, de `aspecto` = largura sobre altura? A árvore
    /// que tapa sai da frente; as dos lados ficam e fazem moldura. Raiz e tronco caído são baixos: só tapam quando a
    /// câmera encosta neles.
    fn vista(&self, c: &Camera, aspecto: f32) -> (bool, bool) {
        let (olho, alvo) = (vec2(c.olho.x, c.olho.z), vec2(c.alvo.x, c.alvo.z));
        let (frente, longe) = ((alvo - olho).normalize_or(Vec2::Y), olho.distance(alvo));
        let d = self.p - olho;
        let (fundo, lado) = (d.dot(frente), d.perp_dot(frente).abs());
        let meia_tela = (c.fov.to_radians() * 0.5).tan() * 1.78 * fundo.max(0.0);
        // Colado na câmera, o tronco e as raízes ocupam muito mais tela que a copa vista de longe.
        let copa = self.copa * (1.0 + 0.85 * (1.0 - fundo / (longe * 0.5)).clamp(0.0, 1.0));
        let tapa = fundo > -copa && fundo < if self.alta { longe - 5.0 } else { longe * 0.45 } && lado < meia_tela * 0.95 + copa;
        // Ao lado da câmera só o tronco pode entrar na tela; lá no fundo, da raiz ao galho.
        let r = self.copa * (0.5 + (fundo / longe).clamp(0.0, 1.0));
        (tapa, fundo > -r && lado < meia_tela * (aspecto / 1.78).max(1.0) + r)
    }
    /// Sai da frente da câmera de agora e da que ela vai ser no fim do movimento, `chega`. Fora da tela muda de
    /// uma vez: esmaecendo, o tronco ainda apareceria quando a câmera recua por dentro dele.
    fn esmaecer(&mut self, c: &Camera, chega: &Camera, aspecto: f32, some: f32) {
        let (tapa, aparece) = self.vista(c, aspecto);
        let quer = if tapa || self.vista(chega, aspecto).0 { 0.0 } else { 1.0 };
        let o = &mut self.corpo.opacidade;
        *o += (quer - *o) * if aparece { some } else { 1.0 };
        if (quer - *o).abs() < 0.02 {
            *o = quer;
        }
    }
}

/// Peça que se mexe e o quanto já se mexeu.
#[derive(Default, Clone, Copy)]
struct Vivo {
    giro: f32,
    /// Segundos desde o último solavanco (sino, tiro, corda).
    desde: f32,
    aceso: f32,
    /// Quanto dela some, porque está na frente do que a câmera olha.
    vidro: f32,
    /// Canto menor e canto maior do que está de pé.
    limites: Option<(Vec3, Vec3)>,
}

/// Um lugar do jeito que o chão o conhece: número, modelo, ponto e giro.
type Visto = (u32, &'static str, Vec2, f32);

pub struct Cenario {
    /// O mapa da última vez em que o chão foi acertado.
    mapa: Mapa,
    /// Segundos até a próxima acertada, com o pincel passando.
    espera: f32,
    /// Onde o chão já mudou e falta refazer o mato e a sombra.
    resta: Option<Caixa>,
    fixos: Vec<Fixo>,
    /// Pilhas do galpão: qual recurso, nome da peça, lugar.
    pilhas: Vec<(usize, String, Affine3A)>,
    /// Velas da vila: luzes que acendem sozinhas ao anoitecer.
    velas: Vec<(Luz, Affine3A)>,
    varal: Option<Affine3A>,
    altura: Vec<f32>,
    /// Do que é o chão, e a máscara com a sombra de contato de tudo por cima.
    solo: Vec<[u8; 4]>,
    mascara: Vec<[u8; 4]>,
    semeadas: Vec<Planta>,
    tipos: Vec<(Id, bool)>,
    vivos: HashMap<u32, Vivo>,
    /// Os lugares que a máscara e o mato já conhecem.
    vistos: Vec<Visto>,
    /// Meias ladras à vista, e quanto some a casa que estiver na frente de cada uma.
    fugindo: Vec<(Vec3, f32)>,
    /// No modo foto nada fica translúcido.
    pub inteiro: bool,
    /// Cena de teatro: todas as casas com a luz acesa.
    pub acesa: bool,
    /// O que a mão está mudando de lugar: fica só o vulto onde estava.
    pub levando: Option<Coisa>,
    /// Lugar que aparece já com o que o próximo nível traz, meio transparente.
    pub sonho: Option<u32>,
    /// Casa que prova a cara de outra, antes do clique.
    pub veste: Option<(u32, Cara)>,
    /// Onde a câmera para, se está andando. Vale só para o próximo quadro.
    pub chega: Option<Camera>,
    /// A câmera do quadro anterior.
    olhou: Option<Camera>,
    /// Quanto do caminho até sumir, ou voltar, uma coisa anda neste quadro.
    some: f32,
}

/// Círculos no chão, achados rápido por célula de 2 u.
#[derive(Default)]
struct Circulos(HashMap<(i32, i32), Vec<Vec3>>);
impl Circulos {
    fn por(&mut self, p: Vec2, r: f32) {
        let c = |v: f32| (v / 2.0).floor() as i32;
        for z in c(p.y - r)..=c(p.y + r) {
            for x in c(p.x - r)..=c(p.x + r) {
                self.0.entry((x, z)).or_default().push(vec3(p.x, p.y, r));
            }
        }
    }
    fn tapa(&self, p: Vec2) -> bool {
        self.0.get(&((p.x / 2.0).floor() as i32, (p.y / 2.0).floor() as i32)).is_some_and(|l| l.iter().any(|c| c.truncate().distance_squared(p) < c.z * c.z))
    }
    /// Pegada de um modelo já no mundo, com folga.
    fn modelo(&mut self, p: Vec2, giro: f32, escala: f32, pegada: &[Vec3], folga: f32) {
        let f = simula::rumo(giro);
        for c in pegada {
            self.por(p + (vec2(f.y, -f.x) * c.x + f * c.y) * escala, c.z * escala + folga);
        }
    }
}

/// Pedaço do chão: canto menor e canto maior.
type Caixa = [Vec2; 2];
const TUDO: Caixa = [Vec2::splat(-LADO), Vec2::splat(LADO)];

fn dentro(p: Vec2, [de, ate]: Caixa) -> bool {
    p.cmpge(de).all() && p.cmple(ate).all()
}
/// Primeiro e último ponto, de cada lado, que cobrem a caixa numa grade de `n` por `n`.
fn janela(n: u32, c: Caixa) -> [IVec2; 2] {
    c.map(|p| ((p / LADO + 0.5) * n as f32).as_ivec2().clamp(IVec2::ZERO, IVec2::splat(n as i32 - 1)))
}
/// Refaz os pontos de uma grade de `n` por `n` que caem na caixa.
fn preencher<T: Send>(v: &mut [T], n: u32, c: Caixa, f: impl Fn(Vec2) -> T + Sync) {
    let [de, ate] = janela(n, c);
    v.par_chunks_mut(n as usize).enumerate().skip(de.y as usize).take((ate.y - de.y + 1) as usize).for_each(|(y, linha)| {
        for x in de.x..=ate.x {
            linha[x as usize] = f(vec2(x as f32, y as f32));
        }
    });
}

/// Escurece a máscara, dentro da janela, com a sombra de contato de um modelo.
fn carimbar(m: &mut [[u8; 4]], j: [IVec2; 2], peca: &Peca, p: Vec2, giro: f32, escala: f32, forca: f32) {
    if peca.carimbo.w == 0 {
        return;
    }
    let f = simula::rumo(giro);
    let lado = vec2(f.y, -f.x);
    cada_ponto(p, peca.carimbo.raio() * escala, j, |k, q| {
        let d = (q - p) / escala;
        let a = 1.0 - forca * (1.0 - peca.carimbo.abertura(vec2(d.dot(lado), d.dot(f))));
        m[k][3] = (m[k][3] as f32 * a).max(PENUMBRA) as u8;
    });
}
/// O pé da touceira escurece o chão em volta: sem isso o tufo parece pousado na relva, e não nascido nela.
fn assentar(m: &mut [[u8; 4]], j: [IVec2; 2], p: &Planta) {
    let (o, r) = (vec2(p.p.x, p.p.z), 0.36 * p.escala);
    cada_ponto(o, r, j, |k, q| m[k][3] = (m[k][3] as f32 * (1.0 - 0.32 * degrau(r, 0.0, q.distance(o)))).max(PENUMBRA) as u8);
}
/// Passa pelos pontos da máscara a até `r` de `c` que caem na janela: índice e lugar no mundo.
fn cada_ponto(c: Vec2, r: f32, [de, ate]: [IVec2; 2], mut f: impl FnMut(usize, Vec2)) {
    let i = |v: f32| ((v / LADO + 0.5) * M as f32) as i32;
    for y in i(c.y - r).max(de.y)..=i(c.y + r).min(ate.y) {
        for x in i(c.x - r).max(de.x)..=i(c.x + r).min(ate.x) {
            f((y * M as i32 + x) as usize, ((vec2(x as f32, y as f32) + 0.5) / M as f32 - 0.5) * LADO);
        }
    }
}

/// Planta que faz touceira: escurece o chão em volta do pé e fica baixa onde se pisa.
fn touceira(nome: &str) -> bool {
    matches!(nome.split('_').next(), Some("grama" | "capim" | "trevo" | "folhagem" | "samambaia"))
}

/// Quanto cada planta gosta de um lugar. `s` = trilha, relva e folhiço; `beira` = distância à água.
fn gosto(nome: &str, s: [f32; 3], d: f32, beira: f32, mancha: f32) -> f32 {
    let [trilha, relva, folha] = s;
    let junto = degrau(0.05, 0.35, mancha);
    let borda = degrau(13.0, 19.0, d) * (1.0 - degrau(21.0, 26.0, d));
    let agua = 1.0 - degrau(0.3, 2.4, beira - MARGEM);
    let limpo = 1.0 - trilha;
    match nome.split('_').next().unwrap_or(nome) {
        "grama" => relva * relva * (0.45 + 0.55 * degrau(-0.35, 0.25, mancha)) + folha * 0.10,
        "trevo" => relva * junto,
        "capim" => limpo * (0.05 * relva + 0.8 * borda * degrau(-0.1, 0.3, mancha) + 0.9 * agua),
        // Na beira da mata nascem por toda parte; no meio da clareira, só em touceiras.
        "folhagem" => limpo * (0.4 * folha + 0.4 * borda) * degrau(-0.2, 0.3, mancha) + 0.7 * relva * degrau(-0.02, 0.28, mancha),
        "samambaia" => limpo * (0.4 * folha + 0.4 * borda) * degrau(-0.2, 0.3, mancha) + 0.5 * relva * degrau(0.06, 0.36, mancha),
        "flor" => relva * degrau(-0.05, 0.30, mancha),
        "folha" => folha + 0.05 * relva + 0.05 * trilha,
        "graveto" => 0.8 * folha + 0.04 * relva,
        "cogumelinhos" => folha * junto + 0.03 * relva,
        _ => relva,
    }
}

impl Cenario {
    pub fn novo(m: &Mapa, a: &Acervo) -> Cenario {
        let mut c = Cenario {
            mapa: m.clone(),
            espera: 0.0,
            resta: None,
            fixos: vec![],
            pilhas: vec![],
            velas: vec![],
            varal: None,
            altura: vec![0.0; (N * N) as usize],
            solo: vec![[0; 4]; (M * M) as usize],
            mascara: vec![[0; 4]; (M * M) as usize],
            semeadas: vec![],
            tipos: vec![],
            vivos: HashMap::new(),
            vistos: vec![],
            fugindo: vec![],
            inteiro: false,
            acesa: false,
            levando: None,
            sonho: None,
            veste: None,
            chega: None,
            olhou: None,
            some: 1.0,
        };
        c.moldar(m, TUDO);
        c.fixar(m, a, Some(TUDO));
        c.semear(m, a, TUDO);
        c.sombrear(a, TUDO);
        c
    }

    /// Altura e feitio do chão dentro da caixa.
    fn moldar(&mut self, m: &Mapa, c: Caixa) {
        preencher(&mut self.altura, N, c, |q| m.altura((q / (N - 1) as f32 - 0.5) * LADO));
        preencher(&mut self.solo, M, c, |q| {
            let [t, r, f] = m.solo(((q + 0.5) / M as f32 - 0.5) * LADO);
            [t, r, f, 1.0].map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8)
        });
    }

    /// Planta no chão as árvores e os enfeites do mapa. Quem já estava ali só muda de altura dentro de `mexeu`.
    fn fixar(&mut self, m: &Mapa, a: &Acervo, mexeu: Option<Caixa>) {
        let antes = std::mem::take(&mut self.fixos);
        (self.pilhas, self.velas, self.varal) = (vec![], vec![], None);
        let bancos = m.assentos();
        let todos = m.arvores.iter().chain(&m.enfeites).map(|e| (e.nome, e.p, e.giro, e.escala)).chain(bancos.iter().map(|b| (b.2, b.0, b.1 + 180.0, 1.0)));
        for (nome, p, giro, escala) in todos {
            let Some(peca) = a.acha(nome) else { continue };
            let velho = antes.iter().find(|f| f.p == p && f.nome == nome);
            // Em ladeira a peça senta pelo lado mais baixo.
            let r = peca.pegada.iter().map(|c| c.z).fold(0.0, f32::max) * escala;
            let y = match velho {
                Some(f) if !mexeu.is_some_and(|c| dentro(p, c)) => f.corpo.m.translation.y,
                _ => [Vec2::ZERO, Vec2::X, Vec2::Y, -Vec2::X, -Vec2::Y].iter().map(|d| m.altura(p + *d * r * 0.8)).fold(f32::MAX, f32::min),
            };
            let mat = onde(vec3(p.x, y, p.y), giro, escala);
            let alta = nome.starts_with("arvore");
            let copa = match nome {
                _ if alta => 2.6 * escala,
                "raiz_arco" | "tronco_oco" => 2.2 * escala,
                _ => 0.0,
            };
            self.fixos.push(Fixo { corpo: Corpo { opacidade: velho.map_or(1.0, |f| f.corpo.opacidade), ..Corpo::novo(peca.id, mat) }, nome, p, giro, escala, raio: r, copa, alta });
            if let Some(k) = ["estoque_lenha", "estoque_cogumelo", "estoque_tralha"].iter().position(|n| *n == nome) {
                self.pilhas.push((k, nome.to_string(), mat));
            }
            if nome == "varal" {
                self.varal = Some(mat);
            }
            self.velas.extend(peca.luzes.iter().map(|l| (*l, mat)));
        }
    }

    /// Semeia o mato dentro da caixa, no lugar do que havia nela.
    fn semear(&mut self, m: &Mapa, a: &Acervo, c: Caixa) {
        let mut cheio = Circulos::default();
        for f in &self.fixos {
            cheio.modelo(f.p, f.giro, f.escala, a.acha(f.nome).map_or(&[], |p| &p.pegada), 0.10);
        }
        self.semeadas.retain(|p| !dentro(vec2(p.p.x, p.p.z), c));
        let mut tipos = vec![];
        let area = TAU * 0.5 * MATO * MATO;
        for (tipo, &(nome, _, dens)) in mata::MIUDO.iter().enumerate() {
            let Some(peca) = a.acha(nome) else { continue };
            // Folha caída e trevo quase encostam no chão: a sombra deles não aparece.
            tipos.push((peca.id, matches!(nome.split('_').next(), Some("capim" | "folhagem" | "samambaia" | "flor"))));
            let s = m.semente as u32 ^ (tipo as u32 * 131);
            let baixo = touceira(nome);
            let novas = (0..(dens * area) as u32).into_par_iter().filter_map(|k| {
                let mut d = Dado::novo((k as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ s as u64);
                let p = simula::rumo(d.f() * 360.0) * d.f().sqrt() * MATO;
                if !dentro(p, c) {
                    return None;
                }
                let beira = m.dist_riacho(p);
                if beira < MARGEM + 0.12 || cheio.tapa(p) {
                    return None;
                }
                let solo = m.solo(p);
                let mancha = fbm2(p / LADO + 0.5, 22, 2, s ^ 0x51);
                if d.f() > gosto(nome, solo, p.length(), beira, mancha) {
                    return None;
                }
                // Perto da trilha o mato é pisado e fica baixo.
                let pisado = if baixo { 0.55 + 0.45 * degrau(0.45, 1.0, solo[1].max(solo[2])) } else { 1.0 };
                // Aqui só o que muda de um pé para o outro: o tom do lugar vem do desenho, junto com o do chão.
                Some(Planta { tipo: tipos.len() as u16 - 1, p: vec3(p.x, m.altura(p) - 0.01, p.y), escala: d.entre(0.75, 1.22) * pisado, cor: cor::variar(Vec3::ONE, &mut d, 0.14), giro: d.f() * TAU })
            });
            self.semeadas.par_extend(novas);
        }
        self.tipos = tipos;
    }

    /// Refaz a máscara dentro da caixa: o chão com a sombra de contato do que está em cima dele.
    fn sombrear(&mut self, a: &Acervo, c: Caixa) {
        let j = janela(M, c);
        let m = &mut self.mascara;
        for y in j[0].y..=j[1].y {
            let l = (y * M as i32 + j[0].x) as usize..=(y * M as i32 + j[1].x) as usize;
            m[l.clone()].copy_from_slice(&self.solo[l]);
        }
        for f in &self.fixos {
            if let Some(peca) = a.acha(f.nome) {
                // Quem some da frente da câmera não pode deixar a sombra inteira pintada no chão.
                carimbar(m, j, peca, f.p, f.giro, f.escala, if f.copa > 0.0 { 0.35 } else { 1.0 });
            }
        }
        for (_, nome, p, giro) in &self.vistos {
            if let Some(peca) = a.acha(nome) {
                carimbar(m, j, peca, *p, *giro, 1.0, 1.0);
            }
        }
        let baixas: Vec<bool> = mata::MIUDO.iter().filter(|x| a.acha(x.0).is_some()).map(|x| touceira(x.0)).collect();
        self.semeadas.iter().filter(|p| baixas[p.tipo as usize]).for_each(|p| assentar(m, j, p));
    }

    pub fn terreno(&self, m: &Mapa) -> Terreno {
        // Sete colunas de vértices acompanham o eixo; o chão esconde o que passar da margem.
        const COL: usize = 7;
        let r = &m.riacho;
        let mut agua = vec![];
        let mut agua_i = vec![];
        let mut andou = 0.0;
        for k in 0..r.len() {
            let dir = (r[(k + 1).min(r.len() - 1)] - r[k.saturating_sub(1)]).normalize_or(Vec2::Y);
            andou += r[k].distance(r[k.saturating_sub(1)]);
            for c in 0..COL {
                let lado = (c as f32 / (COL - 1) as f32 * 2.0 - 1.0) * MARGEM * 2.1;
                let q = r[k] + dir.perp() * lado;
                agua.push([q.x, AGUA, q.y, dir.x, dir.y, andou, lado]);
                if k + 1 < r.len() && c + 1 < COL {
                    let i = (k * COL + c) as u32;
                    let j = i + COL as u32;
                    agua_i.extend([i, j, j + 1, i, j + 1, i + 1]);
                }
            }
        }
        Terreno { lado: LADO, n: N, altura: self.altura.clone(), m: M, mascara: self.mascara.clone(), agua, agua_i }
    }

    /// Acerta o chão, o mato e a sombra de contato com o que mudou desde a última vez, só onde mudou. `dt` =
    /// segundos desde o quadro anterior.
    pub fn conferir(&mut self, motor: &mut Motor, mundo: &Mundo, a: &Acervo, dt: f32) {
        self.espera -= dt;
        let m = &mundo.mapa;
        if let Some(c) = self.resta.take() {
            return self.replantar(motor, m, a, c);
        }
        let hoje: Vec<Visto> = mundo.lugares.iter().map(|l| (l.id, l.modelo(), l.p, l.giro)).collect();
        let mudou_coisa = hoje != self.vistos || m.enfeites != self.mapa.enfeites;
        // O pincel mexe no chão em todo quadro: acertar aos poucos não prende a mão.
        if !mudou_coisa && self.espera > 0.0 {
            return;
        }
        let chao = m.mudou(&self.mapa);
        let mut caixa = chao;
        let mut junta = |p: Vec2, nome: &str, escala: f32| {
            let r = a.acha(nome).map_or(0.0, |q| q.carimbo.raio()) * escala + 0.3;
            let c = caixa.get_or_insert([p - r, p + r]);
            *c = [c[0].min(p - r), c[1].max(p + r)];
        };
        if mudou_coisa {
            let (e, f) = (&m.enfeites, &self.mapa.enfeites);
            e.iter().filter(|x| !f.contains(x)).chain(f.iter().filter(|x| !e.contains(x))).for_each(|x| junta(x.p, x.nome, x.escala));
            let v = &self.vistos;
            hoje.iter().filter(|x| !v.contains(x)).chain(v.iter().filter(|x| !hoje.contains(x))).for_each(|x| junta(x.2, x.1, 1.0));
        }
        self.vistos = hoje;
        let Some(caixa) = caixa else { return };
        self.espera = CADA;
        if let Some(c) = chao {
            self.moldar(m, c);
            motor.relevo(&self.altura);
        }
        self.fixar(m, a, chao);
        self.mapa = m.clone();
        if mudou_coisa {
            self.replantar(motor, m, a, caixa);
            self.vivos.retain(|id, _| mundo.lugares.iter().any(|l| l.id == *id));
        } else {
            // O pincel passa sem parar: a outra metade do serviço fica para o quadro seguinte, e nenhum dos dois engasga.
            self.resta = Some(caixa);
        }
    }

    /// Refaz o mato e a sombra de contato dentro da caixa.
    fn replantar(&mut self, motor: &mut Motor, m: &Mapa, a: &Acervo, c: Caixa) {
        self.semear(m, a, c);
        self.sombrear(a, c);
        motor.mascara(&self.mascara);
        let mut cheio = Circulos::default();
        for (_, nome, p, giro) in &self.vistos {
            cheio.modelo(*p, *giro, 1.0, a.acha(nome).map_or(&[], |q| &q.pegada), 0.08);
        }
        let vivas: Vec<Planta> = self.semeadas.iter().filter(|p| !cheio.tapa(vec2(p.p.x, p.p.z))).copied().collect();
        motor.plantar(self.tipos.clone(), &vivas);
    }

    pub fn evento(&mut self, e: &Evento, mundo: &Mundo) {
        let id = match e {
            Evento::Sino(id) | Evento::Corda(id) | Evento::LampiaoAcendeu(id) | Evento::Espantou(id) | Evento::Arrumou(id) => Some(*id),
            Evento::Tiro { de, .. } => mundo.lugares.iter().filter(|l| matches!(l.tipo, Tipo::Estilingue | Tipo::Catapulta)).min_by(|a, b| a.p.distance_squared(*de).total_cmp(&b.p.distance_squared(*de))).map(|l| l.id),
            _ => None,
        };
        if let Some(v) = id.and_then(|id| self.vivos.get_mut(&id)) {
            v.desde = 0.0;
        }
    }

    /// A obra saiu inteira da frente do castigo?
    pub fn sumiu(&self, id: u32) -> bool {
        self.vivos.get(&id).is_some_and(|v| v.vidro > 0.9)
    }
    /// Canto menor e canto maior do lugar no último quadro, no chão dele: com os andares e as melhorias que já ganhou.
    pub fn tamanho(&self, id: u32) -> Option<(Vec3, Vec3)> {
        self.vivos.get(&id)?.limites
    }

    /// Põe tudo na cena. `noite` de 0 a 1 acende as velas; `t12` é o relógio que anda aos pulos; `aspecto` é o da tela.
    pub fn compor(&mut self, cena: &mut Cena, mundo: &Mundo, a: &Acervo, noite: f32, t12: f32, aspecto: f32) {
        // O que está onde nasceu não tapa nada: a mobília em volta foi posta para ele.
        let chegou = |k: usize, l: &Lugar| COMECO.get(k).is_none_or(|c| vec2(c.1, c.2) != l.p);
        let tapado = |f: &Fixo| f.raio < 1.6 && !f.nome.starts_with("estoque") && mundo.lugares.iter().enumerate().any(|(k, l)| l.p.distance(f.p) < l.tipo.raio() * 0.8 + f.raio * 0.5 && chegou(k, l));
        let levada = if let Some(Coisa::Enfeite(k)) = self.levando { mundo.mapa.enfeites.get(k) } else { None };
        let c = cena.camera;
        // Num corte de cena nada esmaece: cada coisa já entra como tem que ficar.
        let corte = self.olhou.replace(c).is_none_or(|antes| antes.olho.distance(c.olho) > 6.0);
        self.some = if corte { 1.0 } else { 1.0 - (-7.0 * cena.dt).exp() };
        let chega = self.chega.take().unwrap_or(c);
        for f in self.fixos.iter_mut().filter(|f| f.copa > 0.0) {
            f.esmaecer(&c, &chega, aspecto, self.some);
        }
        cena.corpos.extend(self.fixos.iter().filter(|f| !tapado(f)).map(|f| {
            let vulto = levada.is_some_and(|e| e.p == f.p && e.nome == f.nome);
            Corpo { aceso: noite, opacidade: if vulto { VULTO } else { f.corpo.opacidade }, sombra: !vulto, ..f.corpo }
        }));
        cena.lampadas.extend(self.velas.iter().map(|(l, m)| lampada(l, m, noite, t12)));
        for (r, nome, m) in &self.pilhas {
            if let Some(peca) = a.acha(nome) {
                // Seis montes: enchem rápido no começo e devagar depois.
                let n = (mundo.estoque[*r] as f32 / 60.0).sqrt().min(1.0) * peca.partes.len() as f32;
                for (k, p) in peca.partes.iter().enumerate().take(n.ceil() as usize) {
                    let cresce = (n - k as f32).clamp(0.35, 1.0);
                    cena.corpos.push(Corpo::novo(p.id, *m * Affine3A::from_scale_rotation_translation(Vec3::splat(cresce), Quat::IDENTITY, p.pivo)));
                }
            }
        }
        if let (Some(m), Some(peca)) = (self.varal, a.acha("varal")) {
            let g = (t12 * 1.7).sin() * 0.10 * cena.vento_forca + 0.06;
            for p in &peca.partes {
                cena.corpos.push(Corpo::novo(p.id, m * Affine3A::from_rotation_translation(Quat::from_axis_angle(p.eixo, g), p.pivo)));
            }
        }
        let em = |p: Vec2| vec3(p.x, mundo.mapa.altura(p) + 0.6, p.y);
        self.fugindo = mundo.ladroes.iter().filter(|l| l.visto > 0.5).map(|l| (em(l.p), VIDRO)).collect();
        // Do castigo, visto de perto, nada fica na frente até a estaca sumir.
        let castigo = mundo.ladroes.iter().filter(|l| l.preso() || (l.fazer == Trama::Fugir && l.t < 1.8)).filter_map(|l| Some(em(l.estaca?.0)));
        // A roda tem quase 1 u para cada lado: quem tapa só uma beirada também sai.
        let lado = (c.alvo - c.olho).cross(Vec3::Y).normalize_or(Vec3::X) * 1.1;
        self.fugindo.extend(castigo.filter(|p| c.olho.distance(*p) < 20.0).flat_map(|p| [p, p + lado, p - lado]).map(|p| (p, 1.0)));
        for l in &mundo.lugares {
            match self.veste.filter(|v| v.0 == l.id) {
                Some((_, cara)) => self.lugar(cena, mundo, a, &Lugar { cara, ..l.clone() }, noite, t12),
                None => self.lugar(cena, mundo, a, l, noite, t12),
            }
        }
    }

    fn lugar(&mut self, cena: &mut Cena, mundo: &Mundo, a: &Acervo, l: &Lugar, noite: f32, t12: f32) {
        let v = self.vivos.entry(l.id).or_insert(Vivo { desde: 99.0, ..Default::default() });
        v.desde += cena.dt;
        // Cada entrega no cesto é uma içada, que começa quando a carga cai nele.
        if l.tipo == Tipo::Cesto && v.desde > 4.4 && mundo.gnomos.iter().any(|g| g.fazer == Fazer::Descarregar(l.id) && g.t > 0.75) {
            v.desde = 0.0;
        }
        let hoje = montar(a, l);
        v.limites = montagem::limites(&hoje);
        let sonho = (self.sonho == Some(l.id) && l.em_obra().is_none()).then(|| montar(a, &Lugar { nivel: l.nivel + 1, ..l.clone() }));
        let pecas = sonho.as_ref().unwrap_or(&hoje);
        let Some((min, max)) = v.limites else { return };
        let mut p = vec3(l.p.x, mundo.mapa.altura(l.p), l.p.y);
        let escondido = mundo.gnomos.iter().any(|g| g.fazer == Fazer::Esconder(l.id));
        let mut giro = Quat::from_rotation_y(l.giro.to_radians());
        if escondido {
            // Barril tremendo: a pista de que tem alguém ali.
            let k = t12 % CICLO / 0.9;
            let forca = if k < 1.0 { (k * TAU * 0.5).sin() } else { 0.0 };
            giro *= Quat::from_rotation_z((t12 * 31.0).sin() * 0.045 * forca) * Quat::from_rotation_x((t12 * 27.0).cos() * 0.035 * forca);
        }
        if l.tipo == Tipo::Ponte {
            p.y = atores::base_da_ponte(&mundo.mapa);
        }
        let m = Affine3A::from_rotation_translation(giro, p);

        // Só acende o que tem luz nesta noite; a fogueira nunca apaga.
        let quer = match l.tipo {
            Tipo::Fogueira => 1.0,
            _ if !l.pronto() => 0.0,
            // As lanternas do galpão e da toca e as velas acendem sozinhas ao anoitecer.
            Tipo::CogumeloLuz | Tipo::Bola | Tipo::Galpao | Tipo::Toca | Tipo::Pedra | Tipo::PosteVela => noite,
            _ => f32::from(u8::from(l.aceso || self.acesa)) * noite.max(0.35),
        };
        v.aceso += (quer - v.aceso) * (1.0 - (-3.0 * cena.dt).exp());
        let aceso = v.aceso;
        // Coisa miúda não esconde nada: só o que é mais alto e mais largo que um gnomo fica translúcido.
        let grande = max.y > 1.6 && (max.x - min.x).max(max.z - min.z) > 1.6;
        let c = &cena.camera;
        let mira = (c.alvo, if c.olho.distance(c.alvo) < 20.0 { VIDRO } else { 0.0 });
        let some = self.fugindo.iter().chain([&mira]).filter(|q| tapa(c.olho, q.0, &m, (min, max))).fold(0.0, |s, q| q.1.max(s));
        // Com gente em cima ou dentro, ela só fica translúcida: sem a torre, o vigia ficaria no ar.
        let gente = escondido || mundo.gnomos.iter().any(|g| g.alto > 0.0 && (g.cama == Some(l.id) || g.posto.is_some_and(|p| p.lugar == l.id)));
        let some = if gente { some.min(VIDRO) } else { some };
        let quer = if self.inteiro || l.tipo == Tipo::Fogueira || !grande { 0.0 } else { some };
        v.vidro += (quer - v.vidro) * self.some;
        let vulto = self.levando == Some(Coisa::Lugar(l.id));
        let opacidade = if vulto { VULTO } else if v.vidro < 0.02 { 1.0 } else { 1.0 - v.vidro };
        let por = |c: Corpo| Corpo { opacidade, sombra: c.sombra && !vulto, seco: l.coberto, ..c };

        // O moinho anda com corda; a serra do lenheiro, com gente nela; e o cata-vento, com o vento.
        let anda = match l.tipo {
            Tipo::Moinho => f32::from(u8::from(l.conta > 0.0)),
            Tipo::Lenheiro => f32::from(u8::from(mundo.gnomos.iter().any(|g| g.fazer == Fazer::Trabalhar && g.posto.is_some_and(|p| p.lugar == l.id)))),
            _ if l.tipo == Tipo::Catavento || l.cara.tem(Adorno::Catavento) => cena.vento_forca * 2.0,
            _ => 0.0,
        };
        v.giro += cena.dt * anda;
        let (g, desde) = (v.giro, v.desde);
        // Balanço que morre aos poucos depois de um solavanco.
        let baque = |freq: f32, dura: f32| (desde * freq).sin() * (-desde / dura).exp();
        for q in pecas {
            let antes = cena.corpos.len();
            let (peca, m, erguido) = (q.peca, m * q.m, q.erguido);
            // O que se pendurou na casa tem luz própria, que acende sozinha.
            let aceso = if q.adorno { noite } else { aceso };
            cena.corpos.push(por(Corpo { aceso, erguido, ..Corpo::novo(peca.id, m) }));
            cena.lampadas.extend(peca.luzes.iter().filter(|x| x.p.y < erguido).map(|x| lampada(x, &m, aceso, t12)));
            for x in &peca.partes {
                // Enquanto a obra não chega ao eixo, não há onde pendurar a peça.
                if erguido < x.pivo.y {
                    continue;
                }
                // Quem vigia lá em cima tira a luneta da haste e fica com ela na mão.
                if x.nome == "luneta" && mundo.gnomos.iter().any(|g| g.fazer == Fazer::Vigiar && g.posto.is_some_and(|p| p.lugar == l.id)) {
                    continue;
                }
                let ang = match x.nome.as_str() {
                    "pas" => g * 1.1 + 0.4,
                    "serra" => g * 5.0,
                    "chave" => -g * 0.25 + if desde < 1.0 { desde * TAU } else { 0.0 },
                    "sino" => 0.45 * baque(9.0, 1.4),
                    // A lata do espantalho bate no vento, e sacode quando assusta alguém.
                    "lata" => 0.14 * cena.vento_forca * (t12 * 2.6 + p.x).sin() + 0.8 * baque(16.0, 0.5),
                    "braco" => braco(desde),
                    "elastico" => 0.5 * baque(26.0, 0.25),
                    "luneta" => (t12 * 0.31).sin() * 0.7,
                    "bailarina" | "manivela" => t12 * 1.4,
                    "ponteiro" => -mundo.relogio() / 12.0 * TAU,
                    "pendulo" => (t12 * 3.2).sin() * 0.35,
                    "roldana" => ICA * ica(desde),
                    "tampa" if escondido => 1.05 * espia(t12) + (t12 * 23.0).sin().max(0.0) * 0.06,
                    _ => 0.0,
                };
                let mut s = Vec3::ONE;
                // As mudas da lata crescem em fila, uma atrás da outra.
                if let Some(k) = x.nome.strip_prefix("muda").and_then(|k| k.parse::<f32>().ok()) {
                    s = Vec3::splat(0.35 + 0.65 * (t12 / 38.0 + k * 0.618).fract().sqrt());
                }
                // O cesto sobe o tanto de corda que a roldana enrola.
                let sobe = if x.nome == "cesto" { Vec3::Y * SULCO * ICA * ica(desde) } else { Vec3::ZERO };
                let local = Affine3A::from_scale_rotation_translation(s, Quat::from_axis_angle(x.eixo, ang), x.pivo + sobe);
                // Sem runa gravada a pedra só brilha de noite, e pouco.
                let brilho = if x.nome == "runas" { (mundo.runas.iter().filter(|r| **r).count() as f32 / 6.0).max(noite * 0.25) } else { aceso };
                cena.corpos.push(por(Corpo { aceso: brilho, erguido: if erguido == f32::MAX { erguido } else { erguido - x.pivo.y }, tinta: montagem::tinta(l, x), ..Corpo::novo(x.id, m * local) }));
            }
            // Ainda é só vontade: o que o próximo nível põe ali se vê através.
            if sonho.is_some() && hoje.iter().all(|x| x.peca.nome != peca.nome) {
                cena.corpos[antes..].iter_mut().for_each(|c| (c.opacidade, c.sombra) = (0.6, false));
            }
        }
        // Andaime na obra nova, no que se conserta e na casa que cresce; nos outros ele não caberia em volta.
        if !l.pronto() || (l.reforma.is_some() && matches!(l.tipo, Tipo::CasaCogumelo | Tipo::Predio)) {
            let r = l.tipo.raio();
            // Raio dos postes e altura de cada andaime, em u. Ele abraça a obra: aperta até encostar nela.
            let (nome, postes, topo) = if r < 0.9 { ("andaime_p", 1.22, 1.6) } else if r < 1.7 { ("andaime_m", 2.02, 2.6) } else { ("andaime_g", 3.02, 3.6) };
            if let Some(q) = a.acha(nome).filter(|_| l.obra < 1.0 || l.em_obra().is_some()) {
                let k = ((r + 0.05) / postes).min(1.0);
                let ky = (max.y * 0.92 / topo).clamp(k * 0.75, 1.1);
                cena.corpos.push(por(Corpo::novo(q.id, m * Affine3A::from_scale(vec3(k, ky, k)))));
            }
        }
        // Lasca e serragem em volta do que o besouro roeu.
        if let Some(q) = a.acha("estrago").filter(|_| l.dano > 0.05) {
            let r = l.tipo.raio() * (0.62 + 0.28 * l.dano.min(1.0));
            cena.corpos.push(por(Corpo::novo(q.id, m * Affine3A::from_scale(vec3(r, 0.8 + 0.2 * r, r)))));
        }
        // Tábua nova e retalho do lado da frente: o conserto de hoje fica à vista até amanhã. No predinho, longe da gaveta.
        if let Some(q) = a.acha("remendo").filter(|_| l.remendo) {
            let (lado, longe) = if l.tipo == Tipo::Predio { (-0.41, 0.80) } else { (0.85, 0.97) };
            let onde = Affine3A::from_rotation_y(lado) * Affine3A::from_translation(Vec3::Z * l.tipo.raio() * longe);
            cena.corpos.push(por(Corpo::novo(q.id, m * onde)));
        }
        if let (Some(q), Some(base)) = (a.acha("monte_neve").filter(|_| l.neve > 0.03), a.acha(l.modelo())) {
            let s = l.neve.min(1.0).sqrt() * 0.62;
            for (_, o, _) in base.pontos.iter().filter(|x| x.0.starts_with("posto")) {
                cena.corpos.push(por(Corpo::novo(q.id, m * Affine3A::from_scale_rotation_translation(vec3(s, s * 0.8, s), Quat::from_rotation_y(o.x * 3.0), *o))));
            }
        }
        if l.tipo == Tipo::Fogueira {
            let k = (t12 * 12.0) as usize;
            if let Some(c) = a.acha(&format!("chama{}", (k * 5 + k / 6) % 6)) {
                let s = 0.92 + 0.16 * ((t12 * 5.0).sin() * 0.5 + 0.5);
                let giro = Quat::from_rotation_y((k * 7 % 5) as f32 * 1.26);
                cena.corpos.push(Corpo { aceso: 1.0, sombra: false, muda: true, ..Corpo::novo(c.id, m * Affine3A::from_scale_rotation_translation(vec3(1.0, s, 1.0), giro, Vec3::ZERO)) });
            }
        }
        if l.tipo == Tipo::Lampiao && aceso > 0.02 && let (Some(q), Some(bicho)) = (a.acha(l.modelo()).and_then(|p| p.ponto("vaga")), a.acha("vagalume")) {
            vagalume(cena, bicho, m.transform_point3(q) + vec3((t12 * 2.3).sin(), (t12 * 3.7).sin(), (t12 * 1.9).cos()) * 0.05, t12 * 40.0, aceso, t12, 0.8);
        }
    }

    /// O que o jogador está pondo ou mudando de lugar, meio transparente, debaixo da mão.
    pub fn previa(&self, cena: &mut Cena, mundo: &Mundo, a: &Acervo, q: &Previa) {
        let cabe = q.cabe.is_ok();
        let tinta = if cabe { vec3(1.0, 1.05, 0.9) } else { vec3(1.6, 0.45, 0.35) };
        let chao = vec3(q.p.x, mundo.mapa.altura(q.p), q.p.y);
        let mut por = |peca: &Peca, m: Affine3A, l: Option<&Lugar>| {
            let corpo = |id, m, cor: Vec3| Corpo { tinta: tinta * cor, opacidade: 0.6, sombra: false, ..Corpo::novo(id, m) };
            cena.corpos.push(corpo(peca.id, m, Vec3::ONE));
            cena.corpos.extend(peca.partes.iter().map(|x| corpo(x.id, m * Affine3A::from_translation(x.pivo), l.map_or(Vec3::ONE, |l| montagem::tinta(l, x)))));
        };
        let lugar = match q.o {
            Objeto::Muda(Coisa::Enfeite(k)) => {
                let Some(e) = mundo.mapa.enfeites.get(k) else { return };
                if let Some(peca) = a.acha(e.nome) {
                    por(peca, onde(chao, q.giro, e.escala), None);
                }
                None
            }
            Objeto::Muda(Coisa::Lugar(id)) => mundo.lugar(id).cloned(),
            Objeto::Obra(t) => match mundo.empilha(t, q.p).and_then(|id| mundo.lugar(id)) {
                // Em cima de um predinho a caixinha vira mais um andar.
                Some(l) => {
                    let m = onde(vec3(l.p.x, mundo.mapa.altura(l.p), l.p.y), l.giro, 1.0);
                    if let Some(x) = montar(a, &Lugar { nivel: l.nivel + 1, ..l.clone() }).iter().rfind(|x| x.peca.nome != "predio_teto" && !x.adorno) {
                        por(x.peca, m * x.m, Some(l));
                    }
                    None
                }
                None => Some(Lugar { feitio: mundo.feitio(t), ..Lugar::novo(0, t, q.p, q.giro) }),
            },
        };
        let raio = match q.o {
            Objeto::Obra(t) => t.raio(),
            Objeto::Muda(c) => mundo.onde_esta(c).map_or(0.5, |x| x.2),
        };
        let cor = if cabe { glam::vec4(1.0, 0.93, 0.78, 0.9) } else { glam::vec4(0.95, 0.30, 0.18, 0.9) };
        if let Some(l) = &lugar {
            for x in montar(a, l) {
                por(x.peca, onde(chao, q.giro, 1.0) * x.m, Some(l));
            }
            // A seta aponta para onde fica a frente: a porta, o lado de quem trabalha.
            if let Some(seta) = a.acha("seta_frente").filter(|_| raio > 0.85) {
                let p = q.p + simula::rumo(q.giro) * (raio + 0.75);
                cena.corpos.push(Corpo { sombra: false, aceso: 0.4, ..Corpo::novo(seta.id, onde(vec3(p.x, mundo.mapa.altura(p) + 0.34, p.y), q.giro, 1.4)) });
            }
            let alcance = match l.tipo {
                Tipo::Fogueira => 0.0,
                Tipo::Sineta | Tipo::Estilingue | Tipo::Cesto | Tipo::Caixinha => 7.0,
                Tipo::Espantalho => simula::inseto::ESPANTA,
                _ => l.luz(),
            };
            if alcance > 0.0 {
                cena.marcas.push(Marca::Alcance { p: q.p, raio: alcance, cor: glam::vec4(1.0, 0.85, 0.5, 0.35) });
            }
        }
        cena.marcas.push(Marca::Anel { p: q.p, raio: raio / 0.86, tracos: (raio * 14.0).round().max(8.0), cor });
        match q.o {
            Objeto::Obra(t) => onde_rende(cena, mundo, t, None, q.p),
            Objeto::Muda(Coisa::Lugar(id)) => mundo.lugar(id).into_iter().for_each(|l| onde_rende(cena, mundo, l.tipo, Some(id), q.p)),
            Objeto::Muda(_) => {}
        }
    }
}

/// Costura no chão em volta da mão: uma cruz onde a obra renderia mais, um traço onde renderia menos, e maior quanto
/// mais muda. Os pontos são do chão: a mão passa, e eles ficam onde estão.
fn onde_rende(cena: &mut Cena, m: &Mundo, t: Tipo, menos: Option<u32>, p: Vec2) {
    const VAO: Vec2 = vec2(1.3, 1.3 * 0.866);
    const LONGE: f32 = 7.0;
    // O maior ganho que se vê por aí: ânimo nas casas, fração da produção no resto.
    let cheio = if t.casa() { 0.9 } else { 0.45 };
    let (meio, n) = ((p / VAO).round().as_ivec2(), (LONGE / VAO.y) as i32 + 1);
    for c in (-n..=n).flat_map(|j| (-n..=n).map(move |i| meio + ivec2(i, j))) {
        // Fileira sim, fileira não, meio passo para o lado.
        let q = (c.as_vec2() + vec2((c.y & 1) as f32 * 0.5, 0.0)) * VAO;
        let longe = q.distance(p);
        let cabe = || menos.map_or_else(|| m.cabe(t, q), |id| m.cabe_coisa(Coisa::Lugar(id), q)).is_ok();
        if longe > LONGE || longe < t.raio() || !cabe() {
            continue;
        }
        let soma: f32 = m.bonus(t, q, menos).iter().map(|b| b.quanto).sum();
        if soma.abs() > 0.01 {
            let (mais, some) = (soma > 0.0, 0.92 * (1.0 - degrau(LONGE * 0.6, LONGE, longe)));
            let cor = if mais { vec4(1.0, 0.86, 0.50, some) } else { vec4(0.95, 0.30, 0.17, some) };
            cena.marcas.push(Marca::Ponto { p: q, raio: 0.16 + 0.18 * (soma.abs() / cheio).min(1.0), mais, cor });
        }
    }
}

/// Quanto se vê do que está sendo levado, no lugar de onde ele ainda não saiu.
const VULTO: f32 = 0.25;

/// A obra está entre o olho e o alvo? Olhar para a própria obra não conta.
fn tapa(olho: Vec3, alvo: Vec3, m: &Affine3A, (min, max): (Vec3, Vec3)) -> bool {
    let volta = m.inverse();
    let (o, alvo) = (volta.transform_point3(olho), volta.transform_point3(alvo));
    let dentro = alvo.x > min.x && alvo.x < max.x && alvo.z > min.z && alvo.z < max.z;
    !dentro && na_caixa(o, alvo - o, min, max).is_some_and(|t| t < 1.0)
}

/// Raio do sulco da roldana do cesto, em u, e quanto ela gira ao içar uma entrega.
const SULCO: f32 = 0.27;
const ICA: f32 = 3.4;
/// Içada de uma entrega: sobe aos puxões, espera lá em cima e desce. De 0 a 1.
fn ica(desde: f32) -> f32 {
    let puxa = (desde / 1.8).min(1.0);
    (puxa + 0.05 * (puxa * TAU * 3.0).sin()) * (1.0 - degrau(3.0, 4.4, desde))
}

/// Braço da catapulta: dispara num estalo e volta devagar.
fn braco(desde: f32) -> f32 {
    if desde < 0.12 { desde / 0.12 * 1.25 } else { 1.25 * (1.0 - degrau(0.4, 2.2, desde)) }
}

/// Um vaga-lume voando, com as asas batendo e a luz que ele carrega.
pub fn vagalume(cena: &mut Cena, peca: &Peca, p: Vec3, giro: f32, forca: f32, t: f32, escala: f32) {
    let m = onde(p, giro, escala);
    // Uma asa para cima, outra para baixo, a cada quadro da animação.
    let bate = if (t * QPS).round() as i64 % 2 == 0 { 0.65 } else { -0.35 };
    cena.corpos.push(Corpo { aceso: forca, sombra: false, ..Corpo::novo(peca.id, m) });
    for x in &peca.partes {
        let lado = if x.nome.ends_with("_e") { 1.0 } else { -1.0 };
        let local = Affine3A::from_rotation_translation(Quat::from_axis_angle(x.eixo, bate * lado), x.pivo);
        cena.corpos.push(Corpo { aceso: forca, sombra: false, ..Corpo::novo(x.id, m * local) });
    }
    cena.lampadas.extend(peca.luzes.iter().map(|l| lampada(l, &m, forca, t)));
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::camera::{INICIO, LONGE, Olhar, Orbita, PERTO};

    fn arvore(p: Vec2, escala: f32) -> Fixo {
        Fixo { corpo: Corpo::novo(Id(0), Affine3A::IDENTITY), nome: "arvore_a", p, giro: 0.0, escala, raio: 3.0, copa: 2.6 * escala, alta: true }
    }

    #[test]
    fn em_tela_larga_a_arvore_da_beira_ainda_conta_como_vista() {
        let c = Orbita::nova(INICIO).camera(0.0, 0.0);
        let direita = (c.alvo - c.olho).cross(Vec3::Y).normalize();
        for aspecto in [1.78, 21.0 / 9.0] {
            // Do meio para o lado, na altura do que se olha, até sair da tela.
            for p in (0..80).map(|k| c.alvo + direita * (k as f32 * 0.25)) {
                let f = arvore(vec2(p.x, p.z), 1.0);
                let na_tela = c.na_tela(p, aspecto).is_some_and(|(uv, _)| (uv.x - 0.5).abs() < 0.5);
                assert!(!na_tela || f.vista(&c, aspecto).1, "a {:.1} do meio, numa tela {aspecto:.2}", p.distance(c.alvo));
            }
        }
    }

    #[test]
    fn pe_do_tufo_escurece_o_chao_sem_virar_buraco() {
        let mut m = vec![[9, 200, 30, 255]; (M * M) as usize];
        let p = Planta { tipo: 0, p: vec3(3.0, 0.4, -5.0), escala: 1.0, cor: Vec3::ONE, giro: 0.0 };
        let j = janela(M, TUDO);
        assentar(&mut m, j, &p);
        let mut perto = 255;
        cada_ponto(vec2(3.0, -5.0), 2.0, j, |k, q| {
            assert_eq!(m[k][..3], [9, 200, 30], "só a sombra muda");
            match q.distance(vec2(3.0, -5.0)) {
                d if d < 0.1 => perto = perto.min(m[k][3]),
                d if d > 0.4 => assert_eq!(m[k][3], 255, "escureceu a {d:.2} do pé"),
                _ => {}
            }
        });
        assert!((170..200).contains(&perto), "no pé: {perto}");
        (0..40).for_each(|_| assentar(&mut m, j, &p));
        assert!(m.iter().all(|c| c[3] as f32 >= PENUMBRA), "tufo sobre tufo abriu um buraco preto");
    }

    #[test]
    fn camera_recua_sem_tronco_na_frente() {
        const DT: f32 = 1.0 / 60.0;
        let fim_da_abertura = crate::titulo::ABERTURA[4].ate;
        for semente in 1..9 {
            let mapa = Mapa::novo(semente);
            for (de, ate) in [(fim_da_abertura, INICIO), (Olhar { dist: PERTO, ..INICIO }, INICIO), (INICIO, Olhar { dist: LONGE, ..INICIO })] {
                let mut arvores: Vec<Fixo> = mapa.arvores.iter().map(|a| arvore(a.p, a.escala)).collect();
                let mut orb = Orbita::nova(de);
                arvores.iter_mut().for_each(|f| f.esmaecer(&orb.camera(0.0, 0.0), &orb.destino(), 1.78, 1.0));
                orb.quer = ate;
                for quadro in 0..60 {
                    orb.passar(DT, &mapa, None);
                    let c = orb.camera(0.0, 0.0);
                    for f in &mut arvores {
                        f.esmaecer(&c, &orb.destino(), 1.78, 1.0 - (-7.0 * DT).exp());
                        // O miolo do tronco, do chão a 20 u, no meio da tela e bem antes do que se olha.
                        let tapa = (0..20).filter_map(|y| c.na_tela(vec3(f.p.x, y as f32, f.p.y), 1.78)).any(|(uv, d)| (uv - 0.5).abs().max_element() < 0.4 && d < c.olho.distance(c.alvo) * 0.7);
                        assert!(!tapa || f.corpo.opacidade < 0.1, "vila {semente}, de {} a {}, quadro {quadro}: tronco em {} com {:.2}", de.dist, ate.dist, f.p, f.corpo.opacidade);
                    }
                }
            }
        }
    }
}
