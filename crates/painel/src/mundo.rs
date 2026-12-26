//! O que fica preso à vila: balões, remendos do cochilo e da obra, dica ao lado da mão, ícone que voa até a
//! fita e a faixa das grandes notícias.
use crate::hud::Arranjo;
use crate::pecas::*;
use crate::{Alvo, Painel, Vista, frases};
use forja::material::Mat;
use glam::{Vec3, vec3};
use simula::{Fazer, Mundo, Preso, Recurso, Tipo, Tom};
use som::Efeito;
use tela::*;

const VOO: f32 = 0.7;
const FAIXA: f32 = 3.5;
/// Segundos parada em cima de alguma coisa até a dica aparecer.
const DEMORA: f32 = 0.22;

pub struct Fala {
    g: u32,
    texto: String,
    t: f32,
    dura: f32,
    /// Lugar em que o balão estava, para ele não pular de um lado para o outro.
    onde: usize,
}
pub struct Voo {
    r: usize,
    n: u32,
    de: Vec3,
    /// Ponto da tela de onde saiu.
    saiu: Option<Vec2>,
    t: f32,
}
pub struct Faixa {
    titulo: String,
    sub: String,
    tom: Tom,
    t: f32,
}

/// Do mundo para a tela, em pontos. `None` atrás da câmera ou longe da janela.
fn na_tela(t: &Tela, v: &Vista, p: Vec3) -> Option<Vec2> {
    let q = v.camera.na_tela(p, t.w / t.h)?.0 * vec2(t.w, t.h);
    ret(-40.0, -40.0, t.w + 80.0, t.h + 80.0).tem(q).then_some(q)
}
fn topo(t: &Tela, v: &Vista, a: Alvo) -> Option<Vec2> {
    v.topos.iter().find(|x| x.0 == a).and_then(|x| na_tela(t, v, x.1))
}

/// Dois retângulos encostados, contando 6 pontos de respiro.
fn toca(a: Ret, b: Ret) -> bool {
    a.x < b.dir() + 6.0 && b.x < a.dir() + 6.0 && a.y < b.baixo() + 6.0 && b.y < a.baixo() + 6.0
}

/// Acha lugar para um balão de tamanho `tam` preso em `cabeca`: em cima, embaixo e um pouco para cada
/// lado, dentro de `area` e sem tocar em `ocupados`. Tenta primeiro o lugar `antes`.
fn acomodar(cabeca: Vec2, tam: Vec2, area: Ret, ocupados: &[Ret], antes: usize) -> Option<(usize, Ret)> {
    let lado = (tam.x * 0.5 - 34.0).max(0.0);
    let tenta = |k: usize| {
        let x = cabeca.x + [0.0, lado * 0.6, -lado * 0.6, lado, -lado][k % 5];
        let y = if k < 5 { cabeca.y - 20.0 - tam.y } else { cabeca.y + 74.0 };
        let r = ret(x - tam.x * 0.5, y, tam.x, tam.y);
        let dentro = r.x >= area.x && r.y >= area.y && r.dir() <= area.dir() && r.baixo() <= area.baixo();
        (dentro && !ocupados.iter().any(|o| toca(r, *o))).then_some((k, r))
    };
    std::iter::once(antes).chain(0..10).find_map(tenta)
}

impl Painel {
    /// O que a fita mostra: o estoque menos o que ainda está no ar. Gasto aparece na hora.
    pub(crate) fn mostra(&self, estoque: &[u32; 5]) -> [u32; 5] {
        std::array::from_fn(|k| estoque[k].saturating_sub(self.voos.iter().filter(|x| x.r == k).map(|x| x.n).sum()))
    }
    pub(crate) fn falar(&mut self, g: u32, texto: &str) {
        self.falas.retain(|f| f.g != g);
        if self.falas.len() >= 4 {
            self.falas.remove(0);
        }
        self.falas.push(Fala { g, texto: texto.into(), t: 0.0, dura: frases::leitura(texto), onde: 0 });
    }
    pub(crate) fn ganhar(&mut self, m: &Mundo, r: Recurso, n: u32, p: Vec2, alto: f32) {
        self.voos.push(Voo { r: r as usize, n, de: vec3(p.x, m.mapa.altura(p) + alto, p.y), saiu: None, t: 0.0 });
    }
    pub(crate) fn anunciar(&mut self, titulo: &str, sub: &str, tom: Tom) {
        self.faixas.push_back(Faixa { titulo: titulo.into(), sub: sub.into(), tom, t: 0.0 });
    }

