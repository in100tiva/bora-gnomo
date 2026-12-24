//! A lata de sardinha: parede com friso, faixa pintada, peixe em relevo, tampa enrolada e a chave nela.
use crate::oficina::*;
use forja::prelude::*;

/// Meias medidas da parede e raio dos cantos.
const MEIA: Vec2 = vec2(1.85, 1.20);
const CANTO: f32 = 0.56;
/// Meio do caracol da tampa, em (x, y).
const CARACOL: Vec2 = vec2(1.38, 1.03);
const FOLHA_DE_FLANDRES: Vec3 = vec3(0.97, 0.95, 0.89);

/// Contorno da lata visto de cima: ponto e normal na fração `u` da volta. Anda no sentido de -ângulo,
/// como as superfícies em volta de Y.
pub struct Volta(Vec<(Vec2, Vec2)>);

impl Volta {
    pub fn nova() -> Self {
        let mut l: Vec<(Vec2, Vec2)> = vec![];
        for k in 0..4 {
            let ini = -(k as f32) * PI * 0.5;
            let o = (MEIA - CANTO) * Vec2::from_angle(ini - PI * 0.25).signum();
            l.extend((0..=7).map(|i| Vec2::from_angle(ini - PI * 0.5 * i as f32 / 7.0)).map(|n| (o + n * CANTO, n)));
        }
        l.push(l[0]);
        // Os lados retos ganham pontos no meio, para a lata poder amassar.
        let mut v = vec![l[0]];
        for w in l.windows(2) {
            let n = (w[0].0.distance(w[1].0) / 0.27).ceil() as usize;
            v.extend((1..=n).map(|k| k as f32 / n as f32).map(|t| (w[0].0.lerp(w[1].0, t), w[0].1.lerp(w[1].1, t))));
        }
        Volta(v)
    }
    pub fn passos(&self) -> usize {
        self.0.len() - 1
    }
    pub fn em(&self, u: f32) -> (Vec2, Vec2) {
        let k = (u * self.passos() as f32).clamp(0.0, self.passos() as f32 - 0.001);
        let ((p, n), (q, m)) = (self.0[k as usize], self.0[k as usize + 1]);
        (p.lerp(q, k.fract()), n.lerp(m, k.fract()))
    }
}

/// `tinta` pinta a faixa da parede e o avesso da tampa.
pub fn lata(volta: &Volta, tinta: Vec3) -> Malha {
    let frente = sardinha().mover(0.20, 0.36, MEIA.y);
    let fundo = sardinha().mover(0.24, 0.36, MEIA.y).girar_y(180.0);
    juntar([parede(volta, tinta), frente, fundo]).deformar(amassar).com(tampa(tinta)).com(chave())
}

/// Tombos que a lata já levou: cada um empurra a parede, e a terra atrás dela, em volta de um ponto.
pub fn amassar(p: Vec3) -> Vec3 {
    const TOMBOS: [(Vec3, Vec3, f32); 5] = [
        (vec3(-1.66, 0.44, 1.02), vec3(0.09, 0.0, -0.09), 0.30),
        (vec3(1.02, 0.30, -1.20), vec3(0.0, 0.0, 0.09), 0.34),
        (vec3(-1.86, 0.74, -0.30), vec3(0.08, -0.05, 0.0), 0.34),
        (vec3(0.95, 0.76, 1.22), vec3(0.0, -0.04, -0.06), 0.30),
        (vec3(-0.75, 0.76, -1.22), vec3(0.0, -0.035, 0.05), 0.34),
    ];
    TOMBOS.iter().fold(p, |q, (c, d, r)| q + *d * (-p.distance_squared(*c) / (r * r)).exp())
}

