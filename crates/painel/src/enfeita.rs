//! Caixa de costura de uma casa: tinta do telhado, da parede e da porta em botões de camisa, e o que se pendura nela.
use crate::ficha::{F, moldura};
use crate::pecas::*;
use crate::{Ferramenta, Painel, Pedido, Vista};
use simula::{Adorno, Lugar, Pintura, TINTAS};
use tela::*;

/// Distância entre um botão de tinta e o outro, e entre as linhas deles.
const PASSO: f32 = 29.5;
const LINHA_DE_TINTA: f32 = 42.0;
/// Bolso de um enfeite, com a folga até o vizinho.
const BOLSO: Vec2 = vec2(92.0, 98.0);
const VAO: f32 = 8.0;

/// Os que são feitos sob medida para cada casa não têm um modelo só: no bolso vai um desenho deles.
pub(crate) fn figura(a: Adorno) -> &'static str {
    match a {
        Adorno::Lanternas => "ico_lanternas",
        Adorno::Bandeirinhas => "ico_bandeirinhas",
        Adorno::Trepadeira => "ico_trepadeira",
        _ => a.modelo(),
    }
}

impl Painel {
    /// Toma o lugar da ficha da casa. A vila continua andando e a cor muda na hora.
    pub(crate) fn enfeitar(&mut self, t: &mut Tela, v: &Vista, onde: Ret, l: &Lugar, ped: &mut Vec<Pedido>) -> Ret {
        let r = moldura(t, onde, 74.0 + 3.0 * LINHA_DE_TINTA + 2.0 * (BOLSO.y + VAO) + 126.0);
        let x = r.x + F;
        let nome = cabe(t, titulo(30.0, TINTA), l.tipo.nome(), r.w - 2.0 * F - 30.0);
        t.texto(vec2(x, r.y + 46.0), &nome, l.tipo.nome());
        let mut fala = ("Tinta é de graça.", String::new());

        for (n, parte) in Pintura::TODAS.into_iter().enumerate() {
            let y = r.y + 82.0 + n as f32 * LINHA_DE_TINTA;
            t.texto_em(ret(x, y, 0.0, 0.0), &corpo(20.0, TINTA), parte.nome());
            for (k, (tinta, hex)) in TINTAS.into_iter().enumerate() {
                let c = vec2(r.dir() - F - 12.0 - (TINTAS.len() - 1 - k) as f32 * PASSO, y);
                let i = ident(parte.nome(), k as u32);
                let q = t.toque(i, Ret::em_volta(c, PASSO, LINHA_DE_TINTA - 6.0), true);
                // A escolhida fica num aro de linha; o foco do teclado, num de fita.
                if l.cara.cores[parte as usize] == k as u8 {
                    t.liso(Ret::em_volta(c, 31.0, 31.0), 15.5, TINTA);
                    t.liso(Ret::em_volta(c, 27.0, 27.0), 13.5, LINHO);
                }
                foco(t, i, Ret::em_volta(c, 22.0, 22.0), 11.0);
                let raio = 11.0 + 1.5 * q.calor;
                if k == 0 {
                    // Sem tinta: um botão cru, com um risco de linha por cima.
                    camisa(t, c, raio, cor(0xCFC09A, 1.0));
                    t.cordao(c + vec2(-8.0, 8.0), c, c + vec2(8.0, -8.0), 2.6, BRASA_NO_CLARO);
                } else {
                    camisa(t, c, raio, cor(hex, 1.0));
                }
                if q.sobre {
                    fala = (tinta, format!("{} desta cor, de graça.", parte.nome()));
                }
                if q.clicou {
                    ped.push(Pedido::Pintar(l.id, parte, k as u8));
                }
            }
        }

        let y = r.y + 74.0 + 3.0 * LINHA_DE_TINTA;
        for (k, a) in Adorno::TODOS.into_iter().enumerate() {
            let q = ret(x + (k % 4) as f32 * (BOLSO.x + VAO), y + (k / 4) as f32 * (BOLSO.y + VAO), BOLSO.x, BOLSO.y);
            let i = ident("adorno", k as u32);
            let toque = t.toque(i, q, true);
            let (tem, q) = (l.cara.tem(a), ergue(q, &toque));
            foco(t, i, q, 9.0);
            let (pano, linha) = if tem { (MUSGO, FITA) } else { (PINHO, LINHA) };
            t.pano(q, &acende(Pano { sombra: 6.0, bisel: 3.0, ..feltro(pano).com(Forma::Caixa, 9.0).costurado(linha, 5.0, 6.0, 1.5) }, toque.calor));
            icone(t, Ret::em_volta(vec2(q.meio().x, q.y + 38.0), 60.0, 60.0), figura(a));
            let base = q.baixo() - 17.0;
            if tem {
                t.texto_em(ret(q.meio().x, base, 0.0, 0.0), &forte(17.0, GIZ).meio(), "Na casa");
            } else {
                let p = Preco::novo(t, a.custo(), 18.0, q.w - 12.0);
                p.pintar(t, vec2(q.meio().x - p.larg * 0.5, base), &v.m.estoque, [GIZ, BRASA_NO_ESCURO]);
            }
            if toque.sobre {
                fala = (a.nome(), if tem { "Clique tira, e o material volta." } else if a == Adorno::Lanternas { "Acende sozinha de noite." } else { "Quem dorme aqui acorda melhor." }.into());
            }
            if toque.clicou {
                ped.push(Pedido::Adornar(l.id, a));
            }
        }

        let (b, larg) = (ret(r.dir() - F - 110.0, r.baixo() - 64.0, 110.0, 46.0), r.w - 2.0 * F);
        let empresta = ret(x, b.y, 188.0, 46.0);
        let outras = v.m.lugares.iter().any(|q| q.tipo.casa() && q.obra >= 1.0 && q.id != l.id);
        if outras && t.em_cima(empresta) {
            fala = ("Levar esta cara", "Pinte e enfeite outras casas igual, uma por clique.".into());
        }
        let (ln, lf) = (cabe(t, forte(20.0, TINTA), fala.0, larg), cabe(t, corpo(18.0, TINTA2), &fala.1, larg));
        t.texto(vec2(x, b.y - 33.0), &ln, fala.0);
        t.texto(vec2(x, b.y - 11.0), &lf, &fala.1);
        if botao(t, id("casa enfeitada"), b, &Botao { tam: 21.0, ..Botao::novo("Pronto", Corte::Principal) }) {
            self.enfeita = None;
        }
        if outras && botao(t, id("levar esta cara"), empresta, &Botao { tam: 21.0, ..Botao::novo("Levar esta cara", Corte::Linho) }) {
            ped.push(Pedido::Arrumar(Some(Ferramenta::Vestir(l.cara))));
        }
        r
    }
}
