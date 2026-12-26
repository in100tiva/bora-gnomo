//! Tudo que o jogador lê e aperta por cima da vila.
//!
//! O jogo chama uma função por quadro com o que está acontecendo (`Vista`) e recebe de volta o que o
//! jogador pediu (`Pedido`). O painel não muda o mundo: só mostra e pergunta.
use glam::{Affine3A, Vec2, Vec3};
use motor::{Camera, Corpo, Motor};
use serde::{Deserialize, Serialize};
use simula::{Adorno, Bichos, Cara, Coisa, Evento, Ingrediente, Mundo, Pincel, Pintura, Tipo};
use som::Efeito;
use std::collections::VecDeque;
use std::f32::consts::FRAC_PI_2;
use tela::{Ouve, Ret, Tela};

mod arruma;
mod costura;
mod enfeita;
mod ficha;
mod figura;
mod frases;
mod hud;
mod icones;
mod livro;
mod mundo;
mod panela;
mod pausa;
mod pecas;
mod rolo;
mod titulo;
#[cfg(test)]
mod mao;

pub use arruma::FERRAMENTAS;
pub use icones::ICONES;
pub use pecas::ident;

/// Escolhas do jogador, gravadas fora da partida.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Opcoes {
    /// Geral, música, efeitos e vozes, de 0 a 1.
    pub volumes: [f32; 4],
    /// Desfoque de miniatura, de 0 a 1.
    pub desfoque: f32,
    /// Bonecos a 12 quadros por segundo, como massinha filmada foto a foto.
    pub passo_a_passo: bool,
    /// 0 = leve, 1 = boa, 2 = linda.
    pub qualidade: u8,
    pub tela_cheia: bool,
    /// Tamanho da interface: 0,85 a 1,4.
    pub tamanho: f32,
    /// A câmera anda quando a mão encosta na borda da janela.
    pub borda: bool,
    /// Bichos do mato: 0 = vêm e podem quebrar, 1 = só beliscam, 2 = não vêm.
    pub bichos: u8,
}

impl Default for Opcoes {
    fn default() -> Self {
        Opcoes { volumes: [0.8, 0.7, 0.8, 0.8], desfoque: 1.0, passo_a_passo: true, qualidade: 1, tela_cheia: false, tamanho: 1.0, borda: false, bichos: 0 }
    }
}
impl Opcoes {
    /// O arquivo pode ter sido mexido à mão: fora do limite a interface não cabe na janela.
    pub fn no_limite(self) -> Self {
        Opcoes { volumes: self.volumes.map(|v| v.clamp(0.0, 1.0)), desfoque: self.desfoque.clamp(0.0, 1.0), qualidade: self.qualidade.min(2), tamanho: self.tamanho.clamp(0.85, 1.4), bichos: self.bichos.min(2), ..self }
    }
    /// O que os insetos podem fazer na vila.
    pub fn dos_bichos(&self) -> Bichos {
        [Bichos::Soltos, Bichos::Mansos, Bichos::Longe][self.bichos.min(2) as usize]
    }
}

/// Algo do mundo que dá para apontar ou escolher.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Alvo {
    Gnomo(u32),
    Ladrao(u32),
    Lugar(u32),
    Inseto(u32),
}

/// O que a mão faz enquanto se arruma a vila.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ferramenta {
    /// Levar uma coisa de um lugar para outro.
    Mover,
    Pincel(Pincel),
    /// Vestir casas com esta cara, uma por clique.
    Vestir(Cara),
}

/// O que a mão está pondo no chão: obra nova ou coisa que mudou de lugar.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Objeto {
    Obra(Tipo),
    Muda(Coisa),
}

/// O que está na mão, onde, virado para onde, e se cabe ali.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Previa {
    pub o: Objeto,
    pub p: Vec2,
    pub giro: f32,
    pub cabe: Result<(), &'static str>,
}

/// O que o painel vê neste quadro.
pub struct Vista<'a> {
    pub m: &'a Mundo,
    pub camera: &'a Camera,
    /// Ponto mais alto de cada gnomo, ladrão, inseto e lugar que aparece na cena, em u.
    pub topos: &'a [(Alvo, Vec3)],
    /// O que está debaixo da mão.
    pub sobre: Option<Alvo>,
    pub escolhido: Option<Alvo>,
    /// A câmera acompanha o gnomo escolhido.
    pub seguindo: bool,
    /// O que está na mão para ser posto no chão.
    pub previa: Option<Previa>,
    /// Ferramenta de arrumar a vila que está na mão.
    pub arruma: Option<Ferramenta>,
    /// O que ela pegaria agora.
    pub aponta: Option<Coisa>,
    /// O tempo está parado enquanto se arruma a vila.
    pub quieto: bool,
    /// Cena de teatro (abertura, último cochilo): só falas e faixa.
    pub teatro: bool,
    /// Modo foto: a tela fica limpa.
    pub foto: bool,
}

