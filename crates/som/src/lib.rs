//! Som do jogo: tudo sintetizado por código, sem um arquivo sequer.
//!
//! Do gesto à caixa de som: `base` tem as peças da síntese; `instrumentos` e `voz` são a banda e a garganta dos
//! gnomos; `partitura` e `musicas` compõem; `efeitos` e `ambiente` fazem o resto da vila. No fundo, `banco`
//! sintetiza tudo uma vez só, e `mesa` mistura ao vivo o que o jogo pede por `Som`.
pub mod ambiente;
pub mod banco;
pub mod base;
pub mod efeitos;
pub mod fila;
pub mod instrumentos;
pub mod mesa;
pub mod musicas;
pub mod partitura;
mod saida;
mod sala;
pub mod voz;

pub use efeitos::sintetizar;

use banco::Banco;
use base::Dado;
use mesa::{Mesa, Painel, Pedido, segura};
use saida::Aviso;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

/// Cria a enumeração e a lista `TODOS` juntas, para as duas nunca saírem de sincronia.
macro_rules! lista {
    ($(#[$doc:meta])* $nome:ident: $($v:ident),+ $(,)?) => {
        $(#[$doc])*
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
        pub enum $nome { $($v),+ }
        impl $nome {
            pub const TODOS: &'static [$nome] = &[$($nome::$v),+];
        }
    };
}

lista! {
    /// Sons curtos do jogo.
    Efeito:
    Passar, Clicar, AbrirPainel, FecharPainel, VirarPagina, Erro, DesejoNovo, DesejoAtendido, FeGanha, Amanhece, Anoitece,
    Cutucar, Pegar, Soltar, Passo, Ronco, Bocejo, Susto, Resmungo, Risada, Assobio, Espirro, Machado, Serra, Cavar, Colher,
    Martelo, Largar, Tilintar, Fogueira, ObraPronta, GanhaLenha, GanhaCogumelo, GanhaTralha, GanhaLume, LadraoRisada,
    LadraoFoge, LadraoRouba, Alarme, Estilingue, Acerto, Coruja, Sapo, Moinho, PortaAbre, PortaFecha, Barril, Moita,
    Nascimento, Despedida, Aniversario, Achou, Paulada, Gasolina, Roer, Zumbido, Vassoura, Borbulha, SopaPronta, Quebra, Pincelada,
}

lista! {
    /// Músicas da vila, uma por hora do dia, mais o título e o perigo.
    Musica: Titulo, Manha, Servico, Tarde, Noite, Perigo,
}

lista! {
    /// Humor de quem fala: muda melodia, pressa e força da fala.
    Humor: Feliz, Bravo, Sonolento, Assustado, Neutro, Triste,
}

/// Timbre próprio de cada gnomo.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Voz {
    /// 0.6 = velho de voz grossa, 1.8 = criança.
    pub tom: f32,
    pub aspereza: f32,
    pub velocidade: f32,
    pub nasal: f32,
}

/// Camadas contínuas do lugar, cada uma de 0 a 1.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Ambiente {
    pub vento: f32,
    pub passaros: f32,
    pub grilos: f32,
    pub riacho: f32,
    pub fogo: f32,
    pub ronco_da_colina: f32,
    pub chuva: f32,
}

/// Saída de som do jogo. Pode ser chamada de qualquer fio; o que ainda não ficou pronto não toca.
pub struct Som {
    painel: Arc<Painel>,
    banco: Arc<Banco>,
    jogo: Mutex<Jogo>,
    aparelho: Sender<Aviso>,
}

/// O lado do jogo da fila, com a memória de qual variante tocou por último.
struct Jogo {
    pedidos: fila::Entrada<Pedido>,
    antes: [usize; Efeito::TODOS.len()],
    dado: Dado,
}

impl Jogo {
    fn novo(pedidos: fila::Entrada<Pedido>, semente: u64) -> Self {
        Jogo { pedidos, antes: [0; _], dado: Dado::novo(semente) }
    }
    /// Sorteia uma variante, nunca a mesma duas vezes seguidas.
    fn variante(&mut self, e: Efeito) -> usize {
        let n = efeitos::variantes(e) as usize;
        let v = (self.antes[e as usize] + 1 + self.dado.indice(n - 1)) % n;
        self.antes[e as usize] = v;
        v
    }
}

