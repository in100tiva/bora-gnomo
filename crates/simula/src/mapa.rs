//! O chão da vila: relevo, riacho, trilhas, árvores e enfeites. Tudo sai da semente.
use crate::obra::Tipo;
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

#[derive(Clone, Copy, Debug)]
pub struct Enfeite {
    pub nome: &'static str,
    pub p: Vec2,
    pub giro: f32,
    pub escala: f32,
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

impl Mapa {
    pub fn novo(semente: u64) -> Self {
        let mut d = Dado::novo(semente ^ 0x6e0);
        let riacho = [(29.0, -50.0), (20.5, -29.0), (15.8, -15.0), (17.2, -4.4), (20.4, 4.6), (16.2, 14.0), (20.5, 28.0), (30.0, 50.0)];
        let riacho = linha(&riacho.map(|(x, z)| vec2(x, z) + if z.abs() > 10.0 { vec2(d.mm(0.8), 0.0) } else { Vec2::ZERO }), 90);

        // Uma trilha da fogueira até a frente de cada lugar de uso, com uma barriga para um lado.
        let mut trilhas = vec![];
        for (tipo, x, z, giro) in COMECO {
            let frente = match tipo {
                Tipo::Bota | Tipo::Galpao => 2.6,
                Tipo::Lenheiro | Tipo::Toca | Tipo::Pedra => 2.2,
                Tipo::Canteiro | Tipo::Rede => -1.9,
                _ => continue,
            };
            let fim = vec2(x, z) + rumo(giro) * frente;
            let lado = (fim.normalize_or(Vec2::X)).perp() * d.mm(1.6);
            trilhas.push(linha(&[fim.normalize_or(Vec2::X) * 2.4, fim * 0.5 + lado, fim], 24));
        }
        trilhas.push(linha(&[vec2(5.4, -5.4), vec2(10.6, -6.2), vec2(14.0, -4.4)], 20));
        trilhas.push(linha(&[vec2(20.4, -4.4), vec2(23.0, -5.6), vec2(29.0, -7.0)], 14));
        trilhas.push(linha(&[vec2(0.4, -17.0), vec2(2.4, -21.0), vec2(3.0, -28.0)], 14));
        trilhas.push(linha(&[vec2(-12.0, 0.0), vec2(-19.0, -2.6), vec2(-28.0, -4.0)], 14));

        let planos = COMECO.iter().filter(|c| c.0 != Tipo::Ponte).map(|&(t, x, z, _)| vec3(x, z, t.raio() + 0.6)).chain([vec3(14.1, -4.4, 0.9), vec3(20.3, -4.4, 0.9)]).collect();
        let mut m = Mapa { semente, riacho, trilhas, planos, ..Default::default() };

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
        m
    }

    /// Bancos em volta da fogueira: onde senta, para onde olha e o modelo do banco.
    pub fn assentos(&self) -> [(Vec2, f32, &'static str); 10] {
        std::array::from_fn(|k| {
            let a = 18.0 + 36.0 * k as f32;
            (rumo(a) * 3.2, a + 180.0, ["banco_toco", "banco_botao", "banco_carretel"][k % 3])
        })
    }

    /// De onde se costura na mesinha e para onde se olha: o "posto1" do modelo.
    pub fn costura() -> (Vec2, f32) {
        let (x, z, giro) = MESA;
        (vec2(x, z) + rumo(giro) * 0.90 - rumo(giro + 90.0) * 0.25, giro + 180.0)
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
            onda * (0.16 + 1.5 * mata) + mata * 2.4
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
        for &(tipo, x, z, _) in COMECO.iter().filter(|c| c.0.batido()) {
            let r = tipo.raio();
            trilha = trilha.max(1.0 - degrau(r * 0.85, r + 1.1, torto.distance(vec2(x, z)) + n * 1.2));
        }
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
}