/// Parede inteira num traço só: friso do fundo, faixa pintada, recravação dupla e o lado de dentro.
fn parede(volta: &Volta, tinta: Vec3) -> Malha {
    #[derive(Clone, Copy, PartialEq)]
    enum Tom {
        Lata,
        Creme,
        Tinta,
    }
    use Tom::*;
    /// Quanto sai da parede, altura e tom da faixa que começa ali.
    const PERFIL: [(f32, f32, Tom); 23] = [
        (-0.06, 0.0, Lata),
        (-0.015, 0.002, Lata),
        (0.0, 0.03, Lata),
        (0.0, 0.075, Lata),
        (0.024, 0.098, Lata),
        (0.0, 0.121, Lata),
        (0.002, 0.160, Creme),
        (0.002, 0.198, Creme),
        (0.002, 0.200, Tinta),
        (0.002, 0.360, Tinta),
        (0.002, 0.520, Tinta),
        (0.002, 0.522, Creme),
        (0.002, 0.556, Creme),
        (0.0, 0.558, Lata),
        (-0.016, 0.610, Lata),
        (0.032, 0.642, Lata),
        (0.046, 0.690, Lata),
        (0.032, 0.738, Lata),
        (-0.004, 0.752, Lata),
        (-0.036, 0.738, Lata),
        (-0.042, 0.690, Lata),
        (-0.040, 0.58, Lata),
        (-0.040, 0.44, Lata),
    ];
    let p = PERFIL.map(|(fora, y, _)| vec3(fora, y, 0.0));
    let linha = volta.passos() + 1;
    let mut k = 0;
    superficie(volta.passos(), p.len() - 1, |u, v| {
        let ((c, n), q) = (volta.em(u), no_perfil(&p, v));
        let r = c + n * q.x;
        vec3(r.x, q.y, r.y)
    })
    .cada(|v| {
        let tom = PERFIL[k / linha].2;
        let dentro = k / linha > 19;
        k += 1;
        let velho = ruido3(vec3(v.p.x * 1.5, v.p.y * 2.0, v.p.z * 1.5), 8);
        // A água escorre da borda e mancha a tinta.
        let escorrido = degrau(0.10, 0.45, ruido3(vec3(v.p.x * 2.6, 0.0, v.p.z * 2.6), 4)) * degrau(0.15, 0.62, v.p.y);
        let marrom = cor::hex(0x8A5A3C);
        let gasta = |c: Vec3| (c * (1.0 + 0.16 * velho)).lerp(marrom, 0.45 * escorrido);
        // O material é chapado por triângulo e viraria bloco no meio da parede: a ferrugem toma o pé da lata
        // inteiro, até o filete creme, e dali para cima é só cor.
        (v.mat, v.cor) = match tom {
            Tinta => (Mat::Louca, gasta(tinta)),
            Creme => (Mat::Louca, gasta(cor::hex(0xE3D5B0))),
            Lata if v.p.y < 0.13 => (Mat::Ferrugem, cor::hex(0x9A8B7C).lerp(marrom, degrau(-0.35, 0.25, velho))),
            Lata => (Mat::Metal, FOLHA_DE_FLANDRES.lerp(marrom, if dentro { 0.0 } else { 0.75 * degrau(0.02, 0.40, velho) })),
        };
    })
}

