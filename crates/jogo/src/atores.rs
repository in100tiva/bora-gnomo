//! Moradores e ladrões: do que a simulação diz que eles fazem para o corpo que se mexe na cena.
use crate::acervo::Acervo;
use crate::cenario::{espia, onde};
use crate::insetos::{self, Insetos};
use forja::esqueleto::{Medidas, N, Osso, Pose, Repouso};
use gestos::{Ator, Ferramenta, Gesto, Molas, SOLTA, SUBIDA, batida, duracao, ferramenta, passo, pose, repete, seguir};
use glam::{Affine3A, Mat3, Quat, Vec2, Vec3, vec2, vec3, vec4};
use motor::{Cena, Corpo, Id, Marca, Motor, Particula, malhas::Pronta};
use painel::Alvo;
use simula::{Ato, Evento, Fase, Fazer, Gnomo, Jeito, Ladrao, Lugar, Meia, Mundo, Mapa, Preso, Recurso, Tipo, Trama, graus, vida};
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{Receiver, Sender, channel};

/// Quadros por segundo dos bonecos.
pub const QPS: f32 = 12.0;
/// Quadros de boneco que uma pose leva para virar a outra.
const MISTURA: f32 = 3.0;

/// O instante em que o machado bate, o pé pousa, o ronco sai.
#[derive(Clone, Copy, Debug)]
pub struct Batida {
    pub gesto: Gesto,
    pub p: Vec3,
    /// Lugar onde o gnomo trabalha, se for o caso.
    pub lugar: Option<Tipo>,
    pub quem: Alvo,
}

/// Onde a mão pode pegar: cápsula de `a` até `b`.
#[derive(Clone, Copy, Debug)]
pub struct Capsula {
    pub quem: Alvo,
    pub a: Vec3,
    pub b: Vec3,
    pub raio: f32,
}

/// Escada do mirante. A simulação põe o gnomo lá em cima de uma vez; o boneco pula nela, sobe degrau por
/// degrau (ou escorrega, na volta) e pula para onde deve estar.
struct Escada {
    /// Quem está no primeiro degrau, já inclinado com ela, e quanto há para subir.
    base: Affine3A,
    alto: f32,
    sobe: bool,
    de: Affine3A,
    t: f32,
}
/// Segundos do pulinho até a escada e velocidade de quem escorrega por ela, em u/s.
const PULINHO: f32 = 0.2;
const ESCORREGA: f32 = 6.0;

struct Boneco {
    malha: Option<Id>,
    rep: Repouso,
    /// Altura do gorro esticado: é por onde a mão segura.
    alto: f32,
    /// Altura dos pés, que sobe e desce degrau sem dar salto.
    pe: f32,
    ator: Ator,
    molas: Molas,
    gesto: Gesto,
    /// Segundo do gesto no quadro anterior, para achar a batida.
    tg: f32,
    andado: f32,
    antes: Option<Pose>,
    mistura: f32,
    limpa: Pose,
    /// Segundo do gesto da pose que está na tela.
    tela: f32,
    /// O que está na tela agora e o que estava no quadro anterior.
    m: Affine3A,
    ossos: [Affine3A; N],
    m_ant: Affine3A,
    ossos_ant: [Affine3A; N],
    mundo: [Affine3A; N],
    /// Gesto fora do roteiro, por cima do que a simulação pede.
    fora: Option<(Gesto, f32)>,
    /// Pulinho de um lugar para outro: de onde saiu, há quanto tempo e quanto dura.
    salto: Option<(Affine3A, f32, f32)>,
    escada: Option<Escada>,
    /// Onde a simulação o pôs no quadro anterior e se ele andava.
    ali: (Vec3, bool),
    /// Balanço de quem está pendurado: ângulo e velocidade em x e z.
    pendulo: [Vec2; 2],
    gorro: f32,
    novo: bool,
}

impl Boneco {
    fn novo(med: &Medidas, ator: Ator) -> Boneco {
        let i = [Affine3A::IDENTITY; N];
        Boneco {
            malha: None,
            rep: med.repouso(),
            alto: med.perna + med.tronco + med.cabeca + med.gorro,
            pe: 0.0,
            ator,
            molas: Molas::default(),
            gesto: Gesto::Parado,
            tg: 0.0,
            andado: 0.0,
            antes: None,
            mistura: 0.0,
            limpa: Pose::nova(),
            tela: 0.0,
            m: Affine3A::IDENTITY,
            ossos: i,
            m_ant: Affine3A::IDENTITY,
            ossos_ant: i,
            mundo: i,
            fora: None,
            salto: None,
            escada: None,
            ali: (Vec3::ZERO, true),
            pendulo: [Vec2::ZERO; 2],
            gorro: 1.0,
            novo: true,
        }
    }

