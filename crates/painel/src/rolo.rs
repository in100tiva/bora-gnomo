//! Rolo de costura com um bolso para cada coisa que dá para erguer, em duas abas: as obras e o que só enfeita.
use crate::pecas::*;
use crate::{Painel, Pedido, Vista, frases};
use simula::{ENFEITES, Ficha, Mundo, OBRAS, Tipo};
use som::Efeito;
use tela::*;

const COL: usize = 8;
/// Folga entre bolsos, das bordas e altura da linha de explicação.
const VAO: f32 = 12.0;
const BORDA: f32 = 30.0;
const PE: f32 = 62.0;

enum Bolso {
    /// O que escrever no lugar do preço.
    Trancado(String),
    Completo,
    /// O que falta para pagar, em palavras.
    Caro(String),
    Livre,
}

fn bolso(m: &Mundo, f: &Ficha) -> Bolso {
    if !m.liberado(f.tipo) {
        return Bolso::Trancado(match f.dia {
            _ if f.tipo == Tipo::Boneco => "Quando nevar".into(),
            0 => "Vem da mata".into(),
            dia => format!("Dia {dia}"),
        });
    }
    if m.restam(f.tipo) == 0 {
        return Bolso::Completo;
    }
    let falta = frases::falta(&m.custo(f.tipo), &m.estoque);
    if falta.is_empty() { Bolso::Livre } else { Bolso::Caro(falta) }
}

/// O que dá para erguer agora, um bit por obra.
pub fn livres(m: &Mundo) -> u64 {
    OBRAS.iter().filter(|f| matches!(bolso(m, f), Bolso::Livre)).map(|f| 1u64 << f.tipo as u32).sum()
}

/// Os bolsos seguem o dia em que cada coisa aparece; o que só vem da mata fica no fim.
fn em_ordem(fichas: &[Ficha]) -> Vec<Ficha> {
    let mut v = fichas.to_vec();
    v.sort_by_key(|f| (f.dia == 0, f.dia));
    v
}

/// O que o rolo diz antes de a mão escolher um bolso: com nada ao alcance, qual é a obra mais perto, que fica
/// acesa, e o que falta para ela.
fn abertura(m: &Mundo, fichas: &[Ficha]) -> (Option<Tipo>, (String, String)) {
    let falta = |f: &Ficha| m.custo(f.tipo).iter().zip(&m.estoque).map(|(c, tem)| c.saturating_sub(*tem)).sum::<u32>();
    let caro = fichas.iter().filter_map(|f| if let Bolso::Caro(s) = bolso(m, f) { Some((falta(f), f, s)) } else { None }).min_by_key(|c| c.0);
    match caro {
        Some((_, f, s)) if !fichas.iter().any(|f| matches!(bolso(m, f), Bolso::Livre)) => (Some(f.tipo), (f.tipo.nome().into(), format!("É o mais perto de sair do bolso. {s}."))),
        _ => (None, ("O que vai ser?".into(), "Escolha um bolso e depois clique no chão.".into())),
    }
}

