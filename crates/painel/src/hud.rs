//! Beira da tela durante a partida: fita métrica, bastidor com a etiqueta do desejo amarrada nele, meia
//! listrada, avisos e as ferramentas de baixo.
use crate::pecas::*;
use crate::{Aberto, Ferramenta, Folha, Painel, Pedido, Vista, frases, rolo};
use forja::material::Mat;
use simula::{Parte, Recurso, Tempo, Tom};
use som::Efeito;
use std::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_2, FRAC_PI_4, PI, TAU};
use tela::*;

/// Aro do bastidor por fora.
const ARO: f32 = 74.0;
/// Avisos na tela ao mesmo tempo e segundos que cada um leva para entrar e para sair.
const AVISOS: usize = 3;
const ENTRA: f32 = 0.18;
const SAI: f32 = 0.25;
/// Segundos que o desejo atendido fica na etiqueta, riscado.
const ATENDIDO: f32 = 1.1;
/// Altura do "Depois", pendurado debaixo da etiqueta.
const DEPOIS: f32 = 32.0;

/// Onde cada peça fica, em pontos. Conta pura, para o teste conferir que nada se encosta. Tudo mora nos
/// cantos: o meio da tela é da vila, da faixa e do pé onde se lê o que a mão está fazendo.
pub struct Arranjo {
    pub fita: Ret,
    /// Aviso de tempo parado: no meio, ou encostado na etiqueta do desejo quando a janela é estreita.
    pub quieto: Ret,
    /// Um por recurso, na ordem de `Recurso`; da esquerda para a direita eles seguem `ORDEM`.
    pub trecho: [Ret; 5],
    /// Encolhe o que vai na fita quando a janela é estreita.
    pub escala: f32,
    pub bastidor: Vec2,
    pub dia: Ret,
    /// Canto de cima à esquerda e largura do que cresce com o texto: etiqueta do desejo e coluna da direita.
    pub desejo: (Vec2, f32),
    pub coluna: (Vec2, f32),
    /// Rolo de obras e livro.
    pub ferramentas: [Ret; 2],
    pub dormir: Ret,
    /// Opções, pausa e arrumar a vila, da direita para a esquerda.
    pub remendos: [Vec2; 3],
    pub ficha: Ret,
}

pub fn arranjo(w: f32, h: f32) -> Arranjo {
    let bastidor = vec2(w - 106.0, 14.0 + ARO);
    let larg = (w * 0.27).clamp(290.0, 372.0);
    let desejo = vec2(bastidor.x - ARO - 32.0 - larg, 26.0);
    // Cinco trechos; o do vaga-lume leva quase dois, por causa do "faltam 4". Depois, a ponta de metal.
    let l = ((desejo.x - 66.0) / 5.9).clamp(60.0, 126.0);
    let escala = (l / 126.0).clamp(0.62, 1.0);
    let alto = 62.0 * escala.max(0.8);
    let (mut x, mut trecho) = (14.0, [ret(0.0, 0.0, 0.0, 0.0); 5]);
    for k in ORDEM {
        let w = if k == Recurso::Vagalume as usize { l * 1.9 } else { l };
        trecho[k] = ret(x, 16.0, w, alto);
        x += w;
    }
    Arranjo {
        fita: ret(-30.0, 16.0, x + 66.0, alto),
        quieto: ret((w * 0.5 - 118.0).min(desejo.x - 16.0 - 236.0), 16.0 + alto + 34.0, 236.0, 28.0),
        trecho,
        escala,
        bastidor,
        dia: ret(bastidor.x - 96.0, bastidor.y + ARO - 12.0, 192.0, 40.0),
        desejo: (desejo, larg),
        coluna: (vec2(w - 20.0 - 392.0, 206.0), 392.0),
        ferramentas: [ret(20.0, h - 92.0, 262.0, 72.0), ret(300.0, h - 92.0, 160.0, 72.0)],
        dormir: ret((w * 0.5 - 180.0).max(480.0), h - 80.0, 360.0, 60.0),
        remendos: [48.0, 116.0, 184.0].map(|x| vec2(w - x, h - 50.0)),
        ficha: ret(20.0, h - 108.0 - 330.0, 440.0, 330.0),
    }
}

/// Lugar do parafuso no aro: em cima, do lado da etiqueta.
fn parafuso(a: &Arranjo) -> Vec2 {
    a.bastidor - Vec2::splat((ARO + 1.0) * FRAC_1_SQRT_2)
}

pub struct Aviso {
    texto: String,
    tom: Tom,
    t: f32,
}

/// O desejo que está na etiqueta. O atendido espera um pouco antes de dar lugar ao próximo.
#[derive(Clone, Copy)]
pub struct Desejo {
    qual: usize,
    texto: &'static str,
    como: &'static str,
    feito: u32,
    meta: u32,
    fe: u32,
    /// Foi cumprido. Pedido que só deu a vez sai da etiqueta sem o risco vermelho.
    atendido: bool,
}
impl Desejo {
    /// A vila deu por atendido o pedido `k`. É este?
    pub(crate) fn conferir(&mut self, k: usize) {
        self.atendido |= self.qual == k;
    }
    /// Quanto da costura já foi feito. Desejo sem meta conta como atendido.
    fn fracao(&self) -> f32 {
        if self.meta == 0 { 1.0 } else { (self.feito as f32 / self.meta as f32).min(1.0) }
    }
}

