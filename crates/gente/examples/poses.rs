//! Prova de roupa: o elenco em fila, em silhueta e posado, para ver junta rasgada e olho que não fecha.
//! De 0 a 9 são os gnomos de `elenco`; de 10 a 13, os ladrões.
//!
//! ```text
//! cargo run -p gente --example poses -- fila                 os gnomos lado a lado
//! cargo run -p gente --example poses -- turma                os ladrões lado a lado
//! cargo run -p gente --example poses -- sombra               todos, em preto
//! cargo run -p gente --example poses -- tira 0 3 12          tira de poses dos bonecos 0, 3 e 12
//! $env:QUEM = 4; cargo run -p gente --example poses -- cara_fechada --perto 0,0.9,0 --dist 2
//! ```
use forja::esqueleto::{Medidas, Membro, Osso, Pose, Repouso};
use forja::prelude::*;
use gente::{Meia, elenco, gnomo, ladrao};

/// Nome, malha e medidas do boneco `k`.
fn boneco(k: usize) -> (&'static str, Malha, Medidas) {
    if let Some((nome, a)) = elenco().get(k) {
        return (nome, gnomo(a), a.medidas());
    }
    let (nome, q) = [("ladrao_fina", Meia::Fina), ("ladrao_meiao", Meia::Meiao), ("ladrao_pefrio", Meia::PeFrio), ("ladrao_chule", Meia::Chule)][k - 10];
    (nome, ladrao(q), q.medidas())
}

fn fechar(p: &mut Pose) {
    p.palpebras(1.0).escalar(Osso::Boca, 1.0, 0.05, 1.0);
}

fn poses(r: &Repouso, m: &Medidas) -> Vec<(&'static str, Pose)> {
    use Osso::*;
    let nova = |f: &dyn Fn(&mut Pose)| {
        let mut p = Pose::nova();
        f(&mut p);
        p
    };
    let fora = |p: &mut Pose| {
        fechar(p);
        p.girar_par(BracoE, BracoD, 0.0, 0.0, -25.0);
    };
    vec![
        ("cara_fechada", nova(&fora)),
        ("bracos_no_alto", nova(&|p| {
            p.girar_par(BracoE, BracoD, 0.0, 0.0, 120.0).girar_par(AntebracoE, AntebracoD, 0.0, 0.0, 25.0).girar(Cabeca, -20.0, 0.0, 0.0);
        })),
        ("sentado", nova(&|p| {
            p.mover(Raiz, 0.0, 0.06 - m.perna, 0.0).girar_par(CoxaE, CoxaD, -82.0, 12.0, 0.0).girar_par(CanelaE, CanelaD, 14.0, 0.0, 0.0);
            p.girar(Barriga, 8.0, 0.0, 0.0).girar(Cabeca, 12.0, 0.0, 0.0).girar_par(BracoE, BracoD, -30.0, 0.0, -20.0);
        })),
        ("agachado", nova(&|p| {
            p.mover(Raiz, 0.0, -m.perna * 0.45, 0.0).girar_par(CoxaE, CoxaD, -75.0, 10.0, 0.0).girar_par(CanelaE, CanelaD, 95.0, 0.0, 0.0).girar_par(PeE, PeD, -20.0, 0.0, 0.0);
            p.girar(Peito, 25.0, 0.0, 0.0);
        })),
        ("deitado", nova(&|p| {
            p.girar(Raiz, -90.0, 0.0, 0.0).mover(Raiz, 0.0, m.cabeca * 0.55, 0.5).girar(Gorro1, 15.0, 0.0, 0.0);
            fechar(p);
        })),
        ("olha_o_chao", nova(&|p| {
            p.girar(Barriga, 18.0, 0.0, 0.0).girar(Peito, 18.0, 0.0, 0.0).girar(Cabeca, 32.0, 0.0, 0.0).girar(Barba, -30.0, 0.0, 0.0);
        })),
        ("pelo_gorro", nova(&|p| {
            p.mover(Raiz, 0.0, 0.35, 0.0).girar(Gorro2, 0.0, 0.0, 8.0).escalar(Gorro1, 0.9, 1.15, 0.9);
            p.girar_par(BracoE, BracoD, -40.0, 0.0, 55.0).girar_par(AntebracoE, AntebracoD, -60.0, 0.0, 0.0);
            p.girar(CoxaE, -35.0, 0.0, 0.0).girar(CanelaE, 55.0, 0.0, 0.0).girar(CoxaD, 20.0, 0.0, 0.0).girar(CanelaD, 30.0, 0.0, 0.0);
        })),
        ("de_enxada", nova(&|p| {
            p.girar(Peito, 10.0, -12.0, 0.0);
            p.alcancar(r, Membro::BracoD, vec3(-0.10, m.perna + m.tronco * 0.45, 0.27), vec3(-1.0, -0.6, 0.0)).orientar(r, MaoD, Quat::IDENTITY);
            p.alcancar(r, Membro::BracoE, vec3(0.06, m.perna + m.tronco * 0.80, 0.25), vec3(1.0, -0.6, 0.0)).orientar(r, MaoE, Quat::IDENTITY);
        })),
        ("andando", nova(&|p| {
            p.girar(CoxaE, -32.0, 0.0, 0.0).girar(CanelaE, 12.0, 0.0, 0.0).girar(CoxaD, 26.0, 0.0, 0.0).girar(CanelaD, 30.0, 0.0, 0.0);
            p.girar(BracoE, 30.0, 0.0, -20.0).girar(BracoD, -30.0, 0.0, 20.0).girar(Peito, 6.0, 10.0, 0.0).girar(Cabeca, 0.0, 25.0, 6.0);
        })),
    ]
}