impl Som {
    /// Abre a saída padrão e começa a sintetizar no fundo. `None` se o sistema não deu nem um fio: o jogo segue
    /// mudo. Sem aparelho de som, toca quando aparecer um.
    pub fn abrir() -> Option<Som> {
        let (painel, banco) = (Arc::new(Painel::novo()), Arc::new(Banco::novo()));
        let (entrada, saida) = fila::fila(256, Pedido::Nada);
        let aparelho = saida::abrir(Mesa::nova(banco.clone(), painel.clone(), saida))?;
        banco.carregar(&painel);
        let hora = std::time::UNIX_EPOCH.elapsed().map_or(1, |t| t.as_nanos() as u64);
        Some(Som { painel, banco, jogo: Mutex::new(Jogo::novo(entrada, hora)), aparelho })
    }

    /// `pan` vai de -1 (esquerda) a 1 (direita); `tom` 1.0 é a velocidade normal. Sorteia uma variante,
    /// nunca a mesma duas vezes seguidas; os sons com nota seguem o tom da música.
    pub fn tocar(&self, e: Efeito, volume: f32, pan: f32, tom: f32) {
        let afina = Musica::TODOS.get(self.painel.quer()).filter(|_| efeitos::afinado(e)).map_or(0.0, |&m| musicas::tom(m));
        let passo = segura(tom, 0.25, 4.0) * 2f32.powf(afina / 12.0);
        let mut j = self.jogo.lock().unwrap_or_else(|e| e.into_inner());
        let variante = j.variante(e);
        j.pedidos.por(Pedido::Tocar { efeito: e, variante, volume: segura(volume, 0.0, 2.0), pan, passo });
    }

    /// Fala em língua inventada, com `silabas` sílabas.
    pub fn falar(&self, v: Voz, h: Humor, silabas: u32, volume: f32, pan: f32) {
        let voz = Voz { tom: segura(v.tom, 0.4, 2.2), aspereza: segura(v.aspereza, 0.0, 1.0), velocidade: segura(v.velocidade, 0.3, 3.0), nasal: segura(v.nasal, 0.0, 1.0) };
        let mut j = self.jogo.lock().unwrap_or_else(|e| e.into_inner());
        let semente = j.dado.f().to_bits() as u64;
        j.pedidos.por(Pedido::Falar { voz, humor: h, silabas: silabas.min(60), volume: segura(volume, 0.0, 2.0), pan, semente });
    }

    /// Alvo de cada camada; elas andam até lá em uns segundos.
    pub fn ambiente(&self, a: Ambiente) {
        self.painel.ambiente(a);
    }

    /// Troca a música em uns três segundos. `None` = silêncio. Pode ser chamada a cada quadro.
    pub fn musica(&self, m: Option<Musica>) {
        self.painel.musica(m);
    }

    /// Botões de volume, de 0 a 1. O ambiente anda junto com os efeitos.
    pub fn volumes(&self, geral: f32, musica: f32, efeitos: f32, vozes: f32) {
        self.painel.volumes([geral, musica, efeitos, vozes]);
    }
}

impl Drop for Som {
    fn drop(&mut self) {
        self.banco.fechado.store(true, Relaxed);
        let _ = self.aparelho.send(Aviso::Fim);
    }
}

/// Uma volta completa da música, em estéreo, na taxa `partitura::TAXA_MUSICA`.
pub fn sintetizar_musica(m: Musica) -> Vec<[f32; 2]> {
    musicas::peca(m).gravar(None).iter().map(|v| v.map(|x| x as f32 / 32768.0)).collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn variante_nunca_se_repete_e_todas_aparecem() {
        let mut j = Jogo::novo(fila::fila(1, Pedido::Nada).0, 5);
        for &e in Efeito::TODOS {
            let v: Vec<usize> = (0..300).map(|_| j.variante(e)).collect();
            assert!(v.windows(2).all(|w| w[0] != w[1]), "{e:?} repetiu");
            assert!((0..efeitos::variantes(e) as usize).all(|k| v.contains(&k)), "{e:?} esqueceu uma");
        }
    }

    /// Com ou sem aparelho, abrir, pedir de tudo (até absurdos) e fechar não derruba o jogo. Com os volumes em
    /// zero: ninguém precisa ouvir os testes.
    #[test]
    fn abre_pede_de_tudo_e_fecha() {
        fn de_qualquer_fio(_: &(impl Send + Sync)) {}
        let Some(s) = Som::abrir() else { return };
        de_qualquer_fio(&s);
        s.volumes(0.0, 0.0, 0.0, 0.0);
        for volta in 0..20 {
            s.musica(Musica::TODOS.get(volta % 7).copied());
            s.ambiente(Ambiente { vento: f32::NAN, chuva: 9.0, ..Default::default() });
            for &e in Efeito::TODOS {
                s.tocar(e, 1.0, -7.0, f32::INFINITY);
            }
            s.falar(Voz { tom: f32::NAN, aspereza: -1.0, velocidade: 0.0, nasal: 5.0 }, Humor::Bravo, u32::MAX, f32::NAN, f32::NAN);
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }
}