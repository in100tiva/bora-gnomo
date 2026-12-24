//! Letras: mede, quebra linha e guarda cada glifo num mapa de tons de cinza.
//!
//! Cada glifo é desenhado 4 vezes maior e encolhido em uma de quatro posições de meio pixel, então o
//! texto miúdo fica com espaço certo entre as letras.
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Fonte {
    /// Londrina Solid Black: nome do jogo, títulos e números.
    Titulo,
    /// Londrina Solid Regular.
    Leve,
    /// Overlock Bold, desenhada a partir do ponto de overloque: texto corrido.
    Texto,
    /// Overlock Black: ênfase dentro do texto.
    Forte,
}

const ARQUIVOS: [&[u8]; 4] = [
    include_bytes!("../fontes/LondrinaSolid-Black.ttf"),
    include_bytes!("../fontes/LondrinaSolid-Regular.ttf"),
    include_bytes!("../fontes/Overlock-Bold.ttf"),
    include_bytes!("../fontes/Overlock-Black.ttf"),
];
/// Ajuste de espaço entre pares, na mesma ordem dos arquivos.
const PARES: &[u8] = include_bytes!("../fontes/pares.bin");
/// A Overlock é grande para o corpo dela: encolhe um pouco para caber onde as outras cabem.
const ESCALA: [f32; 4] = [1.0, 1.0, 0.95, 0.95];

/// Lado do mapa de glifos em pixels.
pub const LADO: u32 = 2048;
const MAIS: f32 = 4.0;

/// Palavras que pedem a seguinte, além das de uma ou duas letras: a linha não acaba nelas.
const PEDE: [&str; 14] = ["dos", "das", "nos", "nas", "com", "por", "que", "sem", "uma", "ele", "ela", "para", "pelo", "pela"];

