//! Fotografa gestos como tira de cinema: na frente vistos de frente, atrás vistos de lado.
//!
//! ```text
//! cargo run -p gestos --example ver_gestos -- andar          8 poses ao longo da volta
//! cargo run -p gestos --example ver_gestos -- cortar birra   vários de uma vez
//! cargo run -p gestos --example ver_gestos -- todos          uma tira por gesto
//! ```
//! Opções: `--poses 12`, `--volta 2` (qual volta, para ver as variações), `--de 0.5 --ate 1` (segundos da
//! volta), `--fase`, `--cansaco`, `--velho`, `--peso`, `--corpo 1` a `3` (outras medidas), `--molas` (soma o
//! balanço do gorro).
use forja::esqueleto::{Medidas, Osso, Pose, Repouso, boneco};
use forja::prelude::*;
use gestos::{Ator, Ferramenta, Gesto, Molas};
use glam::Affine3A;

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

/// Corpos bem diferentes do padrão, para conferir o contato: cabeçudo de perna curta, comprido e criança.
const OUTROS: [Medidas; 3] = [
    Medidas { perna: 0.225, tronco: 0.395, cabeca: 0.355, ombro: 0.178, quadril: 0.092, braco: 0.335, gorro: 0.38, olho: vec3(0.074, 0.188, 0.17) },
    Medidas { perna: 0.335, tronco: 0.42, cabeca: 0.31, ombro: 0.142, quadril: 0.07, braco: 0.385, gorro: 0.48, olho: vec3(0.062, 0.166, 0.155) },
    Medidas { perna: 0.15, tronco: 0.274, cabeca: 0.281, ombro: 0.111, quadril: 0.072, braco: 0.238, gorro: 0.276, olho: vec3(0.059, 0.144, 0.142) },
];

/// O boneco com o que falta para julgar a cara e o contato: barriga do tamanho da de verdade, nariz, boca,
/// barba, aba do gorro e cachecol.
fn fantoche(m: &Medidas, peso: f32) -> Malha {
    let r = m.repouso();
    let barriga = m.ombro / 0.175 * peso;
    let bola = |o: Osso, d: Vec3, e: Vec3, c: Vec3| esfera(1.0, 6).escalar(e.x, e.y, e.z).mover_v(r[o as usize] + d).pintar(Mat::Barro, c).osso(o as u8);
    let pala = |o: Osso| bola(o, vec3(0.0, 0.0, 0.022), Vec3::splat(0.026), cor::PELE_ROSADA).cada(|v| v.p.y += 0.03);
    juntar([
        boneco(m),
        bola(Osso::Barriga, vec3(0.0, 0.024, 0.018), vec3(0.196, 0.160, 0.186) * barriga, cor::FELTRO_AZUL),
        bola(Osso::Barba, vec3(0.0, -0.075, 0.035), vec3(0.09, 0.12, 0.05), cor::BARBA_BRANCA),
        bola(Osso::Cabeca, vec3(0.0, 0.125, 0.185), vec3(0.055, 0.05, 0.055), cor::PELE_ROSADA),
        bola(Osso::Boca, vec3(0.0, 0.0, 0.015), vec3(0.05, 0.045, 0.045), Vec3::splat(0.01)),
        rosca(0.135, 0.035, 20, 8).mover_v(r[Osso::Gorro1 as usize]).pintar(Mat::Barro, cor::FELTRO_VERMELHO).osso(Osso::Gorro1 as u8),
        capsula(r[26], r[26] + vec3(0.02, -0.18, 0.05), 0.03, 8).pintar(Mat::Barro, cor::FELTRO_MOSTARDA).osso(Osso::Cachecol as u8),
        pala(Osso::PalpebraE),
        pala(Osso::PalpebraD),
    ])
}

