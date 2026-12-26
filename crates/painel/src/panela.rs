//! A panela da fogueira: os três ingredientes da vez, o que há na despensa e quem vai buscar mais na mata.
use crate::ficha::{F, moldura};
use crate::pecas::*;
use crate::{Folha, Painel, Pedido, Vista, frases};
use simula::mapa::LADOS;
use simula::sopa::{CUSTO, DA_MATA, DURA, GOROROBA, da_sopa, prova};
use simula::{Fazer, Ingrediente, Motivo, Mundo, Parte, RECEITAS, Tom};
use tela::*;

/// Figura de cada ingrediente, na ordem de `Ingrediente`.
pub const FIGURAS: [&str; 6] = ["ico_bolota", "ico_urtiga", "ico_mel", "ico_amora", "ico_pimenta", "ico_azul"];
/// Fundo de barro da panela e da despensa.
const BARRO: Cor = cor(0x4A3226, 1.0);

/// O que dizer da mistura que está na panela: o nome, se a vila já provou, ou que ninguém sabe.
fn palpite(m: &Mundo) -> String {
    let faltam = 3 - m.panela.dentro.len().min(3);
    if faltam > 0 {
        return if faltam == 3 { "Ponha três diferentes e não dá errado. Que sopa sai, só provando.".into() } else { format!("Falta pôr {}.", frases::conta(faltam as u32, "ingrediente", "ingredientes")) };
    }
    match prova(&m.panela.dentro) {
        k if k != GOROROBA && m.receitas[usize::from(k)] => format!("Vai dar {}.", da_sopa(k).0),
        _ if m.ja_deu_gororoba(&m.panela.dentro) => "Isso já deu gororoba uma vez.".into(),
        _ => "Ninguém nunca provou isso.".into(),
    }
}