impl Painel {
    pub(crate) fn avisar(&mut self, texto: &str, tom: Tom) {
        if !self.avisos.iter().any(|a| a.texto == texto) {
            // Perigo passa na frente de quem ainda não apareceu, menos de outro perigo.
            let perigo = self.avisos.iter().rposition(|a| a.tom == Tom::Perigo).map_or(0, |k| k + 1);
            let onde = if tom == Tom::Perigo { perigo.max(AVISOS - 1).min(self.avisos.len()) } else { self.avisos.len() };
            self.avisos.insert(onde, Aviso { texto: texto.into(), tom, t: 0.0 });
        }
    }

    /// `fora` de 0 a 1 tira tudo da tela no teatro e atrás de um painel grande.
    pub(crate) fn hud(&mut self, t: &mut Tela, v: &Vista, ped: &mut Vec<Pedido>, fora: f32) {
        let a = arranjo(t.w, t.h);
        self.ocupados.clear();
        if fora > 0.99 {
            return;
        }
        let pe = t.grupo(1.0, vec2(0.0, -230.0 * fora), |t| {
            self.fita(t, v, &a);
            let pe = self.etiqueta(t, v, &a, ped);
            bastidor(t, v, &a);
            pe
        });
        self.ocupados.extend([a.fita, ret(a.bastidor.x - ARO, 0.0, 2.0 * ARO, a.dia.y), a.dia]);
        self.ocupados.extend(a.remendos.map(|c| Ret::em_volta(c, 56.0, 56.0)));
        // Pedido comprido desce um pouco o que vem embaixo dele.
        let y = t.mola(id("coluna"), a.coluna.0.y.max(pe + 14.0), 12.0);
        t.grupo(1.0, vec2(430.0 * fora, 0.0), |t| self.coluna(t, v, vec2(a.coluna.0.x, y), a.coluna.1));

        // O rolo de obras e o que está na mão tomam o lugar das ferramentas e da ficha.
        let ocupado = self.rolo || v.previa.is_some() || v.arruma.is_some();
        let f = abre(t, "ferramentas", !ocupado).min(1.0 - fora);
        if f > 0.01 {
            t.grupo(f, vec2(0.0, 60.0 * (1.0 - f)), |t| self.ferramentas(t, v, &a, ped));
            self.ocupados.extend(a.ferramentas);
        }
        let quem = v.escolhido.filter(|_| !ocupado && fora < 0.5);
        let f = abre(t, "ficha", quem.is_some());
        if let Some(q) = quem {
            let alto = t.grupo(f, vec2(-60.0 * (1.0 - f), 0.0), |t| self.ficha(t, v, a.ficha, q, ped));
            self.ocupados.push(ret(a.ficha.x, a.ficha.baixo() - alto, a.ficha.w, alto));
        }
    }

    fn fita(&mut self, t: &mut Tela, v: &Vista, a: &Arranjo) {
        let (f, s) = (a.fita, a.escala);
        t.tapar(f);
        t.pano(f, &Pano { ladrilho: 340.0, relevo: 0.35, bisel: 3.0, raio: 3.0, sombra: 14.0, ..Pano::novo(FITA, Some(Mat::Cera)) });
        // Um centímetro tem dez riscos, e o maior começa o recurso seguinte.
        let passo = a.trecho[0].w / 10.0;
        for r in &a.trecho {
            for k in 0..(r.w / passo).round() as u32 {
                let (alto, grosso) = if k == 0 { (r.h * 0.34, 2.2) } else if k % 5 == 0 { (r.h * 0.20, 1.6) } else { (r.h * 0.12, 1.3) };
                t.liso(ret(r.x + k as f32 * passo - grosso * 0.5, r.y + 1.0, grosso, alto), 0.0, alfa(TINTA, 0.80));
            }
        }
        let ponta = ret(f.dir() - 32.0, f.y - 2.0, 34.0, f.h + 4.0);
        t.pano(ponta, &Pano { ladrilho: 160.0, relevo: 0.6, bisel: 5.0, raio: 4.0, sombra: 6.0, ..Pano::novo(LATAO, Some(Mat::Metal)) });
        for y in [0.27, 0.73] {
            t.pano(Ret::em_volta(vec2(ponta.meio().x, ponta.y + ponta.h * y), 9.0, 9.0), &Pano { bisel: 4.0, sombra: 3.0, ..Pano::novo(cor(0x8D6A2F, 1.0), Some(Mat::Metal)).com(Forma::Redondo, 0.0) });
        }

        let mostra = self.mostra(&v.m.estoque);
        let antes = self.antes.replace(mostra).unwrap_or(mostra);
        for (k, r) in a.trecho.iter().enumerate() {
            // O número que mudou cresce e volta, uma vez só.
            self.pulo[k] = if antes[k] != mostra[k] { 1.0 } else { (self.pulo[k] - t.dt / 0.18).max(0.0) };
            let lado = 44.0 * s;
            let y = r.meio().y + r.h * 0.07;
            icone(t, Ret::em_volta(vec2(r.x + 5.0 * s + lado * 0.5, y), lado, lado), RECURSO[k]);
            let x = r.x + 9.0 * s + lado;
            let l = titulo((35.0 * s).max(22.0) * (1.0 + 0.22 * self.pulo[k]), TINTA);
            let w = t.texto_em(ret(x, y, 0.0, 0.0), &l, &mostra[k].to_string());
            if k == Recurso::Vagalume as usize {
                let pede = frases::pede_luz(v.m);
                let (l, s) = (forte((19.0 * s).max(17.0), TINTA), frases::luz(mostra[k], pede, v.m.parte));
                let q = ret(x + w + 7.0, y - 13.0, t.largura(&l, &s) + 14.0, 26.0);
                // Faltar só vira remendo na cor de atenção no fim da tarde: de manhã ainda há o dia todo.
                if mostra[k] < pede && v.m.parte == Parte::Tarde {
                    t.pano(q, &Pano { sombra: 3.0, bisel: 3.0, ..feltro(BRASA).com(Forma::Picote(2.0, 5.0), 3.0) });
                    t.texto_em(q, &l.com_cor(GIZ).meio(), &s);
                } else if q.dir() < r.dir() {
                    t.texto_em(q, &l.meio(), &s);
                }
            }
            if t.em_cima(*r) {
                dica_de(t, *r, Recurso::TODOS[k].nome(), &frases::sobre(v.m, Recurso::TODOS[k]));
            }
        }
    }