/// Ferramenta de faz de conta, no tamanho das de `engenhocas`: cabo em +Y e a peça de serviço em +Z.
fn faz_de_conta(f: Ferramenta) -> Option<Malha> {
    let pau = |de: f32, ate: f32, g: f32| capsula(vec3(0.0, de, 0.0), vec3(0.0, ate, 0.0), g, 8).pintar(Mat::Madeira, cor::MADEIRA_CLARA);
    let lata = |m: Malha, onde: Vec3| m.mover_v(onde).pintar(Mat::Metal, cor::LATA);
    Some(match f {
        Ferramenta::Nenhuma => return None,
        Ferramenta::Machado => pau(-0.31, 0.60, 0.034).com(lata(caixa(0.05, 0.22, 0.24, 0.01), vec3(0.0, 0.52, 0.16))),
        Ferramenta::Serrote => pau(-0.13, 0.13, 0.04).com(lata(caixa(0.02, 0.69, 0.22, 0.005), vec3(0.0, 0.405, 0.03))),
        Ferramenta::Regador => pau(-0.13, 0.10, 0.034)
            .com(lata(cilindro(0.15, 0.38, 0.01, 16), vec3(0.0, -0.26, 0.245)))
            .com(lata(capsula(vec3(0.0, -0.20, 0.36), vec3(0.0, 0.10, 0.60), 0.03, 8).com(esfera(0.07, 4).mover(0.0, 0.13, 0.62)), Vec3::ZERO)),
        Ferramenta::Enxada => pau(-0.31, 0.63, 0.034).com(lata(caixa(0.24, 0.03, 0.26, 0.01).girar_x(20.0), vec3(0.0, 0.56, 0.16))),
        Ferramenta::Concha => pau(-0.31, 0.47, 0.034).com(lata(esfera(0.155, 6), vec3(0.0, 0.55, 0.08))),
        Ferramenta::Martelo => pau(-0.31, 0.57, 0.034).com(lata(caixa(0.13, 0.13, 0.43, 0.01), vec3(0.0, 0.50, 0.01))),
        Ferramenta::Agulha => lata(capsula(vec3(0.0, -0.26, 0.0), vec3(0.0, 0.79, 0.0), 0.016, 8), Vec3::ZERO),
        Ferramenta::Luneta => lata(cilindro(0.10, 0.80, 0.01, 14), vec3(0.0, -0.335, 0.0)),
        Ferramenta::Vassoura => pau(-0.31, 0.55, 0.034).com(lata(caixa(0.28, 0.30, 0.10, 0.02), vec3(0.0, 0.70, 0.0))),
        Ferramenta::Galao => lata(caixa(0.15, 0.31, 0.28, 0.03), vec3(0.0, -0.205, 0.0))
            .com(lata(capsula(vec3(0.0, 0.0, -0.10), vec3(0.0, 0.0, 0.03), 0.017, 8), Vec3::ZERO))
            .com(lata(capsula(vec3(0.0, -0.09, 0.10), vec3(0.0, 0.007, 0.206), 0.028, 8), Vec3::ZERO)),
    })
}

/// O que fica no osso `Item` quando não é ferramenta: a carga abraçada, a bolsa do estilingue e o cogumelo.
fn abracado(g: Gesto) -> Option<Malha> {
    let feltro = |x: f32, y: f32, z: f32| esfera(1.0, 6).escalar(x, y, z).pintar(Mat::Linho, cor::LINHO);
    match g {
        Gesto::Carregar | Gesto::Descarregar => Some(feltro(0.25, 0.34, 0.25)),
        Gesto::Colher => Some(cogumelo(0.36, 0.15, 0.6, cor::COGUMELO_LARANJA, false, 2)),
        Gesto::Atirar => Some(feltro(0.05, 0.05, 0.05)),
        _ => None,
    }
}

/// O que o gesto precisa ter por perto, preso ao chão do boneco: serve de régua para o contato. O cepo e a
/// tora têm o tamanho e a distância dos do lenheiro; a borda e a terra, os da lata de cogumelos.
fn cenario(g: Gesto) -> Malha {
    let pau = |m: Malha, onde: Vec3, c: Vec3| m.mover_v(onde).pintar(Mat::Madeira, c).osso(0);
    let bloco = |x: f32, y: f32, z: f32, onde: Vec3| pau(caixa(x, y, z, 0.02), onde, cor::MADEIRA_ESCURA);
    match g {
        Gesto::Cortar => pau(cilindro(0.40, 0.54, 0.02, 20), vec3(0.06, 0.0, 0.87), cor::MADEIRA_ESCURA).com(pau(cilindro(0.17, 0.38, 0.01, 16), vec3(0.06, 0.54, 0.87), cor::MADEIRA)),
        Gesto::Serrar => pau(cilindro(0.15, 1.0, 0.01, 16).girar_z(90.0), vec3(0.70, 0.52, 0.70), cor::MADEIRA).com(bloco(0.06, 0.38, 0.30, vec3(0.45, 0.19, 0.70))),
        Gesto::Construir | Gesto::Fingir => bloco(0.50, 0.24, 0.30, vec3(0.0, 0.12, 0.72)).com(bloco(0.03, 0.10, 0.03, vec3(-0.02, 0.26, 0.78))),
        Gesto::Regar => bloco(0.90, 0.30, 0.40, vec3(0.0, 0.15, 0.85)),
        Gesto::Colher => bloco(0.90, 0.45, 0.08, vec3(0.0, 0.225, 0.50)).com(bloco(0.90, 0.25, 0.50, vec3(0.0, 0.125, 0.79))),
        Gesto::Mexer => pau(rosca(0.24, 0.03, 20, 8), vec3(0.02, 0.42, 0.46), cor::FERRO),
        Gesto::Sentar | Gesto::Comer => bloco(0.30, 0.35, 0.26, vec3(0.0, 0.175, -0.02)),
        Gesto::Espiar => bloco(0.60, 0.34, 0.08, vec3(0.0, 0.17, 0.24)),
        Gesto::Puxar => bloco(0.03, 1.2, 0.03, vec3(0.0, 0.95, 0.19)),
        Gesto::Escalar => juntar((0..7).map(|k| bloco(0.56, 0.036, 0.036, vec3(0.0, 0.2245 * k as f32, 0.22)))),
        Gesto::DormirSentado => bloco(0.40, 0.70, 0.10, vec3(0.0, 0.35, -0.24)),
        // O ladrão na frente de quem castiga, e a estaca atrás do ladrão.
        Gesto::Amarrar | Gesto::Surrar | Gesto::Encharcar => pau(cilindro(0.24, 1.0, 0.02, 20), vec3(0.0, 0.0, 0.95), cor::FELTRO_AMEIXA),
        Gesto::Amarrado | Gesto::Apanhar => pau(cilindro(0.085, 1.5, 0.02, 10), vec3(0.0, 0.0, -0.28), cor::MADEIRA),
        _ => Malha::nova(),
    }
}

