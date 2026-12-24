//! O gorro: cone de feltro grosso com dobras moles, barra virada com pespunte e um achado por dono.
//! É o que mais se vê de cima e por onde a mão pega o gnomo.
use crate::aparencia::{Fase, Jeito};
use crate::bancada::*;
use crate::boneco::Boneco;
use crate::tralha::*;
use forja::esqueleto::Osso;
use forja::prelude::*;

/// O molde de um gorro. Comprimentos do eixo em alturas de gorro, a partir do osso `Gorro1`.
struct Corte {
    eixo: &'static [[f32; 3]],
    /// Raio na barra em alturas de cabeça, e na ponta em u.
    raio: f32,
    ponta: f32,
    /// Menor que 1 afina logo; maior que 1 fica cheio até perto da ponta.
    afina: f32,
    /// Dobras: onde (0..1 do comprimento), fundura e o lado em que o pano mais sobra (0 = frente, 90 = esquerda).
    dobras: &'static [[f32; 3]],
    /// Tombo da barra em graus: para trás e para a esquerda.
    tombo: [f32; 2],
    /// Onde a barra assenta, em alturas de cabeça.
    senta: f32,
    /// Tamanho da barra virada.
    barra: f32,
}

fn corte(b: &Boneco) -> Corte {
    let mut c = match b.a.jeito {
        Jeito::Dorminhoco => Corte {
            eixo: &[[0.0, 0.42, -0.06], [0.02, 0.84, -0.10], [0.14, 1.10, 0.06], [0.38, 1.04, 0.36], [0.60, 0.66, 0.58], [0.70, 0.08, 0.60]],
            raio: 0.51,
            ponta: 0.044,
            afina: 1.05,
            dobras: &[[0.20, 0.7, 230.0], [0.44, 1.0, 45.0], [0.70, 0.5, 60.0]],
            tombo: [6.0, 4.0],
            senta: 0.77,
            barra: 1.10,
        },
        Jeito::Teimoso => Corte { eixo: &[[0.0, 0.5, -0.04], [0.0, 0.9, -0.05], [0.02, 1.32, -0.04]], raio: 0.53, ponta: 0.066, afina: 1.40, dobras: &[[0.42, 0.9, 200.0]], tombo: [7.0, 0.0], senta: 0.79, barra: 1.30 },
        Jeito::Fingido => Corte {
            eixo: &[[0.0, 0.34, -0.05], [0.0, 0.70, -0.08], [0.02, 0.98, -0.05], [0.13, 1.13, 0.05], [0.27, 1.07, 0.14], [0.30, 0.92, 0.16]],
            raio: 0.50,
            ponta: 0.020,
            afina: 0.85,
            dobras: &[[0.26, 0.7, 60.0], [0.56, 0.6, 250.0]],
            tombo: [9.0, -3.0],
            senta: 0.80,
            barra: 0.95,
        },
        Jeito::Fujao => Corte { eixo: &[[0.0, 0.30, -0.16], [0.0, 0.54, -0.50], [0.0, 0.68, -0.92], [0.03, 0.84, -1.36]], raio: 0.51, ponta: 0.026, afina: 0.95, dobras: &[[0.30, 0.9, 180.0], [0.58, 0.7, 180.0]], tombo: [15.0, 2.0], senta: 0.79, barra: 1.0 },
        Jeito::Tagarela => Corte {
            eixo: &[[0.0, 0.40, -0.05], [0.06, 0.76, -0.06], [0.26, 1.02, -0.02], [0.54, 0.98, 0.05], [0.70, 0.70, 0.08]],
            raio: 0.51,
            ponta: 0.026,
            afina: 1.0,
            dobras: &[[0.24, 0.7, 300.0], [0.50, 1.0, 90.0]],
            tombo: [8.0, 4.0],
            senta: 0.79,
            barra: 1.05,
        },
        Jeito::Caprichoso => Corte { eixo: &[[0.0, 0.40, -0.04], [0.0, 0.78, -0.07], [0.01, 1.06, -0.13], [0.02, 1.20, -0.20]], raio: 0.50, ponta: 0.022, afina: 1.0, dobras: &[[0.62, 0.45, 180.0]], tombo: [8.0, 0.0], senta: 0.80, barra: 1.0 },
        Jeito::DoContra => Corte {
            eixo: &[[-0.14, 0.40, 0.0], [-0.44, 0.70, 0.02], [-0.86, 0.80, 0.05], [-1.22, 0.62, 0.08]],
            raio: 0.51,
            ponta: 0.026,
            afina: 0.98,
            dobras: &[[0.26, 0.9, 270.0], [0.55, 0.7, 270.0]],
            tombo: [5.0, -15.0],
            senta: 0.79,
            barra: 1.0,
        },
        Jeito::Medroso => Corte {
            eixo: &[[0.0, 0.24, -0.05], [0.03, 0.56, -0.08], [0.12, 0.80, -0.14], [0.32, 0.88, -0.24], [0.48, 0.72, -0.30]],
            raio: 0.58,
            ponta: 0.026,
            afina: 1.08,
            dobras: &[[0.15, 0.8, 120.0], [0.36, 1.0, 300.0], [0.62, 0.8, 90.0]],
            tombo: [18.0, 0.0],
            senta: 0.65,
            barra: 1.10,
        },
    };
    // A câmera olha de cima: a aba da frente sobe para o olho aparecer.
    c.tombo[0] += 4.0;
    if b.a.fase == Fase::Crianca {
        // Gorro herdado do irmão mais velho.
        c.raio *= 1.14;
        c.senta -= 0.05;
        c.tombo[0] += 6.0;
    }
    c
}

