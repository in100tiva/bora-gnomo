//! A panela da fogueira: mandar buscar ingrediente na mata, misturar três e ver no que dá.
use crate::falas::{self, Vez};
use crate::gente::{Fazer, Gnomo, Motivo};
use crate::mapa::LADOS;
use crate::mundo::{Mundo, PARTES, Parte};
use crate::obra::Tipo;
use crate::{Evento, Recurso, Tom, graus, rumo};
use glam::Vec2;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Ingrediente {
    Bolota,
    Urtiga,
    Mel,
    Amora,
    Pimenta,
    Azul,
}

impl Ingrediente {
    pub const TODOS: [Ingrediente; 6] = [Ingrediente::Bolota, Ingrediente::Urtiga, Ingrediente::Mel, Ingrediente::Amora, Ingrediente::Pimenta, Ingrediente::Azul];
    pub fn nome(self) -> &'static str {
        ["Bolota", "Urtiga", "Mel", "Amora", "Pimenta", "Cogumelo-azul"][self as usize]
    }
    /// Como o livro fala dele sem dizer o nome.
    pub fn gosto(self) -> &'static str {
        ["duro de roer", "que pinica", "doce", "que mancha a barba", "que arde", "que brilha no escuro"][self as usize]
    }
}

/// O que cada lado da mata dá: o comum e o raro, na ordem de `LADOS`.
pub const DA_MATA: [(Ingrediente, Ingrediente); 4] =
    [(Ingrediente::Bolota, Ingrediente::Pimenta), (Ingrediente::Amora, Ingrediente::Pimenta), (Ingrediente::Mel, Ingrediente::Azul), (Ingrediente::Urtiga, Ingrediente::Azul)];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Efeito {
    Quente,
    Sonho,
    Coragem,
    Brilho,
    Vigor,
    Ligeira,
    Farta,
    Doce,
    Fedida,
    Soneca,
    Gororoba,
}

pub struct Receita {
    pub nome: &'static str,
    /// Os dois ingredientes que fazem a receita. O terceiro é tempero.
    pub par: (Ingrediente, Ingrediente),
    pub efeito: Efeito,
    pub linha: &'static str,
    pub boa: bool,
}
const fn receita(nome: &'static str, a: Ingrediente, b: Ingrediente, efeito: Efeito, boa: bool, linha: &'static str) -> Receita {
    Receita { nome, par: (a, b), efeito, linha, boa }
}

/// Se a mistura serve para mais de uma, vale a primeira da lista.
pub const RECEITAS: [Receita; 10] = [
    receita("Fogo no bucho", Ingrediente::Bolota, Ingrediente::Pimenta, Efeito::Quente, true, "Neve e chuva não atrapalham ninguém."),
    receita("Sonho azul", Ingrediente::Mel, Ingrediente::Azul, Efeito::Sonho, true, "Cochilo rende metade a mais de luz."),
    receita("Sopa de peito aberto", Ingrediente::Amora, Ingrediente::Pimenta, Efeito::Coragem, true, "Vigia acerta mais forte e ninguém se esconde."),
    receita("Caldo claro", Ingrediente::Urtiga, Ingrediente::Azul, Efeito::Brilho, true, "Toda luz da vila alcança mais longe."),
    receita("Caldo grosso", Ingrediente::Bolota, Ingrediente::Mel, Efeito::Vigor, true, "Todos trabalham 25% mais ligeiro."),
    receita("Canja de pé leve", Ingrediente::Urtiga, Ingrediente::Amora, Efeito::Ligeira, true, "Todos andam 25% mais ligeiro."),
    receita("Rancho da Vó", Ingrediente::Bolota, Ingrediente::Amora, Efeito::Farta, true, "Um dia inteiro sem gastar cogumelo para comer."),
    receita("Chá de abraço", Ingrediente::Urtiga, Ingrediente::Mel, Efeito::Doce, true, "Bom humor geral. Ninguém faz birra."),
    receita("Pé de meia", Ingrediente::Bolota, Ingrediente::Urtiga, Efeito::Fedida, false, "Fede. Trabalham menos, mas inseto nem chega perto."),
    receita("Melado pesado", Ingrediente::Mel, Ingrediente::Amora, Efeito::Soneca, false, "Dá sono em todo mundo. A preguiça vem mais cedo."),
];
/// A mistura que não é nenhuma receita, no lugar do número dela.
pub const GOROROBA: u8 = RECEITAS.len() as u8;
/// Além dos três ingredientes: lenha e cogumelo.
pub const CUSTO: [u32; 5] = [2, 4, 0, 0, 0];
/// A sopa vale um dia inteiro.
pub const DURA: f32 = PARTES[0] + PARTES[1] + PARTES[2] + PARTES[3];
/// Segundos mexendo a panela.
const MEXE: f32 = 9.0;
/// Quantos podem estar na mata ao mesmo tempo.
const NA_MATA: usize = 3;

