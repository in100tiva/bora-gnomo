//! Retratos que a interface usa: ícones, obras, moradores, ladrões e a luva do jogador.
//! São os mesmos modelos da vila, fotografados sozinhos.
use crate::acervo::{Acervo, Peca};
use crate::atores::{Atores, ladrao_para_retrato};
use crate::insetos;
use gente::Dedos;
use glam::{Affine3A, Quat, Vec2, Vec3, vec3};
use motor::{Camera, Cena, Clima, Corpo, Motor};
use painel::{Olhar, figura};
use simula::{Adorno, ENFEITES, Gnomo, Meia, Mundo, OBRAS, Praga};
use std::collections::HashMap;
use tela::{CELULA, Tela};

const DE_FRENTE: Olhar = Olhar { giro: 14.0, inclina: 10.0, fov: 16.0 };
const OBRA: Olhar = Olhar { giro: 32.0, inclina: 24.0, fov: 20.0 };
const RETRATO: Olhar = Olhar { giro: 16.0, inclina: 5.0, fov: 18.0 };
const PRAGA: Olhar = Olhar { giro: 38.0, inclina: 26.0, fov: 20.0 };
const ADORNO: Olhar = Olhar { giro: 24.0, inclina: 14.0, fov: 18.0 };

fn corpos(p: &Peca) -> Vec<Corpo> {
    std::iter::once(Corpo::novo(p.id, Affine3A::IDENTITY))
        // As asas do besouro só saem de baixo da casca no voo.
        .chain(p.partes.iter().filter(|x| !x.nome.starts_with("asa_")).map(|x| Corpo::novo(x.id, Affine3A::from_translation(x.pivo))))
        .map(|c| Corpo { aceso: 0.7, ..c })
        .collect()
}

/// Figura que não muda durante a partida.
pub enum Fixa {
    /// Nome dela na interface, modelo e de onde se olha.
    Modelo(String, String, Olhar),
    Ladrao(Meia),
    Luva(Dedos),
}

/// `modelos`: o nome de tudo que há no acervo.
pub fn fixas<'a>(modelos: impl Iterator<Item = &'a str>) -> Vec<Fixa> {
    let icones = modelos.filter(|n| n.starts_with("ico_")).map(|n| Fixa::Modelo(n.into(), n.into(), DE_FRENTE));
    let obras = OBRAS.iter().chain(&ENFEITES).map(|f| Fixa::Modelo(format!("obra_{:?}", f.tipo), f.tipo.modelo().into(), OBRA));
    let pragas = Praga::TODAS.map(|q| Fixa::Modelo(format!("praga_{q:?}"), insetos::modelo(q).into(), PRAGA));
    // Os que mudam de forma com a casa têm ícone próprio e não estão no acervo com este nome.
    let adornos = Adorno::TODOS.map(|q| Fixa::Modelo(q.modelo().into(), q.modelo().into(), ADORNO));
    let luvas = [Dedos::Aponta, Dedos::Cutuca, Dedos::Aberta, Dedos::Pinca, Dedos::Punho].map(Fixa::Luva);
    icones.chain(obras).chain(pragas).chain(adornos).chain(Meia::TODAS.map(Fixa::Ladrao)).chain(luvas).collect()
}

/// Fotografa uma e entrega à interface. Da luva devolve onde ela toca o mundo, de 0 a 1 dentro da figura.
pub fn tirar(mt: &mut Motor, tela: &mut Tela, a: &Acervo, f: Fixa) -> Option<(Dedos, Vec2)> {
    let (nome, px) = match f {
        Fixa::Modelo(nome, modelo, olhar) => {
            let p = a.acha(&modelo)?;
            (nome, figura(mt, &corpos(p), &[], p.limites, olhar))
        }
        Fixa::Ladrao(meia) => {
            let (malha, ossos, lim) = ladrao_para_retrato(a, meia)?;
            let corpo = Corpo { ossos: Some((0, forja::esqueleto::N as u32)), ..Corpo::novo(malha, Affine3A::IDENTITY) };
            (format!("meia_{meia:?}"), figura(mt, &[corpo], &ossos, lim, RETRATO))
        }
        Fixa::Luva(d) => return luva(mt, tela, a, d),
    };
    tela.guardar_figura(&mt.gpu, &nome, CELULA, CELULA, &px);
    None
}

/// Nome da figura de cada gesto da luva.
pub fn nome_da_mao(d: Dedos) -> &'static str {
    match d {
        Dedos::Aponta => "mao_aponta",
        Dedos::Cutuca => "mao_cutuca",
        Dedos::Aberta => "mao_aberta",
        Dedos::Pinca => "mao_pinca",
        Dedos::Punho => "mao_punho",
    }
}

