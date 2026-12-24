//! A caixa de costura: cores, letras e as peças que todas as telas usam.
use forja::material::Mat;
use std::f32::consts::FRAC_PI_2;
use tela::*;

/// Tinta sobre linho, papel e fita; a segunda é para apoio.
pub const TINTA: Cor = cor(0x2B2118, 1.0);
pub const TINTA2: Cor = cor(0x574230, 1.0);
/// Giz sobre feltro escuro; o segundo é para apoio.
pub const GIZ: Cor = cor(0xF3ECDC, 1.0);
pub const GIZ2: Cor = cor(0xCBD0B8, 1.0);
pub const LINHO: Cor = cor(0xE6D9BC, 1.0);
pub const PAPEL: Cor = cor(0xEFE7D2, 1.0);
pub const PINHO: Cor = cor(0x2A3D33, 1.0);
/// Feltro do rolo de costura e capa do caderno da vila.
pub const ROLO: Cor = cor(0x4B6B58, 1.0);
pub const CAPA: Cor = cor(0x5E3850, 1.0);
/// Fundo das fotos do bando.
pub const ANIL: Cor = cor(0x4A5878, 1.0);
pub const MUSGO: Cor = cor(0x47603C, 1.0);
pub const FITA: Cor = cor(0xE3B53C, 1.0);
/// Costura debaixo da mão: a fita mais clara, para se ler também no feltro vermelho.
pub const ACESA: Cor = cor(0xF4CC50, 1.0);
pub const LATAO: Cor = cor(0xC9A25A, 1.0);
pub const MADEIRA: Cor = cor(0xC9A06C, 1.0);
pub const LINHA: Cor = cor(0xEADFC4, 1.0);
/// Costura de enfeite em pano claro.
pub const BARRA: Cor = cor(0x9A7B4F, 1.0);
/// Só para a costura que enche: linha vermelha é sempre medida, nunca barra.
pub const VERMELHA: Cor = cor(0xB8322A, 1.0);
/// Humor nem lá nem cá, entre o musgo e a brasa.
pub const OCRE: Cor = cor(0x916514, 1.0);
/// O acento, um só, para a ação principal e para o que pede atenção: em pano, em letra sobre fundo
/// claro e em letra sobre fundo escuro.
pub const BRASA: Cor = cor(0xB93E1D, 1.0);
pub const BRASA_NO_CLARO: Cor = cor(0x9C2F10, 1.0);
pub const BRASA_NO_ESCURO: Cor = cor(0xFFA27A, 1.0);

pub const RECURSO: [&str; 5] = ["ico_lenha", "ico_cogumelo", "ico_tralha", "ico_vagalume", "ico_fe"];
/// Ordem na fita e nos preços: primeiro a luz, que decide a noite, depois a comida e os materiais.
pub const ORDEM: [usize; 5] = [3, 1, 0, 2, 4];
pub const NADA: Cor = [0.0; 4];

pub const fn titulo(tam: f32, c: Cor) -> Letra {
    Letra::nova(Fonte::Titulo, tam, c)
}
pub const fn corpo(tam: f32, c: Cor) -> Letra {
    Letra::nova(Fonte::Texto, tam, c)
}
pub const fn forte(tam: f32, c: Cor) -> Letra {
    Letra::nova(Fonte::Forte, tam, c)
}

pub const fn feltro(c: Cor) -> Pano {
    Pano::novo(c, Some(Mat::Feltro))
}
/// Trama fina o bastante para letra de 17 pontos e grossa o bastante para não ondular em janela pequena.
pub const fn linho() -> Pano {
    Pano { ladrilho: 90.0, trama: 0.6, relevo: 0.55, ..Pano::novo(LINHO, Some(Mat::Linho)) }
}
/// As manchas e vincos do papel se repetem a cada 420 pontos: com a trama toda viram estampa.
pub const fn papel() -> Pano {
    Pano { ladrilho: 420.0, trama: 0.35, semente: 3.0, ..Pano::novo(PAPEL, Some(Mat::Papel)) }
}
/// Etiqueta de linho com barra costurada: ficha, opções, controles.
pub const fn etiqueta() -> Pano {
    Pano { sombra: 18.0, ..linho().com(Forma::Caixa, 10.0).costurado(BARRA, 9.0, 10.0, 2.2) }
}