/// Sardinha em relevo no plano XY, olhando para +Z, cabeça para -X.
fn sardinha() -> Malha {
    let (l, lata) = (1.56, cor::hex(0xFFF1C6));
    let meia = |t: f32| no_perfil(&[0.02, 0.095, 0.132, 0.148, 0.148, 0.134, 0.110, 0.080, 0.050, 0.034].map(|y| vec3(0.0, y, 0.0)), t).y;
    let corpo = superficie(18, 6, |u, v| {
        let w = v * 2.0 - 1.0;
        vec3((u - 0.5) * l, meia(u) * w, 0.050 * (1.0 - w * w).max(0.0).sqrt() * degrau(-0.05, 0.12, u) - 0.004)
    });
    let nadadeira = |p: &[(f32, f32)]| chapa(&p.iter().map(|&(x, y)| vec2(x, y)).collect::<Vec<_>>(), &[], 0.036, 0.009);
    let rabo = nadadeira(&[(0.70, -0.03), (0.84, -0.07), (1.00, -0.18), (0.93, 0.0), (1.00, 0.18), (0.84, 0.07), (0.70, 0.03)]);
    let dorso = nadadeira(&[(-0.10, 0.12), (0.22, 0.11), (0.16, 0.17), (-0.01, 0.205)]);
    let ventre = nadadeira(&[(0.14, -0.10), (0.02, -0.12), (0.08, -0.18), (0.20, -0.165)]);
    let arco = |x: f32, y: f32, r: f32| {
        let p: Vec<Vec3> = (0..=4).map(|k| -0.9 + 0.45 * k as f32).map(|a| vec3(x - r + r * a.cos(), y + r * a.sin(), 0.040)).collect();
        tubo(&p, |_| 0.011, 4, Ponta::Aberta)
    };
    let riscos = juntar([(-0.44, 0.0, 0.115), (-0.20, 0.045, 0.05), (-0.20, -0.045, 0.05), (-0.03, 0.055, 0.05), (-0.03, -0.045, 0.05), (0.14, 0.045, 0.045), (0.14, -0.04, 0.045), (0.30, 0.0, 0.05)].map(|(x, y, r)| arco(x, y, r)));
    let olho = elipsoide(0.040, 0.040, 0.018, 2).mover(-0.60, 0.035, 0.034).pintar(Mat::Louca, cor::hex(0xE3D5B0)).com(elipsoide(0.020, 0.020, 0.014, 2).mover(-0.60, 0.035, 0.050).pintar(Mat::Louca, cor::hex(0x24282A)));
    juntar([corpo, rabo, dorso, ventre]).pintar(Mat::Metal, lata).com(riscos.pintar(Mat::Metal, lata * 0.42)).com(olho)
}

/// Tampa aberta a chave: um resto chato preso na borda e o resto enrolado em caracol.
fn tampa(tinta: Vec3) -> Malha {
    const CHATO: f32 = 0.06;
    let (r0, r1, giros, plano) = (0.29, 0.10, 2.6 * TAU, CARACOL.y - 0.29);
    let raio = |a: f32| mistura(r0, r1, a / giros);
    // `w` atravessa a tampa, `t` anda da borda presa até o miolo do caracol.
    let folha = |w: f32, t: f32, fora: f32| {
        let canto = |falta: f32| MEIA.y - CANTO + (0.5f32.powi(2) - falta.clamp(0.0, 0.5).powi(2)).sqrt();
        let e = fora * (1.0 - w.powi(8));
        let (p, meia) = if t < CHATO {
            let x = mistura(MEIA.x - 0.05, CARACOL.x, t / CHATO);
            (vec2(x, plano - e), canto(x - (MEIA.x - 0.55)))
        } else {
            let a = (t - CHATO) / (1.0 - CHATO) * giros;
            // Quanto de folha falta até a ponta, que era o outro lado arredondado da tampa.
            let falta = (giros - a) * (raio(a) + r1) * 0.5;
            // No fim a folha mergulha até a haste: é a chave que a segura.
            let r = (raio(a) - 0.055 * degrau(0.90, 1.0, a / giros) + e) * (1.0 + 0.10 * w * degrau(0.0, 1.5, a)) * (1.0 + 0.035 * ruido3(vec3(a * 0.9, w * 1.4, 0.0), 6) * degrau(0.0, 1.5, a));
            (CARACOL + vec2(-a.sin(), -a.cos()) * r, canto(0.5 - falta))
        };
        vec3(p.x, p.y, w * meia)
    };
    let de_fora = superficie(7, 50, |u, v| folha(u * 2.0 - 1.0, v, 0.008)).pintar(Mat::Metal, cor::hex(0xFFF3CE));
    let pintado = superficie(7, 50, |u, v| folha(1.0 - u * 2.0, v, -0.008)).pintar(Mat::Louca, tinta);
    de_fora.com(pintado)
}

/// Chave de arame atravessada no miolo do caracol, com a argola para fora do lado da frente.
fn chave() -> Malha {
    let eixo = CARACOL.extend(0.0);
    let haste = capsula(vec3(0.0, 0.0, -1.30), vec3(0.0, 0.0, 1.34), 0.042, 7);
    let argola = rosca(0.17, 0.040, 18, 6).escalar(1.25, 1.0, 1.0).mover(0.0, 0.0, 1.50).girar_z(24.0);
    haste.com(argola).pintar(Mat::Metal, cor::hex(0xC4C6C4)).mover_v(eixo)
}
