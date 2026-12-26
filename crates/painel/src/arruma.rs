//! O pé da tela enquanto a mão põe alguma coisa no chão: obra nova, coisa que muda de lugar e as ferramentas de
//! arrumar a vila. O que a posição rende, ou por que ali não cabe, vai colado na mão.
use crate::mundo::{na_tela, topo};
use crate::pecas::*;
use crate::{Alvo, Ferramenta, Objeto, Painel, Pedido, Previa, Vista, enfeita, frases};
use forja::material::Mat;
use glam::vec3;
use simula::falas::porcoes;
use simula::{Adorno, Cara, Coisa, Pincel, TINTAS, Tipo};
use tela::*;

/// Na ordem das teclas de 1 a 6: o que é, figura, nome e como se usa.
pub const FERRAMENTAS: [(Ferramenta, &str, &str, &str); 6] = [
    (Ferramenta::Mover, "ico_mover", "Mudar de lugar", "Clique pega, clique solta. Serve para casa, cerca, banco e pedra."),
    (Ferramenta::Pincel(Pincel::Caminho), "ico_caminho", "Caminho de terra", "Segure e arraste. Por ele se anda 20% mais ligeiro. Com Ctrl, apaga."),
    (Ferramenta::Pincel(Pincel::Relva), "ico_relva", "Relva", "Segure e arraste para a grama cobrir o caminho. Com Ctrl, volta a terra."),
    (Ferramenta::Pincel(Pincel::Subir), "ico_subir", "Levantar o chão", "Segure e o morro cresce. No alto, vigia e moinho rendem mais. Com Ctrl, cava."),
    (Ferramenta::Pincel(Pincel::Cavar), "ico_cavar", "Cavar", "Segure para afundar o chão. Com Ctrl, levanta."),
    (Ferramenta::Pincel(Pincel::Aplainar), "ico_aplainar", "Aplainar", "Segure e o chão volta a ser como era."),
];

/// Ganho de lugar escrito em feltro escuro; a perda vai na brasa.
const GANHO: Cor = cor(0xC3DD8F, 1.0);

fn tira(t: &mut Tela, w: f32, h: f32) -> Ret {
    let r = ret((t.w - w) * 0.5, t.h - 20.0 - h, w, h);
    t.tapar(r);
    t.pano(r, &Pano { sombra: 16.0, ..feltro(PINHO).com(Forma::Caixa, 12.0).costurado(LINHA, 8.0, 10.0, 2.0) });
    r
}

/// Os dois botões do fim da tira: voltar uma mexida e guardar a ferramenta. Devolve onde eles começam.
fn saida(t: &mut Tela, v: &Vista, r: Ret, ped: &mut Vec<Pedido>) -> f32 {
    let pronto = ret(r.dir() - 20.0 - 142.0, r.meio().y - 27.0, 142.0, 54.0);
    if botao(t, id("vila arrumada"), pronto, &Botao { tecla: "T", tam: 22.0, ..Botao::novo("Pronto", Corte::Principal) }) {
        ped.push(Pedido::Arrumar(None));
    }
    // Uma seta que faz a volta, em linha grossa.
    let q = ret(pronto.x - 12.0 - 60.0, pronto.y, 60.0, 54.0);
    let ha = v.m.voltas().0 > 0;
    if botao(t, id("desfazer"), q, &Botao { ligado: ha, ..Botao::novo("", Corte::Linho) }) {
        ped.push(Pedido::Desfazer);
    }
    let (c, tinta) = (q.meio() + vec2(0.0, 1.0), if ha { TINTA } else { alfa(TINTA, 0.45) });
    t.cordao(c + vec2(-13.0, -4.0), c + vec2(15.0, -13.0), c + vec2(12.0, 11.0), 4.2, tinta);
    for ponta in [vec2(-4.0, -13.0), vec2(-3.0, 5.0)] {
        t.cordao(c + vec2(-13.0, -4.0), c + (vec2(-13.0, -4.0) + ponta) * 0.5, c + ponta, 4.2, tinta);
    }
    if t.em_cima(q) {
        dica_de(t, q, "Desfazer", if ha { "Tecla Z. Com Shift, refaz." } else { "Nada para desfazer ainda." });
    }
    q.x
}

