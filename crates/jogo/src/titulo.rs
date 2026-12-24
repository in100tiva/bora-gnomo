//! Fora da partida: a vila dormindo atrás do letreiro e a abertura de uma vila nova.
use crate::acervo::Acervo;
use crate::camera::Olhar;
use crate::cenario::lampada;
use glam::{Affine3A, Mat3, Quat, Vec3, vec2, vec3};
use motor::{Cena, Corpo, Lampada};
use simula::{Fazer, Mapa, Mundo, Parte, mapa::COMECO};

/// A fogueira de perto, com a mata escura atrás.
pub const OLHAR: Olhar = Olhar::novo(-2.2, 0.0, 12.8, 22.0, -15.0);

/// Põe todo mundo dormindo em volta da fogueira. Serve só de cenário: esta vila não anda.
pub fn dormindo(m: &mut Mundo) {
    (m.parte, m.hora) = (Parte::Noite, m.hora.min(20.0) + 12.0);
    m.ladroes.clear();
    m.soltos.clear();
    // O que o jogador ergueu entre a câmera e o letreiro sai de cena; o que está atrás fica, e mostra a vila dele.
    let mut n = 0;
    m.lugares.retain(|l| {
        n += 1;
        n <= COMECO.len() || (OLHAR.alvo - l.p).dot(simula::rumo(OLHAR.giro)) > 3.0 + l.tipo.raio()
    });
    let lugares = m.mapa.assentos();
    // Bancos que ninguém corta na beira da tela nem tapam o letreiro.
    let bancos = [0, 3, 4, 8, 1];
    for (k, g) in m.gnomos.iter_mut().enumerate() {
        g.fazer = Fazer::Fora;
        if let Some((p, giro, _)) = bancos.get(k).and_then(|b| lugares.get(*b)) {
            (g.p, g.giro, g.alto, g.cama, g.carga, g.t) = (*p, giro + 180.0, 0.0, None, None, 2.0 + k as f32 * 3.7);
            // Um só continua de olho aberto, para parecer que a vila é vigiada.
            g.fazer = if k == 1 { Fazer::Sentar } else { Fazer::Cochilar };
            if k != 1 {
                g.p += simula::rumo(*giro + 180.0) * 0.55;
            }
        }
    }
}

/// O tempo dos bonecos anda, a simulação não.
pub fn respirar(m: &mut Mundo, dt: f32) {
    m.gnomos.iter_mut().for_each(|g| g.t += dt);
}

/// Crava o letreiro no chão da clareira, onde a câmera o vê no alto e um pouco para a esquerda.
pub fn letreiro(cena: &mut Cena, a: &Acervo, mapa: &Mapa, aspecto: f32) {
    let Some(p) = a.acha("letreiro") else { return };
    let c = cena.camera;
    let f = (c.alvo - c.olho).normalize();
    let r = f.cross(Vec3::Y).normalize();
    let u = r.cross(f);
    let meia = (c.fov.to_radians() * 0.5).tan();
    // Os pés das estacas aparecem no meio da tela; a distância é a que os faz tocar o chão.
    let raio = f - u * meia * 0.07 - r * meia * aspecto * 0.31;
    let longe = (0..3).fold(12.0, |d, _| (c.olho.y - mapa.altura(vec2(c.olho.x + raio.x * d, c.olho.z + raio.z * d))) / -raio.y);
    let pe = c.olho + raio * longe;
    // Ocupa pouco mais da metade da largura, em qualquer formato de tela.
    let (min, max) = p.limites;
    let s = longe * meia * 2.0 * (0.50 * aspecto / (max.x - min.x)).min(0.46 / (max.y * u.y));
    let m = Affine3A::from_scale_rotation_translation(Vec3::splat(s), Quat::from_mat3(&Mat3::from_cols(r, Vec3::Y, r.cross(Vec3::Y))), pe) * Affine3A::from_translation(vec3((min.x + max.x) * -0.5, 0.0, 0.0));
    let onde = pe + Vec3::Y * max.y * s * 0.55;
    cena.corpos.push(Corpo { aceso: 1.0, ..Corpo::novo(p.id, m) });
    for (k, x) in p.partes.iter().enumerate() {
        let vento = (cena.t * 1.3 + k as f32 * 0.55).sin() * 0.055 + (cena.t * 2.9 + k as f32 * 1.7).sin() * 0.020;
        cena.corpos.push(Corpo::novo(x.id, m * Affine3A::from_rotation_translation(Quat::from_axis_angle(x.eixo, vento), x.pivo)));
    }
    cena.lampadas.extend(p.luzes.iter().map(|l| lampada(l, &m, 1.0, cena.t)));
    // O fogo é a luz da cena; esta só deixa ler as letras.
    cena.lampadas.push(Lampada { p: onde - f * 3.4 + u * 0.6 + r * 0.8, cor: vec3(1.0, 0.66, 0.36) * 8.0, raio: 10.0 });
    // Nítido é o nome do jogo; a fogueira fica logo antes e quase não borra.
    (cena.camera.foco, cena.camera.desfoque) = (Some(longe * 0.94), cena.camera.desfoque * 0.42);
}

