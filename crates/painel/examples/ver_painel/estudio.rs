//! A vila fotografada uma vez e guardada em disco: o fundo de cada tela e as figuras da interface.
use forja::modelo::Modelo;
use forja::prelude::Malha;
use forja::ruido::{Dado, degrau};
use glam::{Affine3A, Quat, Vec2, Vec3, vec2, vec3};
use motor::{Camera, Cena, Clima, Corpo, Id, Motor, Planta, Reserva, Terreno};
use gente::Aparencia;
use painel::{Alvo, ICONES, Olhar, figura};
use simula::mapa::{AGUA, LADO, MARGEM};
use simula::{Adorno, ENFEITES, Fazer, Gnomo, Meia, Mundo, OBRAS, Praga, Tipo, rumo};
use std::collections::{BTreeMap, HashMap};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

/// Um modelo na reserva. A malha já foi para lá: aqui ficam as partes, as luzes e o tamanho.
struct Pronto {
    ids: Vec<Id>,
    m: Modelo,
    limites: (Vec3, Vec3),
}
pub struct Acervo(HashMap<String, Pronto>);

fn ladrao(q: Meia) -> String {
    format!("ladrao_{q:?}").to_lowercase()
}
/// Nome do modelo e da figura deste morador.
pub fn rosto(g: &Gnomo) -> String {
    format!("rosto_{}_{}", g.semente, g.fase() as u8)
}
/// O corpo que `jogo::atores` dá a este morador, menos o gorro de herança: a foto tem de combinar com o nome.
fn aparencia(g: &Gnomo) -> Aparencia {
    use gente::{Fase, Jeito, Pelo};
    const JEITOS: [Jeito; 8] = [Jeito::Dorminhoco, Jeito::Teimoso, Jeito::Fingido, Jeito::Fujao, Jeito::Tagarela, Jeito::Caprichoso, Jeito::DoContra, Jeito::Medroso];
    let fase = [Fase::Crianca, Fase::Adulto, Fase::Velho][g.fase() as usize];
    let a = Aparencia::sortear(JEITOS[g.jeito as usize], fase, g.semente);
    let pelo = match a.pelo {
        _ if g.tranca => Pelo::Tranca,
        Pelo::Tranca if fase == Fase::Crianca => Pelo::Nenhum,
        Pelo::Tranca => Pelo::Longa,
        p => p,
    };
    Aparencia { pelo, ..a }
}

fn esculpir(gente: &BTreeMap<String, Aparencia>) -> (Acervo, Reserva) {
    type Fonte<'a> = (String, Box<dyn Fn() -> Modelo + Sync + 'a>);
    let t = Instant::now();
    let mut prontos = [casas::CATALOGO, postos::CATALOGO, praca::CATALOGO, mata::CATALOGO, engenhocas::CATALOGO, gente::CATALOGO, quintal::CATALOGO].concat();
    prontos.retain(|(n, _)| ICONES.iter().all(|(novo, _)| novo != n));
    prontos.extend(ICONES);
    let mut fontes: Vec<Fonte> = prontos.into_iter().map(|(n, f)| (n.to_string(), Box::new(f) as _)).collect();
    fontes.extend(gente.iter().map(|(n, a)| (n.clone(), Box::new(|| Modelo::novo("morador", gente::gnomo(a))) as _)));
    let (vez, feitos) = (AtomicUsize::new(0), Mutex::new(vec![]));
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                while let Some((nome, f)) = fontes.get(vez.fetch_add(1, Relaxed)) {
                    let m = f();
                    feitos.lock().unwrap().push((nome.to_string(), m));
                }
            });
        }
    });
    let mut r = Reserva::default();
    let mut a = HashMap::new();
    for (nome, mut m) in feitos.into_inner().unwrap() {
        let (ids, limites) = (r.guardar_varias(&vitrine::malhas(&m)), m.montada(0.0).limites());
        m.malha = Malha::nova();
        m.partes.iter_mut().for_each(|p| p.malha = Malha::nova());
        a.insert(nome, Pronto { ids, m, limites });
    }
    for (nome, f, _) in mata::MIUDO {
        let m = Modelo::novo(nome, f());
        a.insert(nome.to_string(), Pronto { ids: vec![r.guardar(&m.malha)], limites: m.malha.limites(), m });
    }
    println!("{} modelos esculpidos em {:.1?}", a.len(), t.elapsed());
    (Acervo(a), r)
}

