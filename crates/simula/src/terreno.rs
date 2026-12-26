//! Arrumar a vila: mudar as coisas de lugar, abrir caminho, plantar relva, levantar e cavar o chão.
use crate::gente::{Fazer, Motivo};
use crate::inseto::{Bote, Praga};
use crate::mapa::{CLAREIRA, MARGEM, celula, corpo, meio_da_celula};
use crate::mundo::Mundo;
use crate::obra::{Lugar, Tipo};
use crate::volta::Era;
use crate::rumo;
use glam::Vec2;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Um enfeite da mata que saiu de onde a semente o pôs.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Movido {
    pub de: Vec2,
    /// Lugar e giro novos. `None` = o jogador tirou.
    pub para: Option<(Vec2, f32)>,
}

/// Tudo o que o jogador mudou no chão da vila, por cima do que a semente fez.
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Arranjo {
    pub movidos: Vec<Movido>,
    /// Célula pintada: falso = caminho de terra, verdadeiro = relva por cima da trilha.
    pub chao: BTreeMap<u16, bool>,
    /// Morro e vala, em centésimos de u.
    pub relevo: BTreeMap<u16, i16>,
}

impl Arranjo {
    pub(crate) fn certo(&self) -> bool {
        self.movidos.len() < 2000
            && self.movidos.iter().all(|m| m.de.is_finite() && m.para.is_none_or(|p| p.0.is_finite() && p.0.length() < 40.0 && p.1.is_finite()))
            && self.relevo.values().all(|h| (VALA..=MORRO).contains(h))
    }
}

/// Uma coisa que a mão pode mudar de lugar.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Coisa {
    Lugar(u32),
    /// Posição em `Mapa::enfeites`.
    Enfeite(usize),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pincel {
    Caminho,
    Relva,
    Subir,
    Cavar,
    /// Devolve o chão à altura em que nasceu.
    Aplainar,
}

impl Pincel {
    /// O pincel que desmancha o que este faz. O de aplainar já desmancha os dois de altura.
    pub fn contrario(self) -> Pincel {
        match self {
            Pincel::Caminho => Pincel::Relva,
            Pincel::Relva => Pincel::Caminho,
            Pincel::Subir => Pincel::Cavar,
            Pincel::Cavar => Pincel::Subir,
            Pincel::Aplainar => Pincel::Aplainar,
        }
    }
    /// Raio do pincel no chão, em u.
    pub fn raio(self) -> f32 {
        if matches!(self, Pincel::Caminho | Pincel::Relva) { 0.75 } else { 2.4 }
    }
}

/// Até onde se levanta e se cava, em centésimos de u.
const MORRO: i16 = 140;
const VALA: i16 = -35;
/// O pincel de altura trabalha em passos deste tanto de segundo: assim a pressa do computador não muda o morro.
const PASSO: f32 = 0.05;
/// Quanto sobe no meio do pincel a cada passo, em centésimos de u.
const FORCA: f32 = 6.0;
/// Meio comprimento de um lance de cerca.
const LANCE: f32 = 1.2;
/// Altura em que o vigia enxerga melhor e o moinho pega mais vento.
pub const ALTO: f32 = 0.5;

impl Mundo {
    /// Onde está a coisa agora, para onde olha e o raio dela no chão.
    pub fn onde_esta(&self, c: Coisa) -> Option<(Vec2, f32, f32)> {
        match c {
            Coisa::Lugar(id) => self.lugar(id).map(|l| (l.p, l.giro, l.tipo.raio())),
            Coisa::Enfeite(k) => self.mapa.enfeites.get(k).map(|e| (e.p, e.giro, e.raio())),
        }
    }

    /// Dá para a mão levar isto? A fogueira e a ponte ficam onde estão, e as pilhas vão atrás do galpão.
    pub fn se_muda(&self, c: Coisa) -> bool {
        match c {
            Coisa::Lugar(id) => self.lugar(id).is_some_and(|l| !matches!(l.tipo, Tipo::Fogueira | Tipo::Ponte)),
            Coisa::Enfeite(k) => self.mapa.enfeites.get(k).is_some_and(|e| !e.nome.starts_with("estoque") && e.p.length() < CLAREIRA + 3.0) && self.mapa.nasceu(k, &self.arranjo).is_some(),
        }
    }