impl Painel {
    /// Toma o lugar da ficha da fogueira.
    pub(crate) fn panela(&mut self, t: &mut Tela, v: &Vista, onde: Ret, ped: &mut Vec<Pedido>) -> Ret {
        let m = v.m;
        let r = moldura(t, onde, 500.0);
        let (x, larg) = (r.x + F, r.w - 2.0 * F);
        t.texto(vec2(x, r.y + 46.0), &titulo(30.0, TINTA), "Panela da vila");
        if botao(t, id("ver as receitas"), ret(r.dir() - F - 138.0, r.y + 15.0, 112.0, 40.0), &Botao { tam: 19.0, ..Botao::novo("Receitas", Corte::Linho) }) {
            self.livro(Folha::Panela);
        }
        let (lt, lb) = (corpo(19.0, TINTA), forte(19.0, TINTA));
        let estado = match (m.panela.fogo, m.sopa) {
            (Some(f), _) => format!("No fogo, {:.0}% cozida.", f.min(1.0) * 100.0),
            (_, Some((k, resta))) if m.panela.dentro.is_empty() => format!("{} por mais {}. {}", da_sopa(k).0, frases::segundos(resta), da_sopa(k).1),
            _ => palpite(m),
        };
        for (k, s) in t.quebrar(&lt, &estado, larg).iter().take(2).enumerate() {
            t.texto(vec2(x, r.y + 74.0 + k as f32 * 24.0), &lt, s);
        }
        let mut fala = String::from("Quem volta da mata traz dois na cesta.");

        // Os três lugares dentro da panela. Clicar no que está lá devolve à despensa.
        let y = r.y + 160.0;
        let cozinha = m.panela.fogo.is_some();
        t.pano(ret(x - 4.0, y - 38.0, 222.0, 76.0), &Pano { sombra: 6.0, bisel: 8.0, ..Pano::novo(cor(0x3B3F42, 1.0), Some(forja::material::Mat::Metal)).com(Forma::Caixa, 38.0) });
        for k in 0..3 {
            let c = vec2(x + 34.0 + k as f32 * 73.0, y);
            let q = m.panela.dentro.get(k).copied();
            let i = ident("na panela", k as u32);
            let toque = t.toque(i, Ret::em_volta(c, 62.0, 62.0), q.is_some() && !cozinha);
            foco(t, i, Ret::em_volta(c, 58.0, 58.0), 29.0);
            t.pano(Ret::em_volta(c, 60.0, 60.0), &Pano { sombra: 0.0, bisel: 0.0, ..feltro(BARRO).com(Forma::Redondo, 0.0).costurado(alfa(LINHA, if q.is_some() { 1.0 } else { 0.45 }), 5.0, 6.0, 1.4) });
            if let Some(q) = q {
                icone(t, Ret::em_volta(c - vec2(0.0, 3.0 * toque.calor), 44.0, 44.0), FIGURAS[q as usize]);
                if toque.sobre {
                    fala = format!("{}. Clique tira.", q.nome());
                }
            }
            if toque.clicou {
                ped.push(Pedido::TirarDaPanela(k));
            }
        }
        let b = ret(r.dir() - F - 154.0, y - 40.0, 154.0, 50.0);
        let pode = !cozinha && m.panela.dentro.len() == 3;
        if botao(t, id("mexer"), b, &Botao { ligado: pode, tam: 22.0, ..Botao::novo(if cozinha { "Cozinhando" } else { "Mexer" }, Corte::Principal) }) {
            ped.push(Pedido::Mexer);
        }
        let p = Preco::novo(t, CUSTO, 20.0, b.w);
        p.pintar(t, vec2(b.meio().x - p.larg * 0.5, b.baixo() + 21.0), &m.estoque, [TINTA, BRASA_NO_CLARO]);

        // A despensa.
        let y = r.y + 228.0;
        t.texto(vec2(x, y), &lb, "Na despensa");
        for (k, q) in Ingrediente::TODOS.into_iter().enumerate() {
            let (n, c) = (m.despensa[k], vec2(x + 30.0 + k as f32 * 66.4, y + 42.0));
            // Com dois na panela, o terceiro que já estragou esta mistura fica apagado. Ainda dá para pôr: teimosia é direito.
            let ruim = n > 0 && matches!(m.panela.dentro[..], [a, b] if m.ja_deu_gororoba(&[a, b, q]));
            let i = ident("despensa", k as u32);
            let toque = t.toque(i, Ret::em_volta(c, 62.0, 60.0), n > 0 && !cozinha && m.panela.dentro.len() < 3);
            let o = ergue(Ret::em_volta(c, 58.0, 58.0), &toque);
            foco(t, i, o, 29.0);
            t.pano(o, &acende(Pano { sombra: if n > 0 { 6.0 } else { 0.0 }, bisel: 3.0, ..feltro(if n > 0 { BARRO } else { cor(0x8F8672, 1.0) }).com(Forma::Redondo, 0.0).costurado(alfa(LINHA, if n > 0 { 1.0 } else { 0.5 }), 5.0, 6.0, 1.4) }, toque.calor));
            t.grupo(if n > 0 && !ruim { 1.0 } else { 0.35 }, Vec2::ZERO, |t| icone(t, Ret::em_volta(o.meio(), 42.0, 42.0), FIGURAS[k]));
            if n > 0 {
                let l = forte(18.0, TINTA).meio();
                let conta = Ret::em_volta(o.meio() + vec2(20.0, 20.0), (t.largura(&l, &n.to_string()) + 12.0).max(24.0), 23.0);
                t.pano(conta, &Pano { sombra: 2.0, bisel: 2.0, ..linho().com(Forma::Caixa, 6.0) });
                t.texto_em(conta, &l, &n.to_string());
            }
            if t.em_cima(o) {
                fala = if ruim { format!("{} com esses dois já deu gororoba.", q.nome()) } else { format!("{}: {}.", q.nome(), q.gosto()) };
            }
            if toque.clicou {
                ped.push(Pedido::PorNaPanela(q));
            }
        }

        // Os quatro lados da mata, com o que cada um dá.
        let y = r.y + 326.0;
        let fora = m.gnomos.iter().filter(|g| matches!(g.fazer, Fazer::Buscar(_) | Fazer::Andar(Motivo::Mata(_)))).count();
        t.texto(vec2(x, y), &lb, "Mandar alguém à mata");
        if fora > 0 {
            t.texto(vec2(r.dir() - F, y), &corpo(18.0, TINTA2).dir(), &format!("{fora} de 3 lá"));
        }
        let ligado = m.parte != Parte::Noite && fora < 3;
        for (k, (lado, _)) in LADOS.into_iter().enumerate() {
            let q = ret(x + (k % 2) as f32 * (larg * 0.5 + 4.0), y + 12.0 + (k / 2) as f32 * 58.0, larg * 0.5 - 4.0, 50.0);
            let nome: String = lado.chars().next().into_iter().flat_map(char::to_uppercase).chain(lado.chars().skip(1)).collect();
            let i = ident("lado da mata", k as u32);
            let toque = t.toque(i, q, ligado);
            let o = ergue(q, &toque);
            foco(t, i, o, 6.0);
            let pano = if ligado { Pano { sombra: 8.0, ..feltro(PINHO).com(Forma::Picote(4.0, 9.0), 4.0).costurado(LINHA, 8.0, 7.0, 1.6) } } else { Pano { cor: misto(LINHO, cor(0x8D8B78, 1.0), 0.26), sombra: 0.0, bisel: 0.0, ..linho().com(Forma::Picote(4.0, 9.0), 4.0) } };
            t.pano(o, &acende(pano, toque.calor));
            t.texto_em(ret(o.x + 20.0, o.y, 0.0, o.h), &titulo(21.0, if ligado { GIZ } else { TINTA2 }), &nome);
            let (comum, raro) = DA_MATA[k];
            for (d, g, forca) in [(78.0, comum, 1.0), (40.0, raro, 0.55)] {
                t.grupo(forca, Vec2::ZERO, |t| icone(t, Ret::em_volta(vec2(o.dir() - d + 8.0, o.meio().y), 32.0, 32.0), FIGURAS[g as usize]));
            }
            if t.em_cima(o) {
                fala = match m.parte {
                    Parte::Noite => "De noite ninguém entra na mata.".into(),
                    _ => format!("Dá {} e, com sorte, {}.", comum.nome().to_lowercase(), raro.nome().to_lowercase()),
                };
            }
            if toque.clicou {
                ped.push(Pedido::Buscar(k));
            }
        }
        let l = cabe(t, corpo(19.0, TINTA2), &fala, larg);
        t.texto(vec2(x, r.baixo() - 26.0), &l, &fala);
        r
    }