/// Veste a pose na malha, como a placa de vídeo faz.
fn posar(m: Malha, r: &Repouso, p: &Pose) -> Malha {
    let mats = p.matrizes(r);
    m.cada(|v| {
        let [a, b] = v.ossos.map(|o| mats[o as usize]);
        v.n = a.transform_vector3(v.n).lerp(b.transform_vector3(v.n), v.peso).normalize_or(v.n);
        v.p = a.transform_point3(v.p).lerp(b.transform_point3(v.p), v.peso);
    })
}

/// Os bonecos `quais` lado a lado, com `passo` u entre um e outro.
fn fila(quais: std::ops::Range<usize>, passo: f32) -> Malha {
    let meio = (quais.start + quais.end - 1) as f32 * 0.5;
    juntar(quais.map(|k| boneco(k).1.mover((k as f32 - meio) * passo, 0.0, 0.0)))
}

/// O boneco escolhido em `QUEM`, na pose `nome`.
fn sozinho(nome: &'static str) -> Modelo {
    let quem = std::env::var("QUEM").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    let (_, malha, m) = boneco(quem);
    let r = m.repouso();
    let pose = poses(&r, &m).into_iter().find(|p| p.0 == nome).expect("pose").1;
    Modelo::novo(nome, posar(malha, &r, &pose))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "tira") {
        let cabo = cilindro(0.028, 1.1, 0.004, 10).pintar(Mat::Madeira, cor::MADEIRA_CLARA);
        for k in args[1..].iter().filter_map(|a| a.parse::<usize>().ok()) {
            let (nome, malha, m) = boneco(k);
            let r = m.repouso();
            let p: Vec<Pose> = poses(&r, &m).into_iter().map(|p| p.1).collect();
            vitrine::tira(nome, &malha, &r, &p, Some(&cabo), 10.0);
        }
        return;
    }
    vitrine::rodar(&[
        ("fila", || Modelo::novo("fila", fila(0..10, 0.85))),
        ("turma", || Modelo::novo("turma", fila(10..14, 1.05))),
        ("sombra", || Modelo::novo("sombra", fila(0..14, 1.0).cor(Vec3::ZERO).mat(Mat::Barro).brilhar(0.0))),
        ("cara_fechada", || sozinho("cara_fechada")),
        ("bracos_no_alto", || sozinho("bracos_no_alto")),
        ("sentado", || sozinho("sentado")),
        ("agachado", || sozinho("agachado")),
        ("deitado", || sozinho("deitado")),
        ("olha_o_chao", || sozinho("olha_o_chao")),
        ("pelo_gorro", || sozinho("pelo_gorro")),
        ("de_enxada", || sozinho("de_enxada")),
        ("andando", || sozinho("andando")),
    ]);
}
