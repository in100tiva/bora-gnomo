//! Pausa, opções e controles.
use crate::pecas::*;
use crate::{Aberto, Opcoes, Painel, Pedido};
use tela::*;

/// O que a mão faz e, ao lado, o que o teclado faz: gestos ou teclas, e para que servem.
type Gesto = (&'static [&'static str], &'static str);
const NA_MAO: [Gesto; 5] = [
    (&["Clique"], "Cutuca, acorda e toca. Serve para quase tudo."),
    (&["Segure"], "Pega gnomo, ladrão e besouro. Solte no embalo e ele voa."),
    (&["Arraste o chão"], "Anda pela vila."),
    (&["Roda"], "Aproxima do que está debaixo da mão."),
    (&["Botão direito"], "Arrastado, gira a vista. De noite, um clique solta um vaga-lume."),
];
const NO_TECLADO: [Gesto; 12] = [
    (&["W", "A", "S", "D"], "Andar pela vila"),
    (&["Q", "E"], "Girar a vista ou o que está na mão"),
    (&["R"], "Virar de lado o que está na mão"),
    (&["Shift"], "Segure e erga várias obras iguais"),
    (&["B"], "Construir"),
    (&["T"], "Arrumar a vila. De 1 a 6, a ferramenta"),
    (&["P"], "Panela de sopa"),
    (&["L"], "Livro da vila"),
    (&["N"], "Dormir até de manhã"),
    (&["Espaço", "Esc"], "Pausa"),
    (&["F"], "Modo foto"),
    (&["F11"], "Tela cheia"),
];

impl Painel {
    pub(crate) fn pintar_pausa(&mut self, t: &mut Tela, ped: &mut Vec<Pedido>) {
        let r = Ret::em_volta(vec2(t.w, t.h) * 0.5, 440.0, 544.0);
        t.pano(r, &Pano { sombra: 44.0, bisel: 7.0, ladrilho: 260.0, ..feltro(PINHO).com(Forma::Caixa, 22.0).costurado(LINHA, 13.0, 13.0, 3.0) });
        t.texto(vec2(r.meio().x, r.y + 80.0), &Letra { bordado: 0.10, ..titulo(52.0, GIZ).meio() }, "Pausa");
        for (k, s) in ["Voltar para a vila", "Opções", "Controles", "Ir para o título", "Sair do jogo"].into_iter().enumerate() {
            let corte = if k == 0 { Corte::Principal } else { Corte::Linho };
            if botao(t, id(s), ret(r.x + 60.0, r.y + 116.0 + k as f32 * 74.0, r.w - 120.0, 58.0), &Botao::novo(s, corte)) {
                match k {
                    0 => self.abrir(Aberto::Nada),
                    1 => self.abrir(Aberto::Opcoes { da_pausa: true }),
                    2 => self.abrir(Aberto::Controles),
                    3 => ped.push(Pedido::IrAoTitulo),
                    _ => ped.push(Pedido::Sair),
                }
            }
        }
        t.texto(vec2(r.meio().x, r.baixo() - 34.0), &corpo(19.0, GIZ2).meio(), "Ao sair, a vila fica guardada.");
    }

    pub(crate) fn pintar_controles(&mut self, t: &mut Tela) {
        let r = Ret::em_volta(vec2(t.w, t.h) * 0.5, (t.w - 80.0).min(1120.0), 680.0);
        t.pano(r, &Pano { sombra: 44.0, bisel: 6.0, ..etiqueta() });
        t.texto(vec2(r.x + 44.0, r.y + 72.0), &titulo(44.0, TINTA), "Controles");
        let fecha = fechar(t, id("fecha os controles"), vec2(r.dir() - 12.0, r.y + 12.0));
        let meia = (r.w - 88.0 - 56.0) * 0.5;
        for (coluna, (nome, gestos, alto)) in [("Com a mão", &NA_MAO[..], 62.0), ("No teclado", &NO_TECLADO[..], 36.0)].into_iter().enumerate() {
            let x = r.x + 44.0 + coluna as f32 * (meia + 56.0);
            let mut y = r.y + 124.0;
            t.texto(vec2(x, y), &titulo(27.0, TINTA), nome);
            y += 34.0;
            for (teclas, frase) in gestos {
                let mut xt = x;
                for s in *teclas {
                    xt += tecla(t, vec2(xt, y), s, true) + 6.0;
                }
                t.paragrafo(vec2(x + 156.0, y - 10.0), &corpo(20.0, TINTA), frase, meia - 156.0, 24.0);
                y += alto;
            }
        }
        if botao(t, id("entendi"), ret(r.dir() - 44.0 - 180.0, r.baixo() - 88.0, 180.0, 56.0), &Botao::novo("Entendi", Corte::Principal)) || fecha {
            self.abrir(Aberto::Pausa);
        }
    }

