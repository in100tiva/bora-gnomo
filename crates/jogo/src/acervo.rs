//! Acervo: constrói cada modelo uma vez, guarda em disco e entrega pronto por nome.
//!
//! O programa não traz nenhum arquivo de modelo: na primeira abertura ele mesmo esculpe tudo, com um
//! arquivo por crate. Quando o código de um crate muda, só os modelos dele são refeitos.
use forja::prelude::*;
use motor::{Id, Reserva, malhas::Pronta};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use simula::{Molde, Moldes};
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

/// Sombra de contato que o modelo deixa no chão, vista de cima. 255 = aberto.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Carimbo {
    pub canto: Vec2,
    pub w: usize,
    pub h: usize,
    #[serde(skip)]
    a: Vec<u8>,
}
/// Lado do ponto do carimbo, em u.
const PONTO: f32 = 0.125;
/// Até onde vai a sombra de contato.
const ALCANCE: f32 = 1.5;

impl Carimbo {
    fn de(m: &Modelo) -> Carimbo {
        let cheia = m.montada(0.0);
        // O que está alto não encosta no chão: a copa da árvore não conta.
        let baixo = || cheia.v.iter().map(|v| v.p).filter(|p| p.y < ALCANCE);
        let (a, b) = baixo().fold((Vec2::MAX, Vec2::MIN), |(a, b), p| (a.min(vec2(p.x, p.z)), b.max(vec2(p.x, p.z))));
        if a.x > b.x {
            return Carimbo::default();
        }
        let (canto, t) = (a - ALCANCE, (b - a + 2.0 * ALCANCE) / PONTO);
        let (w, h) = (t.x as usize + 1, t.y as usize + 1);
        let arv = Arvore::nova(&cheia);
        let a = (0..w * h).into_par_iter().map(|k| (arv.abertura(vec3(canto.x + (k % w) as f32 * PONTO, 0.02, canto.y + (k / w) as f32 * PONTO), Vec3::Y, ALCANCE, false, k as u32) * 255.0) as u8).collect();
        Carimbo { canto, w, h, a }
    }
    /// Quanto do céu um ponto do chão enxerga, 0 a 1, no chão do modelo.
    pub fn abertura(&self, p: Vec2) -> f32 {
        let q = (p - self.canto) / PONTO;
        if q.x < 0.0 || q.y < 0.0 || q.x + 1.0 >= self.w as f32 || q.y + 1.0 >= self.h as f32 {
            return 1.0;
        }
        let (x, y) = (q.x as usize, q.y as usize);
        let v = |i: usize, j: usize| self.a[(y + j) * self.w + x + i] as f32 / 255.0;
        let f = q.fract();
        (v(0, 0) * (1.0 - f.x) + v(1, 0) * f.x) * (1.0 - f.y) + (v(0, 1) * (1.0 - f.x) + v(1, 1) * f.x) * f.y
    }
    /// Raio que cobre o carimbo inteiro, em volta da origem do modelo.
    pub fn raio(&self) -> f32 {
        let b = self.canto + vec2(self.w as f32, self.h as f32) * PONTO;
        self.canto.abs().max(b.abs()).length()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Parte {
    pub nome: String,
    #[serde(skip, default = "sem_id")]
    pub id: Id,
    pub pivo: Vec3,
    pub eixo: Vec3,
    /// Cor média, para pintar por cima.
    pub tom: Vec3,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Luz {
    pub p: Vec3,
    pub cor: Vec3,
    pub raio: f32,
    pub tremula: f32,
}
fn sem_id() -> Id {
    Id(0)
}

/// Um modelo pronto para usar.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Peca {
    pub nome: String,
    #[serde(skip, default = "sem_id")]
    pub id: Id,
    pub partes: Vec<Parte>,
    pub luzes: Vec<Luz>,
    /// Nome, lugar e direção do olhar em graus.
    pub pontos: Vec<(String, Vec3, f32)>,
    pub pegada: Vec<Vec3>,
    pub limites: (Vec3, Vec3),
    pub carimbo: Carimbo,
}

impl Peca {
    pub fn ponto(&self, nome: &str) -> Option<Vec3> {
        self.pontos.iter().find(|p| p.0 == nome).map(|p| p.1)
    }
}

/// Quantas peças já ficaram prontas, para a tela de espera.
#[derive(Default)]
pub struct Progresso {
    pub feitas: AtomicUsize,
    pub total: AtomicUsize,
}

type Receita = (String, Box<dyn Fn() -> Modelo + Send + Sync>);
struct Fonte {
    nome: &'static str,
    chave: &'static str,
    receitas: Vec<Receita>,
}

fn catalogo(c: &'static [Verbete]) -> Vec<Receita> {
    c.iter().map(|&(n, f)| (n.to_string(), Box::new(f) as _)).collect()
}
fn solta(nome: String, f: impl Fn() -> Malha + Send + Sync + 'static) -> Receita {
    (nome, Box::new(move || Modelo::novo("", f())))
}

fn fontes() -> Vec<Fonte> {
    let mut praca = catalogo(praca::CATALOGO);
    praca.extend((0..praca::chamas().len()).map(|k| solta(format!("chama{k}"), move || praca::chamas().swap_remove(k))));
    let mut mata = catalogo(mata::CATALOGO);
    mata.extend(mata::MIUDO.iter().map(|&(n, f, _)| solta(n.to_string(), f)));
    // O mato miúdo tem um lado só, porque o motor o desenha dos dois; a folha solta no ar precisa do avesso.
    mata.extend(mata::MIUDO.iter().filter_map(|&(n, f, _)| Some(solta(format!("folha_voa_{}", n.strip_prefix("folha_seca_")?), move || f().dois_lados()))));
    // A luva e os ladrões são sempre iguais; os gnomos nascem de um sorteio, cada um na sua vez.
    let mut gente = catalogo(gente::CATALOGO);
    gente.retain(|r| !r.0.starts_with("gnomo_"));
    vec![
        Fonte { nome: "gente", chave: env!("CHAVE_GENTE"), receitas: gente },
        Fonte { nome: "casas", chave: env!("CHAVE_CASAS"), receitas: catalogo(casas::CATALOGO) },
        Fonte { nome: "postos", chave: env!("CHAVE_POSTOS"), receitas: catalogo(postos::CATALOGO) },
        Fonte { nome: "praca", chave: env!("CHAVE_PRACA"), receitas: praca },
        Fonte { nome: "mata", chave: env!("CHAVE_MATA"), receitas: mata },
        Fonte { nome: "engenhocas", chave: env!("CHAVE_ENGENHOCAS"), receitas: catalogo(engenhocas::CATALOGO) },
        Fonte { nome: "quintal", chave: env!("CHAVE_QUINTAL"), receitas: catalogo(quintal::CATALOGO) },
        Fonte { nome: "icones", chave: env!("CHAVE_PAINEL"), receitas: catalogo(painel::ICONES) },
        Fonte { nome: "letreiro", chave: env!("CHAVE_LETREIRO"), receitas: catalogo(letreiro::CATALOGO) },
    ]
}

/// Cor média de uma malha; branco se ela é vazia.
fn tom(m: &Malha) -> Vec3 {
    if m.v.is_empty() { Vec3::ONE } else { m.v.iter().map(|v| v.cor).sum::<Vec3>() / m.v.len() as f32 }
}

/// Constrói um modelo e devolve a ficha e as malhas (a principal e as partes).
fn fabricar(nome: &str, f: &(dyn Fn() -> Modelo + Send + Sync)) -> (Peca, Vec<Pronta>) {
    let m = f();
    let malhas = std::iter::once(&m.malha).chain(m.partes.iter().map(|p| &p.malha)).map(Pronta::de).collect();
    let p = Peca {
        nome: nome.to_string(),
        id: sem_id(),
        partes: m.partes.iter().map(|p| Parte { nome: p.nome.to_string(), id: sem_id(), pivo: p.pivo, eixo: p.eixo.normalize_or(Vec3::Y), tom: tom(&p.malha) }).collect(),
        luzes: m.luzes.iter().map(|l| Luz { p: l.p, cor: l.cor * l.forca, raio: l.raio, tremula: l.tremula }).collect(),
        pontos: m.pontos.iter().map(|p| (p.nome.to_string(), p.p, p.giro)).collect(),
        limites: m.montada(0.0).limites(),
        // Ferramenta, carga, ícone e planta não pisam no chão.
        carimbo: if m.pegada.is_empty() { Carimbo::default() } else { Carimbo::de(&m) },
        pegada: m.pegada,
    };
    (p, malhas)
}

fn ler(arq: &Path, quantas: usize) -> Option<Vec<(Peca, Vec<Pronta>)>> {
    let d = std::fs::read(arq).ok()?;
    let (n, resto) = d.split_at_checked(4)?;
    let (json, mut resto) = resto.split_at_checked(u32::from_le_bytes(n.try_into().ok()?) as usize)?;
    let pecas: Vec<Peca> = serde_json::from_slice(json).ok()?;
    let v: Vec<_> = pecas
        .into_iter()
        .map(|mut p| {
            let malhas: Option<Vec<Pronta>> = (0..=p.partes.len()).map(|_| Pronta::ler(&mut resto)).collect();
            let (a, b) = resto.split_at_checked(p.carimbo.w * p.carimbo.h)?;
            (p.carimbo.a, resto) = (a.to_vec(), b);
            Some((p, malhas?))
        })
        .collect::<Option<_>>()?;
    (v.len() == quantas && resto.is_empty()).then_some(v)
}

fn gravar(arq: &Path, v: &[(Peca, Vec<Pronta>)]) -> std::io::Result<()> {
    let json = serde_json::to_vec(&v.iter().map(|x| &x.0).collect::<Vec<_>>())?;
    let mut s = (json.len() as u32).to_le_bytes().to_vec();
    s.extend(json);
    for (p, malhas) in v {
        malhas.iter().for_each(|m| m.gravar(&mut s));
        s.extend_from_slice(&p.carimbo.a);
    }
    motor::texturas::gravar(arq, &s)
}

pub struct Acervo {
    pecas: Vec<Peca>,
    nomes: HashMap<String, usize>,
}

impl Acervo {
    /// Lê do disco o que já foi feito e esculpe o que falta.
    pub fn abrir(pasta: &Path, reserva: &mut Reserva, prog: &Progresso) -> Acervo {
        let _ = std::fs::create_dir_all(pasta);
        let fontes = fontes();
        prog.total.store(fontes.iter().map(|f| f.receitas.len()).sum(), Relaxed);
        let feitas: Vec<Vec<(Peca, Vec<Pronta>)>> = fontes
            .par_iter()
            .map(|f| {
                let arq = pasta.join(format!("{}-{}.bin", f.nome, f.chave));
                if let Some(v) = ler(&arq, f.receitas.len()) {
                    prog.feitas.fetch_add(v.len(), Relaxed);
                    return v;
                }
                let v: Vec<_> = f
                    .receitas
                    .par_iter()
                    .map(|(nome, r)| {
                        let p = fabricar(nome, r);
                        prog.feitas.fetch_add(1, Relaxed);
                        p
                    })
                    .collect();
                // Versões velhas deste crate não servem mais para nada.
                for e in std::fs::read_dir(pasta).into_iter().flatten().flatten() {
                    if e.file_name().to_string_lossy().starts_with(&format!("{}-", f.nome)) {
                        let _ = std::fs::remove_file(e.path());
                    }
                }
                // Falha ao guardar só custa esculpir de novo na próxima vez. Sem `eprintln!`: o disco cheio que recusa o arquivo recusa também
                // a frase, e ela entraria em pânico.
                let _ = gravar(&arq, &v);
                v
            })
            .collect();
        let mut a = Acervo { pecas: vec![], nomes: HashMap::new() };
        for (mut p, malhas) in feitas.into_iter().flatten() {
            let mut ids = malhas.into_iter().map(|m| reserva.juntar(m));
            p.id = ids.next().unwrap_or(Id(0));
            p.partes.iter_mut().zip(ids).for_each(|(p, id)| p.id = id);
            a.nomes.insert(p.nome.clone(), a.pecas.len());
            a.pecas.push(p);
        }
        a
    }

    pub fn pecas(&self) -> impl Iterator<Item = &Peca> {
        self.pecas.iter()
    }
    pub fn acha(&self, nome: &str) -> Option<&Peca> {
        self.nomes.get(nome).map(|k| &self.pecas[*k])
    }

    /// O que a simulação precisa saber de cada lugar.
    pub fn moldes(&self) -> Moldes {
        Moldes::novo(|t| self.acha(t.modelo()).map_or_else(Molde::default, |p| Molde { pegada: p.pegada.clone(), pontos: p.pontos.clone() }))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn disco_devolve_pecas_iguais_e_recusa_arquivo_cortado() {
        let f = || Modelo::novo("bola", esfera(0.6, 12).mover(0.0, 0.5, 0.0)).parte("tampa", esfera(0.2, 8), Vec3::Y, Vec3::X).ponto("porta", Vec3::Z, 30.0).ocupa(0.0, 0.0, 0.6);
        let v = vec![fabricar("bola", &f)];
        let arq = std::env::temp_dir().join(format!("acervo-teste-{}.bin", std::process::id()));
        gravar(&arq, &v).unwrap();
        let volta = ler(&arq, 1).unwrap();
        assert_eq!(format!("{:?}", v[0].0), format!("{:?}", volta[0].0));
        assert_eq!(volta[0].1.len(), 2);
        // Debaixo da bola é escuro; longe dela, aberto.
        assert!(volta[0].0.carimbo.abertura(Vec2::ZERO) < 0.5 && volta[0].0.carimbo.abertura(Vec2::splat(2.0)) > 0.95);
        let d = std::fs::read(&arq).unwrap();
        std::fs::write(&arq, &d[..d.len() - 9]).unwrap();
        assert!(ler(&arq, 1).is_none());
        // Queda de luz: a ficha chegou ao disco e as malhas são só zeros. Aceitar deixaria a peça invisível para sempre.
        let ficha = 4 + u32::from_le_bytes(d[..4].try_into().unwrap()) as usize;
        let mut z = d.clone();
        z[ficha..].fill(0);
        std::fs::write(&arq, z).unwrap();
        assert!(ler(&arq, 1).is_none());
        std::fs::remove_file(arq).unwrap();
    }
}
