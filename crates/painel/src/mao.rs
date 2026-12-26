//! Uma mão de mentira na frente da interface: aponta, clica e anda com as setas, sem janela e sem vila em volta.
//! Cada prova daqui já foi um defeito que o robô não via, porque ele nunca erra o clique nem aperta duas vezes.
use super::*;
use crate::pecas::ident;
use glam::vec3;
use motor::Gpu;
use simula::{Lugar, Moldes};
use tela::{Rato, id};

const DT: f32 = 1.0 / 60.0;
const LISO: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const FORA: Vec2 = Vec2::splat(-500.0);

struct Mao {
    t: Tela,
    p: Painel,
    op: Opcoes,
    /// Onde a mão está, em pixels.
    px: Vec2,
    escolhido: Option<Alvo>,
    _gpu: Gpu,
}

impl Mao {
    fn nova() -> Mao {
        let (gpu, _) = Gpu::abrir(|_| None).expect("placa de vídeo");
        let liso = gpu.textura_lista("liso", 1, LISO, &[vec![vec![255; 4]]]);
        Mao { t: Tela::nova(&gpu, [&liso; 2], LISO), p: Painel::novo(), op: Opcoes::default(), px: FORA, escolhido: None, _gpu: gpu }
    }
    /// Um quadro da partida ou, sem mundo, do título com uma vila guardada.
    fn quadro(&mut self, r: Rato, m: Option<&Mundo>) -> Vec<Pedido> {
        self.t.comecar(1920, 1080, self.op.tamanho, DT, Rato { p: self.px, ..r });
        let camera = Camera { olho: vec3(0.0, 20.0, 30.0), alvo: Vec3::ZERO, fov: 35.0, foco: None, desfoque: 0.0 };
        let ped = match m {
            Some(m) => {
                let v = Vista { m, camera: &camera, topos: &[], sobre: None, escolhido: self.escolhido, seguindo: false, previa: None, arruma: None, aponta: None, quieto: false, teatro: false, foto: false };
                self.p.jogo(&mut self.t, &v, &self.op)
            }
            None => self.p.titulo(&mut self.t, Some(Resumo { dia: 3, moradores: 4 }), &self.op),
        };
        for p in &ped {
            if let Pedido::Opcoes(o) = p {
                self.op = o.clone();
            }
        }
        ped
    }
    fn espera(&mut self, segundos: f32, m: Option<&Mundo>) -> Vec<Pedido> {
        (0..(segundos / DT) as u32).flat_map(|_| self.quadro(Rato::default(), m)).collect()
    }
    fn clica(&mut self, m: Option<&Mundo>) -> Vec<Pedido> {
        let mut v = self.quadro(Rato { apertou: true, segura: true, ..Default::default() }, m);
        v.extend(self.quadro(Rato { segura: true, ..Default::default() }, m));
        v.extend(self.quadro(Rato { soltou: true, ..Default::default() }, m));
        v
    }
    fn seta(&mut self, d: Vec2, m: Option<&Mundo>) {
        self.quadro(Rato { anda: d, ..Default::default() }, m);
    }
    fn enter(&mut self, m: Option<&Mundo>) -> Vec<Pedido> {
        self.quadro(Rato { confirma: true, ..Default::default() }, m)
    }
    fn aponta(&mut self, i: u64) {
        self.px = self.t.onde(i).expect("o botão está na tela").meio() * self.t.k;
    }
    /// Começa de novo, com `p` na tela e a mão longe dele, e espera a interface assentar.
    fn de_novo(&mut self, p: Painel, m: Option<&Mundo>) {
        (self.p, self.px) = (p, FORA);
        self.espera(0.6, m);
    }
}

fn vila() -> Mundo {
    Mundo::novo(3, Moldes::de_teste())
}