impl Painel {
    pub(crate) fn pintar_rolo(&mut self, t: &mut Tela, v: &Vista, ped: &mut Vec<Pedido>) {
        let f = t.mola(id("rolo"), f32::from(u8::from(self.rolo)), 15.0);
        if self.rolo {
            self.vistas |= livres(v.m);
        }
        if f < 0.01 {
            return;
        }
        let w = (t.w - 60.0).min(1540.0);
        let larg = (w - 2.0 * BORDA - (COL - 1) as f32 * VAO) / COL as f32;
        // Bolso estreito quebra o nome em duas linhas e cresce para baixo.
        let alto = if larg < 164.0 { 182.0 } else { 160.0 };
        let h = BORDA + 2.0 * alto + VAO + PE;
        let r = ret((t.w - w) * 0.5 - 14.0, t.h - 16.0 - h, w, h);
        t.tapar(r);

        // Só aparece o que já desenrolou.
        let aberto = r.w * f;
        t.recortado(ret(r.x - 40.0, r.y - 60.0, aberto + 40.0, h + 120.0), |t| {
            self.abas(t, v, r);
            t.pano(r, &Pano { sombra: 20.0, ladrilho: 260.0, ..feltro(PINHO).com(Forma::Caixa, 12.0).costurado(LINHA, 9.0, 11.0, 2.4) });
            let fichas = em_ordem(if self.enfeites { &ENFEITES } else { &OBRAS });
            let onde = |k: usize| ret(r.x + BORDA + (k % COL) as f32 * (larg + VAO), r.y + BORDA + (k / COL) as f32 * (alto + VAO), larg, alto);
            let (perto, mut fala) = abertura(v.m, &fichas);
            let escolheu = (0..fichas.len()).any(|k| t.em_cima(onde(k)));
            for (k, ficha) in fichas.iter().enumerate() {
                self.bolso(t, v, ficha, onde(k), perto == Some(ficha.tipo) && !escolheu, &mut fala, ped);
            }
            // A explicação fica embaixo dos bolsos: em cima, a luva que aponta para um deles a taparia.
            let (x, y) = (r.x + BORDA + 6.0, r.baixo() - 27.0);
            let wn = t.texto(vec2(x, y), &titulo(27.0, GIZ), &fala.0);
            let l = cabe(t, corpo(20.0, GIZ), &fala.1, r.w - 2.0 * BORDA - wn - 30.0);
            t.texto(vec2(x + wn + 18.0, y - 1.0), &l, &fala.1);
            if fechar(t, id("enrolar"), vec2(r.dir() - 46.0, r.y + 6.0)) {
                self.rolo();
            }
        });
        // O pedaço que ainda está enrolado, com as voltas do feltro à mostra e o cadarço.
        let c = ret(r.x + aberto - 18.0, r.y - 2.0, 50.0, h + 9.0);
        t.pano(c, &Pano { bisel: 22.0, sombra: 14.0, ladrilho: 260.0, ..feltro(ROLO).com(Forma::Caixa, 14.0) });
        espiral(t, vec2(c.meio().x, c.y + 3.0), vec2(c.w * 0.5, 13.0));
        for y in [0.28, 0.76] {
            t.pano(ret(c.x - 2.0, c.y + c.h * y - 9.0, c.w + 4.0, 18.0), &Pano { bisel: 6.0, sombra: 4.0, raio: 4.0, ..linho().costurado(BARRA, 4.0, 5.0, 1.2) });
        }
    }

    /// As duas abas, costuradas atrás da borda de cima. A que guarda o que a vila pediu avisa, se não for a aberta.
    fn abas(&mut self, t: &mut Tela, v: &Vista, r: Ret) {
        let mut x = r.x + 30.0;
        for (enfeites, nome, fichas) in [(false, "Obras", &OBRAS[..]), (true, "Enfeites", &ENFEITES[..])] {
            let larg = t.largura(&titulo(23.0, GIZ), nome) + 46.0;
            let aqui = enfeites == self.enfeites;
            let i = ident("aba do rolo", u32::from(enfeites));
            let q = t.toque(i, ret(x, r.y - 46.0, larg, 46.0), self.rolo);
            let sobe = if aqui { 50.0 } else { 40.0 + 4.0 * q.calor };
            t.tapar(ret(x, r.y - sobe, larg, sobe));
            foco(t, i, ret(x, r.y - sobe, larg, sobe), 4.0);
            let (p, tinta) = if aqui { (linho().costurado(BARRA, 6.0, 7.0, 1.6), TINTA) } else { (acende(feltro(ROLO).costurado(LINHA, 6.0, 7.0, 1.5), q.calor), GIZ) };
            t.pano(ret(x, r.y - sobe, larg, sobe + 20.0), &Pano { raio: 4.0, sombra: 8.0, ..p });
            t.texto_em(ret(x, r.y - sobe, larg, sobe - 2.0), &titulo(23.0, tinta).meio(), nome);
            if !aqui && v.m.desejo_obra().is_some_and(|q| fichas.iter().any(|f| f.tipo == q)) {
                papelao(t, vec2(x + larg - 22.0, r.y - sobe - 6.0), "A vila pede");
            }
            if q.clicou && !aqui {
                self.enfeites = enfeites;
                self.sons.push(Efeito::VirarPagina);
            }
            x += larg + 8.0;
        }
    }