#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Panela {
    pub dentro: Vec<Ingrediente>,
    /// Sopa no fogo: quanto já cozinhou, 0 a 1.
    pub fogo: Option<f32>,
}

/// Que receita sai desta mistura. `GOROROBA` se nenhuma.
pub fn prova(v: &[Ingrediente]) -> u8 {
    RECEITAS.iter().position(|r| v.contains(&r.par.0) && v.contains(&r.par.1)).map_or(GOROROBA, |k| k as u8)
}
/// Nome e o que faz a sopa de número `k`.
pub fn da_sopa(k: u8) -> (&'static str, &'static str, bool) {
    RECEITAS.get(usize::from(k)).map_or(("Gororoba", "Enche a barriga e estraga o humor.", false), |r| (r.nome, r.linha, r.boa))
}
/// Um bit por ingrediente que entrou: a ordem não importa, e pôr dois do mesmo dá na mesma.
fn marca(v: &[Ingrediente]) -> u32 {
    v.iter().fold(0, |m, q| m | 1 << *q as u32)
}

impl Mundo {
    /// A vila está sob o efeito desta sopa?
    pub fn sob(&self, e: Efeito) -> bool {
        self.sopa.is_some_and(|(k, _)| RECEITAS.get(usize::from(k)).is_some_and(|r| r.efeito == e))
    }

    /// Manda alguém à mata do lado `lado`. Vai quem está à toa; se não há ninguém, sai um do posto.
    pub fn mandar_buscar(&mut self, lado: usize) -> Result<u32, String> {
        if lado >= LADOS.len() {
            return Err("Esse lado não existe".into());
        }
        if self.parte == Parte::Noite {
            return Err("De noite ninguém entra na mata".into());
        }
        if self.gnomos.iter().filter(|g| matches!(g.fazer, Fazer::Buscar(_) | Fazer::Andar(Motivo::Mata(_)))).count() >= NA_MATA {
            return Err("Já tem três na mata. Espere um voltar".into());
        }
        let alvo = LADOS[lado].1;
        let nota = |g: &Gnomo| {
            let trabalha = match g.fazer {
                Fazer::Sentar | Fazer::Parado | Fazer::Cochilar | Fazer::Andar(Motivo::Passeio | Motivo::Fogueira | Motivo::Abrigo) => 0.0,
                Fazer::Conversar(_) | Fazer::Fingir | Fazer::Comemorar => 40.0,
                Fazer::Trabalhar | Fazer::Andar(Motivo::Posto) => 100.0,
                _ => return None,
            };
            let livre = g.carga.is_none() && g.cesta.is_empty() && self.partida != Some(g.id);
            livre.then(|| trabalha + g.p.distance(alvo))
        };
        let quem = self.gnomos.iter().enumerate().filter_map(|(i, g)| Some((i, nota(g)?))).min_by(|a, b| a.1.total_cmp(&b.1));
        let Some((i, _)) = quem else { return Err("Ninguém livre agora".into()) };
        self.deixar_a_prosa(i);
        self.ir_a_mata(i, lado);
        Ok(self.gnomos[i].id)
    }