/// O que o jogador pediu.
#[derive(Clone, PartialEq, Debug)]
pub enum Pedido {
    /// Pôr esta obra na mão, ou largar a que está lá.
    Obra(Option<Tipo>),
    Escolher(Option<Alvo>),
    Seguir(bool),
    /// Levar a câmera até um ponto do chão.
    IrPara(Vec2),
    Runa(usize),
    Desmontar(u32),
    Melhorar(u32),
    Consertar(u32),
    Pintar(u32, Pintura, u8),
    Adornar(u32, Adorno),
    /// Pôr nesta casa a cara de outra.
    Vestir(u32, Cara),
    /// Desfazer a última mexida na vila, ou refazer a que se desfez.
    Desfazer,
    Refazer,
    /// Deixar o pedido da vila para depois.
    Adiar,
    /// Pegar uma ferramenta de arrumar a vila, ou largar a que está na mão.
    Arrumar(Option<Ferramenta>),
    /// Levar este lugar na mão.
    Mudar(u32),
    /// Tirar da vila o enfeite que está na mão.
    Tirar,
    /// Mandar alguém à mata deste lado.
    Buscar(usize),
    PorNaPanela(Ingrediente),
    TirarDaPanela(usize),
    /// Pôr na panela, de uma vez, uma sopa que a vila já sabe.
    Receita(usize),
    Mexer,
    PularNoite,
    Opcoes(Opcoes),
    /// Do título: abrir a vila gravada.
    Continuar,
    NovaVila,
    IrAoTitulo,
    /// Fechar o programa.
    Sair,
    Som(Efeito),
}

/// Folhas do livro da vila.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Folha {
    Moradores,
    Cronica,
    /// As quatro meias, os insetos e o que cada um faz.
    Bando,
    Runas,
    /// As sopas que a vila já inventou.
    Panela,
    /// Balanço da história, na manhã depois da Noite das Quatro Meias.
    Fim,
}

/// Resumo da vila gravada, para o botão de continuar.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Resumo {
    pub dia: u32,
    pub moradores: u32,
}
impl Resumo {
    pub fn de(m: &Mundo) -> Self {
        Resumo { dia: m.dia, moradores: m.gnomos.len() as u32 }
    }
}

/// Como fotografar um modelo para virar figura.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Olhar {
    /// Graus em volta do modelo (0 = de frente) e altura da câmera.
    pub giro: f32,
    pub inclina: f32,
    /// Abertura da lente em graus. Pequena achata e dá cara de ícone.
    pub fov: f32,
}

/// Fotografa corpos que já estão na reserva do motor. Devolve 256 × 256 RGBA, com a cor já multiplicada
/// pela opacidade, pronto para `Tela::guardar_figura`. `limites` é a caixa do que deve caber na figura.
pub fn figura(mt: &mut Motor, corpos: &[Corpo], ossos: &[Affine3A], limites: (Vec3, Vec3), olhar: Olhar) -> Vec<u8> {
    figura::figura(mt, corpos, ossos, limites, olhar)
}

/// Painel grande na frente da vila. Um só por vez, e com ele o tempo para.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
enum Aberto {
    #[default]
    Nada,
    Livro(Folha),
    Pausa,
    Opcoes {
        da_pausa: bool,
    },
    Controles,
}

/// Lado da luva do ponteiro, em pontos: solta pela vila e em cima da interface.
pub const LUVA: [f32; 2] = [122.0, 44.0];
/// Quantas vezes a luva solta cresce com a câmera bem perto: a mão é de gigante, e não pode ficar menor que eles.
pub const LUVA_PERTO: f32 = 2.15;
/// Onde pintar a luva de lado `lado` com o dedo em `p`, e o giro dela. `toque` é a ponta do dedo na figura, de 0
/// a 1. Na vila ela desce do alto; em cima da interface deita um quarto de volta e pende do dedo para baixo e
/// para a direita, como todo cursor, senão taparia o que se está lendo.
pub fn luva(p: Vec2, toque: Vec2, lado: f32) -> (Ret, f32) {
    let giro = FRAC_PI_2 * ((LUVA[0] - lado) / (LUVA[0] - LUVA[1])).clamp(0.0, 1.0);
    (Ret::em_volta(p - Vec2::from_angle(giro).rotate(toque - 0.5) * lado, lado, lado), giro)
}
/// Segundos de partida em que a primeira vila lembra como se anda por ela.
const LEMBRA: f32 = 12.0;