/// Chão, água e mato da vila, mais simples que os do jogo.
fn terreno(m: &Mundo) -> Terreno {
    const N: u32 = 193;
    const M: u32 = 512;
    let ponto = |k: u32, n: u32, meio: f32| ((vec2((k % n) as f32, (k / n) as f32) + meio) / (n as f32 - 1.0 + 2.0 * meio) - 0.5) * LADO;
    let (mut agua, mut agua_i) = (vec![], vec![]);
    let r = &m.mapa.riacho;
    let mut andou = 0.0;
    for k in 0..r.len() {
        let dir = (r[(k + 1).min(r.len() - 1)] - r[k.saturating_sub(1)]).normalize_or(Vec2::Y);
        andou += r[k].distance(r[k.saturating_sub(1)]);
        for c in 0..7u32 {
            let lado = (c as f32 / 3.0 - 1.0) * MARGEM * 2.1;
            let q = r[k] + dir.perp() * lado;
            agua.push([q.x, AGUA, q.y, dir.x, dir.y, andou, lado]);
            if k + 1 < r.len() && c < 6 {
                let i = k as u32 * 7 + c;
                agua_i.extend([i, i + 7, i + 8, i, i + 8, i + 1]);
            }
        }
    }
    let mascara = (0..M * M)
        .map(|k| {
            let p = ponto(k, M, 0.5);
            let [t, r, f] = m.mapa.solo(p);
            let ao = m.lugares.iter().map(|l| 0.45 + 0.55 * degrau(l.tipo.raio() * 0.55, l.tipo.raio() + 0.6, l.p.distance(p))).fold(1.0, f32::min);
            [t, r, f, ao].map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8)
        })
        .collect();
    Terreno { lado: LADO, n: N, altura: (0..N * N).map(|k| m.mapa.altura(ponto(k, N, 0.0))).collect(), m: M, mascara, agua, agua_i }
}

fn mato(m: &Mundo, a: &Acervo) -> (Vec<(Id, bool)>, Vec<Planta>) {
    let (mut tipos, mut plantas) = (vec![], vec![]);
    for (tipo, (nome, _, dens)) in mata::MIUDO.iter().enumerate() {
        tipos.push((a.0[*nome].ids[0], false));
        let mut d = Dado::novo(tipo as u64 * 131 + 7);
        for _ in 0..(dens * 3000.0) as u32 {
            let p = rumo(d.f() * 360.0) * d.f().sqrt() * 31.0;
            let [_, relva, folha] = m.mapa.solo(p);
            let gosto = match nome.split('_').next() {
                Some("grama") => relva * relva * 0.8 + folha * 0.1,
                Some("trevo" | "flor") => relva * 0.4,
                Some("capim" | "samambaia" | "folhagem") => folha * 0.5,
                _ => folha * 0.9 + relva * 0.05,
            };
            let livre = m.mapa.dist_riacho(p) > MARGEM + 0.12 && m.lugares.iter().all(|l| l.p.distance(p) > l.tipo.raio() * 0.75);
            if livre && d.f() < gosto {
                plantas.push(Planta { tipo: tipo as u16, p: vec3(p.x, m.mapa.altura(p) - 0.01, p.y), escala: d.entre(0.75, 1.2), cor: Vec3::splat(d.entre(0.85, 1.15)), giro: d.f() * std::f32::consts::TAU });
            }
        }
    }
    (tipos, plantas)
}

