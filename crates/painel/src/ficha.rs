//! Etiqueta de linho com quem (ou o que) o jogador escolheu.
use crate::pecas::*;
use crate::{Alvo, Painel, Pedido, Vista, frases};
use simula::{Gnomo, Lugar};
use tela::*;

/// Folga de dentro da etiqueta.
const F: f32 = 24.0;
/// Onde começa o texto ao lado da foto.
const AO_LADO: f32 = 146.0;

fn miudo(rotulo: &str, corte: Corte) -> Botao<'_> {
    Botao { tam: 21.0, ..Botao::novo(rotulo, corte) }
}

impl Painel {
    /// Pinta encostado na base de `onde` e devolve a altura usada.
    pub(crate) fn ficha(&mut self, t: &mut Tela, v: &Vista, onde: Ret, quem: Alvo, ped: &mut Vec<Pedido>) -> f32 {
        let r = match quem {
            Alvo::Gnomo(id) => v.m.gnomo(id).map(|g| gnomo(t, v, onde, g, ped)),
            Alvo::Lugar(id) => v.m.lugar(id).map(|l| self.lugar(t, v, onde, l, ped)),
            Alvo::Ladrao(id) => v.m.ladroes.iter().find(|l| l.id == id).map(|l| {
                let lt = corpo(20.0, TINTA);
                let frase = t.quebrar(&lt, frases::ladrao(l), onde.w - AO_LADO - F);
                let r = moldura(t, onde, (82.0 + frase.len() as f32 * 26.0).max(132.0));
                presa(t, r, |t, q| foto(t, q, 0.04, &format!("meia_{:?}", l.meia), ret(0.0, 0.0, 1.0, 1.0), ANIL, NADA));
                t.texto(vec2(r.x + AO_LADO, r.y + 50.0), &titulo(30.0, TINTA), l.meia.nome());
                for (k, s) in frase.iter().enumerate() {
                    t.texto(vec2(r.x + AO_LADO, r.y + 80.0 + k as f32 * 26.0), &lt, s);
                }
                r
            }),
        };
        let Some(r) = r else { return 0.0 };
        if fechar(t, id("fecha a ficha"), vec2(r.dir() - 12.0, r.y + 12.0)) {
            ped.push(Pedido::Escolher(None));
        }
        r.h
    }

    fn lugar(&mut self, t: &mut Tela, v: &Vista, onde: Ret, l: &Lugar, ped: &mut Vec<Pedido>) -> Ret {
        // O que já existia no começo não se desmonta.
        let meu = l.tipo.ficha().is_some() && l.id >= 100;
        let (lt, la) = (corpo(20.0, TINTA), corpo(19.0, TINTA2));
        let figura = format!("obra_{:?}", l.tipo);
        let x = if t.tem_figura(&figura) { AO_LADO } else { F };
        let larg = onde.w - x - F;
        let (a, b) = (t.quebrar(&lt, &frases::estado(v.m, l), larg), t.quebrar(&la, frases::uso(v.m, l), larg));
        let texto = 62.0 + a.len() as f32 * 26.0 + b.len() as f32 * 25.0;
        let pergunta = meu && self.pergunta == Some(l.id);
        let r = moldura(t, onde, (texto + if meu { 74.0 } else { 18.0 } + if pergunta { 28.0 } else { 0.0 }).max(if x > F { 132.0 } else { 0.0 }));
        if x > F {
            presa(t, r, |t, q| foto(t, q, 0.03, &figura, ret(0.0, 0.0, 1.0, 1.0), cor(0x8C9AB0, 1.0), NADA));
        }
        let ln = cabe(t, titulo(30.0, TINTA), l.tipo.nome(), larg - 34.0);
        t.texto(vec2(r.x + x, r.y + 46.0), &ln, l.tipo.nome());
        let mut y = r.y + 76.0;
        for (letra, linhas, passo) in [(&lt, a, 26.0), (&la, b, 25.0)] {
            for s in linhas {
                t.texto(vec2(r.x + x, y), letra, &s);
                y += passo;
            }
        }
        let y = r.baixo() - 66.0;
        if pergunta {
            t.texto(vec2(r.dir() - F, y - 14.0), &corpo(20.0, TINTA).dir(), "Devolve metade do material.");
            if botao(t, id("nao desmontar"), ret(r.dir() - F - 110.0, y, 110.0, 48.0), &miudo("Voltar", Corte::Feltro)) {
                self.pergunta = None;
            }
            if botao(t, id("desmontar"), ret(r.dir() - F - 266.0, y, 146.0, 48.0), &miudo("Desmontar", Corte::Principal)) {
                self.pergunta = None;
                ped.push(Pedido::Desmontar(l.id));
            }
        } else if meu && botao(t, id("quer desmontar"), ret(r.dir() - F - 146.0, y, 146.0, 48.0), &miudo("Desmontar", Corte::Feltro)) {
            self.pergunta = Some(l.id);
        }
        r
    }
}