/// Tamanho das dobras do gorro, em comprimentos dele.
const DOBRA: f32 = 0.055;

/// O cone de pano: devolve o ponto na volta `ang` (graus) e na altura `v` (0..1), já com as dobras.
struct Cone {
    eixo: Eixo,
    corte: Corte,
    base: f32,
}

impl Cone {
    fn em(&self, ang: f32, v: f32) -> Vec3 {
        let c = &self.corte;
        let (s, largo) = dobrar_pano(c.dobras, DOBRA, ang, v);
        let s = s.clamp(0.0, 1.0);
        let bico = (1.0 - ((s - 0.93) / 0.07).max(0.0).powi(2)).max(0.0).sqrt();
        let r = mistura(self.base, c.ponta, s.powf(c.afina)) * largo * bico.max(0.02);
        let (p, frente, lado) = self.eixo.em(s);
        let (sn, cs) = ang.to_radians().sin_cos();
        p + (frente * cs * 0.97 + lado * sn) * r
    }
    fn pele(&self, ang: f32, v: f32) -> (Vec3, Vec3) {
        pele(|a, v| self.em(a, v), ang, v)
    }
    /// Alturas em que vale a pena ter vértice: parelhas, e mais juntas nas dobras.
    fn nos(&self) -> Vec<f32> {
        fileiras_das_dobras((0..=11).map(|k| k as f32 / 11.0).chain([0.955, 0.985]).collect(), self.corte.dobras, DOBRA)
    }
}

/// O gorro inteiro, preso aos ossos `Gorro1..3`.
pub fn gorro(b: &Boneco) -> Malha {
    let (h, topo, g) = (b.m.cabeca, b.em(Osso::Gorro1), b.m.gorro);
    let corte = corte(b);
    let mut d = b.dado(8);
    let base = b.rosto(0.0, corte.senta, -0.01);
    let giro = Quat::from_rotation_z((-corte.tombo[1]).to_radians()) * Quat::from_rotation_x((-corte.tombo[0]).to_radians());
    let mut pts = vec![base - giro * Vec3::Y * 0.01, base + giro * Vec3::Y * 0.05 * h / 0.32];
    pts.extend(corte.eixo.iter().map(|q| topo + Vec3::from_array(*q) * g));
    let cone = Cone { eixo: Eixo::novo(&pts, giro * Vec3::Z), base: corte.raio * h, corte };

    let nos = cone.nos();
    let em_v = |t: f32| {
        let s = t.clamp(0.0, 1.0) * (nos.len() - 1) as f32;
        let k = (s as usize).min(nos.len() - 2);
        mistura(nos[k], nos[k + 1], s - k as f32)
    };
    let desbota = if b.a.fase == Fase::Velho { 0.30 } else { 0.14 };
    let corrente = [Osso::Gorro1, Osso::Gorro2, Osso::Gorro3].map(|o| (o, cone.eixo.perto(b.em(o))));
    let lados = 20;
    let mut k = 0;
    let feltro = superficie(lados, nos.len() - 1, |u, t| cone.em(u * 360.0, em_v(t))).cada(|v| {
        // Mais claro para a ponta, onde pega sol; encardido perto da barra.
        let alt = nos[k / (lados + 1)];
        v.cor = b.a.gorro_cor * (0.92 + desbota * alt + 0.10 * fbm3(v.p * 7.0, 2, 5)) * Vec3::ONE.lerp(vec3(0.90, 0.84, 0.78), 0.8 * degrau(0.22, 0.0, alt));
        (v.ossos, v.peso) = ossos_na_linha(alt, &corrente, 0.10);
        k += 1;
    });
    let pano = Pano::novo(&feltro);

    let barra = Barra { base, giro, raio: cone.base, tam: cone.corte.barra * 0.5 + 0.5 * h / 0.32, onda: d.f() * TAU };
    // Metade dos gorros tem a barra da cor da blusa: do céu, separa dois da mesma mania.
    let aba = if b.dado(32).chance(0.5) { b.a.roupa_cor } else { b.a.gorro_cor * 1.06 };
    let linha_em = |c: Vec3| if c.element_sum() > 1.3 { cor::hex(0x7A4A2C) } else { cor::LINHA };
    let linha = linha_em(b.a.gorro_cor);
    let volta: Vec<(Vec3, Vec3)> = (0..=36).map(|k| barra.em(10.0 * k as f32, 0.47)).collect();
    let lado = [100.0, 250.0][usize::from(d.chance(0.5))];
    let costura: Vec<(Vec3, Vec3)> = (0..=30).map(|k| cone.pele(lado, 0.12 + 0.68 * k as f32 / 30.0)).collect();
    let g1 = Osso::Gorro1 as u8;
    let mut m = feltro.com(barra.malha().cor(aba).osso(g1)).mat(Mat::Feltro).triplanar();
    m.somar(pespunte(&volta, 0.048, 0.030, 0.0072, linha_em(aba)).osso(g1));
    m.somar(pano.vestir(pespunte(&costura, 0.042, 0.030, 0.0060, linha)));
    m.somar(ponteira(b, &cone, linha).osso(Osso::Gorro3 as u8));
    // O achado fica de um lado da testa e os remendos do outro; no dorminhoco, longe da ponta caída.
    let lado = if b.a.jeito != Jeito::Dorminhoco && d.chance(0.5) { 1.0 } else { -1.0 };
    m.somar(achado(b, &cone, &barra, &pano, 38.0 * lado));
    m.somar(remendos(b, &cone, &pano, linha, lado));
    m.tremer(0.007, 5.0, b.a.semente as u32 + 41)
}

