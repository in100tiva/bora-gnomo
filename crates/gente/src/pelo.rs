//! Barbas, bigodes, tranças e cabelo: mechas grossas de lã, com o fio correndo para a ponta.
use crate::aparencia::{Fase, Jeito, Pelo};
use crate::bancada::*;
use crate::boneco::Boneco;
use forja::esqueleto::Osso;
use forja::prelude::*;

/// Tudo que é pelo no boneco. `rosto` e `corpo` servem para as mechas encostarem sem atravessar.
pub fn pelos(b: &Boneco, rosto: &Pano, corpo: &Pano) -> Malha {
    let mut m = nuca(b, rosto);
    match b.a.pelo {
        Pelo::Nenhum => m.somar(franja(b, rosto)),
        Pelo::Tranca => m.somar(franja(b, rosto)).somar(trancas(b, corpo)),
        Pelo::Bigode => m.somar(bigode(b)),
        Pelo::Curta if b.a.jeito == Jeito::Tagarela => m.somar(bigode(b)).somar(barba_crespa(b, rosto)),
        Pelo::Curta | Pelo::Longa => m.somar(bigode(b)).somar(barba(b, rosto, corpo)),
    };
    m
}

/// Tom de uma mecha: cada uma puxa um pouco para o claro ou para o escuro.
fn tom(b: &Boneco, d: &mut Dado) -> Vec3 {
    cor::variar(b.a.pelo_cor, d, 0.13)
}

/// Altura (em cabeças) de onde a barba nasce no lado `a` do rosto: contorna a boca e sobe até a orelha.
fn raiz(b: &Boneco, a: f32) -> f32 {
    let queixo = (0.225 - 0.86 * b.f.boca.y).min(0.11);
    queixo + (0.47 - queixo) * (a.abs() / 78.0).min(1.0).powf(1.7)
}

/// Barba de mechas sobrepostas, da costeleta ao queixo: seis largas atrás e três na frente.
fn barba(b: &Boneco, rosto: &Pano, corpo: &Pano) -> Malha {
    let (h, k) = (b.m.cabeca, b.k);
    let mut d = b.dado(3);
    let comprido = match (b.a.pelo, b.a.fase) {
        (Pelo::Longa, Fase::Velho) => 0.40,
        (Pelo::Longa, _) => 0.30,
        _ if b.a.jeito == Jeito::Fingido => 0.17,
        _ => 0.10,
    } * k;
    let mut m = Malha::nova();
    for (camada, angulos) in [(0.0f32, &[-78.0f32, -50.0, -17.0, 17.0, 50.0, 78.0][..]), (1.0, &[-33.0, 0.0, 33.0][..])] {
        for &a in angulos {
            let a = a + d.mm(3.0);
            let lado = a.abs() / 78.0;
            let y0 = b.rosto(0.0, raiz(b, a) - camada * 0.02, 0.0).y;
            let dir = rumo(a);
            let nasce = rosto.em_volta(a, y0).map_or(dir * 0.4 * h, |t| t.0);
            let cai = 1.0 - if b.f.quadrado { 0.60 * lado.powi(3) } else { 0.66 * lado.powf(1.2) };
            let ponta = b.em(Osso::Cabeca).y - comprido * cai * d.entre(0.92, 1.06) + camada * 0.02 * k;
            let fecha = if b.f.quadrado { 0.74 } else { 0.52 };
            let fim = vec3(nasce.x * fecha + d.mm(0.012), ponta, nasce.z + 0.02 * k);
            let meio = nasce.lerp(fim, 0.45) + dir * 0.035 * k;
            let esp = 0.050 * k * d.entre(0.9, 1.1);
            let pts = corpo.afastar(vec![nasce - dir * 0.012 * h, nasce + dir * 0.022 * k - Vec3::Y * 0.030 * k, meio, fim], esp * 0.42 + camada * 0.020 * k);
            let larg = (0.088 - 0.012 * camada) * k * d.entre(0.92, 1.1);
            m.somar(mecha(&pts, |p| vec3(p.x, 0.02, p.z), larg, esp, 8, 9).cor(tom(b, &mut d)));
        }
    }
    m.osso(Osso::Barba as u8)
}

