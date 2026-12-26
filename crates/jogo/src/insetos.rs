//! As formigas e os besouros na cena: andam em trípode, comem, voam embora e esperneiam na mão.
use crate::acervo::Acervo;
use crate::atores::{Capsula, QPS};
use glam::{Affine3A, Quat, Vec2, Vec3, vec3, vec4};
use motor::{Cena, Corpo, Marca};
use painel::Alvo;
use simula::inseto::{Bote, Inseto};
use simula::{Mundo, Praga};
use std::collections::HashMap;
use std::f32::consts::PI;

/// Altura de um inseto, para a mão e para os balões.
pub const ALTO: f32 = 0.7;
/// Meio do corpo, do chão: é em volta dele que o bicho rola.
const MEIO: f32 = 0.36;

pub fn modelo(p: Praga) -> &'static str {
    match p {
        Praga::Formiga => "formiga",
        Praga::Besouro => "besouro",
    }
}

/// O que dele está na tela. Muda no passo dos bonecos, como o corpo dos gnomos.
#[derive(Clone, Copy, Default)]
struct Vivo {
    /// Quanto andou, em u.
    andou: f32,
    /// Do modelo para o mundo.
    m: Affine3A,
    /// Segundo do gesto e quanto já tinha andado, no último passo.
    t: f32,
    pisou: f32,
}

#[derive(Default)]
pub struct Insetos {
    vivos: HashMap<u32, Vivo>,
    pub topos: HashMap<u32, Vec3>,
}

/// Altura do meio do corpo e como ele está virado.
fn pose(i: &Inseto, t: f32, pisou: f32) -> (f32, Quat) {
    let (x, z) = (Quat::from_rotation_x, Quat::from_rotation_z);
    match i.fazer {
        // De costas ele se apoia na casca e balança para tentar virar.
        Bote::Tonto => (0.33, z(PI + 0.22 * (t * 9.0).sin()) * x(0.10 * (t * 6.0).cos())),
        Bote::Voar => (MEIO, x(t * 13.0)),
        // De cabeça para baixo, preso pelo traseiro: o dedo fica a `ALTO` dos pés.
        Bote::Mao => (ALTO - 0.45, x(1.15 + 0.12 * (t * 9.0).sin()) * z(0.18 * (t * 7.0).sin())),
        Bote::Comer => (MEIO, x(0.07 + 0.07 * (t * 11.0).sin())),
        _ if voa(i) => (MEIO, x(-0.30) * z(0.10 * (t * 5.0).sin())),
        _ => (MEIO + 0.012 * (pisou * 18.0).sin().abs(), z(0.035 * (pisou * 9.0).sin())),
    }
}
/// O besouro que foge vai pelo ar.
fn voa(i: &Inseto) -> bool {
    i.fazer == Bote::Fugir && i.alto > 0.05
}

impl Insetos {
    pub fn esquecer(&mut self) {
        self.vivos.clear();
    }

