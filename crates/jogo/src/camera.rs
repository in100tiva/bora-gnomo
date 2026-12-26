//! Câmera de miniatura: gira em volta de um ponto do chão, e todo movimento chega macio.
use glam::{Vec2, vec2, vec3};
use motor::Camera;
use simula::{Mapa, rumo};

pub const PERTO: f32 = 8.0;
pub const LONGE: f32 = 46.0;
/// Até onde o meio da tela pode ir.
const BORDA: f32 = 19.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Olhar {
    pub alvo: Vec2,
    pub dist: f32,
    pub giro: f32,
    /// Graus somados à inclinação que a distância pede.
    pub tomba: f32,
}
impl Olhar {
    pub const fn novo(x: f32, z: f32, dist: f32, giro: f32, tomba: f32) -> Olhar {
        Olhar { alvo: vec2(x, z), dist, giro, tomba }
    }
    /// Meio do caminho entre dois olhares.
    pub fn ate(&self, o: &Olhar, f: f32) -> Olhar {
        let l = |a: f32, b: f32| a + (b - a) * f;
        Olhar { alvo: self.alvo.lerp(o.alvo, f), dist: l(self.dist, o.dist), giro: l(self.giro, o.giro), tomba: l(self.tomba, o.tomba) }
    }
}
/// A vila inteira, do lado de onde a luz da manhã é mais bonita.
pub const INICIO: Olhar = Olhar::novo(0.0, -0.8, 37.0, 14.0, -6.0);

/// Lado de onde se vê `p` sem nada na frente, o mais perto possível de `giro`. A câmera ainda vai rodar `arco`
/// graus dali em diante. `cheios` = centro e raio do que tapa a vista.
pub fn lado_livre(p: Vec2, dist: f32, giro: f32, arco: f32, cheios: &[(Vec2, f32)]) -> f32 {
    let tapado = |g: f32| -> f32 {
        let olho = rumo(g) * dist;
        let perto = |c: Vec2| c.distance(olho * (c.dot(olho) / olho.length_squared()).clamp(0.0, 1.0));
        cheios.iter().map(|&(c, r)| (r + 0.7 - perto(c - p)).max(0.0)).sum()
    };
    let custo = |g: f32| (0..4).map(|k| tapado(g + arco * k as f32 / 3.0)).sum::<f32>() + (g - giro).abs() * 0.002;
    (-12..12).map(|k| giro + k as f32 * 15.0).min_by(|a, b| custo(*a).total_cmp(&custo(*b))).unwrap_or(giro)
}

pub struct Orbita {
    pub agora: Olhar,
    pub quer: Olhar,
    alto: f32,
    /// Quanto acima do chão está quem a câmera segue.
    pub degrau: f32,
    tremor: f32,
    /// Distância em foco, em partes da distância da câmera: vai para onde está a mão.
    foco: f32,
    /// Pressa com que a câmera chega. Cena de teatro anda devagar.
    pub pressa: f32,
}

impl Orbita {
    pub fn nova(o: Olhar) -> Orbita {
        Orbita { agora: o, quer: o, alto: 0.0, degrau: 0.0, tremor: 0.0, foco: 1.0, pressa: 9.0 }
    }
    pub fn pular(&mut self, o: Olhar) {
        (self.agora, self.quer) = (o, o);
    }