/// Quem está no ar aparece no ar.
fn altura(g: Gesto) -> f32 {
    match g {
        Gesto::Pendurado => 1.65,
        Gesto::Voar => 0.25,
        _ => 0.0,
    }
}

fn poses(g: Gesto, op: &impl Fn(&str, f32) -> f32, molas: bool, rep: &Repouso) -> Vec<Pose> {
    let a = Ator { fase: op("--fase", 0.0), cansaco: op("--cansaco", 0.0), velho: op("--velho", 0.0), peso: op("--peso", 1.0) };
    let (n, dur) = (op("--poses", 8.0) as usize, gestos::duracao(g));
    let (de, ate) = (op("--de", 0.0), op("--ate", dur));
    // Quem repete não mostra a última pose, igual à primeira.
    let passos = if gestos::repete(g) && ate == dur { n } else { n - 1 }.max(1) as f32;
    (0..n)
        .map(|k| {
            let t = op("--volta", 0.0) * dur + de + (ate - de) * k as f32 / passos;
            if !molas {
                return gestos::pose(g, t, rep, &a);
            }
            let (mut m, mut p) = (Molas::default(), Pose::nova());
            // Quem repete chega à volta pedida com o gorro já embalado.
            let antes = if gestos::repete(g) { 2.0 * dur } else { 0.0 };
            for i in 0..90 {
                let agora = (t + antes - (89 - i) as f32 / 60.0).max(0.0);
                p = gestos::pose(g, (agora * 12.0).floor() / 12.0, rep, &a);
                gestos::seguir(&mut p, rep, &mut m, 1.0 / 60.0, Affine3A::from_translation(vec3(0.0, 0.0, gestos::passo(g) / dur * agora)));
            }
            p
        })
        .collect()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let op = |n: &str, d: f32| args.iter().position(|a| a == n).and_then(|k| args.get(k + 1)).and_then(|v| v.parse().ok()).unwrap_or(d);
    let nome = |g: &Gesto| format!("{g:?}").to_lowercase();
    let pedidos: Vec<Gesto> = TODOS.into_iter().filter(|g| args.iter().any(|a| *a == nome(g) || a == "todos")).collect();
    if pedidos.is_empty() {
        println!("gestos: {}", TODOS.iter().map(nome).collect::<Vec<_>>().join(", "));
    }
    let medidas = OUTROS.get((op("--corpo", 0.0) as usize).wrapping_sub(1)).copied().unwrap_or_default();
    let rep = medidas.repouso();
    let corpo = fantoche(&medidas, op("--peso", 1.0));
    for g in pedidos {
        let mut poses = poses(g, &op, args.iter().any(|a| a == "--molas"), &rep);
        for p in &mut poses {
            p.mover(Osso::Raiz, 0.0, altura(g), 0.0);
        }
        let item = faz_de_conta(gestos::ferramenta(g)).or(abracado(g));
        vitrine::tira(&nome(&g), &corpo.clone().com(cenario(g)), &rep, &poses, item.as_ref(), 9.5);
    }
}