    /// Cartão da sopa que está valendo, na coluna da direita. Devolve a altura.
    pub(crate) fn sopa_da_vez(&mut self, t: &mut Tela, p: Vec2, w: f32, (k, resta): (u8, f32)) -> f32 {
        let (nome, linha, boa) = da_sopa(k);
        let l = corpo(18.0, TINTA);
        let frase = t.quebrar(&l, linha, w - 84.0);
        let r = ret(p.x, p.y, w, 56.0 + frase.len() as f32 * 22.0);
        t.pano(r, &Pano { sombra: 10.0, ..linho().com(Forma::Caixa, 6.0).costurado(if boa { BARRA } else { BRASA }, 6.0, 7.0, 1.6) });
        icone(t, ret(r.x + 14.0, r.meio().y - 25.0, 50.0, 50.0), "ico_panela");
        let x = r.x + 74.0;
        t.texto(vec2(x, r.y + 27.0), &forte(19.0, TINTA), nome);
        for (k, s) in frase.iter().enumerate() {
            t.texto(vec2(x, r.y + 49.0 + k as f32 * 22.0), &l, s);
        }
        t.fio(ret(x, r.baixo() - 17.0, r.dir() - x - 18.0, 7.0), (resta / DURA).clamp(0.0, 1.0), VERMELHA, alfa(TINTA2, 0.45));
        t.tapar(r);
        r.h
    }

    /// Chegou um ingrediente.
    pub(crate) fn colheu(&mut self, q: Ingrediente) {
        self.avisar(&format!("Chegou da mata: {}.", q.nome().to_lowercase()), Tom::Bom);
    }
}