/// Identidade de uma peça que se repete.
pub fn ident(nome: &str, k: u32) -> u64 {
    id(nome).wrapping_add((k as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15))
}
/// Quanto um painel já abriu, de 0 a 1, sem ricochete.
pub fn abre(t: &mut Tela, nome: &str, aberto: bool) -> f32 {
    t.mola(id(nome), f32::from(u8::from(aberto)), 18.0)
}
/// Diminui a letra até `s` caber em `larg`, sem passar para baixo de 17 pontos.
pub fn cabe(t: &mut Tela, l: Letra, s: &str, larg: f32) -> Letra {
    let w = t.largura(&l, s).max(1.0);
    Letra { tam: (l.tam * (larg / w).min(1.0)).max(17.0), ..l }
}

/// Figura do acervo com a sombra dela no pano; se ainda não chegou, um botão de camisa no lugar.
pub fn icone(t: &mut Tela, r: Ret, nome: &str) {
    if t.tem_figura(nome) {
        // A sombra caída e, em toda a volta, a de encostar: é ela que solta o latão da trena amarela.
        for (r, f) in [(r.mais(vec2(r.w * 0.03, r.h * 0.06)), 0.30), (r.dentro(-0.8 - r.w * 0.012), 0.55)] {
            t.figura_tingida(r, nome, [1.0, 1.0, 1.0, f], 0.0, cor(0x0B1410, 1.0));
        }
        t.figura(r, nome, [1.0; 4], 0.0);
    } else {
        camisa(t, r.meio(), r.w * 0.34, cor(0xB9A98A, 1.0));
    }
}
/// Botão de camisa, com os quatro furos.
pub fn camisa(t: &mut Tela, c: Vec2, raio: f32, tinta: Cor) {
    let disco = |f: f32, c: Cor, bisel: f32, sombra: f32| (f * raio * 2.0, Pano { relevo: 0.4, bisel, sombra, ..Pano::novo(c, Some(Mat::Cera)).com(Forma::Redondo, 0.0) });
    for (d, p) in [disco(1.0, tinta, raio * 0.35, raio * 0.6), disco(0.66, misto(tinta, TINTA, 0.16), 0.0, 0.0)] {
        t.pano(Ret::em_volta(c, d, d), &p);
    }
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        t.liso(Ret::em_volta(c + vec2(x, y) * raio * 0.20, raio * 0.22, raio * 0.22), raio * 0.11, TINTA);
    }
}

/// Contorno amarelo de quem está com o foco do teclado.
pub fn foco(t: &mut Tela, i: u64, r: Ret, raio: f32) {
    if t.em_foco(i) {
        t.liso(r.dentro(-5.0), raio + 5.0, FITA);
    }
}

/// Tudo que se aperta responde igual debaixo da mão: a peça sobe (e afunda quando apertada) e a costura acende.
pub fn ergue(r: Ret, q: &Toque) -> Ret {
    r.mais(vec2(0.0, if q.segura { 2.0 } else { -4.0 * q.calor }))
}
/// A costura acesa: mais grossa, amarela em pano escuro e cor de tinta em linho. O pano não muda, senão o
/// contraste da letra mudaria com ele.
pub fn acende(p: Pano, calor: f32) -> Pano {
    let costura = p.costura.map(|(c, recuo, ponto, grosso)| (misto(c, if c == BARRA { TINTA } else { ACESA }, calor), recuo, ponto, grosso * (1.0 + 0.55 * calor)));
    Pano { costura, sombra: p.sombra * (1.0 + 0.4 * calor), ..p }
}

/// Tecla ou gesto num retalho costurado. `p` é a esquerda e o meio da altura. Devolve a largura.
pub fn tecla(t: &mut Tela, p: Vec2, s: &str, no_claro: bool) -> f32 {
    let (pano, tinta) = if no_claro { (feltro(PINHO), GIZ) } else { (linho(), TINTA) };
    let l = forte(18.0, tinta).meio();
    let r = ret(p.x, p.y - 14.0, (t.largura(&l, s) + 18.0).max(28.0), 28.0);
    t.pano(r, &Pano { sombra: 3.0, bisel: 3.0, ..pano.com(Forma::Caixa, 6.0) });
    t.texto_em(r, &l, s);
    r.w
}

