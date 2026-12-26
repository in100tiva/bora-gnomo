//! Desfazer e refazer o que a mão arrumou na vila. Quem sabe que volta atrás experimenta sem medo.
use crate::casa::Cara;
use crate::mundo::Mundo;
use crate::obra::{Lugar, Tipo};
use crate::terreno::Arranjo;
use crate::{Evento, Parte, Tempo, falas};
use glam::Vec2;

/// Quantas mexidas a mão lembra. Só valem com a partida aberta: não vão para o arquivo.
const LEMBRA: usize = 40;

/// O que uma mexida mudou, como era antes dela. Desfazer troca isto pelo que há agora, e refazer destroca.
#[derive(Clone, Debug)]
pub(crate) enum Era {
    /// O chão pintado, os morros e o que a mata pôs na vila.
    Chao(Arranjo),
    /// Um lugar. `None`: ainda não existia.
    Lugar(u32, Option<Box<Lugar>>),
    /// A pintura e os enfeites de uma casa.
    Cara(u32, Cara),
    /// A melhoria que um lugar pediu quando estava neste nível, e quanto dela já ia feito. `None`: nem começada.
    Reforma(u32, u8, Option<f32>),
}

impl Era {
    fn lugar(&self) -> Option<u32> {
        match self {
            Era::Chao(_) => None,
            Era::Lugar(id, _) | Era::Cara(id, _) | Era::Reforma(id, ..) => Some(*id),
        }
    }
}

#[derive(Clone, Debug)]
struct Antes {
    era: Era,
    /// O que se ergueu depois da mexida tem número daqui para cima.
    proximo: u32,
}

#[derive(Clone, Debug, Default)]
pub struct Voltas {
    atras: Vec<Antes>,
    adiante: Vec<Antes>,
    /// O chão antes da pincelada que ainda não acabou.
    risco: Option<Arranjo>,
}

/// Por que a mexida não volta, e se ela continua na lista para outra vez.
type Nao = (String, bool);

impl Mundo {
    /// Quantas mexidas dá para desfazer e quantas para refazer.
    pub fn voltas(&self) -> (usize, usize) {
        let riscou = self.voltas.risco.as_ref().is_some_and(|a| *a != self.arranjo);
        (self.voltas.atras.len() + usize::from(riscou), if riscou { 0 } else { self.voltas.adiante.len() })
    }

    /// Guarda como era o que acabou de mudar. O que estava desfeito não se refaz mais.
    pub(crate) fn lembrar(&mut self, era: Era) {
        let v = &mut self.voltas;
        v.adiante.clear();
        v.atras.push(Antes { era, proximo: self.proximo });
        if v.atras.len() > LEMBRA {
            v.atras.remove(0);
        }
    }
    /// O lugar se foi de vez: o que a mão fez nele não volta mais.
    pub(crate) fn esquecer(&mut self, id: u32) {
        self.voltas.atras.retain(|a| a.era.lugar() != Some(id));
        self.voltas.adiante.retain(|a| a.era.lugar() != Some(id));
    }

    /// O pincel encostou no chão: daqui até ele levantar é uma mexida só.
    pub(crate) fn baixar_pincel(&mut self) {
        if self.voltas.risco.is_none() {
            self.voltas.risco = Some(self.arranjo.clone());
        }
    }
    pub fn levantar_pincel(&mut self) {
        if let Some(antes) = self.voltas.risco.take().filter(|a| *a != self.arranjo) {
            self.lembrar(Era::Chao(antes));
        }
    }

    /// Desfaz a última mexida. O erro diz por que ela não volta.
    pub fn desfazer(&mut self) -> Result<(), String> {
        self.voltar(false)
    }
    pub fn refazer(&mut self) -> Result<(), String> {
        self.voltar(true)
    }

