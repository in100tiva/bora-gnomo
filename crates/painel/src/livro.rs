//! Caderno da vila: moradores, crônica, bando, runas, sopas e o balanço do fim da história.
use crate::pecas::*;
use crate::{Aberto, Alvo, Folha, Painel, Pedido, Vista, frases, panela};
use simula::{Gnomo, Jeito, Meia, Mundo, Praga, RUNAS};
use som::Efeito;
use tela::*;

const FITAS: [(Folha, &str); 5] = [(Folha::Moradores, "Moradores"), (Folha::Cronica, "Crônica"), (Folha::Bando, "Bando"), (Folha::Runas, "Runas"), (Folha::Panela, "Sopas")];
/// Distância entre as pautas da crônica, entre os moradores da lista e entre as manias.
const PAUTA: f32 = 30.0;
const MORADOR: f32 = 86.0;
const MANIA: f32 = 76.0;
/// Altura do título no alto da página.
const CABECALHO: f32 = 58.0;
/// Quanto cada foto colada ficou torta.
const TORTO: [f32; 9] = [-0.05, 0.03, -0.02, 0.04, -0.03, 0.05, 0.02, -0.04, 0.03];

/// Desenho de cada runa em curvas (de, puxada, até), de -1 a 1.
const SINAIS: [&[[f32; 6]]; 6] = [
    &[[-0.7, 0.2, -0.5, -0.8, -0.25, 0.2], [-0.25, 0.2, 0.0, -1.1, 0.25, 0.2], [0.25, 0.2, 0.5, -0.8, 0.7, 0.2], [-0.7, 0.6, 0.0, 0.45, 0.7, 0.6]],
    &[[-0.8, 0.0, -0.6, 0.02, -0.45, 0.0], [-0.2, -0.35, 0.15, 0.0, -0.2, 0.35], [0.1, -0.6, 0.6, 0.0, 0.1, 0.6], [0.4, -0.8, 1.1, 0.0, 0.4, 0.8]],
    &[[-0.55, -0.6, 0.0, -0.65, 0.55, -0.6], [0.55, -0.6, 0.05, 0.02, -0.55, 0.6], [-0.55, 0.6, 0.0, 0.65, 0.55, 0.6]],
    &[[-0.8, -0.1, -0.1, -0.2, 0.4, -0.1], [0.4, -0.1, 1.0, -0.4, 0.3, -0.65], [-0.8, 0.3, -0.1, 0.25, 0.2, 0.32], [0.2, 0.32, 0.75, 0.55, 0.1, 0.8]],
    &[[-0.6, 0.35, -0.65, -0.2, -0.55, -0.5], [0.0, 0.4, 0.03, -0.3, 0.0, -0.85], [0.6, 0.35, 0.65, -0.2, 0.55, -0.5], [-0.6, 0.35, 0.0, 1.2, 0.6, 0.35]],
    &[[0.35, -0.8, -1.1, 0.0, 0.35, 0.8], [0.35, -0.8, -0.35, 0.0, 0.35, 0.8]],
];

/// A crônica já quebrada em linhas; só se refaz quando ela cresce ou a página muda de tamanho.
#[derive(Default)]
pub struct Cronica {
    chave: (usize, u32, usize),
    /// Dia que vai na margem, só na primeira linha dele e no alto da página, quanto a linha entra e o texto.
    linhas: Vec<(Option<u32>, f32, String)>,
}