    /// Avança um quadro. `quadros` = quantos quadros de boneco passaram; zero segura a pose.
    #[allow(clippy::too_many_arguments)]
    fn passar(&mut self, (mut gesto, mut t): (Gesto, f32), mut onde: Affine3A, dt: f32, quadros: f32, quem: Alvo, lugar: Option<Tipo>, batidas: &mut Vec<Batida>) {
        let novo = self.novo;
        let pulo = quadros > 0.0 || novo;
        let no_ar = matches!(gesto, Gesto::Pendurado | Gesto::Voar);
        let degrau = self.saltar(&mut onde, passo(gesto) > 0.0, no_ar, dt);
        // Tabuleiro da ponte e barranco.
        let y = onde.translation.y;
        self.pe = if self.novo || no_ar || self.salto.is_some() || degrau.is_some() { y } else { self.pe + (y - self.pe).clamp(-3.0 * dt, 3.0 * dt) };
        onde.translation.y = self.pe;
        if let Some((g, s)) = &mut self.fora {
            *s += dt;
            if *s > duracao(*g) * if repete(*g) { 1.5 } else { 1.0 } {
                self.fora = None;
            } else {
                (gesto, t) = (*g, *s);
            }
        }
        if let Some(s) = degrau {
            (gesto, t) = (Gesto::Escalar, s);
        }
        (self.m_ant, self.ossos_ant) = (self.m, self.ossos);
        if gesto != self.gesto {
            self.antes = (!novo).then(|| self.limpa.clone());
            // Susto, tombo, paulada e mão do céu não esperam: a pose vira de uma vez.
            self.mistura = if matches!(gesto, Gesto::Acordar | Gesto::Assustado | Gesto::Tombo | Gesto::Pendurado | Gesto::Voar | Gesto::Apanhar) { 1.6 } else { 0.0 };
            (self.gesto, self.tg) = (gesto, t - 1e-3);
        }
        if gesto == Gesto::Pendurado {
            // A ponta do gorro fica na mão; o corpo balança embaixo dela.
            let v = Vec3::from(onde.translation - self.m.translation) / dt.max(1e-3);
            let [a, w] = &mut self.pendulo;
            let puxa = vec2(v.x, v.z).clamp_length_max(16.0) * 0.085;
            *w += ((-*a - puxa) * 46.0 - *w * 5.0) * dt;
            *a = (*a + *w * dt).clamp_length_max(1.25);
            let q = Quat::from_rotation_z(a.x) * Quat::from_rotation_x(-a.y);
            onde = Affine3A::from_rotation_translation(q, onde.translation.into()) * Affine3A { translation: glam::Vec3A::ZERO, ..onde };
        }
        if self.novo {
            (self.m, self.m_ant, self.novo) = (onde, onde, false);
        }

        // Batida: o ponto do ciclo passou neste quadro?
        if let Some(b) = batida(gesto) {
            let d = duracao(gesto);
            let solto = matches!(gesto, Gesto::Andar | Gesto::Correr | Gesto::Carregar | Gesto::Furtivo | Gesto::Comemorar | Gesto::Dancar);
            let anda = passo(gesto) > 0.0;
            // Quem anda pisa duas vezes por volta.
            let (d, b) = if anda { (d * 0.5, b % (d * 0.5)) } else { (d, b) };
            // A pose anda de quadro em quadro: a batida tem de cair no mesmo.
            let desloca = if solto { (self.ator.fase * duracao(gesto) * QPS).floor() / QPS } else { 0.0 };
            let volta = |t: f32| if repete(gesto) { ((t + desloca - b) / d).floor() } else { f32::from(u8::from(t >= b)) };
            if volta(t) > volta(self.tg) {
                let p = match gesto {
                    Gesto::Colher => vec3(0.0, 0.3, 0.6),
                    Gesto::Descarregar => vec3(0.0, 0.6, 1.5),
                    Gesto::Surrar => vec3(0.0, 0.6, 0.68),
                    _ => vec3(0.0, 0.1, 0.3),
                };
                batidas.push(Batida { gesto, p: onde.transform_point3(p), lugar, quem });
            }
        }
        self.tg = t;

        if pulo {
            let mut p = pose(gesto, t, &self.rep, &self.ator);
            self.mistura += quadros;
            match &self.antes {
                Some(a) if self.mistura < MISTURA => p = a.misturar(&p, self.mistura / MISTURA),
                _ => self.antes = None,
            }
            p.s[Osso::Gorro1 as usize] *= self.gorro;
            (self.limpa, self.tela) = (p, t);
        }
        let mut p = self.limpa.clone();
        seguir(&mut p, &self.rep, &mut self.molas, dt, onde);
        if pulo {
            self.m = onde;
            self.ossos = p.matrizes(&self.rep);
            self.mundo = p.mundo(&self.rep);
        }
        // Quem acabou de aparecer não vem de lugar nenhum: sem isto, deixaria um rastro.
        if novo {
            self.ossos_ant = self.ossos;
        }
    }

    /// Subir no posto, sentar no banco, entrar no barril: a simulação troca de lugar de uma vez, e o boneco dá um
    /// pulinho. Na escada do mirante, devolve o segundo da subida.
    fn saltar(&mut self, onde: &mut Affine3A, anda: bool, no_ar: bool, dt: f32) -> Option<f32> {
        let para = Vec3::from(onde.translation);
        let (d, andava) = (para.distance(self.ali.0), self.ali.1);
        self.ali = (para, anda);
        if self.novo || no_ar {
            (self.salto, self.escada) = (None, None);
        } else if self.escada.is_none() && !(anda && andava) && d > 0.28 + 4.0 * dt && d < 5.0 {
            self.salto = Some((self.m, 0.0, 0.25 + 0.09 * d));
        }
        if let Some(e) = &mut self.escada {
            e.t += dt;
            let na = |s: f32| e.base * Affine3A::from_translation(Vec3::Y * s);
            let (ini, fim) = if e.sobe { (0.0, e.alto) } else { (e.alto, 0.0) };
            let t = e.t - PULINHO;
            let s = t * if e.sobe { SUBIDA } else { ESCORREGA };
            if t < 0.0 {
                *onde = pulo(&e.de, &na(ini), e.t / PULINHO);
                return Some(0.0);
            }
            if s < e.alto {
                *onde = na(if e.sobe { s } else { e.alto - s });
                return Some(if e.sobe { t } else { 0.1 });
            }
            self.salto = Some((na(fim), 0.0, 0.3));
            self.escada = None;
        }
        let (de, s, dura) = self.salto.as_mut()?;
        *s += dt;
        let k = (*s / *dura).min(1.0);
        *onde = pulo(de, onde, k);
        if k >= 1.0 {
            self.salto = None;
        }
        None
    }

    fn osso(&self, o: Osso) -> Affine3A {
        self.m * self.mundo[o as usize]
    }

    /// Levou uma pancada. A cabeça tomba um lado de cada vez.
    fn apanhar(&mut self) {
        self.ator.fase = (self.ator.fase + 0.5).fract();
        self.fora = Some((Gesto::Apanhar, 0.0));
    }

    fn compor(&self, cena: &mut Cena, realce: f32, opacidade: f32, tinta: Vec3) {
        let Some(malha) = self.malha else { return };
        let ini = cena.ossos.len() as u32;
        cena.ossos.extend(self.ossos);
        cena.ossos.extend(self.ossos_ant);
        cena.corpos.push(Corpo { ant: self.m_ant, ossos: Some((ini, N as u32)), realce, opacidade, tinta, sombra: opacidade > 0.7, ..Corpo::novo(malha, self.m) });
    }

    fn capsula(&self, quem: Alvo) -> Capsula {
        let a = Vec3::from(self.osso(Osso::Quadril).translation);
        let b = Vec3::from(self.osso(Osso::Gorro1).translation);
        Capsula { quem, a: a - (b - a) * 0.35, b: b + (b - a).normalize_or(Vec3::Y) * 0.18, raio: 0.34 }
    }
}

/// Arco de um pulinho, com `k` de 0 a 1.
fn pulo(de: &Affine3A, para: &Affine3A, k: f32) -> Affine3A {
    let giro = |m: &Affine3A| Quat::from_mat3a(&m.matrix3).normalize();
    let (a, b) = (Vec3::from(de.translation), Vec3::from(para.translation));
    let alto = (0.12 + 0.24 * a.distance(b)).min(0.9);
    Affine3A::from_rotation_translation(giro(de).slerp(giro(para), k), a.lerp(b, k) + Vec3::Y * alto * 4.0 * k * (1.0 - k))
}

