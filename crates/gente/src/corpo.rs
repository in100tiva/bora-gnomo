//! Tronco, mangas, calça, botas e mãos. Cada volume é um caroço de massa à parte, com bola na junta:
//! quando o osso gira, a peça roda dentro da vizinha e nada estica.
use crate::bancada::*;
use crate::boneco::{Boneco, par};
use crate::traje::Calcado;
use forja::esqueleto::{Osso, PAI, Repouso};
use forja::prelude::*;

/// Tronco em forma de pera (ou de caixa, no teimoso), da barra da roupa ao pescoço.
pub fn tronco(b: &Boneco) -> Malha {
    let (f, k) = (&b.f, b.k);
    let mut c = Barro::novo();
    c.articular(&PAI).amassar(0.0055 * k, 6.0 / k, b.grao(10, 1.0));
    let mut volume = |y: f32, z: f32, r: Vec3, funde: f32, o: Osso| {
        let p = vec3(0.0, y, z * k);
        let q = if f.quadrado { c.caixa(p, r * k, r.min_element() * k * 0.72) } else { c.elipsoide(p, r * k) };
        q.fundir(funde * k).osso(o as u8);
    };
    volume(b.tronco_y(f.barriga_em), f.barriga.z * 0.10, f.barriga, 0.0, Osso::Barriga);
    volume(b.m.perna + (0.040 - f.saia) * k, 0.0, vec3(f.barriga.x * 0.90, 0.115, f.barriga.z * 0.90), 0.07, Osso::Quadril);
    volume(b.tronco_y(0.68), -0.006, f.peito, 0.09, Osso::Peito);
    let ombro = vec3(b.m.ombro * 0.74, b.em(Osso::BracoE).y, 0.0);
    c.toco(ombro * vec3(-1.0, 1.0, 1.0), ombro, 0.064 * k, 0.064 * k).fundir(0.06 * k).osso(Osso::Peito as u8);
    c.toco(vec3(0.0, b.tronco_y(0.80), 0.0), vec3(0.0, b.tronco_y(1.0), 0.004), 0.090 * k, 0.078 * k).fundir(0.05 * k);
    let chao = b.m.perna - f.saia * k;
    c.caixa(vec3(0.0, chao - 0.2, 0.0), vec3(0.5, 0.2, 0.5), 0.01).fundir(0.012).cavar();
    lapidar(&c, 0.016 * k, 950)
}

/// Manga de um lado, do ombro ao punho.
pub fn manga(b: &Boneco, lado: f32) -> Malha {
    let (ombro, cotovelo, punho) = (b.em(par(lado, Osso::BracoE, Osso::BracoD)), b.em(par(lado, Osso::AntebracoE, Osso::AntebracoD)), b.em(par(lado, Osso::MaoE, Osso::MaoD)));
    let g = b.k * b.f.membro;
    let mut c = Barro::novo();
    c.articular(&PAI).amassar(0.0065 * b.k, 10.0 / b.k, b.grao(11, lado));
    c.toco(ombro, cotovelo, 0.066 * g, 0.056 * g).osso(par(lado, Osso::BracoE, Osso::BracoD) as u8);
    c.toco(cotovelo, punho.lerp(cotovelo, 0.08), 0.057 * g, 0.050 * g).fundir(0.02).osso(par(lado, Osso::AntebracoE, Osso::AntebracoD) as u8);
    // Pano sobrando acima do punho.
    c.elipsoide(punho.lerp(cotovelo, 0.30), Vec3::splat(0.061 * g)).fundir(0.02);
    lapidar(&c, 0.013 * b.k, 280)
}

/// Fundilho e as duas pernas da calça.
pub fn calca(b: &Boneco) -> Malha {
    let (k, g) = (b.k, b.k * b.f.membro);
    let mut c = Barro::novo();
    c.elipsoide(vec3(0.0, b.m.perna + 0.010 * k, 0.0), vec3(b.f.barriga.x * 0.80, 0.085, b.f.barriga.z * 0.80) * k).osso(Osso::Quadril as u8);
    let mut m = lapidar(&c, 0.020 * k, 140);
    for l in [1.0, -1.0] {
        let (coxa, canela, pe) = (b.em(par(l, Osso::CoxaE, Osso::CoxaD)), b.em(par(l, Osso::CanelaE, Osso::CanelaD)), b.em(par(l, Osso::PeE, Osso::PeD)));
        let mut c = Barro::novo();
        c.articular(&PAI).amassar(0.007 * k, 11.0 / k, b.grao(12, l));
        c.toco(coxa, canela, 0.080 * g, 0.072 * g).osso(par(l, Osso::CoxaE, Osso::CoxaD) as u8);
        c.toco(canela, pe.lerp(canela, 0.35), 0.071 * g, 0.058 * g).fundir(0.02).osso(par(l, Osso::CanelaE, Osso::CanelaD) as u8);
        m.somar(lapidar(&c, 0.014 * k, 220));
    }
    m.pintar(Mat::Jeans, b.a.calca_cor)
}