/// Barra virada para fora, com a beira de cima enrolada.
struct Barra {
    base: Vec3,
    giro: Quat,
    raio: f32,
    tam: f32,
    onda: f32,
}

impl Barra {
    /// Corte da barra, de dentro para fora e de baixo para cima: (para fora, para cima), em u.
    const PERFIL: [Vec2; 10] =
        [vec2(-0.014, 0.000), vec2(0.006, -0.022), vec2(0.034, -0.026), vec2(0.056, -0.010), vec2(0.065, 0.018), vec2(0.062, 0.046), vec2(0.046, 0.066), vec2(0.025, 0.064), vec2(0.011, 0.047), vec2(-0.006, 0.036)];

    /// Ponto e normal da barra na volta `ang` e na fração `t` do corte.
    fn em(&self, ang: f32, t: f32) -> (Vec3, Vec3) {
        let s = t.clamp(0.0, 1.0) * (Self::PERFIL.len() - 1) as f32;
        let k = (s as usize).min(Self::PERFIL.len() - 2);
        let (a, c) = (Self::PERFIL[k], Self::PERFIL[k + 1]);
        let q = a.lerp(c, s - k as f32) * self.tam;
        let r = ang.to_radians();
        let bamba = 0.006 * (3.0 * r + self.onda).sin() + 0.004 * (5.0 * r - self.onda).sin();
        let fora = rumo(ang);
        let p = fora * (self.raio + q.x) * vec3(1.0, 1.0, 0.97) + Vec3::Y * (q.y + bamba);
        let n = (c - a).normalize_or(Vec2::Y);
        (self.base + self.giro * p, self.giro * (fora * n.y - Vec3::Y * n.x))
    }
    fn malha(&self) -> Malha {
        superficie(24, Self::PERFIL.len() - 1, |u, v| self.em(u * 360.0, v).0)
    }
}

/// O que vai pendurado na ponta: pompom no dorminhoco, guizo no tagarela.
fn ponteira(b: &Boneco, cone: &Cone, linha: Vec3) -> Malha {
    let (p, _, _) = cone.eixo.em(1.0);
    match b.a.jeito {
        Jeito::Dorminhoco => {
            let r = 0.058 * b.m.cabeca / 0.32;
            esfera(r, 4).tremer(r * 0.22, 2.2 / r, b.a.semente as u32).mover_v(p - Vec3::Y * r * 0.5).pintar(Mat::Trico, cor::hex(0xE9DFC8)).triplanar()
        }
        Jeito::Tagarela => {
            let r = 0.044 * b.m.cabeca / 0.32;
            let sino = torno(&[vec2(r * 0.55, -r * 1.05), vec2(r * 1.05, -r * 0.8), vec2(r * 0.95, -r * 0.2), vec2(r * 0.75, r * 0.5), vec2(r * 0.35, r * 0.85), vec2(0.0, r * 0.95)], 12, 50.0).pintar(Mat::Metal, cor::LATAO);
            let badalo = esfera(r * 0.34, 2).mover(0.0, -r * 1.02, 0.0).pintar(Mat::Metal, cor::FERRO);
            sino.com(badalo).com(rosca(r * 0.45, r * 0.16, 8, 4).mover(0.0, r * 0.95, 0.0).cor(linha).mat(Mat::Corda)).mover_v(p - Vec3::Y * r * 0.9)
        }
        _ => Malha::nova(),
    }
}