    /// A coisa cabe em `p`? O lugar em que ela já está não atrapalha.
    pub fn cabe_coisa(&self, c: Coisa, p: Vec2) -> Result<(), &'static str> {
        if !self.se_muda(c) {
            return Err("Isto não sai daqui");
        }
        match c {
            Coisa::Lugar(id) => self.lugar(id).map_or(Err("Isto não sai daqui"), |l| self.cabe_sem(l.tipo, p, Some(id))),
            Coisa::Enfeite(k) => {
                let r = self.onde_esta(c).map_or(0.4, |x| x.2);
                if p.length() > CLAREIRA + 1.0 {
                    return Err("Fora da clareira");
                }
                if self.mapa.dist_riacho(p) < MARGEM + r * 0.6 {
                    return Err("Perto demais do riacho");
                }
                let lugar = self.lugares.iter().any(|l| l.p.distance(p) < r * 0.7 + l.tipo.raio() * 0.85);
                let outro = self.mapa.enfeites.iter().enumerate().any(|(o, e)| o != k && corpo(e.nome) > 0.0 && e.p.distance(p) < (r + corpo(e.nome) * e.escala) * 0.8);
                if lugar || outro { Err("Já tem coisa aqui") } else { Ok(()) }
            }
        }
    }

    /// Muda a coisa de lugar. É de graça e na hora; quem estava lá sai e volta.
    pub fn mudar_de_lugar(&mut self, c: Coisa, p: Vec2, giro: f32) -> Result<(), &'static str> {
        self.cabe_coisa(c, p)?;
        self.levantar_pincel();
        match c {
            Coisa::Lugar(id) => {
                self.lembrar(Era::Lugar(id, self.lugar(id).cloned().map(Box::new)));
                self.despejar(id);
                if let Some(l) = self.lugar_mut(id) {
                    (l.p, l.giro) = (p, giro);
                }
            }
            Coisa::Enfeite(k) => {
                let Some(de) = self.mapa.nasceu(k, &self.arranjo) else { return Err("Isto não sai daqui") };
                self.lembrar(Era::Chao(self.arranjo.clone()));
                self.arranjo.movidos.retain(|m| m.de != de);
                self.arranjo.movidos.push(Movido { de, para: Some((p, giro)) });
            }
        }
        self.contas.mudancas += 1;
        self.refazer_grade();
        self.desviar();
        self.eventos.push(crate::Evento::Mudou(p));
        Ok(())
    }

    /// Tira o enfeite da vila. O que o jogador comprou devolve o material; construção se desmonta pela ficha.
    pub fn tirar(&mut self, c: Coisa) -> bool {
        if !self.se_muda(c) {
            return false;
        }
        self.levantar_pincel();
        match c {
            Coisa::Lugar(id) => self.lugar(id).is_some_and(|l| l.tipo.enfeite()) && self.desmontar(id),
            Coisa::Enfeite(k) => {
                let Some(de) = self.mapa.nasceu(k, &self.arranjo) else { return false };
                self.lembrar(Era::Chao(self.arranjo.clone()));
                self.arranjo.movidos.retain(|m| m.de != de);
                self.arranjo.movidos.push(Movido { de, para: None });
                self.refazer_grade();
                true
            }
        }
    }

    /// Quem usa o lugar `id` larga o que fazia nele e decide de novo daqui a um instante.
    pub(crate) fn despejar(&mut self, id: u32) {
        for i in 0..self.gnomos.len() {
            let g = &self.gnomos[i];
            let no_posto = g.posto.is_some_and(|p| p.lugar == id);
            let sai = g.cama == Some(id)
                || match g.fazer {
                    Fazer::Esconder(l) | Fazer::Construir(l) | Fazer::Descarregar(l) | Fazer::Varrer(l) => l == id,
                    Fazer::Trabalhar | Fazer::Vigiar | Fazer::Bocejar | Fazer::Fingir | Fazer::Admirar | Fazer::Empacar => no_posto,
                    Fazer::Andar(Motivo::Posto) => no_posto,
                    Fazer::Andar(Motivo::Entrega(l) | Motivo::Cama(l) | Motivo::Esconder(l) | Motivo::Obra(l) | Motivo::Neve(l)) => l == id,
                    Fazer::Andar(Motivo::Casa) => true,
                    _ => false,
                };
            if sai {
                self.sair_do_canto(i);
                self.mudar(i, Fazer::Parado, 0.3);
            }
        }
    }

    /// O chão livre mudou: tira quem ficou dentro de alguma coisa e refaz o caminho de quem anda.
    pub(crate) fn desviar(&mut self) {
        for i in 0..self.gnomos.len() {
            let g = &self.gnomos[i];
            let solto = g.visivel() && g.cama.is_none() && g.alto < 0.1 && matches!(g.fazer, Fazer::Andar(_) | Fazer::Parado | Fazer::Cochilar | Fazer::Conversar(_) | Fazer::Comemorar | Fazer::Birra);
            if !solto {
                continue;
            }
            let p = if self.sentado(g) { g.p } else { self.grade.perto(g.p) };
            let rota = g.rota.last().map(|fim| self.grade.rota(p, *fim));
            self.gnomos[i].p = p;
            if let Some(r) = rota {
                self.gnomos[i].rota = r;
            }
        }
        for k in 0..self.ladroes.len() {
            if let Some(fim) = self.ladroes[k].rota.last().copied() {
                self.ladroes[k].rota = self.grade.rota(self.ladroes[k].p, fim);
            }
        }
        for k in 0..self.insetos.len() {
            let i = &self.insetos[k];
            let fim = i.rota.last().copied().unwrap_or(i.p);
            // O que ele quer, e de que distância alcança.
            let quer = match i.praga {
                Praga::Formiga => self.mapa.enfeites.iter().find(|e| e.nome == "estoque_cogumelo").map(|e| (e.p, 2.5)),
                Praga::Besouro => i.alvo.and_then(|a| self.lugar(a)).map(|l| (l.p, l.tipo.raio() + 1.0)),
            };
            if matches!(i.fazer, Bote::Vir | Bote::Comer) && quer.is_some_and(|(p, alcance)| p.distance(fim) > alcance) {
                // Foi para outro canto: ele vai atrás.
                self.insetos[k].alvo = None;
                self.farejar(k, k);
            } else if !i.rota.is_empty() {
                self.insetos[k].rota = self.grade.rota(i.p, fim);
            }
        }
    }

    /// A cerca procura a ponta de outra cerca por perto e emenda nela. O resto fica onde a mão está.
    pub fn encaixar(&self, cerca: bool, p: Vec2, giro: f32, menos: Option<Coisa>) -> Vec2 {
        if !cerca {
            return p;
        }
        let pontas = |p: Vec2, giro: f32| [p + rumo(giro + 90.0) * LANCE, p - rumo(giro + 90.0) * LANCE];
        let das_obras = self.lugares.iter().filter(|l| l.tipo == Tipo::Cerca && menos != Some(Coisa::Lugar(l.id))).map(|l| (l.p, l.giro));
        let da_mata = self.mapa.enfeites.iter().enumerate().filter(|(k, e)| e.nome == "cerca_fosforo" && menos != Some(Coisa::Enfeite(*k))).map(|(_, e)| (e.p, e.giro));
        let mut melhor = (0.8, p);
        for (q, g) in das_obras.chain(da_mata) {
            for a in pontas(q, g) {
                for b in pontas(p, giro) {
                    if a.distance(b) < melhor.0 {
                        melhor = (a.distance(b), p + a - b);
                    }
                }
            }
        }
        melhor.1
    }

    /// Passa o pincel no chão por `dt` segundos. Devolve se dá para mexer ali.
    pub fn pincelar(&mut self, qual: Pincel, p: Vec2, dt: f32) -> bool {
        self.riscar(qual, p, p, dt)
    }

    /// Passa o pincel de `de` até `p`, em linha reta: mão ligeira não deixa falha no caminho. Devolve se dá para mexer em `p`.
    pub fn riscar(&mut self, qual: Pincel, de: Vec2, p: Vec2, dt: f32) -> bool {
        if p.length() > CLAREIRA {
            return false;
        }
        self.baixar_pincel();
        // O morro cresce onde a mão está; o caminho, por onde ela passou.
        let n = if matches!(qual, Pincel::Caminho | Pincel::Relva) { (de.distance(p) / 0.4).ceil().max(1.0) as usize } else { 1 };
        let mexeu = (1..=n).fold(false, |m, k| self.pincelada(qual, de.lerp(p, k as f32 / n as f32), dt) | m);
        if mexeu {
            // Casa, árvore e água continuam onde estavam: por onde se anda não muda, só o quanto rende andar.
            self.mapa.arrumar(&self.lugares, &self.arranjo);
            self.grade.repintar(&self.mapa);
            self.refazer_bonus();
        }
        self.mapa.dist_riacho(p) > MARGEM
    }

    /// Uma batida do pincel. Devolve se mudou alguma coisa.
    fn pincelada(&mut self, qual: Pincel, p: Vec2, dt: f32) -> bool {
        let r = qual.raio();
        let em_volta: Vec<(u16, f32)> = {
            let n = (r / 0.5).ceil() as i32;
            let mut v: Vec<(u16, f32)> = (-n..=n)
                .flat_map(|y| (-n..=n).map(move |x| Vec2::new(x as f32, y as f32) * 0.5))
                .filter_map(|q| celula(p + q))
                .map(|k| (k, meio_da_celula(k).distance(p) / r))
                .filter(|x| x.1 < 1.0)
                .collect();
            v.sort_unstable_by_key(|x| x.0);
            v.dedup_by_key(|x| x.0);
            v
        };
        // A água, a ponte e o fogo ficam como estão.
        let livre = |m: &Mundo, k: u16, folga: f32| {
            let q = meio_da_celula(k);
            m.mapa.dist_riacho(q) > MARGEM + folga && q.length() > 4.4
        };
        let mut mexeu = false;
        match qual {
            Pincel::Caminho | Pincel::Relva => {
                for (k, _) in em_volta {
                    let relva = qual == Pincel::Relva;
                    if !livre(self, k, 0.3) || self.arranjo.chao.get(&k) == Some(&relva) {
                        continue;
                    }
                    self.contas.caminhos += u32::from(!relva);
                    self.arranjo.chao.insert(k, relva);
                    mexeu = true;
                }
            }
            Pincel::Subir | Pincel::Cavar | Pincel::Aplainar => {
                self.pincel_t += dt.min(0.25);
                while self.pincel_t >= PASSO {
                    self.pincel_t -= PASSO;
                    for (k, d) in &em_volta {
                        if !livre(self, *k, 2.2) {
                            continue;
                        }
                        let q = (1.0 - d * d).powi(2) * FORCA;
                        let h = self.arranjo.relevo.get(k).copied().unwrap_or(0);
                        let novo = match qual {
                            Pincel::Subir => h + q.round() as i16,
                            Pincel::Cavar => h - q.round() as i16,
                            _ => h - h.signum() * h.abs().min(q.ceil() as i16),
                        }
                        .clamp(VALA, MORRO);
                        if novo == 0 {
                            self.arranjo.relevo.remove(k);
                        } else {
                            self.arranjo.relevo.insert(*k, novo);
                        }
                        mexeu |= novo != h;
                    }
                }
            }
        }
        mexeu
    }

    /// O lugar está num alto?
    pub fn no_alto(&self, p: Vec2) -> bool {
        self.mapa.morro(p) >= ALTO
    }
}