    /// O desejo da vez. Atendido, é riscado com linha vermelha, sobe e só então desce o próximo. Devolve onde
    /// a etiqueta acaba.
    fn etiqueta(&mut self, t: &mut Tela, v: &Vista, a: &Arranjo, ped: &mut Vec<Pedido>) -> f32 {
        let (texto, feito, meta, fe) = v.m.desejo_atual();
        let novo = Desejo { qual: v.m.desejo, texto, como: v.m.desejo_como(), feito, meta, fe, atendido: false };
        let velho = self.desejo.filter(|d| d.qual != novo.qual && self.trocando < ATENDIDO + 0.25);
        let mostra = match velho {
            Some(d) if d.atendido => Desejo { feito: d.meta, ..d },
            // Ficou para depois: sobe na hora, do jeito que estava.
            Some(d) => {
                self.trocando = self.trocando.max(ATENDIDO);
                d
            }
            None => novo,
        };
        if velho.is_some() {
            self.trocando += t.dt;
        } else if self.trocando > 0.0 {
            self.trocando = 0.0;
            self.sons.push(Efeito::DesejoNovo);
        }
        self.desejo = Some(mostra);
        let f = abre(t, "desejo", self.trocando < ATENDIDO);
        let risco = if mostra.atendido { (self.trocando / 0.45).min(1.0) } else { 0.0 };
        let h = t.grupo(1.0, vec2(0.0, -230.0 * (1.0 - f)), |t| desejo(t, &mostra, a, risco));
        let mut pe = a.desejo.0.y + h;
        // Pedido que empaca pode esperar. No primeiro dia não: os pedidos dele ensinam a jogar.
        let g = abre(t, "adiar", velho.is_none() && v.m.dia > 1 && v.m.pode_adiar());
        if g > 0.01 {
            let q = ret(a.desejo.0.x + 24.0, pe - 4.0, 94.0, DEPOIS);
            if t.grupo(g, vec2(0.0, -DEPOIS * (1.0 - g)), |t| botao(t, id("adiar o pedido"), q, &Botao { tam: 18.0, ..Botao::novo("Depois", Corte::Linho) })) {
                ped.push(Pedido::Adiar);
            }
            if t.em_cima(q) {
                // A peça é a etiqueta com o botão: a dica sai embaixo dos dois e não tapa o pedido.
                dica_de(t, ret(a.desejo.0.x, a.desejo.0.y, a.desejo.1, q.baixo() - a.desejo.0.y), "Deixar para depois", "Vem outro pedido no lugar. Feito um dia, este ainda vale fé.");
            }
            pe += DEPOIS * g;
        }
        self.ocupados.push(ret(a.desejo.0.x, 0.0, a.desejo.1 + 24.0, pe));
        pe
    }

    /// Embaixo do bastidor: o bando e os avisos, um debaixo do outro.
    fn coluna(&mut self, t: &mut Tela, v: &Vista, canto: Vec2, w: f32) {
        let mut y = canto.y;
        let alerta = frases::bando(v.m);
        let f = abre(t, "bando", alerta.is_some());
        if let Some((nome, quem)) = alerta {
            let h = t.grupo(f, vec2(80.0 * (1.0 - f), 0.0), |t| meia_listrada(t, ret(canto.x, y, w, 0.0), &nome, &quem));
            self.ocupados.push(ret(canto.x, y, w, h));
            y += (h + 12.0) * f;
        }
        let f = abre(t, "sopa", v.m.sopa.is_some());
        if let Some(q) = v.m.sopa {
            let h = t.grupo(f, vec2(80.0 * (1.0 - f), 0.0), |t| self.sopa_da_vez(t, vec2(canto.x + 20.0, y), w - 20.0, q));
            self.ocupados.push(ret(canto.x + 20.0, y, w - 20.0, h));
            y += (h + 10.0) * f;
        }

        let dt = if self.parado() { 0.0 } else { t.dt };
        for (k, q) in self.avisos.iter_mut().take(AVISOS).enumerate() {
            // Só o de cima gasta o tempo de leitura; os outros entram e esperam a vez.
            if k == 0 || q.t < ENTRA {
                q.t += dt;
            }
            let entra = (q.t / ENTRA).min(1.0);
            let some = ((frases::leitura(&q.texto) - q.t) / SAI).clamp(0.0, 1.0);
            let h = t.grupo(entra * some, vec2(40.0 * (1.0 - entra), 0.0), |t| bilhete(t, vec2(canto.x + 20.0, y), w - 20.0, q));
            self.ocupados.push(ret(canto.x + 20.0, y, w - 20.0, h));
            // Quem sai encolhe, e os de baixo sobem para o lugar dele sem pular.
            y += (h + 10.0) * some;
        }
        self.avisos.retain(|q| q.t < frases::leitura(&q.texto));
    }

