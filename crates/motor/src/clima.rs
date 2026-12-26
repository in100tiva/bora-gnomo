//! Luz e clima ao longo do dia. Os valores são chaves por hora; o jogo pede qualquer hora.
use glam::Vec3;

#[derive(Clone, Copy, Debug)]
pub struct Clima {
    /// Direção para o sol (ou lua).
    pub sol: Vec3,
    pub sol_cor: Vec3,
    /// Quanto a sombra amolece longe de quem a faz.
    pub maciez: f32,
    /// Força das manchas de luz entre as folhas.
    pub folhagem: f32,
    /// Luz que vem de cima e luz rebatida do chão.
    pub ceu: Vec3,
    pub chao: Vec3,
    pub noite: f32,
    pub neblina: Vec3,
    /// Densidade com a distância, começo e fim do anel fechado, altura, opacidade máxima.
    pub neblina_dist: f32,
    pub neblina_de: f32,
    pub neblina_ate: f32,
    pub neblina_alt: f32,
    pub neblina_max: f32,
    pub halo: Vec3,
    pub raios: f32,
    pub exposicao: f32,
    pub contraste: f32,
    pub saturacao: f32,
    pub vinheta: f32,
    /// Cor para onde puxam as sombras (0,5 = neutro) e quanto.
    pub sombra_cor: Vec3,
    pub sombra_forca: f32,
    pub luz_cor: Vec3,
    pub estouro: f32,
    /// Chuva caindo, chão molhado e neve acumulada, de 0 a 1.
    pub chuva: f32,
    pub molhado: f32,
    pub neve: f32,
}

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

const BASE: Clima = Clima {
    sol: Vec3::Y,
    sol_cor: v(6.4, 4.75, 2.85),
    maciez: 1.0,
    folhagem: 0.78,
    // Sombra azulada e sol quente: é a diferença entre os dois que dá relevo à vila.
    ceu: v(0.48, 0.61, 0.84),
    chao: v(0.23, 0.17, 0.10),
    noite: 0.0,
    neblina: v(2.15, 2.02, 1.70),
    neblina_dist: 0.0002,
    neblina_de: 20.0,
    neblina_ate: 43.0,
    neblina_alt: 7.0,
    neblina_max: 0.97,
    halo: v(2.7, 2.2, 1.45),
    raios: 0.065,
    exposicao: 1.38,
    contraste: 1.45,
    saturacao: 1.30,
    vinheta: 0.19,
    sombra_cor: v(0.45, 0.49, 0.58),
    sombra_forca: 0.13,
    luz_cor: v(0.60, 0.52, 0.40),
    estouro: 0.07,
    chuva: 0.0,
    molhado: 0.0,
    neve: 0.0,
};

/// (hora, clima). Entre duas chaves o clima é interpolado; antes da primeira vale a última.
const CHAVES: [(f32, Clima); 11] = [
    (4.2, NOITE_ALTA),
    (5.0, Clima { sol_cor: v(0.10, 0.10, 0.20), ..NOITE_ALTA }),
    // A partida começa às 5,4 h: o jogador abre o jogo no sol nascendo, não no escuro.
    (5.4, Clima { sol_cor: v(6.6, 3.5, 1.6), neblina: v(2.45, 1.65, 1.28), noite: 0.28, ..AURORA }),
    (6.2, AURORA),
    (7.5, Clima { sol_cor: v(7.0, 4.7, 2.55), neblina: v(2.4, 2.0, 1.55), neblina_de: 18.0, raios: 0.10, ..BASE }),
    (11.0, BASE),
    (15.0, Clima { sol_cor: v(6.7, 4.6, 2.55), ..BASE }),
    (
        17.2,
        Clima {
            sol_cor: v(8.0, 4.15, 1.70),
            ceu: v(0.43, 0.50, 0.82),
            neblina: v(2.45, 1.55, 0.92),
            halo: v(3.2, 1.75, 0.80),
            raios: 0.075,
            exposicao: 1.45,
            contraste: 1.52,
            sombra_cor: v(0.43, 0.46, 0.63),
            sombra_forca: 0.18,
            ..BASE
        },
    ),
    (
        18.6,
        Clima {
            sol_cor: v(2.7, 0.98, 0.55),
            ceu: v(0.27, 0.28, 0.50),
            chao: v(0.11, 0.075, 0.075),
            neblina: v(0.72, 0.38, 0.40),
            halo: v(1.70, 0.62, 0.42),
            raios: 0.10,
            noite: 0.55,
            exposicao: 1.30,
            contraste: 1.36,
            saturacao: 1.26,
            vinheta: 0.28,
            sombra_cor: v(0.46, 0.42, 0.64),
            sombra_forca: 0.20,
            estouro: 0.09,
            ..BASE
        },
    ),
    (19.6, Clima { sol_cor: v(0.10, 0.10, 0.20), ..NOITE_ALTA }),
    (20.6, NOITE_ALTA),
];