#[derive(Clone, Copy, PartialEq)]
pub enum Corte {
    /// A ação principal da tela: feltro vermelho-alaranjado, cortado com tesoura de picote.
    Principal,
    /// O mesmo corte em feltro escuro.
    Feltro,
    /// Etiqueta tecida.
    Linho,
}
pub struct Botao<'a> {
    pub rotulo: &'a str,
    /// Segunda linha, miúda.
    pub sub: &'a str,
    pub icone: &'a str,
    pub tecla: &'a str,
    pub corte: Corte,
    pub ligado: bool,
    pub tam: f32,
}
impl<'a> Botao<'a> {
    pub fn novo(rotulo: &'a str, corte: Corte) -> Self {
        Botao { rotulo, sub: "", icone: "", tecla: "", corte, ligado: true, tam: 24.0 }
    }
    /// Largura do que vai dentro, sem a folga das bordas.
    pub fn miolo(&self, t: &mut Tela) -> f32 {
        let ico = if self.icone.is_empty() { 0.0 } else { self.tam * 1.7 + 8.0 };
        ico + t.largura(&titulo(self.tam, GIZ), self.rotulo) + if self.tecla.is_empty() { 0.0 } else { 40.0 }
    }
}

pub fn botao(t: &mut Tela, i: u64, r: Ret, b: &Botao) -> bool {
    let q = t.toque(i, r, b.ligado);
    let r = ergue(r, &q);
    foco(t, i, r, 6.0);
    let no_claro = b.corte == Corte::Linho;
    let (p, tinta) = match b.corte {
        Corte::Linho => (linho().com(Forma::Caixa, 5.0).costurado(BARRA, 7.0, 8.0, 1.8), TINTA),
        c => (feltro(if c == Corte::Principal { BRASA } else { PINHO }).com(Forma::Picote(4.5, 9.5), 4.0).costurado(LINHA, 10.0, 8.0, 1.8), GIZ),
    };
    let (p, tinta) = if b.ligado {
        (acende(Pano { sombra: if q.segura { 4.0 } else { 10.0 }, ..p }, q.calor), tinta)
    } else {
        // Desligado: linho desbotado, sem costura nem altura.
        (Pano { cor: misto(LINHO, cor(0x8D8B78, 1.0), 0.26), sombra: 0.0, bisel: 0.0, forma: p.forma, raio: p.raio, ..linho() }, TINTA2)
    };
    t.pano(r, &p);
    let mut x = r.meio().x - b.miolo(t) * 0.5;
    if !b.icone.is_empty() {
        let l = b.tam * 1.7;
        icone(t, ret(x, r.meio().y - l * 0.5, l, l), b.icone);
        x += l + 8.0;
    }
    let alto = if b.sub.is_empty() { r.h } else { r.h - 26.0 };
    x += t.texto_em(ret(x, r.y, 0.0, alto), &titulo(b.tam, tinta), b.rotulo);
    t.texto(vec2(r.meio().x, r.baixo() - 20.0), &corpo(20.0, tinta).meio(), b.sub);
    if !b.tecla.is_empty() {
        tecla(t, vec2(x + 12.0, r.meio().y), b.tecla, no_claro);
    }
    q.clicou
}

/// Remendo redondo de feltro com um ícone, para o que se usa pouco.
pub fn remendo(t: &mut Tela, i: u64, c: Vec2, raio: f32, nome: &str) -> Toque {
    let r = Ret::em_volta(c, 2.0 * raio, 2.0 * raio);
    let q = t.toque(i, r, true);
    let r = ergue(r, &q);
    foco(t, i, r, raio);
    t.pano(r, &acende(Pano { sombra: 10.0, ..feltro(PINHO).com(Forma::Redondo, 0.0).costurado(LINHA, 6.0, 7.0, 1.6) }, q.calor));
    icone(t, r.dentro(raio * 0.36), nome);
    q
}
/// O X de fechar: dois pontos cruzados.
pub fn fechar(t: &mut Tela, i: u64, c: Vec2) -> bool {
    let q = t.toque(i, Ret::em_volta(c, 46.0, 46.0), true);
    let r = ergue(Ret::em_volta(c, 42.0, 42.0), &q);
    foco(t, i, r, 21.0);
    t.pano(r, &acende(Pano { sombra: 8.0, ..feltro(PINHO).com(Forma::Redondo, 0.0).costurado(LINHA, 3.5, 5.0, 1.3) }, q.calor));
    for d in [vec2(7.5, 7.5), vec2(7.5, -7.5)] {
        t.cordao(r.meio() - d, r.meio(), r.meio() + d, 4.0, misto(LINHA, ACESA, q.calor));
    }
    q.clicou
}

