//! O que o jogo entrega ao motor a cada quadro.
use crate::clima::Clima;
use crate::malhas::Id;
use glam::camera::rh::{proj::directx, view};
use glam::{Affine3A, Mat4, Vec2, Vec3, Vec4};

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub olho: Vec3,
    pub alvo: Vec3,
    /// Abertura vertical em graus. Entre 24 e 34 parece foto de miniatura.
    pub fov: f32,
    /// Distância em foco; `None` = distância até `alvo`.
    pub foco: Option<f32>,
    /// Força do desfoque de miniatura, 0..1.
    pub desfoque: f32,
}

impl Camera {
    /// Câmera que gira em volta de um ponto do chão.
    pub fn em_volta(alvo: Vec3, dist: f32, giro: f32, inclina: f32, fov: f32) -> Camera {
        let (g, i) = (giro.to_radians(), inclina.to_radians());
        Camera { olho: alvo + Vec3::new(g.sin() * i.cos(), i.sin(), g.cos() * i.cos()) * dist, alvo, fov, foco: None, desfoque: 1.0 }
    }
    pub const PERTO: f32 = 1.0;
    pub const LONGE: f32 = 220.0;
    pub fn vista(&self) -> Mat4 {
        view::look_at_mat4(self.olho, self.alvo, Vec3::Y)
    }
    pub fn projecao(&self, aspecto: f32) -> Mat4 {
        directx::perspective(self.fov.to_radians(), aspecto, Self::PERTO, Self::LONGE)
    }
    /// Raio do mouse: origem e direção, com `uv` de 0 a 1 a partir do canto de cima à esquerda.
    pub fn raio(&self, uv: Vec2, aspecto: f32) -> (Vec3, Vec3) {
        let inv = (self.projecao(aspecto) * self.vista()).inverse();
        let p = inv.project_point3(Vec3::new(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.5));
        (self.olho, (p - self.olho).normalize())
    }
    /// Onde um ponto do mundo cai na tela (0..1) e a que distância; `None` se estiver atrás.
    pub fn na_tela(&self, p: Vec3, aspecto: f32) -> Option<(Vec2, f32)> {
        let c = self.projecao(aspecto) * self.vista() * p.extend(1.0);
        (c.w > 0.0).then(|| (Vec2::new(c.x / c.w * 0.5 + 0.5, 0.5 - c.y / c.w * 0.5), c.w))
    }
}

/// Uma cópia de um modelo no mundo.
#[derive(Clone, Copy, Debug)]
pub struct Corpo {
    pub malha: Id,
    pub m: Affine3A,
    /// Posição no quadro anterior, para a suavização no tempo. Só quem tem ossos informa; a dos outros o motor lembra.
    pub ant: Affine3A,
    pub tinta: Vec3,
    /// Abaixo de 1 vira pontilhado (prévia de construção). A sombra não acompanha: veja `sombra`.
    pub opacidade: f32,
    /// Quanto as partes com luz própria brilham.
    pub aceso: f32,
    /// Altura já erguida, em u; `f32::MAX` = pronto.
    pub erguido: f32,
    pub realce: f32,
    /// Começo e quantidade em `Cena::ossos`. Os do quadro anterior vêm logo depois dos atuais.
    pub ossos: Option<(u32, u32)>,
    pub sombra: bool,
    /// Troca de forma inteira, como a chama: a imagem do quadro anterior não serve de base para esta.
    pub muda: bool,
    /// Debaixo de um teto: nem chuva nem neve pegam nele.
    pub seco: bool,
}