impl Painel {
    pub(crate) fn pintar_livro(&mut self, t: &mut Tela, v: &Vista, ped: &mut Vec<Pedido>, folha: Folha) {
        let (w, h) = ((t.w - 96.0).min(1220.0), (t.h - 150.0).min(770.0));
        let r = ret((t.w - w) * 0.5, (t.h - h) * 0.5 + 26.0, w, h);
        let meio = r.meio().x;

        // As fitas marcadoras nascem atrás da capa; a da folha aberta fica puxada para cima.
        let mut x = r.x + 34.0;
        for (qual, nome) in FITAS {
            let larg = t.largura(&titulo(24.0, GIZ), nome) + 48.0;
            let aqui = qual == folha;
            let i = ident("fita", qual as u32);
            let q = t.toque(i, ret(x, r.y - 68.0, larg, 54.0), true);
            let sobe = if aqui { 70.0 } else { 56.0 + 4.0 * q.calor };
            let fita = ret(x, r.y - sobe, larg, sobe + 20.0);
            foco(t, i, ret(x, r.y - sobe, larg, sobe), 4.0);
            let (p, tinta) = if aqui { (linho().costurado(BARRA, 6.0, 7.0, 1.6), TINTA) } else { (acende(feltro(PINHO).costurado(LINHA, 6.0, 7.0, 1.5), q.calor), GIZ) };
            t.pano(fita, &Pano { raio: 4.0, sombra: 10.0, ..p });
            t.texto_em(ret(x, r.y - sobe, larg, sobe - 12.0), &titulo(24.0, tinta).meio(), nome);
            if q.clicou && !aqui {
                self.livro(qual);
            }
            x += larg + 10.0;
        }

        // Três folhas empilhadas dão espessura ao caderno; `d` é quanto cada uma sobra para os lados e para baixo.
        // Em cima todas acabam juntas, senão a quina parece cortada. A da esquerda passa por baixo da outra, senão
        // os cantos redondos deixam ver a capa no pé da lombada.
        let folhas = |t: &mut Tela, d: f32| {
            for k in 0..2 {
                let q = if k == 0 { ret(r.x - d, r.y, w * 0.5 + d + 8.0, h + d * 0.8) } else { ret(meio, r.y, w * 0.5 + d, h + d * 0.8) };
                t.pano(q, &Pano { cor: misto(PAPEL, TINTA, d * 0.012), semente: 3.0 + k as f32 * 0.43, sombra: if d > 0.0 { 3.0 } else { 0.0 }, bisel: 1.5, raio: 5.0, ..papel() });
            }
        };
        // A folha de cima tapa quase tudo: da capa e das outras só se pinta a beira.
        t.fora_de(r.dentro(6.0), |t| {
            t.pano(r.dentro(-20.0), &Pano { sombra: 44.0, bisel: 6.0, ladrilho: 260.0, ..feltro(CAPA).com(Forma::Caixa, 16.0).costurado(LINHA, 6.5, 9.0, 2.0) });
            folhas(t, 7.0);
            folhas(t, 3.5);
        });
        folhas(t, 0.0);
        t.sombra(ret(meio - 4.0, r.y + 10.0, 8.0, h - 20.0), 4.0, 24.0, cor(0x2B2118, 0.42));
        for k in 0..5 {
            let y = r.y + h * (0.10 + 0.19 * k as f32);
            t.cordao(vec2(meio, y), vec2(meio + 1.5, y + 21.0), vec2(meio, y + 42.0), 3.4, LINHA);
        }

        let pe = 62.0;
        let paginas = [ret(r.x + 40.0, r.y + 34.0, w * 0.5 - 78.0, h - 34.0 - pe), ret(meio + 38.0, r.y + 34.0, w * 0.5 - 78.0, h - 34.0 - pe)];
        let quantas = match folha {
            Folha::Moradores => self.moradores(t, v, paginas, ped),
            Folha::Cronica => self.cronica(t, v.m, paginas),
            Folha::Bando => {
                self.pagina = self.pagina.min(1);
                bando(t, v.m, paginas, self.pagina)
            }
            Folha::Runas => self.runas(t, v.m, paginas, ped),
            Folha::Panela => {
                if let Some(k) = panela::receitas(t, v.m, paginas) {
                    ped.push(Pedido::Receita(k));
                    self.abrir(Aberto::Nada);
                }
                1
            }
            Folha::Fim => self.fim(t, v.m, paginas),
        };
        if quantas > 1 {
            let y = r.baixo() - 56.0;
            let b = |s| Botao { tam: 20.0, ..Botao::novo(s, Corte::Linho) };
            let (antes, depois) = (self.pagina > 0, self.pagina + 1 < quantas);
            if antes && botao(t, id("pagina antes"), ret(r.x + 34.0, y, 124.0, 44.0), &b("Voltar")) {
                self.pagina -= 1;
                self.sons.push(Efeito::VirarPagina);
            }
            if depois && botao(t, id("pagina depois"), ret(r.dir() - 158.0, y, 124.0, 44.0), &b("Virar")) {
                self.pagina += 1;
                self.sons.push(Efeito::VirarPagina);
            }
            let x = r.dir() - if depois { 176.0 } else { 40.0 };
            t.texto_em(ret(x, y, 0.0, 44.0), &corpo(18.0, TINTA2).dir(), &format!("{} de {quantas}", self.pagina + 1));
        }
        if fechar(t, id("fecha o livro"), vec2(r.dir() + 6.0, r.y - 6.0)) {
            self.abrir(Aberto::Nada);
        }
    }