fn compor(m: &Mundo, a: &Acervo, camera: Camera) -> Cena {
    let mut c = Cena::nova(camera, Clima::da_hora(m.relogio().rem_euclid(24.0)));
    let noite = c.clima.noite > 0.4;
    let (olho, alvo) = (vec2(camera.olho.x, camera.olho.z), vec2(camera.alvo.x, camera.alvo.z));
    let mut por = |nome: &str, p: Vec2, giro: f32, escala: f32, aceso: bool| {
        if let Some(x) = a.0.get(nome) {
            let onde = Affine3A::from_scale_rotation_translation(Vec3::splat(escala), Quat::from_rotation_y(giro.to_radians()), vec3(p.x, m.mapa.altura(p), p.y));
            vitrine::por(&mut c, &x.m, &x.ids, onde, aceso, 20.0);
        }
    };
    // Árvore entre a câmera e a vila sai da frente, como no jogo.
    for e in m.mapa.arvores.iter().filter(|e| (e.p - olho).dot(alvo - olho) / (alvo - olho).length() > olho.distance(alvo) - 4.0 || e.p.distance(olho) > 40.0) {
        por(e.nome, e.p, e.giro, e.escala, false);
    }
    for e in &m.mapa.enfeites {
        por(e.nome, e.p, e.giro, e.escala, noite);
    }
    for (p, giro, nome) in m.mapa.assentos() {
        por(nome, p, giro + 180.0, 1.0, false);
    }
    for l in &m.lugares {
        let fogo = l.tipo == Tipo::Fogueira;
        por(if fogo { "fogueira_acesa" } else { l.tipo.modelo() }, l.p, l.giro, 1.0, fogo || noite && l.aceso);
    }
    for g in m.gnomos.iter().filter(|g| a_vista(g)) {
        por(&rosto(g), g.p, g.giro, 1.0, false);
    }
    for l in &m.ladroes {
        por(&ladrao(l.meia), l.p, l.giro, 1.0, false);
    }
    c
}

pub fn a_vista(g: &Gnomo) -> bool {
    !matches!(g.fazer, Fazer::Dormir(Some(_)) | Fazer::Fora | Fazer::Levado(_) | Fazer::Esconder(_))
}

/// A câmera do jogo: ponto do chão, distância, giro e graus a mais de inclinação.
#[derive(Clone, Copy)]
pub struct Mirada(pub f32, pub f32, pub f32, pub f32, pub f32);
impl Mirada {
    fn camera(self, m: &Mundo) -> Camera {
        let Mirada(x, z, dist, giro, tomba) = self;
        let perto = 1.0 - ((dist - 8.0) / 38.0).clamp(0.0, 1.0);
        let inclina = (43.0 - 20.0 * perto.powf(1.3) + tomba).clamp(8.0, 70.0);
        let mut c = Camera::em_volta(vec3(x, m.mapa.altura(vec2(x, z)) + 0.45 + 0.4 * perto, z), dist, giro, inclina, 29.0);
        c.desfoque = 0.35 + 0.65 * perto.powf(0.8);
        c
    }
}

/// Uma hora da vila, vista de um lugar.
pub struct Fundo {
    pub nome: &'static str,
    pub m: Mundo,
    pub camera: Camera,
    pub topos: Vec<(Alvo, Vec3)>,
}
impl Fundo {
    pub fn novo(nome: &'static str, m: Mundo, olhar: impl Fn(&Mundo) -> Mirada) -> Fundo {
        let camera = olhar(&m).camera(&m);
        let alto = |p: Vec2, y: f32| vec3(p.x, m.mapa.altura(p) + y, p.y);
        let topos = (m.gnomos.iter().filter(|g| a_vista(g)).map(|g| (Alvo::Gnomo(g.id), alto(g.p, 1.35))))
            .chain(m.ladroes.iter().map(|l| (Alvo::Ladrao(l.id), alto(l.p, 1.35))))
            .chain(m.lugares.iter().map(|l| (Alvo::Lugar(l.id), alto(l.p, 0.9 + l.tipo.raio()))))
            .collect();
        Fundo { nome, camera, topos, m }
    }
}

/// Vai no fim do arquivo: quem estava onde, ou a cara do morador. A simulação mudou, a foto guardada já não serve.
fn marca(de: &impl std::fmt::Debug) -> Vec<u8> {
    let mut h = DefaultHasher::new();
    format!("{de:?}").hash(&mut h);
    h.finish().to_le_bytes().to_vec()
}

fn arquivo(nome: &str) -> std::path::PathBuf {
    vitrine::pasta().join("cache").join("painel").join(format!("{nome}.bin"))
}