impl Lugar {
    /// Do chão da vila para o chão do modelo: o contrário de `no_mundo`.
    pub fn no_modelo(&self, q: Vec2) -> Vec2 {
        let (f, d) = (rumo(self.giro), q - self.p);
        Vec2::new(d.dot(Vec2::new(f.y, -f.x)), d.dot(f))
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::obra::Moldes;
    use crate::robo::Robo;
    use glam::vec2;

    const DT: f32 = 1.0 / 30.0;

    fn de(m: &Mundo, t: Tipo) -> (u32, Vec2) {
        m.lugares.iter().find(|l| l.tipo == t).map(|l| (l.id, l.p)).expect("existe")
    }
    fn vago(m: &Mundo, c: Coisa) -> Vec2 {
        (0..600).map(|k| rumo(k as f32 * 137.5) * (6.0 + 13.0 * k as f32 / 600.0)).find(|p| m.cabe_coisa(c, *p).is_ok()).expect("um canto livre")
    }

    #[test]
    fn a_vila_inteira_muda_de_lugar_e_continua_trabalhando() {
        let (mut m, mut r) = (Mundo::novo(3, Moldes::de_teste()), Robo::novo(1.4, false));
        while m.dia < 2 || m.hora < 20.0 {
            m.passar(DT);
            r.passo(&mut m, DT);
        }
        for t in [Tipo::Lenheiro, Tipo::Canteiro, Tipo::Bota, Tipo::Galpao, Tipo::Toca, Tipo::Pedra, Tipo::Moita, Tipo::Rede] {
            let c = Coisa::Lugar(de(&m, t).0);
            let p = vago(&m, c);
            assert_eq!(m.mudar_de_lugar(c, p, 90.0), Ok(()), "{t:?}");
            assert_eq!(de(&m, t).1, p);
        }
        let antes = m.contas.entregue;
        while m.dia < 4 {
            m.passar(DT);
            r.passo(&mut m, DT);
        }
        assert!((0..3).all(|k| m.contas.entregue[k] > antes[k]), "alguém parou depois da mudança: {:?}", m.contas.entregue);
        // Volta igual do arquivo.
        let n = Mundo::abrir(&m.salvar(), Moldes::de_teste()).expect("abre");
        assert_eq!(n.mapa.mudou(&m.mapa), None);
        assert_eq!(de(&n, Tipo::Bota), de(&m, Tipo::Bota));
    }

    #[test]
    fn fogueira_ponte_e_pilha_nao_saem_do_lugar() {
        let mut m = Mundo::novo(3, Moldes::de_teste());
        for t in [Tipo::Fogueira, Tipo::Ponte] {
            let id = de(&m, t).0;
            assert!(m.mudar_de_lugar(Coisa::Lugar(id), vec2(3.0, 9.0), 0.0).is_err());
        }
        let pilha = m.mapa.enfeites.iter().position(|e| e.nome == "estoque_lenha").expect("a pilha");
        assert!(!m.se_muda(Coisa::Enfeite(pilha)));
        // Mas ela vai atrás do galpão.
        let (id, p) = de(&m, Tipo::Galpao);
        let longe = m.mapa.enfeites[pilha].p.distance(p);
        let q = vago(&m, Coisa::Lugar(id));
        m.mudar_de_lugar(Coisa::Lugar(id), q, 120.0).expect("cabe");
        assert!((m.mapa.enfeites[pilha].p.distance(q) - longe).abs() < 1e-3);
    }

    #[test]
    fn cerca_da_mata_se_move_se_tira_e_emenda_na_outra() {
        let mut m = Mundo::novo(3, Moldes::de_teste());
        let cercas = |m: &Mundo| m.mapa.enfeites.iter().filter(|e| e.nome == "cerca_fosforo").count();
        let antes = cercas(&m);
        let k = m.mapa.enfeites.iter().position(|e| e.nome == "cerca_fosforo").expect("cerca");
        let p = vago(&m, Coisa::Enfeite(k));
        m.mudar_de_lugar(Coisa::Enfeite(k), p, 0.0).expect("cabe");
        assert!(m.mapa.enfeites.iter().any(|e| e.nome == "cerca_fosforo" && e.p == p && e.giro == 0.0));
        // Outra, solta quase na ponta desta, emenda certinho.
        let q = m.encaixar(true, p + vec2(2.0, 0.3), 0.0, None);
        assert!(q.distance(p + vec2(2.4, 0.0)) < 1e-4, "ficou em {q}");
        assert_eq!(m.encaixar(true, p + vec2(0.0, 6.0), 0.0, None), p + vec2(0.0, 6.0), "grudou de longe");
        // Mover de novo parte do mesmo enfeite, e tirar some com ele.
        let k = m.mapa.enfeites.iter().position(|e| e.p == p).expect("a mesma");
        assert!(m.tirar(Coisa::Enfeite(k)));
        assert_eq!((cercas(&m), m.arranjo.movidos.len()), (antes - 1, 1));
        let n = Mundo::abrir(&m.salvar(), Moldes::de_teste()).expect("abre");
        assert_eq!(cercas(&n), antes - 1);
    }

    #[test]
    fn caminho_pintado_vira_terra_e_o_gnomo_vai_por_ele() {
        let mut m = Mundo::novo(3, Moldes::de_teste());
        // Uma curva de terra entre dois pontos de relva.
        let (a, b) = (vec2(-16.0, 5.0), vec2(-8.0, 16.0));
        let lado = (b - a).normalize().perp() * 2.0;
        let curva: Vec<Vec2> = (0..=40).map(|k| a.lerp(b, k as f32 / 40.0) + lado * (k as f32 / 40.0 * std::f32::consts::PI).sin()).collect();
        let fora = |m: &Mundo| m.grade.rota(a, b).iter().map(|q| curva.iter().map(|c| c.distance(*q)).fold(f32::MAX, f32::min)).fold(0.0, f32::max);
        let antes = m.mapa.solo(curva[20])[0];
        assert_eq!(m.grade.rota(a, b).len(), 1, "sem caminho ele vai reto");
        for c in &curva {
            assert!(m.pincelar(Pincel::Caminho, *c, 0.02));
        }
        // De uma vez só, com a mão ligeira, também não fica falha.
        let mut n = Mundo::novo(3, Moldes::de_teste());
        n.riscar(Pincel::Caminho, a, b, 0.02);
        assert!((0..=20).all(|k| n.mapa.solo(a.lerp(b, k as f32 / 20.0))[0] > 0.6), "caminho com falha");
        assert!(antes < 0.5 && m.mapa.solo(curva[20])[0] > 0.8, "não virou terra: {antes} e {}", m.mapa.solo(curva[20])[0]);
        assert!(m.grade.no_caminho(curva[20]) && m.contas.caminhos > 20);
        assert!(m.grade.rota(a, b).len() > 1 && fora(&m) < 1.0, "não foi pelo caminho: {:?}", m.grade.rota(a, b));
        // E a relva apaga, até a trilha que já existia.
        let trilha = m.mapa.trilhas[2][12];
        for p in [curva[20], trilha] {
            assert!(m.mapa.solo(p)[0] > 0.5);
            m.pincelar(Pincel::Relva, p, 0.02);
            assert!(m.mapa.solo(p)[0] < 0.3 && !m.grade.no_caminho(p), "a relva não pegou em {p}");
        }
        let n = Mundo::abrir(&m.salvar(), Moldes::de_teste()).expect("abre");
        assert_eq!((n.mapa.mudou(&m.mapa), n.arranjo == m.arranjo), (None, true));
    }

    /// Com Ctrl o pincel desmancha o que ele mesmo fez, e o contrário do contrário é ele de volta.
    #[test]
    fn cada_pincel_tem_o_seu_contrario() {
        for q in [Pincel::Caminho, Pincel::Relva, Pincel::Subir, Pincel::Cavar, Pincel::Aplainar] {
            assert!(q.contrario().contrario() == q && (q == Pincel::Aplainar || q.contrario() != q) && q.contrario().raio() == q.raio(), "{q:?}");
        }
    }

    #[test]
    fn morro_sobe_para_na_altura_certa_e_leva_a_casa_junto() {
        let mut m = Mundo::novo(3, Moldes::de_teste());
        let p = vec2(-3.0, 9.0);
        let antes = m.mapa.altura(p);
        for _ in 0..200 {
            m.pincelar(Pincel::Subir, p, 0.05);
        }
        assert!((m.mapa.altura(p) - antes - 1.4).abs() < 0.25 && m.no_alto(p), "subiu {}", m.mapa.altura(p) - antes);
        // A casa assenta numa parte plana em cima dele.
        let id = m.proximo;
        m.lugares.push(Lugar::novo(id, Tipo::CasaCogumelo, p, 0.0));
        m.refazer_grade();
        for k in 0..8 {
            assert!((m.mapa.altura(p + rumo(k as f32 * 45.0) * 2.0) - m.mapa.altura(p)).abs() < 0.02, "casa torta no morro");
        }
        for _ in 0..200 {
            m.pincelar(Pincel::Aplainar, p, 0.05);
        }
        assert!(m.arranjo.relevo.is_empty(), "sobrou {:?}", m.arranjo.relevo.len());
        // Na água e no fogo não se mexe.
        let agua = m.mapa.riacho[45];
        m.pincelar(Pincel::Subir, agua, 1.0);
        m.pincelar(Pincel::Cavar, Vec2::ZERO, 1.0);
        assert!(m.mapa.morro(agua) == 0.0 && m.mapa.morro(Vec2::ZERO) == 0.0);
    }
}