    /// Quem mora na vila e, nas páginas seguintes, as manias.
    fn moradores(&mut self, t: &mut Tela, v: &Vista, paginas: [Ret; 2], ped: &mut Vec<Pedido>) -> usize {
        let (n, camas) = (v.m.gnomos.len() as u32, v.m.camas() as u32);
        let sobra = match (camas, n) {
            (c, n) if c < n => format!("Falta cama para {}.", n - c),
            (c, n) if c == n => "Uma cama para cada um.".into(),
            (c, n) => format!("Sobra cama para {}.", c - n),
        };
        let cabem = |alto: f32| (((paginas[0].h - CABECALHO) / alto) as usize).max(1);
        let gente = v.m.gnomos.len().div_ceil(cabem(MORADOR)).max(1);
        let quantas = (gente + Jeito::TODOS.len().div_ceil(cabem(MANIA))).div_ceil(2);
        self.pagina = self.pagina.min(quantas - 1);
        for (lado, c) in paginas.into_iter().enumerate() {
            let folha = self.pagina * 2 + lado;
            if folha >= gente {
                manias(t, v.m, c, folha - gente, cabem(MANIA));
                continue;
            }
            if folha == 0 {
                cabecalho(t, c, &frases::conta(n, "morador", "moradores"), &sobra);
            }
            for (k, g) in v.m.gnomos.iter().skip(folha * cabem(MORADOR)).take(cabem(MORADOR)).enumerate() {
                if morador(t, v.m, g, ret(c.x - 12.0, c.y + CABECALHO - 8.0 + k as f32 * MORADOR, c.w + 24.0, MORADOR - 4.0)) {
                    ped.extend([Pedido::Escolher(Some(Alvo::Gnomo(g.id))), Pedido::IrPara(g.p)]);
                    self.abrir(Aberto::Nada);
                }
            }
        }
        quantas
    }

    fn cronica(&mut self, t: &mut Tela, m: &Mundo, [e, d]: [Ret; 2]) -> usize {
        const MARGEM: f32 = 78.0;
        /// Quanto entra a linha que continua um caso, para se ver onde o seguinte começa.
        const RECUO: f32 = 18.0;
        let l = corpo(20.0, TINTA);
        let larg = e.w - MARGEM - 14.0;
        let cabem = ((e.h / PAUTA) as usize).max(1);
        let chave = (m.cronica.len(), larg as u32, cabem);
        if self.cronica.chave != chave {
            let mut linhas = vec![];
            let mut dia = 0;
            for (q, texto) in &m.cronica {
                let novo = *q != dia;
                dia = *q;
                let frase = t.pautar(&l, texto, larg, RECUO);
                // A frase que não cabe no pé da página passa inteira para a seguinte.
                let resta = cabem - linhas.len() % cabem;
                if frase.len() > resta {
                    linhas.extend(vec![(None, 0.0, String::new()); resta]);
                }
                for (k, s) in frase.into_iter().enumerate() {
                    let rotulo = k == 0 && (novo || linhas.len() % cabem == 0);
                    linhas.push((rotulo.then_some(dia), if k > 0 { RECUO } else { 0.0 }, s));
                }
            }
            self.cronica = Cronica { chave, linhas };
        }
        let quantas = self.cronica.linhas.len().div_ceil(2 * cabem).max(1);
        self.pagina = self.pagina.min(quantas - 1);
        for (lado, c) in [e, d].into_iter().enumerate() {
            for k in 0..cabem {
                t.liso(ret(c.x, c.y + 28.0 + k as f32 * PAUTA, c.w, 1.2), 0.0, cor(0x4F7A8C, 0.30));
            }
            t.liso(ret(c.x + MARGEM - 8.0, c.y - 10.0, 1.6, c.h + 6.0), 0.0, alfa(VERMELHA, 0.50));
            for (k, (dia, entra, s)) in self.cronica.linhas.iter().skip((self.pagina * 2 + lado) * cabem).take(cabem).enumerate() {
                let y = c.y + 22.0 + k as f32 * PAUTA;
                if let Some(dia) = dia {
                    t.texto(vec2(c.x, y), &titulo(21.0, TINTA), &format!("Dia {dia}"));
                }
                t.texto(vec2(c.x + MARGEM + 6.0 + entra, y), &l, s);
            }
        }
        quantas
    }

