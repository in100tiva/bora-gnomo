//! Efeitos de teatro: algodão, faísca, vaga-lume, poeira, folha que cai e letra de feltro.
use crate::acervo::Acervo;
use crate::atores::{Atores, Batida, QPS};
use crate::cenario::{Cenario, vagalume};
use crate::montagem::montar;
use forja::cor;
use forja::ruido::Dado;
use gestos::Gesto;
use glam::{Affine3A, EulerRot, Quat, Vec2, Vec3, Vec4, vec2, vec3, vec4};
use motor::cena::Tipo as Forma;
use motor::{Cena, Corpo, Lampada, Marca, Particula};
use painel::Alvo;
use simula::inseto::{Bote, ESPANTA};
use simula::{Ato, Evento, Fazer, Mundo, Recurso, Tipo, Trama, rumo};
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy)]
struct Grao {
    p: Vec3,
    v: Vec3,
    cor: Vec4,
    tam: f32,
    /// Quanto o tamanho cresce até o fim da vida.
    cresce: f32,
    forma: Forma,
    luz: f32,
    t: f32,
    dura: f32,
    /// Quanto cai (negativo sobe) e quanto o ar segura.
    peso: f32,
    ar: f32,
    giro: f32,
    gira: f32,
    semente: f32,
    /// O que aparece na tela: o algodão só muda 12 vezes por segundo.
    visto: (Vec3, f32, f32),
}

struct Tiro {
    de: Vec3,
    para: Vec3,
    t: f32,
    dura: f32,
    grande: bool,
}
struct Onda {
    p: Vec2,
    raio: f32,
    t: f32,
    dura: f32,
    cor: Vec4,
}

pub struct Efeitos {
    graos: Vec<Grao>,
    tiros: Vec<Tiro>,
    ondas: Vec<Onda>,
    /// Sinal de feltro em cima de alguém: quem, peça e há quanto tempo.
    selos: Vec<(Alvo, &'static str, f32)>,
    /// Quanto falta para cada fonte soltar o próximo grão.
    fontes: HashMap<(u32, u8), f32>,
    dado: Dado,
    tique: f32,
}

const ALGODAO: Vec3 = vec3(0.86, 0.80, 0.70);
const GASOLINA: Vec3 = cor::hex(0xEDA42C);
const TERRA: Vec3 = vec3(0.50, 0.38, 0.26);
const NEVE: Vec3 = vec3(0.90, 0.93, 0.97);
const LASCA: [Vec3; 3] = [cor::hex(0xD9B583), cor::hex(0xC49A66), cor::hex(0xEBD0A2)];
fn luz_de_vagalume() -> Vec3 {
    cor::hex(0xC9F26B)
}

/// Chuva e neve num bloco de céu em volta de onde se olha. Cada pingo cai num lugar do mundo: a câmera anda e ele fica.
fn do_ceu(cena: &mut Cena, m: &Mundo, (chuva, neve): (f32, f32)) {
    const LADO: f32 = 24.0;
    let (t, c, olho, vento) = (cena.t, cena.camera.alvo, cena.camera.olho, cena.vento);
    // A volta `n` do pingo `k`: onde ele cai e o quanto da volta já foi.
    let sorteia = |k: u32, voltas: f32| {
        let s = k as f32;
        let u = t * voltas + (s * 0.549_7).fract();
        let em = |a: f32, b: f32, perto: f32| perto + ((s * a + u.floor() * b).fract() * LADO - perto).rem_euclid(LADO) - LADO * 0.5;
        (vec2(em(0.819_17, 0.3773, c.x), em(0.671_04, 0.2914, c.z)), u.fract())
    };
    // Rente à câmera um pingo viraria um borrão.
    let some = |p: Vec3| ((p.distance(olho) - 2.0) / 3.0).clamp(0.0, 1.0);
    let mut por = |p: Vec3, tam: f32, cor: Vec4, giro: f32, estica: f32| {
        cena.particulas.push(Particula { p, tam, cor: cor.truncate().extend(cor.w * some(p)), tipo: Forma::Cisco, semente: 0.0, luz: 0.0, giro, estica });
    };
    // A gota vem inclinada pelo vento, e o traço dela também.
    let lado = Vec3::Y.cross(olho - c).normalize_or(Vec3::X);
    let deita = vec3(vento.x, 0.0, vento.y) * 0.16;
    for k in 0..(620.0 * chuva) as u32 {
        const ALTO: f32 = 11.0;
        let (q, f) = sorteia(k, 14.0 / ALTO);
        let sobra = (1.0 - f) * ALTO;
        let p = vec3(q.x, m.mapa.altura(q) + sobra, q.y) - deita * sobra;
        por(p, 0.014, vec4(0.86, 0.94, 1.0, 0.62), deita.dot(lado).atan(), 24.0);
    }
    for k in 0..(110.0 * chuva) as u32 {
        let (q, f) = sorteia(k + 1000, 3.4);
        por(vec3(q.x, m.mapa.altura(q).max(simula::mapa::AGUA) + 0.03 + 0.10 * f * (1.0 - f), q.y), 0.022 + 0.06 * f, vec4(0.90, 0.96, 1.0, 0.75 * (1.0 - f)), 0.0, 0.7);
    }
    for k in 0..(420.0 * neve) as u32 {
        const ALTO: f32 = 9.0;
        let s = k as f32;
        let (q, f) = sorteia(k + 2000, (0.9 + 0.5 * (s * 0.37).fract()) / ALTO);
        let sobra = (1.0 - f) * ALTO;
        let p = vec3(q.x + (t * 0.9 + s * 1.7).sin() * 0.35, m.mapa.altura(q) + sobra, q.y + (t * 0.7 + s * 2.3).cos() * 0.30) - deita * sobra * 1.4;
        por(p, 0.020 + 0.022 * (s * 0.618).fract(), vec4(0.94, 0.97, 1.0, 0.95 * (f * 12.0).min(1.0)), 0.0, 1.0);
    }
}

impl Efeitos {
    pub fn novo() -> Efeitos {
        Efeitos { graos: vec![], tiros: vec![], ondas: vec![], selos: vec![], fontes: HashMap::new(), dado: Dado::novo(42), tique: 0.0 }
    }