    pub fn zoom(&mut self, roda: f32, ponto: Vec2) {
        let antes = self.quer.dist;
        self.quer.dist = (antes * 0.87f32.powf(roda)).clamp(PERTO, LONGE);
        // O que está debaixo da mão continua debaixo da mão.
        let k = 1.0 - self.quer.dist / antes;
        self.mirar(self.quer.alvo + (ponto - self.quer.alvo) * k);
    }
    pub fn mirar(&mut self, p: Vec2) {
        self.quer.alvo = p.clamp_length_max(BORDA);
    }
    /// `d.x` para a direita e `d.y` para o fundo da tela, em u.
    pub fn andar(&mut self, d: Vec2) {
        let f = -rumo(self.agora.giro);
        self.mirar(self.quer.alvo + f * d.y + vec2(-f.y, f.x) * d.x);
    }
    pub fn girar(&mut self, graus: f32, tomba: f32) {
        self.quer.giro += graus;
        self.quer.tomba = (self.quer.tomba + tomba).clamp(-16.0, 16.0);
    }
    /// Pancada: a tela treme e para.
    pub fn bater(&mut self, forca: f32) {
        self.tremor = self.tremor.max(forca);
    }

    /// `longe` = distância até o que o jogador segura ou aponta, e quanto do caminho até lá o foco anda.
    pub fn passar(&mut self, dt: f32, mapa: &Mapa, longe: Option<(f32, f32)>) {
        let k = 1.0 - (-dt * self.pressa).exp();
        let foco = longe.map_or(1.0, |(d, quanto)| 1.0 + quanto * ((d / self.agora.dist).clamp(0.4, 1.8) - 1.0));
        self.foco += (foco - self.foco) * (1.0 - (-dt * 5.0).exp());
        let (a, q) = (&mut self.agora, &self.quer);
        a.alvo += (q.alvo - a.alvo) * k;
        a.dist *= (q.dist / a.dist).powf(k);
        a.giro += (q.giro - a.giro) * k;
        a.tomba += (q.tomba - a.tomba) * k;
        self.alto += (mapa.altura(a.alvo) + self.degrau - self.alto) * k;
        self.tremor *= (-dt * 7.0).exp();
    }

    /// Já chegou aonde ia e parou de girar?
    pub fn parada(&self) -> bool {
        self.agora.alvo.distance(self.quer.alvo) < 0.02 && (self.agora.giro - self.quer.giro).abs() < 0.05
    }
    /// A câmera no fim do movimento de agora.
    pub fn destino(&self) -> Camera {
        Orbita { agora: self.quer, ..*self }.camera(0.0, 0.0)
    }
    pub fn camera(&self, desfoque: f32, t: f32) -> Camera {
        let a = &self.agora;
        // De perto a câmera desce até quase a altura deles; de longe vira maquete vista de cima.
        let perto = 1.0 - ((a.dist - PERTO) / (LONGE - PERTO)).clamp(0.0, 1.0);
        let inclina = (43.0 - 20.0 * perto.powf(1.3) + a.tomba).clamp(8.0, 70.0);
        let treme = vec3((t * 71.0).sin(), (t * 53.0).cos(), (t * 61.0).sin()) * self.tremor * 0.12;
        let mut c = Camera::em_volta(vec3(a.alvo.x, self.alto + 0.45 + 0.4 * perto, a.alvo.y) + treme, a.dist, a.giro, inclina, 29.0);
        // De longe a vila é tabuleiro: precisa dar para ler de ponta a ponta.
        c.foco = Some(a.dist * self.foco);
        c.desfoque = desfoque * 0.85 * perto.powi(3);
        c
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn despedida_foge_do_que_tapa_a_vista() {
        let casa = [(vec2(0.0, 5.0), 2.0)];
        // De frente a casa tapa; o lado escolhido, e todo o arco que a câmera ainda roda, não encosta nela.
        let g = lado_livre(Vec2::ZERO, 11.0, 0.0, 40.0, &casa);
        for k in 0..=40 {
            let olho = rumo(g + k as f32) * 11.0;
            let perto = (0..=100).map(|i| (olho * i as f32 / 100.0).distance(casa[0].0)).fold(f32::MAX, f32::min);
            assert!(perto > casa[0].1, "giro {g} + {k} passa a {perto:.2} da casa");
        }
        // Sem nada na frente, a câmera nem se mexe.
        assert_eq!(lado_livre(Vec2::ZERO, 11.0, 33.0, 40.0, &[]), 33.0);
    }
}