    fn runas(&mut self, t: &mut Tela, m: &Mundo, [e, d]: [Ret; 2], ped: &mut Vec<Pedido>) -> usize {
        let fe = m.estoque[4];
        icone(t, ret(e.x - 4.0, e.y - 8.0, 44.0, 44.0), RECURSO[4]);
        t.texto(vec2(e.x + 48.0, e.y + 26.0), &titulo(30.0, TINTA), &format!("{fe} de fé"));
        t.texto(vec2(d.x, d.y + 26.0), &corpo(21.0, TINTA), "Cada runa gravada na pedra vale para sempre.");
        let passo = (e.h - CABECALHO) / 3.0;
        for (k, r) in RUNAS.iter().enumerate() {
            let c = if k < 3 { e } else { d };
            let q = ret(c.x, c.y + CABECALHO + (k % 3) as f32 * passo, c.w, passo);
            let gravada = m.runas[k];
            // Risco de giz até ser gravada; depois, bordado em linha grossa.
            let centro = vec2(q.x + 56.0, q.y + 60.0);
            t.pano(Ret::em_volta(centro, 112.0, 112.0), &Pano { sombra: 8.0, ..feltro(cor(if gravada { 0x3C4E63 } else { 0x7B7C74 }, 1.0)).com(Forma::Redondo, 0.0).costurado(LINHA, 7.0, 8.0, 1.8) });
            let (tinta, grosso) = if gravada { (FITA, 6.0) } else { (GIZ, 3.0) };
            for s in SINAIS[k] {
                let p = |i: usize| centro + vec2(s[i], s[i + 1]) * 33.0;
                t.cordao(p(0), p(2), p(4), grosso, tinta);
            }
            let x = q.x + 134.0;
            t.texto(vec2(x, q.y + 30.0), &titulo(28.0, TINTA), r.nome);
            // O preço fica junto da frase, para não parecer da runa de baixo.
            let y = q.y + 54.0 + t.paragrafo(vec2(x, q.y + 42.0), &corpo(20.0, TINTA), r.linha, q.dir() - x, 26.0);
            if gravada {
                t.texto_em(ret(x, y, 0.0, 46.0), &forte(20.0, TINTA), "Gravada");
            } else {
                let pode = fe >= r.custo;
                Preco::novo(t, [0, 0, 0, 0, r.custo], 24.0, 90.0).pintar(t, vec2(x, y + 23.0), &m.estoque, [TINTA, BRASA_NO_CLARO]);
                let falta = r.custo.saturating_sub(fe);
                let falta = format!("{} {falta}", if falta == 1 { "Falta" } else { "Faltam" });
                let b = Botao { ligado: pode, tam: 21.0, ..Botao::novo(if pode { "Gravar" } else { &falta }, Corte::Principal) };
                if botao(t, ident("runa", k as u32), ret(x + 96.0, y, 126.0, 46.0), &b) {
                    ped.push(Pedido::Runa(k));
                }
            }
        }
        self.pagina = 0;
        1
    }