impl Painel {
    /// A cara de uma casa na mão: cada clique veste outra igual.
    fn vestir(&mut self, t: &mut Tela, v: &Vista, c: Cara, ped: &mut Vec<Pedido>) {
        let r = tira(t, (t.w - 48.0).min(1080.0), 104.0);
        let fim = saida(t, v, r, ped);
        for (k, tinta) in c.cores.into_iter().enumerate() {
            camisa(t, vec2(r.x + 40.0 + k as f32 * 38.0, r.meio().y), 16.0, cor(if tinta == 0 { 0xCFC09A } else { TINTAS[usize::from(tinta)].1 }, 1.0));
        }
        let mut x = r.x + 142.0;
        for a in Adorno::TODOS.into_iter().filter(|a| c.tem(*a)) {
            icone(t, ret(x, r.meio().y - 21.0, 42.0, 42.0), enfeita::figura(a));
            x += 38.0;
        }
        x += 16.0;
        let larg = fim - x - 16.0;
        let (ln, lf) = (cabe(t, titulo(26.0, GIZ), "Esta cara na mão", larg), corpo(19.0, GIZ));
        t.texto(vec2(x, r.y + 36.0), &ln, "Esta cara na mão");
        for (k, s) in t.quebrar(&lf, "Clique em cada casa que vai ficar igual. A tinta é de graça.", larg).iter().enumerate() {
            t.texto(vec2(x, r.y + 61.0 + k as f32 * 23.0), &lf, s);
        }
        if let (Some(Coisa::Lugar(id)), false) = (v.aponta, t.ocupada)
            && let Some(l) = v.m.lugar(id)
        {
            let falta = c.preco_sem(l.cara);
            let diz = if l.cara == c { "Já está assim.".into() } else if falta == [0; 5] { "Clique veste, de graça.".into() } else { format!("Clique veste. Leva {}.", porcoes(&falta)) };
            dica(t, l.tipo.nome(), &diz);
        }
    }

    /// Um fio de linha da peça na mão até cada vizinho que ganha ou perde com ela, com o tanto na ponta. O da perda é
    /// tracejado: quem não distingue as cores lê do mesmo jeito.
    fn fios(&self, t: &mut Tela, v: &Vista, p: &Previa, tipo: Tipo, menos: Option<u32>) {
        let Some(de) = na_tela(t, v, vec3(p.p.x, v.m.mapa.altura(p.p) + 0.3, p.p.y)) else { return };
        let mut quem = v.m.quem_ganha(tipo, p.p, menos);
        quem.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
        for (id, quanto) in quem.into_iter().take(4) {
            let (Some(ate), Some(l)) = (topo(t, v, Alvo::Lugar(id)), v.m.lugar(id)) else { continue };
            let (bom, meio) = (quanto > 0.0, (de + ate) * 0.5 - vec2(0.0, 34.0));
            let linha = if bom { FITA } else { BRASA_NO_ESCURO };
            // O mesmo arco do cordão, partido em pontos de costura.
            let arco = |f: f32| de.lerp(meio, f).lerp(meio.lerp(ate, f), f);
            let n = if bom { 1 } else { 9 };
            for k in 0..n {
                let (a, b) = (k as f32 / n as f32, (k as f32 + if bom { 1.0 } else { 0.55 }) / n as f32);
                let (pa, pb) = (arco(a), arco(b));
                t.cordao(pa, if bom { meio } else { (pa + pb) * 0.5 }, pb, 3.2, linha);
            }
            let (letra, diz) = (forte(20.0, if bom { GANHO } else { BRASA_NO_ESCURO }).meio(), frases::so_o_tanto(l.tipo, quanto));
            let q = Ret::em_volta(ate - vec2(0.0, 6.0), t.largura(&letra, &diz) + 22.0, 32.0);
            t.pano(q, &feltro(cor(0x1E2B25, 1.0)).com(Forma::Caixa, 8.0).costurado(alfa(GIZ2, 0.75), 4.0, 5.0, 1.1));
            t.texto_em(q, &letra, &diz);
        }
    }