/// Folha do caderno com as sopas: as provadas, com o que levam e o que fazem; das outras, só o gosto. Devolve a que o
/// jogador mandou pôr na panela.
pub(crate) fn receitas(t: &mut Tela, m: &Mundo, paginas: [Ret; 2]) -> Option<usize> {
    let mut escolhida = None;
    let sabidas = m.receitas.iter().filter(|r| **r).count();
    let [e, d] = paginas;
    icone(t, ret(e.x - 4.0, e.y - 8.0, 44.0, 44.0), "ico_panela");
    t.texto(vec2(e.x + 48.0, e.y + 26.0), &titulo(30.0, TINTA), "Sopas");
    t.texto(vec2(e.dir(), e.y + 26.0), &corpo(19.0, TINTA2).dir(), &format!("{sabidas} de {}", RECEITAS.len()));
    t.texto(vec2(d.x, d.y + 26.0), &corpo(20.0, TINTA), if sabidas > 0 { "Clique numa sopa e ela vai inteira para a panela." } else { "Dois fazem a sopa. O terceiro é tempero." });
    let metade = RECEITAS.len().div_ceil(2);
    let passo = (e.h - 58.0) / metade as f32;
    for (k, q) in RECEITAS.iter().enumerate() {
        let c = paginas[k / metade];
        let r = ret(c.x, c.y + 58.0 + (k % metade) as f32 * passo, c.w, passo);
        let sabe = m.receitas[k];
        let i = ident("receita", k as u32);
        let toque = t.toque(i, ret(r.x, r.y, r.w, r.h - 8.0), sabe && m.panela.fogo.is_none());
        if t.em_foco(i) {
            t.liso(ret(r.x - 8.0, r.y - 2.0, r.w + 16.0, r.h - 6.0), 8.0, FITA);
        }
        // Como na lista de moradores: debaixo da mão a costura aparece em volta.
        t.pano(ret(r.x - 8.0, r.y - 2.0, r.w + 16.0, r.h - 6.0), &Pano { sombra: 0.0, bisel: 0.0, raio: 8.0, ..Pano::novo(NADA, None) }.costurado(alfa(TINTA, toque.calor), 4.0, 8.0, 2.4));
        if toque.clicou {
            escolhida = Some(k);
        }
        for (n, g) in [q.par.0, q.par.1].into_iter().enumerate() {
            let o = Ret::em_volta(vec2(r.x + 26.0 + n as f32 * 44.0, r.y + 32.0 + n as f32 * 12.0), 50.0, 50.0);
            t.pano(o, &Pano { sombra: 5.0, ..feltro(if sabe { BARRO } else { cor(0x9FA59C, 1.0) }).com(Forma::Redondo, 0.0).costurado(LINHA, 4.5, 6.0, 1.4) });
            if sabe {
                icone(t, Ret::em_volta(o.meio(), 36.0, 36.0), FIGURAS[g as usize]);
            } else {
                t.texto_em(o, &titulo(26.0, TINTA).meio(), "?");
            }
        }
        let x = r.x + 114.0;
        let (nome, frase, tinta) = if sabe { (q.nome, q.linha.to_string(), TINTA) } else { ("Sopa por inventar", format!("Leva algo {} e algo {}.", q.par.0.gosto(), q.par.1.gosto()), TINTA2) };
        t.texto(vec2(x, r.y + 24.0), &titulo(24.0, tinta), nome);
        t.paragrafo(vec2(x, r.y + 31.0), &corpo(19.0, tinta), &frase, r.dir() - x, 24.0);
    }
    escolhida
}

#[cfg(test)]
mod testes {
    use super::*;
    use simula::Moldes;

    /// A panela lembra do que já deu errado e para de dizer que ninguém provou.
    #[test]
    fn palpite_nao_esquece_a_gororoba() {
        let mut m = Mundo::novo(1, Moldes::de_teste());
        assert!(palpite(&m).starts_with("Ponha três diferentes"));
        let ruim = [Ingrediente::TODOS[0]; 3];
        m.panela.dentro = ruim.to_vec();
        assert_eq!(palpite(&m), "Ninguém nunca provou isso.");
        m.gororobas |= 1 << 1;
        assert_eq!(palpite(&m), "Isso já deu gororoba uma vez.");
    }
}