    pub(crate) fn ir_a_mata(&mut self, i: usize, lado: usize) {
        self.gnomos[i].chamado = None;
        self.contas.buscas += 1;
        self.falar(i, Vez::Mata, true);
        self.ir(i, self.grade.perto(LADOS[lado].1 * 0.96), Motivo::Mata(lado));
    }

    /// O lado da mata em que cai quem é solto em `p`, se é na beira dela.
    pub fn beira_da_mata(&self, p: Vec2) -> Option<usize> {
        let k = (0..LADOS.len()).min_by(|a, b| LADOS[*a].1.distance_squared(p).total_cmp(&LADOS[*b].1.distance_squared(p)))?;
        (p.length() > 18.5 && LADOS[k].1.distance(p) < 9.0).then_some(k)
    }

    /// Saiu da mata com dois achados na cesta.
    pub(crate) fn voltar_com_a_cesta(&mut self, i: usize, lado: usize) {
        let mut d = self.dado();
        let (comum, raro) = DA_MATA[lado % DA_MATA.len()];
        // Depois da chuva o que é raro brota. E até a vila inventar a primeira sopa ele vem sempre: com duas cestas dá certo.
        let sorte = if !self.receitas.contains(&true) {
            1.0
        } else if self.molhado > 0.4 {
            0.6
        } else {
            0.35
        };
        let segundo = if d.chance(sorte) { raro } else { comum };
        self.gnomos[i].p = self.grade.perto(LADOS[lado].1 * 0.86);
        self.gnomos[i].cesta = vec![comum, segundo];
        self.falar(i, Vez::Cesta, true);
        self.decidir(i);
    }

    /// Chão livre em volta da panela, do lado em que o gnomo está.
    fn ao_pe_da_panela(&self, i: usize) -> Vec2 {
        let de = graus(self.gnomos[i].p);
        let v = [0.0, 28.0, -28.0, 56.0, -56.0].map(|g| self.grade.perto(rumo(de + g) * 2.2));
        v.into_iter().find(|p| self.vazio(i, *p)).unwrap_or(v[0])
    }

    /// Leva a cesta para a despensa, que fica ao pé da panela.
    pub(crate) fn levar_a_cesta(&mut self, i: usize) {
        let (p, id) = (self.ao_pe_da_panela(i), self.lugares[0].id);
        self.ir(i, p, Motivo::Entrega(id));
    }
    pub(crate) fn esvaziar_a_cesta(&mut self, i: usize) {
        let p = self.gnomos[i].p;
        for q in std::mem::take(&mut self.gnomos[i].cesta) {
            self.despensa[q as usize] += 1;
            self.eventos.push(Evento::Colheu { q, p });
        }
    }

    /// Tira um da despensa e põe na panela.
    pub fn por_na_panela(&mut self, q: Ingrediente) -> bool {
        let pode = self.panela.fogo.is_none() && self.panela.dentro.len() < 3 && self.despensa[q as usize] > 0;
        if pode {
            self.despensa[q as usize] -= 1;
            self.panela.dentro.push(q);
        }
        pode
    }
    pub fn tirar_da_panela(&mut self, k: usize) -> bool {
        let pode = self.panela.fogo.is_none() && k < self.panela.dentro.len();
        if pode {
            let q = self.panela.dentro.remove(k);
            self.despensa[q as usize] += 1;
        }
        pode
    }