    fn voltar(&mut self, adiante: bool) -> Result<(), String> {
        self.levantar_pincel();
        loop {
            let pilha = if adiante { &mut self.voltas.adiante } else { &mut self.voltas.atras };
            let Some(v) = pilha.pop() else { return Err(if adiante { "Nada para refazer." } else { "Nada para desfazer." }.into()) };
            match self.trocar(&v.era, v.proximo) {
                Ok(Some(era)) => {
                    let agora = Antes { era, proximo: v.proximo };
                    if adiante { &mut self.voltas.atras } else { &mut self.voltas.adiante }.push(agora);
                    return Ok(());
                }
                // Já não existe: a mexida de antes é que vale.
                Ok(None) => {}
                Err((porque, fica)) => {
                    if fica {
                        if adiante { &mut self.voltas.adiante } else { &mut self.voltas.atras }.push(v);
                    }
                    return Err(porque);
                }
            }
        }
    }

    /// Deixa como em `era` e devolve como estava. `None`: não havia o que trocar.
    fn trocar(&mut self, era: &Era, desde: u32) -> Result<Option<Era>, Nao> {
        let (agora, onde) = match era {
            Era::Chao(chao) => {
                // Varal, cerca e pedra também não voltam para dentro do que se ergueu depois.
                let mut mapa = self.mapa.clone();
                mapa.arrumar(&self.lugares, chao);
                let mut voltam = mapa.enfeites.iter().filter(|e| !self.mapa.enfeites.contains(e));
                voltam.try_for_each(|e| self.vago(e.p, e.raio() * 0.7, desde))?;
                (Era::Chao(std::mem::replace(&mut self.arranjo, chao.clone())), None)
            }
            Era::Lugar(id, era) => {
                let ha = self.lugar(*id).cloned();
                let onde = match (era, &ha) {
                    // Mudou de lugar: volta para onde estava, com o que ganhou de lá para cá.
                    (Some(era), Some(_)) => {
                        self.vago(era.p, era.tipo.raio(), desde)?;
                        self.despejar(*id);
                        self.lugares.iter_mut().filter(|l| l.id == *id).for_each(|l| (l.p, l.giro) = (era.p, era.giro));
                        era.p
                    }
                    // Foi erguido: sai e devolve tudo. Obra pronta só se desmonta pela ficha.
                    (None, Some(l)) => {
                        if !l.tipo.enfeite() && l.obra >= 1.0 {
                            return Err(("Isso já ficou pronto. Quem desmonta é a ficha.".into(), false));
                        }
                        self.remover(*id);
                        self.devolver(self.custo(l.tipo));
                        l.p
                    }
                    // Boneco guardado para depois do degelo derreteu na mão.
                    (Some(era), None) if era.tipo == Tipo::Boneco && self.tempo != Tempo::Neve => return Ok(None),
                    // Foi tirado: volta para o lugar, e o material sai de novo. A vela, acesa ou não conforme a hora.
                    (Some(era), None) => {
                        self.vago(era.p, era.tipo.raio(), desde)?;
                        self.pagar(self.custo(era.tipo))?;
                        self.lugares.push(Lugar { aceso: era.tipo == Tipo::PosteVela && self.parte == Parte::Noite, ..(**era).clone() });
                        era.p
                    }
                    (None, None) => return Ok(None),
                };
                (Era::Lugar(*id, ha.map(Box::new)), Some(onde))
            }
            Era::Cara(id, cara) => {
                let Some((era, p)) = self.lugar(*id).map(|l| (l.cara, l.p)) else { return Ok(None) };
                self.trocar_cara(*id, *cara).map_err(|e| (e, true))?;
                (Era::Cara(*id, era), Some(p))
            }
            Era::Reforma(id, nivel, feito) => {
                let Some((l, preco)) = self.lugar(*id).and_then(|l| Some((l, l.tipo.nivel(nivel + 1)?.custo))) else { return Ok(None) };
                if l.nivel > *nivel {
                    return Err(("A melhoria já ficou pronta.".into(), false));
                }
                // O andar já saiu, ou o besouro derrubou tudo no meio da melhoria: não há o que devolver nem o que continuar.
                if l.nivel < *nivel || l.quebrado() || l.reforma.is_some() == feito.is_some() {
                    return Ok(None);
                }
                let (agora, p) = (Era::Reforma(*id, l.nivel, l.reforma), l.p);
                if feito.is_some() { self.pagar(preco)? } else { self.devolver(preco) }
                self.lugares.iter_mut().filter(|l| l.id == *id).for_each(|l| l.reforma = *feito);
                (agora, Some(p))
            }
        };
        self.refazer_grade();
        self.desviar();
        self.eventos.extend(onde.map(Evento::Mudou));
        Ok(Some(agora))
    }