    /// As seis ferramentas, o que faz a que está na mão, ou a que ela aponta, e a saída.
    pub(crate) fn arrumar(&mut self, t: &mut Tela, v: &Vista, f: Ferramenta, ped: &mut Vec<Pedido>) {
        const LADO: f32 = 66.0;
        const VAO: f32 = 8.0;
        if let Ferramenta::Vestir(cara) = f {
            return self.vestir(t, v, cara, ped);
        }
        let r = tira(t, (t.w - 48.0).min(1160.0), 104.0);
        let mut mostra = f;
        for (k, (qual, figura, ..)) in FERRAMENTAS.into_iter().enumerate() {
            let q = ret(r.x + 20.0 + k as f32 * (LADO + VAO), r.y + 14.0, LADO, 76.0);
            let i = ident("arruma", k as u32);
            let toque = t.toque(i, q, true);
            let (aqui, q) = (qual == f, ergue(q, &toque));
            foco(t, i, q, 10.0);
            let pano = if aqui { linho().com(Forma::Caixa, 10.0).costurado(BARRA, 5.0, 6.0, 1.5) } else { feltro(ROLO).com(Forma::Caixa, 10.0).costurado(LINHA, 5.0, 6.0, 1.4) };
            t.pano(q, &acende(Pano { sombra: 5.0, bisel: 3.0, ..pano }, toque.calor));
            icone(t, Ret::em_volta(q.meio() - vec2(0.0, 9.0), 46.0, 46.0), figura);
            t.texto(vec2(q.meio().x, q.baixo() - 9.0), &forte(17.0, if aqui { TINTA } else { GIZ }).meio(), &(k + 1).to_string());
            if toque.sobre {
                mostra = qual;
            }
            if toque.clicou {
                ped.push(Pedido::Arrumar(Some(qual)));
            }
        }
        let fim = saida(t, v, r, ped);
        let x = r.x + 20.0 + FERRAMENTAS.len() as f32 * (LADO + VAO) + 10.0;
        let larg = fim - x - 16.0;
        if let Some((_, _, nome, frase)) = FERRAMENTAS.into_iter().find(|q| q.0 == mostra) {
            let (ln, lf) = (cabe(t, titulo(26.0, GIZ), nome, larg), corpo(19.0, GIZ));
            t.texto(vec2(x, r.y + 36.0), &ln, nome);
            for (k, s) in t.quebrar(&lf, frase, larg).iter().enumerate() {
                t.texto(vec2(x, r.y + 61.0 + k as f32 * 23.0), &lf, s);
            }
        }
        if let (Ferramenta::Mover, Some(c), false) = (f, v.aponta, t.ocupada) {
            let nome = match c {
                Coisa::Lugar(id) => v.m.lugar(id).map_or("", |l| l.tipo.nome()),
                Coisa::Enfeite(k) => v.m.mapa.enfeites.get(k).map_or("", |e| frases::da_mata(e.nome)),
            };
            dica(t, nome, "Clique pega.");
        }
    }