    fn grao(&mut self, p: Vec3, v: Vec3, cor: Vec3, forma: Forma, tam: f32, dura: f32) -> &mut Grao {
        let d = &mut self.dado;
        let g = Grao { p, v, cor: cor.extend(1.0), tam, cresce: 0.0, forma, luz: 0.0, t: 0.0, dura, peso: 0.0, ar: 1.2, giro: d.f() * TAU, gira: d.entre(-1.0, 1.0), semente: d.f(), visto: (p, tam, 0.0) };
        // Teto para nada sair do controle numa tarde de muita obra.
        if self.graos.len() > 900 {
            self.graos.remove(0);
        }
        self.graos.push(g);
        self.graos.last_mut().unwrap()
    }
    fn para_todo_lado(&mut self, forca: f32, sobe: f32) -> Vec3 {
        let d = &mut self.dado;
        let a = rumo(d.f() * 360.0) * d.entre(0.3, 1.0) * forca;
        vec3(a.x, d.entre(0.3, 1.0) * sobe, a.y)
    }

    /// Tufos de algodão que estufam e murcham.
    pub fn algodao(&mut self, p: Vec3, n: u32, forca: f32, tam: f32, cor: Vec3) {
        for _ in 0..n {
            let v = self.para_todo_lado(forca, forca * 0.8);
            let (t, d) = (self.dado.entre(0.7, 1.2) * tam, self.dado.entre(0.5, 0.9));
            let g = self.grao(p, v, cor, Forma::Algodao, t, d);
            (g.cresce, g.ar, g.peso) = (0.8, 4.0, -0.4);
        }
    }
    /// Pedacinhos que voam e caem: lasca, terra, confete.
    pub fn ciscos(&mut self, p: Vec3, n: u32, forca: f32, cores: &[Vec3], tam: f32) {
        for _ in 0..n {
            let v = self.para_todo_lado(forca, forca * 1.6);
            let c = *self.dado.escolhe(cores);
            let (t, d) = (self.dado.entre(0.6, 1.3) * tam, self.dado.entre(0.6, 1.2));
            let g = self.grao(p, v, c, Forma::Cisco, t, d);
            (g.peso, g.ar, g.gira) = (9.0, 0.8, g.gira * 14.0);
        }
    }
    /// Pontos de luz que sobem e somem.
    pub fn faiscas(&mut self, p: Vec3, n: u32, forca: f32, cor: Vec3, luz: f32) {
        for _ in 0..n {
            let v = self.para_todo_lado(forca, forca * 1.5);
            let (t, d) = (self.dado.entre(0.018, 0.045), self.dado.entre(0.6, 1.6));
            let g = self.grao(p, v, cor, Forma::Ponto, t, d);
            (g.luz, g.peso, g.ar) = (luz, -0.8, 1.6);
        }
    }
    pub fn onda(&mut self, p: Vec2, raio: f32, dura: f32, cor: Vec4) {
        self.ondas.push(Onda { p, raio, t: 0.0, dura, cor });
    }
    pub fn selo(&mut self, quem: Alvo, peca: &'static str) {
        self.selos.retain(|s| s.0 != quem);
        self.selos.push((quem, peca, 0.0));
    }