    fn ferramentas(&mut self, t: &mut Tela, v: &Vista, a: &Arranjo, ped: &mut Vec<Pedido>) {
        for (k, r) in a.ferramentas.into_iter().enumerate() {
            let i = ident("ferramenta", k as u32);
            let q = t.toque(i, r, true);
            let r = ergue(r, &q);
            foco(t, i, r, 12.0);
            let mut alto = 0.0;
            if k == 0 {
                rolo_fechado(t, r, q.calor);
                // Fica espetado até o rolo abrir e o jogador ver o que é.
                let f = abre(t, "da para erguer", rolo::livres(v.m) & !self.vistas != 0);
                alto = 14.0 * f;
                t.grupo(f, vec2(0.0, -10.0 * (1.0 - f)), |t| papelao(t, vec2(r.x + 50.0, r.y - 14.0), "Dá para erguer"));
            } else {
                caderno(t, r, q.calor);
            }
            if q.sobre {
                dica_de(t, ret(r.x, r.y - alto, r.w, r.h + alto), ["Obras, preços e o que falta.", "Moradores, crônica, bando e runas."][k], "");
            }
            match k {
                _ if !q.clicou => {}
                0 => {
                    self.rolo();
                    // Quem abre o rolo larga a ferramenta: a tira dela fica no mesmo canto.
                    if v.arruma.is_some() || v.previa.is_some() {
                        ped.push(Pedido::Arrumar(None));
                    }
                }
                _ => self.livro(Folha::Moradores),
            }
        }
        let f = abre(t, "dormir", v.m.noite_quieta());
        if f > 0.01 {
            self.ocupados.push(a.dormir);
            if t.grupo(f, vec2(0.0, 20.0 * (1.0 - f)), |t| botao(t, id("pular a noite"), a.dormir, &Botao { icone: "ico_lua", tecla: "N", ..Botao::novo("Dormir até de manhã", Corte::Principal) })) {
                ped.push(Pedido::PularNoite);
            }
        }
        for (c, nome, qual, frase, abre) in [
            (a.remendos[0], "ico_engrenagem", "Opções", "Som, imagem e tamanho da interface.", Some(Aberto::Opcoes { da_pausa: false })),
            (a.remendos[1], "ico_pausa", "Pausa", "A barra de espaço também pausa. Com obra na mão, ela para só o tempo.", Some(Aberto::Pausa)),
            (a.remendos[2], "ico_mover", "Arrumar a vila", "Muda as coisas de lugar, abre caminho e levanta morro. Tecla T.", None),
        ] {
            let q = remendo(t, id(nome), c, 28.0, nome);
            if q.sobre {
                dica_de(t, Ret::em_volta(c, 56.0, 56.0), qual, frase);
            }
            match abre {
                _ if !q.clicou => {}
                Some(a) => self.abrir(a),
                None => ped.push(Pedido::Arrumar(Some(Ferramenta::Mover))),
            }
        }
    }
}

/// Feltro do céu por hora do dia.
fn ceu(h: f32) -> Cor {
    const C: [(f32, u32); 9] = [(0.0, 0x2B3354), (4.8, 0x2B3354), (6.2, 0xD99A7C), (8.5, 0x93BBC6), (15.0, 0x93BBC6), (17.0, 0xE3A283), (18.8, 0xB06A6E), (20.4, 0x2B3354), (24.0, 0x2B3354)];
    let k = C.iter().rposition(|c| c.0 <= h).unwrap_or(0).min(C.len() - 2);
    misto(cor(C[k].1, 1.0), cor(C[k + 1].1, 1.0), (h - C[k].0) / (C[k + 1].0 - C[k].0))
}