    fn fim(&mut self, t: &mut Tela, m: &Mundo, [e, d]: [Ret; 2]) -> usize {
        t.texto(vec2(e.x, e.y + 38.0), &titulo(46.0, TINTA), "A vila aguentou");
        let y = e.y + 62.0 + t.paragrafo(vec2(e.x, e.y + 62.0), &corpo(21.0, TINTA), "Dez noites, quatro meias e uma mão enorme. Ninguém agradeceu, mas tem um lugar para ela na fogueira.", e.w, 29.0);
        // Retratos colados na página, cada um torto para um lado, em três colunas que enchem a folha.
        let fileiras = m.gnomos.len().div_ceil(3).clamp(1, 3);
        let sobra = e.baixo() + 24.0 - y;
        let lado = ((e.w - 24.0) / 3.0).min(sobra / fileiras as f32 - 14.0);
        let x = e.x + (e.w - 3.0 * lado - 24.0) * 0.5;
        for (k, g) in m.gnomos.iter().take(fileiras * 3).enumerate() {
            let c = vec2(x + lado * 0.5 + (k % 3) as f32 * (lado + 12.0), y + 8.0 + lado * 0.5 + (k / 3) as f32 * (lado + 14.0));
            retrato(t, Ret::em_volta(c, lado, lado), TORTO[k], g.id);
        }

        let c = &m.contas;
        let linhas = [
            ("Cochilos interrompidos", c.acordou),
            ("Esconderijos descobertos", c.achou),
            ("Flagras de corpo mole", c.flagras),
            ("Cochilos que viraram luz", c.cochilos),
            ("Ladrões pegos", c.espantou),
            ("Noites sem perder nada", c.noites_limpas),
            ("Coisas que o bando levou", c.roubado),
            ("Insetos espantados", c.insetos),
            ("Sopas na mesa", c.sopas),
            ("Obras erguidas", c.obras),
            ("Gnomos que chegaram", c.chegadas),
            ("Últimos cochilos", c.despedidas),
        ];
        let passo = ((d.h - 84.0) / linhas.len() as f32).min(54.0);
        for (k, (s, n)) in linhas.iter().enumerate() {
            let y = d.y + k as f32 * passo;
            t.texto_em(ret(d.x, y, 0.0, passo), &corpo(21.0, TINTA), s);
            t.texto_em(ret(d.dir(), y, 0.0, passo), &titulo(28.0, TINTA).dir(), &n.to_string());
            t.fio(ret(d.x, y + passo - 4.0, d.w, 3.0), 0.0, NADA, alfa(TINTA2, 0.55));
        }
        if botao(t, id("sem fim"), ret(d.dir() - 290.0, d.baixo() - 44.0, 290.0, 60.0), &Botao::novo("Continuar sem fim", Corte::Principal)) {
            self.abrir(Aberto::Nada);
        }
        self.pagina = 0;
        1
    }
}

/// Título à esquerda e uma nota no fim da mesma linha.
fn cabecalho(t: &mut Tela, c: Ret, nome: &str, nota: &str) {
    t.texto(vec2(c.x, c.y + 26.0), &titulo(30.0, TINTA), nome);
    t.texto(vec2(c.dir(), c.y + 26.0), &corpo(19.0, TINTA2).dir(), nota);
}

/// Mania já entendida mostra quem tem e o truque; das outras, só o sinal que se vê no corpo.
fn manias(t: &mut Tela, m: &Mundo, c: Ret, folha: usize, cabem: usize) {
    if folha == 0 {
        let sabidas = Jeito::TODOS.iter().filter(|j| m.conhece(**j)).count();
        cabecalho(t, c, "Manias", &format!("{sabidas} de {}", Jeito::TODOS.len()));
    }
    for (k, j) in Jeito::TODOS.into_iter().enumerate().skip(folha * cabem).take(cabem) {
        let y = c.y + CABECALHO + (k - folha * cabem) as f32 * MANIA;
        let quem = m.gnomos.iter().find(|g| g.revelado && g.jeito == j);
        let q = Ret::em_volta(vec2(c.x + 32.0, y + 32.0), 58.0, 58.0);
        match quem {
            Some(g) => retrato(t, q, TORTO[k], g.id),
            None => {
                t.pano(q, &Pano { sombra: 4.0, ..feltro(cor(0x9FA59C, 1.0)).com(Forma::Redondo, 0.0).costurado(LINHA, 5.0, 6.0, 1.5) });
                t.texto_em(q, &titulo(30.0, TINTA).meio(), "?");
            }
        }
        let (nome, frase, tinta) = match quem {
            Some(g) => (g.mania(), j.truque(), TINTA),
            None if m.conhece(j) => (j.nome(), j.truque(), TINTA),
            None => ("Mania por descobrir", j.sinal(), TINTA2),
        };
        let x = c.x + 80.0;
        t.texto(vec2(x, y + 21.0), &forte(20.0, tinta), nome);
        t.paragrafo(vec2(x, y + 27.0), &corpo(19.0, tinta), frase, c.dir() - x, 23.0);
    }
}