impl Corpo {
    pub fn novo(malha: Id, m: Affine3A) -> Self {
        Corpo { malha, m, ant: m, tinta: Vec3::ONE, opacidade: 1.0, aceso: 0.0, erguido: f32::MAX, realce: 0.0, ossos: None, sombra: true, muda: false, seco: false }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Lampada {
    pub p: Vec3,
    pub cor: Vec3,
    pub raio: f32,
}

/// Desenho rente ao chão.
#[derive(Clone, Copy, Debug)]
pub enum Marca {
    /// Anel tracejado em volta de quem está escolhido.
    Anel { p: Vec2, raio: f32, tracos: f32, cor: Vec4 },
    Alcance { p: Vec2, raio: f32, cor: Vec4 },
    Sombra { p: Vec2, raio: f32, cor: Vec4 },
    /// `f` vai de 0 a 1 enquanto a onda abre.
    Onda { p: Vec2, raio: f32, f: f32, cor: Vec4 },
    /// Ponto de costura: uma cruz se é para `mais`, um traço se é para menos. Fica direito para quem olha.
    Ponto { p: Vec2, raio: f32, mais: bool, cor: Vec4 },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tipo {
    Algodao,
    Ponto,
    Cisco,
}

#[derive(Clone, Copy, Debug)]
pub struct Particula {
    pub p: Vec3,
    pub tam: f32,
    pub cor: Vec4,
    pub tipo: Tipo,
    pub semente: f32,
    /// Acima de zero a partícula soma luz.
    pub luz: f32,
    pub giro: f32,
    pub estica: f32,
}

#[derive(Clone, Debug)]
pub struct Cena {
    /// Segundos desde o começo e desde o quadro anterior.
    pub t: f32,
    pub dt: f32,
    pub camera: Camera,
    pub clima: Clima,
    /// Direção no chão e força do vento.
    pub vento: Vec2,
    pub vento_forca: f32,
    pub corpos: Vec<Corpo>,
    pub ossos: Vec<Affine3A>,
    pub lampadas: Vec<Lampada>,
    pub marcas: Vec<Marca>,
    pub particulas: Vec<Particula>,
    /// Quem afasta o mato: x, z, raio, força.
    pub empurra: Vec<Vec4>,
    /// Sem chão, mato nem céu: só os corpos (retrato e ícone).
    pub vazia: bool,
}

impl Cena {
    pub fn nova(camera: Camera, clima: Clima) -> Self {
        Cena {
            t: 0.0,
            dt: 1.0 / 60.0,
            camera,
            clima,
            vento: Vec2::new(0.8, 0.6),
            vento_forca: 1.0,
            corpos: vec![],
            ossos: vec![],
            lampadas: vec![],
            marcas: vec![],
            particulas: vec![],
            empurra: vec![],
            vazia: false,
        }
    }
}

/// O chão do mundo. Uma vez por partida; a máscara muda quando algo é construído.
#[derive(Clone, Debug, Default)]
pub struct Terreno {
    pub lado: f32,
    /// Pontos por lado da grade de alturas (linha = z).
    pub n: u32,
    pub altura: Vec<f32>,
    /// Pontos por lado da máscara: R trilha, G relva, B folhiço, A contato (255 = aberto).
    pub m: u32,
    pub mascara: Vec<[u8; 4]>,
    /// Vértices da água: posição, direção da correnteza, u já andados e u de lado a partir do eixo.
    pub agua: Vec<[f32; 7]>,
    pub agua_i: Vec<u32>,
}

/// Uma planta no chão. Balança e abre caminho sozinha.
#[derive(Clone, Copy, Debug)]
pub struct Planta {
    pub tipo: u16,
    pub p: Vec3,
    pub escala: f32,
    pub cor: Vec3,
    pub giro: f32,
}

/// Seis planos do campo de visão, para descartar o que não aparece.
pub struct Campo([Vec4; 6]);
impl Campo {
    pub fn novo(vp: Mat4) -> Self {
        let r = [vp.row(0), vp.row(1), vp.row(2), vp.row(3)];
        Campo([r[3] + r[0], r[3] - r[0], r[3] + r[1], r[3] - r[1], r[2], r[3] - r[2]].map(|p| p / p.truncate().length()))
    }
    pub fn ve(&self, c: Vec3, raio: f32) -> bool {
        self.0.iter().all(|p| p.truncate().dot(c) + p.w > -raio)
    }
    /// O mesmo para a caixa de um corpo: tronco alto ao lado da câmera cabe numa esfera que a tela toca,
    /// mas a caixa dele não.
    pub fn ve_caixa(&self, m: &Affine3A, centro: Vec3, meia: Vec3) -> bool {
        let (c, e) = (m.transform_point3(centro), m.matrix3);
        self.0.iter().all(|p| {
            let n = p.truncate();
            let raio = [e.x_axis, e.y_axis, e.z_axis].iter().zip(meia.to_array()).map(|(e, h)| (n.dot(Vec3::from(*e)) * h).abs()).sum::<f32>();
            n.dot(c) + p.w > -raio
        })
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn mouse_e_tela_sao_inversos() {
        let c = Camera::em_volta(Vec3::new(2.0, 0.5, -3.0), 28.0, 35.0, 42.0, 30.0);
        for uv in [Vec2::new(0.5, 0.5), Vec2::new(0.1, 0.8), Vec2::new(0.95, 0.2)] {
            let (o, d) = c.raio(uv, 16.0 / 9.0);
            let (volta, _) = c.na_tela(o + d * 20.0, 16.0 / 9.0).unwrap();
            assert!(volta.distance(uv) < 1e-3, "{uv} virou {volta}");
        }
        assert!(c.na_tela(c.olho + (c.olho - c.alvo), 1.0).is_none());
        let f = Campo::novo(c.projecao(1.7) * c.vista());
        assert!(f.ve(c.alvo, 0.1) && !f.ve(c.olho * 3.0, 1.0));
        // Poste fino e alto ao lado da câmera: a esfera passa, a caixa não.
        let lado = c.olho + (c.olho - c.alvo).cross(Vec3::Y).normalize() * 6.0;
        let m = Affine3A::from_translation(lado);
        assert!(f.ve(lado, 12.0) && !f.ve_caixa(&m, Vec3::ZERO, Vec3::new(0.5, 12.0, 0.5)));
        assert!(f.ve_caixa(&Affine3A::from_translation(c.alvo), Vec3::ZERO, Vec3::ONE));
    }
}