fn bastidor(t: &mut Tela, v: &Vista, a: &Arranjo) {
    let (c, h) = (a.bastidor, v.m.relogio().rem_euclid(24.0));
    let roda = |raio: f32| Ret::em_volta(c, 2.0 * raio, 2.0 * raio);
    let tudo = ret(c.x - ARO, 0.0, 2.0 * ARO, a.dia.y);
    t.tapar(tudo);
    t.tapar(a.dia);
    t.pano(roda(ARO - 6.0), &Pano { sombra: 0.0, ..linho().com(Forma::Redondo, 0.0) });
    // O céu é um remendo no meio do linho, com o chão costurado por cima.
    const CEU: f32 = 51.0;
    let dia = (5.4..19.2).contains(&h);
    let noite = ((h - 12.0).abs() - 6.6).clamp(0.0, 1.0);
    let (chuva, neve) = v.m.queda();
    let cai = chuva.max(neve);
    let nublado = misto(cor(0x8A949B, 1.0), cor(0x303845, 1.0), noite);
    t.pano(roda(CEU), &Pano { sombra: 4.0, bisel: 3.0, ..feltro(misto(ceu(h), nublado, 0.8 * cai)).com(Forma::Redondo, 0.0) });
    for (x, y) in [(-31.0, -20.0), (-12.0, -36.0), (9.0, -18.0), (24.0, -33.0), (36.0, -9.0), (-22.0, -2.0)] {
        t.liso(Ret::em_volta(c + vec2(x, y), 3.0, 3.0), 1.5, alfa(GIZ, 0.9 * noite * (1.0 - cai)));
    }
    let f = if dia { (h - 5.4) / 13.8 } else { (h - 19.2).rem_euclid(24.0) / 10.2 };
    let astro = c + vec2((f * 2.0 - 1.0) * 31.0, 17.0 - (f * PI).sin() * 40.0);
    icone(t, Ret::em_volta(astro, 42.0, 42.0), if dia { "ico_sol" } else { "ico_lua" });
    for (x, y, dia, escuro) in [(-24.0, 14.0, 0x6F8C4E, 0x3A5340), (22.0, 23.0, 0x55733C, 0x2A4032)] {
        // Com neve no chão a colina embranquece.
        let campo = misto(misto(cor(dia, 1.0), cor(0xE4E8EA, 1.0), v.m.neve), cor(escuro, 1.0), noite * (1.0 - 0.6 * v.m.neve));
        t.pano(roda(CEU), &Pano { sombra: 3.0, bisel: 3.0, ..feltro(campo).com(Forma::Colina(x, y), 0.0) });
    }
    if cai > 0.02 {
        let nuvem = if chuva > neve { "ico_chuva" } else { "ico_neve" };
        t.grupo(cai, vec2(0.0, -10.0 * (1.0 - cai)), |t| icone(t, Ret::em_volta(c - vec2(0.0, 10.0), 66.0, 66.0), nuvem));
    }
    t.pano(roda(ARO), &Pano { sombra: 14.0, bisel: 5.0, ladrilho: 130.0, ..Pano::novo(MADEIRA, Some(Mat::Madeira)).com(Forma::Argola(ARO - 11.0), 0.0) });
    let latao = Pano { bisel: 3.0, sombra: 4.0, raio: 2.0, ladrilho: 120.0, giro: -FRAC_PI_4, ..Pano::novo(LATAO, Some(Mat::Metal)) };
    for (d, w, h) in [(0.0, 28.0, 14.0), (14.0, 13.0, 10.0)] {
        t.pano(Ret::em_volta(parafuso(a) + vec2(d, -d), w, h), &latao);
    }
    // O que já passou desta parte do dia, costurado, com o alfinete onde a linha está.
    let f = (v.m.hora / v.m.dura()).clamp(0.0, 1.0);
    t.anel(c, ARO - 17.0, 2.6, f, VERMELHA, alfa(TINTA2, 0.55));
    let (seno, cosseno) = (f * TAU).sin_cos();
    t.pano(Ret::em_volta(c + vec2(seno, -cosseno) * (ARO - 17.0), 12.0, 12.0), &Pano { bisel: 5.0, sombra: 5.0, relevo: 0.0, ..Pano::novo(VERMELHA, Some(Mat::Cera)).com(Forma::Redondo, 0.0) });
    // De tarde já se sabe o tempo de amanhã: se vem chuva ou neve, um remendo pregado no aro avisa.
    let vem = (v.m.parte >= Parte::Tarde && v.m.amanha != Tempo::Sol).then_some(if v.m.amanha == Tempo::Chuva { "ico_chuva" } else { "ico_neve" });
    let f = abre(t, "amanha", vem.is_some());
    if let Some(nome) = vem {
        let p = c + vec2(ARO, -ARO) * FRAC_1_SQRT_2;
        t.grupo(f, Vec2::ZERO, |t| {
            t.pano(Ret::em_volta(p, 46.0, 46.0), &Pano { sombra: 6.0, bisel: 3.0, ..feltro(cor(0x35506F, 1.0)).com(Forma::Redondo, 0.0).costurado(LINHA, 4.0, 6.0, 1.4) });
            icone(t, Ret::em_volta(p, 36.0, 36.0), nome);
        });
    }

    t.pano(a.dia, &Pano { sombra: 10.0, ..linho().com(Forma::Caixa, 4.0).costurado(BARRA, 6.0, 7.0, 1.6) });
    let (s1, s2) = (format!("Dia {}", v.m.dia), v.m.parte.nome());
    let l1 = titulo(25.0, TINTA);
    let w1 = t.largura(&l1, &s1);
    let l2 = cabe(t, corpo(20.0, TINTA), s2, a.dia.w - 37.0 - w1);
    let x = a.dia.meio().x - (w1 + 9.0 + t.largura(&l2, s2)) * 0.5;
    t.texto_em(ret(x, a.dia.y, 0.0, a.dia.h), &l1, &s1);
    t.texto_em(ret(x + w1 + 9.0, a.dia.y, 0.0, a.dia.h), &l2, s2);
    if t.em_cima(tudo) || t.em_cima(a.dia) {
        let resta = (v.m.dura() - v.m.hora).max(0.0) as u32;
        let resta = if resta >= 60 { format!("{} min {} s", resta / 60, resta % 60) } else { format!("{resta} s") };
        dica_de(t, ret(a.dia.x, 0.0, a.dia.w, a.dia.baixo()), &format!("{s2}, por mais {resta}"), &format!("{} {}", frases::parte(v.m), frases::ceu(v.m)));
    }
}