/// Semente do morador e idade: é o que decide a cara dele.
type Molde = (u64, u8);

/// Altura do assento nas poses de quem está sentado, em u.
const ASSENTO: f32 = 0.35;

/// Do construtor ao meio da bancada: o alfinete da vez cai debaixo do martelo.
const BANCADA: f32 = 0.72;

/// Segundos que a carga voa das mãos até a pilha.
const VOO: f32 = 4.0 / QPS;

/// Quanto o gorro herdado é maior que o de fábrica.
const HERANCA: f32 = 1.28;

/// Um corpo pronto e de quem ele é.
type Feito = (Molde, Pronta);

pub struct Atores {
    gnomos: HashMap<u32, Boneco>,
    ladroes: HashMap<u32, Boneco>,
    prontas: HashMap<Molde, Id>,
    pedidas: HashSet<Molde>,
    /// Corpos que ficaram prontos em outro fio.
    canal: (Sender<Feito>, Receiver<Feito>),
    pub batidas: Vec<Batida>,
    pub capsulas: Vec<Capsula>,
    /// Quem fugiu há pouco: a estaca vazia ainda está afundando, com a corda, a poça e a luz.
    pub vazias: Vec<Ladrao>,
    insetos: Insetos,
    /// Segundos que a simulação andou neste quadro: é por eles que os pés se movem.
    pub passo: f32,
    tique: f32,
}

fn molde(g: &Gnomo) -> Molde {
    (g.semente, g.fase() as u8)
}
fn aparencia(g: &Gnomo) -> gente::Aparencia {
    use gente::{Aparencia, Fase as F, Jeito as J, Pelo};
    const JEITOS: [J; 8] = [J::Dorminhoco, J::Teimoso, J::Fingido, J::Fujao, J::Tagarela, J::Caprichoso, J::DoContra, J::Medroso];
    let fase = [F::Crianca, F::Adulto, F::Velho][g.fase() as usize];
    let mut a = Aparencia::sortear(JEITOS[g.jeito as usize], fase, g.semente);
    if g.tranca {
        a.pelo = Pelo::Tranca;
    } else if a.pelo == Pelo::Tranca {
        a.pelo = if fase == F::Crianca { Pelo::Nenhum } else { Pelo::Longa };
    }
    // O herdeiro usa o gorro de quem se foi, na cor da mania do dono.
    if let Some((_, s)) = &g.gorro_de {
        a.gorro_cor = Aparencia::sortear(JEITOS[g.gorro_jeito.unwrap_or(g.jeito) as usize], F::Velho, *s).gorro_cor;
    }
    a
}

/// Sorteio fixo de 0 a 1 para um morador.
fn sorte(semente: u64, k: u64) -> f32 {
    forja::ruido::Dado::novo(semente ^ (k << 32)).f()
}

impl Atores {
    pub fn novo() -> Atores {
        Atores { gnomos: HashMap::new(), ladroes: HashMap::new(), prontas: HashMap::new(), pedidas: HashSet::new(), canal: channel(), batidas: vec![], capsulas: vec![], vazias: vec![], insetos: Insetos::default(), passo: 0.0, tique: 0.0 }
    }

    /// Partida nova: esquece onde cada um estava. O corpo de quem não mora nela sai na próxima vez que vestir.
    pub fn esquecer(&mut self) {
        self.gnomos.clear();
        self.ladroes.clear();
        self.vazias.clear();
        self.insetos.esquecer();
    }

    /// Pede a outro fio a malha de quem ainda não tem corpo e recebe as que ficaram prontas. Devolve quanto da
    /// vila já está vestido, de 0 a 1.
    pub fn vestir(&mut self, motor: &mut Motor, mundo: &Mundo) -> f32 {
        for g in &mundo.gnomos {
            let k = molde(g);
            if self.pedidas.insert(k) {
                let (a, tx) = (aparencia(g), self.canal.0.clone());
                rayon::spawn(move || {
                    let _ = tx.send((k, Pronta::de(&gente::gnomo(&a))));
                });
            }
        }
        while let Ok((k, p)) = self.canal.1.try_recv() {
            self.prontas.insert(k, motor.acrescentar(p));
        }
        // Quem cresceu, envelheceu ou se foi larga a malha velha. Criança só troca de corpo quando o adulto estiver pronto.
        let largou = |k: &Molde| mundo.gnomos.iter().find(|g| g.semente == k.0).is_none_or(|g| molde(g) != *k && self.prontas.contains_key(&molde(g)));
        let fora: Vec<Molde> = self.prontas.keys().filter(|k| largou(k)).copied().collect();
        for k in fora {
            self.pedidas.remove(&k);
            if let Some(m) = self.prontas.remove(&k) {
                motor.reserva.largar(m);
            }
        }
        mundo.gnomos.iter().filter(|g| self.prontas.contains_key(&molde(g))).count() as f32 / mundo.gnomos.len().max(1) as f32
    }