    pub(crate) fn pintar_opcoes(&mut self, t: &mut Tela, o: &Opcoes, da_pausa: bool, ped: &mut Vec<Pedido>) {
        let r = Ret::em_volta(vec2(t.w, t.h) * 0.5, (t.w - 80.0).min(1120.0), 560.0);
        t.pano(r, &Pano { sombra: 44.0, bisel: 6.0, ..etiqueta() });
        t.texto(vec2(r.x + 44.0, r.y + 72.0), &titulo(44.0, TINTA), "Opções");
        let volta = if da_pausa { Aberto::Pausa } else { Aberto::Nada };
        if fechar(t, id("fecha as opcoes"), vec2(r.dir() - 12.0, r.y + 12.0)) {
            self.abrir(volta);
        }

        let meia = (r.w - 88.0 - 56.0) * 0.5;
        let linha = |coluna: usize, k: usize| ret(r.x + 44.0 + coluna as f32 * (meia + 56.0), r.y + 104.0 + k as f32 * 68.0, meia, 56.0);
        let mut n = o.clone();
        for (k, nome) in ["Volume geral", "Música", "Efeitos", "Vozes"].into_iter().enumerate() {
            regua(t, linha(0, k), nome, &mut n.volumes[k]);
        }
        tamanho(t, linha(0, 4), &mut n.tamanho);
        regua(t, linha(1, 0), "Desfoque de miniatura", &mut n.desfoque);
        qualidade(t, linha(1, 1), &mut n.qualidade);
        chave(t, linha(1, 2), "Movimento de massinha", &mut n.passo_a_passo);
        chave(t, linha(1, 3), "Tela cheia", &mut n.tela_cheia);
        chave(t, linha(1, 4), "Câmera anda pela borda", &mut n.borda);
        if n != *o {
            ped.push(Pedido::Opcoes(n));
        }
        if botao(t, id("pronto"), ret(r.dir() - 44.0 - 180.0, r.baixo() - 88.0, 180.0, 56.0), &Botao::novo("Pronto", Corte::Principal)) {
            self.abrir(volta);
        }
    }
}

/// Nome da escolha à esquerda. Devolve onde o resto da linha começa.
fn rotulo(t: &mut Tela, r: Ret, nome: &str) -> f32 {
    t.texto_em(ret(r.x, r.y, 0.0, r.h), &corpo(21.0, TINTA), nome);
    r.x + 218.0
}

/// Costura com um botão de camisa que corre por ela, de 0 a 1.
fn regua(t: &mut Tela, r: Ret, nome: &str, v: &mut f32) {
    let x = rotulo(t, r, nome);
    let trilho = ret(x + 16.0, r.meio().y - 5.0, r.dir() - x - 16.0 - 72.0, 10.0);
    let i = id(nome);
    let q = t.toque(i, ret(x, r.y, trilho.w + 32.0, r.h), true);
    // Toque rápido aperta e solta no mesmo quadro. O Enter também clica, e não pode levar o botão para onde o mouse ficou.
    if q.segura || q.clicou && t.rato.soltou {
        // De cinco em cinco, para o mesmo volume poder ser escolhido de novo.
        *v = ((t.rato.p.x - trilho.x) / trilho.w * 20.0).round().clamp(0.0, 20.0) / 20.0;
    } else if q.clicou && t.em_foco(i) {
        // shortcut: no teclado só sobe, e do máximo volta ao zero; trocar quando as setas puderem mexer no valor.
        *v = if *v > 0.99 { 0.0 } else { ((*v * 10.0).floor() + 1.0) / 10.0 };
    }
    foco(t, i, ret(x, r.y + 6.0, trilho.w + 32.0, r.h - 12.0), 8.0);
    if t.em_foco(i) {
        t.pano(ret(x, r.y + 6.0, trilho.w + 32.0, r.h - 12.0), &Pano { sombra: 0.0, raio: 8.0, ..linho() });
    }
    t.fio(trilho, *v, VERMELHA, alfa(TINTA2, 0.45));
    camisa(t, vec2(trilho.x + trilho.w * *v, trilho.meio().y), 17.0 + 2.0 * q.calor, cor(0x3F5A48, 1.0));
    t.texto_em(ret(r.dir(), r.y, 0.0, r.h), &titulo(24.0, TINTA).dir(), &format!("{:.0}", *v * 100.0));
}