/// Barba crespa: um forro grosso no rosto e cachos enrolados por cima.
fn barba_crespa(b: &Boneco, rosto: &Pano) -> Malha {
    let (h, k) = (b.m.cabeca, b.k);
    let mut d = b.dado(3);
    let y = |q: f32| b.rosto(0.0, q, 0.0).y;
    let forro = |u: f32, v: f32| { let a = mistura(-84.0, 84.0, u); (a, mistura(y(-0.03), y(raiz(b, a)), v)) };
    let mut m = manto(rosto, 10, 3, 0.034 * k, forro).pintar(Mat::Barba, b.a.pelo_cor * 0.75).trocar_uv();
    for (linha, angulos) in [(0.0f32, &[-80.0f32, -57.0, 57.0, 80.0][..]), (1.0, &[-66.0, -40.0, -13.0, 13.0, 40.0, 66.0][..]), (2.0, &[-27.0, 0.0, 27.0][..])] {
        for &a in angulos {
            let a = a + d.mm(3.0);
            let q = [raiz(b, a) - 0.07, raiz(b, a) - 0.16, -0.17][linha as usize].max(-0.17 + 0.07 * (2.0 - linha)) + d.mm(0.015);
            let (p, n) = rosto.em_volta(a, y(q.max(0.03))).unwrap_or((rumo(a) * 0.4 * h, rumo(a)));
            let c = vec3(p.x, y(q), p.z) + rumo(a) * (0.036 + 0.004 * linha) * k;
            let lado = Vec3::Y.cross(n).normalize_or(Vec3::X);
            let (r, gira, ini) = (0.034 * k * d.entre(0.92, 1.12), if d.chance(0.5) { 1.0 } else { -1.0 }, d.entre(0.9, 1.9));
            // Caracol: uma volta e um quarto, fechando para o meio e saltando para fora.
            let espiral: Vec<Vec3> = (0..11)
                .map(|i| i as f32 / 10.0)
                .map(|t| {
                    let (s, co) = (ini + 7.4 * t).sin_cos();
                    c + (lado * co * gira + Vec3::Y * s) * r * (1.0 - 0.52 * t) + rumo(a) * 0.026 * k * t
                })
                .collect();
            m.somar(tubo(&espiral, |t| 0.0205 * k * (0.75 + 0.35 * (PI * t).sin() - 0.20 * t), 6, Ponta::Aberta).pintar(Mat::Barba, tom(b, &mut d) * 1.08));
        }
    }
    m.osso(Osso::Barba as u8)
}

/// Bigode de duas mechas. O do caprichoso passa das orelhas e tem as pontas enroladas: é a silhueta dele.
fn bigode(b: &Boneco) -> Malha {
    let h = b.m.cabeca;
    let mut d = b.dado(4);
    let sozinho = b.a.pelo == Pelo::Bigode;
    let (pts, larg, esp): (&[[f32; 3]], f32, f32) = if b.a.jeito == Jeito::Caprichoso {
        (&[[0.01, 0.275, 0.50], [0.17, 0.245, 0.52], [0.36, 0.200, 0.47], [0.56, 0.205, 0.43], [0.71, 0.280, 0.41], [0.735, 0.395, 0.41], [0.655, 0.450, 0.42], [0.600, 0.395, 0.44]], 0.120, 0.105)
    } else if b.a.jeito == Jeito::Tagarela {
        // Levantado pela risada.
        (&[[0.01, 0.310, 0.50], [0.15, 0.305, 0.52], [0.30, 0.290, 0.46], [0.41, 0.330, 0.40]], 0.130, 0.120)
    } else if sozinho {
        (&[[0.01, 0.285, 0.50], [0.17, 0.265, 0.53], [0.34, 0.170, 0.44], [0.43, 0.030, 0.37], [0.45, -0.10, 0.36]], 0.185, 0.130)
    } else {
        (&[[0.01, 0.285, 0.50], [0.16, 0.262, 0.53], [0.32, 0.190, 0.45], [0.41, 0.085, 0.37]], 0.160, 0.125)
    };
    juntar([1.0, -1.0].map(|l| {
        let p: Vec<Vec3> = pts.iter().map(|q| b.rosto(l * q[0], q[1] + d.mm(0.012), q[2])).collect();
        mecha(&p, |_| vec3(l * 0.35, 0.25, 1.0), larg * h, esp * h, 8, 14).cor(tom(b, &mut d) * 1.05)
    }))
    .osso(Osso::Cabeca as u8)
}

/// Cabelo da nuca, de orelha a orelha, saindo de baixo do gorro.
fn nuca(b: &Boneco, rosto: &Pano) -> Malha {
    let h = b.m.cabeca;
    let mut d = b.dado(5);
    juntar((0..7).map(|k| {
        let a = 104.0 + 152.0 * k as f32 / 6.0 + d.mm(5.0);
        let dir = rumo(a);
        let fim = d.entre(0.06, 0.16);
        let pts: Vec<Vec3> = [0.84, 0.62, 0.38, fim]
            .iter()
            .enumerate()
            .map(|(k, &y)| {
                let eixo = vec3(0.0, b.rosto(0.0, y, 0.0).y, 0.0);
                let p = rosto.tocar(eixo + dir * 1.5, -dir).map_or(eixo + dir * 0.45 * h, |t| t.0);
                p + dir * h * if k == 3 { 0.055 } else { 0.020 }
            })
            .collect();
        mecha(&pts, |p| vec3(p.x, 0.0, p.z), 0.27 * h, 0.11 * h, 6, 5).cor(tom(b, &mut d) * 0.92)
    }))
    .osso(Osso::Cabeca as u8)
}