    /// Espera a vila inteira ficar vestida (só para foto).
    pub fn esperar(&mut self, motor: &mut Motor, mundo: &Mundo) {
        while self.vestir(motor, mundo) < 1.0 {
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }

    pub fn evento(&mut self, e: &Evento) {
        let mut faz = |id: &u32, g: Gesto, t: f32| {
            if let Some(b) = self.gnomos.get_mut(id) {
                b.fora = Some((g, t));
            }
        };
        match e {
            Evento::Chegou(g) => faz(g, Gesto::Acenar, 0.0),
            Evento::Revelou(g) => faz(g, Gesto::Tchau, 0.0),
            // Quem clica no ladrão amarrado bate também.
            Evento::CutucouLadrao(id) => {
                if let Some(b) = self.ladroes.get_mut(id).filter(|b| matches!(b.gesto, Gesto::Amarrado | Gesto::Apanhar)) {
                    b.apanhar();
                }
            }
            _ => {}
        }
    }

    /// O vigia mais perto do tiro puxa a borracha.
    pub fn atirou(&mut self, de: Vec2, mundo: &Mundo) {
        let g = mundo.gnomos.iter().filter(|g| g.fazer == Fazer::Vigiar).min_by(|a, b| a.p.distance_squared(de).total_cmp(&b.p.distance_squared(de)));
        if let Some(b) = g.filter(|g| g.p.distance(de) < 3.0).and_then(|g| self.gnomos.get_mut(&g.id)) {
            b.fora = Some((Gesto::Atirar, 0.85));
        }
    }

    /// Malha, ossos e caixa da cabeça para a carinha do painel, se o corpo já chegou.
    pub fn para_retrato(&self, g: &Gnomo) -> Option<(Id, Vec<Affine3A>, Vec3, f32)> {
        let malha = *self.prontas.get(&molde(g))?;
        let (ossos, meio) = pose_de_retrato(&aparencia(g).medidas());
        Some((malha, ossos, meio, 0.46))
    }

    /// Dos pés à ponta do gorro esticado.
    pub fn altura(&self, quem: Alvo) -> f32 {
        match quem {
            Alvo::Gnomo(id) => self.gnomos.get(&id),
            Alvo::Ladrao(id) => self.ladroes.get(&id),
            Alvo::Inseto(_) => return insetos::ALTO,
            Alvo::Lugar(_) => None,
        }
        .map_or(1.3, |b| b.alto)
    }
    pub fn topo(&self, quem: Alvo) -> Option<Vec3> {
        let b = match quem {
            Alvo::Gnomo(id) => self.gnomos.get(&id)?,
            Alvo::Ladrao(id) => self.ladroes.get(&id)?,
            Alvo::Inseto(id) => return self.insetos.topos.get(&id).copied(),
            Alvo::Lugar(_) => return None,
        };
        Some(Vec3::from(b.osso(Osso::Gorro1).translation) + Vec3::Y * 0.42)
    }
    /// Ponta do bico do galão, se é ele que o gnomo `id` tem na mão.
    pub fn bico(&self, id: u32, a: &Acervo) -> Option<Vec3> {
        let b = self.gnomos.get(&id).filter(|b| b.gesto == Gesto::Encharcar)?;
        Some(b.osso(Osso::Item).transform_point3(a.acha("galao")?.ponto("bico")?))
    }

    /// Move todo mundo e põe na cena. `passo_a_passo` mostra 12 poses por segundo.
    #[allow(clippy::too_many_arguments)]
    pub fn compor(&mut self, cena: &mut Cena, motor: &mut Motor, mundo: &Mundo, a: &Acervo, passo_a_passo: bool, realce: Option<Alvo>, chao: &dyn Fn(Vec2) -> f32) {
        self.vestir(motor, mundo);
        self.batidas.clear();
        self.capsulas.clear();
        self.gnomos.retain(|id, _| mundo.gnomo(*id).is_some());
        self.ladroes.retain(|id, _| mundo.ladroes.iter().any(|l| l.id == *id));
        let antes = (self.tique * QPS).floor();
        self.tique += cena.dt;
        let quadros = if passo_a_passo { (self.tique * QPS).floor() - antes } else { cena.dt * QPS };
        // Quem está na mão se mexe em todo quadro da tela.
        let quadros = |na_mao: bool| if na_mao { quadros.max(1.0) } else { quadros };

        for g in &mundo.gnomos {
            let Some(malha) = self.prontas.get(&molde(g)).or_else(|| (0..3).find_map(|f| self.prontas.get(&(g.semente, f)))).copied() else { continue };
            let ator = Ator { fase: sorte(g.semente, 1), cansaco: g.cansaco(), velho: if g.fase() == Fase::Velho { 0.85 } else { 0.0 }, peso: 1.0 };
            let b = self.gnomos.entry(g.id).or_insert_with(|| Boneco::novo(&aparencia(g).medidas(), ator));
            if b.malha != Some(malha) {
                let cara = aparencia(g);
                (b.rep, b.ator.peso) = (cara.medidas().repouso(), cara.peso());
            }
            (b.malha, b.ator, b.gorro) = (Some(malha), Ator { peso: b.ator.peso, ..ator }, if g.gorro_de.is_some() { HERANCA } else { 1.0 });
            if !aparece(g) {
                b.novo = true;
                continue;
            }
            b.andado += g.vel * self.passo;
            let na_mao = matches!(g.fazer, Fazer::Mao | Fazer::Voar);
            let lugar = lugar_do(g, mundo);
            // O gorro de herança é mais comprido, e é pela ponta dele que a mão segura.
            let (gesto, t) = gesto_do(g, mundo, b.andado, lugar);
            // As poses de banco já vêm com o assento; quem fica em pé ou dorme no banquinho sobe nele.
            let no_banquinho = g.alto > 0.0 && g.cama.is_none() && g.posto.and_then(|p| mundo.lugar(p.lugar)).is_some_and(|l| l.tipo == Tipo::Banquinho);
            let sobe = match g.fazer {
                _ if no_banquinho && !matches!(gesto, Gesto::Sentar | Gesto::DormirSentado) => ASSENTO,
                Fazer::Mao => b.alto - 0.44 * (b.gorro - 1.0),
                // De vez em quando quem está no barril levanta a tampa com a cabeça.
                Fazer::Esconder(_) if lugar.is_some_and(|l| l.tipo == Tipo::Barril) => 0.58 * espia((self.tique * QPS).floor() / QPS),
                _ => 0.0,
            };
            let y = chao(g.p) + g.alto + sobe;
            if (y - b.ali.0.y).abs() > 1.5
                && !na_mao
                && let Some((base, alto)) = escada(mundo, a, g.p)
            {
                b.escada = Some(Escada { base, alto, sobe: y > b.ali.0.y, de: b.m, t: 0.0 });
            }
            let onde = Affine3A::from_rotation_translation(Quat::from_rotation_y(g.giro.to_radians()), vec3(g.p.x, y, g.p.y));
            b.passar((gesto, t), onde, cena.dt, quadros(na_mao), Alvo::Gnomo(g.id), lugar.map(|l| l.tipo), &mut self.batidas);
            let quem = Alvo::Gnomo(g.id);
            b.compor(cena, if realce == Some(quem) { 0.55 } else { 0.0 }, 1.0, Vec3::ONE);
            if g.visivel() {
                self.capsulas.push(b.capsula(quem));
            }
            segurar(cena, a, b, g, lugar, y);
            // Quem constrói martela numa bancada que ele mesmo armou.
            if let (Fazer::Construir(_), Some(peca)) = (g.fazer, a.acha("bancada")) {
                let q = Quat::from_rotation_y(g.giro.to_radians());
                let p = vec3(g.p.x, 0.0, g.p.y) + q * (Vec3::Z * BANCADA);
                let s = Vec3::splat((g.t * 5.0).clamp(0.05, 1.0));
                cena.corpos.push(Corpo::novo(peca.id, Affine3A::from_scale_rotation_translation(s, q, p.with_y(chao(vec2(p.x, p.z))))));
                cena.empurra.push(vec4(p.x, p.z, 0.6, 1.0));
            }
            if na_mao {
                cena.marcas.push(Marca::Sombra { p: g.p, raio: 0.55, cor: vec4(0.0, 0.0, 0.0, 0.55) });
            }
            cena.empurra.push(vec4(g.p.x, g.p.y, 0.55, if g.alto > 0.6 { 0.0 } else { 1.0 }));
        }

        // Quem levou paulada neste quadro.
        let levou = |b: &Batida| match (b.gesto, b.quem) {
            (Gesto::Surrar, Alvo::Gnomo(id)) => mundo.gnomo(id).and_then(|g| if let Fazer::Castigar(l) = g.fazer { Some(l) } else { None }),
            _ => None,
        };
        let apanhou: Vec<u32> = self.batidas.iter().filter_map(levou).collect();
        // Quem já está na mão, ou fora da vila, deixa a estaca afundando.
        self.vazias.retain(|v| v.t < 2.2 && !mundo.ladroes.iter().any(|l| l.id == v.id && l.estaca.is_some()));
        for l in &mut self.vazias {
            l.t += self.passo;
            na_estaca(cena, a, l, chao);
        }
        for l in &mundo.ladroes {
            let (nome, med) = corpo_da_meia(l.meia);
            let Some(peca) = a.acha(nome) else { continue };
            let b = self.ladroes.entry(l.id).or_insert_with(|| {
                let ator = Ator { fase: sorte(l.id as u64 * 77, 2), peso: if l.meia == Meia::Meiao { 1.3 } else { 1.0 }, ..Default::default() };
                Boneco::novo(&med, ator)
            });
            b.malha = Some(peca.id);
            b.andado += l.vel * self.passo;
            if apanhou.contains(&l.id) {
                b.apanhar();
            } else if l.fazer != Trama::Estaca {
                // Solto, a pancada acaba na hora: ele já corre, ou está na mão.
                b.fora = None;
            }
            // Na pausa e na foto a pancada para no meio, como o resto da vila.
            let dt = if self.passo > 0.0 { cena.dt } else { 0.0 };
            let na_mao = matches!(l.fazer, Trama::Mao | Trama::Voar);
            let y = chao(l.p) + l.alto + if l.fazer == Trama::Mao { b.alto } else { 0.0 };
            let onde = Affine3A::from_rotation_translation(Quat::from_rotation_y(l.giro.to_radians()), vec3(l.p.x, y, l.p.y));
            let quem = Alvo::Ladrao(l.id);
            b.passar(gesto_do_ladrao(l, b.andado), onde, dt, quadros(na_mao), quem, None, &mut self.batidas);
            b.compor(cena, if realce == Some(quem) { 0.55 } else { 0.0 }, l.visto.clamp(0.12, 1.0), Vec3::ONE.lerp(MOLHADO, l.molhado));
            na_estaca(cena, a, l, chao);
            if l.fazer == Trama::Fugir && l.estaca.is_some() && l.t < 2.2 {
                self.vazias.push(l.clone());
            }
            if l.visto > 0.25 {
                self.capsulas.push(b.capsula(quem));
            }
            // No escuro sobra o brilho dos olhos, que somem quando ele vira as costas e piscam de vez em quando.
            let escuro = 1.0 - l.visto.min(1.0);
            let pisca = f32::from(u8::from((cena.t + sorte(l.id as u64, 3) * 9.0) % 3.4 > 0.14));
            let rosto = Vec3::from(b.osso(Osso::Cabeca).matrix3.z_axis).normalize_or(Vec3::Z);
            for olho in [Osso::PalpebraE, Osso::PalpebraD] {
                let p = Vec3::from(b.osso(olho).translation) + rosto * 0.09;
                let vira = ((rosto.dot((cena.camera.olho - p).normalize_or(Vec3::Z)) + 0.30) / 0.6).clamp(0.0, 1.0);
                let f = escuro * pisca * vira;
                if f > 0.02 {
                    cena.particulas.push(Particula { p, tam: 0.045, cor: vec4(1.0, 0.66, 0.16, f), tipo: motor::cena::Tipo::Ponto, semente: 0.0, luz: 5.0 * f, giro: 0.0, estica: 1.0 });
                }
            }
            // Quem foi pego largou o saco.
            if let (Some(saco), None) = (a.acha("saco_ladrao").filter(|_| l.coragem > 0.0), l.refem) {
                let s = if l.saque.is_some() { 1.0 } else { 0.55 };
                let m = b.osso(Osso::Peito) * Affine3A::from_scale_rotation_translation(Vec3::splat(s), Quat::IDENTITY, vec3(0.06, 0.02, -0.30));
                cena.corpos.push(Corpo { opacidade: l.visto, sombra: l.visto > 0.7, ..Corpo::novo(saco.id, m) });
            }
            if let (Some(_), Some(barril)) = (l.refem, a.acha("barril")) {
                let m = b.osso(Osso::Item) * Affine3A::from_scale_rotation_translation(Vec3::splat(0.8), Quat::IDENTITY, vec3(0.0, -0.35, 0.1));
                cena.corpos.push(Corpo::novo(barril.id, m));
            }
            if na_mao {
                cena.marcas.push(Marca::Sombra { p: l.p, raio: 0.55, cor: vec4(0.0, 0.0, 0.0, 0.55) });
            }
            cena.empurra.push(vec4(l.p.x, l.p.y, 0.55, 1.0));
        }
        self.insetos.compor(cena, mundo, a, self.passo, quadros(false) > 0.0, realce, chao, &mut self.capsulas);
    }
}

/// Parado, olhando para a frente: os ossos (os do quadro anterior repetidos no fim) e o meio da cabeça.
fn pose_de_retrato(med: &Medidas) -> (Vec<Affine3A>, Vec3) {
    let rep = med.repouso();
    let p = pose(Gesto::Parado, 0.4, &rep, &Ator::default());
    let o = p.matrizes(&rep);
    let meio = Vec3::from(p.mundo(&rep)[Osso::Cabeca as usize].translation) + Vec3::Y * 0.30;
    (o.iter().chain(&o).copied().collect(), meio)
}

/// Cor que a gasolina deixa no feltro.
const MOLHADO: Vec3 = vec3(0.60, 0.42, 0.20);

/// Segundos depois da estaca em que jogam o laço.
const LACO: f32 = 0.35;

/// A estaca, a corda e a poça, de quando fincam até pouco depois de soltarem o ladrão.
fn na_estaca(cena: &mut Cena, a: &Acervo, l: &Ladrao, chao: &dyn Fn(Vec2) -> f32) {
    let fugiu = l.fazer == Trama::Fugir;
    let (Some((p, giro)), Some(estaca), Some(corda)) = (l.estaca.filter(|_| fugiu || l.fazer == Trama::Estaca), a.acha("estaca"), a.acha(corda_da_meia(l.meia))) else { return };
    // Vazia, a estaca fica mais um pouco e afunda.
    let fica = if fugiu { 1.0 - ((l.t - 1.4) / 0.4).clamp(0.0, 1.0) } else { 1.0 };
    if fica <= 0.0 {
        return;
    }
    let raiz = onde(vec3(p.x, chao(p), p.y), giro, 1.0);
    let mut poe = |peca: &crate::acervo::Peca, escala: Vec3, p: Vec3| {
        cena.corpos.push(Corpo::novo(peca.id, raiz * Affine3A::from_scale_rotation_translation(escala, Quat::IDENTITY, p)));
    };
    // Cai do alto e crava de uma vez. O ponto da corda diz a que distância das costas ela fica.
    let cai = if fugiu { 0.0 } else { (1.0 - l.t / 0.08).max(0.0) };
    poe(estaca, vec3(1.0, fica, 1.0), corda.ponto("estaca").unwrap_or(vec3(0.0, 0.0, -0.4)) + Vec3::Y * 1.5 * cai);
    // O laço cai por cima dele e aperta. Solta, a corda fica largada no pé da estaca.
    if fugiu {
        poe(corda, vec3(1.15, 0.10 * fica, 1.15), Vec3::Y * 0.02);
    } else if l.t > LACO {
        let folga = (1.0 - (l.t - LACO) / 0.5).max(0.0).powi(2);
        poe(corda, vec3(1.0 + 0.5 * folga, 1.0, 1.0 + 0.5 * folga), Vec3::Y * 0.6 * folga);
    }
    if l.molhado > 0.0 {
        cena.marcas.push(Marca::Sombra { p, raio: (0.4 + 0.75 * l.molhado) * fica, cor: vec4(0.26, 0.14, 0.02, 0.75) });
    }
}

/// Existe na cena agora? Quem dorme em casa, passeia na mata ou foi levado, não.
fn aparece(g: &Gnomo) -> bool {
    !matches!(g.fazer, Fazer::Dormir(Some(_)) | Fazer::Fora | Fazer::Levado(_) | Fazer::Buscar(_))
}

/// Lugar onde o gnomo está ocupado agora.
fn lugar_do<'a>(g: &Gnomo, m: &'a Mundo) -> Option<&'a Lugar> {
    match g.fazer {
        Fazer::Trabalhar | Fazer::Vigiar | Fazer::Fingir | Fazer::Admirar | Fazer::Empacar | Fazer::Bocejar => g.posto.and_then(|p| m.lugar(p.lugar)),
        Fazer::Esconder(id) | Fazer::Construir(id) | Fazer::Descarregar(id) | Fazer::Varrer(id) => m.lugar(id),
        _ => None,
    }
}

