//! O que balança sozinho: gorro, barba e cachecol ficam para trás do corpo e voltam oscilando.
use forja::esqueleto::{Osso, PAI, Pose, Repouso};
use glam::{Affine3A, Quat, Vec3, vec3};
use std::f32::consts::TAU;

/// Um pano preso a um osso, com uma mola que puxa a ponta para o lugar.
struct Fio {
    osso: Osso,
    /// Ponta do pano a partir do osso. A do gorro cai para trás: assim um pulo também a dobra.
    ponta: Vec3,
    /// Balanços por segundo.
    hz: f32,
    /// 0 = balança para sempre, 1 = volta sem passar do ponto.
    freio: f32,
    /// Maior atraso, em comprimentos do pano.
    max: f32,
}

/// Da base para a ponta: o atraso de um pedaço do gorro carrega o seguinte, como num chicote.
const FIOS: [Fio; 5] = [
    Fio { osso: Osso::Gorro1, ponta: vec3(0.0, 0.20, -0.02), hz: 4.6, freio: 0.42, max: 0.22 },
    Fio { osso: Osso::Gorro2, ponta: vec3(0.0, 0.14, -0.05), hz: 3.2, freio: 0.30, max: 0.55 },
    Fio { osso: Osso::Gorro3, ponta: vec3(0.0, 0.09, -0.06), hz: 2.4, freio: 0.24, max: 1.0 },
    Fio { osso: Osso::Barba, ponta: vec3(0.0, -0.19, 0.04), hz: 3.4, freio: 0.34, max: 0.6 },
    Fio { osso: Osso::Cachecol, ponta: vec3(0.0, -0.22, 0.05), hz: 2.7, freio: 0.28, max: 1.2 },
];
/// Os três primeiros fios são o gorro.
const GORRO: usize = 3;
/// Deslocamento num passo só, em u, a partir do qual é teleporte e não movimento.
const SALTO: f32 = 0.7;

#[derive(Clone, Copy, Debug, Default)]
struct Mola {
    /// Onde a ponta estaria sem atraso, no mundo.
    alvo: Vec3,
    atraso: Vec3,
    vel: Vec3,
}

/// Memória do balanço de um gnomo. Guarde uma por gnomo e passe sempre a mesma.
#[derive(Clone, Copy, Debug, Default)]
pub struct Molas {
    viva: bool,
    molas: [Mola; FIOS.len()],
}

/// Soma à pose o balanço do gorro, da barba e do cachecol. `m` é a matriz do gnomo no mundo e `dt` o
/// tempo desde a chamada anterior. A pose tem de chegar limpa: guarde a do gesto e passe uma cópia.
/// Quem está pendurado pelo gorro (`Pendurado`) fica com o gorro esticado.
pub fn seguir(pose: &mut Pose, rep: &Repouso, estado: &mut Molas, dt: f32, m: Affine3A) {
    let dt = dt.clamp(0.0, 0.1);
    // Só pendurado o corpo inteiro fica abaixo da origem do gnomo.
    let preso = pose.t[Osso::Raiz as usize].y < -0.5 * rep[Osso::Cabeca as usize].y;
    for (k, (fio, mola)) in FIOS.iter().zip(&mut estado.molas).enumerate() {
        let o = fio.osso as usize;
        let w = pose.mundo(rep);
        let aqui = m * w[o];
        let alvo = aqui.transform_point3(fio.ponta);
        let pano = alvo - Vec3::from(aqui.translation);
        let andou = alvo - mola.alvo;
        mola.alvo = alvo;
        if !estado.viva || (preso && k < GORRO) {
            (mola.atraso, mola.vel) = (Vec3::ZERO, Vec3::ZERO);
            continue;
        }
        if andou.length_squared() < SALTO * SALTO {
            mola.atraso -= andou;
        }
        oscilar(mola, fio, dt);
        let lim = fio.max * pano.length();
        if mola.atraso.length_squared() > lim * lim {
            let fora = mola.atraso.normalize();
            mola.atraso = fora * lim;
            mola.vel -= fora * mola.vel.dot(fora).max(0.0);
        }
        let pai = (m * w[PAI[o] as usize]).to_scale_rotation_translation().1;
        // Barba e cachecol esbarram no peito: para dentro do corpo quase não vão.
        let mut puxa = pai.inverse() * mola.atraso;
        if k >= GORRO {
            puxa.z = puxa.z.max(0.2 * puxa.z);
        }
        let pano = pai.inverse() * pano;
        let eixo = pano.normalize();
        let torto = (pano + puxa.reject_from_normalized(eixo)).normalize();
        pose.g[o] = (Quat::from_rotation_arc(eixo, torto) * pose.g[o]).normalize();
    }
    estado.viva = true;
}

/// Solução exata da mola amortecida: não explode com nenhum `dt`.
fn oscilar(m: &mut Mola, fio: &Fio, dt: f32) {
    let w0 = TAU * fio.hz;
    let (z, wd) = (fio.freio * w0, w0 * (1.0 - fio.freio * fio.freio).sqrt());
    let (s, c) = (wd * dt).sin_cos();
    let e = (-z * dt).exp();
    let (d, v) = (m.atraso, m.vel);
    m.atraso = (d * c + (v + d * z) / wd * s) * e;
    m.vel = (v * c - (v * z + d * w0 * w0) / wd * s) * e;
}