    /// `perto` acende o bolso como se a mão estivesse nele: é o que o pé do rolo cita antes de ela escolher.
    #[allow(clippy::too_many_arguments)]
    fn bolso(&mut self, t: &mut Tela, v: &Vista, f: &Ficha, q: Ret, perto: bool, fala: &mut (String, String), ped: &mut Vec<Pedido>) {
        let como = bolso(v.m, f);
        let i = ident("bolso", f.tipo as u32);
        // Enrolando de volta, já não atende.
        let tq = t.toque(i, q, self.rolo);
        let trancado = matches!(como, Bolso::Trancado(_));
        let calor = if trancado { 0.0 } else { t.mola(ident("perto", f.tipo as u32), f32::from(u8::from(perto)), 16.0).max(tq.calor) };
        foco(t, i, q, 9.0);
        t.pano(q, &Pano { sombra: 0.0, bisel: 0.0, relevo: 0.6, ..feltro(cor(0x1D2B24, 1.0)).com(Forma::Caixa, 9.0) });

        // Cheio só o que dá para erguer agora: caro desbota até a mão chegar, completo quase some e o trancado é
        // só um vulto.
        let (pano, forca) = match como {
            Bolso::Livre => (0x2F6049, 1.0),
            Bolso::Caro(_) => (0x2A4338, 0.6 + 0.4 * calor),
            Bolso::Completo => (0x38443E, 0.45),
            Bolso::Trancado(_) => (0x33443B, 0.40),
        };

        // A peça sobe do bolso debaixo da mão.
        let foto = format!("obra_{:?}", f.tipo);
        let lado = (q.h * 0.62).min(q.w * 0.72);
        let onde = ret(q.meio().x - lado * 0.5, q.y - 4.0 - 9.0 * calor, lado, lado);
        if trancado && t.tem_figura(&foto) {
            t.figura_tingida(onde, &foto, [1.0; 4], 0.0, cor(0x34443B, 1.0));
        } else {
            t.grupo(forca, Vec2::ZERO, |t| icone(t, onde, &foto));
        }
        if trancado {
            t.grupo(0.45, Vec2::ZERO, |t| icone(t, ret(q.dir() - 33.0, q.y + 8.0, 24.0, 24.0), "ico_cadeado"));
        }
        if v.m.desejo_obra() == Some(f.tipo) {
            papelao(t, vec2(q.x - 7.0, q.y - 7.0), "A vila pede");
        }

        // Frente do bolso, com o nome e o preço.
        let boca = q.y + lado - 14.0;
        let frente = ret(q.x, boca, q.w, q.baixo() - boca);
        t.pano(frente, &acende(Pano { sombra: 5.0, bisel: 3.0, ..feltro(cor(pano, 1.0)).com(Forma::Caixa, 9.0).costurado(alfa(LINHA, forca), 5.0, 6.0, 1.4) }, calor));
        let ln = corpo(18.0, if matches!(como, Bolso::Trancado(_) | Bolso::Completo) { GIZ2 } else { GIZ }).meio();
        let linhas = t.quebrar(&ln, f.tipo.nome(), q.w - 16.0);
        let c = frente.meio().x;
        let base = frente.baixo() - 25.0;
        let topo = frente.y + 5.0 + (base - 13.0 - frente.y - linhas.len() as f32 * 20.0) * 0.5;
        for (k, s) in linhas.iter().enumerate() {
            t.texto(vec2(c, topo + 15.0 + k as f32 * 20.0), &ln, s);
        }
        match &como {
            Bolso::Trancado(s) => {
                t.texto_em(ret(c, base, 0.0, 0.0), &forte(18.0, GIZ2).meio(), s);
            }
            Bolso::Completo => {
                let s = if f.max == 1 { "Já tem" } else if f.tipo.dela() { "Já tem todas" } else { "Já tem todos" };
                t.texto_em(ret(c, base, 0.0, 0.0), &forte(18.0, GIZ2).meio(), s);
            }
            _ if v.m.custo(f.tipo) == [0; 5] => {
                t.texto_em(ret(c, base, 0.0, 0.0), &forte(18.0, GIZ).meio(), "De graça");
            }
            _ => {
                let p = Preco::novo(t, v.m.custo(f.tipo), 20.0, q.w - 26.0);
                p.pintar(t, vec2(c - p.larg * 0.5, base), &v.m.estoque, [GIZ, BRASA_NO_ESCURO]);
            }
        }

        if tq.sobre {
            let resta = v.m.restam(f.tipo);
            let um = if f.tipo.dela() { "uma" } else { "um" };
            let mais = if resta < f.max { "mais " } else { "" };
            let fim = match &como {
                Bolso::Trancado(_) if f.tipo == Tipo::Boneco => "Espere nevar.".into(),
                Bolso::Trancado(_) if f.dia == 0 => "Um andarilho ainda há de trazer.".into(),
                Bolso::Trancado(_) => format!("Só a partir do dia {}.", f.dia),
                Bolso::Completo => format!("Não cabe mais nenh{um} na vila."),
                Bolso::Caro(falta) => format!("{falta}."),
                Bolso::Livre if resta == 1 => format!("Cabe só {mais}{um}."),
                Bolso::Livre => format!("Cabem {mais}{resta}."),
            };
            *fala = (f.tipo.nome().into(), format!("{} {fim}", f.linha));
        }
        if tq.clicou {
            if matches!(como, Bolso::Livre) {
                self.rolo = false;
                ped.push(Pedido::Obra(Some(f.tipo)));
            } else {
                self.sons.push(Efeito::Erro);
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use simula::Moldes;

    #[test]
    fn bolso_diz_o_motivo_certo() {
        let mut m = Mundo::novo(1, Moldes::de_teste());
        let como = |m: &Mundo, t: Tipo| bolso(m, t.ficha().unwrap());
        m.estoque = [2, 9, 0, 0, 0];
        assert!(matches!(como(&m, Tipo::Lampiao), Bolso::Caro(s) if s == "Faltam 3 de lenha e 2 de tralha"));
        m.estoque = [4, 9, 9, 0, 0];
        assert!(matches!(como(&m, Tipo::Lampiao), Bolso::Caro(s) if s == "Falta 1 de lenha"));
        assert!(matches!(como(&m, Tipo::Mirante), Bolso::Trancado(s) if s == "Dia 6"));
        assert!(matches!(como(&m, Tipo::Bola), Bolso::Trancado(s) if s == "Vem da mata"));
        m.achados.push(Tipo::Bola);
        m.estoque = [999; 5];
        assert!(matches!(como(&m, Tipo::Bola), Bolso::Livre));
        m.lugares.push(simula::Lugar::novo(900, Tipo::Bola, Vec2::ZERO, 0.0));
        assert!(matches!(como(&m, Tipo::Bola), Bolso::Completo));
    }

    #[test]
    fn rolo_abre_no_que_da_ou_no_que_falta_menos() {
        let v = em_ordem(&OBRAS);
        let dias: Vec<u32> = v.iter().map(|f| if f.dia == 0 { 99 } else { f.dia }).collect();
        assert!(dias.is_sorted() && dias.last() == Some(&99), "{dias:?}");
        let mut m = Mundo::novo(1, Moldes::de_teste());
        m.estoque = [0; 5];
        assert_eq!(abertura(&m, &v), (Some(Tipo::Lampiao), ("Lampião".into(), "É o mais perto de sair do bolso. Faltam 5 de lenha e 2 de tralha.".into())));
        assert_eq!(livres(&m), 0);
        m.estoque = [5, 0, 2, 0, 0];
        let (perto, fala) = abertura(&m, &v);
        assert!(perto.is_none() && fala.0 == "O que vai ser?");
        assert_eq!(livres(&m), 1 << Tipo::Lampiao as u32);
        // Cada aba fala do que está nela: com obra ao alcance e nada para enfeitar, a dos enfeites diz o que falta.
        m.estoque = [0, 0, 0, 0, 0];
        assert!(abertura(&m, &em_ordem(&ENFEITES)).0.is_some());
    }

    /// Tudo o que se ergue cabe nos bolsos, e nenhum enfeite ficou na aba das obras.
    #[test]
    fn cada_coisa_no_seu_bolso() {
        assert!(OBRAS.len() <= 2 * COL && ENFEITES.len() <= 2 * COL);
        assert!(OBRAS.iter().all(|f| !f.tipo.enfeite()) && ENFEITES.iter().all(|f| f.tipo.enfeite()));
    }
}