/// Quanto o glifo encolhe na largura: o hífen da Londrina é mais largo que um "e" e se lê travessão.
fn estreita(f: Fonte, c: char) -> f32 {
    if c == '-' && matches!(f, Fonte::Titulo | Fonte::Leve) { 0.6 } else { 1.0 }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Glifo {
    /// Canto no mapa e tamanho, em pixels.
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    /// Do ponto da linha de base até o canto de cima à esquerda.
    pub dx: f32,
    pub dy: f32,
}

pub struct Letras {
    fontes: [fontdue::Font; 4],
    pares: [HashMap<(u16, u16), f32>; 4],
    avanco: HashMap<(Fonte, char), f32>,
    glifos: HashMap<(Fonte, char, u16, u8), Glifo>,
    pub bits: Vec<u8>,
    /// Linhas do mapa que mudaram desde o último envio à placa.
    pub sujo: Option<(u32, u32)>,
    x: u32,
    y: u32,
    alto: u32,
}

impl Default for Letras {
    fn default() -> Self {
        let fontes = ARQUIVOS.map(|b| fontdue::Font::from_bytes(b, fontdue::FontSettings { scale: 120.0, ..Default::default() }).expect("fonte embutida"));
        let mut r = PARES;
        let mut ler = |n: usize| {
            let (a, b) = r.split_at(n);
            r = b;
            a
        };
        let pares = [(); 4].map(|_| {
            let n = u32::from_le_bytes(ler(4).try_into().unwrap());
            (0..n)
                .map(|_| {
                    let p = ler(6);
                    ((u16::from_le_bytes([p[0], p[1]]), u16::from_le_bytes([p[2], p[3]])), i16::from_le_bytes([p[4], p[5]]) as f32 / 1000.0)
                })
                .collect()
        });
        Letras { fontes, pares, avanco: HashMap::new(), glifos: HashMap::new(), bits: vec![0; (LADO * LADO) as usize], sujo: None, x: 1, y: 1, alto: 0 }
    }
}

impl Letras {
    /// Quanto a caneta anda de `c` até o próximo caractere, em partes do tamanho da letra.
    pub fn passo(&mut self, f: Fonte, c: char, prox: Option<char>) -> f32 {
        let a = match self.avanco.get(&(f, c)) {
            Some(a) => *a,
            None => {
                let a = self.fontes[f as usize].metrics(c, 1000.0).advance_width / 1000.0 * estreita(f, c);
                self.avanco.insert((f, c), a);
                a
            }
        };
        (a + prox.and_then(|p| self.pares[f as usize].get(&(c as u32 as u16, p as u32 as u16))).copied().unwrap_or(0.0)) * ESCALA[f as usize]
    }

    pub fn largura(&mut self, f: Fonte, tam: f32, t: &str) -> f32 {
        let mut s = 0.0;
        let mut it = t.chars().peekable();
        while let Some(c) = it.next() {
            s += self.passo(f, c, it.peek().copied());
        }
        s * tam
    }

    /// Altura da maiúscula, para centrar texto em botão pelo olho e não pela caixa da fonte.
    pub fn maiuscula(f: Fonte) -> f32 {
        if matches!(f, Fonte::Titulo | Fonte::Leve) { 0.70 } else { 0.64 }
    }

    /// Quebra em linhas que cabem em `larg`. `\n` força quebra, e texto vazio não dá linha nenhuma. Gasta o mínimo
    /// de linhas e, entre os jeitos que restam, prefere as de comprimento parecido e as que acabam em ponto final.
    /// Nenhuma acaba em palavra que pede a seguinte: "um" desce com "Pé-Frio", e o começo de uma frase desce com
    /// ela.
    pub fn quebrar(&mut self, f: Fonte, tam: f32, t: &str, larg: f32) -> Vec<String> {
        self.linhas(f, tam, t, larg, None)
    }
    /// Para página pautada: cada linha vai até a beira, e as que continuam começam `recuo` para dentro.
    pub fn pautar(&mut self, f: Fonte, tam: f32, t: &str, larg: f32, recuo: f32) -> Vec<String> {
        self.linhas(f, tam, t, larg, Some(recuo))
    }

    fn linhas(&mut self, f: Fonte, tam: f32, t: &str, larg: f32, recuo: Option<f32>) -> Vec<String> {
        let mut linhas = vec![];
        for par in t.split('\n').filter(|_| !t.is_empty()) {
            // Onde cada palavra começa e acaba, em bytes e em pontos, se tudo fosse uma linha só.
            let mut pal = vec![(0, 0.0, 0, 0.0)];
            let mut x = 0.0;
            let mut it = par.char_indices().peekable();
            while let Some((i, c)) = it.next() {
                x += self.passo(f, c, it.peek().map(|p| p.1)) * tam;
                if c == ' ' {
                    pal.push((i + 1, x, i + 1, x));
                } else {
                    let ate = pal.last_mut().unwrap();
                    (ate.2, ate.3) = (i + c.len_utf8(), x);
                }
            }
            let palavra = |k: usize| &par[pal[k].0..pal[k].2];
            let ponto = |k: usize| palavra(k).ends_with(['.', '!', '?']);
            let pede = |k: usize| !palavra(k).ends_with([',', '.', ':', '!', '?']) && (palavra(k).chars().count() < 3 || PEDE.contains(&palavra(k)) || k > 0 && ponto(k - 1));
            // Para cada tanto de palavras, o custo do melhor jeito de quebrá-las e onde começa a última linha.
            let mut melhor = vec![(0.0, 0)];
            for n in 1..=pal.len() {
                let mut m = (f32::MAX, n - 1);
                for i in (0..n).rev() {
                    let cabe = larg - if i > 0 { recuo.unwrap_or(0.0) } else { 0.0 };
                    let w = pal[n - 1].3 - pal[i].1;
                    if w > cabe && i + 1 < n {
                        break;
                    }
                    let fim = n == pal.len();
                    let feio = match recuo {
                        None => (w / larg).powi(2) - if !fim && ponto(n - 1) { 0.3 } else { 0.0 },
                        Some(_) if fim => 0.0,
                        Some(_) => ((cabe - w) / larg).powi(2),
                    };
                    // Uma linha a mais pesa mais que qualquer feiura.
                    let custo = melhor[i].0 + 10.0 + feio + if !fim && pede(n - 1) { 1.0 } else { 0.0 };
                    if custo < m.0 {
                        m = (custo, i);
                    }
                }
                melhor.push(m);
            }
            let (primeira, mut n) = (linhas.len(), pal.len());
            while n > 0 {
                let i = melhor[n].1;
                linhas.insert(primeira, par[pal[i].0..pal[n - 1].2].to_string());
                n = i;
            }
        }
        linhas
    }

    /// Glifo pronto no mapa. `fase` é o quarto de pixel (0..4) em que a letra começa.
    pub fn glifo(&mut self, f: Fonte, c: char, px: u16, fase: u8) -> Glifo {
        if let Some(g) = self.glifos.get(&(f, c, px, fase)) {
            return *g;
        }
        let (mut m, mut b) = self.fontes[f as usize].rasterize(c, px as f32 * MAIS * ESCALA[f as usize]);
        let k = estreita(f, c);
        if k < 1.0 {
            let w = (m.width as f32 * k).ceil() as usize;
            b = (0..w * m.height).map(|i| b[i / w * m.width + i % w * m.width / w]).collect();
            (m.xmin, m.width) = ((m.xmin as f32 * k) as i32, w);
        }
        let n = MAIS as i32;
        // Canto da imagem grande em quartos de pixel, a partir da linha de base, com y para baixo.
        let (ox, oy) = (m.xmin + fase as i32, -(m.ymin + m.height as i32));
        let (x0, y0) = (ox.div_euclid(n), oy.div_euclid(n));
        let (w, h) = (((ox + m.width as i32 + n - 1).div_euclid(n) - x0) as u32, ((oy + m.height as i32 + n - 1).div_euclid(n) - y0) as u32);
        if m.width == 0 || m.height == 0 {
            self.glifos.insert((f, c, px, fase), Glifo::default());
            return Glifo::default();
        }
        if self.x + w + 1 > LADO {
            (self.x, self.y, self.alto) = (1, self.y + self.alto + 1, 0);
        }
        if self.y + h + 1 > LADO {
            // Encheu (janela mudou muito de tamanho): começa de novo. O texto deste quadro pode falhar.
            self.glifos.clear();
            self.bits.fill(0);
            (self.x, self.y, self.alto) = (1, 1, 0);
            self.sujo = Some((0, LADO));
        }
        for y in 0..m.height as i32 {
            for x in 0..m.width as i32 {
                let (dx, dy) = ((ox + x).div_euclid(n) - x0, (oy + y).div_euclid(n) - y0);
                let k = ((self.y + dy as u32) * LADO + self.x + dx as u32) as usize;
                // Soma de 16 amostras; a divisão antes da soma perde menos de 1 tom.
                self.bits[k] = self.bits[k].saturating_add((b[(y as usize) * m.width + x as usize] as f32 / 16.0 + 0.5) as u8);
            }
        }
        let g = Glifo { x: self.x, y: self.y, w, h, dx: x0 as f32, dy: y0 as f32 };
        self.x += w + 1;
        self.alto = self.alto.max(h);
        let (a, z) = self.sujo.unwrap_or((LADO, 0));
        self.sujo = Some((a.min(g.y), z.max(g.y + h)));
        self.glifos.insert((f, c, px, fase), g);
        g
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn mede_quebra_e_desenha() {
        let mut l = Letras::default();
        let inteiro = l.largura(Fonte::Texto, 20.0, "Eles só trabalham se você cutucar.");
        assert!((200.0..340.0).contains(&inteiro), "{inteiro}");
        let q = l.quebrar(Fonte::Texto, 20.0, "Eles só trabalham se você cutucar.", 120.0);
        assert!(q.len() >= 3 && q.iter().all(|t| l.largura(Fonte::Texto, 20.0, t) <= 120.0), "{q:?}");
        assert_eq!(q.join(" "), "Eles só trabalham se você cutucar.");
        // Sem palavra órfã, e os espaços e quebras de quem escreveu continuam lá.
        let q = l.quebrar(Fonte::Texto, 20.0, "Cuidado com esse dedo aí, dona Mão.", 250.0);
        assert!(q.len() == 2 && q[1].split(' ').count() > 1, "{q:?}");
        assert_eq!(l.quebrar(Fonte::Texto, 20.0, "a\n\nb", 100.0), ["a", "", "b"]);
        assert!(l.quebrar(Fonte::Texto, 20.0, "", 100.0).is_empty(), "frase vazia abriria um buraco na ficha");
        assert_eq!(l.quebrar(Fonte::Texto, 19.0, "Duas Meias-Finas, um Pé-Frio e um Chulé", 286.0), ["Duas Meias-Finas,", "um Pé-Frio e um Chulé"]);
        // Frase nova não fica pendurada no fim da linha: com lugar para as duas metades, a quebra é no ponto.
        assert_eq!(l.quebrar(Fonte::Texto, 20.0, "De dia, ponha longe dos outros. À noite, perto do vigia.", 392.0), ["De dia, ponha longe dos outros.", "À noite, perto do vigia."]);
        assert_eq!(l.quebrar(Fonte::Texto, 20.0, "Apaga lampião. Solte um vaga-lume nele com o botão direito.", 270.0), ["Apaga lampião.", "Solte um vaga-lume nele", "com o botão direito."]);
        // Na pauta a linha vai até a beira, e a continuação cabe no que sobra do recuo.
        let q = l.pautar(Fonte::Texto, 20.0, "Serelepe pendurou a sineta. Desde então, ninguém fala com Serelepe.", 440.0, 18.0);
        assert_eq!(q, ["Serelepe pendurou a sineta. Desde então, ninguém fala", "com Serelepe."]);
        // O hífen do título é mais curto que um "e", no passo e no desenho.
        assert!(l.passo(Fonte::Titulo, '-', None) < 0.8 * l.passo(Fonte::Titulo, 'e', None) && l.glifo(Fonte::Titulo, '-', 60, 0).w < l.glifo(Fonte::Titulo, 'e', 60, 0).w);
        // Algarismo alto: todos assentam na linha e têm a mesma altura.
        for f in [Fonte::Texto, Fonte::Forte] {
            let g: Vec<Glifo> = ('0'..='9').map(|c| l.glifo(f, c, 60, 0)).collect();
            assert!(g.iter().all(|a| a.h > 30 && a.h.abs_diff(g[1].h) <= 3 && (a.dy + a.h as f32).abs() <= 2.0), "algarismo desce da linha em {f:?}: {g:?}");
        }
        // O par "Vó" aproxima as letras.
        assert!(l.largura(Fonte::Texto, 100.0, "Vó") < l.largura(Fonte::Texto, 100.0, "V") + l.largura(Fonte::Texto, 100.0, "ó") - 0.5);
        for c in "áàâãéêíóôõúçÁÉÍÓÚÇÃÕ“”–•×".chars() {
            for f in [Fonte::Titulo, Fonte::Leve, Fonte::Texto, Fonte::Forte] {
                let g = l.glifo(f, c, 32, 1);
                assert!(g.w > 2 && g.h > 1, "{c} vazio em {f:?}");
                let soma: u32 = (0..g.h).flat_map(|y| (0..g.w).map(move |x| (x, y))).map(|(x, y)| l.bits[((g.y + y) * LADO + g.x + x) as usize] as u32).sum();
                assert!(soma > 400, "{c} apagado em {f:?}: {soma}");
            }
        }
    }
}
