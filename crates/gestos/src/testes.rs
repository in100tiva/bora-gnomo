//! O que a foto não mostra: a emenda das voltas, o contato, o chão e a mola.
use crate::*;
use forja::esqueleto::{Medidas, Osso::*};
use glam::{Affine3A, Quat, Vec3, vec3};

#[rustfmt::skip]
const TODOS: [Gesto; 51] = {
    use Gesto::*;
    [
        Parado, Andar, Correr, Carregar, Descarregar, Furtivo, Escalar, Cortar, Serrar, Regar, Cavucar, Colher, Mexer, Rezar, Costurar, Construir,
        Vigiar, Atirar, Puxar, Bocejar, Deitar, Dormir, DormirSentado, DormirEmPe, Espreguicar, Acordar, Fingir, Espiar,
        Conversar, Admirar, Birra, Pendurado, Voar, Tombo, Levantar, Comemorar, Assustado, Tremer, Esconder, Comer, Sentar,
        Dancar, Acenar, Despedir, Tchau, Amarrar, Surrar, Encharcar, Amarrado, Apanhar, Varrer,
    ]
};
const ANDANTES: [Gesto; 4] = [Gesto::Andar, Gesto::Correr, Gesto::Carregar, Gesto::Furtivo];
/// Nestes, sempre há um pé no chão.
#[rustfmt::skip]
const EM_PE: [Gesto; 32] = {
    use Gesto::*;
    [
        Parado, Andar, Carregar, Descarregar, Furtivo, Cortar, Serrar, Regar, Cavucar, Mexer, Costurar, Construir, Vigiar, Atirar, Bocejar,
        DormirEmPe, Espreguicar, Fingir, Espiar, Conversar, Admirar, Birra, Tremer, Esconder, Acenar, Rezar, Tchau,
        Amarrar, Surrar, Encharcar, Amarrado, Varrer,
    ]
};

/// Corpos como os da crate `gente`: perna, tronco, cabeça, ombro, quadril, braço, gorro e o olho (x, y).
const GNOMOS: [[f32; 9]; 6] = [
    [0.280, 0.400, 0.320, 0.175, 0.085, 0.360, 0.44, 0.062, 0.150],
    [0.225, 0.395, 0.355, 0.178, 0.092, 0.335, 0.38, 0.074, 0.188],
    [0.335, 0.420, 0.310, 0.142, 0.070, 0.385, 0.48, 0.062, 0.166],
    [0.245, 0.400, 0.335, 0.208, 0.100, 0.340, 0.25, 0.070, 0.176],
    // Velho e criança.
    [0.216, 0.386, 0.335, 0.152, 0.086, 0.340, 0.30, 0.070, 0.172],
    [0.150, 0.274, 0.281, 0.111, 0.072, 0.238, 0.276, 0.059, 0.144],
];
/// Os dois ladrões mais diferentes de um gnomo: o comprido e o largo.
const LADROES: [[f32; 9]; 2] = [[0.400, 0.400, 0.330, 0.094, 0.050, 0.430, 0.46, 0.053, 0.165], [0.200, 0.400, 0.380, 0.188, 0.115, 0.350, 0.42, 0.084, 0.175]];

fn corpo([perna, tronco, cabeca, ombro, quadril, braco, gorro, x, y]: [f32; 9]) -> Repouso {
    Medidas { perna, tronco, cabeca, ombro, quadril, braco, gorro, olho: vec3(x, y, 0.155) }.repouso()
}
fn todos_os_corpos() -> Vec<Repouso> {
    GNOMOS.into_iter().chain(LADROES).map(corpo).collect()
}
fn atores() -> Vec<Ator> {
    let mut v = Vec::new();
    for fase in [0.0, 0.1, 0.37, 0.62, 0.85] {
        for (cansaco, velho, peso) in [(0.0, 0.0, 1.0), (1.0, 0.0, 1.0), (0.3, 1.0, 1.0), (0.0, 0.0, 1.3)] {
            v.push(Ator { fase, cansaco, velho, peso });
        }
    }
    v
}
/// Os instantes que o jogo mostra em `voltas` voltas.
fn quadros(g: Gesto, voltas: usize) -> impl Iterator<Item = f32> {
    let n = (duracao(g) * 12.0).ceil() as usize * if repete(g) { voltas } else { 1 };
    (0..n).map(|q| q as f32 / 12.0 + 1e-4)
}