/// Guarda em disco o que ainda não está lá. Abre o motor grande só se faltar alguma coisa.
pub fn preparar(fundos: &[(&Fundo, u32, u32)], refazer: bool) -> HashMap<String, Vec<u8>> {
    let nome = |f: &Fundo, w: u32, h: u32| format!("fundo_{}_{w}x{h}", f.nome);
    let gente: BTreeMap<String, Aparencia> = fundos.iter().flat_map(|f| &f.0.m.gnomos).map(|g| (rosto(g), aparencia(g))).collect();
    let icones = desenhos().map(String::from);
    let retratos = OBRAS.iter().chain(&ENFEITES).map(|f| format!("obra_{:?}", f.tipo)).chain(Meia::TODAS.iter().map(|q| format!("meia_{q:?}")));
    let retratos = retratos.chain(Praga::TODAS.iter().map(|q| format!("praga_{q:?}"))).chain(adornos().map(String::from));
    let mut nomes: BTreeMap<String, Vec<u8>> = icones.chain(retratos).chain(LUVAS.map(String::from)).map(|n| (n, vec![])).collect();
    nomes.extend(fundos.iter().map(|f| (nome(f.0, f.1, f.2), marca(&f.0.topos))));
    nomes.extend(gente.iter().map(|(n, a)| (n.clone(), marca(a))));
    let falta: Vec<&String> = nomes.iter().filter(|(n, marca)| refazer || !std::fs::read(arquivo(n)).is_ok_and(|b| b.ends_with(marca))).map(|x| x.0).collect();
    if !falta.is_empty() {
        println!("refazendo {} imagens", falta.len());
        std::fs::create_dir_all(arquivo("x").parent().unwrap()).unwrap();
        let (a, reserva) = esculpir(&gente);
        let mut mt = vitrine::motor(reserva, 1920, 1080, 1.0);
        let por = |n: &str, px: &[u8]| std::fs::write(arquivo(n), [px, &nomes[n]].concat()).unwrap();
        figuras(&mut mt, &a, &falta, &gente, &por);
        for n in LUVAS.iter().filter(|n| falta.iter().any(|f| f == *n)) {
            por(n, &luva(&mut mt, &a.0[*n]));
        }
        for (f, w, h) in fundos {
            let n = nome(f, *w, *h);
            if falta.contains(&&n) {
                mt.tamanho(*w, *h, 1.0);
                mt.terreno(&terreno(&f.m));
                let (tipos, plantas) = mato(&f.m, &a);
                mt.plantar(tipos, &plantas);
                mt.cortar();
                por(&n, &mt.foto(&compor(&f.m, &a, f.camera), 16));
            }
        }
    }
    nomes.into_keys().map(|n| (n.clone(), std::fs::read(arquivo(&n)).unwrap())).collect()
}

/// Todo modelo que é um desenho da interface.
fn desenhos() -> impl Iterator<Item = &'static str> {
    engenhocas::CATALOGO.iter().chain(quintal::CATALOGO).chain(ICONES).map(|c| c.0).filter(|n| n.starts_with("ico_"))
}
/// Os enfeites de casa que têm um modelo só. Os feitos sob medida aparecem como ícone.
fn adornos() -> impl Iterator<Item = &'static str> {
    Adorno::TODOS.into_iter().map(Adorno::modelo).filter(|n| quintal::CATALOGO.iter().any(|c| c.0 == *n))
}