#[derive(Default)]
pub struct Painel {
    aberto: Aberto,
    /// Quanto o painel grande já entrou, de 0 a 1.
    entrou: f32,
    rolo: bool,
    /// Obras que o jogador já viu ao alcance no rolo aberto, um bit cada.
    vistas: u64,
    pagina: usize,
    cronica: livro::Cronica,
    /// Obra que o jogador quer desmontar e ainda não confirmou.
    pergunta: Option<u32>,
    /// Casa que está sendo enfeitada: a ficha dela vira caixa de costura.
    enfeita: Option<u32>,
    /// Lugar cujo próximo nível o jogador está espiando na ficha.
    sonho: Option<u32>,
    /// Aba do rolo: falso = obras, verdadeiro = enfeites.
    enfeites: bool,
    /// Vila nova pedida no título e ainda não confirmada.
    nova: bool,
    /// O que a mão tem embaixo e há quantos segundos.
    mirado: (Option<Alvo>, f32),
    falas: Vec<mundo::Fala>,
    voos: Vec<mundo::Voo>,
    faixas: VecDeque<mundo::Faixa>,
    avisos: Vec<hud::Aviso>,
    desejo: Option<hud::Desejo>,
    /// Segundos desde que o desejo mostrado foi atendido.
    trocando: f32,
    /// Números da fita no quadro anterior, e quanto cada um ainda está crescido.
    antes: Option<[u32; 5]>,
    pulo: [f32; 5],
    /// Onde a interface estava no quadro anterior: balão não passa por cima.
    ocupados: Vec<Ret>,
    sons: Vec<Efeito>,
    /// Segundos de modo foto.
    foto: f32,
}

impl Painel {
    pub fn novo() -> Painel {
        Painel::default()
    }

    /// Um acontecimento da simulação vira balão, faixa, aviso ou número que voa até a fita.
    pub fn evento(&mut self, m: &Mundo, e: &Evento) {
        match e {
            Evento::Fala { g, texto, .. } => self.falar(*g, texto),
            Evento::Ganhou { r, n, p, alto } => self.ganhar(m, *r, *n, *p, *alto),
            Evento::Faixa { titulo, sub, tom } => self.anunciar(titulo, sub, *tom),
            Evento::Aviso { texto, tom } => self.avisar(texto, *tom),
            Evento::Recusou(texto) => self.avisar(texto, simula::Tom::Calmo),
            Evento::Desejo(k) => {
                self.sons.push(Efeito::DesejoAtendido);
                self.desejo.iter_mut().for_each(|d| d.conferir(*k));
            }
            Evento::Colheu { q, .. } => self.colheu(*q),
            _ => {}
        }
    }

    /// Interface durante a partida, com pausa, opções e livro quando estão abertos.
    pub fn jogo(&mut self, t: &mut Tela, v: &Vista, o: &Opcoes) -> Vec<Pedido> {
        let mut ped = vec![];
        self.sonho = None;
        if v.foto {
            self.foto += t.dt;
            if self.foto < 3.0 {
                pecas::recado(t, "Clique tira a foto. F volta.", ((3.0 - self.foto) / 0.3).min(1.0), [0.0, t.w]);
            }
            return ped;
        }
        self.foto = 0.0;
        self.rolo &= v.arruma.is_none();
        self.enfeita = self.enfeita.filter(|id| v.escolhido == Some(Alvo::Lugar(*id)));
        // Atrás de um painel aberto nada reage; na partida as setas são da câmera.
        t.ouve = if self.parado() || v.teatro { Ouve::Nada } else { Ouve::Mouse };
        // Atrás do véu a beira da tela só atrapalha: o livro cortaria o bastidor e a fita ao meio.
        let fora = pecas::abre(t, "fora", v.teatro || self.parado());
        if !v.teatro {
            self.marcas(t, v);
        }
        self.baloes(t, v);
        self.hud(t, v, &mut ped, fora);
        self.pintar_rolo(t, v, &mut ped);
        let a = hud::arranjo(t.w, t.h);
        if let Some(p) = &v.previa {
            self.previa(t, v, p, &mut ped);
        } else if let Some(f) = v.arruma {
            self.arrumar(t, v, f, &mut ped);
        } else if v.m.dia == 1 && v.m.t < LEMBRA && !self.rolo {
            let f = (v.m.t.min(LEMBRA - v.m.t) / 0.4).clamp(0.0, 1.0).min(1.0 - fora);
            pecas::recado(t, "Arraste o chão para andar. A roda aproxima.", f, [a.ferramentas[1].dir() + 16.0, a.remendos[2].x - 44.0]);
        }
        let f = pecas::abre(t, "quieto", v.quieto && !self.parado());
        if f > 0.01 {
            t.grupo(f, tela::vec2(0.0, -14.0 * (1.0 - f)), |t| pecas::papelao(t, tela::vec2(a.quieto.x, a.quieto.y), "Tempo parado. Espaço solta."));
        }
        self.faixa(t, &a);
        self.voar(t, v, &a, v.teatro || self.parado());
        if t.ouve != Ouve::Nada {
            self.dica_da_mao(t, v);
        }
        t.ouve = Ouve::Tudo;
        self.grande(t, Some(v), o, &mut ped);
        self.tocar(t, ped)
    }