/// Meio da palma, onde a mão encosta.
fn palma(p: &Pose, rep: &Repouso, o: Osso) -> Vec3 {
    let s = if o == MaoD { 1.0 } else { -1.0 };
    p.ponto(rep, o, (rep[Item as usize] - rep[MaoD as usize]) * vec3(s, 1.0, 1.0))
}
/// Ponta e calcanhar da sola.
fn sola(p: &Pose, rep: &Repouso, pe: Osso) -> [Vec3; 2] {
    let w = p.mundo(rep)[pe as usize];
    [0.085, -0.035].map(|z| w.transform_point3(vec3(0.0, -rep[pe as usize].y, z * rep[Quadril as usize].y / 0.28)))
}
fn mais_baixo(p: &Pose, rep: &Repouso) -> f32 {
    [PeE, PeD].into_iter().flat_map(|o| sola(p, rep, o)).map(|v| v.y).fold(f32::MAX, f32::min)
}
/// Maior distância entre os mesmos pontos das duas poses.
fn diferenca(a: &Pose, b: &Pose, rep: &Repouso) -> f32 {
    let (a, b) = (a.mundo(rep), b.mundo(rep));
    let pontos = [Vec3::ZERO, Vec3::X * 0.2, Vec3::Y * 0.2, Vec3::Z * 0.2];
    a.iter().zip(&b).flat_map(|(a, b)| pontos.map(|v| a.transform_point3(v).distance(b.transform_point3(v)))).fold(0.0, f32::max)
}

#[test]
fn a_tabela_faz_sentido() {
    for (i, g) in TODOS.into_iter().enumerate() {
        assert_eq!(i, g as usize, "a lista dos testes não acompanha o enum");
        assert!(duracao(g) > 0.0);
        assert!(batida(g).is_none_or(|b| b < duracao(g)), "{g:?} bate depois do fim");
        assert_eq!(passo(g) > 0.0, ANDANTES.contains(&g), "{g:?}");
    }
}

#[test]
fn voltas_fecham_na_mesma_pose() {
    let rep = corpo(GNOMOS[0]);
    for a in atores() {
        for g in TODOS.into_iter().filter(|g| repete(*g)) {
            // Em quem anda ou festeja em bando a fase adianta a emenda.
            let adianta = if ficha(g).solto { (a.fase * ficha(g).quadros).floor() / QPS } else { 0.0 };
            let emenda = |k: usize| k as f32 * duracao(g) - adianta;
            let ini = pose(g, emenda(1) + 3e-5, &rep, &a);
            // Doze voltas passam por todas as variações.
            for k in 1..=12 {
                for t in [emenda(k) - 3e-5, emenda(k) + 3e-5] {
                    let d = diferenca(&ini, &pose(g, t, &rep, &a), &rep);
                    assert!(d < 0.004, "{g:?} volta {k} não fecha: {d} com {a:?}");
                }
            }
        }
    }
}

#[test]
fn passagens_emendam() {
    use Gesto::*;
    let rep = corpo(GNOMOS[0]);
    for a in atores() {
        for (sai, entra) in [(Deitar, Dormir), (Acordar, Parado), (Tombo, Levantar), (Levantar, Parado), (Espreguicar, Parado), (Apanhar, Amarrado)] {
            let d = diferenca(&pose(sai, duracao(sai), &rep, &a), &pose(entra, 0.0, &rep, &a), &rep);
            assert!(d < 1e-3, "{sai:?} não emenda em {entra:?}: {d}");
        }
        let d = diferenca(&pose(Dormir, 0.0, &rep, &a), &pose(Acordar, 0.0, &rep, &a), &rep);
        assert!(d < 1e-3, "Acordar não começa deitado: {d}");
    }
}