/// O tesouro de cada um, achado no chão da vila e preso no gorro, no lado `frente` (graus) da testa.
fn achado(b: &Boneco, cone: &Cone, barra: &Barra, pano: &Pano, frente: f32) -> Malha {
    let k = b.m.cabeca / 0.32;
    let mut d = b.dado(30);
    // Logo acima da barra, seja o gorro alto ou baixo.
    let no_feltro = |ang: f32, meia: f32| {
        let v = (0.066 * barra.tam + (meia + 0.010) * k) / comprimento(&cone.eixo.p);
        let (p, n) = cone.pele(ang, v.max(0.18));
        (p + n * 0.008 * k, n)
    };
    match (b.a.jeito, d.indice(5)) {
        (Jeito::Fingido, _) => {
            // Pena enfiada na barra, de face para a frente e caída para trás e para fora.
            let (p, n) = cone.pele(105.0, 0.08);
            let sobe = (Vec3::Y - Vec3::Z * 0.50 + rumo(105.0) * 0.35).normalize();
            let face = (rumo(37.0) - sobe * rumo(37.0).dot(sobe)).normalize();
            let q = Quat::from_mat3(&glam::Mat3::from_cols(face, sobe, face.cross(sobe)));
            pena(0.38 * k, cor::hex(0xE8DDC2)).girar(q).mover_v(p + n * 0.020 * k).osso(Osso::Gorro1 as u8)
        }
        (Jeito::Caprichoso, _) => {
            // Fita de cetim em volta da copa, com o laço de lado.
            let volta: Vec<Vec3> = (0..=20).map(|i| cone.pele(18.0 * (i % 20) as f32, 0.135)).map(|(p, n)| p + n * 0.004).collect();
            let faixa = fita(&volta, |_, p| p - cone.eixo.p[8], |_| (0.050 * k, 0.018 * k), 5, 20).pintar(Mat::Feltro, cor::hex(0x9E2F2B));
            let no = pousar(gravata(0.115 * k, cor::hex(0xB8392E)), cone.pele(66.0, 0.150), Vec3::Y);
            pano.vestir(faixa.com(no))
        }
        (_, 0) => juntar([(-7.0, 0.074, 0.0), (7.0, 0.062, 14.0)].map(|(da, l, g)| {
            let (p, _) = barra.em(frente + da, 0.62);
            bolota(l * k).girar_z(g).mover_v(p + rumo(frente + da) * 0.016 * k)
        }))
        .osso(Osso::Gorro1 as u8),
        (_, 1) => pano.vestir(pousar(chave(0.155 * k).girar_z(22.0), no_feltro(frente, 0.075), Vec3::Y)),
        (_, 2) => pano.vestir(pousar(alfinete(0.150 * k).girar_z(-64.0), no_feltro(frente * 0.7, 0.070), Vec3::Y)),
        (_, 3) => pano.vestir(pousar(botaozinho(0.036 * k, 9, cor::hex(0xD8C8A4), cor::hex(0x9A3B2C)), no_feltro(frente * 0.7, 0.036), Vec3::Y)),
        _ => pano.vestir(pousar(margarida(0.058 * k).girar_z(d.mm(40.0)), no_feltro(frente * 0.8, 0.040), Vec3::Y)),
    }
}

/// Um remendo em quase metade dos gorros; no de velho, três. O caprichoso troca o gorro antes de furar.
fn remendos(b: &Boneco, cone: &Cone, pano: &Pano, linha: Vec3, lado: f32) -> Malha {
    let mut d = b.dado(31);
    let onde: &[(f32, f32)] = match (b.a.fase, b.a.jeito) {
        (_, Jeito::Caprichoso) => &[],
        (Fase::Velho, _) => &[(-48.0, 0.27), (150.0, 0.33), (72.0, 0.60)],
        _ if d.chance(0.45) => &[(158.0, 0.33)],
        _ => &[],
    };
    let mut usadas = vec![b.a.gorro_cor, linha];
    juntar(onde.iter().map(|&(ang, v)| {
        let (p, n) = cone.pele(ang * lado + d.mm(12.0), v);
        let cor = destoar(&[cor::FELTRO_MOSTARDA, cor::hex(0x5B7F96), cor::hex(0xA8503C), cor::hex(0xD9C49A), cor::FELTRO_AMEIXA], &usadas, &mut d);
        usadas.push(cor);
        Remendo { tam: vec2(0.095, 0.085) * b.m.cabeca / 0.32, giro: d.mm(20.0), mat: Mat::Linho, cor, linha, semente: d.u() as u64 }.em(pano, p + n * 0.2, -n)
    }))
}