/// Papelão espetado por um alfinete, para o que chama a atenção sem ser botão: o mesmo da etiqueta do desejo.
pub fn papelao(t: &mut Tela, p: Vec2, s: &str) {
    let l = forte(17.0, TINTA);
    let r = ret(p.x, p.y, t.largura(&l, s) + 32.0, 28.0);
    t.pano(r, &Pano { cor: cor(0xCDA36B, 1.0), trama: 0.6, sombra: 7.0, ..papel().com(Forma::Caixa, 4.0) });
    t.texto_em(ret(r.x + 20.0, r.y, 0.0, r.h), &l, s);
    alfinete(t, vec2(r.x + 9.0, r.y + 7.0), VERMELHA);
}

/// Nome curto num retalho de feltro. Devolve a largura.
pub fn selo(t: &mut Tela, p: Vec2, s: &str, fundo: Cor) -> f32 {
    let l = forte(18.0, GIZ);
    let w = t.largura(&l, s) + 24.0;
    let r = ret(p.x, p.y, w, 30.0);
    t.pano(r, &Pano { sombra: 4.0, bisel: 3.0, ..feltro(fundo).com(Forma::Picote(2.5, 6.0), 3.0) });
    t.texto_em(r, &l.meio(), s);
    w
}

/// Foto colada torta: beira branca, feltro no fundo e o pedaço `parte` da figura, cortado pela moldura.
pub fn foto(t: &mut Tela, r: Ret, giro: f32, nome: &str, parte: Ret, fundo: Cor, tinta: Cor) {
    t.pano(r, &Pano { cor: cor(0xFAF6EA, 1.0), sombra: 9.0, bisel: 1.5, raio: 2.0, giro, ..papel() });
    let q = r.dentro(r.w * 0.07);
    t.pano(q, &Pano { sombra: 0.0, bisel: 0.0, raio: 1.0, giro, ..feltro(fundo) });
    if t.tem_figura(nome) {
        t.pedaco(q, nome, parte, [1.0; 4], giro, tinta);
    } else {
        camisa(t, r.meio(), r.w * 0.2, cor(0xB9A98A, 1.0));
    }
}
/// Foto de um morador, com o mesmo fundo em toda parte. A moldura corta o peito, nunca a cabeça.
pub fn retrato(t: &mut Tela, r: Ret, giro: f32, gnomo: u32) {
    let fundo = cor([0x7E9A8C, 0xC49A6A, 0x8C9AB0][gnomo as usize % 3], 1.0);
    foto(t, r, giro, &format!("gnomo_{gnomo}"), ret(0.07, 0.0, 0.86, 0.86), fundo, NADA);
}
/// Ponta de um rolo de feltro: as voltas do pano, num círculo achatado em `raio`.
pub fn espiral(t: &mut Tela, c: Vec2, raio: Vec2) {
    t.pano(Ret::em_volta(c, 2.0 * raio.x, 2.0 * raio.y), &Pano { sombra: 5.0, bisel: 4.0, ..feltro(misto(ROLO, GIZ, 0.30)).com(Forma::Redondo, 0.0) });
    // Um quarto de volta de cada vez, sempre mais perto do meio.
    let p = |k: u32| Vec2::from_angle((k as f32 - 1.0) * FRAC_PI_2) * (0.78 - 0.07 * k as f32) * raio;
    for k in 0..10 {
        t.cordao(c + p(k), c + p(k) + p(k + 1), c + p(k + 1), 2.0, PINHO);
    }
}
/// Alfinete espetado em `p`, com a haste pendendo para a direita.
pub fn alfinete(t: &mut Tela, p: Vec2, cabeca: Cor) {
    t.cordao(p, p + vec2(4.0, 9.0), p + vec2(7.0, 19.0), 2.2, cor(0xB9BAB4, 1.0));
    t.pano(Ret::em_volta(p, 16.0, 16.0), &Pano { bisel: 7.0, sombra: 5.0, relevo: 0.0, ..Pano::novo(cabeca, Some(Mat::Cera)).com(Forma::Redondo, 0.0) });
}