    /// Remendos com anel, presos por um fio a quem cochila (linha amarela, a cor da luz) e ao que está em obra
    /// (linha crua). Balão desvia deles, e eles não passam por cima da interface nem saem pela metade da janela.
    pub(crate) fn marcas(&mut self, t: &mut Tela, v: &Vista) {
        let sono = v.m.gnomos.iter().filter(|g| g.fazer == Fazer::Cochilar).map(|g| (Alvo::Gnomo(g.id), g.sono, "ico_vagalume".to_string(), FITA));
        let obra = v.m.lugares.iter().filter(|l| !l.pronto()).map(|l| (Alvo::Lugar(l.id), l.obra, format!("obra_{:?}", l.tipo), LINHA));
        let hud = self.ocupados.len();
        for (quem, f, nome, linha) in sono.chain(obra) {
            let Some(p) = topo(t, v, quem) else { continue };
            let r = Ret::em_volta(p - vec2(0.0, 46.0), 62.0, 62.0);
            let cortado = r.x < 6.0 || r.y < 6.0 || r.dir() > t.w - 6.0 || r.baixo() > t.h - 6.0;
            if cortado || self.ocupados[..hud].iter().any(|o| toca(r, *o)) {
                continue;
            }
            let c = r.meio();
            t.cordao(c, p - vec2(3.0, 8.0), p + vec2(0.0, 6.0), 3.0, LINHA);
            t.pano(r, &Pano { sombra: 8.0, bisel: 4.0, ..feltro(cor(0x1E2B25, 1.0)).com(Forma::Redondo, 0.0) });
            // Do começo já se vê um ponto inteiro: sem ele o anel não se lê como medida.
            t.anel(c, 25.0, 2.6, f.max(0.1), linha, alfa(GIZ, 0.40));
            icone(t, Ret::em_volta(c, 38.0, 38.0), &nome);
            self.ocupados.push(r);
        }
    }

    pub(crate) fn baloes(&mut self, t: &mut Tela, v: &Vista) {
        let dt = if self.parado() { 0.0 } else { t.dt };
        let l = corpo(20.0, TINTA);
        let area = ret(12.0, 12.0, t.w - 24.0, t.h - 24.0);
        let mut ocupados = self.ocupados.clone();
        for f in &mut self.falas {
            f.t += dt;
            let Some(mut cabeca) = topo(t, v, Alvo::Gnomo(f.g)) else { continue };
            // Quem cochila tem o anel do vaga-lume em cima da cabeça.
            if v.m.gnomo(f.g).is_some_and(|g| g.fazer == Fazer::Cochilar) {
                cabeca.y -= 80.0;
            }
            let linhas = t.quebrar(&l, &f.texto, 250.0);
            let w = linhas.iter().map(|s| t.largura(&l, s)).fold(40.0, f32::max) + 40.0;
            let Some((k, r)) = acomodar(cabeca, vec2(w, linhas.len() as f32 * 26.0 + 22.0), area, &ocupados, f.onde) else { continue };
            f.onde = k;
            ocupados.push(r);
            let entra = (f.t / 0.14).min(1.0);
            let some = ((f.dura - f.t) / 0.18).clamp(0.0, 1.0);
            t.grupo(entra * some, vec2(0.0, 8.0 * (1.0 - entra)), |t| {
                t.pano(r, &Pano { sombra: 9.0, bisel: 3.0, ..papel().com(Forma::Balao(cabeca.x - r.meio().x, if k < 5 { 17.0 } else { -17.0 }), 18.0) });
                for (i, s) in linhas.iter().enumerate() {
                    t.texto(vec2(r.meio().x, r.y + 30.0 + i as f32 * 26.0), &l.meio(), s);
                }
            });
        }
        self.falas.retain(|f| f.t < f.dura);
    }

    /// Ícones a caminho da fita. Só ao pousar o número cresce e o som toca.
    pub(crate) fn voar(&mut self, t: &mut Tela, v: &Vista, a: &Arranjo, escondido: bool) {
        let (tw, th) = (t.w, t.h);
        for x in &mut self.voos {
            x.t += t.dt;
            let f = (x.t / VOO).min(1.0);
            let saiu = *x.saiu.get_or_insert_with(|| v.camera.na_tela(x.de, tw / th).map_or(vec2(tw * 0.5, th * 0.5), |q| (q.0 * vec2(tw, th)).clamp(Vec2::splat(30.0), vec2(tw - 30.0, th - 30.0))));
            if f >= 1.0 {
                self.sons.push([Efeito::GanhaLenha, Efeito::GanhaCogumelo, Efeito::GanhaTralha, Efeito::GanhaLume, Efeito::FeGanha][x.r]);
            } else if !escondido {
                let alvo = vec2(a.trecho[x.r].x + 27.0 * a.escala, a.trecho[x.r].meio().y);
                // Sai devagar, faz um arco e chega depressa.
                let e = f * f * (3.0 - 2.0 * f);
                let p = saiu.lerp(alvo, e) - vec2(0.0, (e * std::f32::consts::PI).sin() * 70.0);
                let lado = 56.0 - 12.0 * e;
                t.no_topo(|t| icone(t, Ret::em_volta(p, lado, lado), RECURSO[x.r]));
            }
        }
        self.voos.retain(|x| x.t < VOO);
    }