    /// Esta mistura já deu gororoba uma vez?
    pub fn ja_deu_gororoba(&self, v: &[Ingrediente]) -> bool {
        v.len() == 3 && self.gororobas >> marca(v) & 1 == 1
    }
    /// Põe na panela, de uma vez, uma sopa que a vila já sabe: os dois dela e, de tempero, o que mais sobra sem mudar a receita.
    pub fn por_a_receita(&mut self, k: usize) -> Result<(), String> {
        if self.panela.fogo.is_some() {
            return Err("A panela já está no fogo".into());
        }
        let Some(r) = RECEITAS.get(k).filter(|_| self.receitas[k]) else { return Err("Essa a vila ainda não inventou".into()) };
        let (a, b) = r.par;
        // O que está na panela agora volta para a despensa e entra na conta.
        let mut resta = self.despensa;
        self.panela.dentro.iter().for_each(|q| resta[*q as usize] += 1);
        for q in [a, b] {
            if resta[q as usize] == 0 {
                return Err(format!("Falta {} na despensa", q.nome().to_lowercase()));
            }
            resta[q as usize] -= 1;
        }
        let serve = |q: &Ingrediente| resta[*q as usize] > 0 && usize::from(prova(&[a, b, *q])) == k;
        let Some(c) = Ingrediente::TODOS.into_iter().filter(serve).max_by_key(|q| resta[*q as usize]) else { return Err("Falta um terceiro, de tempero".into()) };
        while self.tirar_da_panela(0) {}
        [a, b, c].into_iter().for_each(|q| {
            self.por_na_panela(q);
        });
        Ok(())
    }

    /// Acende debaixo da panela. Alguém vem mexer.
    pub fn mexer(&mut self) -> Result<(), String> {
        if self.panela.fogo.is_some() {
            return Err("A panela já está no fogo".into());
        }
        if self.panela.dentro.len() < 3 {
            return Err("São três ingredientes por panela".into());
        }
        if !self.gastar(CUSTO) {
            let aviso = format!("{}.", falas::falta(&CUSTO, &self.estoque));
            self.eventos.push(Evento::Recusou(aviso.clone()));
            return Err(aviso);
        }
        self.panela.fogo = Some(0.0);
        self.eventos.push(Evento::PanelaNoFogo);
        Ok(())
    }

    pub(crate) fn cuidar_da_panela(&mut self, dt: f32) {
        if let Some((_, resta)) = &mut self.sopa {
            *resta -= dt;
            if *resta <= 0.0 {
                self.sopa = None;
                self.avisar("Passou o efeito da sopa.", Tom::Calmo);
            }
        }
        let Some(f) = self.panela.fogo else { return };
        let mexem = self.gnomos.iter().filter(|g| g.fazer == Fazer::Mexer).count();
        if mexem == 0 && !self.gnomos.iter().any(|g| g.fazer == Fazer::Andar(Motivo::Panela)) {
            self.chamar_a_colher();
        }
        // Sem ninguém ela ferve sozinha, devagar.
        let f = f + dt * if mexem > 0 { 1.0 } else { 0.2 } / MEXE;
        self.panela.fogo = Some(f);
        if f >= 1.0 {
            self.servir();
        }
    }

    fn chamar_a_colher(&mut self) {
        let nota = |g: &Gnomo| match g.fazer {
            Fazer::Sentar | Fazer::Parado | Fazer::Andar(Motivo::Passeio | Motivo::Fogueira | Motivo::Abrigo) if g.carga.is_none() && g.cesta.is_empty() && self.partida != Some(g.id) => Some(g.p.length()),
            Fazer::Trabalhar if g.t > 4.0 => Some(60.0 + g.p.length()),
            _ => None,
        };
        let quem = self.gnomos.iter().enumerate().filter_map(|(i, g)| Some((i, nota(g)?))).min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((i, _)) = quem {
            let p = self.ao_pe_da_panela(i);
            self.ir(i, p, Motivo::Panela);
        }
    }