#[test]
fn nenhuma_conta_estraga_a_pose() {
    let mut sorteio = Sorteio(7);
    let fora = [Ator { fase: -3.7, cansaco: 9.0, velho: -1.0, peso: 0.0 }, Ator { fase: 1.0, cansaco: 1.0, velho: 1.0, peso: 5.0 }];
    for rep in todos_os_corpos() {
        for a in atores().into_iter().chain(fora) {
            for g in TODOS {
                for t in [-1.0, 0.0, 1000.0, sorteio.entre(0.0, 1000.0), sorteio.entre(0.0, 20.0), sorteio.entre(0.0, duracao(g))] {
                    let p = pose(g, t, &rep, &a);
                    assert!(p.mundo(&rep).iter().all(|m| m.is_finite()), "{g:?} em {t} com {a:?}");
                    assert!(p.g.iter().all(|q| (q.length() - 1.0).abs() < 1e-3), "{g:?} em {t}: giro torto");
                }
            }
        }
    }
}

#[test]
fn boca_fechada_em_quem_esta_quieto() {
    // No repouso do esqueleto ela fica aberta.
    for g in [Gesto::Parado, Gesto::Andar, Gesto::Espiar, Gesto::Admirar, Gesto::Esconder, Gesto::Birra] {
        let y = pose(g, 0.0, &corpo(GNOMOS[0]), &Ator::default()).s[Boca as usize].y;
        assert!(y < 0.3, "{g:?} de boca aberta: {y}");
    }
}