/// O que ele faz no posto: gesto de verdade, com ferramenta.
fn servico(l: Option<&Lugar>, vaga: u8) -> Gesto {
    match l.map(|l| l.tipo) {
        Some(Tipo::Lenheiro) if vaga == 0 => Gesto::Cortar,
        Some(Tipo::Lenheiro) => Gesto::Serrar,
        Some(Tipo::Canteiro) if vaga == 0 => Gesto::Regar,
        Some(Tipo::Canteiro) => Gesto::Colher,
        Some(Tipo::Toca) => Gesto::Cavucar,
        Some(Tipo::Pedra) => Gesto::Rezar,
        Some(Tipo::Estilingue | Tipo::Catapulta | Tipo::Mirante) => Gesto::Vigiar,
        _ => Gesto::Costurar,
    }
}

/// Gesto e em que segundo dele o gnomo está.
fn gesto_do(g: &Gnomo, m: &Mundo, andado: f32, l: Option<&Lugar>) -> (Gesto, f32) {
    let t = g.t;
    let anda = |q: Gesto| (q, andado / passo(q) * duracao(q));
    let deita = |t: f32| if t < duracao(Gesto::Deitar) { (Gesto::Deitar, t) } else { (Gesto::Dormir, t - duracao(Gesto::Deitar)) };
    let vaga = g.posto.map_or(0, |p| p.vaga);
    match g.fazer {
        Fazer::Andar(_) if g.vel < 0.05 => (Gesto::Parado, t),
        Fazer::Andar(_) if g.carga.is_some() || !g.cesta.is_empty() => anda(Gesto::Carregar),
        Fazer::Andar(_) => anda(if g.vel > 2.1 { Gesto::Correr } else { Gesto::Andar }),
        Fazer::Trabalhar => (servico(l, vaga), t),
        Fazer::Vigiar if l.is_some_and(|l| l.tipo == Tipo::Banquinho) => (Gesto::Sentar, t),
        Fazer::Vigiar => (Gesto::Vigiar, t),
        Fazer::Descarregar(_) if g.carga.is_some() => (Gesto::Descarregar, t),
        Fazer::Descarregar(_) => (Gesto::Parado, t),
        Fazer::Construir(_) => (Gesto::Construir, t + sorte(g.semente, 3)),
        Fazer::Varrer(_) => (Gesto::Varrer, t + sorte(g.semente, 3)),
        Fazer::Mexer => (Gesto::Mexer, t),
        // O aviso dura mais que um bocejo: boceja, para, boceja de novo.
        Fazer::Bocejar => {
            let c = t % 2.4;
            if c < duracao(Gesto::Bocejar) { (Gesto::Bocejar, c) } else { (Gesto::Parado, c) }
        }
        // No alto do mirante e no banquinho não há onde deitar.
        Fazer::Cochilar if g.cama.is_none() && g.alto > 0.0 => (if g.alto > 1.0 { Gesto::DormirEmPe } else { Gesto::DormirSentado }, t),
        Fazer::Cochilar | Fazer::Dormir(_) => match (g.cama, g.jeito, (sorte(g.semente, 5 + m.dia as u64) * 3.0) as u8) {
            (Some(_), _, _) | (_, Jeito::Dorminhoco, _) | (_, _, 0) => deita(t),
            (_, _, 1) => (Gesto::DormirSentado, t),
            _ => (Gesto::DormirEmPe, t),
        },
        Fazer::Espreguicar => (Gesto::Espreguicar, t),
        Fazer::Fingir => (Gesto::Fingir, t),
        Fazer::Empacar | Fazer::Birra => (Gesto::Birra, t),
        Fazer::Esconder(_) if l.is_some_and(|l| l.tipo == Tipo::Moita) => (Gesto::Tremer, t),
        Fazer::Esconder(_) if l.is_some_and(|l| l.tipo == Tipo::BarrilDeitado) => (Gesto::Esconder, t),
        Fazer::Esconder(_) => (Gesto::Espiar, t),
        // Quem já estava no banco proseia sentado; quem não achou banco fica em pé, sem flutuar.
        Fazer::Conversar(_) if m.sentado(g) => (Gesto::Sentar, t),
        Fazer::Comer if !m.sentado(g) => (Gesto::Parado, t),
        Fazer::Sentar if !m.sentado(g) => (Gesto::Conversar, t),
        // Um fala enquanto o outro ouve.
        Fazer::Conversar(outro) => (Gesto::Conversar, t + if g.id < outro { 0.0 } else { duracao(Gesto::Conversar) * 0.5 }),
        Fazer::Admirar => {
            let c = t % (vida::REFAZ + vida::ADMIRA);
            if c < vida::REFAZ { (servico(l, vaga), c) } else { (Gesto::Admirar, c - vida::REFAZ) }
        }
        Fazer::Comer => (Gesto::Comer, t + sorte(g.semente, 4) * 2.0),
        Fazer::Sentar => (Gesto::Sentar, t),
        Fazer::Comemorar if g.ate > 2.4 => (Gesto::Dancar, t),
        Fazer::Comemorar => (Gesto::Comemorar, t),
        Fazer::Assustar if t < duracao(Gesto::Assustado) => (Gesto::Assustado, t),
        Fazer::Assustar => (Gesto::Tremer, t),
        Fazer::Acordar => (Gesto::Acordar, t),
        Fazer::Mao => (Gesto::Pendurado, t),
        Fazer::Voar => (Gesto::Voar, t),
        Fazer::Tombo if t < duracao(Gesto::Tombo) => (Gesto::Tombo, t),
        Fazer::Tombo => (Gesto::Levantar, t - duracao(Gesto::Tombo)),
        Fazer::Despedir => (Gesto::Despedir, t),
        Fazer::Castigar(id) => {
            let Some(l) = m.ladroes.iter().find(|l| l.id == id) else { return (Gesto::Parado, t) };
            // Cada canto da roda na sua vez, um de cada lado: ninguém bate junto.
            let vez = l.estaca.map_or(0.0, |(p, giro)| (graus(g.p - p) - giro).rem_euclid(360.0) / 360.0);
            let da_vez = |q: Gesto, s: f32| (q, s + vez * duracao(q));
            match l.ato() {
                Some((Ato::Amarrar, s)) => da_vez(Gesto::Amarrar, s),
                Some((Ato::Bater, s)) => da_vez(Gesto::Surrar, s),
                Some((Ato::Gasolina, s)) if m.do_galao(l) == Some(g.id) => (Gesto::Encharcar, s),
                Some(_) => (Gesto::Comemorar, t),
                // Quem chega primeiro acena para os outros virem logo.
                None => (Gesto::Acenar, t),
            }
        }
        Fazer::Parado if m.costurando(g) => (Gesto::Costurar, t),
        Fazer::Parado | Fazer::Fora | Fazer::Levado(_) | Fazer::Buscar(_) => (Gesto::Parado, t + sorte(g.semente, 6) * 8.0),
    }
}