/// Bota de bico redondo e empinado, com sola de borda aparente e cadarço (ou pompom, na pantufa).
pub fn bota(b: &Boneco, lado: f32, pe: &Calcado) -> Malha {
    let k = b.k * b.f.bota;
    let (osso, canela) = (par(lado, Osso::PeE, Osso::PeD), par(lado, Osso::CanelaE, Osso::CanelaD));
    let (mat, cor) = pe.pano;
    let v = |x: f32, y: f32, z: f32| vec3(x, y, z) * k;
    let mut c = Barro::novo();
    c.articular(&PAI).amassar(0.005 * k, 9.0 / k, b.grao(13, lado));
    c.toco(v(0.0, 0.062, -0.030), v(0.0, 0.060, 0.060), 0.053 * k, 0.050 * k).cor(cor).osso(osso as u8);
    c.elipsoide(v(0.0, 0.058, 0.108), v(0.067, 0.052, 0.064)).fundir(0.04 * k);
    c.toco(v(0.0, 0.065, -0.026), v(0.0, pe.cano - 0.022, -0.018), 0.054 * k, 0.058 * k).fundir(0.03 * k).osso(canela as u8);
    let sola = move |p: Vec3| {
        let t = ((p.z / k + 0.045) / 0.15).clamp(0.0, 1.0);
        let d = vec2(p.x / k, p.z / k + 0.045 - 0.15 * t).length() - mistura(0.058, 0.071, t);
        let q = vec2(d, (p.y / k - 0.014).abs() - 0.014) + 0.006;
        (q.max(Vec2::ZERO).length() + q.max_element().min(0.0) - 0.006) * k
    };
    c.livre(Vec3::ZERO, 0.21 * k, sola).cor(cor * 0.45).osso(osso as u8);
    let mut m = lapidar(&c, 0.012 * k, 460).mat(mat);
    let couro = Pano::novo(&m);
    let de_cima = |x: f32, z: f32| couro.tocar(v(x, 0.4, z), Vec3::NEG_Y).unwrap_or((v(x, 0.1, z), Vec3::Y));
    if pe.pantufa {
        let (p, n) = de_cima(0.0, 0.110);
        m.somar(esfera(0.030 * k, 3).tremer(0.006 * k, 60.0 / k, 3).mover_v(p + n * 0.016 * k).pintar(Mat::Trico, cor::hex(0xE9DFC8)).osso(osso as u8));
    } else {
        for (z, torto) in [(0.026, 0.006), (0.052, -0.005), (0.078, 0.004)] {
            let ((a, _), (c, _)) = (de_cima(-0.026, z - torto), de_cima(0.026, z + torto));
            m.somar(pontinho(a, c, Vec3::Y, 0.0078 * k).cor(cor::LINHA).osso(osso as u8));
        }
    }
    let x = b.em(osso).x;
    m.deformar(|p| p + Vec3::Y * ((p.z / k - 0.045).max(0.0).powi(2) * 1.7 * k)).girar_y(lado * 11.0).mover(x, 0.0, 0.0)
}

/// Mão de três dedos e polegar, meio fechada em volta de um cabo em pé no osso `Item`. `k` é o tamanho e
/// `g` a gordura: 1 = mão de gnomo.
pub fn mao(r: &Repouso, k: f32, g: f32, lado: f32) -> Malha {
    let osso = par(lado, Osso::MaoE, Osso::MaoD);
    let cabo = r[Osso::Item as usize] * vec3(-lado, 1.0, 1.0);
    // Medidas a partir do cabo: x para fora do corpo, y para cima, z para a frente.
    let v = |x: f32, y: f32, z: f32| cabo + vec3(x * lado, y, z) * k;
    let g = g * k;
    let mut c = Barro::novo();
    c.toco(r[osso as usize], v(0.012, 0.006, -0.022), 0.040 * g, 0.046 * g).osso(osso as u8);
    c.elipsoide(v(0.034, -0.004, -0.006), vec3(0.034 * g, 0.054 * k, 0.040 * g)).fundir(0.02 * k);
    for (y, r, solta) in [(0.030, 0.0200, 0.0), (-0.006, 0.0215, 0.004), (-0.041, 0.0190, 0.010)] {
        let dedo = [
            (v(0.040, y, 0.018), r * 1.05 * g),
            (v(0.026, y - 0.004, 0.050 + solta), r * 1.06 * g),
            (v(-0.012, y - 0.006, 0.058 + solta), r * g),
            (v(-0.040, y - 0.004, 0.036 + solta), r * 0.92 * g),
        ];
        rolico(&mut c, &dedo, 0.006 * k);
    }
    let polegar = [(v(-0.022, 0.030, -0.006), 0.024 * g), (v(-0.040, 0.034, 0.030), 0.0215 * g), (v(-0.022, 0.044, 0.062), 0.020 * g), (v(-0.004, 0.044, 0.070), 0.0185 * g)];
    rolico(&mut c, &polegar, 0.012 * k);
    lapidar(&c, 0.0085 * k, 440)
}