#[test]
fn clique_duplo_em_opcoes_nao_mexe_em_nada() {
    let (mut a, m) = (Mao::nova(), vila());
    // Debaixo de "Opções" nascem a régua da Música, a dos Efeitos e a chave do movimento.
    for (lado, baixo, demora) in [(-120.0, 0.0), (-120.0, 22.0), (120.0, 22.0)].into_iter().flat_map(|(x, y)| [0.05, 0.25, 0.45].map(|d| (x, y, d))) {
        a.de_novo(Painel { aberto: Aberto::Pausa, ..Painel::default() }, Some(&m));
        a.aponta(id("Opções"));
        a.px += Vec2::new(lado, baixo) * a.t.k;
        a.clica(Some(&m));
        a.espera(demora, Some(&m));
        let v = a.clica(Some(&m));
        assert!(a.p.aberto == Aberto::Opcoes { da_pausa: true } && v.iter().all(|p| matches!(p, Pedido::Som(_))), "{lado} e {baixo} pontos do meio, {demora} s entre os cliques: {v:?}");
    }
}

#[test]
fn quem_clica_duas_vezes_em_nova_vila_nao_perde_a_guardada() {
    let mut a = Mao::nova();
    for demora in [0.05, 0.25, 0.45] {
        a.de_novo(Painel::default(), None);
        a.aponta(id("nova vila"));
        let mut v = a.clica(None);
        v.extend(a.espera(demora, None));
        v.extend(a.clica(None));
        assert!(!v.contains(&Pedido::NovaVila), "com {demora} s entre os cliques, o segundo passou pela pergunta");
        // Lida a pergunta, o botão vale.
        a.espera(0.6, None);
        a.aponta(id("comecar outra"));
        assert!(a.clica(None).contains(&Pedido::NovaVila));
    }
    // Nem quem leva a mão até ele antes de a pergunta assentar.
    a.de_novo(Painel::default(), None);
    a.aponta(id("nova vila"));
    a.clica(None);
    a.espera(0.1, None);
    a.px = Vec2::new(178.0, 822.0) * a.t.k;
    assert!(!a.clica(None).contains(&Pedido::NovaVila), "o botão respondeu cedo demais");
}

#[test]
fn clique_duplo_em_desmontar_nao_desmonta() {
    let (mut a, mut m) = (Mao::nova(), vila());
    m.lugares.push(Lugar::novo(900, Tipo::Lampiao, Vec2::new(4.0, 4.0), 0.0));
    a.escolhido = Some(Alvo::Lugar(900));
    // Em 300 o segundo clique cairia no "Desmontar" da pergunta; em 363, no "Voltar", e ela só piscaria.
    for x in [300.0, 363.0] {
        a.de_novo(Painel::default(), Some(&m));
        a.px = Vec2::new(x, 930.0) * a.t.k;
        let mut v = a.clica(Some(&m));
        v.extend(a.espera(0.15, Some(&m)));
        v.extend(a.clica(Some(&m)));
        assert!(!v.contains(&Pedido::Desmontar(900)) && a.p.pergunta == Some(900), "clique duplo em x = {x}: {v:?}");
    }
}

#[test]
fn segundo_clique_de_quem_fechou_o_painel_nao_e_da_vila() {
    let (mut a, m) = (Mao::nova(), vila());
    let aperta = Rato { apertou: true, segura: true, ..Default::default() };
    a.p.pausa();
    a.espera(0.5, Some(&m));
    a.aponta(id("Voltar para a vila"));
    a.clica(Some(&m));
    a.espera(0.15, Some(&m));
    a.quadro(aperta, Some(&m));
    assert!(!a.p.parado() && a.t.ocupada, "o segundo clique cutucou quem estava atrás da pausa");
    a.quadro(Rato { soltou: true, ..Default::default() }, Some(&m));
    a.espera(0.6, Some(&m));
    a.quadro(aperta, Some(&m));
    assert!(!a.t.ocupada, "o clique seguinte é da vila");
}