    /// Ficou pronta: todo mundo prova, e a vila descobre o que inventou.
    fn servir(&mut self) {
        let k = prova(&self.panela.dentro);
        let (nome, mut linha, boa) = da_sopa(k);
        // Gororoba fica anotada, para ninguém repetir sem querer, e não apaga a sopa boa que ainda vale.
        let segue = k == GOROROBA && self.sopa.is_some_and(|(k, _)| da_sopa(k).2);
        if k == GOROROBA {
            self.gororobas |= 1 << marca(&self.panela.dentro);
        }
        if segue {
            linha = "Estraga o humor, mas a sopa de antes ainda vale.";
        } else {
            self.sopa = Some((k, DURA));
        }
        self.panela = Panela::default();
        self.contas.sopas += 1;
        self.eventos.push(Evento::Sopa(k));
        let nova = self.receitas.get_mut(usize::from(k)).is_some_and(|r| !std::mem::replace(r, true));
        if nova {
            self.anotar(if boa { format!("Inventaram a sopa {nome}. Repetiram todos.") } else { format!("Inventaram a sopa {nome}. Ninguém pediu a receita.") });
            self.ganhar(Recurso::Fe, 2, Vec2::ZERO, 2.4);
        }
        self.faixa(nome, linha, if boa { Tom::Bom } else { Tom::Perigo });
        let animo = match k {
            GOROROBA => -1.0,
            _ if self.sob(Efeito::Doce) => 2.5,
            _ if boa => 0.5,
            _ => -0.5,
        };
        for i in 0..self.gnomos.len() {
            if self.gnomos[i].visivel() {
                self.gnomos[i].comeu = true;
                self.animar(i, animo);
            }
            if matches!(self.gnomos[i].fazer, Fazer::Mexer | Fazer::Sentar | Fazer::Parado) {
                self.mudar(i, if boa { Fazer::Comemorar } else { Fazer::Assustar }, 1.6);
            }
        }
        if let Some(i) = (0..self.gnomos.len()).filter(|i| self.gnomos[*i].visivel()).min_by(|a, b| self.gnomos[*a].p.length_squared().total_cmp(&self.gnomos[*b].p.length_squared())) {
            self.falar(i, if boa { Vez::SopaBoa } else { Vez::SopaRuim }, true);
        }
    }