    /// Com uma coisa na mão: o que cada botão faz, quanto custa e onde ela vale mais.
    pub(crate) fn previa(&mut self, t: &mut Tela, v: &Vista, p: &Previa, ped: &mut Vec<Pedido>) {
        let m = v.m;
        let nova = matches!(p.o, Objeto::Obra(_));
        let (tipo, menos, nome) = match p.o {
            Objeto::Obra(q) => (Some(q), None, q.nome()),
            Objeto::Muda(Coisa::Lugar(id)) => m.lugar(id).map_or((None, None, ""), |l| (Some(l.tipo), Some(id), l.tipo.nome())),
            Objeto::Muda(Coisa::Enfeite(k)) => (None, None, m.mapa.enfeites.get(k).map_or("", |e| frases::da_mata(e.nome))),
        };
        // Caixinha solta em cima do predinho vira mais um andar dele, e paga o preço do andar.
        let andar = tipo.filter(|_| nova).and_then(|q| m.lugar(m.empilha(q, p.p)?)).and_then(|l| l.tipo.nivel(l.nivel + 1));
        let faz = match (p.cabe.is_ok(), nova) {
            (false, _) => "Aqui não dá.",
            (_, false) => "Clique solta aqui.",
            _ if andar.is_some() => "Clique empilha mais um andar.",
            _ if tipo.is_some_and(Tipo::enfeite) => "Clique põe.",
            _ => "Clique ergue.",
        };
        let frase = format!("{faz} Q, E e R giram. Botão direito desiste.");
        let gosta = tipo.map_or("", frases::gosta);
        let sai = !nova && tipo.is_none_or(Tipo::enfeite);

        let (ln, lt, lg) = (titulo(28.0, GIZ), corpo(20.0, GIZ), corpo(19.0, GIZ2));
        let custo = match (nova, andar) {
            (false, _) => [0; 5],
            (_, Some(n)) => n.custo,
            _ => tipo.map_or([0; 5], |q| m.custo(q)),
        };
        let (wn, custo) = (t.largura(&ln, nome), Preco::novo(t, custo, 24.0, 400.0));
        // Largura redonda, para a tira não tremer quando a frase troca.
        let texto = t.largura(&lt, &frase).max(t.largura(&lg, gosta));
        let w = 112.0 + (wn + 28.0 + custo.larg.max(0.0)).max((texto / 24.0).ceil() * 24.0) + if sai { 152.0 } else { 28.0 };
        let r = tira(t, w, if gosta.is_empty() { 92.0 } else { 116.0 });
        let figura = tipo.map_or("ico_mover".to_string(), |q| format!("obra_{q:?}"));
        icone(t, ret(r.x + 16.0, r.meio().y - 40.0, 80.0, 80.0), &figura);
        let x = r.x + 112.0;
        t.texto(vec2(x, r.y + 41.0), &ln, nome);
        if nova && custo.larg <= 0.0 {
            t.texto(vec2(x + wn + 28.0, r.y + 38.0), &forte(20.0, GANHO), "De graça");
        } else if nova {
            custo.pintar(t, vec2(x + wn + 28.0, r.y + 31.0), &m.estoque, [GIZ, BRASA_NO_ESCURO]);
        }
        t.texto(vec2(x, r.y + 71.0), &lt, &frase);
        t.texto(vec2(x, r.y + 97.0), &lg, gosta);
        if sai && botao(t, id("tirar da vila"), ret(r.dir() - 20.0 - 116.0, r.meio().y - 25.0, 116.0, 50.0), &Botao { tecla: "X", tam: 21.0, ..Botao::novo("Tirar", Corte::Linho) }) {
            ped.push(Pedido::Tirar);
        }

        if t.ocupada {
            return;
        }
        let Some(tipo) = tipo.filter(|_| p.cabe.is_ok()) else {
            if let Err(motivo) = p.cabe {
                aviso_na_mao(t, motivo);
            }
            return;
        };
        if andar.is_none() {
            self.fios(t, v, p, tipo, menos);
        }
        let mut linhas: Vec<(String, bool)> = if andar.is_some() { vec![] } else { m.bonus(tipo, p.p, menos).iter().map(|b| (frases::bonus(tipo, b), b.quanto > 0.0)).collect() };
        linhas.extend(frases::em_volta(m, tipo, p.p, menos));
        ganhos_na_mao(t, &linhas);
    }
}

/// O que esta posição rende e o que ela tira, uma linha para cada razão.
fn ganhos_na_mao(t: &mut Tela, linhas: &[(String, bool)]) {
    if linhas.is_empty() {
        return;
    }
    let l = forte(20.0, GIZ);
    let w = linhas.iter().fold(0.0, |w: f32, s| w.max(t.largura(&l, &s.0))) + 36.0;
    let r = junto_da_mao(t.rato.p, vec2(t.w, t.h), vec2(w, 18.0 + linhas.len() as f32 * 27.0));
    t.no_topo(|t| {
        t.pano(r, &feltro(cor(0x1E2B25, 1.0)).com(Forma::Caixa, 8.0).costurado(alfa(GIZ2, 0.75), 5.0, 5.0, 1.1));
        for (k, (s, bom)) in linhas.iter().enumerate() {
            t.texto(vec2(r.x + 18.0, r.y + 28.0 + k as f32 * 27.0), &l.com_cor(if *bom { GANHO } else { BRASA_NO_ESCURO }), s);
        }
    });
}

/// Motivo de não caber, colado na mão: feltro na cor de atenção e um X costurado.
fn aviso_na_mao(t: &mut Tela, motivo: &str) {
    let l = forte(20.0, GIZ);
    let r = junto_da_mao(t.rato.p, vec2(t.w, t.h), vec2(t.largura(&l, motivo) + 66.0, 44.0));
    t.no_topo(|t| {
        t.pano(r, &Pano { bisel: 3.0, ..Pano::novo(BRASA, Some(Mat::Feltro)).com(Forma::Picote(3.0, 7.0), 4.0) });
        let c = vec2(r.x + 27.0, r.meio().y);
        for d in [vec2(7.0, 7.0), vec2(7.0, -7.0)] {
            t.cordao(c - d, c, c + d, 4.0, GIZ);
        }
        t.texto_em(ret(r.x + 48.0, r.y, 0.0, r.h), &l, motivo);
    });
}