/// Quem cutuca a vila e aperta Espaço vê a pausa nascer debaixo da mão. O clique que vinha na série não pode sair do jogo, nem se o Espaço
/// entrou com o botão do mouse ainda embaixo.
#[test]
fn clique_dado_na_vila_nao_aperta_a_pausa_que_abriu_embaixo() {
    let (mut a, m) = (Mao::nova(), vila());
    let so_sons = |v: &[Pedido]| v.iter().all(|p| matches!(p, Pedido::Som(_)));
    let segura = Rato { segura: true, ..Default::default() };
    for (nome, preso) in ["Voltar para a vila", "Opções", "Controles", "Ir para o título", "Sair do jogo"].into_iter().flat_map(|n| [(n, false), (n, true)]) {
        a.de_novo(Painel { aberto: Aberto::Pausa, ..Painel::default() }, Some(&m));
        a.aponta(id(nome));
        a.p = Painel::default();
        a.espera(0.6, Some(&m));
        if preso {
            a.quadro(Rato { apertou: true, ..segura }, Some(&m));
            (0..24).for_each(|_| drop(a.quadro(segura, Some(&m))));
            a.p.pausa();
            a.quadro(segura, Some(&m));
            a.quadro(Rato { soltou: true, ..Default::default() }, Some(&m));
        } else {
            a.clica(Some(&m));
            a.p.pausa();
        }
        a.espera(0.25, Some(&m));
        let v = a.clica(Some(&m));
        assert!(a.p.aberto == Aberto::Pausa && so_sons(&v), "o clique dado na vila caiu em {nome} (botão preso: {preso}): {v:?}");
        a.espera(0.4, Some(&m));
        let v = a.clica(Some(&m));
        assert!(a.p.aberto != Aberto::Pausa || !so_sons(&v), "{nome} não obedece a quem já viu a pausa");
    }
}

#[test]
fn clicar_depressa_em_vizinhos_vale_os_dois() {
    let mut a = Mao::nova();
    a.p.abrir(Aberto::Opcoes { da_pausa: false });
    a.espera(0.5, None);
    let antes = a.op.clone();
    for nome in ["Tela cheia", "Movimento de massinha", "Movimento de massinha"] {
        a.aponta(id(nome));
        a.clica(None);
    }
    assert!(a.op.tela_cheia != antes.tela_cheia && a.op.passo_a_passo == antes.passo_a_passo, "{:?}", a.op);
}

#[test]
fn toque_que_aperta_e_solta_no_mesmo_quadro_move_a_regua() {
    let mut a = Mao::nova();
    a.p.abrir(Aberto::Opcoes { da_pausa: false });
    a.espera(0.5, None);
    for (k, nome) in ["Volume geral", "Música", "Efeitos", "Vozes"].into_iter().enumerate() {
        a.aponta(id(nome));
        a.quadro(Rato { apertou: true, soltou: true, ..Default::default() }, None);
        assert!((a.op.volumes[k] - 0.5).abs() < 0.03, "{nome}: {:?}", a.op.volumes);
    }
    // O Enter sobe 10% e não leva o botão para onde o mouse ficou.
    a.px = FORA;
    a.espera(0.1, None);
    a.op.volumes = [0.2; 4];
    for d in [Vec2::Y, Vec2::Y, Vec2::NEG_X, Vec2::NEG_X, Vec2::NEG_X] {
        a.seta(d, None);
    }
    assert!(a.t.em_foco(id("Música")));
    a.enter(None);
    assert_eq!(a.op.volumes, [0.2, 0.3, 0.2, 0.2]);
}