/// Botão numa casa: a posição e a palavra dizem se está ligado.
fn chave(t: &mut Tela, r: Ret, nome: &str, v: &mut bool) {
    rotulo(t, r, nome);
    let casa = ret(r.dir() - 76.0, r.meio().y - 19.0, 76.0, 38.0);
    let i = id(nome);
    let q = t.toque(i, r, true);
    if q.clicou {
        *v = !*v;
    }
    foco(t, i, casa, 19.0);
    let f = t.mola(ident(nome, 1), f32::from(u8::from(*v)), 18.0);
    t.pano(casa, &acende(Pano { sombra: 0.0, bisel: 4.0, ..feltro(misto(cor(0x8A8572, 1.0), cor(0x3F5A48, 1.0), f)).com(Forma::Caixa, 19.0).costurado(LINHA, 5.0, 6.0, 1.4) }, q.calor));
    camisa(t, vec2(casa.x + 20.0 + 36.0 * f, casa.meio().y), 14.0 + 1.5 * q.calor, cor(0xF1E6CB, 1.0));
    t.texto_em(ret(casa.x - 14.0, r.y, 0.0, r.h), &forte(20.0, TINTA).dir(), if *v { "Sim" } else { "Não" });
}

fn qualidade(t: &mut Tela, r: Ret, v: &mut u8) {
    let x = rotulo(t, r, "Qualidade da imagem");
    let w = (r.dir() - x - 16.0) / 3.0;
    for (k, s) in ["Leve", "Boa", "Linda"].into_iter().enumerate() {
        // A escolhida fica em feltro escuro; as outras, em linho.
        let corte = if *v == k as u8 { Corte::Feltro } else { Corte::Linho };
        if botao(t, ident("qualidade", k as u32), ret(x + k as f32 * (w + 8.0), r.meio().y - 23.0, w, 46.0), &Botao { tam: 21.0, ..Botao::novo(s, corte) }) {
            *v = k as u8;
        }
    }
}

/// Menos e mais, de 5 em 5%.
fn tamanho(t: &mut Tela, r: Ret, v: &mut f32) {
    let x = rotulo(t, r, "Tamanho da interface");
    let n = (*v * 20.0).round();
    for (k, soma) in [-1.0, 1.0].into_iter().enumerate() {
        let q = ret(if k == 0 { x } else { r.dir() - 60.0 }, r.meio().y - 23.0, 60.0, 46.0);
        let pode = (17.0..=28.0).contains(&(n + soma));
        if botao(t, ident("tamanho", k as u32), q, &Botao { ligado: pode, ..Botao::novo("", Corte::Linho) }) {
            *v = (n + soma) / 20.0;
        }
        let c = q.meio();
        let tinta = if pode { TINTA } else { alfa(TINTA, 0.5) };
        t.cordao(c - vec2(9.0, 0.0), c, c + vec2(9.0, 0.0), 4.0, tinta);
        if k == 1 {
            t.cordao(c - vec2(0.0, 9.0), c, c + vec2(0.0, 9.0), 4.0, tinta);
        }
    }
    t.texto_em(ret((x + r.dir()) * 0.5, r.y, 0.0, r.h), &titulo(24.0, TINTA).meio(), &format!("{:.0}%", n * 5.0));
}