/// Etiqueta de papelão amarrada ao parafuso do bastidor. `risco` de 0 a 1 é quanto a linha já correu por
/// cima do pedido atendido. Devolve a altura.
fn desejo(t: &mut Tela, d: &Desejo, a: &Arranjo, risco: f32) -> f32 {
    let (p, w) = a.desejo;
    let (x, larg) = (p.x + 24.0, w - 84.0);
    let (lp, lc) = (forte(23.0, TINTA), corpo(18.0, TINTA));
    let (pedido, como) = (t.quebrar(&lp, d.texto, larg), t.quebrar(&lc, d.como, larg));
    let conta = d.meta > 1;
    let r = ret(p.x, p.y, w, 48.0 + pedido.len() as f32 * 27.0 + como.len() as f32 * 22.0 + if conta { 36.0 } else { 0.0 });
    let furo = vec2(r.dir() - 30.0 * 0.95, r.meio().y);
    t.pano(r, &Pano { cor: cor(0xCDA36B, 1.0), trama: 0.6, sombra: 14.0, giro: PI, ..papel().com(Forma::Etiqueta(30.0, 7.0), 7.0) });
    t.pano(Ret::em_volta(furo, 25.0, 25.0), &Pano { sombra: 3.0, bisel: 3.0, ladrilho: 90.0, ..Pano::novo(LATAO, Some(Mat::Metal)).com(Forma::Argola(7.0), 0.0) });
    let no = parafuso(a);
    t.cordao(furo + vec2(0.0, 1.0), vec2((furo.x + no.x) * 0.5, furo.y.max(no.y) + 26.0), no, 4.0, LINHA);

    let mut y = r.y + 27.0;
    t.texto(vec2(x, y), &forte(17.0, TINTA), "A vila pede");
    let (l, n) = (titulo(24.0, TINTA), d.fe.to_string());
    let px = x + larg - t.largura(&l, &n);
    t.texto(vec2(px, y + 2.0), &l, &n);
    icone(t, ret(px - 33.0, y - 21.0, 28.0, 28.0), "ico_fe");
    y += 28.0;
    for (k, s) in pedido.iter().enumerate() {
        let w = t.texto(vec2(x, y), &lp, s);
        t.fio(ret(x - 4.0, y - 9.5, w + 8.0, 5.0), risco * pedido.len() as f32 - k as f32, VERMELHA, NADA);
        y += 27.0;
    }
    y -= 4.0;
    for s in &como {
        t.texto(vec2(x, y), &lc, s);
        y += 22.0;
    }
    // Pedido que se faz de uma vez não precisa de conta. A costura corre numa tira de pano grampeada no papelão.
    if conta {
        let tira = ret(x, y - 8.0, larg - 76.0, 22.0);
        t.pano(tira, &Pano { sombra: 3.0, bisel: 2.0, raio: 3.0, ..linho() });
        let f = t.mola(ident("feito", d.qual as u32), d.fracao(), 8.0);
        t.fio(ret(tira.x + 9.0, tira.y + 7.0, tira.w - 18.0, 8.0), f, VERMELHA, alfa(TINTA2, 0.45));
        t.texto_em(ret(tira.dir() + 12.0, tira.meio().y, 0.0, 0.0), &forte(19.0, TINTA), &format!("{} de {}", d.feito, d.meta));
    }
    t.tapar(r);
    if t.em_cima(r) {
        dica_de(t, r, &format!("Rende {} de fé", d.fe), "Fé vira runa na pedra.");
    }
    r.h
}