/// Uma linha da lista. Devolve se foi clicada.
fn morador(t: &mut Tela, m: &Mundo, g: &Gnomo, r: Ret) -> bool {
    let i = ident("morador", g.id);
    let q = t.toque(i, r, true);
    if t.em_foco(i) {
        t.liso(r, 8.0, FITA);
    }
    // Sem pano próprio: debaixo da mão a costura aparece em volta e a foto sobe.
    t.pano(r, &Pano { sombra: 0.0, bisel: 0.0, raio: 8.0, ..Pano::novo(NADA, None) }.costurado(alfa(TINTA, q.calor), 4.0, 8.0, 2.6));
    retrato(t, ergue(Ret::em_volta(vec2(r.x + 46.0, r.meio().y), 70.0, 70.0), &q), TORTO[g.id as usize % TORTO.len()], g.id);
    if q.sobre {
        // Presa na costura de cima: ali cabe entre o texto deste e o do vizinho.
        letreiro(t, "Ir até lá", "", |_, tam| ret(r.dir() - 14.0 - tam.x, r.y - tam.y * 0.5, tam.x, tam.y));
    }
    let x = r.x + 92.0;
    let metade = (r.w - 92.0) * 0.54;
    let ln = cabe(t, titulo(26.0, TINTA), &g.nome, metade - 12.0);
    t.texto(vec2(x, r.y + 36.0), &ln, &g.nome);
    let s = format!("{}, {} anos", g.cla, g.anos());
    let l = cabe(t, corpo(18.0, TINTA2), &s, metade - 12.0);
    t.texto(vec2(x, r.y + 61.0), &l, &s);
    let x = x + metade;
    let (mania, l) = if g.revelado { (g.mania(), forte(19.0, TINTA)) } else { ("Mania por descobrir", corpo(18.0, TINTA2)) };
    t.texto(vec2(x, r.y + 35.0), &l, mania);
    let posto = g.posto.and_then(|p| m.lugar(p.lugar)).map_or("Sem posto", |l| l.tipo.nome());
    t.texto(vec2(x, r.y + 61.0), &corpo(18.0, TINTA), posto);
    q.clicou
}

/// As quatro meias, duas por página, e virando a folha os insetos. Quem ainda não veio é só sombra.
fn bando(t: &mut Tela, m: &Mundo, paginas: [Ret; 2], pagina: usize) -> usize {
    // Figura, nome, truque, se já veio e em que dia vem.
    type Bicho = (String, &'static str, &'static str, bool, u32);
    let meias = Meia::TODAS.map(|q| (format!("meia_{q:?}"), q.nome(), q.truque(), frases::conhecida(m, q), frases::estreia(q)));
    let pragas = Praga::TODAS.map(|q| {
        let dia = frases::estreia_da_praga(q);
        (format!("praga_{q:?}"), q.nome(), q.truque(), m.dia > dia || m.insetos.iter().any(|i| i.praga == q), dia)
    });
    // Os dois insetos ficam um em cada página; as meias, duas.
    let (quais, na_pagina): (&[Bicho], usize) = if pagina == 0 { (&meias, 2) } else { (&pragas, 1) };
    for (k, (figura, nome, truque, sabe, dia)) in quais.iter().enumerate() {
        let c = paginas[k / na_pagina];
        let alto = c.h / na_pagina as f32;
        let r = ret(c.x, c.y + (k % na_pagina) as f32 * alto, c.w, alto - 10.0);
        let lado = (r.h - 30.0).min(r.w * 0.44).min(230.0);
        let q_foto = ret(r.x, r.y + (r.h - lado) * 0.5, lado, lado);
        let (fundo, tinta) = if *sabe { (ANIL, NADA) } else { (cor(0x9FA59C, 1.0), cor(0x39403C, 1.0)) };
        foto(t, q_foto.dentro(-4.0), TORTO[k] * 0.5, figura, ret(0.0, 0.0, 1.0, 1.0), fundo, tinta);
        let (x, larg) = (q_foto.dir() + 28.0, r.dir() - q_foto.dir() - 28.0);
        let (nome, frase, tinta) = if *sabe { (*nome, truque.to_string(), TINTA) } else { ("Quem será?", format!("Aparece lá pelo dia {dia}."), TINTA2) };
        let ln = cabe(t, titulo(34.0, tinta), nome, larg);
        let l = corpo(21.0, tinta);
        let alto = 44.0 + t.quebrar(&l, &frase, larg).len() as f32 * 29.0;
        let y = r.meio().y - alto * 0.5;
        t.texto(vec2(x, y + 28.0), &ln, nome);
        t.paragrafo(vec2(x, y + 44.0), &l, &frase, larg, 29.0);
    }
    2
}
