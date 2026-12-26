//! O chão da vila: relevo, riacho, trilhas, árvores e enfeites. Tudo sai da semente, e por cima vem o que o
//! jogador mudou (`Arranjo`).
use crate::obra::{Lugar, Tipo};
use crate::terreno::Arranjo;
use crate::{graus, rumo};
use forja::formas::curva;
use forja::ruido::{Dado, degrau, fbm2};
use glam::{Vec2, Vec3, vec2, vec3};

/// Lado do mundo em u, com a fogueira no meio.
pub const LADO: f32 = 96.0;
/// Até onde vai a clareira; dali para fora é folhiço, raiz e neblina.
pub const CLAREIRA: f32 = 21.0;
/// Meia largura da água.
pub const MARGEM: f32 = 1.25;
/// Altura da água, abaixo da clareira.
pub const AGUA: f32 = -0.40;
/// Meio da ponte.
const PONTE: Vec2 = vec2(17.2, -4.4);
/// O chão que o jogador muda é uma grade de `CELULAS` por `CELULAS` com este passo, em u.
pub const CELULAS: i32 = 96;
const CELULA: f32 = 0.5;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Enfeite {
    pub nome: &'static str,
    pub p: Vec2,
    pub giro: f32,
    pub escala: f32,
}
impl Enfeite {
    /// Quanto chão ele toma, para a mão que o leva.
    pub fn raio(&self) -> f32 {
        (corpo(self.nome) * self.escala).max(0.4)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Mapa {
    pub semente: u64,
    /// Eixo do riacho, de cima para baixo.
    pub riacho: Vec<Vec2>,
    pub trilhas: Vec<Vec<Vec2>>,
    pub arvores: Vec<Enfeite>,
    pub enfeites: Vec<Enfeite>,
    /// Lugares achatados para a construção assentar: x, z, raio.
    planos: Vec<Vec3>,
    /// Chão batido em volta de quem trabalha: x, z, raio.
    pub batidos: Vec<Vec3>,
    /// Quanto cada trilha entorta para um lado, na ordem de `COMECO`.
    barrigas: Vec<f32>,
    /// Os enfeites onde a semente os pôs.
    nascidos: Vec<Enfeite>,
    /// Chão pintado, por célula: 1 = caminho, −1 = relva por cima da trilha. Vazio = nada pintado.
    pintura: Vec<f32>,
    /// Morro e vala, por célula, em u. Vazio = nada mexido.
    morros: Vec<f32>,
}

/// O que já existe quando a partida começa: tipo, x, z, giro.
pub const COMECO: [(Tipo, f32, f32, f32); 15] = [
    (Tipo::Fogueira, 0.0, 0.0, 0.0),
    (Tipo::Bota, -7.6, -7.0, 12.0),
    (Tipo::Galpao, 6.2, -8.2, -14.0),
    (Tipo::Lenheiro, -11.0, 2.6, 58.0),
    (Tipo::Canteiro, 6.6, 7.2, -14.0),
    (Tipo::Toca, 12.4, 0.8, -78.0),
    (Tipo::Pedra, 0.4, -15.2, 0.0),
    (Tipo::Rede, -7.4, 10.2, 28.0),
    (Tipo::Ponte, PONTE.x, PONTE.y, 0.0),
    (Tipo::Barril, -2.4, -9.6, 0.0),
    (Tipo::BarrilDeitado, 11.4, -4.6, -52.0),
    (Tipo::BarrilDeitado, -14.8, -2.4, 74.0),
    (Tipo::Moita, -14.6, -9.4, 56.0),
    (Tipo::Moita, 11.2, 12.4, -138.0),
    (Tipo::Moita, -1.4, 14.6, 176.0),
];

/// De onde o bando chega: nome do lado e ponto na borda.
pub const LADOS: [(&str, Vec2); 4] = [("norte", vec2(3.0, -27.0)), ("oeste", vec2(-27.0, -4.0)), ("sul", vec2(-5.0, 26.0)), ("riacho", vec2(26.5, -5.0))];

/// Mesa de costura, ao lado da Bota: x, z, giro.
const MESA: (f32, f32, f32) = (-10.0, -2.6, 130.0);

/// Mobília que não se usa para trabalhar: nome do modelo, x, z, giro.
const MOBILIA: [(&str, f32, f32, f32); 18] = [
    ("mesa_costura", MESA.0, MESA.1, MESA.2),
    ("banco_lapis", -3.6, -5.4, 24.0),
    ("varal", -13.0, -6.4, -30.0),
    ("placa", 3.0, -4.4, 10.0),
    ("cerca_fosforo", 3.6, 9.7, -14.0),
    ("cerca_fosforo", 5.9, 10.3, -14.0),
    ("cerca_fosforo", 8.2, 10.9, -14.0),
    ("cerca_fosforo", -10.9, -10.2, 12.0),
    ("cerca_fosforo", -8.5, -10.7, 12.0),
    ("poste_vela", -6.1, 2.7, 0.0),
    ("poste_vela", 1.9, -10.6, 0.0),
    ("poste_vela", 9.2, 3.4, 0.0),
    ("estoque_lenha", 2.6, -9.0, -14.0),
    ("estoque_cogumelo", 9.7, -7.0, -14.0),
    ("estoque_tralha", 9.2, -10.2, -20.0),
    ("tronco_oco", -19.6, 7.0, 70.0),
    ("toco_velho", 23.9, 3.0, 0.0),
    ("raiz_arco", -15.4, -17.4, 40.0),
];

pub fn dist_linha(p: Vec2, l: &[Vec2]) -> f32 {
    l.windows(2)
        .map(|w| {
            let ab = w[1] - w[0];
            let t = ((p - w[0]).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
            p.distance(w[0] + ab * t)
        })
        .fold(f32::MAX, f32::min)
}

fn linha(p: &[Vec2], n: usize) -> Vec<Vec2> {
    let v: Vec<Vec3> = p.iter().map(|q| vec3(q.x, 0.0, q.y)).collect();
    curva(&v, n).iter().map(|q| vec2(q.x, q.z)).collect()
}

/// Célula da grade em que `p` cai.
pub fn celula(p: Vec2) -> Option<u16> {
    let c = (p / CELULA + CELULAS as f32 * 0.5).floor().as_ivec2();
    (c.x >= 0 && c.y >= 0 && c.x < CELULAS && c.y < CELULAS).then_some((c.y * CELULAS + c.x) as u16)
}
pub fn meio_da_celula(k: u16) -> Vec2 {
    let k = i32::from(k);
    (vec2((k % CELULAS) as f32, (k / CELULAS) as f32) + 0.5 - CELULAS as f32 * 0.5) * CELULA
}
/// Valor da grade em `p`, liso de uma célula para a outra.
fn amostra(v: &[f32], p: Vec2) -> f32 {
    if v.is_empty() {
        return 0.0;
    }
    let q = p / CELULA + CELULAS as f32 * 0.5;
    let c = q.floor();
    let f = q - c - 0.5;
    let peso = |t: f32| [0.5 * (0.5 - t) * (0.5 - t), 0.75 - t * t, 0.5 * (0.5 + t) * (0.5 + t)];
    let (px, py) = (peso(f.x), peso(f.y));
    let mut s = 0.0;
    for j in 0..3 {
        for i in 0..3 {
            let (x, y) = (c.x as i32 + i - 1, c.y as i32 + j - 1);
            if x >= 0 && y >= 0 && x < CELULAS && y < CELULAS {
                s += v[(y * CELULAS + x) as usize] * px[i as usize] * py[j as usize];
            }
        }
    }
    s
}

/// Raio que o enfeite fecha no chão. 0 = passa-se por cima.
pub fn corpo(nome: &str) -> f32 {
    match nome {
        "pedra_b" => 0.6,
        "pedra_c" | "moita_a" | "moita_b" => 0.95,
        "toco_velho" => 1.5,
        "varal" | "cerca_fosforo" | "banco_lapis" => 0.5,
        "mesa_costura" => 0.7,
        "estoque_lenha" | "estoque_cogumelo" | "estoque_tralha" => 0.8,
        _ => 0.0,
    }
}

/// A trilha da fogueira até a frente de um lugar de uso, com uma barriga para um lado.
fn trilha_ate(tipo: Tipo, p: Vec2, giro: f32, barriga: f32) -> Option<Vec<Vec2>> {
    let frente = match tipo {
        Tipo::Bota | Tipo::Galpao => 2.6,
        Tipo::Lenheiro | Tipo::Toca | Tipo::Pedra => 2.2,
        Tipo::Canteiro | Tipo::Rede => -1.9,
        _ => return None,
    };
    let fim = p + rumo(giro) * frente;
    let lado = (fim.normalize_or(Vec2::X)).perp() * barriga;
    Some(linha(&[fim.normalize_or(Vec2::X) * 2.4, fim * 0.5 + lado, fim], 24))
}

impl Mapa {
    pub fn novo(semente: u64) -> Self {
        let mut d = Dado::novo(semente ^ 0x6e0);
        let riacho = [(29.0, -50.0), (20.5, -29.0), (15.8, -15.0), (17.2, -4.4), (20.4, 4.6), (16.2, 14.0), (20.5, 28.0), (30.0, 50.0)];
        let riacho = linha(&riacho.map(|(x, z)| vec2(x, z) + if z.abs() > 10.0 { vec2(d.mm(0.8), 0.0) } else { Vec2::ZERO }), 90);

        let (mut trilhas, mut barrigas) = (vec![], vec![]);
        for (tipo, x, z, giro) in COMECO {
            if trilha_ate(tipo, vec2(x, z), giro, 0.0).is_some() {
                barrigas.push(d.mm(1.6));
                trilhas.extend(trilha_ate(tipo, vec2(x, z), giro, barrigas[barrigas.len() - 1]));
            }
        }
        trilhas.push(linha(&[vec2(5.4, -5.4), vec2(10.6, -6.2), vec2(14.0, -4.4)], 20));
        trilhas.push(linha(&[vec2(20.4, -4.4), vec2(23.0, -5.6), vec2(29.0, -7.0)], 14));
        trilhas.push(linha(&[vec2(0.4, -17.0), vec2(2.4, -21.0), vec2(3.0, -28.0)], 14));
        trilhas.push(linha(&[vec2(-12.0, 0.0), vec2(-19.0, -2.6), vec2(-28.0, -4.0)], 14));

        let planos = Self::planos_do_comeco();
        let batidos = COMECO.iter().filter(|c| c.0.batido()).map(|&(t, x, z, _)| vec3(x, z, t.raio())).collect();
        let mut m = Mapa { semente, riacho, trilhas, planos, batidos, barrigas, ..Default::default() };

        // Anel de árvores gigantes; a primeira fileira é mais fechada para esconder o fim do mundo.
        let tipos = ["arvore_a", "arvore_b", "arvore_c", "arvore_d"];
        for (raio, folga) in [(28.5, 7.6), (36.0, 7.0), (43.0, 7.0)] {
            let n = (std::f32::consts::TAU * raio / folga) as usize;
            for k in 0..n {
                let a = (k as f32 + d.mm(0.28)) / n as f32 * 360.0;
                let p = rumo(a) * (raio + d.mm(1.8));
                let livre = m.dist_riacho(p) > 5.6 && LADOS.iter().all(|l| dist_linha(p, &[l.1 * 0.8, l.1 * 1.9]) > 4.2);
                if livre && m.arvores.iter().all(|o| o.p.distance(p) > folga * 0.8) {
                    m.arvores.push(Enfeite { nome: tipos[(k + d.indice(2)) % 4], p, giro: d.f() * 360.0, escala: d.entre(0.85, 1.2) });
                }
            }
        }

        m.enfeites = MOBILIA.iter().map(|&(nome, x, z, giro)| Enfeite { nome, p: vec2(x, z), giro, escala: 1.0 }).collect();
        // Pedras na beira do riacho, e umas dentro dele, para a corrente ter onde bater.
        for k in (4..m.riacho.len() - 4).step_by(2) {
            for s in [-1.0, 1.0] {
                let t = (m.riacho[k + 1] - m.riacho[k - 1]).normalize_or(Vec2::Y);
                let (dentro, tem) = (d.chance(0.35), d.chance(0.65));
                let p = m.riacho[k] + t.perp() * s * if dentro { d.entre(0.4, 1.0) } else { MARGEM + d.entre(0.15, 0.75) } + t * d.mm(0.9);
                let (nome, escala) = if dentro { ("pedra_b", d.entre(0.7, 1.05)) } else { (*d.escolhe(&["pedras_rio", "pedra_a", "pedra_a", "pedra_b"]), d.entre(0.45, 0.95)) };
                if tem && p.distance(PONTE) > 3.6 {
                    m.enfeites.push(Enfeite { nome, p, giro: d.f() * 360.0, escala });
                }
            }
        }
        // O resto espalha: denso na borda da mata, raro na clareira.
        let soltos: [(&str, f32, f32, usize, f32); 13] = [
            ("pedra_a", 8.0, 24.0, 12, 0.7),
            ("pedra_b", 15.0, 27.0, 9, 1.2),
            ("pedra_c", 20.0, 30.0, 6, 1.8),
            ("moita_a", 18.0, 28.0, 12, 1.5),
            ("moita_b", 17.0, 28.0, 12, 1.5),
            ("samambaia_grande", 19.0, 31.0, 20, 1.6),
            ("pinha", 17.0, 27.0, 4, 1.0),
            ("bolotas", 8.0, 25.0, 9, 0.6),
            ("pena", 14.0, 20.0, 1, 1.3),
            ("casca_ovo", 15.0, 21.0, 1, 0.9),
            ("galho_caido", 20.0, 29.0, 6, 2.0),
            ("toco_velho", 23.0, 29.0, 3, 2.4),
            ("raiz_arco", 23.5, 29.0, 4, 2.6),
        ];
        for (nome, de, ate, n, folga) in soltos {
            let mut feitos = 0;
            for _ in 0..n * 30 {
                let p = rumo(d.f() * 360.0) * d.entre(de, ate);
                if feitos < n && m.vago(p, folga) {
                    m.enfeites.push(Enfeite { nome, p, giro: d.f() * 360.0, escala: d.entre(0.8, 1.2) });
                    feitos += 1;
                }
            }
        }
        m.nascidos = m.enfeites.clone();
        m
    }

    fn planos_do_comeco() -> Vec<Vec3> {
        COMECO.iter().filter(|c| c.0 != Tipo::Ponte).map(|&(t, x, z, _)| vec3(x, z, t.raio() + 0.6)).chain([vec3(14.1, -4.4, 0.9), vec3(20.3, -4.4, 0.9)]).collect()
    }

    /// Refaz o que depende de onde as coisas estão agora: trilhas, chão batido, enfeites, pintura e morros. Os
    /// primeiros `lugares` são os de `COMECO`, na mesma ordem.
    pub fn arrumar(&mut self, lugares: &[Lugar], a: &Arranjo) {
        let mut k = 0;
        for (l, c) in lugares.iter().zip(COMECO) {
            if let Some(t) = trilha_ate(c.0, l.p, l.giro, self.barrigas.get(k).copied().unwrap_or(0.0)) {
                self.trilhas[k] = t;
                k += 1;
            }
        }
        self.batidos = lugares.iter().filter(|l| l.tipo.batido()).map(|l| l.p.extend(l.tipo.raio())).collect();
        self.planos = Self::planos_do_comeco();
        for l in lugares.iter().filter(|l| l.tipo != Tipo::Ponte && l.tipo.raio() >= 1.0) {
            let plano = l.p.extend(l.tipo.raio() + 0.6);
            if !self.planos.contains(&plano) {
                self.planos.push(plano);
            }
        }
        // A pilha de cada recurso fica encostada no galpão, onde quer que ele esteja.
        let galpao = COMECO.iter().position(|c| c.0 == Tipo::Galpao).and_then(|k| Some((lugares.get(k)?, COMECO[k])));
        self.enfeites.clone_from(&self.nascidos);
        for e in &mut self.enfeites {
            if e.nome.starts_with("estoque")
                && let Some((l, (t, x, z, giro))) = galpao
            {
                let antes = Lugar::novo(0, t, vec2(x, z), giro);
                (e.p, e.giro) = (l.no_mundo(antes.no_modelo(e.p)), e.giro + l.giro - giro);
            }
        }
        let mut tirados = vec![];
        for m in &a.movidos {
            let Some(k) = self.nascidos.iter().position(|e| e.p.distance(m.de) < 0.05) else { continue };
            match m.para {
                Some((p, giro)) => (self.enfeites[k].p, self.enfeites[k].giro) = (p, giro),
                None => tirados.push(k),
            }
        }
        tirados.sort_unstable();
        for k in tirados.into_iter().rev() {
            self.enfeites.remove(k);
        }
        let encher = |v: &mut Vec<f32>, cheias: &mut dyn Iterator<Item = (u16, f32)>| {
            v.clear();
            for (k, q) in cheias {
                if v.is_empty() {
                    v.resize((CELULAS * CELULAS) as usize, 0.0);
                }
                if let Some(c) = v.get_mut(usize::from(k)) {
                    *c = q;
                }
            }
        };
        encher(&mut self.pintura, &mut a.chao.iter().map(|(k, relva)| (*k, if *relva { -1.0 } else { 1.0 })));
        encher(&mut self.morros, &mut a.relevo.iter().map(|(k, h)| (*k, f32::from(*h) * 0.01)));
    }

    /// Onde a semente pôs o enfeite que hoje é o de número `k`.
    pub fn nasceu(&self, k: usize, a: &Arranjo) -> Option<Vec2> {
        let e = self.enfeites.get(k)?;
        let movido = a.movidos.iter().find(|m| m.para.is_some_and(|p| p.0 == e.p)).map(|m| m.de);
        movido.or_else(|| self.nascidos.iter().find(|n| n.nome == e.nome && n.p == e.p).map(|n| n.p))
    }

    /// Retângulo em que o chão ficou diferente do de `antes`: canto menor e canto maior.
    pub fn mudou(&self, antes: &Mapa) -> Option<[Vec2; 2]> {
        let mut caixa: Option<[Vec2; 2]> = None;
        let mut junta = |p: Vec2, folga: f32| {
            let c = caixa.get_or_insert([p - folga, p + folga]);
            *c = [c[0].min(p - folga), c[1].max(p + folga)];
        };
        for k in 0..self.trilhas.len().max(antes.trilhas.len()) {
            let (a, b) = (self.trilhas.get(k), antes.trilhas.get(k));
            if a != b {
                a.into_iter().chain(b).flatten().for_each(|p| junta(*p, 2.2));
            }
        }
        for (a, b, folga) in [(&self.batidos, &antes.batidos, 2.6), (&self.planos, &antes.planos, 2.4)] {
            a.iter().filter(|c| !b.contains(c)).chain(b.iter().filter(|c| !a.contains(c))).for_each(|c| junta(vec2(c.x, c.y), c.z + folga));
        }
        for (a, b) in [(&self.pintura, &antes.pintura), (&self.morros, &antes.morros)] {
            let em = |v: &Vec<f32>, k: usize| v.get(k).copied().unwrap_or(0.0);
            (0..a.len().max(b.len())).filter(|k| em(a, *k) != em(b, *k)).for_each(|k| junta(meio_da_celula(k as u16), 1.6));
        }
        caixa
    }

    /// Quanto o jogador levantou ou cavou aqui, em u.
    pub fn morro(&self, p: Vec2) -> f32 {
        amostra(&self.morros, p)
    }
    /// A célula de `p` foi pintada? Verdadeiro = caminho, falso = relva.
    pub fn pintado(&self, p: Vec2) -> Option<bool> {
        let v = *self.pintura.get(usize::from(celula(p)?))?;
        (v != 0.0).then_some(v > 0.0)
    }

    /// Bancos em volta da fogueira: onde senta, para onde olha e o modelo do banco.
    pub fn assentos(&self) -> [(Vec2, f32, &'static str); 10] {
        std::array::from_fn(|k| {
            let a = 18.0 + 36.0 * k as f32;
            (rumo(a) * 3.2, a + 180.0, ["banco_toco", "banco_botao", "banco_carretel"][k % 3])
        })
    }

    /// De onde se costura na mesinha e para onde se olha: o "posto1" do modelo. `None` se tiraram a mesinha.
    pub fn costura(&self) -> Option<(Vec2, f32)> {
        let e = self.enfeites.iter().find(|e| e.nome == "mesa_costura")?;
        Some((e.p + rumo(e.giro) * 0.90 - rumo(e.giro + 90.0) * 0.25, e.giro + 180.0))
    }
    /// As velas que já estavam de pé quando a vila começou.
    pub fn velas(&self) -> impl Iterator<Item = Vec2> {
        // Elas estão entre as primeiras da lista, com a outra mobília.
        self.enfeites.iter().take(MOBILIA.len()).filter(|e| e.nome == "poste_vela").map(|e| e.p)
    }

    /// Há espaço para um enfeite de raio `r`, sem tampar trilha, água, lugar ou outra coisa?
    fn vago(&self, p: Vec2, r: f32) -> bool {
        self.dist_riacho(p) > MARGEM + r + 0.4
            && self.trilhas.iter().all(|t| dist_linha(p, t) > r + 0.8)
            && COMECO.iter().all(|c| vec2(c.1, c.2).distance(p) > c.0.raio() + r + 0.8)
            && self.enfeites.iter().all(|e| e.p.distance(p) > r + 1.2)
            && self.arvores.iter().all(|a| a.p.distance(p) > 2.6 * a.escala + r)
            && LADOS.iter().all(|l| dist_linha(p, &[l.1 * 0.7, l.1 * 1.3]) > r + 1.0)
    }

    /// Distância ao meio do riacho. A margem avança e recua, menos onde a ponte se apoia: `MARGEM` vale para todas.
    pub fn dist_riacho(&self, p: Vec2) -> f32 {
        dist_linha(p, &self.riacho) - 0.95 * fbm2(p / LADO + 0.5, 24, 2, self.semente as u32 ^ 31) * degrau(2.6, 4.6, p.distance(PONTE))
    }

    /// Altura do chão. A clareira é quase plana; a borda sobe e o riacho cava.
    pub fn altura(&self, p: Vec2) -> f32 {
        let livre = |p: Vec2| {
            let d = p.length();
            let s = self.semente as u32;
            let onda = fbm2(p / LADO + 0.5, 5, 3, s ^ 11);
            // O riacho corta a mata num vale; sem isto a água subiria o morro.
            let mata = degrau(19.0, 42.0, d) * degrau(2.0, 13.0, self.dist_riacho(p));
            onda * (0.16 + 1.5 * mata) + mata * 2.4 + self.morro(p)
        };
        let mut h = livre(p);
        for c in &self.planos {
            let c2 = vec2(c.x, c.y);
            let k = 1.0 - degrau(c.z, c.z + 2.2, p.distance(c2));
            if k > 0.0 {
                h += (livre(c2) - h) * k;
            }
        }
        let r = self.dist_riacho(p);
        h - 0.95 * (1.0 - degrau(MARGEM * 0.35, MARGEM * 1.75, r))
    }

    /// Do que o chão é feito: trilha, relva e folhiço (somam no máximo 1).
    pub fn solo(&self, p: Vec2) -> [f32; 3] {
        let s = self.semente as u32;
        let uv = p / LADO + 0.5;
        let (n, fino) = (fbm2(uv, 12, 3, s ^ 21), fbm2(uv, 60, 2, s ^ 22));
        let torto = p + vec2(fbm2(uv, 30, 2, s ^ 23), fbm2(uv, 30, 2, s ^ 24)) * 0.7;
        let t = self.trilhas.iter().map(|t| dist_linha(torto, t)).fold(f32::MAX, f32::min);
        let mut trilha = 1.0 - degrau(0.35, 1.05, t + fino * 0.55);
        for c in &self.batidos {
            trilha = trilha.max(1.0 - degrau(c.z * 0.85, c.z + 1.1, torto.distance(vec2(c.x, c.y)) + n * 1.2));
        }
        let pincel = amostra(&self.pintura, p + (torto - p) * 0.4) + fino * 0.12;
        trilha = (trilha * (1.0 - degrau(0.12, 0.5, -pincel))).max(degrau(0.12, 0.5, pincel));
        // Beira do riacho: lodo e pedrinha aparecem onde não há relva.
        let beira = 1.0 - degrau(MARGEM, MARGEM + 1.0, self.dist_riacho(p) + fino * 1.3);
        let mata = degrau(CLAREIRA - 3.4, CLAREIRA + 3.0, p.length() + n * 5.5);
        trilha = (trilha * (1.0 - 0.75 * mata)).max(beira);
        let folha = mata * (1.0 - trilha);
        [trilha, (1.0 - trilha) * (1.0 - mata), folha]
    }

    /// Direção para a fogueira a partir de um ponto, em graus.
    pub fn para_o_centro(p: Vec2) -> f32 {
        graus(-p)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn mapa_e_igual_para_a_mesma_semente_e_sem_estorvo() {
        let (a, b) = (Mapa::novo(7), Mapa::novo(7));
        assert_eq!(a.enfeites.len(), b.enfeites.len());
        for s in 0..6 {
            let m = Mapa::novo(s);
            assert!((26..60).contains(&m.arvores.len()), "{} árvores", m.arvores.len());
            for t in &m.arvores {
                assert!(t.p.length() > 25.0 && m.dist_riacho(t.p) > 5.0);
            }
            // Todo lugar de uso fica em chão quase plano e longe da água.
            for (tipo, x, z, _) in COMECO.iter().filter(|c| c.0 != Tipo::Ponte) {
                let c = vec2(*x, *z);
                assert!(m.dist_riacho(c) > tipo.raio() + MARGEM, "{tipo:?} dentro da água");
                for k in 0..8 {
                    let p = c + rumo(k as f32 * 45.0) * tipo.raio();
                    assert!((m.altura(p) - m.altura(c)).abs() < 0.12, "{tipo:?} torto");
                }
            }
            for p in [vec2(0.0, 0.0), vec2(30.0, 3.0), vec2(-19.0, 4.0)] {
                let v = m.solo(p);
                assert!(v.iter().all(|x| (0.0..=1.0).contains(x)) && v.iter().sum::<f32>() < 1.01);
            }
        }
    }

    /// Arrumar sem nada mexido devolve o mapa como a semente o fez.
    #[test]
    fn arrumar_sem_arranjo_nao_muda_nada() {
        let (antes, mut m) = (Mapa::novo(5), Mapa::novo(5));
        let lugares: Vec<Lugar> = COMECO.iter().enumerate().map(|(k, &(t, x, z, g))| Lugar::novo(k as u32 + 1, t, vec2(x, z), g)).collect();
        m.arrumar(&lugares, &Arranjo::default());
        assert_eq!(m.mudou(&antes), None);
        for (a, b) in m.enfeites.iter().zip(&antes.enfeites) {
            assert!(a.nome == b.nome && a.p.distance(b.p) < 1e-4 && (a.giro - b.giro).abs() < 1e-4, "{} saiu do lugar", a.nome);
        }
    }

    #[test]
    fn celula_e_meio_combinam() {
        for p in [vec2(0.1, 0.1), vec2(-23.9, 23.9), vec2(12.3, -7.7)] {
            let k = celula(p).expect("dentro");
            assert!(meio_da_celula(k).distance(p) < 0.36 && celula(meio_da_celula(k)) == Some(k));
        }
        assert_eq!(celula(vec2(24.1, 0.0)), None);
    }
}