/// Preço em ícones e números, já medido.
pub struct Preco {
    custo: [u32; 5],
    tam: f32,
    icone: f32,
    vao: f32,
    pub larg: f32,
}
impl Preco {
    /// Aperta letra, ícone e vão até tudo caber em `cabe`.
    pub fn novo(t: &mut Tela, custo: [u32; 5], tam: f32, cabe: f32) -> Preco {
        let mut medir = |tam: f32, icone: f32, vao: f32| {
            let larg = custo.iter().filter(|c| **c > 0).map(|c| t.largura(&titulo(tam, GIZ), &c.to_string()) + icone + vao).sum::<f32>() - vao;
            Preco { custo, tam, icone, vao, larg }
        };
        [(tam, tam * 1.5, 12.0), (18.0, 26.5, 7.0)].into_iter().map(|(a, b, c)| medir(a, b, c)).find(|p| p.larg <= cabe).unwrap_or_else(|| medir(17.0, 22.5, 4.0))
    }
    /// `p` fica na esquerda e no meio da altura. O número do que falta muda de cor e ganha um risco de linha
    /// embaixo.
    pub fn pintar(&self, t: &mut Tela, p: Vec2, tem: &[u32; 5], [tinta, falta]: [Cor; 2]) {
        let (mut x, tam, l) = (p.x, self.tam, self.icone);
        for k in ORDEM {
            if self.custo[k] == 0 {
                continue;
            }
            icone(t, ret(x, p.y - l * 0.5, l - 4.0, l - 4.0), RECURSO[k]);
            let pouco = self.custo[k] > tem[k];
            let w = t.texto_em(ret(x + l, p.y, 0.0, 0.0), &titulo(tam, if pouco { falta } else { tinta }), &self.custo[k].to_string());
            if pouco {
                t.cordao(vec2(x + l - 2.0, p.y + tam * 0.50), vec2(x + l + w * 0.5, p.y + tam * 0.62), vec2(x + l + w + 2.0, p.y + tam * 0.46), 2.4, falta);
            }
            x += l + w + self.vao;
        }
    }
}

/// Lugar de um texto de tamanho `tam` junto da mão `m` solta pela vila. A luva vem do alto à direita e, no maior
/// tamanho, tapa 144 pontos para lá e 215 para cima: o texto fica embaixo e, sem chão, sobe pela esquerda, onde ela
/// quase não chega.
pub fn junto_da_mao(m: Vec2, janela: Vec2, tam: Vec2) -> Ret {
    let sobe = m.y + 26.0 + tam.y > janela.y - 12.0;
    let (dir, esq) = if sobe { (m.x + 156.0, m.x - 46.0 - tam.x) } else { (m.x + 34.0, m.x - 22.0 - tam.x) };
    let x = if dir + tam.x > janela.x - 12.0 || sobe && esq > 12.0 { esq } else { dir };
    ret(x, if sobe { m.y - 26.0 - tam.y } else { m.y + 26.0 }, tam.x, tam.y)
}
/// Lugar da dica de uma peça da interface: em cima dela, para não tapar o nome, ou embaixo de quem mora no alto
/// da tela. Ali a luva pende do dedo para baixo, e a dica de baixo dá lugar a ela.
pub fn junto_da_peca(r: Ret, m: Vec2, janela: Vec2, tam: Vec2) -> Ret {
    let aqui = r.dentro(-8.0).tem(m);
    let x = if aqui { m.x } else { r.meio().x } - tam.x * 0.5;
    let y = if r.y - 24.0 - tam.y >= 0.0 { r.y - 12.0 - tam.y } else { r.baixo().max(if aqui { m.y + crate::LUVA[1] } else { 0.0 }) + 12.0 };
    ret(x.clamp(12.0, janela.x - 12.0 - tam.x), y, tam.x, tam.y)
}

/// Dica do que está debaixo da mão na vila: o que é, em destaque, e uma frase embaixo.
pub fn dica(t: &mut Tela, nome: &str, frase: &str) {
    let m = t.rato.p;
    letreiro(t, nome, frase, |janela, tam| junto_da_mao(m, janela, tam));
}
/// A mesma dica, para uma peça da interface.
pub fn dica_de(t: &mut Tela, peca: Ret, nome: &str, frase: &str) {
    let m = t.rato.p;
    letreiro(t, nome, frase, |janela, tam| junto_da_peca(peca, m, janela, tam));
}
/// Feltro escuro com um nome em destaque e uma frase embaixo. `onde` recebe a janela e o tamanho dele.
pub fn letreiro(t: &mut Tela, nome: &str, frase: &str, onde: impl Fn(Vec2, Vec2) -> Ret) {
    let (ln, lf) = (forte(20.0, GIZ), corpo(19.0, GIZ2));
    let linhas = t.quebrar(&lf, frase, 300.0);
    let w = linhas.iter().fold(t.largura(&ln, nome), |w, s| w.max(t.largura(&lf, s))) + 32.0;
    let h = 40.0 + linhas.len() as f32 * 24.0 + if linhas.is_empty() { 0.0 } else { 4.0 };
    let r = onde(vec2(t.w, t.h), vec2(w, h));
    t.no_topo(|t| {
        t.pano(r, &feltro(cor(0x1E2B25, 1.0)).com(Forma::Caixa, 8.0).costurado(alfa(GIZ2, 0.75), 5.0, 5.0, 1.1));
        t.texto(vec2(r.x + 16.0, r.y + 27.0), &ln, nome);
        for (k, s) in linhas.iter().enumerate() {
            t.texto(vec2(r.x + 16.0, r.y + 53.0 + k as f32 * 24.0), &lf, s);
        }
    });
}

