//! Fora da partida: botões do título e as frases da abertura.
use crate::pecas::*;
use crate::{Aberto, Painel, Pedido, Resumo, frases};
use tela::*;

impl Painel {
    pub(crate) fn botoes_do_titulo(&mut self, t: &mut Tela, vila: Option<Resumo>, ped: &mut Vec<Pedido>) {
        const X: f32 = 72.0;
        const W: f32 = 340.0;
        let mut y = t.h - 72.0;
        // De baixo para cima, para a coluna sempre assentar na mesma beira.
        let mut sobe = |h: f32| {
            y -= h;
            let r = ret(X, y, W, h);
            y -= 14.0;
            r
        };
        let (sair, opcoes) = (sobe(56.0), sobe(56.0));
        let feltro_ou = |principal| if principal { Corte::Principal } else { Corte::Feltro };
        // O botão que confirma nasce debaixo da mão: só liga com a pergunta assentada, e o clique duplo não passa por ele.
        let assentou = abre(t, "pergunta", self.nova) == 1.0;
        if let (true, Some(v)) = (self.nova, vila) {
            let frase = format!("A vila do dia {} sai de cena. Fica uma cópia dela na pasta do jogo.", v.dia);
            let linhas = t.quebrar(&corpo(20.0, TINTA), &frase, W - 48.0).len();
            let r = sobe(110.0 + 26.0 * linhas as f32);
            t.pano(r, &etiqueta());
            t.paragrafo(vec2(r.x + 24.0, r.y + 22.0), &corpo(20.0, TINTA), &frase, r.w - 48.0, 26.0);
            let miudo = |s, c| Botao { tam: 21.0, ..Botao::novo(s, c) };
            if botao(t, id("comecar outra"), ret(r.x + 22.0, r.baixo() - 70.0, 168.0, 48.0), &Botao { ligado: assentou, ..miudo("Começar outra", Corte::Principal) }) {
                self.nova = false;
                ped.push(Pedido::NovaVila);
            }
            if botao(t, id("nao comecar"), ret(r.dir() - 22.0 - 118.0, r.baixo() - 70.0, 118.0, 48.0), &miudo("Voltar", Corte::Feltro)) {
                self.nova = false;
            }
        } else if botao(t, id("nova vila"), sobe(if vila.is_some() { 56.0 } else { 72.0 }), &Botao { tam: if vila.is_some() { 24.0 } else { 30.0 }, ..Botao::novo("Nova vila", feltro_ou(vila.is_none())) }) {
            if vila.is_some() {
                self.nova = true;
            } else {
                ped.push(Pedido::NovaVila);
            }
        }
        if let Some(v) = vila {
            let sub = format!("Dia {} com {}", v.dia, frases::conta(v.moradores, "morador", "moradores"));
            // Durante a pergunta só ela tem vermelho.
            if botao(t, id("continuar"), sobe(88.0), &Botao { sub: &sub, tam: 33.0, ..Botao::novo("Continuar", feltro_ou(!self.nova)) }) {
                ped.push(Pedido::Continuar);
            }
        }
        if botao(t, id("opcoes do titulo"), opcoes, &Botao::novo("Opções", Corte::Feltro)) {
            self.abrir(Aberto::Opcoes { da_pausa: false });
        }
        if botao(t, id("sair do titulo"), sair, &Botao::novo("Sair", Corte::Feltro)) {
            ped.push(Pedido::Sair);
        }
    }
}

/// Frase da abertura numa tira de papel de molde rasgada.
pub fn legenda(t: &mut Tela, texto: &str, opaco: f32) {
    let l = cabe(t, corpo(27.0, TINTA), texto, t.w - 200.0);
    let w = t.largura(&l, texto) + 96.0;
    let r = ret((t.w - w) * 0.5, t.h - 150.0, w, 74.0);
    t.grupo(opaco, vec2(0.0, 10.0 * (1.0 - opaco)), |t| {
        t.pano(r, &Pano { sombra: 16.0, bisel: 2.0, ..papel().com(Forma::Rasgado(6.0), 4.0) });
        t.texto_em(r, &l.meio(), texto);
    });
}