    /// Botões da tela de título. O letreiro é um modelo 3D da cena: não desenhe o nome do jogo.
    pub fn titulo(&mut self, t: &mut Tela, vila: Option<Resumo>, o: &Opcoes) -> Vec<Pedido> {
        let mut ped = vec![];
        if !self.parado() {
            self.botoes_do_titulo(t, vila, &mut ped);
        }
        self.grande(t, None, o, &mut ped);
        self.tocar(t, ped)
    }

    /// Primeira abertura: a vila está sendo costurada. `f` de 0 a 1.
    pub fn carregando(&mut self, t: &mut Tela, f: f32, texto: &str) {
        costura::costurando(t, f, texto);
    }

    /// Frase da abertura, embaixo e no meio. `opaco` de 0 a 1.
    pub fn legenda(&mut self, t: &mut Tela, texto: &str, opaco: f32) {
        titulo::legenda(t, texto, opaco);
    }

    /// Tecla do livro: abre na folha pedida, troca de folha ou fecha se já estava nela.
    pub fn livro(&mut self, f: Folha) {
        // A folha do fim abre sozinha: pedir duas vezes não pode fechá-la.
        let fecha = self.aberto == Aberto::Livro(f) && f != Folha::Fim;
        self.abrir(if fecha { Aberto::Nada } else { Aberto::Livro(f) });
    }

    /// Tecla de construir: abre ou fecha o rolo de obras.
    pub fn rolo(&mut self) {
        (self.rolo, self.aberto) = (!self.rolo, Aberto::Nada);
        self.sons.push(if self.rolo { Efeito::AbrirPainel } else { Efeito::FecharPainel });
    }

    /// Tecla de pausa.
    pub fn pausa(&mut self) {
        self.abrir(if self.parado() { Aberto::Nada } else { Aberto::Pausa });
    }

    /// Esc: fecha o que estiver por cima. `false` = não havia nada aberto.
    pub fn voltar(&mut self) -> bool {
        match self.aberto {
            Aberto::Opcoes { da_pausa: true } | Aberto::Controles => self.abrir(Aberto::Pausa),
            Aberto::Nada if self.rolo => self.rolo(),
            Aberto::Nada => return std::mem::take(&mut self.nova) || self.pergunta.take().is_some() || self.enfeita.take().is_some(),
            _ => self.abrir(Aberto::Nada),
        }
        true
    }

    /// A caixa de costura de uma casa está aberta.
    pub fn enfeitando(&self) -> bool {
        self.enfeita.is_some()
    }
    /// Lugar que a cena deve mostrar já no próximo nível, meio transparente.
    pub fn sonho(&self) -> Option<u32> {
        self.sonho
    }

    /// Com livro, pausa ou opções na tela o tempo da vila para.
    pub fn parado(&self) -> bool {
        self.aberto != Aberto::Nada
    }

    /// Partida nova ou carregada: esquece balões, avisos e painéis abertos.
    pub fn limpar(&mut self) {
        *self = Painel::default();
    }

    /// Troca o painel grande, com o som certo, e fecha o que era pequeno.
    fn abrir(&mut self, a: Aberto) {
        if a != self.aberto {
            let folheia = matches!((self.aberto, a), (Aberto::Livro(_), Aberto::Livro(_)));
            self.sons.push(match a {
                _ if folheia => Efeito::VirarPagina,
                Aberto::Nada => Efeito::FecharPainel,
                _ => Efeito::AbrirPainel,
            });
            if !folheia {
                self.entrou = 0.0;
            }
            // A crônica abre no que aconteceu por último.
            self.pagina = if a == Aberto::Livro(Folha::Cronica) { usize::MAX } else { 0 };
        }
        (self.aberto, self.rolo, self.pergunta) = (a, false, None);
    }