    /// Faixa de feltro no alto da tela, uma por vez.
    pub(crate) fn faixa(&mut self, t: &mut Tela, a: &Arranjo) {
        let dt = if self.parado() { 0.0 } else { t.dt };
        let Some(q) = self.faixas.front_mut() else { return };
        q.t += dt;
        let (l1, l2) = (Letra { bordado: 0.10, ..titulo(50.0, GIZ).meio() }, corpo(23.0, GIZ).meio());
        let entra = 1.0 - (1.0 - (q.t / 0.22).min(1.0)).powi(3);
        let some = ((FAIXA - q.t) / 0.20).clamp(0.0, 1.0);
        // Entre a fita e a etiqueta do desejo; se não couber, desce e fica à esquerda da meia listrada.
        let teto = a.coluna.0.x - 32.0;
        let (l1, l2) = (cabe(t, l1, &q.titulo, teto - 190.0), cabe(t, l2, &q.sub, teto - 190.0));
        let w = (t.largura(&l1, &q.titulo).max(t.largura(&l2, &q.sub)) + 190.0).clamp(520.0, teto);
        let h = if q.sub.is_empty() { 92.0 } else { 130.0 };
        let meio = t.w * 0.5;
        let c = if meio + w * 0.5 + 16.0 < a.desejo.0.x { vec2(meio, a.fita.baixo() + 20.0) } else { vec2(meio.min(teto + 16.0 - w * 0.5), (t.h * 0.225).max(236.0)) } + vec2(0.0, h * 0.5);
        let r = Ret::em_volta(c, w * (0.45 + 0.55 * entra), h);
        let fundo = match q.tom {
            Tom::Bom => MUSGO,
            Tom::Calmo => cor(0x35506F, 1.0),
            Tom::Perigo => BRASA,
        };
        t.grupo(entra.min(some), Vec2::ZERO, |t| {
            t.pano(r, &Pano { sombra: 22.0, bisel: 6.0, ladrilho: 260.0, ..feltro(fundo).com(Forma::Fita(38.0), 3.0).costurado(LINHA, 11.0, 13.0, 2.8) });
            t.opaco *= ((entra - 0.6) / 0.4).clamp(0.0, 1.0);
            let y = if q.sub.is_empty() { c.y + 17.0 } else { c.y + 5.0 };
            t.texto(vec2(c.x, y), &l1, &q.titulo);
            t.texto(vec2(c.x, y + 33.0), &l2, &q.sub);
        });
        if q.t >= FAIXA {
            self.faixas.pop_front();
        }
    }

    /// Com a obra na mão: o que cada botão faz e quanto custa. O motivo de não caber vai junto da mão.
    pub(crate) fn previa(&mut self, t: &mut Tela, v: &Vista, tipo: Tipo, cabe_ali: Result<(), &'static str>) {
        let (ln, lt) = (titulo(28.0, GIZ), corpo(20.0, GIZ));
        let frase = format!("{} Q e E giram. Botão direito desiste.", if cabe_ali.is_ok() { "Clique ergue." } else { "Aqui não dá." });
        let (wn, custo) = (t.largura(&ln, tipo.nome()), Preco::novo(t, v.m.custo(tipo), 24.0, 400.0));
        // Largura redonda, para a tira não tremer quando a frase troca.
        let w = 112.0 + (wn + 28.0 + custo.larg).max((t.largura(&lt, &frase) / 24.0).ceil() * 24.0) + 28.0;
        let r = ret((t.w - w) * 0.5, t.h - 20.0 - 92.0, w, 92.0);
        t.pano(r, &Pano { sombra: 16.0, ..feltro(PINHO).com(Forma::Caixa, 12.0).costurado(LINHA, 8.0, 10.0, 2.0) });
        icone(t, ret(r.x + 16.0, r.y + 6.0, 80.0, 80.0), &format!("obra_{tipo:?}"));
        t.texto(vec2(r.x + 112.0, r.y + 41.0), &ln, tipo.nome());
        custo.pintar(t, vec2(r.x + 112.0 + wn + 28.0, r.y + 31.0), &v.m.estoque, [GIZ, BRASA_NO_ESCURO]);
        t.texto(vec2(r.x + 112.0, r.y + 71.0), &lt, &frase);
        t.tapar(r);
        if let (Err(motivo), false) = (cabe_ali, t.ocupada) {
            aviso_na_mao(t, motivo);
        }
    }