    pub fn evento(&mut self, e: &Evento, m: &Mundo) {
        let chao = |p: Vec2| vec3(p.x, m.mapa.altura(p), p.y);
        let gnomo = |id: &u32| m.gnomo(*id).map(|g| chao(g.p) + Vec3::Y * g.alto);
        let ladrao = |id: &u32| m.ladroes.iter().find(|l| l.id == *id).map(|l| chao(l.p) + Vec3::Y * l.alto);
        let lugar = |id: &u32| m.lugar(*id).map(|l| (chao(l.p), l.tipo.raio()));
        // No predinho a poeira e a festa são lá em cima, no andar que está chegando.
        let andar = |id: &u32| m.lugar(*id).filter(|l| l.tipo == Tipo::Predio).map_or(0.0, |l| quintal::ANDAR * f32::from(l.nivel + u8::from(l.reforma.is_some())));
        let inseto = |id: &u32| m.insetos.iter().find(|i| i.id == *id).map(|i| chao(i.p) + Vec3::Y * i.alto);
        // Boca da panela, no meio da vila.
        let panela = chao(Vec2::ZERO) + Vec3::Y * 1.1;
        let ouro = cor::hex(0xFFC46B);
        let confete = [cor::FELTRO_VERMELHO, cor::FELTRO_MOSTARDA, cor::FELTRO_AZUL, cor::hex(0xE8DDC4)];
        match e {
            Evento::Cutucou { g, certo } => {
                if let Some(p) = gnomo(g) {
                    self.algodao(p + Vec3::Y * 0.9, 3, 1.4, 0.10, ALGODAO);
                    let c = if *certo { vec4(1.0, 0.80, 0.42, 0.9) } else { vec4(0.9, 0.86, 0.80, 0.5) };
                    self.onda(vec2(p.x, p.z), 0.95, 0.35, c);
                    if *certo {
                        self.faiscas(p + Vec3::Y * 1.0, 9, 1.8, ouro, 2.2);
                    }
                }
            }
            Evento::Achou { g } | Evento::Revelou(g) => {
                if let Some(p) = gnomo(g) {
                    self.ciscos(p + Vec3::Y * 1.2, 16, 2.4, &confete, 0.07);
                    self.selo(Alvo::Gnomo(*g), "ico_exclama");
                }
            }
            Evento::Caiu { g } => {
                if let Some(p) = gnomo(g) {
                    self.algodao(p + Vec3::Y * 0.1, 9, 2.6, 0.17, vec3(0.50, 0.38, 0.26));
                    self.onda(vec2(p.x, p.z), 1.3, 0.4, vec4(0.9, 0.8, 0.65, 0.5));
                }
            }
            Evento::Soltou { g, .. } => {
                if let Some(p) = gnomo(g) {
                    self.algodao(p + Vec3::Y * 0.08, 5, 1.6, 0.12, vec3(0.50, 0.38, 0.26));
                }
            }
            Evento::Molhou { p, .. } => {
                let q = vec3(p.x, simula::mapa::AGUA, p.y);
                for _ in 0..22 {
                    let v = self.para_todo_lado(1.9, 4.6);
                    let t = self.dado.entre(0.03, 0.07);
                    let g = self.grao(q, v, vec3(0.75, 0.90, 0.95), Forma::Ponto, t, 0.9);
                    (g.peso, g.ar, g.luz) = (11.0, 0.4, 0.25);
                }
                self.onda(*p, 1.6, 0.8, vec4(0.85, 0.95, 1.0, 0.7));
            }
            Evento::ObraNova(id) => {
                if let Some((p, r)) = lugar(id) {
                    self.algodao(p + Vec3::Y * (0.1 + andar(id)), 10, 1.4 + r, 0.20, vec3(0.50, 0.38, 0.26));
                }
            }
            Evento::ObraPronta(id) => {
                if let Some((p, r)) = lugar(id) {
                    self.algodao(p + Vec3::Y * (0.4 + andar(id)), 14, 2.0 + r, 0.24, ALGODAO);
                    self.ciscos(p + Vec3::Y * (1.6 + andar(id)), 34, 3.4, &confete, 0.08);
                    self.onda(vec2(p.x, p.z), r + 1.2, 0.6, vec4(1.0, 0.86, 0.55, 0.8));
                }
            }
            Evento::Chegou(id) => {
                if let Some(p) = gnomo(id) {
                    self.ciscos(p + Vec3::Y * 1.4, 26, 2.8, &confete, 0.08);
                }
            }
            Evento::LadraoChegou(_) => {}
            Evento::CutucouLadrao(id) => {
                if let Some(p) = ladrao(id) {
                    self.algodao(p + Vec3::Y * 0.8, 6, 2.0, 0.13, vec3(0.55, 0.50, 0.60));
                    self.onda(vec2(p.x, p.z), 1.0, 0.3, vec4(1.0, 0.45, 0.30, 0.9));
                }
            }
            Evento::Estaca { p, .. } => {
                self.algodao(chao(*p) + Vec3::Y * 0.1, 10, 2.4, 0.17, vec3(0.50, 0.38, 0.26));
                self.onda(*p, 1.4, 0.4, vec4(0.9, 0.8, 0.65, 0.5));
            }
            Evento::LadraoCaiu { l, .. } => {
                self.selo(Alvo::Ladrao(*l), "ico_exclama");
                if let Some(p) = ladrao(l) {
                    self.algodao(p + Vec3::Y * 0.2, 7, 2.2, 0.14, vec3(0.50, 0.42, 0.40));
                }
            }
            Evento::LampiaoApagou(id) => {
                if let Some((p, _)) = lugar(id) {
                    self.algodao(p + Vec3::Y * 1.3, 8, 0.8, 0.13, vec3(0.22, 0.24, 0.34));
                }
            }
            Evento::LampiaoAcendeu(id) => {
                if let Some((p, _)) = lugar(id) {
                    self.faiscas(p + Vec3::Y * 1.3, 14, 1.0, luz_de_vagalume(), 3.0);
                }
            }
            Evento::Tiro { de, para, grande } => {
                let alto = if *grande { 1.6 } else { 1.2 };
                self.tiros.push(Tiro { de: chao(*de) + Vec3::Y * alto, para: chao(*para) + Vec3::Y * 0.6, t: 0.0, dura: if *grande { 0.95 } else { 0.30 }, grande: *grande });
            }
            Evento::Runa(_) => {
                if let Some(l) = m.lugares.iter().find(|l| l.tipo == Tipo::Pedra) {
                    let p = chao(l.p);
                    self.faiscas(p + Vec3::Y * 1.6, 60, 2.6, cor::hex(0x9FE8FF), 4.0);
                    self.onda(l.p, 4.0, 1.1, vec4(0.6, 0.9, 1.0, 0.9));
                }
            }
            Evento::Sino(id) => {
                if let Some((p, _)) = lugar(id) {
                    for k in 0..3 {
                        self.ondas.push(Onda { p: vec2(p.x, p.z), raio: 7.5, t: -0.22 * k as f32, dura: 0.9, cor: vec4(1.0, 0.86, 0.5, 0.6) });
                    }
                }
            }
            Evento::Ultimo { p, .. } => {
                self.faiscas(chao(*p) + Vec3::Y * 0.5, 80, 1.6, ouro, 3.0);
            }
            Evento::Ganhou { r: Recurso::Vagalume, p, alto, .. } => {
                self.faiscas(chao(*p) + Vec3::Y * *alto, 6, 0.7, luz_de_vagalume(), 3.0);
            }
            Evento::Mudou(p) => {
                self.algodao(chao(*p) + Vec3::Y * 0.1, 9, 2.2, 0.16, TERRA);
                self.onda(*p, 1.5, 0.4, vec4(0.9, 0.8, 0.65, 0.5));
            }
            Evento::Enfeitou(id) | Evento::Arrumou(id) | Evento::Remendou(id) => {
                if let Some((p, r)) = lugar(id) {
                    self.ciscos(p + Vec3::Y * 0.8, 16, 2.2, &confete, 0.06);
                    self.onda(vec2(p.x, p.z), r + 0.7, 0.45, vec4(1.0, 0.86, 0.55, 0.7));
                }
            }
            Evento::Varreu(id) => {
                if let Some((p, r)) = lugar(id) {
                    self.algodao(p + Vec3::Y * 0.2, 12, 1.6 + r, 0.18, NEVE);
                }
            }
            Evento::CutucouInseto(id) => {
                if let Some(p) = inseto(id) {
                    self.algodao(p + Vec3::Y * 0.4, 5, 1.8, 0.11, ALGODAO);
                    self.onda(vec2(p.x, p.z), 0.8, 0.3, vec4(1.0, 0.45, 0.30, 0.9));
                }
            }
            Evento::InsetoFugiu { i, p, largou } => {
                self.selo(Alvo::Inseto(*i), "ico_exclama");
                if *largou > 0 {
                    self.ciscos(chao(*p) + Vec3::Y * 0.7, 10, 1.8, &[cor::FELTRO_VERMELHO, cor::hex(0xF1E4CF)], 0.07);
                }
            }
            // Cada dentada solta serragem no pé da parede em que ele rói.
            Evento::Roeu(id) => {
                let boca = m.insetos.iter().find(|i| i.alvo == Some(*id) && i.fazer == Bote::Comer);
                if let Some(p) = boca.map(|i| chao(i.p + rumo(i.giro) * 0.8)) {
                    self.ciscos(p + Vec3::Y * 0.35, 7, 1.7, &LASCA, 0.05);
                }
            }
            Evento::Quebrou(id) => {
                if let Some((p, r)) = lugar(id) {
                    self.algodao(p + Vec3::Y * 0.4, 18, 2.4 + r, 0.26, TERRA);
                    self.ciscos(p + Vec3::Y * 1.2, 34, 3.6, &LASCA, 0.10);
                    self.onda(vec2(p.x, p.z), r + 1.4, 0.5, vec4(1.0, 0.50, 0.32, 0.9));
                }
            }
            Evento::Espantou(id) => {
                if let Some((p, _)) = lugar(id) {
                    self.onda(vec2(p.x, p.z), ESPANTA, 0.7, vec4(1.0, 0.80, 0.42, 0.7));
                }
            }
            Evento::Colheu { p, .. } => self.faiscas(chao(*p) + Vec3::Y * 0.8, 7, 1.0, ouro, 2.2),
            Evento::PanelaNoFogo => {
                self.faiscas(panela - Vec3::Y * 0.6, 40, 1.6, cor::hex(0xFF9A3C), 3.5);
                self.algodao(panela, 8, 1.2, 0.14, vec3(0.72, 0.70, 0.66));
            }
            Evento::Sopa(k) => {
                let boa = simula::sopa::da_sopa(*k).2;
                self.algodao(panela, 16, 2.2, 0.20, if boa { ALGODAO } else { vec3(0.42, 0.50, 0.20) });
                if boa {
                    self.ciscos(panela + Vec3::Y * 0.4, 30, 3.2, &confete, 0.07);
                    self.faiscas(panela, 30, 2.0, ouro, 3.0);
                }
                self.onda(Vec2::ZERO, 5.0, 0.9, if boa { vec4(1.0, 0.86, 0.55, 0.8) } else { vec4(0.60, 0.70, 0.30, 0.7) });
            }
            _ => {}
        }
    }

