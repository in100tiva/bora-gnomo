//! Um modelo pronto para o jogo: malha, partes que se mexem, luzes e pontos de uso.
use crate::malha::Malha;
use glam::{Quat, Vec3};

/// Luz presa ao modelo (lampião, janela, brasa). Só acende quando o jogo manda.
#[derive(Clone, Copy, Debug)]
pub struct Luz {
    pub p: Vec3,
    /// Cor linear; o brilho vem em `forca`.
    pub cor: Vec3,
    /// Até onde ilumina, em u.
    pub raio: f32,
    pub forca: f32,
    /// 0 = firme, 1 = tremula como fogo.
    pub tremula: f32,
}

/// Peça que se mexe sozinha (pá de moinho, bandeira, tampa). Gira em volta de `pivo`.
#[derive(Clone, Debug)]
pub struct Parte {
    pub nome: &'static str,
    pub malha: Malha,
    pub pivo: Vec3,
    pub eixo: Vec3,
}

/// Lugar com significado: onde o gnomo para, olha, dorme, onde sai fumaça.
#[derive(Clone, Copy, Debug)]
pub struct Ponto {
    pub nome: &'static str,
    pub p: Vec3,
    /// Direção para onde o gnomo olha, em graus em volta de Y (0 = +Z, 90 = +X).
    pub giro: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Modelo {
    pub nome: &'static str,
    pub malha: Malha,
    pub partes: Vec<Parte>,
    pub luzes: Vec<Luz>,
    pub pontos: Vec<Ponto>,
    /// Círculos (x, z, raio) que ocupam o chão: não nasce planta dentro e ninguém atravessa.
    pub pegada: Vec<Vec3>,
}

/// Uma linha dos catálogos: o nome do modelo e a função que o esculpe.
pub type Verbete = (&'static str, fn() -> Modelo);

impl Modelo {
    pub fn novo(nome: &'static str, malha: Malha) -> Self {
        Modelo { nome, malha, ..Default::default() }
    }
    pub fn parte(mut self, nome: &'static str, malha: Malha, pivo: Vec3, eixo: Vec3) -> Self {
        self.partes.push(Parte { nome, malha, pivo, eixo });
        self
    }
    pub fn luz(mut self, p: Vec3, cor: Vec3, raio: f32, forca: f32, tremula: f32) -> Self {
        self.luzes.push(Luz { p, cor, raio, forca, tremula });
        self
    }
    pub fn ponto(mut self, nome: &'static str, p: Vec3, giro: f32) -> Self {
        self.pontos.push(Ponto { nome, p, giro });
        self
    }
    pub fn ocupa(mut self, x: f32, z: f32, raio: f32) -> Self {
        self.pegada.push(Vec3::new(x, z, raio));
        self
    }
    /// Passo final de toda peça parada: refina, assa a sombra de contato e devolve pronta.
    /// `aresta` é o maior triângulo aceito em u; `raio` é o alcance da sombra em u.
    pub fn acabar(mut self, aresta: f32, raio: f32) -> Self {
        // As partes móveis entram na conta da sombra da peça e recebem a própria.
        self.malha = self.malha.refinar(aresta).assar_ao(raio, 0.95, true);
        for p in &mut self.partes {
            p.malha = std::mem::take(&mut p.malha).refinar(aresta).assar_ao(raio * 0.6, 0.8, false);
        }
        self
    }
    /// Depois de `acabar`: o que foi marcado com `osso(k + 1)` sai da malha e vira a parte `nomes[k]`, já com a sombra assada no conjunto.
    /// É assim que o jogo pinta o telhado de uma casa sem pintar a parede.
    pub fn repartir(mut self, nomes: &[&'static str]) -> Self {
        let cheia = std::mem::take(&mut self.malha);
        let tira = |o: usize| {
            let i = cheia.i.as_chunks::<3>().0.iter().filter(|t| cheia.v[t[0] as usize].ossos[0] as usize == o).flatten().copied().collect();
            Malha { v: cheia.v.clone(), i }.compactar().osso(0)
        };
        self.malha = tira(0);
        for (k, nome) in nomes.iter().enumerate() {
            self.partes.push(Parte { nome, malha: tira(k + 1), pivo: Vec3::ZERO, eixo: Vec3::Y });
        }
        self
    }
    pub fn triangulos(&self) -> usize {
        self.malha.triangulos() + self.partes.iter().map(|p| p.malha.triangulos()).sum::<usize>()
    }
    /// Malha com as partes móveis giradas em `graus`, para foto e conferência.
    pub fn montada(&self, graus: f32) -> Malha {
        let mut m = self.malha.clone();
        for p in &self.partes {
            m.somar(p.malha.clone().girar(Quat::from_axis_angle(p.eixo.normalize_or(Vec3::Y), graus.to_radians())).mover_v(p.pivo));
        }
        m
    }
}