/// O bando deixa uma meia estendida debaixo do bastidor: listra quer dizer perigo e não aparece em mais
/// nenhum lugar. O recado vai no cano; do pé, que desce na ponta, alguém espia.
fn meia_listrada(t: &mut Tela, r: Ret, nome: &str, quem: &str) -> f32 {
    const PUNHO: f32 = 50.0;
    const PE: f32 = 92.0;
    const DESCE: f32 = 74.0;
    const CALCANHAR: f32 = 42.0;
    const ROXO: u32 = 0x43293C;
    const VERMELHO: u32 = 0xC8452F;
    const CREME: u32 = 0xEADFC4;
    let (l1, l2) = (forte(20.0, GIZ), corpo(19.0, GIZ));
    let larg = r.w - PUNHO - 14.0 - CALCANHAR;
    let (a, b) = (t.quebrar(&l1, nome, larg), t.quebrar(&l2, quem, larg));
    let r = ret(r.x, r.y, r.w, 24.0 + (a.len() + b.len()) as f32 * 25.0 + DESCE);
    let malha = |c: u32| Pano { ladrilho: 46.0, relevo: 0.8, bisel: 7.0, sombra: 0.0, ..Pano::novo(cor(c, 1.0), Some(Mat::Trico)).com(Forma::Meia(PE, DESCE), 12.0) };
    t.pano(r, &Pano { sombra: 14.0, ..malha(ROXO) });
    // Punho, listras do pé, bico e calcanhar: a mesma meia em outra lã.
    let (pe, fundo) = (r.dir() - PE - 8.0, r.baixo());
    let faixa = |x: f32, w: f32, c: u32| (ret(r.x + x, r.y, w, r.h), c);
    let volta = |y: f32, h: f32, c: u32| (ret(pe, fundo - y, PE + 16.0, h), c);
    let quina = ret(r.dir() - CALCANHAR, r.y, CALCANHAR, CALCANHAR);
    for (q, c) in [faixa(0.0, 22.0, CREME), faixa(22.0, 10.0, VERMELHO), faixa(38.0, 7.0, CREME), volta(33.0, 6.0, CREME), volta(22.0, 24.0, VERMELHO), (quina, VERMELHO)] {
        t.recortado(q, |t| t.pano(r, &malha(c)));
    }
    // Uma argola na lã do cano devolve o que passou do arco do calcanhar.
    t.recortado(quina, |t| t.pano(Ret::em_volta(vec2(r.dir(), r.y), 3.0 * CALCANHAR, 3.0 * CALCANHAR), &Pano { bisel: 0.0, ..malha(ROXO).com(Forma::Argola(CALCANHAR), 0.0) }));
    let c = vec2(r.dir() - PE * 0.5, fundo - 57.0);
    t.pano(Ret::em_volta(c, 62.0, 34.0), &Pano { sombra: 0.0, bisel: 4.0, ..feltro(cor(0x1C1016, 1.0)).com(Forma::Caixa, 17.0).costurado(LINHA, 1.5, 5.0, 2.0) });
    for x in [-12.0, 12.0] {
        let olho = c + vec2(x, 0.0);
        t.pano(Ret::em_volta(olho, 18.0, 18.0), &Pano { bisel: 5.0, sombra: 0.0, relevo: 0.0, ..Pano::novo(cor(0xF4C93E, 1.0), Some(Mat::Cera)).com(Forma::Redondo, 0.0) });
        t.liso(Ret::em_volta(olho + vec2(-2.5, 1.0), 6.0, 8.0), 3.0, TINTA);
    }
    let mut y = r.y + 30.0;
    for (l, linhas) in [(l1, a), (l2, b)] {
        for s in linhas {
            t.texto(vec2(r.x + PUNHO + 12.0, y), &l, &s);
            y += 25.0;
        }
    }
    t.tapar(r);
    r.h
}

/// Recorte de papel de molde preso por um alfinete, que é verde na notícia boa. Perigo vem costurado na cor de
/// atenção.
fn bilhete(t: &mut Tela, p: Vec2, w: f32, q: &Aviso) -> f32 {
    let l = corpo(19.0, TINTA);
    let linhas = t.quebrar(&l, &q.texto, w - 64.0);
    let r = ret(p.x, p.y, w, 21.0 + linhas.len() as f32 * 24.0);
    let perigo = q.tom == Tom::Perigo;
    let folha = Pano { bisel: 2.0, sombra: 10.0, ..papel().com(Forma::Caixa, 3.0) };
    t.pano(r, &if perigo { folha.costurado(BRASA, 5.0, 7.0, 2.2) } else { folha });
    for (k, s) in linhas.iter().enumerate() {
        t.texto(vec2(r.x + 48.0, r.y + 27.0 + k as f32 * 24.0), &l, s);
    }
    let c = vec2(r.x + 24.0, r.y + 22.0);
    if perigo {
        t.texto_em(ret(r.x + 26.0, r.y, 0.0, r.h), &titulo(44.0, BRASA_NO_CLARO).meio(), "!");
    } else {
        alfinete(t, c, if q.tom == Tom::Bom { cor(0x5C8A3C, 1.0) } else { FITA });
    }
    t.tapar(r);
    r.h
}