fn gesto_do_ladrao(l: &Ladrao, andado: f32) -> (Gesto, f32) {
    let anda = |q: Gesto| (q, andado / passo(q) * duracao(q));
    match l.fazer {
        Trama::Espiar => (Gesto::Espiar, l.t),
        Trama::Chegar if l.vel < 0.05 => (Gesto::Parado, l.t),
        Trama::Chegar => anda(Gesto::Furtivo),
        Trama::Aprontar => (if l.meia == Meia::Chule { Gesto::Dancar } else { Gesto::Cavucar }, l.t),
        Trama::Fugir if l.refem.is_some() => anda(Gesto::Carregar),
        Trama::Fugir => anda(Gesto::Correr),
        Trama::Mao => (Gesto::Pendurado, l.t),
        Trama::Voar => (Gesto::Voar, l.t),
        // Acabou o tombo e a turma não chegou: encolhe e olha para os lados.
        Trama::Pego if l.t > duracao(Gesto::Tombo) => (Gesto::Esconder, l.t - duracao(Gesto::Tombo)),
        Trama::Tonto | Trama::Pego => (Gesto::Tombo, l.t),
        Trama::Estaca => (Gesto::Amarrado, l.t),
    }
}

/// Ferramenta do gesto, muda colhida e carga abraçada, presas ao osso `Item`. `chao` = altura dos pés.
fn segurar(cena: &mut Cena, a: &Acervo, b: &Boneco, g: &Gnomo, lugar: Option<&Lugar>, chao: f32) {
    let item = b.osso(Osso::Item);
    let nome = match ferramenta(b.gesto) {
        Ferramenta::Nenhuma if b.gesto == Gesto::Colher => {
            let muda = a.acha("canteiro").and_then(|p| p.partes.iter().find(|x| x.nome == "muda6"));
            cena.corpos.extend(muda.map(|x| Corpo::novo(x.id, item)));
            return;
        }
        // A ponta da corda vai esticada das mãos até o laço, que está 0,95 u à frente.
        Ferramenta::Nenhuma if b.gesto == Gesto::Amarrar => {
            let raiz = onde(vec3(g.p.x, chao, g.p.y), g.giro, 1.0);
            let mao = raiz.inverse().transform_point3a((b.osso(Osso::MaoE).translation + b.osso(Osso::MaoD).translation) * 0.5);
            let m = raiz * Affine3A::from_scale_rotation_translation(vec3(1.0, 1.0, 0.85 - mao.z), Quat::IDENTITY, vec3(mao.x, 0.0, mao.z));
            cena.corpos.extend(a.acha("puxada").map(|p| Corpo::novo(p.id, m)));
            return;
        }
        Ferramenta::Nenhuma if matches!(b.gesto, Gesto::Carregar | Gesto::Descarregar) => match g.carga.map(|c| c.0) {
            Some(Recurso::Lenha) => "feixe_lenha",
            Some(Recurso::Cogumelo) => "cesto_cogumelo",
            Some(_) => "saco_tralha",
            // O que ele achou na mata.
            None if !g.cesta.is_empty() => "cesto_cogumelo",
            None => return,
        },
        Ferramenta::Nenhuma => return,
        Ferramenta::Machado => "machado",
        Ferramenta::Serrote => "serrote",
        Ferramenta::Regador => "regador",
        Ferramenta::Enxada => "enxada",
        Ferramenta::Concha => "concha",
        Ferramenta::Martelo => "martelo",
        Ferramenta::Agulha => "agulha",
        Ferramenta::Luneta => "luneta_mao",
        // Cada um bate com o que achou primeiro.
        Ferramenta::Vassoura if b.gesto == Gesto::Surrar => ["vassoura", "concha", "martelo"][(sorte(g.semente, 8) * 3.0) as usize],
        Ferramenta::Vassoura => "vassoura",
        Ferramenta::Galao => "galao",
    };
    let k = if b.gesto == Gesto::Descarregar { (b.tela - SOLTA) / VOO } else { 0.0 };
    // O cesto da roldana engole a carga; no galpão ela assenta e some entre as outras.
    let cesto = lugar.is_some_and(|l| l.tipo == Tipo::Cesto);
    if cesto && k >= 1.0 {
        return;
    }
    let m = if k > 0.0 {
        let (longe, alto) = if cesto { (1.15, 1.25) } else { (1.75, 0.72) };
        let cai = vec3(g.p.x, chao, g.p.y) + Quat::from_rotation_y(g.giro.to_radians()) * vec3(0.0, alto, longe);
        let (_, q, p) = item.to_scale_rotation_translation();
        let (v, some) = (k.min(1.0), (3.4 - 2.0 * k).clamp(0.0, 1.0));
        let achata = if (1.0..1.2).contains(&k) { vec3(1.15, 0.72, 1.15) } else { Vec3::ONE };
        Affine3A::from_scale_rotation_translation(achata * some, q * Quat::from_rotation_x(0.5 * (v * std::f32::consts::PI).sin()), p.lerp(cai, v) + Vec3::Y * 1.4 * v * (1.0 - v))
    } else {
        item
    };
    cena.corpos.extend(a.acha(nome).map(|p| Corpo::novo(p.id, m)));
}