/// Frases da abertura: quando entram, quanto ficam e de onde a câmera olha.
pub struct Quadro {
    pub texto: &'static str,
    pub dura: f32,
    pub de: Olhar,
    pub ate: Olhar,
    /// Hora do dia no começo e no fim do quadro.
    pub horas: (f32, f32),
}

pub const ABERTURA: [Quadro; 5] = [
    Quadro { texto: "No fundo da mata tem uma vila que cabe num canteiro.", dura: 5.2, de: Olhar::novo(3.0, -4.0, 40.0, -30.0, 2.0), ate: Olhar::novo(1.0, -1.0, 33.0, -10.0, 0.0), horas: (22.0, 22.4) },
    Quadro { texto: "Lá moram uns gnomos. Bons de prosa, melhores de cochilo.", dura: 5.4, de: Olhar::novo(-2.0, 4.0, 11.0, 40.0, -10.0), ate: Olhar::novo(-1.0, 3.6, 9.0, 26.0, -12.0), horas: (22.6, 23.0) },
    Quadro { texto: "De noite, alguém anda levando as coisas deles.", dura: 5.0, de: Olhar::novo(6.0, -8.0, 14.0, 60.0, -12.0), ate: Olhar::novo(6.6, -8.6, 11.0, 44.0, -14.0), horas: (24.6, 25.4) },
    Quadro { texto: "Eles não pretendem fazer nada a respeito.", dura: 4.4, de: Olhar::novo(-7.0, -5.0, 12.0, 4.0, -8.0), ate: Olhar::novo(-7.6, -6.0, 9.5, -8.0, -10.0), horas: (28.2, 28.9) },
    Quadro { texto: "A não ser que alguém cutuque.", dura: 4.6, de: Olhar::novo(0.0, 0.0, 18.0, -6.0, -4.0), ate: Olhar::novo(0.0, 0.5, 27.0, 14.0, 0.0), horas: (29.0, 29.4) },
];

/// O quadro que está passando em `t`, a fração dele e quanto a frase aparece.
pub fn abertura(mut t: f32) -> Option<(&'static Quadro, f32, f32)> {
    for q in &ABERTURA {
        if t < q.dura {
            let opaco = (t / 0.6).min(1.0) * ((q.dura - t) / 0.5).min(1.0);
            return Some((q, t / q.dura, opaco));
        }
        t -= q.dura;
    }
    None
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn abertura_passa_por_todas_as_frases_e_acaba() {
        let total: f32 = ABERTURA.iter().map(|q| q.dura).sum();
        assert!(total < 30.0, "abertura longa demais: {total} s");
        let vistas: std::collections::BTreeSet<_> = (0..(total * 60.0) as u32).filter_map(|k| abertura(k as f32 / 60.0)).map(|q| q.0.texto).collect();
        assert_eq!(vistas.len(), ABERTURA.len());
        assert!(abertura(total + 0.01).is_none());
    }
}