/// A luva desce do céu, do alto à direita. Todos os gestos usam a mesma câmera, para a mão não mudar de
/// tamanho entre um e outro.
fn luva(mt: &mut Motor, tela: &mut Tela, a: &Acervo, d: Dedos) -> Option<(Dedos, Vec2)> {
    const FOTO: usize = 1024;
    const GRANDE: f32 = 3.0;
    let meio = vec3(-0.12, 1.50, 0.0);
    let gira = Quat::from_rotation_x(0.50) * Quat::from_rotation_z(2.55);
    let m = Affine3A::from_scale_rotation_translation(Vec3::splat(GRANDE), gira, Vec3::ZERO) * Affine3A::from_translation(-meio);
    let clima = Clima { sol: vec3(-0.45, 0.72, 0.62).normalize(), sol_cor: vec3(3.3, 2.85, 2.25), ceu: vec3(0.50, 0.53, 0.60), chao: vec3(0.40, 0.31, 0.24), maciez: 2.0, contraste: 1.15, saturacao: 1.18, sombra_forca: 0.0, ..Clima::estudio() };
    let camera = Camera { olho: Vec3::Z * 34.0, alvo: Vec3::ZERO, fov: 17.0, foco: None, desfoque: 0.0 };
    // De perto ela passa de 260 pontos: ocupa 2 x 2 células do mapa de figuras.
    let lado = CELULA as usize * 2;
    let passo = FOTO / lado;
    let p = a.acha(nome_da_mao(d))?;
    let mut cena = Cena::nova(camera, clima);
    cena.corpos.push(Corpo::novo(p.id, m));
    let foto = mt.retrato(&cena, FOTO as u32);
    // Média de blocos: a foto já vem com o fundo zerado, então a cor sai multiplicada pela opacidade.
    let soma = |x: usize, y: usize, c: usize| (0..passo * passo).map(|k| foto[((y * passo + k / passo) * FOTO + x * passo + k % passo) * 4 + c] as usize).sum::<usize>();
    let px: Vec<u8> = (0..lado * lado * 4).map(|k| (soma(k / 4 % lado, k / 4 / lado, k % 4) / (passo * passo)) as u8).collect();
    tela.guardar_figura(&mt.gpu, nome_da_mao(d), lado as u32, lado as u32, &px);
    Some((d, camera.na_tela(m.transform_point3(p.ponto("toque")?), 1.0)?.0))
}

/// Rosto e gorro de um morador, em `CELULA` por `CELULA`. `None` enquanto o corpo dele não fica pronto.
pub fn carinha(mt: &mut Motor, at: &Atores, g: &Gnomo) -> Option<Vec<u8>> {
    let (malha, ossos, meio, raio) = at.para_retrato(g)?;
    let corpo = Corpo { ossos: Some((0, forja::esqueleto::N as u32)), ..Corpo::novo(malha, Affine3A::IDENTITY) };
    Some(figura(mt, &[corpo], &ossos, (meio - raio, meio + raio), RETRATO))
}

/// Carinha de cada morador, refeita quando a idade muda.
#[derive(Default)]
pub struct Carinhas(HashMap<u32, u8>);

impl Carinhas {
    pub fn conferir(&mut self, mt: &mut Motor, tela: &mut Tela, m: &Mundo, at: &Atores) {
        // Uma por quadro: retrato custa uns milissegundos.
        let falta = m.gnomos.iter().find(|g| self.0.get(&g.id) != Some(&(g.fase() as u8)));
        // Com a folha cheia, espera alguém ir embora: a foto tirada agora não teria onde ficar.
        if let Some((g, nome)) = falta.map(|g| (g, format!("gnomo_{}", g.id))).filter(|x| tela.cabe_figura(&x.1))
            && let Some(px) = carinha(mt, at, g)
        {
            tela.guardar_figura(&mt.gpu, &nome, CELULA, CELULA, &px);
            self.0.insert(g.id, g.fase() as u8);
        }
        self.0.retain(|id, _| {
            let fica = m.gnomo(*id).is_some();
            if !fica {
                tela.largar_figura(&format!("gnomo_{id}"));
            }
            fica
        });
    }
    pub fn limpar(&mut self, tela: &mut Tela) {
        self.0.drain().for_each(|(id, _)| tela.largar_figura(&format!("gnomo_{id}")));
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Na 1.2 as obras, os enfeites e os insetos novos encheram a folha, e do sétimo morador em diante só aparecia o botão
    /// que marca o lugar da foto.
    #[test]
    fn a_vila_lotada_cabe_na_folha() {
        let catalogos = [painel::ICONES, quintal::CATALOGO, casas::CATALOGO, postos::CATALOGO, praca::CATALOGO, engenhocas::CATALOGO, mata::CATALOGO, letreiro::CATALOGO, gente::CATALOGO];
        let nomes: Vec<&str> = catalogos.into_iter().flatten().map(|v| v.0).collect();
        let mut folha = tela::Folha::default();
        for f in fixas(nomes.iter().copied()) {
            let (nome, lado) = match f {
                // Sem modelo com esse nome, `tirar` não guarda nada.
                Fixa::Modelo(_, modelo, _) if !nomes.contains(&modelo.as_str()) => continue,
                Fixa::Modelo(nome, ..) => (nome, 1),
                Fixa::Ladrao(q) => (format!("meia_{q:?}"), 1),
                Fixa::Luva(d) => (nome_da_mao(d).into(), 2),
            };
            assert!(folha.lugar(&nome, lado, lado).is_some(), "{nome} ficou de fora");
        }
        for k in 1..=simula::mundo::LOTADA {
            assert!(folha.lugar(&format!("gnomo_{k}"), 1, 1).is_some(), "o {k}º morador ficou sem foto");
        }
    }
}