/// A escada do mirante que fica perto de `p`: quem está no primeiro degrau dela e quanto há para subir.
fn escada(mundo: &Mundo, a: &Acervo, p: Vec2) -> Option<(Affine3A, f32)> {
    let l = mundo.lugares.iter().find(|l| l.tipo == Tipo::Mirante && l.p.distance(p) < 3.5)?;
    let (peca, m) = (a.acha(l.modelo())?, onde(vec3(l.p.x, mundo.mapa.altura(l.p), l.p.y), l.giro, 1.0));
    let (pe, alto) = (m.transform_point3(peca.ponto("sobe")?), m.transform_point3(peca.ponto("chega")?));
    let cima = (alto - pe).normalize();
    let frente = (alto - pe).with_y(0.0).reject_from_normalized(cima).normalize();
    let q = Quat::from_mat3(&Mat3::from_cols(cima.cross(frente), cima, frente));
    // Os degraus passam a 0,22 u do corpo de quem sobe.
    Some((Affine3A::from_rotation_translation(q, pe - frente * 0.22), pe.distance(alto)))
}

/// Altura do chão para quem anda. A régua da ponte é arqueada: 0,45 u no meio e zero nas pontas.
pub fn piso(mundo: &Mundo, base: f32, p: Vec2) -> f32 {
    let h = mundo.mapa.altura(p);
    match mundo.lugares.iter().find(|l| l.tipo == Tipo::Ponte).map(|l| (p - l.p) / vec2(2.9, 0.9)) {
        Some(d) if d.abs().max_element() < 1.0 => h.max(base + 0.45 * (1.0 - d.x * d.x)),
        _ => h,
    }
}