#[test]
fn pe_plantado_nao_escorrega() {
    for (n, rep) in todos_os_corpos().iter().enumerate() {
        for a in atores() {
            for g in ANDANTES {
                let vel = passo(g) / duracao(g);
                for pe in [PeE, PeD] {
                    // Onde cada ponto da sola tocou o chão, enquanto não sair dele.
                    let mut toque = [None; 2];
                    for k in 0..480 {
                        let t = k as f32 / 240.0;
                        let pontos = sola(&pose(g, t, rep, &a), rep, pe).map(|v| v + Vec3::Z * vel * t);
                        for (toque, v) in toque.iter_mut().zip(pontos) {
                            if v.y > 0.004 {
                                *toque = None;
                                continue;
                            }
                            let ini = *toque.get_or_insert(v);
                            assert!((v - ini).length() < 0.03, "{g:?} escorrega {} no corpo {n} com {a:?}", (v - ini).length());
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn quem_esta_de_pe_pisa_no_chao() {
    for (n, rep) in GNOMOS.map(corpo).iter().enumerate() {
        for a in atores() {
            for g in EM_PE {
                for t in quadros(g, 4) {
                    let y = mais_baixo(&pose(g, t, rep, &a), rep);
                    assert!((-0.04..0.06).contains(&y), "{g:?} em {t}: pé a {y} no corpo {n} com {a:?}");
                }
            }
        }
    }
}

#[test]
fn quem_esta_no_chao_encosta_nele() {
    let rep = corpo(GNOMOS[0]);
    let a = Ator::default();
    // Raio das bolas do boneco de prova.
    let fundo = |p: &Pose| {
        let w = p.mundo(&rep);
        let tronco = [(Quadril, 0.15), (Barriga, 0.17), (Peito, 0.15), (MaoE, 0.06), (MaoD, 0.06)].map(|(o, r)| w[o as usize].translation.y - r);
        tronco.into_iter().chain([w[Cabeca as usize].transform_point3(Vec3::Y * 0.16).y - 0.16, mais_baixo(p, &rep)]).fold(f32::MAX, f32::min)
    };
    for g in [Gesto::Dormir, Gesto::DormirSentado, Gesto::Rezar, Gesto::Esconder, Gesto::Espiar] {
        for t in quadros(g, 6) {
            let y = fundo(&pose(g, t, &rep, &a));
            assert!((-0.05..0.03).contains(&y), "{g:?} em {t}: ponto mais baixo a {y}");
        }
    }
    for g in [Gesto::Deitar, Gesto::Tombo, Gesto::Despedir] {
        let y = fundo(&pose(g, 100.0, &rep, &a));
        assert!((-0.05..0.03).contains(&y), "fim de {g:?}: ponto mais baixo a {y}");
    }
}

#[test]
fn duas_maos_no_cabo() {
    // Nas voltas de mania (cuspir na mão, provar o caldo) a esquerda larga o cabo de propósito.
    for (n, rep) in GNOMOS.map(corpo).iter().enumerate() {
        for a in atores() {
            for (g, mania) in [(Gesto::Cortar, 3), (Gesto::Serrar, 0), (Gesto::Regar, 0), (Gesto::Mexer, 4), (Gesto::DormirEmPe, 0), (Gesto::Varrer, 4)] {
                for t in quadros(g, 4) {
                    let volta = (t / duracao(g)) as u32 + (a.fase * mania as f32) as u32;
                    if mania > 0 && volta % mania == mania - 1 {
                        continue;
                    }
                    let p = pose(g, t, rep, &a);
                    let m = p.mundo(rep)[Item as usize].inverse().transform_point3(palma(&p, rep, MaoE));
                    assert!(m.x.hypot(m.z) < 0.08 && m.y.abs() < 0.30, "{g:?} em {t}: esquerda a {m} da pegada no corpo {n} com {a:?}");
                }
            }
        }
    }
}

#[test]
fn maos_encostam_onde_o_gesto_pede() {
    let a = Ator::default();
    for (n, rep) in GNOMOS.map(corpo).iter().enumerate() {
        let k = (rep[Gorro1 as usize].y - rep[Cabeca as usize].y) / 0.256;
        let longe = |g: Gesto, t: f32, m: Osso, o: Osso| {
            let p = pose(g, t, rep, &a);
            palma(&p, rep, m).distance(p.ponto(rep, o, Vec3::ZERO))
        };
        for m in [MaoE, MaoD] {
            assert!(longe(Gesto::Assustado, 9.0, m, Gorro1) < 0.22 * k, "gorro, corpo {n}");
            assert!(longe(Gesto::Esconder, 1.0, m, Gorro1) < 0.24 * k, "aba, corpo {n}");
            assert!(longe(Gesto::Despedir, 9.0, m, Barriga) < 0.28 * rep[BracoE as usize].x / 0.175, "barriga, corpo {n}");
        }
        assert!(longe(Gesto::Bocejar, 14.0 / 12.0, MaoD, Boca) < 0.10 * k, "boca, corpo {n}");
        assert!(longe(Gesto::Admirar, 1.5, MaoD, Barba) < 0.14 * k, "queixo, corpo {n}");
    }
}

#[test]
fn a_careca_nao_fura_o_gorro() {
    // O pano da nuca, logo acima da aba: se ele desce ou avança muito, o cabelo sai pelo gorro.
    for (n, rep) in GNOMOS.map(corpo).iter().enumerate() {
        let (cabeca, gorro) = (rep[Cabeca as usize], rep[Gorro1 as usize]);
        let k = (gorro.y - cabeca.y) / 0.256;
        let nuca = vec3(0.0, -0.04, -0.16) * k;
        // Os dois de fora tiram o gorro da cabeça.
        for g in TODOS.into_iter().filter(|g| !matches!(g, Gesto::Colher | Gesto::Tchau)) {
            for t in quadros(g, 3) {
                let w = pose(g, t, rep, &Ator::default()).mundo(rep);
                let d = (w[Cabeca as usize].inverse() * w[Gorro1 as usize]).transform_point3(nuca) - (gorro - cabeca + nuca);
                assert!(d.y > -0.032 * k && d.z < 0.020 * k, "{g:?} em {t}: o gorro afunda {d} no corpo {n}");
            }
        }
    }
}

#[test]
fn joelho_dobra_para_a_frente() {
    for rep in GNOMOS.map(corpo) {
        for g in TODOS {
            for t in quadros(g, 4) {
                let w = pose(g, t, &rep, &Ator::default()).mundo(&rep);
                let p = |o: Osso| Vec3::from(w[o as usize].translation);
                for (coxa, canela, pe) in [(CoxaE, CanelaE, PeE), (CoxaD, CanelaD, PeD)] {
                    let meio = p(coxa).lerp(p(pe), 0.5);
                    let frente = w[Quadril as usize].transform_vector3(vec3(0.0, 0.4, 1.0));
                    assert!((p(canela) - meio).dot(frente) > -0.03, "{g:?} em {t}: joelho para trás");
                }
            }
        }
    }
}

#[test]
fn pendurado_pela_ponta_do_gorro() {
    for (n, rep) in todos_os_corpos().iter().enumerate() {
        for t in quadros(Gesto::Pendurado, 3) {
            let w = pose(Gesto::Pendurado, t, rep, &Ator::default()).mundo(rep);
            assert!(w[Gorro3 as usize].translation.length() < 1e-4);
            assert!(w.iter().skip(1).all(|m| m.translation.y < 1e-4), "corpo {n} em {t}: alguém passou da mão");
        }
    }
}

#[test]
fn senta_no_banco_e_nao_alcanca_o_chao() {
    for (n, rep) in GNOMOS.map(corpo).iter().enumerate() {
        for a in atores() {
            for g in [Gesto::Sentar, Gesto::Comer] {
                for t in quadros(g, 4) {
                    let p = pose(g, t, rep, &a);
                    let bacia = 0.135 * (rep[Cabeca as usize].y - rep[Quadril as usize].y) / 0.40;
                    let assento = p.ponto(rep, Quadril, Vec3::ZERO).y - bacia;
                    assert!((assento - 0.35).abs() < 0.03, "{g:?}: senta a {assento} no corpo {n}");
                    assert!(mais_baixo(&p, rep) > 0.02, "{g:?} em {t}: pé no chão, corpo {n}");
                }
            }
        }
    }
}

#[test]
fn a_sopa_fica_no_nivel() {
    // Para onde abre a boca da concha de `engenhocas`, no espaço da peça.
    let boca = vec3(0.0, 0.62, 0.78);
    for rep in GNOMOS.map(corpo) {
        for a in atores() {
            // Do quadro 8 ao 16 ele vira a tigela na boca.
            for t in quadros(Gesto::Comer, 4).filter(|t| !(8.0..16.0).contains(&(t * QPS % 24.0))) {
                let w = pose(Gesto::Comer, t, &rep, &a).mundo(&rep)[Item as usize];
                let torta = w.transform_vector3(boca).angle_between(Vec3::Y).to_degrees();
                assert!(torta < 5.0, "sopa a {torta} graus em {t}");
            }
        }
    }
}

#[test]
fn colher_passa_por_cima_da_borda() {
    // A borda da lata vai de 0,46 a 0,54 u à frente do posto e tem 0,45 u de altura; a terra fica a 0,25 u.
    let atravessa = |v: Vec3| v.y < 0.44 && v.z > 0.47 && (v.z < 0.53 || v.y < 0.20);
    for (n, rep) in GNOMOS.map(corpo).iter().enumerate() {
        for a in atores() {
            // A barriga da criança é menor, e ela chega mais perto.
            let a = Ator { peso: if n == 5 { 0.88 } else { a.peso }, ..a };
            for t in quadros(Gesto::Colher, 1) {
                let p = pose(Gesto::Colher, t, rep, &a);
                let w = p.mundo(rep);
                let juntas = [Quadril, Barriga, Peito, Cabeca, AntebracoE, AntebracoD, PeE, PeD].map(|o| (o, w[o as usize].translation.into()));
                for (o, v) in juntas.into_iter().chain([MaoE, MaoD].map(|o| (o, palma(&p, rep, o)))) {
                    assert!(!atravessa(v), "{o:?} dentro da lata em {t}: {v} no corpo {n} com {a:?}");
                }
            }
            let v = palma(&pose(Gesto::Colher, 0.0, rep, &a), rep, MaoD);
            assert!(v.z > 0.53, "a mão não passa da borda no corpo {n} com {a:?}: {v}");
        }
    }
}

#[test]
fn surra_e_banho_acertam_o_ladrao() {
    // Ele está a 0,95 u. Criança não entra na roda.
    for (n, rep) in GNOMOS.map(corpo).iter().enumerate().take(5) {
        for a in atores() {
            let na_batida = |g: Gesto, volta: f32| pose(g, volta * duracao(g) + batida(g).unwrap() + 1e-4, rep, &a);
            // Onde a concha e o martelo ficam no cabo, na pancada de cima e na de lado.
            for volta in [0.0, 1.0] {
                let v = na_batida(Gesto::Surrar, volta).ponto(rep, Item, vec3(0.0, 0.52, 0.0));
                assert!(v.x.abs() < 0.10 && (0.42..0.78).contains(&v.y) && (0.48..0.70).contains(&v.z), "bate em {v} no corpo {n} com {a:?}");
            }
            // Ponta e rumo do bico no galão de `engenhocas`.
            let p = na_batida(Gesto::Encharcar, 0.0);
            let bico = p.ponto(rep, Item, vec3(0.0, 0.007, 0.206));
            let rumo = p.mundo(rep)[Item as usize].transform_vector3(vec3(0.0, 0.684, 0.730));
            let acerta = (0.50..0.70).contains(&bico.z) && (0.1..0.5).contains(&rumo.y) && rumo.z > 0.85;
            assert!(acerta, "jorra de {bico} para {rumo} no corpo {n} com {a:?}");
        }
    }
}

#[test]
fn o_tronco_do_ladrao_nao_sai_da_corda() {
    for (n, rep) in LADROES.map(corpo).iter().enumerate() {
        for a in atores() {
            let preso = pose(Gesto::Amarrado, 0.0, rep, &a);
            for g in [Gesto::Amarrado, Gesto::Apanhar] {
                for t in quadros(g, 1) {
                    let p = pose(g, t, rep, &a);
                    for o in [Quadril, Barriga, Peito] {
                        for v in [Vec3::X, Vec3::Y, Vec3::Z].map(|v| v * 0.2) {
                            let d = p.ponto(rep, o, v).distance(preso.ponto(rep, o, v));
                            assert!(d < 0.03, "{g:?} em {t}: {o:?} anda {d} no corpo {n} com {a:?}");
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn mola_aguenta_tranco_e_sossega() {
    let rep = corpo(GNOMOS[0]);
    let limpa = pose(Gesto::Parado, 0.0, &rep, &Ator::default());
    let desvio = |p: &Pose, o: Osso| p.g[o as usize].angle_between(limpa.g[o as usize]).to_degrees();
    let mut sorteio = Sorteio(3);
    let (mut molas, mut onde, mut maior) = (Molas::default(), Vec3::ZERO, 0f32);
    for k in 0..20_000 {
        // Correria, empurrão e, de vez em quando, teleporte.
        let salto = if k % 97 == 0 { 40.0 } else { sorteio.entre(0.0, 0.6) };
        onde += vec3(sorteio.entre(-1.0, 1.0), sorteio.entre(-1.0, 1.0), sorteio.entre(-1.0, 1.0)) * salto;
        let m = Affine3A::from_rotation_translation(Quat::from_rotation_y(sorteio.entre(-3.0, 3.0)), onde);
        let mut p = limpa.clone();
        seguir(&mut p, &rep, &mut molas, sorteio.entre(1.0 / 240.0, 0.1), m);
        assert!(p.g.iter().all(|q| q.is_finite()), "passo {k}");
        for o in [Gorro1, Gorro2, Gorro3, Barba, Cachecol] {
            maior = maior.max(desvio(&p, o));
            assert!(desvio(&p, o) < 90.0, "{o:?} dobrou {} no passo {k}", desvio(&p, o));
        }
    }
    assert!(maior > 20.0, "o gorro mal balança: {maior}");
    for dt in [1.0 / 240.0, 1.0 / 60.0, 0.1] {
        let mut p = limpa.clone();
        for _ in 0..(4.0 / dt) as usize {
            p = limpa.clone();
            seguir(&mut p, &rep, &mut molas, dt, Affine3A::from_translation(onde));
        }
        assert!(desvio(&p, Gorro3) < 0.5, "não sossega com dt {dt}: {}", desvio(&p, Gorro3));
    }
}

/// Gerador simples, para o teste dar sempre o mesmo resultado.
struct Sorteio(u32);
impl Sorteio {
    fn entre(&mut self, a: f32, b: f32) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        a + (b - a) * (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }
}