    /// Poeira, lasca e terra no instante em que o gesto bate.
    pub fn batida(&mut self, b: &Batida) {
        let terra = [cor::hex(0x6B4A30), cor::hex(0x8A6542), cor::hex(0x4C3524)];
        match b.gesto {
            Gesto::Cortar => self.ciscos(b.p + Vec3::Y * 0.5, 5, 2.2, &LASCA, 0.06),
            Gesto::Serrar => self.ciscos(b.p + Vec3::Y * 0.5, 2, 0.9, &LASCA, 0.035),
            // Só se varre neve.
            Gesto::Varrer => self.algodao(b.p + Vec3::Y * 0.05, 2, 1.1, 0.10, NEVE),
            Gesto::Cavucar | Gesto::Colher => self.ciscos(b.p, 4, 1.8, &terra, 0.055),
            Gesto::Descarregar => self.algodao(b.p, 2, 0.7, 0.10, vec3(0.62, 0.50, 0.36)),
            Gesto::Construir => {
                self.ciscos(b.p + Vec3::Y * 0.5, 2, 1.6, &LASCA, 0.045);
                self.algodao(b.p + Vec3::Y * 0.4, 1, 0.8, 0.10, ALGODAO);
            }
            Gesto::Correr => self.algodao(b.p - Vec3::Y * 0.05, 1, 0.5, 0.075, vec3(0.50, 0.38, 0.26)),
            Gesto::Birra => self.algodao(b.p, 2, 0.8, 0.09, vec3(0.50, 0.38, 0.26)),
            // Meia velha solta pó.
            Gesto::Surrar => {
                self.algodao(b.p, 3, 1.3, 0.11, vec3(0.66, 0.60, 0.54));
                self.faiscas(b.p, 3, 1.8, cor::hex(0xFFC46B), 2.4);
            }
            _ => {}
        }
    }