/// Escurece a vila atrás de um painel grande e segura os cliques.
pub fn veu(t: &mut Tela, f: f32, fechado: bool) {
    let tudo = ret(0.0, 0.0, t.w, t.h);
    if fechado {
        t.tapar(tudo);
    }
    t.liso(tudo, 0.0, cor(0x0F1713, 0.58 * f));
}

/// Tirinha de feltro no pé da tela, para um recado de passagem. Fica no meio, ou encostada nas beiras `de` e
/// `ate` quando o meio não chega.
pub fn recado(t: &mut Tela, s: &str, opaco: f32, [de, ate]: [f32; 2]) {
    let l = cabe(t, corpo(21.0, GIZ).meio(), s, ate - de - 56.0);
    let w = t.largura(&l, s) + 56.0;
    let r = Ret::em_volta(vec2((t.w * 0.5).min(ate - w * 0.5).max(de + w * 0.5), t.h - 56.0), w, 48.0);
    t.grupo(opaco, Vec2::ZERO, |t| {
        t.pano(r, &feltro(cor(0x1E2B25, 1.0)).com(Forma::Caixa, 10.0).costurado(alfa(GIZ2, 0.75), 6.0, 6.0, 1.3));
        t.texto_em(r, &l, s);
    });
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn texto_junto_da_mao_cabe_na_janela_e_foge_da_luva() {
        // A menor janela em pontos: interface no maior tamanho.
        let janela = vec2(1371.0, 771.0);
        for k in 0..69 * 39 {
            let m = vec2((k % 69) as f32, (k / 69) as f32) * 20.0;
            let r = junto_da_mao(m, janela, vec2(332.0, 116.0));
            assert!(r.x >= 12.0 && r.y >= 12.0 && r.dir() <= janela.x - 12.0 && r.baixo() <= janela.y - 12.0, "{m}: {r:?} sai da janela");
            for k in [1.0, crate::LUVA_PERTO] {
                let luva = ret(m.x - 19.0 * k, m.y - 100.0 * k, 86.0 * k, 110.0 * k);
                assert!(r.dir() < luva.x || r.x > luva.dir() || r.y > luva.baixo(), "{m}: {r:?} debaixo da luva");
            }
        }
    }

    #[test]
    fn dica_de_peca_nao_tapa_a_peca_nem_cai_na_luva() {
        // A janela com menos espaço de todas: 1024 x 768 com a interface no maior tamanho.
        let janela = vec2(1071.0, 803.0);
        let a = crate::hud::arranjo(janela.x, janela.y);
        let etiqueta = ret(a.desejo.0.x, a.desejo.0.y, a.desejo.1, 204.0);
        for p in a.trecho.into_iter().chain(a.ferramentas).chain([etiqueta, ret(a.dia.x, 0.0, a.dia.w, a.dia.baixo())]).chain(a.remendos.map(|c| Ret::em_volta(c, 56.0, 56.0))) {
            for k in 0..=100 {
                let m = vec2(p.x + p.w * (k % 10) as f32 / 10.0, p.y + p.h * (k / 10) as f32 / 10.0);
                let r = junto_da_peca(p, m, janela, vec2(332.0, 116.0));
                assert!(r.x >= 12.0 && r.y >= 12.0 && r.dir() <= janela.x - 12.0 && r.baixo() <= janela.y - 12.0, "{p:?}: {r:?} sai da janela");
                assert!(r.baixo() < p.y || r.y > p.baixo().max(m.y + crate::LUVA[1]), "{p:?}, mão em {m}: {r:?} tapa a peça ou cai na luva");
            }
        }
    }
}