fn moldura(t: &mut Tela, onde: Ret, h: f32) -> Ret {
    let r = ret(onde.x, onde.baixo() - h, onde.w, h);
    t.tapar(r);
    t.pano(r, &etiqueta());
    r
}

/// Foto presa por um alfinete, um pouco para fora do alto da etiqueta.
fn presa(t: &mut Tela, r: Ret, pintar: impl FnOnce(&mut Tela, Ret)) {
    let q = ret(r.x + 18.0, r.y - 8.0, 110.0, 110.0);
    pintar(t, q);
    alfinete(t, vec2(q.meio().x, q.y + 9.0), BRASA);
}

fn gnomo(t: &mut Tela, v: &Vista, onde: Ret, g: &Gnomo, ped: &mut Vec<Pedido>) -> Ret {
    let (lt, la) = (corpo(20.0, TINTA), corpo(19.0, TINTA2));
    let (nome, frase) = if g.revelado { (g.mania(), g.jeito.truque()) } else { ("Que mania é essa?", g.jeito.sinal()) };
    let mania = t.quebrar(&lt, frase, onde.w - 2.0 * F);
    let r = moldura(t, onde, 276.0 + mania.len() as f32 * 26.0);

    presa(t, r, |t, q| retrato(t, q, -0.04, g.id));
    let (x, larg) = (r.x + AO_LADO, r.w - AO_LADO - F);
    let ln = cabe(t, titulo(32.0, TINTA), &g.nome, larg - 30.0);
    t.texto(vec2(x, r.y + 48.0), &ln, &g.nome);
    t.texto(vec2(x, r.y + 74.0), &la, &format!("{}, {} anos", g.cla, g.anos()));
    let faz = frases::fazendo(v.m, g);
    let l = cabe(t, forte(20.0, TINTA), &faz, larg);
    t.texto(vec2(x, r.y + 104.0), &l, &faz);

    let mut y = r.y + 130.0;
    selo(t, vec2(r.x + F, y), nome, if g.revelado { MUSGO } else { cor(0x5B4A6B, 1.0) });
    y += 54.0;
    for s in &mania {
        t.texto(vec2(r.x + F, y), &lt, s);
        y += 26.0;
    }

    // Humor em palavra e numa costura curta, que muda de linha conforme ele cai.
    y += 2.0;
    let w = t.texto_em(ret(r.x + F, y, 0.0, 0.0), &corpo(20.0, TINTA), &format!("Humor: {}", frases::humor(g.disposicao)));
    let f = t.mola(ident("humor", g.id), g.disposicao / 10.0, 6.0);
    let linha = match g.disposicao {
        d if d < 4.0 => BRASA,
        d if d < 6.5 => OCRE,
        _ => MUSGO,
    };
    let x = r.x + F + w + 16.0;
    t.fio(ret(x, y - 4.0, r.dir() - F - x, 8.0), f, linha, alfa(TINTA2, 0.45));

    let posto = g.posto.and_then(|p| v.m.lugar(p.lugar)).map_or("Sem posto".to_string(), |l| format!("Posto: {}", l.tipo.nome().to_lowercase()));
    let q = ret(r.dir() - F - 120.0, r.baixo() - 66.0, 120.0, 48.0);
    let l = cabe(t, corpo(20.0, TINTA), &posto, q.x - r.x - F - 12.0);
    t.texto_em(ret(r.x + F, q.y, 0.0, q.h), &l, &posto);
    if botao(t, id("seguir"), q, &miudo(if v.seguindo { "Parar" } else { "Seguir" }, Corte::Feltro)) {
        ped.push(Pedido::Seguir(!v.seguindo));
    }
    r
}