    /// De quanto em quanto tempo uma fonte solta um grão.
    fn hora(&mut self, quem: (u32, u8), cada: f32, dt: f32) -> bool {
        let f = self.fontes.entry(quem).or_insert(cada * 0.5);
        *f -= dt;
        let ja = *f <= 0.0;
        if ja {
            *f += cada;
        }
        ja
    }

    #[allow(clippy::too_many_arguments)]
    pub fn passar(&mut self, dt: f32, m: &Mundo, a: &Acervo, atores: &Atores, cenario: &Cenario, noite: f32, vento: Vec2) {
        for l in m.lugares.iter().filter(|l| l.pronto() && !cenario.sumiu(l.id)) {
            // Chaminé só solta fumaça com gente em casa: de noite, de manhã cedo e no frio. A quebrada não solta.
            let forte = l.tipo == Tipo::Fogueira;
            if !forte && !(l.tipo.casa() && !l.quebrado() && (noite > 0.3 || m.relogio() < 7.5 || m.neve > 0.3)) {
                continue;
            }
            // A do prédio fica no telhado, que sobe com os andares.
            let Some(q) = montar(a, l).iter().find_map(|x| Some(x.m.transform_point3(x.peca.ponto("fumaca")?))) else { continue };
            let casa = crate::cenario::onde(vec3(l.p.x, m.mapa.altura(l.p), l.p.y), l.giro, 1.0);
            let p = casa.transform_point3(q);
            // Os tufos nascem encostados um no outro: separados pareciam um colar de pérolas.
            if self.hora((l.id, 0), if forte { 0.13 } else { 0.30 }, dt) {
                let v = vec3(vento.x * 0.22, if forte { self.dado.entre(0.55, 0.75) } else { self.dado.entre(0.44, 0.58) }, vento.y * 0.22);
                let (c, t) = if forte { (vec3(0.46, 0.43, 0.39), self.dado.entre(0.075, 0.105)) } else { (ALGODAO * (1.0 - 0.45 * noite), self.dado.entre(0.13, 0.20)) };
                // A panela tapa o meio do fogo: o fio de fumaça escapa pela beira, sempre no mesmo canto.
                let fora = if forte { vec2(0.46 + self.dado.mm(0.05), self.dado.mm(0.05) - 0.35) } else { Vec2::ZERO };
                let g = self.grao(p + vec3(fora.x, 0.0, fora.y), v, c, Forma::Algodao, t, if forte { 4.6 } else { 3.6 });
                (g.cresce, g.ar, g.peso) = (if forte { 2.6 } else { 2.0 }, 0.25, -0.04);
            }
            if !forte {
                continue;
            }
            if self.hora((l.id, 1), 0.16, dt) {
                let v = self.para_todo_lado(0.45, 2.0);
                let (t, d) = (self.dado.entre(0.012, 0.030), self.dado.entre(0.7, 1.9));
                let lado = rumo(self.dado.f() * 360.0) * self.dado.entre(0.45, 0.75);
                let g = self.grao(p + vec3(lado.x, -0.6, lado.y), v, cor::hex(0xFF9A3C), Forma::Ponto, t, d);
                (g.luz, g.peso, g.ar) = (3.5, -1.1, 1.0);
            }
            // Vapor da sopa: um fio claro que se desmancha logo.
            if let Some(q) = a.acha(l.modelo()).and_then(|p| p.ponto("panela")).filter(|_| self.hora((l.id, 4), 0.15, dt)) {
                let (x, z, t) = (self.dado.mm(0.07), self.dado.mm(0.07), self.dado.entre(0.03, 0.045));
                let g = self.grao(casa.transform_point3(q) + vec3(x, -0.05, z), vec3(vento.x * 0.10, 0.42, vento.y * 0.10), vec3(0.72, 0.70, 0.66), Forma::Algodao, t, 1.5);
                (g.cresce, g.ar, g.peso) = (1.3, 0.4, -0.05);
            }
        }
        for l in m.ladroes.iter().filter(|l| l.meia == simula::Meia::Chule && !matches!(l.fazer, Trama::Espiar)) {
            if self.hora((l.id, 2), 0.30, dt) {
                let p = vec3(l.p.x, m.mapa.altura(l.p) + 1.1, l.p.y);
                let v = self.para_todo_lado(0.5, 0.6);
                let g = self.grao(p, v, vec3(0.42, 0.50, 0.20), Forma::Algodao, 0.16, 2.2);
                (g.cresce, g.ar, g.peso) = (1.4, 0.6, -0.08);
            }
        }
        for l in m.ladroes.iter().filter(|l| atores.passo > 0.0 && (l.estaca.is_some() || l.molhado > 0.0)) {
            let pe = vec3(l.p.x, m.mapa.altura(l.p) + l.alto, l.p.y);
            if let (Some((Ato::Gasolina, s)), Some(bico)) = (l.ato(), m.do_galao(l).and_then(|id| atores.bico(id, a))) {
                // Quadros desde a jogada: o jorro voa, estala no peito dele e, com o galão de boca para baixo, sai o resto.
                let q = (s - gestos::batida(Gesto::Encharcar).unwrap_or(0.0)).rem_euclid(gestos::duracao(Gesto::Encharcar)) * QPS;
                if q < 4.0 && self.hora((l.id, 5), 0.02, dt) {
                    for _ in 0..3 {
                        let d = &mut self.dado;
                        let (peito, voa, tam, k) = (pe + vec3(d.mm(0.10), d.entre(0.60, 0.92), d.mm(0.10)), d.entre(0.24, 0.30), d.entre(0.060, 0.095), d.entre(0.0, 0.02));
                        let v = (peito - bico) / voa + Vec3::Y * 5.5 * voa;
                        let x = self.grao(bico + v * k, v, GASOLINA, Forma::Cisco, tam, 0.9);
                        // Já nasce do tamanho final, para o jorro sair inteiro do bico.
                        (x.peso, x.ar, x.t) = (11.0, 0.0, 0.1);
                    }
                }
                if (3.0..8.0).contains(&q) && self.hora((l.id, 7), 0.02, dt) {
                    let (v, y, tam) = (self.para_todo_lado(1.5, 2.3), self.dado.entre(0.60, 0.95), self.dado.entre(0.032, 0.060));
                    let x = self.grao(pe + Vec3::Y * y + v.with_y(0.0) * 0.1, v, GASOLINA, Forma::Cisco, tam, 0.7);
                    (x.peso, x.ar) = (11.0, 0.4);
                }
                if (5.0..9.0).contains(&q) && self.hora((l.id, 5), 0.05, dt) {
                    let (v, tam) = (vec3(self.dado.mm(0.15), -0.3, self.dado.mm(0.15)), self.dado.entre(0.035, 0.055));
                    let x = self.grao(bico, v, GASOLINA, Forma::Cisco, tam, 0.6);
                    (x.peso, x.ar) = (11.0, 0.0);
                }
            }
            // E pinga, na estaca e na fuga.
            if l.molhado > 0.2 && self.hora((l.id, 6), 0.09 / l.molhado, dt) {
                let d = &mut self.dado;
                let (p, tam) = (pe + vec3(d.mm(0.24), d.entre(0.25, 0.9), d.mm(0.24)), d.entre(0.034, 0.056));
                let x = self.grao(p, Vec3::ZERO, GASOLINA, Forma::Cisco, tam, 0.6);
                (x.peso, x.ar) = (9.0, 0.2);
            }
        }
        for g in m.gnomos.iter().filter(|g| g.fazer == Fazer::Despedir) {
            if self.hora((g.id, 3), 0.07, dt) {
                let q = rumo(self.dado.f() * 360.0) * self.dado.f().sqrt() * 2.4;
                let p = vec3(g.p.x + q.x, m.mapa.altura(g.p) + 0.1, g.p.y + q.y);
                let (t, c) = (self.dado.entre(0.020, 0.050), if self.dado.chance(0.5) { cor::hex(0xFFD48A) } else { luz_de_vagalume() });
                let k = self.grao(p, vec3(0.0, 0.5, 0.0), c, Forma::Ponto, t, 4.5);
                (k.luz, k.peso, k.ar) = (3.0, -0.12, 0.1);
            }
        }

        let antes = (self.tique * QPS).floor();
        self.tique += dt;
        let bate = (self.tique * QPS).floor() > antes;
        for g in &mut self.graos {
            g.t += dt;
            g.v *= (-g.ar * dt).exp();
            g.v.y -= g.peso * dt;
            g.p += g.v * dt;
            g.giro += g.gira * dt;
            if bate || g.forma != Forma::Algodao {
                let f = (g.t / g.dura).min(1.0);
                // Nasce estufando e morre murchando: algodão não fica transparente.
                let vida = (f * 9.0).min(1.0) * (1.0 - f * f * f);
                g.visto = (g.p, g.tam * (1.0 + g.cresce * f) * vida.max(0.0), g.giro);
            }
        }
        self.graos.retain(|g| g.t < g.dura);
        self.ondas.iter_mut().for_each(|o| o.t += dt);
        self.ondas.retain(|o| o.t < o.dura);
        self.selos.iter_mut().for_each(|s| s.2 += dt);
        self.selos.retain(|s| s.2 < 1.3);
        self.tiros.iter_mut().for_each(|t| t.t += dt);
        let caiu: Vec<Tiro> = self.tiros.extract_if(.., |t| t.t >= t.dura).collect();
        for t in caiu {
            let n = if t.grande { 14 } else { 5 };
            self.algodao(t.para, n, if t.grande { 3.4 } else { 1.8 }, if t.grande { 0.26 } else { 0.12 }, ALGODAO);
            self.onda(vec2(t.para.x, t.para.z), if t.grande { 2.4 } else { 0.8 }, 0.35, vec4(1.0, 0.85, 0.6, 0.7));
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn compor(&self, cena: &mut Cena, m: &Mundo, a: &Acervo, atores: &Atores, noite: f32, cai: (f32, f32), t12: f32, giro_cam: f32) {
        let t = cena.t;
        do_ceu(cena, m, cai);
        cena.particulas.extend(self.graos.iter().map(|g| {
            let (p, tam, giro) = g.visto;
            let some = if g.forma == Forma::Algodao { 1.0 } else { (1.0 - g.t / g.dura).powf(0.6) };
            Particula { p, tam, cor: g.cor.truncate().extend(some), tipo: g.forma, semente: g.semente, luz: g.luz * some, giro, estica: 1.0 }
        }));
        cena.marcas.extend(self.ondas.iter().filter(|o| o.t >= 0.0).map(|o| Marca::Onda { p: o.p, raio: o.raio, f: o.t / o.dura, cor: o.cor }));

        // Vaga-lumes da mata: quanto mais guardados na vila, mais aparecem por perto.
        if noite > 0.05 {
            let n = 16 + m.estoque[Recurso::Vagalume as usize].min(26);
            for k in 0..n {
                let s = k as f32;
                let q = rumo(s * 137.5) * (5.0 + 17.0 * (s * 0.618).fract().sqrt()) + vec2((t * 0.23 + s * 1.7).sin(), (t * 0.19 + s * 2.3).cos()) * 1.7;
                let y = m.mapa.altura(q) + 0.8 + (s * 0.37).fract() * 1.6 + 0.5 * (t * 0.5 + s).sin();
                let pisca = ((t * 1.1 + s * 2.1).sin() * 0.5 + 0.5).powi(3) * noite;
                if pisca > 0.02 {
                    cena.particulas.push(Particula { p: vec3(q.x, y, q.y), tam: 0.050, cor: luz_de_vagalume().extend(pisca), tipo: Forma::Ponto, semente: (s * 0.17).fract(), luz: 5.0 * pisca, giro: 0.0, estica: 1.0 });
                }
            }
        }
        // De dia, pó dourado parado na luz em volta de onde se olha.
        let c = cena.camera.alvo;
        let dia = (1.0 - noite) * (1.0 - cai.0.max(cai.1));
        for k in 0..(34.0 * dia) as u32 {
            let s = k as f32;
            let q = c + vec3(((s * 0.618).fract() - 0.5) * 17.0 + (t * 0.11 + s).sin(), 0.5 + (s * 0.381 + t * 0.013).fract() * 3.6, ((s * 0.754).fract() - 0.5) * 15.0 + (t * 0.09 + s * 1.3).cos());
            let f = ((t * 0.5 + s * 1.9).sin() * 0.5 + 0.5).powi(2);
            cena.particulas.push(Particula { p: q, tam: 0.014, cor: vec4(1.0, 0.86, 0.60, 0.55 * f), tipo: Forma::Ponto, semente: (s * 0.31).fract(), luz: 0.9 * f * dia, giro: 0.0, estica: 1.0 });
        }

        if let Some(bicho) = a.acha("vagalume") {
            for (k, s) in m.soltos.iter().enumerate() {
                let k = k as f32;
                let q = vec2(s.x, s.y) + vec2((t * 1.3 + k).sin(), (t * 1.1 + k * 2.0).cos()) * 0.55;
                let p = vec3(q.x, m.mapa.altura(q) + 1.25 + 0.2 * (t * 2.3 + k).sin(), q.y);
                vagalume(cena, bicho, p, (t * 40.0 + k * 90.0) % 360.0, (s.z / 3.0).min(1.0), t, 1.0);
            }
            // Dois vêm ver o castigo por cima dos chapéus, e é a luz deles que mostra a cena no escuro.
            for l in m.ladroes.iter().filter(|l| l.fazer == Trama::Estaca).chain(&atores.vazias) {
                let f = noite * if l.fazer == Trama::Estaca { (l.t / 1.2).min(1.0) } else { 1.0 - l.t / 2.2 };
                let Some((estaca, giro)) = l.estaca.filter(|_| f > 0.02) else { continue };
                for k in [-1.0, 1.0] {
                    let q = estaca + rumo(giro + k * 34.0) * 1.30 + vec2((t * 1.3 + k).sin(), (t * 1.1 + k * 2.0).cos()) * 0.18;
                    let p = vec3(q.x, m.mapa.altura(q) + 2.15 + 0.12 * (t * 2.3 + k).sin(), q.y);
                    vagalume(cena, bicho, p, giro + 180.0 + k * 34.0, f, t, 1.0);
                    cena.lampadas.push(Lampada { p, cor: vec3(1.0, 0.82, 0.42) * 2.6 * f, raio: 4.5 });
                }
            }
        }
        // Estrelas em volta da cabeça de quem caiu.
        for l in m.ladroes.iter().filter(|l| matches!(l.fazer, Trama::Tonto | Trama::Pego)) {
            let Some(p) = atores.topo(Alvo::Ladrao(l.id)) else { continue };
            for k in 0..4 {
                let r = t12 * 5.0 + k as f32 * TAU / 4.0;
                cena.particulas.push(Particula { p: p + vec3(0.34 * r.cos(), 0.05 * (r * 2.0).sin() - 0.12, 0.34 * r.sin()), tam: 0.045, cor: vec4(1.0, 0.78, 0.36, 1.0), tipo: Forma::Ponto, semente: 0.0, luz: 2.6, giro: 0.0, estica: 1.0 });
            }
        }
        self.folhas(cena, m, a, t12);
        self.letras(cena, m, a, atores, t12, giro_cam);

        for x in &self.tiros {
            let f = x.t / x.dura;
            let sobe = if x.grande { 5.2 } else { 0.8 };
            let p = x.de.lerp(x.para, f) + Vec3::Y * sobe * 4.0 * f * (1.0 - f);
            if let Some(b) = a.acha(if x.grande { "bola_algodao" } else { "bolota" }) {
                let q = Quat::from_euler(EulerRot::XYZ, x.t * 13.0, x.t * 7.0, 0.0);
                cena.corpos.push(Corpo::novo(b.id, Affine3A::from_scale_rotation_translation(Vec3::splat(if x.grande { 1.0 } else { 0.7 }), q, p)));
            }
        }
    }

    /// Folhas secas que descem balançando, ficam um pouco no chão e somem.
    fn folhas(&self, cena: &mut Cena, m: &Mundo, a: &Acervo, t12: f32) {
        const VOLTA: f32 = 13.0;
        for k in 0..9u32 {
            let u = t12 / VOLTA + k as f32 * 0.137;
            let mut d = Dado::novo((u.floor() as u64) * 97 + k as u64);
            let Some(peca) = a.acha(["folha_voa_a", "folha_voa_b", "folha_voa_c"][k as usize % 3]) else { return };
            let c = cena.camera.alvo;
            let pouso = vec2(c.x, c.z) + rumo(d.f() * 360.0) * d.f().sqrt() * 13.0;
            let f = u.fract() / 0.72;
            let fase = d.f() * TAU;
            let alto = m.mapa.altura(pouso) + 0.03;
            let (p, q) = if f < 1.0 {
                let largo = 1.0 - f;
                let s = (t12 * 2.1 + fase).sin();
                (vec3(pouso.x + s * 0.9 * largo + cena.vento.x * -4.0 * largo, alto + 9.5 * largo, pouso.y + (t12 * 1.6 + fase).cos() * 0.7 * largo), Quat::from_euler(EulerRot::YXZ, fase + t12 * 0.8, s * 0.8, (t12 * 1.7 + fase).cos() * 0.6))
            } else {
                (vec3(pouso.x, alto, pouso.y), Quat::from_rotation_y(fase))
            };
            // Encolhe ao sumir do chão e quando passa rente à câmera, onde viraria um borrão do tamanho de uma casa.
            let s = 0.95 * (1.0 - ((u.fract() - 0.93) / 0.07).clamp(0.0, 1.0)) * ((p.distance(cena.camera.olho) - 6.0) / 5.0).clamp(0.0, 1.0);
            if s > 0.02 {
                cena.corpos.push(Corpo::novo(peca.id, Affine3A::from_scale_rotation_translation(Vec3::splat(s), q, p)));
            }
        }
    }

    /// "Z" de quem dorme e "!" de quem levou um susto, sempre de frente para a câmera.
    fn letras(&self, cena: &mut Cena, m: &Mundo, a: &Acervo, atores: &Atores, t12: f32, giro_cam: f32) {
        let frente = Quat::from_rotation_y(giro_cam.to_radians());
        let lado = frente * Vec3::X;
        // Ícone de qualquer tamanho vira letra com esta altura.
        let mut por = |nome: &str, p: Vec3, alto: f32, rola: f32| {
            if let Some(i) = a.acha(nome) {
                let s = alto / (i.limites.1.y - i.limites.0.y).max(0.01);
                let q = frente * Quat::from_rotation_x(-0.35) * Quat::from_rotation_z(rola);
                cena.corpos.push(Corpo { sombra: false, ..Corpo::novo(i.id, Affine3A::from_scale_rotation_translation(Vec3::splat(s), q, p)) });
            }
        };
        for g in m.gnomos.iter().filter(|g| matches!(g.fazer, Fazer::Cochilar | Fazer::Dormir(None)) && g.t > 1.2) {
            let Some(topo) = atores.topo(Alvo::Gnomo(g.id)) else { continue };
            for k in 0..2 {
                let u = (t12 / 2.8 + k as f32 * 0.5 + (g.id as f32 * 0.37).fract()).fract();
                let cresce = (PI * u).sin().powf(0.6) * (0.55 + 0.45 * u);
                por("ico_z", topo + lado * (0.18 + 0.42 * u + 0.08 * (u * 9.0).sin()) + Vec3::Y * (1.05 * u - 0.25), 0.36 * cresce, 0.25 * (u * 8.0).sin());
            }
        }
        for (quem, nome, t) in &self.selos {
            let Some(topo) = atores.topo(*quem) else { continue };
            let t = (t * QPS).floor() / QPS;
            // Pula, assenta e some.
            let s = (t * 7.0).min(1.0) * (1.0 + 0.35 * (t * 16.0).cos() * (-t * 6.0).exp()) * (1.0 - ((t - 1.05) / 0.25).clamp(0.0, 1.0));
            por(nome, topo + Vec3::Y * 0.35, 0.62 * s.max(0.01), 0.12 * (t * 9.0).sin());
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use simula::{Lugar, Moldes};

    /// A festa do andar novo é lá em cima, e não no pé do prédio.
    #[test]
    fn festa_do_predinho_sobe_com_os_andares() {
        let mut m = Mundo::novo(3, Moldes::de_teste());
        let p = vec2(-3.0, 9.0);
        for (id, tipo, nivel) in [(900, Tipo::Predio, 3), (901, Tipo::CasaCogumelo, 2)] {
            m.lugares.push(Lugar { nivel, ..Lugar::novo(id, tipo, p, 0.0) });
        }
        let pe = |id: u32| {
            let mut e = Efeitos::novo();
            e.evento(&Evento::ObraPronta(id), &m);
            e.graos.iter().map(|g| g.p.y).fold(f32::MAX, f32::min) - m.mapa.altura(p)
        };
        assert!(pe(900) > quintal::ANDAR * 3.0 && pe(901) < 1.0, "{} no quarto andar, {} na casa", pe(900), pe(901));
    }
}