    /// Move todos e põe na cena. `passo` = segundos que a vila andou; `pulo` = é a vez de os bonecos mudarem de pose.
    #[allow(clippy::too_many_arguments)]
    pub fn compor(&mut self, cena: &mut Cena, mundo: &Mundo, a: &Acervo, passo: f32, pulo: bool, realce: Option<Alvo>, chao: &dyn Fn(Vec2) -> f32, capsulas: &mut Vec<Capsula>) {
        self.topos.clear();
        self.vivos.retain(|id, _| mundo.insetos.iter().any(|i| i.id == *id));
        for i in &mundo.insetos {
            let Some(peca) = a.acha(modelo(i.praga)) else { continue };
            let besouro = i.praga == Praga::Besouro;
            let novo = !self.vivos.contains_key(&i.id);
            let v = self.vivos.entry(i.id).or_default();
            v.andou += i.vel * passo;
            // Quem está na mão se mexe em todo quadro da tela.
            if pulo || novo || matches!(i.fazer, Bote::Mao | Bote::Voar) {
                (v.t, v.pisou) = (i.t, v.andou);
                let (alto, q) = pose(i, v.t, v.pisou);
                let p = vec3(i.p.x, chao(i.p) + i.alto + alto, i.p.y);
                v.m = Affine3A::from_rotation_translation(Quat::from_rotation_y(i.giro.to_radians()) * q, p) * Affine3A::from_translation(Vec3::Y * -MEIO);
            }
            let v = *v;
            let quem = Alvo::Inseto(i.id);
            let por = |id, m: Affine3A| Corpo { realce: if realce == Some(quem) { 0.55 } else { 0.0 }, ..Corpo::novo(id, m) };
            cena.corpos.push(por(peca.id, v.m));
            for x in &peca.partes {
                if let Some(q) = mexe(&x.nome, x.eixo, i, v.t, v.pisou) {
                    cena.corpos.push(por(x.id, v.m * Affine3A::from_rotation_translation(q, x.pivo)));
                }
            }
            // O cogumelo que ela leva nas costas.
            if i.leva > 0
                && let (Some(p), Some(muda)) = (peca.ponto("carga"), a.acha("canteiro").and_then(|c| c.partes.iter().find(|x| x.nome == "muda6")))
            {
                let s = Vec3::splat(0.75 + 0.12 * (i.leva as f32 - 1.0).min(2.0));
                cena.corpos.push(Corpo::novo(muda.id, v.m * Affine3A::from_scale_rotation_translation(s, Quat::from_rotation_z(0.10 * (v.pisou * 9.0).sin()), p)));
            }

            let meio = v.m.transform_point3(Vec3::Y * MEIO);
            self.topos.insert(i.id, meio + Vec3::Y * 0.50);
            if i.fazer != Bote::Fugir {
                let frente = v.m.transform_vector3(Vec3::Z) * if besouro { 0.45 } else { 0.35 };
                capsulas.push(Capsula { quem, a: meio - frente, b: meio + frente, raio: if besouro { 0.55 } else { 0.42 } });
            }
            if i.alto > 0.1 {
                cena.marcas.push(Marca::Sombra { p: i.p, raio: 0.50, cor: vec4(0.0, 0.0, 0.0, 0.45) });
            }
            cena.empurra.push(vec4(i.p.x, i.p.y, 0.5, if i.alto > 0.3 { 0.0 } else { 1.0 }));
        }
    }
}

