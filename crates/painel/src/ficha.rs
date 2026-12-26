//! Etiqueta de linho com quem (ou o que) o jogador escolheu.
use crate::pecas::*;
use crate::{Alvo, Painel, Pedido, Vista, frases};
use simula::{Coisa, Gnomo, Lugar, Tipo};
use tela::*;

/// Folga de dentro da etiqueta.
pub(crate) const F: f32 = 24.0;
/// Onde começa o texto ao lado da foto.
const AO_LADO: f32 = 146.0;

fn miudo(rotulo: &str, corte: Corte) -> Botao<'_> {
    Botao { tam: 21.0, ..Botao::novo(rotulo, corte) }
}

/// O serviço de martelo que se pode mandar fazer num lugar.
struct Servico {
    frase: String,
    /// O que muda no próximo nível, em lugar da frase: nome, quanto é e quanto passa a ser.
    muda: Vec<(&'static str, String, String)>,
    custo: [u32; 5],
    /// Nome do botão e se ele atende. Sem botão, a frase diz por quê.
    botao: Option<(&'static str, bool)>,
}

/// Consertar o que quebrou ou passar para o próximo nível, se há um e a mão está livre para isso.
fn servico(v: &Vista, l: &Lugar) -> Option<Servico> {
    let m = v.m;
    if l.quebrado() && l.conserto.is_none() {
        let frase = if m.falta_do_conserto(l).is_empty() { "Com material novo fica bom logo." } else { "Falta material: vai no barbante, em dobro de tempo." };
        return Some(Servico { frase: frase.into(), muda: vec![], custo: m.custo_do_conserto(l), botao: Some(("Consertar", true)) });
    }
    let n = l.tipo.nivel(l.nivel + 1).filter(|_| l.pronto() && l.em_obra().is_none())?;
    if m.dia < n.dia {
        return Some(Servico { frase: format!("Dá para melhorar a partir do dia {}.", n.dia), muda: vec![], custo: [0; 5], botao: None });
    }
    let pode = n.custo.iter().zip(&m.estoque).all(|(c, tem)| c <= tem);
    Some(Servico { frase: String::new(), muda: frases::melhoria(l), custo: n.custo, botao: Some(("Melhorar", pode)) })
}

/// Enquanto o canto tira do que o lugar rende, o botão que resolve isso fica aceso.
fn corte_de_mudar(ganha: &[(String, bool)]) -> Corte {
    if ganha.iter().all(|g| g.1) { Corte::Linho } else { Corte::Principal }
}

/// Numa linha só, como está, uma setinha e como fica.
fn antes_e_depois(t: &mut Tela, mut p: Vec2, muda: &[(&str, String, String)]) {
    for (nome, antes, depois) in muda {
        p.x += t.texto(p, &corpo(19.0, TINTA2), &format!("{nome}  {antes}")) + 18.0;
        let c = p - vec2(0.0, 6.5);
        t.cordao(c - vec2(9.0, 0.0), c, c + vec2(9.0, 0.0), 2.6, MUSGO);
        for y in [-5.5, 5.5] {
            t.cordao(c + vec2(3.5, y), c + vec2(6.0, y * 0.5), c + vec2(9.0, 0.0), 2.6, MUSGO);
        }
        p.x += 17.0;
        p.x += t.texto(p, &forte(21.0, MUSGO), depois) + 22.0;
    }
}

impl Painel {
    /// Pinta encostado na base de `onde` e devolve a altura usada.
    pub(crate) fn ficha(&mut self, t: &mut Tela, v: &Vista, onde: Ret, quem: Alvo, ped: &mut Vec<Pedido>) -> f32 {
        self.enfeita = self.enfeita.filter(|id| quem == Alvo::Lugar(*id));
        let bicho = |t: &mut Tela, figura: String, nome: &str, frase: &str| {
            let lt = corpo(20.0, TINTA);
            let frase = t.quebrar(&lt, frase, onde.w - AO_LADO - F);
            let r = moldura(t, onde, (82.0 + frase.len() as f32 * 26.0).max(132.0));
            presa(t, r, |t, q| foto(t, q, 0.04, &figura, ret(0.0, 0.0, 1.0, 1.0), ANIL, NADA));
            t.texto(vec2(r.x + AO_LADO, r.y + 50.0), &titulo(30.0, TINTA), nome);
            for (k, s) in frase.iter().enumerate() {
                t.texto(vec2(r.x + AO_LADO, r.y + 80.0 + k as f32 * 26.0), &lt, s);
            }
            r
        };
        let r = match quem {
            Alvo::Gnomo(id) => v.m.gnomo(id).map(|g| gnomo(t, v, onde, g, ped)),
            Alvo::Lugar(id) => v.m.lugar(id).map(|l| match l.tipo {
                Tipo::Fogueira => self.panela(t, v, onde, ped),
                _ if self.enfeita == Some(id) => self.enfeitar(t, v, onde, l, ped),
                _ => self.lugar(t, v, onde, l, ped),
            }),
            Alvo::Ladrao(id) => v.m.ladroes.iter().find(|l| l.id == id).map(|l| bicho(t, format!("meia_{:?}", l.meia), l.meia.nome(), frases::ladrao(l))),
            Alvo::Inseto(id) => v.m.insetos.iter().find(|i| i.id == id).map(|i| bicho(t, format!("praga_{:?}", i.praga), i.praga.nome(), frases::inseto(i))),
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
        let anda = v.m.se_muda(Coisa::Lugar(l.id)) && l.obra >= 1.0;
        let veste = l.tipo.casa() && l.obra >= 1.0;
        let (lt, la, lb) = (corpo(20.0, TINTA), corpo(19.0, TINTA2), forte(18.0, MUSGO));
        let figura = format!("obra_{:?}", l.tipo);
        let x = if t.tem_figura(&figura) { AO_LADO } else { F };
        let larg = onde.w - x - F;
        let (a, b) = (t.quebrar(&lt, &frases::estado(v.m, l), larg), t.quebrar(&la, frases::uso(v.m, l), larg));
        // O que ele ganha e perde por estar onde está.
        let ganha: Vec<(String, bool)> = v.m.bonus(l.tipo, l.p, Some(l.id)).iter().map(|b| (frases::bonus(l.tipo, b), b.quanto > 0.0)).collect();
        let texto = (62.0 + a.len() as f32 * 26.0 + b.len() as f32 * 25.0 + ganha.len() as f32 * 24.0).max(if x > F { 116.0 } else { 0.0 });
        let pergunta = meu && self.pergunta == Some(l.id);
        let servico = servico(v, l);
        let do_servico = servico.as_ref().map_or(0.0, |s| if s.botao.is_some() { 94.0 } else { 34.0 });
        let r = moldura(t, onde, texto + do_servico + if meu || anda || veste { 74.0 } else { 18.0 } + if pergunta { 28.0 } else { 0.0 });
        if x > F {
            presa(t, r, |t, q| foto(t, q, 0.03, &figura, ret(0.0, 0.0, 1.0, 1.0), cor(0x8C9AB0, 1.0), NADA));
            let nivel = frases::nivel(l);
            if !nivel.is_empty() {
                selo(t, vec2(r.x + 26.0, r.y + 82.0), &nivel, MUSGO);
            }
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
        for (s, bom) in &ganha {
            let letra = cabe(t, if *bom { lb } else { lb.com_cor(BRASA_NO_CLARO) }, s, larg);
            t.texto(vec2(r.x + x, y), &letra, s);
            y += 24.0;
        }
        if let Some(s) = servico {
            let (y, quebrou) = (r.y + texto, l.quebrado());
            t.fio(ret(r.x + F, y + 2.0, r.w - 2.0 * F, 3.0), 0.0, NADA, alfa(TINTA2, 0.45));
            let letra = cabe(t, lt, &s.frase, r.w - 2.0 * F);
            t.texto(vec2(r.x + F, y + 28.0), &letra, &s.frase);
            antes_e_depois(t, vec2(r.x + F, y + 29.0), &s.muda);
            if let Some((rotulo, pode)) = s.botao {
                let b = ret(r.dir() - F - 146.0, y + 40.0, 146.0, 48.0);
                Preco::novo(t, s.custo, 23.0, b.x - r.x - F - 12.0).pintar(t, vec2(r.x + F, b.meio().y), &v.m.estoque, [TINTA, BRASA_NO_CLARO]);
                if botao(t, id("mandar fazer"), b, &Botao { ligado: pode, ..miudo(rotulo, Corte::Principal) }) {
                    ped.push(if quebrou { Pedido::Consertar(l.id) } else { Pedido::Melhorar(l.id) });
                }
                // Com a mão no botão, a vila mostra como o lugar vai ficar.
                self.sonho = (!quebrou && t.em_cima(b)).then_some(l.id);
            }
        }
        let y = r.baixo() - 66.0;
        if pergunta {
            t.texto(vec2(r.dir() - F, y - 14.0), &corpo(20.0, TINTA).dir(), frases::devolve(l));
            if botao(t, id("nao desmontar"), ret(r.dir() - F - 110.0, y, 110.0, 48.0), &miudo("Voltar", Corte::Feltro)) {
                self.pergunta = None;
            }
            if botao(t, id("desmontar"), ret(r.dir() - F - 266.0, y, 146.0, 48.0), &miudo("Desmontar", Corte::Principal)) {
                self.pergunta = None;
                ped.push(Pedido::Desmontar(l.id));
            }
        } else {
            let mut x = r.dir() - F;
            if meu {
                x -= 146.0;
                if botao(t, id("quer desmontar"), ret(x, y, 146.0, 48.0), &miudo("Desmontar", Corte::Feltro)) {
                    self.pergunta = Some(l.id);
                }
                x -= 9.0;
            }
            if anda {
                x -= 112.0;
                if botao(t, id("mudar de lugar"), ret(x, y, 112.0, 48.0), &miudo("Mudar", corte_de_mudar(&ganha))) {
                    ped.push(Pedido::Mudar(l.id));
                }
                x -= 9.0;
            }
            if veste && botao(t, id("enfeitar"), ret(x - 116.0, y, 116.0, 48.0), &miudo("Enfeitar", Corte::Linho)) {
                self.enfeita = Some(l.id);
            }
        }
        r
    }
}

pub(crate) fn moldura(t: &mut Tela, onde: Ret, h: f32) -> Ret {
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

#[cfg(test)]
mod testes {
    use super::*;
    use simula::{Moldes, Mundo};

    #[test]
    fn mudar_se_acende_quando_o_canto_e_ruim() {
        let m = Mundo::novo(7, Moldes::de_teste());
        let corte = |t: Tipo, p: Vec2| corte_de_mudar(&m.bonus(t, p, None).iter().map(|b| (frases::bonus(t, b), b.quanto > 0.0)).collect::<Vec<_>>());
        // Do lado do fogo a lata resseca; longe dele, não.
        assert!(corte(Tipo::Canteiro, vec2(3.0, 3.0)) == Corte::Principal && corte(Tipo::Canteiro, vec2(9.0, 9.0)) == Corte::Linho);
    }
}