    pub(crate) fn devolver(&mut self, custo: [u32; 5]) {
        self.estoque.iter_mut().zip(custo).for_each(|(e, c)| *e += c);
    }
    fn pagar(&mut self, custo: [u32; 5]) -> Result<(), Nao> {
        if self.gastar(custo) { Ok(()) } else { Err((format!("{}.", falas::falta(&custo, &self.estoque)), true)) }
    }

    /// O canto para onde a coisa volta segue vago? Só atrapalha o que se ergueu depois, e quem está na estaca.
    fn vago(&self, p: Vec2, raio: f32, desde: u32) -> Result<(), Nao> {
        let perto = |q: Vec2, r: f32| q.distance(p) < raio + r;
        let novo = self.lugares.iter().any(|o| o.id >= desde && perto(o.p, o.tipo.raio() * 0.85));
        let estaca = self.ladroes.iter().filter(|q| q.preso()).any(|q| q.estaca.is_some_and(|e| perto(e.0, 1.0)));
        if novo || estaca { Err(("Já tem outra coisa lá.".into(), true)) } else { Ok(()) }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::casa::{Adorno, Pintura};
    use crate::obra::Moldes;
    use crate::rumo;
    use crate::terreno::{Coisa, Pincel};
    use glam::vec2;

    /// O que desfazer promete devolver: o chão, onde cada coisa está, a cara dela, a obra e o material.
    type Retrato = (Arranjo, Vec<(u32, Vec2, f32, Cara, Option<f32>)>, [u32; 5]);
    fn retrato(m: &Mundo) -> Retrato {
        let mut l: Vec<_> = m.lugares.iter().map(|l| (l.id, l.p, l.giro, l.cara, l.reforma)).collect();
        l.sort_by_key(|l| l.0);
        (m.arranjo.clone(), l, m.estoque)
    }
    fn vago(m: &Mundo, c: Coisa) -> Vec2 {
        (0..600).map(|k| rumo(k as f32 * 137.5) * (6.0 + 13.0 * k as f32 / 600.0)).find(|p| m.cabe_coisa(c, *p).is_ok()).expect("um canto livre")
    }
    fn canto(m: &Mundo, t: Tipo) -> Vec2 {
        (0..600).map(|k| rumo(k as f32 * 137.5) * (6.0 + 13.0 * k as f32 / 600.0)).find(|p| m.cabe(t, *p).is_ok()).expect("um canto livre")
    }

    #[test]
    fn desfaz_tudo_na_ordem_e_refaz_igual() {
        let mut m = Mundo::novo(3, Moldes::de_teste());
        (m.dia, m.estoque) = (5, [60; 5]);
        let mut fotos = vec![retrato(&m)];
        let bota = m.lugares.iter().find(|l| l.tipo == Tipo::Bota).map_or(0, |l| l.id);
        let cerca = m.mapa.enfeites.iter().position(|e| e.nome == "cerca_fosforo").expect("cerca");
        let mut guarda = |m: &mut Mundo| {
            m.levantar_pincel();
            fotos.push(retrato(m));
        };
        // Mudar casa e cerca, riscar com a mão parando no meio, erguer morro, pôr enfeite, tirar enfeite e tirar cerca.
        let p = vago(&m, Coisa::Lugar(bota));
        m.mudar_de_lugar(Coisa::Lugar(bota), p, 75.0).expect("cabe");
        guarda(&mut m);
        let p = vago(&m, Coisa::Enfeite(cerca));
        m.mudar_de_lugar(Coisa::Enfeite(cerca), p, 30.0).expect("cabe");
        guarda(&mut m);
        for k in 0..20 {
            m.riscar(Pincel::Caminho, vec2(-14.0, 6.0 + k as f32 * 0.3), vec2(-14.0, 6.3 + k as f32 * 0.3), 0.02);
        }
        guarda(&mut m);
        for _ in 0..40 {
            m.riscar(Pincel::Subir, vec2(-3.0, 9.0), vec2(-3.0, 9.0), 0.05);
        }
        guarda(&mut m);
        let p = canto(&m, Tipo::Flores);
        let flor = m.construir(Tipo::Flores, p, 15.0).expect("cabe");
        guarda(&mut m);
        assert!(m.tirar(Coisa::Lugar(flor)));
        guarda(&mut m);
        let cerca = m.mapa.enfeites.iter().position(|e| e.nome == "cerca_fosforo").expect("cerca");
        assert!(m.tirar(Coisa::Enfeite(cerca)));
        guarda(&mut m);
        // A cara da casa: tinta, enfeite posto e enfeite tirado. E a melhoria que começou.
        assert!(m.pintar(bota, Pintura::Telhado, 4));
        guarda(&mut m);
        assert_eq!(m.adornar(bota, Adorno::Lanternas), Ok(true));
        guarda(&mut m);
        assert_eq!(m.adornar(bota, Adorno::Lanternas), Ok(false));
        guarda(&mut m);
        m.melhorar(bota).expect("paga");
        guarda(&mut m);

        let n = fotos.len() - 1;
        assert_eq!(m.voltas(), (n, 0));
        for k in (0..n).rev() {
            assert_eq!(m.desfazer(), Ok(()), "a mexida {k}");
            assert_eq!(retrato(&m), fotos[k], "não voltou ao que era antes da mexida {k}");
        }
        assert_eq!((m.desfazer().is_err(), m.voltas()), (true, (0, n)));
        for (k, foto) in fotos.iter().enumerate().skip(1) {
            assert_eq!(m.refazer(), Ok(()), "refazer {k}");
            assert_eq!(&retrato(&m), foto, "refeito diferente: {k}");
        }
        // Mexer de novo depois de voltar esquece o que estava desfeito.
        m.desfazer().expect("volta");
        m.riscar(Pincel::Relva, vec2(-10.0, 9.0), vec2(-9.0, 9.0), 0.02);
        assert_eq!(m.voltas().1, 0);
        assert!(m.refazer().is_err());
    }

    #[test]
    fn so_volta_para_canto_vago_e_o_que_ficou_pronto_fica() {
        let mut m = Mundo::novo(3, Moldes::de_teste());
        (m.dia, m.estoque) = (5, [90; 5]);
        let id = m.lugares.iter().find(|l| l.tipo == Tipo::Lenheiro).map_or(0, |l| l.id);
        let (de, giro) = m.lugar(id).map(|l| (l.p, l.giro)).expect("existe");
        let p = vago(&m, Coisa::Lugar(id));
        m.mudar_de_lugar(Coisa::Lugar(id), p, 0.0).expect("cabe");
        // Uma casa ocupou o canto de onde ele saiu. A obra dela é a última mexida: desfeita, o canto vaga.
        let casa = m.construir(Tipo::CasaCogumelo, de, 0.0).expect("cabe");
        let gasto = m.estoque;
        assert_eq!(m.desfazer(), Ok(()));
        assert!(m.lugar(casa).is_none() && m.estoque == [90; 5] && gasto != m.estoque, "obra errada não devolveu tudo");
        assert_eq!(m.refazer(), Ok(()));
        assert_eq!(m.estoque, gasto);
        // Pronta, ela não some com um Z: o jogo diz onde se desmonta. E ninguém volta para cima dela.
        m.lugares.iter_mut().filter(|l| l.id == casa).for_each(|l| l.obra = 1.0);
        assert!(m.desfazer().is_err_and(|e| e.contains("ficha")));
        assert_eq!(m.desfazer(), Err("Já tem outra coisa lá.".into()));
        assert!(m.lugar(casa).is_some() && m.lugar(id).is_some_and(|l| l.p == p));
        // Saiu da frente, volta.
        assert!(m.desmontar(casa));
        assert_eq!(m.desfazer(), Ok(()));
        assert!(m.lugar(id).is_some_and(|l| (l.p, l.giro) == (de, giro)));
        // Nem para cima de quem está amarrado na estaca. Solto, volta.
        m.mudar_de_lugar(Coisa::Lugar(id), p, 0.0).expect("cabe");
        m.trama.fila = vec![(0.0, crate::Meia::Fina, 0)];
        (m.parte, m.hora) = (crate::Parte::Noite, 1.0);
        m.passar(0.03);
        (m.ladroes[0].fazer, m.ladroes[0].estaca) = (crate::Trama::Estaca, Some((de, 0.0)));
        assert_eq!(m.desfazer(), Err("Já tem outra coisa lá.".into()));
        (m.parte, m.hora) = (crate::Parte::Servico, 0.0);
        m.ladroes.clear();
        assert_eq!(m.desfazer(), Ok(()));
        // Sem material o enfeite tirado não volta de graça.
        let p = canto(&m, Tipo::Flores);
        let flor = m.construir(Tipo::Flores, p, 0.0).expect("cabe");
        assert!(m.tirar(Coisa::Lugar(flor)));
        m.estoque = [0; 5];
        assert!(m.desfazer().is_err() && m.lugar(flor).is_none());
        m.estoque = [9; 5];
        assert!(m.desfazer().is_ok() && m.lugar(flor).is_some());
        // Não lembra mais que a conta, e nada disso vai para o arquivo.
        for k in 0..60 {
            m.riscar([Pincel::Caminho, Pincel::Relva][k % 2], vec2(-14.0, 5.0), vec2(-14.0, 5.0), 0.02);
            m.levantar_pincel();
        }
        assert_eq!(m.voltas().0, LEMBRA);
        assert_eq!(Mundo::abrir(&m.salvar(), Moldes::de_teste()).expect("abre").voltas(), (0, 0));
    }

    /// Casa desmontada pela ficha e boneco que o sol levou não renascem por um Z.
    #[test]
    fn o_que_se_foi_de_vez_nao_volta_por_um_z() {
        let mut m = Mundo::novo(3, Moldes::de_teste());
        (m.dia, m.estoque, m.neve, m.tempo) = (5, [90; 5], 1.0, Tempo::Neve);
        let p = canto(&m, Tipo::CasaCogumelo);
        let casa = m.construir(Tipo::CasaCogumelo, p, 0.0).expect("cabe");
        m.lugares.iter_mut().filter(|l| l.id == casa).for_each(|l| l.obra = 1.0);
        let q = vago(&m, Coisa::Lugar(casa));
        m.mudar_de_lugar(Coisa::Lugar(casa), q, 0.0).expect("cabe");
        assert!(m.pintar(casa, Pintura::Porta, 3));
        assert!(m.desmontar(casa));
        assert_eq!(m.voltas(), (0, 0));
        let p = canto(&m, Tipo::Boneco);
        let boneco = m.construir(Tipo::Boneco, p, 0.0).expect("neva");
        let q = vago(&m, Coisa::Lugar(boneco));
        m.mudar_de_lugar(Coisa::Lugar(boneco), q, 0.0).expect("cabe");
        // Nem o que se guardou antes do degelo: seria outra pimenta amanhã.
        let p = canto(&m, Tipo::Boneco);
        let guardado = m.construir(Tipo::Boneco, p, 0.0).expect("neva");
        assert!(m.tirar(Coisa::Lugar(guardado)));
        m.tempo = Tempo::Sol;
        m.derreter();
        assert!(m.desfazer().is_err() && [boneco, guardado, casa].iter().all(|id| m.lugar(*id).is_none()));
        // Melhoria pronta também fica.
        let lata = m.lugares.iter().find(|l| l.tipo == Tipo::Canteiro).map_or(0, |l| l.id);
        m.melhorar(lata).expect("paga");
        m.lugares.iter_mut().filter(|l| l.id == lata).for_each(|l| (l.reforma, l.nivel) = (None, 1));
        let tem = m.estoque;
        assert_eq!(m.desfazer(), Err("A melhoria já ficou pronta.".into()));
        assert!(m.estoque == tem && m.lugar(lata).is_some_and(|l| l.nivel == 1));
        assert_eq!(m.voltas(), (0, 0));
    }

    /// Varal e cerca que mudaram de canto não voltam para dentro do que se ergueu no canto deles.
    #[test]
    fn enfeite_da_mata_nao_volta_para_dentro_de_obra() {
        let mut m = Mundo::novo(3, Moldes::de_teste());
        (m.dia, m.estoque) = (5, [90; 5]);
        for nome in ["varal", "cerca_fosforo"] {
            let k = m.mapa.enfeites.iter().position(|e| e.nome == nome).expect("nasce com a vila");
            let (de, p) = (m.mapa.enfeites[k].p, vago(&m, Coisa::Enfeite(k)));
            m.mudar_de_lugar(Coisa::Enfeite(k), p, 0.0).expect("cabe");
            let lampiao = m.construir(Tipo::Lampiao, de, 0.0).expect("cabe");
            m.lugares.iter_mut().filter(|l| l.id == lampiao).for_each(|l| l.obra = 1.0);
            assert!(m.desfazer().is_err_and(|e| e.contains("ficha")));
            assert_eq!(m.desfazer(), Err("Já tem outra coisa lá.".into()), "{nome}");
            assert!(m.mapa.enfeites.iter().all(|e| e.p != de));
            assert!(m.desmontar(lampiao));
            assert_eq!(m.desfazer(), Ok(()));
            assert!(m.mapa.enfeites.iter().any(|e| e.nome == nome && e.p == de));
        }
    }

    /// Tirar andar do predinho não apaga da lista as mudanças dele: o Z seguinte poria outra coisa dentro dele.
    #[test]
    fn sem_um_andar_o_predinho_ainda_volta_para_onde_estava() {
        let mut m = Mundo::novo(3, Moldes::de_teste());
        (m.dia, m.estoque) = (6, [90; 5]);
        let p = canto(&m, Tipo::Predio);
        let predio = m.construir(Tipo::Predio, p, 0.0).expect("cabe");
        m.lugares.iter_mut().filter(|l| l.id == predio).for_each(|l| l.obra = 1.0);
        let lenheiro = m.lugares.iter().find(|l| l.tipo == Tipo::Lenheiro).map_or(0, |l| l.id);
        let de = m.lugar(lenheiro).map(|l| l.p).expect("existe");
        let q = vago(&m, Coisa::Lugar(lenheiro));
        m.mudar_de_lugar(Coisa::Lugar(lenheiro), q, 0.0).expect("cabe");
        m.mudar_de_lugar(Coisa::Lugar(predio), de, 0.0).expect("vagou");
        for n in 1..=2 {
            m.melhorar(predio).expect("paga");
            m.lugares.iter_mut().filter(|l| l.id == predio).for_each(|l| (l.reforma, l.nivel) = (None, n));
        }
        assert!(m.desmontar(predio) && m.desmontar(predio));
        let tem = m.estoque;
        assert_eq!((m.desfazer(), m.lugar(predio).map(|l| l.p)), (Ok(()), Some(p)));
        assert_eq!((m.desfazer(), m.lugar(lenheiro).map(|l| l.p)), (Ok(()), Some(de)));
        // E o andar que saiu não devolve outra vez.
        assert_eq!(m.estoque, tem);
    }

    /// O poste de vela tirado de dia e devolvido de noite volta aceso, como os outros. Devolvido de dia, apagado.
    #[test]
    fn vela_devolvida_segue_a_hora() {
        let mut m = Mundo::novo(3, Moldes::de_teste());
        (m.dia, m.estoque) = (5, [90; 5]);
        let p = canto(&m, Tipo::PosteVela);
        let vela = m.construir(Tipo::PosteVela, p, 0.0).expect("cabe");
        for (tirado, posto) in [(Parte::Servico, Parte::Noite), (Parte::Noite, Parte::Servico)] {
            m.parte = tirado;
            assert!(m.tirar(Coisa::Lugar(vela)));
            m.parte = posto;
            assert_eq!(m.desfazer(), Ok(()));
            assert_eq!(m.lugar(vela).map(|l| l.aceso), Some(posto == Parte::Noite));
        }
    }
}