/// Quanto a parte `nome` gira neste instante. `None` = não aparece.
fn mexe(nome: &str, eixo: Vec3, i: &Inseto, t: f32, pisou: f32) -> Option<Quat> {
    // Lado esquerdo do modelo, que fica em -X.
    let lado = if nome.ends_with("_e") { 1.0 } else { -1.0 };
    let (gira, ergue) = (Quat::from_rotation_y, Quat::from_rotation_z);
    Some(match nome {
        // Três patas no chão enquanto as outras três avançam: 1, 3 e 5 contra 2, 4 e 6.
        _ if nome.starts_with("pata") => {
            let k = nome.as_bytes()[4] - b'0';
            let lado = if k <= 3 { 1.0 } else { -1.0 };
            let esperneia = matches!(i.fazer, Bote::Mao | Bote::Tonto | Bote::Voar);
            // Do quadril ao pé e quanto a pata abre. O pé que pisa anda para trás o mesmo que o corpo anda para a frente.
            let (longe, abre) = if i.praga == Praga::Besouro { (0.55, 0.30) } else { (0.46, 0.26) };
            let volta = if esperneia { t * 21.0 + f32::from(k) * 1.7 } else { pisou / (longe * abre) };
            let f = volta + if k.is_multiple_of(2) { PI } else { 0.0 };
            let (abre, sobe) = if voa(i) {
                (-0.5, 0.35)
            } else if i.vel > 0.05 || esperneia {
                (abre * f.sin(), 0.30 * f.cos().max(0.0))
            } else {
                (0.05 * (t * 3.0 + f32::from(k)).sin(), 0.0)
            };
            ergue(-lado * sobe) * gira(lado * abre)
        }
        "antenas" => Quat::from_rotation_x(0.16 * (t * 7.0).sin() + if i.fazer == Bote::Comer { 0.35 } else { 0.0 }),
        "mandibula_e" | "mandibula_d" => {
            // Roendo, a serra abre devagar e fecha num estalo.
            let m = (t * 1.9).fract();
            let abre = if i.fazer == Bote::Comer { 0.42 * (m / 0.8).min(1.0) * ((1.0 - m) / 0.2).min(1.0) } else { 0.10 + 0.05 * (t * 2.0).sin() };
            gira(-lado * abre)
        }
        "elitro_e" | "elitro_d" => Quat::from_axis_angle(eixo, if voa(i) { lado * 0.95 } else { 0.0 }),
        "asa_e" | "asa_d" if voa(i) => {
            // Borrão de asa: em cima num quadro de boneco, embaixo no outro.
            let bate = if (t * QPS).round() % 2.0 == 0.0 { 0.75 } else { -0.35 };
            ergue(-lado * bate) * gira(lado * 1.25)
        }
        // Guardadas debaixo da casca, elas não aparecem.
        "asa_e" | "asa_d" => return None,
        _ => Quat::IDENTITY,
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    fn bicho(praga: Praga, fazer: Bote, vel: f32) -> Inseto {
        Inseto { id: 1, praga, p: Vec2::ZERO, alto: 0.0, giro: 0.0, vel, v: Vec3::ZERO, fazer, t: 0.0, rota: vec![], coragem: 1.0, alvo: None, leva: 0, lado: 0, foi: false }
    }

    /// Quem pisa vai para trás na mesma medida em que o corpo vai para a frente, e sempre sobram três patas no chão.
    #[test]
    fn anda_em_tripode_sem_escorregar() {
        for (praga, larga) in [(Praga::Formiga, 0.46), (Praga::Besouro, 0.55)] {
            let i = bicho(praga, Bote::Vir, 1.0);
            let pe = |k: u8, andou: f32| {
                let s = if k <= 3 { -1.0 } else { 1.0 };
                mexe(&format!("pata{k}"), Vec3::Y, &i, 0.0, andou).expect("pata") * vec3(s * larga, 0.0, 0.0)
            };
            let mut pior: f32 = 0.0;
            for n in 0..240 {
                let (a, b) = (n as f32 * 0.01, n as f32 * 0.01 + 0.01);
                let baixo = (1..=6).filter(|k| pe(*k, a).y < 0.02).count();
                assert!(baixo >= 3, "{praga:?} ficou com {baixo} patas no chão em {a}");
                // No meio do passo, que é quando o olho segue a pata.
                let pisam = (1..=6).filter(|k| pe(*k, a).y < 1e-3 && pe(*k, b).y < 1e-3 && pe(*k, a).z.abs() < larga * 0.15);
                pior = pisam.map(|k| (pe(k, b).z - pe(k, a).z + 0.01).abs()).fold(pior, f32::max);
            }
            assert!(pior < 0.003, "{praga:?} patina: {pior}");
        }
    }

    #[test]
    fn asa_so_aparece_no_voo_e_a_casca_abre_para_fora() {
        let (parado, mut foge) = (bicho(Praga::Besouro, Bote::Comer, 0.0), bicho(Praga::Besouro, Bote::Fugir, 1.0));
        foge.alto = 1.0;
        assert!(mexe("asa_e", Vec3::Y, &parado, 0.0, 0.0).is_none() && mexe("asa_e", Vec3::Y, &foge, 0.0, 0.0).is_some());
        for (nome, s) in [("elitro_e", -1.0), ("elitro_d", 1.0), ("asa_e", -1.0), ("asa_d", 1.0)] {
            let q = mexe(nome, Vec3::Y, &foge, 0.0, 0.0).expect("aparece");
            assert!((q * -Vec3::Z).x * s > 0.5, "{nome} abriu para dentro");
        }
        assert!((mexe("mandibula_e", Vec3::Y, &parado, 0.4, 0.0).expect("serra") * Vec3::Z).x < -0.2, "a serra não abre");
    }
}