    /// Dica do que está debaixo da mão, ou do que acontece ao soltar quem ela segura.
    pub(crate) fn dica_da_mao(&mut self, t: &mut Tela, v: &Vista) {
        if t.ocupada || v.previa.is_some() {
            return;
        }
        self.mirado = (v.sobre, if self.mirado.0 == v.sobre { self.mirado.1 + t.dt } else { 0.0 });
        let m = v.m;
        let lugar = match v.sobre {
            Some(Alvo::Lugar(id)) => m.lugar(id),
            _ => None,
        };
        match m.mao.first() {
            Some(Preso::Gnomo(id)) => {
                if let Some(g) = m.gnomo(*id) {
                    dica(t, &format!("Soltar {}", g.nome), &frases::soltar(m, g, lugar));
                }
            }
            Some(Preso::Ladrao(id)) => {
                let ja_apanhou = m.ladroes.iter().any(|l| l.id == *id && l.coragem <= 0.0);
                dica(t, "Arremesse", if ja_apanhou { "Já apanhou. Quando cair, só foge." } else { "Solte com a mão em movimento. Caiu, vai para a estaca." });
            }
            // De passagem a dica não pisca, e a ficha aberta já diz o que ela diria.
            None => match v.sobre.filter(|a| self.mirado.1 > DEMORA && v.escolhido != Some(*a)) {
                Some(Alvo::Gnomo(id)) => {
                    if let Some(g) = m.gnomo(id) {
                        dica(t, &g.nome, &frases::fazendo(m, g));
                    }
                }
                Some(Alvo::Ladrao(id)) => {
                    if let Some(l) = m.ladroes.iter().find(|l| l.id == id) {
                        dica(t, l.meia.nome(), frases::ladrao(l));
                    }
                }
                Some(Alvo::Lugar(_)) => {
                    if let Some(l) = lugar {
                        dica(t, l.tipo.nome(), format!("{} {}", frases::estado(m, l), frases::uso(m, l)).trim());
                    }
                }
                None => {}
            },
        }
    }
}

/// Motivo de não caber, colado na mão: feltro na cor de atenção e um X costurado.
fn aviso_na_mao(t: &mut Tela, motivo: &str) {
    let l = forte(20.0, GIZ);
    let r = junto_da_mao(t.rato.p, vec2(t.w, t.h), vec2(t.largura(&l, motivo) + 66.0, 44.0));
    t.no_topo(|t| {
        t.pano(r, &Pano { bisel: 3.0, ..Pano::novo(BRASA, Some(Mat::Feltro)).com(Forma::Picote(3.0, 7.0), 4.0) });
        let c = vec2(r.x + 27.0, r.meio().y);
        for d in [vec2(7.0, 7.0), vec2(7.0, -7.0)] {
            t.cordao(c - d, c, c + d, 4.0, GIZ);
        }
        t.texto_em(ret(r.x + 48.0, r.y, 0.0, r.h), &l, motivo);
    });
}

#[cfg(test)]
mod testes {
    use super::*;
    use simula::Moldes;

    #[test]
    fn o_que_voa_mais_o_que_a_fita_mostra_da_o_estoque() {
        let m = Mundo::novo(3, Moldes::de_teste());
        let mut p = Painel::novo();
        let mut estoque = [10, 8, 0, 2, 5];
        for (r, n) in [(Recurso::Lenha, 3), (Recurso::Lenha, 2), (Recurso::Fe, 1)] {
            estoque[r as usize] += n;
            p.ganhar(&m, r, n, Vec2::ZERO, 1.0);
        }
        assert_eq!(p.mostra(&estoque), [10, 8, 0, 2, 5], "o número subiu antes do ícone pousar");
        // Gastou no meio do voo: some na hora e nunca fica negativo.
        estoque[0] = 4;
        assert_eq!(p.mostra(&estoque)[0], 0);
        p.voos.clear();
        assert_eq!(p.mostra(&estoque), estoque);
    }

    #[test]
    fn balao_desvia_da_interface_e_fica_na_tela() {
        let area = ret(12.0, 12.0, 1896.0, 1056.0);
        let tam = vec2(240.0, 70.0);
        let fita = ret(0.0, 0.0, 700.0, 80.0);
        let livre = |c: Vec2, o: &[Ret]| acomodar(c, tam, area, o, 0);
        assert_eq!(livre(vec2(900.0, 500.0), &[]).unwrap().0, 0);
        // Cabeça logo abaixo da fita: o balão vai para baixo dela.
        let (k, r) = livre(vec2(400.0, 130.0), &[fita]).unwrap();
        assert!(k >= 5 && r.y > 130.0);
        // Encostado na borda: anda de lado.
        assert!(livre(vec2(60.0, 500.0), &[]).unwrap().1.x >= area.x);
        // Sem lugar nenhum: não desenha.
        assert!(livre(vec2(900.0, 500.0), &[ret(0.0, 0.0, 1920.0, 1080.0)]).is_none());
    }
}