    fn grande(&mut self, t: &mut Tela, v: Option<&Vista>, o: &Opcoes, ped: &mut Vec<Pedido>) {
        let f = pecas::abre(t, "veu", self.parado());
        pecas::veu(t, f, self.parado());
        self.entrou = (self.entrou + t.dt / 0.18).min(1.0);
        let e = 1.0 - (1.0 - self.entrou).powi(3);
        t.grupo(e, tela::vec2(0.0, 24.0 * (1.0 - e)), |t| match (self.aberto, v) {
            (Aberto::Livro(f), Some(v)) => self.pintar_livro(t, v, ped, f),
            (Aberto::Pausa, _) => self.pintar_pausa(t, ped),
            (Aberto::Controles, _) => self.pintar_controles(t),
            (Aberto::Opcoes { da_pausa }, _) => self.pintar_opcoes(t, o, da_pausa, ped),
            _ => {}
        });
    }

    /// Sons do quadro, cada um uma vez. O clique que já abriu um painel não faz dois barulhos.
    fn tocar(&mut self, t: &Tela, mut ped: Vec<Pedido>) -> Vec<Pedido> {
        if self.sons.is_empty() && (t.clicou || t.passou) {
            self.sons.push(if t.clicou { Efeito::Clicar } else { Efeito::Passar });
        }
        for s in self.sons.drain(..).map(Pedido::Som) {
            if !ped.contains(&s) {
                ped.push(s);
            }
        }
        ped
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn um_painel_grande_por_vez_e_esc_volta_um_passo() {
        let mut p = Painel::novo();
        assert!(!p.voltar() && !p.parado());
        p.rolo();
        assert!(p.rolo && !p.parado(), "com o rolo aberto a vila continua");
        p.livro(Folha::Moradores);
        assert!(p.parado() && !p.rolo);
        p.livro(Folha::Runas);
        assert_eq!(p.aberto, Aberto::Livro(Folha::Runas));
        p.livro(Folha::Runas);
        assert!(!p.parado());
        // O jogo pede a folha do fim mais de uma vez: ela fica.
        p.livro(Folha::Fim);
        p.livro(Folha::Fim);
        assert_eq!(p.aberto, Aberto::Livro(Folha::Fim));
        assert!(p.voltar() && !p.voltar());
        p.pausa();
        for dentro in [Aberto::Opcoes { da_pausa: true }, Aberto::Controles] {
            p.abrir(dentro);
            assert!(p.voltar() && p.aberto == Aberto::Pausa);
        }
        p.pausa();
        assert!(!p.parado());
    }

    #[test]
    fn opcoes_mexidas_a_mao_voltam_para_o_limite() {
        let o = Opcoes { volumes: [9.0, -1.0, 0.5, 1.0], desfoque: 7.0, qualidade: 77, tamanho: 2.0, bichos: 9, ..Opcoes::default() }.no_limite();
        assert_eq!((o.volumes, o.desfoque, o.qualidade, o.tamanho, o.dos_bichos()), ([1.0, 0.0, 0.5, 1.0], 1.0, 2, 1.4, Bichos::Longe));
        // Quem nunca mexeu nisto, ou vem de uma versão sem a opção, tem os bichos de sempre.
        assert_eq!(Opcoes::default().dos_bichos(), Bichos::default());
        assert_eq!(Opcoes::default().no_limite(), Opcoes::default());
    }

    #[test]
    fn luva_nao_solta_a_ponta_do_dedo_enquanto_deita() {
        let (p, toque) = (Vec2::new(300.0, 200.0), Vec2::new(0.2, 0.9));
        for lado in [LUVA[0], 90.0, LUVA[1]] {
            let (r, giro) = luva(p, toque, lado);
            let dedo = r.meio() + Vec2::from_angle(giro).rotate(toque - 0.5) * lado;
            assert!(dedo.distance(p) < 1e-3 && r.w == lado);
        }
        // Em cima da interface o corpo todo fica abaixo do dedo, menos a beira da figura.
        let (r, _) = luva(p, toque, LUVA[1]);
        assert!(r.x > p.x - LUVA[1] * 0.2 && r.y > p.y - LUVA[1] * 0.3);
    }
}