    /// A panela é a da fogueira?
    pub fn e_a_panela(&self, id: u32) -> bool {
        self.lugar(id).is_some_and(|l| l.tipo == Tipo::Fogueira)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::Moldes;
    use Ingrediente::*;

    const DT: f32 = 1.0 / 30.0;

    fn vila() -> Mundo {
        let mut m = Mundo::novo(5, Moldes::de_teste());
        (m.dia, m.parte, m.hora, m.estoque) = (4, Parte::Servico, 0.0, [40, 40, 40, 0, 0]);
        m.olhar_o_ceu();
        m.praga = None;
        m
    }
    fn cozinhar(m: &mut Mundo, v: [Ingrediente; 3]) {
        v.iter().for_each(|q| m.despensa[*q as usize] += 1);
        assert!(v.iter().all(|q| m.por_na_panela(*q)));
        m.mexer().expect("mexe");
        for _ in 0..1600 {
            m.passar(DT);
            if m.panela.fogo.is_none() {
                return;
            }
        }
        panic!("a sopa não fica pronta");
    }

    #[test]
    fn toda_receita_tem_a_sua_mistura_e_cada_lado_o_seu_ingrediente() {
        for (k, r) in RECEITAS.iter().enumerate() {
            // Com tempero repetido sai ela mesma.
            assert_eq!(prova(&[r.par.0, r.par.1, r.par.0]), k as u8, "{}", r.nome);
            assert!(r.linha.chars().count() <= 52, "comprida demais: {}", r.linha);
        }
        assert_eq!([prova(&[Mel, Mel, Mel]), prova(&[Pimenta, Azul, Azul])], [GOROROBA; 2]);
        // Três diferentes sempre dão coisa boa: é o que a panela ensina, e tem de ser verdade nas vinte misturas.
        let t = Ingrediente::TODOS;
        let tres = (0..6).flat_map(|a| (a + 1..6).flat_map(move |b| (b + 1..6).map(move |c| [t[a], t[b], t[c]])));
        assert_eq!(tres.clone().count(), 20);
        for v in tres {
            assert!(da_sopa(prova(&v)).2, "{v:?} saiu ruim");
        }
        assert!(Ingrediente::TODOS.iter().all(|q| DA_MATA.iter().any(|d| d.0 == *q || d.1 == *q)));
    }

    #[test]
    fn da_mata_para_a_despensa_e_dela_para_a_panela() {
        let mut m = vila();
        for lado in 0..4 {
            m.hora = 0.0;
            let id = m.mandar_buscar(lado).expect("alguém vai");
            assert!(m.gnomo(id).is_some_and(|g| g.fazer == Fazer::Andar(Motivo::Mata(lado))));
            let (antes, mut sumiu) = (m.despensa.iter().sum::<u32>(), false);
            while m.despensa.iter().sum::<u32>() < antes + 2 {
                m.passar(DT);
                sumiu |= m.gnomo(id).is_some_and(|g| !g.visivel());
                assert!(m.dia == 4 && m.parte < Parte::Noite, "não voltou da mata");
            }
            assert!(sumiu && m.despensa[DA_MATA[lado].0 as usize] > 0);
        }
        assert_eq!(m.contas.buscas, 4);
        // Um lado que não existe, num arquivo estragado, é recusado e não derruba o jogo.
        m.gnomos[0].fazer = Fazer::Buscar(3);
        assert!(Mundo::abrir(&m.salvar(), Moldes::de_teste()).is_ok());
        m.gnomos[0].fazer = Fazer::Buscar(4);
        assert!(Mundo::abrir(&m.salvar(), Moldes::de_teste()).is_err());
        // Solto na beira da mata ele vai também.
        assert_eq!((m.beira_da_mata(LADOS[2].1 * 0.8), m.beira_da_mata(Vec2::ZERO)), (Some(2), None));
    }

    /// Duas idas à mata, a qualquer lado, já dão uma sopa boa: a primeira tentativa não pode ser castigo.
    #[test]
    fn as_duas_primeiras_cestas_dao_sopa_boa() {
        let cestas = |m: &mut Mundo, a: usize, b: usize| {
            m.voltar_com_a_cesta(0, a);
            m.voltar_com_a_cesta(1, b);
            [m.gnomos[0].cesta.clone(), m.gnomos[1].cesta.clone()].concat()
        };
        for semente in 0..6 {
            let mut m = Mundo::novo(semente, Moldes::de_teste());
            for (a, b) in (0..4).flat_map(|a| (0..4).map(move |b| (a, b))) {
                let v = cestas(&mut m, a, b);
                for fora in 0..4 {
                    let tres: Vec<Ingrediente> = (0..4).filter(|k| *k != fora).map(|k| v[k]).collect();
                    assert!(da_sopa(prova(&tres)).2, "dos lados {a} e {b} saiu {tres:?}");
                }
            }
            // Inventada a primeira, o raro volta a ser raro.
            m.receitas[0] = true;
            let raros = (0..60).filter(|_| cestas(&mut m, 0, 0)[1] == Pimenta).count();
            assert!((6..40).contains(&raros), "{raros} raros em 60");
        }
    }

    #[test]
    fn gororoba_fica_anotada_e_nao_apaga_a_sopa_boa() {
        let mut m = vila();
        assert!(!m.ja_deu_gororoba(&[Pimenta, Azul, Azul]));
        cozinhar(&mut m, [Pimenta, Azul, Azul]);
        assert_eq!(m.sopa.map(|s| s.0), Some(GOROROBA));
        let n = Mundo::abrir(&m.salvar(), Moldes::de_teste()).expect("abre");
        // Vale para a mesma dupla em qualquer ordem, e só para ela.
        assert!(n.ja_deu_gororoba(&[Azul, Pimenta, Pimenta]) && !n.ja_deu_gororoba(&[Pimenta, Mel, Mel]) && !n.ja_deu_gororoba(&[Pimenta, Azul]));
        cozinhar(&mut m, [Bolota, Mel, Mel]);
        m.eventos.clear();
        cozinhar(&mut m, [Pimenta, Mel, Mel]);
        assert!(m.sob(Efeito::Vigor), "a gororoba levou a sopa boa embora");
        assert!(m.eventos.iter().any(|e| matches!(e, Evento::Faixa { sub, .. } if sub.contains("ainda vale"))));
    }

    #[test]
    fn sopa_sabida_vai_inteira_para_a_panela() {
        let mut m = vila();
        m.despensa = [1, 0, 1, 0, 3, 0];
        assert!(m.por_a_receita(4).is_err(), "ninguém inventou ainda");
        m.receitas[4] = true;
        // Pimenta sobra, mas com bolota ela vira outra sopa: não serve de tempero.
        assert_eq!(m.por_a_receita(4), Err("Falta um terceiro, de tempero".into()));
        assert_eq!((m.despensa, m.panela.dentro.len()), ([1, 0, 1, 0, 3, 0], 0));
        m.despensa[3] = 2;
        assert!(m.por_na_panela(Amora) && m.por_na_panela(Pimenta));
        m.por_a_receita(4).expect("tem tudo");
        assert_eq!((prova(&m.panela.dentro), m.panela.dentro.len(), m.despensa.iter().sum::<u32>()), (4, 3, 4));
        m.despensa[0] = 0;
        while m.tirar_da_panela(0) {}
        m.despensa[0] = 0;
        assert_eq!(m.por_a_receita(4), Err("Falta bolota na despensa".into()));
    }

    #[test]
    fn a_sopa_vale_um_dia_e_a_receita_fica_no_livro() {
        let mut m = vila();
        let antes = m.estoque;
        assert!(m.mexer().is_err(), "panela vazia no fogo");
        cozinhar(&mut m, [Bolota, Mel, Mel]);
        assert!(m.sob(Efeito::Vigor) && m.receitas[4] && m.contas.sopas == 1);
        assert!(m.estoque[0] + 2 <= antes[0] + 12 && m.despensa == [0; 6]);
        let ritmo = m.ritmo(0);
        let mut n = Mundo::abrir(&m.salvar(), Moldes::de_teste()).expect("abre");
        assert!(n.sob(Efeito::Vigor) && n.receitas[4]);
        n.sopa = None;
        assert!((ritmo / n.ritmo(0) - 1.25).abs() < 1e-3);
        n.sopa = Some((GOROROBA, 0.02));
        n.passar(0.05);
        assert_eq!(n.sopa, None);
    }

    #[test]
    fn cada_efeito_muda_a_vila() {
        let mut m = vila();
        let com = |m: &mut Mundo, e: Efeito| m.sopa = RECEITAS.iter().position(|r| r.efeito == e).map(|k| (k as u8, 100.0));
        // Fartura: a comida sai de graça.
        com(&mut m, Efeito::Farta);
        m.mudar(0, Fazer::Comer, 0.01);
        m.passar(0.05);
        assert_eq!(m.estoque[1], 40);
        m.sopa = None;
        m.mudar(0, Fazer::Comer, 0.01);
        m.passar(0.05);
        assert_eq!(m.estoque[1], 39);
        // Quente: a neve não pede lenha.
        assert!(m.lenha_da_noite(crate::Tempo::Neve) > 4);
        com(&mut m, Efeito::Quente);
        assert_eq!(m.lenha_da_noite(crate::Tempo::Neve), 0);
        // Brilho: a luz chega aonde não chegava.
        let p = rumo(200.0) * 7.6;
        m.lugares[0].aceso = true;
        assert_eq!(m.luz_em(p), 0.0);
        com(&mut m, Efeito::Brilho);
        assert!(m.luz_em(p) > 0.0);
        // Doce: terceiro cutucão não dá birra.
        com(&mut m, Efeito::Doce);
        let i = 4;
        for _ in 0..4 {
            m.mudar(i, Fazer::Parado, 9.0);
            m.cutucar(m.gnomos[i].id);
        }
        assert_ne!(m.gnomos[i].fazer, Fazer::Birra);
        // Fedida: a praga volta da porta.
        com(&mut m, Efeito::Fedida);
        m.praga = Some((crate::Praga::Formiga, 0.0, 0));
        m.passar(0.05);
        assert!(m.insetos.is_empty() && m.praga.is_none());
    }
}