/// Sol rasante cor de pêssego, sombra fria e neblina acesa por trás das árvores.
const AURORA: Clima = Clima {
    sol_cor: v(8.2, 4.55, 2.10),
    ceu: v(0.47, 0.59, 0.93),
    chao: v(0.20, 0.15, 0.10),
    neblina: v(2.60, 1.85, 1.45),
    neblina_de: 17.0,
    neblina_ate: 42.0,
    halo: v(3.0, 1.9, 1.1),
    raios: 0.10,
    noite: 0.10,
    exposicao: 1.65,
    saturacao: 1.35,
    sombra_cor: v(0.43, 0.47, 0.63),
    sombra_forca: 0.18,
    ..BASE
};
const NOITE_ALTA: Clima = Clima {
    // Lua forte o bastante para achar um ladrão longe das luzes.
    sol_cor: v(0.41, 0.60, 1.00),
    maciez: 1.6,
    folhagem: 0.70,
    ceu: v(0.092, 0.150, 0.268),
    chao: v(0.040, 0.048, 0.072),
    noite: 1.0,
    neblina: v(0.040, 0.075, 0.130),
    neblina_dist: 0.0025,
    neblina_de: 17.0,
    neblina_ate: 38.0,
    halo: v(0.20, 0.32, 0.52),
    raios: 0.16,
    exposicao: 1.55,
    contraste: 1.20,
    saturacao: 1.18,
    vinheta: 0.36,
    sombra_cor: v(0.40, 0.48, 0.63),
    sombra_forca: 0.20,
    luz_cor: v(0.66, 0.52, 0.36),
    estouro: 0.12,
    ..BASE
};

impl Clima {
    pub fn misturar(&self, o: &Clima, t: f32) -> Clima {
        let f = |a: f32, b: f32| a + (b - a) * t;
        let c = |a: Vec3, b: Vec3| a.lerp(b, t);
        Clima {
            sol: c(self.sol, o.sol).normalize_or(Vec3::Y),
            sol_cor: c(self.sol_cor, o.sol_cor),
            maciez: f(self.maciez, o.maciez),
            folhagem: f(self.folhagem, o.folhagem),
            ceu: c(self.ceu, o.ceu),
            chao: c(self.chao, o.chao),
            noite: f(self.noite, o.noite),
            neblina: c(self.neblina, o.neblina),
            neblina_dist: f(self.neblina_dist, o.neblina_dist),
            neblina_de: f(self.neblina_de, o.neblina_de),
            neblina_ate: f(self.neblina_ate, o.neblina_ate),
            neblina_alt: f(self.neblina_alt, o.neblina_alt),
            neblina_max: f(self.neblina_max, o.neblina_max),
            halo: c(self.halo, o.halo),
            raios: f(self.raios, o.raios),
            exposicao: f(self.exposicao, o.exposicao),
            contraste: f(self.contraste, o.contraste),
            saturacao: f(self.saturacao, o.saturacao),
            vinheta: f(self.vinheta, o.vinheta),
            sombra_cor: c(self.sombra_cor, o.sombra_cor),
            sombra_forca: f(self.sombra_forca, o.sombra_forca),
            luz_cor: c(self.luz_cor, o.luz_cor),
            estouro: f(self.estouro, o.estouro),
            chuva: f(self.chuva, o.chuva),
            molhado: f(self.molhado, o.molhado),
            neve: f(self.neve, o.neve),
        }
    }

    /// Chuva e neve por cima da luz da hora. `cai` é quanto cai agora de cada uma; `molhado` e `neve`, como está o chão.
    pub fn com_tempo(self, cai: (f32, f32), molhado: f32, neve: f32) -> Clima {
        let nuvem = cai.0.max(cai.1);
        let dia = 1.0 - self.noite;
        let cinza = |c: Vec3, k: f32| c.lerp(Vec3::splat(c.dot(v(0.30, 0.45, 0.25))), k * nuvem);
        // O céu fechado espalha a luz: o sol perde força, a sombra amolece, e de cima vem mais claridade. Neve devolve a luz por baixo.
        let ceu = cinza(self.ceu, 0.30) * (1.0 + (0.45 * cai.0 + 0.55 * cai.1) * dia);
        Clima {
            sol_cor: cinza(self.sol_cor, 0.65) * (1.0 - (0.74 * cai.0).max(0.55 * cai.1) * dia - 0.35 * nuvem * self.noite),
            maciez: self.maciez + 1.6 * nuvem,
            folhagem: self.folhagem * (1.0 - 0.8 * nuvem),
            ceu,
            chao: self.chao.lerp(ceu * 0.62, 0.75 * neve),
            neblina: cinza(self.neblina, 0.85) * Vec3::ONE.lerp(v(0.84, 0.98, 1.16), nuvem * dia) * (1.0 - (0.66 * cai.0).max(0.36 * cai.1) * dia),
            neblina_dist: self.neblina_dist + 0.0008 * nuvem,
            neblina_de: self.neblina_de - 2.0 * nuvem,
            halo: cinza(self.halo, 0.70) * (1.0 - 0.60 * nuvem),
            raios: self.raios * (1.0 - 0.9 * nuvem),
            exposicao: self.exposicao * (1.0 + 0.10 * cai.0 * dia - 0.10 * neve * dia),
            contraste: self.contraste + 0.06 * nuvem,
            saturacao: self.saturacao - 0.06 * nuvem,
            chuva: cai.0,
            molhado,
            neve,
            ..self
        }
    }