/// As mesmas fotos que o jogo tira, com os mesmos olhares.
fn figuras(mt: &mut Motor, a: &Acervo, falta: &[&String], gente: &BTreeMap<String, Aparencia>, por: &dyn Fn(&str, &[u8])) {
    let mut custo = vec![];
    let mut tirar = |nome: String, modelo: &str, caixa: Option<(Vec3, Vec3)>, giro: f32, inclina: f32, fov: f32| {
        let Some(p) = a.0.get(modelo).filter(|_| falta.contains(&&nome)) else { return };
        let corpos: Vec<Corpo> = std::iter::once(Corpo::novo(p.ids[0], Affine3A::IDENTITY)).chain(p.m.partes.iter().zip(&p.ids[1..]).filter(|(x, _)| !x.nome.starts_with("asa_")).map(|(x, id)| Corpo::novo(*id, Affine3A::from_translation(x.pivo)))).map(|c| Corpo { aceso: 0.7, ..c }).collect();
        let t = Instant::now();
        let px = figura(mt, &corpos, &[], caixa.unwrap_or(p.limites), Olhar { giro, inclina, fov });
        custo.push(t.elapsed().as_secs_f32() * 1000.0);
        por(&nome, &px);
    };
    for n in desenhos() {
        tirar(n.to_string(), n, None, 14.0, 10.0, 16.0);
    }
    for f in OBRAS.iter().chain(&ENFEITES) {
        tirar(format!("obra_{:?}", f.tipo), f.tipo.modelo(), None, 32.0, 24.0, 20.0);
    }
    for q in Praga::TODAS {
        tirar(format!("praga_{q:?}"), &format!("{q:?}").to_lowercase(), None, 38.0, 26.0, 20.0);
    }
    for n in adornos() {
        tirar(n.to_string(), n, None, 24.0, 14.0, 18.0);
    }
    for q in Meia::TODAS {
        let n = ladrao(q);
        let alto = a.0.get(&n).map_or(1.2, |p| p.limites.1.y);
        tirar(format!("meia_{q:?}"), &n, Some((vec3(-0.5, 0.0, -0.4), vec3(0.5, alto, 0.4))), 16.0, 5.0, 18.0);
    }
    for (n, ap) in gente {
        let d = ap.medidas();
        let meio = vec3(0.0, d.perna + d.tronco + 0.30, 0.0);
        tirar(n.clone(), n, Some((meio - 0.46, meio + 0.46)), 16.0, 5.0, 18.0);
    }
    if custo.len() > 1 {
        // A primeira ainda monta os quadros da foto.
        let (um, resto) = (custo[0], &mut custo[1..]);
        resto.sort_by(f32::total_cmp);
        println!("figura(): primeira {um:.0} ms; depois meio {:.1} ms, pior {:.1} ms, em {} figuras", resto[resto.len() / 2], resto[resto.len() - 1], resto.len());
    }
}

/// Os gestos que aparecem nas fotos: apontando e segurando alguém.
const LUVAS: [&str; 2] = ["mao_aponta", "mao_pinca"];

/// A mão do jogador, com a pose e a câmera de `jogo::figuras::luvas`. Depois da figura vão 8 bytes: o ponto
/// dela que toca a tela, de 0 a 1.
fn luva(mt: &mut Motor, p: &Pronto) -> Vec<u8> {
    const LADO: usize = tela::CELULA as usize;
    const PASSO: usize = 4;
    let m = Affine3A::from_scale_rotation_translation(Vec3::splat(3.0), Quat::from_rotation_x(0.50) * Quat::from_rotation_z(2.55), Vec3::ZERO) * Affine3A::from_translation(vec3(0.12, -1.50, 0.0));
    let clima = Clima { sol: vec3(-0.45, 0.72, 0.62).normalize(), sol_cor: vec3(3.3, 2.85, 2.25), ceu: vec3(0.50, 0.53, 0.60), chao: vec3(0.40, 0.31, 0.24), maciez: 2.0, contraste: 1.15, saturacao: 1.18, sombra_forca: 0.0, ..Clima::estudio() };
    let mut cena = Cena::nova(Camera { olho: Vec3::Z * 34.0, alvo: Vec3::ZERO, fov: 17.0, foco: None, desfoque: 0.0 }, clima);
    cena.corpos.push(Corpo::novo(p.ids[0], m));
    let foto = mt.retrato(&cena, (LADO * PASSO) as u32);
    let soma = |x: usize, y: usize, c: usize| (0..PASSO * PASSO).map(|k| foto[((y * PASSO + k / PASSO) * LADO * PASSO + x * PASSO + k % PASSO) * 4 + c] as usize).sum::<usize>();
    let toque = p.m.pontos.iter().find(|q| q.nome == "toque").unwrap().p;
    let onde = cena.camera.na_tela(m.transform_point3(toque), 1.0).unwrap().0;
    (0..LADO * LADO * 4).map(|k| (soma(k / 4 % LADO, k / 4 / LADO, k % 4) / (PASSO * PASSO)) as u8).chain(onde.to_array().into_iter().flat_map(f32::to_le_bytes)).collect()
}