/// Franja repartida, de baixo da barra do gorro até a orelha.
fn franja(b: &Boneco, rosto: &Pano) -> Malha {
    let h = b.m.cabeca;
    let mut d = b.dado(6);
    let mut m = Malha::nova();
    for l in [1.0, -1.0] {
        for (pts, larg) in [([(0.02, 0.88), (0.22, 0.83), (0.40, 0.70), (0.49, 0.48)], 0.17), ([(0.10, 0.90), (0.30, 0.86), (0.44, 0.76), (0.485, 0.62)], 0.13)] {
            let p: Vec<Vec3> = pts
                .iter()
                .map(|&(x, y)| {
                    let p = b.rosto(l * (x + d.mm(0.015)), y + d.mm(0.015), 0.0);
                    let z = rosto.tocar(p + Vec3::Z, Vec3::NEG_Z).map_or(0.05 * h, |t| t.0.z);
                    p + Vec3::Z * (z + 0.018 * h)
                })
                .collect();
            m.somar(mecha(&p, |p| vec3(p.x, (p.y - b.rosto(0.0, 0.5, 0.0).y) * 0.8, p.z), larg * h, 0.085 * h, 6, 6).cor(tom(b, &mut d)));
        }
    }
    m.osso(Osso::Cabeca as u8)
}

/// Duas tranças de três pernas por cima dos ombros, com fita na ponta.
fn trancas(b: &Boneco, corpo: &Pano) -> Malha {
    let k = b.k;
    let mut d = b.dado(7);
    let comprida = if b.a.fase == Fase::Velho { 1.35 } else { 1.0 };
    let fita_cor = *d.escolhe(&[cor::FELTRO_VERMELHO, cor::hex(0x4C9C96), cor::FELTRO_MOSTARDA, cor::hex(0xE6D9BC)]);
    let pescoco = b.em(Osso::Cabeca).y;
    let mut m = Malha::nova();
    for l in [1.0, -1.0] {
        let cai = 0.27 * k * comprida * d.entre(0.94, 1.06);
        let pts = vec![
            b.rosto(l * 0.45, 0.36, 0.02),
            b.rosto(l * 0.53, 0.14, 0.12),
            vec3(l * 0.150 * k, pescoco - 0.06 * k, 0.12 * k),
            vec3(l * 0.128 * k, pescoco - cai * 0.6, 0.15 * k),
            vec3(l * 0.115 * k + d.mm(0.01), pescoco - cai, 0.15 * k),
        ];
        let c = curva(&corpo.afastar(pts, 0.036 * k), 40);
        let (voltas, larg, fino, r) = (2.4 * comprida, 0.021 * k, 0.013 * k, 0.0185 * k);
        let quadro = |t: f32| {
            let p = na_linha(&c, t);
            let eixo = (na_linha(&c, t + 0.04) - na_linha(&c, t - 0.04)).normalize_or(Vec3::NEG_Y);
            let fora = vec3(p.x, 0.0, p.z);
            let fora = (fora - eixo * fora.dot(eixo)).normalize_or(Vec3::Z);
            (p, eixo.cross(fora), fora)
        };
        let gordo = |t: f32| 0.82 + 0.30 * (PI * (0.15 + 0.7 * t)).sin();
        for perna in 0..3 {
            let passos = (8.0 * voltas) as usize;
            let caminho: Vec<Vec3> = (0..=passos)
                .map(|i| {
                    let t = i as f32 / passos as f32;
                    let f = TAU * (voltas * t + perna as f32 / 3.0);
                    let (p, lado, fora) = quadro(t);
                    p + (lado * f.sin() * larg + fora * (2.0 * f).sin() * fino) * gordo(t)
                })
                .collect();
            m.somar(tubo(&caminho, |t| r * 1.06 * gordo(t), 4, Ponta::Aberta).pintar(Mat::Barba, tom(b, &mut d)));
        }
        // Fita amarrada e a sobra de fios embaixo dela.
        let (p, lado, fora) = quadro(1.0);
        for x in [-0.55, 0.0, 0.55] {
            let fim = p + (Vec3::NEG_Y * 0.075 + lado * x * 0.045 + fora * 0.004) * k;
            m.somar(mecha(&[p + Vec3::Y * 0.012 * k, p.lerp(fim, 0.5) + lado * x * 0.012 * k, fim], |_| fora, 0.036 * k, 0.028 * k, 5, 4).cor(tom(b, &mut d)));
        }
        m.somar(elipsoide(0.032 * k, 0.017 * k, 0.026 * k, 2).mover_v(p).pintar(Mat::Feltro, fita_cor));
        for x in [-1.0, 1.0] {
            let q = p + fora * 0.022 * k;
            let asa = [q, q + (lado * x * 0.030 + Vec3::Y * 0.016) * k, q + (lado * x * 0.056 + Vec3::Y * 0.004) * k];
            m.somar(mecha(&asa, |_| fora, 0.036 * k, 0.018 * k, 5, 4).pintar(Mat::Feltro, fita_cor));
        }
    }
    // Do meio para baixo a trança acompanha a barba, que balança; em cima ela é da cabeça.
    let (a, z) = (b.em(Osso::Cabeca).y, b.em(Osso::Cabeca).y - 0.12 * k);
    m.cada(|v| {
        let t = degrau(a, z, v.p.y);
        (v.ossos, v.peso) = if t > 0.5 { ([Osso::Barba as u8, Osso::Cabeca as u8], 1.0 - t) } else { ([Osso::Cabeca as u8, Osso::Barba as u8], t) };
    })
}