#[test]
fn mouse_e_teclado_nao_brigam() {
    let (mut a, m) = (Mao::nova(), vila());
    a.p.pausa();
    a.espera(0.5, Some(&m));
    a.aponta(id("Controles"));
    a.espera(0.3, Some(&m));
    a.seta(Vec2::Y, Some(&m));
    // Um botão aceso por vez: dois brigando chiam a cada quadro.
    assert!(!a.espera(1.0, Some(&m)).contains(&Pedido::Som(Efeito::Passar)), "o botão do mouse e o do teclado brigam");
    // O mouse, mesmo devagar, toma a vez de volta.
    for _ in 0..12 {
        a.px.x += 0.5;
        a.quadro(Rato::default(), Some(&m));
    }
    assert!(!["Voltar para a vila", "Opções", "Controles", "Ir para o título", "Sair do jogo"].iter().any(|s| a.t.em_foco(id(s))));
}

#[test]
fn foco_do_teclado_nao_atravessa_a_partida() {
    let (mut a, m) = (Mao::nova(), vila());
    a.p.pausa();
    a.espera(0.5, Some(&m));
    (0..5).for_each(|_| a.seta(Vec2::Y, Some(&m)));
    assert!(a.t.em_foco(id("Sair do jogo")));
    a.p.voltar();
    a.espera(1.0, Some(&m));
    a.p.pausa();
    a.espera(0.5, Some(&m));
    let v = a.enter(Some(&m));
    assert!(!v.contains(&Pedido::Sair), "o Enter apertou o botão de antes: {v:?}");
}

#[test]
fn o_botao_segura_o_clique_no_mesmo_quadro_em_que_o_mouse_chega() {
    let (mut a, m) = (Mao::nova(), vila());
    a.espera(0.3, Some(&m));
    assert!(!a.t.ocupada);
    a.px = hud::arranjo(a.t.w, a.t.h).remendos[1] * a.t.k;
    // O jogo pergunta logo depois de `comecar`, antes de qualquer botão deste quadro ser pintado.
    a.t.comecar(1920, 1080, a.op.tamanho, DT, Rato { p: a.px, apertou: true, segura: true, ..Default::default() });
    assert!(a.t.ocupada, "o clique no botão de pausa também caiu na vila");
}

#[test]
fn da_ultima_fita_a_seta_chega_ao_x_do_livro() {
    let (mut a, m) = (Mao::nova(), vila());
    a.p.livro(Folha::Moradores);
    a.espera(0.5, Some(&m));
    // A primeira seta acende "Moradores"; mais quatro chegam a "Sopas".
    (0..6).for_each(|_| a.seta(Vec2::X, Some(&m)));
    assert!(a.t.em_foco(id("fecha o livro")));
}

#[test]
fn setas_passam_por_todas_as_opcoes() {
    let mut a = Mao::nova();
    a.p.abrir(Aberto::Opcoes { da_pausa: false });
    a.espera(0.5, None);
    // X de fechar, qualidade, as três chaves, os bichos e Pronto.
    (0..7).for_each(|_| a.seta(Vec2::Y, None));
    assert!(a.t.em_foco(id("pronto")), "descendo, não chegou a Pronto");
    let [qualidade, bichos] = ["Qualidade da imagem", "Bichos do mato"].map(|n| [0, 1, 2].map(|k| ident(n, k)));
    let direita: [&[u64]; 7] = [&bichos, &[id("Câmera anda pela borda")], &[id("Tela cheia")], &[id("Movimento de massinha")], &qualidade, &[id("Desfoque de miniatura")], &[id("fecha as opcoes")]];
    for (k, quais) in direita.into_iter().enumerate() {
        a.seta(Vec2::NEG_Y, None);
        assert!(quais.iter().any(|i| a.t.em_foco(*i)), "subindo pela direita, pulou a fileira {k}");
    }
    (0..4).for_each(|_| a.seta(Vec2::Y, None));
    a.seta(Vec2::NEG_X, None);
    assert!(a.t.em_foco(ident("tamanho", 1)), "da última chave, a seta para o lado não chegou ao tamanho");
    for nome in ["Vozes", "Efeitos", "Música", "Volume geral"] {
        a.seta(Vec2::NEG_Y, None);
        assert!(a.t.em_foco(id(nome)), "subindo pela esquerda, pulou {nome}");
    }
}