/// Os ladrões são meias velhas, uma de cada tipo: o nome da peça no acervo e as medidas do corpo.
fn corpo_da_meia(m: Meia) -> (&'static str, Medidas) {
    let (nome, q) = match m {
        Meia::Fina => ("ladrao_fina", gente::Meia::Fina),
        Meia::Meiao => ("ladrao_meiao", gente::Meia::Meiao),
        Meia::PeFrio => ("ladrao_pefrio", gente::Meia::PeFrio),
        Meia::Chule => ("ladrao_chule", gente::Meia::Chule),
    };
    (nome, q.medidas())
}
/// A corda tem as voltas do tamanho da barriga de cada meia.
fn corda_da_meia(m: Meia) -> &'static str {
    match m {
        Meia::Fina => "corda_fina",
        Meia::Meiao => "corda_meiao",
        Meia::PeFrio => "corda_pefrio",
        Meia::Chule => "corda_chule",
    }
}
/// Malha, ossos e caixa do corpo inteiro de um ladrão, para o aviso da noite.
pub fn ladrao_para_retrato(a: &Acervo, meia: Meia) -> Option<(Id, Vec<Affine3A>, (Vec3, Vec3))> {
    let (nome, med) = corpo_da_meia(meia);
    let alto = med.perna + med.tronco + med.cabeca + med.gorro;
    Some((a.acha(nome)?.id, pose_de_retrato(&med).0, (vec3(-0.5, 0.0, -0.4), vec3(0.5, alto, 0.4))))
}

/// Quem está na mão do jogador agora.
pub fn na_mao(mundo: &Mundo) -> Option<Alvo> {
    mundo.mao.first().map(alvo_de)
}
pub fn alvo_de(p: &Preso) -> Alvo {
    match p {
        Preso::Gnomo(id) => Alvo::Gnomo(*id),
        Preso::Ladrao(id) => Alvo::Ladrao(*id),
        Preso::Inseto(id) => Alvo::Inseto(*id),
    }
}

/// Altura das duas margens onde a ponte se apoia.
pub fn base_da_ponte(mapa: &Mapa) -> f32 {
    (mapa.altura(vec2(14.1, -4.4)) + mapa.altura(vec2(20.3, -4.4))) * 0.5
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn trocar_de_pose_leva_o_mesmo_tempo_com_e_sem_massinha() {
        // Segundos até a pose nova ficar sozinha.
        let leva = |quadros: f32| {
            let mut b = Boneco::novo(&Medidas::default(), Ator::default());
            let mut ainda = |g| {
                b.passar((g, 0.5), Affine3A::IDENTITY, quadros / QPS, quadros, Alvo::Gnomo(1), None, &mut vec![]);
                b.antes.is_some()
            };
            ainda(Gesto::Parado);
            (1..200).find(|_| !ainda(Gesto::Cortar)).map_or(f32::MAX, |n| n as f32 * quadros / QPS)
        };
        // No passo dos bonecos e num monitor de 144 quadros por segundo.
        assert!((leva(1.0) - leva(QPS / 144.0)).abs() < 0.02);
    }
}