    /// Luz de estúdio dos retratos da interface. É fixa: a da vila pode mudar sem mexer neles.
    pub fn estudio() -> Clima {
        Clima {
            sol: no_ceu(-123.6, 39.0),
            sol_cor: v(4.6, 3.55, 2.30),
            ceu: v(0.50, 0.58, 0.68),
            neblina: v(0.74, 0.73, 0.63),
            exposicao: 1.12,
            contraste: 1.30,
            saturacao: 1.22,
            sombra_cor: v(0.46, 0.50, 0.56),
            sombra_forca: 0.10,
            ..BASE
        }
    }

    /// Clima de uma hora do dia, 0..24.
    pub fn da_hora(h: f32) -> Clima {
        let h = h.rem_euclid(24.0);
        let k = CHAVES.iter().position(|c| c.0 > h).unwrap_or(0);
        let mut c = if k == 0 {
            NOITE_ALTA
        } else {
            let ((ha, a), (hb, b)) = (&CHAVES[k - 1], &CHAVES[k]);
            let t = (h - ha) / (hb - ha);
            a.misturar(b, t * t * (3.0 - 2.0 * t))
        };
        c.sol = direcao(h);
        c
    }
}

/// O sol nasce à esquerda da câmera padrão e ali fica até o meio da tarde, acendendo a frente das casas.
/// Depois corre para trás da vila e se põe contra a câmera, com a sombra comprida vindo para cá. Nunca sobe
/// muito: árvore alta com sol a pino vira sombra chapada. A lua fica parada.
fn direcao(h: f32) -> Vec3 {
    let (azimute, altura) = if (5.0..19.6).contains(&h) {
        let t = (h - 5.0) / 14.6;
        (-62.0 - 150.0 * t.powf(4.5), 14.0 + 34.0 * (std::f32::consts::PI * t).sin().powf(1.15))
    } else {
        (-128.0, 33.0)
    };
    no_ceu(azimute, altura)
}
fn no_ceu(azimute: f32, altura: f32) -> Vec3 {
    let (a, e) = (azimute.to_radians(), altura.to_radians());
    Vec3::new(a.sin() * e.cos(), e.sin(), a.cos() * e.cos())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_dia_nao_da_salto() {
        let mut ant = Clima::da_hora(0.0);
        for k in 1..=2400 {
            let h = k as f32 / 100.0;
            let c = Clima::da_hora(h);
            assert!((c.sol.length() - 1.0).abs() < 1e-3 && c.sol.y > 0.1);
            // A luz direta pode mudar de lugar (sol vira lua) só quando está quase apagada.
            let salto = c.sol.distance(ant.sol) * c.sol_cor.max_element();
            assert!(salto < 0.45, "salto de luz às {h}: {salto}");
            assert!((c.ceu - ant.ceu).length() < 0.04 && (c.sol_cor - ant.sol_cor).length() < 0.35, "cor pulou às {h}");
            ant = c;
        }
    }

    #[test]
    fn nuvem_apaga_o_sol_e_nao_a_vila() {
        // Quanto de luz chega num chão de frente para o céu.
        let chega = |c: &Clima| c.sol_cor.element_sum() * c.sol.y + c.ceu.element_sum();
        for h in [7.0, 12.0, 17.0, 23.0] {
            let limpo = Clima::da_hora(h);
            assert_eq!(format!("{limpo:?}"), format!("{:?}", limpo.com_tempo((0.0, 0.0), 0.0, 0.0)), "céu limpo mudou às {h}");
            for (cai, neve) in [((1.0, 0.0), 0.0), ((0.0, 1.0), 1.0)] {
                let c = limpo.com_tempo(cai, 1.0 - neve, neve);
                assert!(c.sol_cor.length() < limpo.sol_cor.length() * 0.75, "sol forte às {h}");
                assert!(chega(&c) > chega(&limpo) * 0.3, "vila no escuro às {h}: {} de {}", chega(&c), chega(&limpo));
            }
        }
    }
}