/// Nome da ferramenta e tecla dela, numa etiqueta de linho costurada por cima.
fn rotulo(t: &mut Tela, c: Vec2, s: &str, atalho: &str, calor: f32) {
    let l = titulo(24.0, TINTA);
    let r = Ret::em_volta(c, t.largura(&l, s) + 66.0, 42.0);
    t.pano(r, &acende(Pano { sombra: 5.0, bisel: 3.0, ..linho().com(Forma::Caixa, 4.0).costurado(BARRA, 5.0, 6.0, 1.4) }, calor));
    t.texto_em(ret(r.x + 14.0, r.y, 0.0, r.h), &l, s);
    tecla(t, vec2(r.dir() - 40.0, r.meio().y), atalho, true);
}
/// O rolo de costura enrolado e amarrado, com a espiral do feltro na ponta.
fn rolo_fechado(t: &mut Tela, r: Ret, calor: f32) {
    let pano = ret(r.x, r.y, r.w - 16.0, r.h);
    t.pano(pano, &acende(Pano { bisel: 26.0, sombra: 14.0, ladrilho: 260.0, ..feltro(ROLO).com(Forma::Caixa, 14.0) }, calor));
    espiral(t, vec2(pano.dir(), r.meio().y), vec2(16.0, r.h * 0.5));
    for x in [16.0, r.w - 58.0] {
        t.pano(ret(r.x + x, r.y - 2.0, 15.0, r.h + 4.0), &acende(Pano { bisel: 5.0, sombra: 4.0, raio: 4.0, ..linho().costurado(BARRA, 3.5, 5.0, 1.2) }, calor));
    }
    rotulo(t, vec2(r.x + 119.0, r.meio().y), "Construir", "B", calor);
}
/// O caderno da vila fechado, com a fita marcando a folha.
fn caderno(t: &mut Tela, r: Ret, calor: f32) {
    for (d, k) in [(6.0, 0.14), (3.0, 0.04)] {
        t.pano(ret(r.x + 5.0, r.y + 5.0, r.w - 8.0 + d * 0.5, r.h - 8.0 + d * 0.5), &Pano { cor: misto(PAPEL, TINTA, k), sombra: 14.0 * f32::from(u8::from(d > 5.0)), bisel: 1.5, raio: 5.0, ..papel() });
    }
    t.pano(Ret::em_volta(vec2(r.dir() - 30.0, r.baixo() - 6.0), 34.0, 13.0), &Pano { sombra: 4.0, bisel: 2.0, giro: FRAC_PI_2, ..feltro(FITA).com(Forma::Fita(6.0), 0.0) });
    t.pano(ret(r.x, r.y, r.w - 8.0, r.h - 6.0), &acende(Pano { sombra: 3.0, bisel: 5.0, ..feltro(CAPA).com(Forma::Caixa, 9.0).costurado(LINHA, 6.0, 7.0, 1.6) }, calor));
    rotulo(t, vec2(r.meio().x - 3.0, r.meio().y - 3.0), "Livro", "L", calor);
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Janela em pixels e tamanho da interface, do jeito que `Tela::comecar` converte.
    fn pontos(w: f32, h: f32, tam: f32) -> (f32, f32) {
        let k = (h / 1080.0).min(w / 1500.0) * tam;
        (w / k, h / k)
    }

    #[test]
    fn desejo_sem_meta_nao_divide_por_zero() {
        let d = |feito, meta| Desejo { qual: 0, texto: "", como: "", feito, meta, fe: 1, atendido: false }.fracao();
        assert_eq!([d(0, 0), d(0, 3), d(3, 3), d(9, 3)], [1.0, 0.0, 1.0, 1.0]);
    }

    /// Só o pedido cumprido leva o risco: o que deu a vez a outro não foi atendido.
    #[test]
    fn risco_vermelho_so_no_pedido_cumprido() {
        let mut p = Painel::novo();
        let m = simula::Mundo::novo(1, simula::Moldes::de_teste());
        p.desejo = Some(Desejo { qual: 5, texto: "", como: "", feito: 0, meta: 1, fe: 1, atendido: false });
        p.evento(&m, &simula::Evento::Desejo(8));
        assert!(!p.desejo.is_some_and(|d| d.atendido), "foi outro que a vila cumpriu");
        p.evento(&m, &simula::Evento::Desejo(5));
        assert!(p.desejo.is_some_and(|d| d.atendido));
    }

    #[test]
    fn perigo_fura_a_fila_dos_calmos_e_espera_outro_perigo() {
        let mut p = Painel::novo();
        for (s, tom) in [("a", Tom::Calmo), ("b", Tom::Bom), ("c", Tom::Calmo), ("d", Tom::Calmo), ("1", Tom::Perigo), ("2", Tom::Perigo)] {
            p.avisar(s, tom);
        }
        assert_eq!(p.avisos.iter().map(|a| a.texto.as_str()).collect::<String>(), "ab12cd");
    }

    #[test]
    fn na_beira_da_tela_nada_se_encosta() {
        for (w, h) in [(1920.0, 1080.0), (1280.0, 720.0), (1024.0, 768.0), (2560.0, 1080.0), (3840.0, 2160.0)] {
            for tam in [0.85, 1.0, 1.4] {
                let (w, h) = pontos(w, h, tam);
                let a = arranjo(w, h);
                // A etiqueta mais alta leva duas linhas de pedido, três de explicação, a conta e o "Depois", e a coluna
                // começa debaixo dela.
                let etiqueta = ret(a.desejo.0.x, a.desejo.0.y, a.desejo.1, 204.0 + DEPOIS);
                let y = a.coluna.0.y.max(etiqueta.baixo() + 14.0);
                let coluna = ret(a.coluna.0.x, y, a.coluna.1, h - 90.0 - y);
                let [r0, r1, r2] = a.remendos.map(|c| Ret::em_volta(c, 56.0, 56.0));
                let pecas = [a.fita, etiqueta, ret(a.bastidor.x - ARO, 8.0, 2.0 * ARO, 2.0 * ARO - 14.0), a.dia, coluna, a.ficha, a.ferramentas[0], a.ferramentas[1], a.dormir, r0, r1, r2, a.quieto];
                for (i, p) in pecas.iter().enumerate() {
                    assert!(p.y >= 8.0 && p.dir() <= w - 8.0 && p.baixo() <= h - 8.0, "peça {i} sai da janela em {w:.0}x{h:.0}: {p:?}");
                    for (j, q) in pecas.iter().enumerate().skip(i + 1).filter(|(j, _)| (i, *j) != (2, 3)) {
                        assert!(p.dir() + 8.0 <= q.x || q.dir() + 8.0 <= p.x || p.baixo() + 8.0 <= q.y || q.baixo() + 8.0 <= p.y, "peças {i} e {j} em {w:.0}x{h:.0}: {p:?} {q:?}");
                    }
                }
                let em_ordem = ORDEM.map(|k| a.trecho[k]);
                assert!(em_ordem.windows(2).all(|t| (t[0].dir() - t[1].x).abs() < 0.01) && em_ordem[4].dir() < a.fita.dir() - 32.0, "trechos fora do lugar em {w:.0}x{h:.0}");
            }
        }
    }
}
