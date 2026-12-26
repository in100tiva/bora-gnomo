//! A mão do jogador: aponta, cutuca, pega, arrasta o chão, gira a câmera, segura a obra da vez e arruma a vila.
use crate::atores::{self, Atores};
use crate::camera::{INICIO, Orbita};
use crate::cenario::Cenario;
use gente::Dedos;
use glam::{Quat, Vec2, Vec3, Vec3Swizzles, vec3};
use motor::Camera;
use painel::{Alvo, Ferramenta};
pub use painel::{Objeto, Previa};
use simula::{Cara, Coisa, Mundo, Pincel, Tipo, mao::PENDURA, mundo::MAO_GRANDE};

#[derive(Clone, Copy, Default, Debug)]
pub struct Botao {
    pub apertou: bool,
    pub segura: bool,
    pub soltou: bool,
}

/// O que mouse e teclado fizeram neste quadro. Posições em pixels.
#[derive(Clone, Copy, Default, Debug)]
pub struct Entrada {
    pub px: Vec2,
    pub tela: Vec2,
    pub esq: Botao,
    pub dir: Botao,
    pub roda: f32,
    /// Teclas de andar: direita e fundo.
    pub anda: Vec2,
    /// Q e E: segurando e no instante do aperto.
    pub gira: f32,
    pub gira_ja: f32,
    /// Shift: põe várias obras iguais em seguida.
    pub varias: bool,
    /// Ctrl: o pincel faz o contrário.
    pub troca: bool,
    /// X: tira da vila o enfeite que está na mão.
    pub tira: bool,
    /// Modo foto: a mão só mexe na câmera.
    pub so_olha: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Aperto {
    Nada,
    /// Apertou e ainda não se sabe se é toque, pegada ou arrasto.
    Talvez { quem: Option<Alvo>, t: f32, px: Vec2 },
    /// O ponto do chão que está preso na mão.
    Arrasta(Vec3),
    Segura,
}

/// Quanto a luva cresce com a câmera a `dist`.
pub fn cresce(dist: f32) -> f32 {
    (INICIO.dist / dist).sqrt().clamp(1.0, painel::LUVA_PERTO)
}

/// Segurar mais que isto, ou arrastar mais que `FOLGA` pixels, é pegar.
const TOQUE: f32 = 0.18;
const FOLGA: f32 = 8.0;

pub struct Mao {
    /// Onde o olhar do mouse encontra o chão.
    pub chao: Vec3,
    pub sobre: Option<Alvo>,
    pub escolhido: Option<Alvo>,
    pub previa: Option<Previa>,
    /// Ferramenta de arrumar a vila que está em uso, e o que a de mudar pegaria agora.
    pub arruma: Option<Ferramenta>,
    pub aponta: Option<Coisa>,
    pub gesto: Dedos,
    /// A mão está em cima da vila, e não de um botão.
    pub na_vila: bool,
    aperto: Aperto,
    dir: Option<(Vec2, bool)>,
    px: Vec2,
    /// Segundos desde o último toque.
    cutucou: f32,
    /// Quanto quem está pendurado vem para perto da câmera para não entrar numa obra.
    recuo: f32,
    /// Do dedo ao meio do que se está mudando, e onde o botão desceu para pegar.
    pega: (Vec2, Vec2),
    /// Por onde o pincel passou por último. Solto, ele só esquece quando o mouse anda.
    risco: Option<Vec2>,
    /// Como o jogador virou cada tipo de obra da última vez. A próxima nasce assim.
    giros: Vec<(Tipo, f32)>,
    /// Quantas flores já nasceram na mão: cada uma sai virada para um lado.
    flores: u32,
}

/// O que a mão fez e o resto do jogo precisa saber.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Feito {
    TocouChao,
    Construiu,
    NaoCoube,
    Vagalume,
    TocouPedra,
    /// Uma coisa da vila saiu do lugar e veio para a mão.
    Pegou,
    /// O enfeite que estava na mão saiu da vila.
    Tirou,
    /// O pincel mexeu no chão neste quadro.
    Pincelou(Pincel),
    /// Clicou nesta casa com a cara de outra na mão.
    Vestiu(u32, Cara),
}

/// Distância entre um raio e um segmento, e a que distância da câmera isso acontece.
fn raio_ate(o: Vec3, d: Vec3, a: Vec3, b: Vec3) -> (f32, f32) {
    let (v, w) = (b - a, o - a);
    let (bb, c, dd, e) = (d.dot(v), v.length_squared().max(1e-6), d.dot(w), v.dot(w));
    let k = ((e - bb * dd) / (c - bb * bb).max(1e-6)).clamp(0.0, 1.0);
    let q = a + v * k;
    let t = d.dot(q - o).max(0.0);
    ((o + d * t).distance(q), t)
}

/// Onde o raio fura um plano na altura `y`.
fn no_plano(o: Vec3, d: Vec3, y: f32) -> Vec3 {
    // Raio quase deitado não vai parar no infinito.
    o + d * ((y - o.y) / d.y.min(-0.04)).clamp(0.0, 90.0)
}

/// Onde o raio entra numa caixa.
pub fn na_caixa(o: Vec3, d: Vec3, min: Vec3, max: Vec3) -> Option<f32> {
    let (a, b) = ((min - o) / d, (max - o) / d);
    let (entra, sai) = (a.min(b).max_element(), a.max(b).min_element());
    (entra <= sai && sai > 0.0).then_some(entra)
}

/// Distância, pelo raio da mão, até onde quem está pendurado encostaria numa obra. `corpo` é o que
/// pende para baixo do dedo.
fn ate_encostar(o: Vec3, d: Vec3, corpo: f32, m: &Mundo, cenario: &Cenario) -> f32 {
    const BARRIGA: f32 = 0.45;
    let encosta = |l: &simula::Lugar| {
        let (min, max) = cenario.tamanho(l.id)?;
        let gira = Quat::from_rotation_y(-l.giro.to_radians());
        let base = vec3(l.p.x, m.mapa.altura(l.p), l.p.y);
        na_caixa(gira * (o - base), gira * d, min - vec3(BARRIGA, 0.0, BARRIGA), max + vec3(BARRIGA, corpo + 0.1, BARRIGA))
    };
    m.lugares.iter().filter_map(encosta).fold(f32::MAX, f32::min)
}

/// A coisa que a ferramenta de mudar pegaria: a que o raio acerta mais em cheio. `so_casa` = só as que se vestem.
fn achar_coisa(o: Vec3, d: Vec3, m: &Mundo, cenario: &Cenario, so_casa: bool) -> Option<Coisa> {
    let nota = |c: Coisa, alto: f32| {
        let (p, _, raio) = m.onde_esta(c)?;
        let (base, r) = (vec3(p.x, m.mapa.altura(p), p.y), (raio * 0.8).clamp(0.4, 2.2));
        let (dist, t) = raio_ate(o, d, base + Vec3::Y * 0.1, base + Vec3::Y * (alto - r * 0.5).max(0.3));
        (dist < r && m.se_muda(c)).then_some((dist / r + t * 0.02, c))
    };
    let lugares = m.lugares.iter().filter(|l| !so_casa || l.tipo.casa() && l.obra >= 1.0).filter_map(|l| nota(Coisa::Lugar(l.id), cenario.tamanho(l.id)?.1.y));
    let enfeites = (0..m.mapa.enfeites.len()).filter(|_| !so_casa).filter_map(|k| nota(Coisa::Enfeite(k), 0.8));
    lugares.chain(enfeites).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
}

impl Mao {
    pub fn nova() -> Mao {
        Mao {
            chao: Vec3::ZERO,
            sobre: None,
            escolhido: None,
            previa: None,
            arruma: None,
            aponta: None,
            gesto: Dedos::Aponta,
            na_vila: false,
            aperto: Aperto::Nada,
            dir: None,
            px: Vec2::ZERO,
            cutucou: 9.0,
            recuo: 0.0,
            pega: (Vec2::ZERO, Vec2::ZERO),
            risco: None,
            giros: vec![],
            flores: 0,
        }
    }
    /// Para onde a próxima obra deste tipo nasce virada: como se virou a última. Planta não tem frente, e fileira de
    /// flor toda igual parece carimbo.
    fn nasce(&mut self, t: Tipo) -> f32 {
        if matches!(t, Tipo::Flores | Tipo::Dedal) {
            self.flores += 1;
            return (self.flores as f32 * 137.5).rem_euclid(360.0);
        }
        self.giros.iter().find(|x| x.0 == t).map_or(0.0, |x| x.1)
    }
    /// A ferramenta em uso, contando com o Ctrl.
    pub fn ferramenta(&self, troca: bool) -> Option<Ferramenta> {
        match self.arruma {
            Some(Ferramenta::Pincel(q)) if troca => Some(Ferramenta::Pincel(q.contrario())),
            f => f,
        }
    }
    pub fn por_na_mao(&mut self, t: Option<Tipo>) {
        (self.arruma, self.aponta, self.pega) = (None, None, (Vec2::ZERO, self.px));
        self.previa = t.map(|t| Previa { o: Objeto::Obra(t), p: self.chao.xz(), giro: self.nasce(t), cabe: Ok(()) });
    }
    /// Pega uma ferramenta de arrumar a vila, ou larga a que está na mão.
    pub fn arrumar(&mut self, f: Option<Ferramenta>) {
        // De um pincel para outro a mão não sai do lugar.
        self.risco = self.risco.filter(|_| matches!(f, Some(Ferramenta::Pincel(_))));
        (self.arruma, self.previa, self.escolhido, self.aponta) = (f, None, None, None);
    }
    /// Leva na mão uma coisa que já está na vila. `do_chao` = pega por onde a mão está, e não pelo meio dela.
    pub fn mudar(&mut self, c: Coisa, m: &Mundo, do_chao: bool) -> bool {
        let Some((p, giro, _)) = m.onde_esta(c).filter(|_| m.se_muda(c)) else { return false };
        self.pega = (if do_chao { p - self.chao.xz() } else { Vec2::ZERO }, self.px);
        (self.previa, self.escolhido, self.aponta) = (Some(Previa { o: Objeto::Muda(c), p, giro, cabe: Ok(()) }), None, None);
        true
    }

    /// Leva o que está na mão até `chao` e, no clique, põe. O que já era da vila também se larga soltando o botão.
    fn por(&mut self, e: &Entrada, livre: bool, chao: Vec2, m: &mut Mundo) -> Option<Feito> {
        let mut p = self.previa?;
        let muda = if let Objeto::Muda(k) = p.o { Some(k) } else { None };
        if muda.is_some_and(|k| m.onde_esta(k).is_none()) {
            // O boneco de neve derreteu na mão.
            self.previa = None;
            return None;
        }
        let cerca = match p.o {
            Objeto::Obra(t) => t == Tipo::Cerca,
            Objeto::Muda(Coisa::Lugar(id)) => m.lugar(id).is_some_and(|l| l.tipo == Tipo::Cerca),
            Objeto::Muda(Coisa::Enfeite(k)) => m.mapa.enfeites.get(k).is_some_and(|x| x.nome == "cerca_fosforo"),
        };
        p.p = m.encaixar(cerca, chao + self.pega.0, p.giro, muda);
        p.cabe = match p.o {
            Objeto::Obra(t) => m.cabe(t, p.p),
            Objeto::Muda(k) => m.cabe_coisa(k, p.p),
        };
        self.previa = Some(p);
        if e.tira && muda.is_some_and(|k| m.tirar(k)) {
            self.previa = None;
            return Some(Feito::Tirou);
        }
        let arrastou = muda.is_some() && e.esq.soltou && e.px.distance(self.pega.1) > FOLGA;
        if !livre || !(e.esq.apertou || arrastou) {
            return None;
        }
        let (pos, fica) = match p.o {
            // Falta material: a simulação avisa por conta dela, com som e recado.
            Objeto::Obra(t) => (m.construir(t, p.p, p.giro).is_ok(), (e.varias || cerca) && m.restam(t) > 0),
            Objeto::Muda(k) => (m.mudar_de_lugar(k, p.p, p.giro).is_ok(), false),
        };
        if pos {
            self.previa = if let (true, Objeto::Obra(t)) = (fica, p.o) { Some(Previa { giro: self.nasce(t), ..p }) } else { None };
        }
        if pos { Some(Feito::Construiu) } else { p.cabe.is_err().then_some(Feito::NaoCoube) }
    }

    fn achar(&self, o: Vec3, d: Vec3, m: &Mundo, atores: &Atores, cenario: &Cenario) -> Option<Alvo> {
        let mut melhor: Option<(f32, Alvo)> = None;
        let mut ver = |nota: f32, quem: Alvo| {
            if melhor.is_none_or(|x| nota < x.0) {
                melhor = Some((nota, quem));
            }
        };
        // De mão cheia o que interessa é onde soltar; só a mão grande ainda junta mais gente.
        let presos: Vec<Alvo> = m.mao.iter().map(atores::alvo_de).collect();
        let junta = presos.is_empty() || m.runas[MAO_GRANDE] && matches!(presos[0], Alvo::Gnomo(_));
        for c in atores.capsulas.iter().filter(|c| junta && !presos.contains(&c.quem)) {
            let (dist, t) = raio_ate(o, d, c.a, c.b);
            if dist < c.raio * 1.2 {
                ver(dist / c.raio + t * 0.03 - 10.0, c.quem);
            }
        }
        for l in m.lugares.iter().filter(|l| !cenario.sumiu(l.id)) {
            let Some((_, max)) = cenario.tamanho(l.id) else { continue };
            let base = vec3(l.p.x, m.mapa.altura(l.p), l.p.y);
            let r = (l.tipo.raio() * 0.8).min(2.2);
            let (dist, t) = raio_ate(o, d, base + Vec3::Y * 0.2, base + Vec3::Y * (max.y - r * 0.5).max(0.25));
            if dist < r {
                ver(dist / r + t * 0.02, Alvo::Lugar(l.id));
            }
        }
        melhor.map(|x| x.1)
    }

    /// `livre` = o mouse não está em cima da interface.
    #[allow(clippy::too_many_arguments)]
    pub fn passar(&mut self, e: &Entrada, livre: bool, orb: &mut Orbita, cam: &Camera, m: &mut Mundo, atores: &Atores, cenario: &Cenario, dt: f32) -> Vec<Feito> {
        let mut feito = vec![];
        let (o, d) = cam.raio(e.px / e.tela, e.tela.x / e.tela.y);
        // O relevo é suave: três idas ao plano da altura achada bastam.
        let mut c = no_plano(o, d, 0.0);
        for _ in 0..3 {
            c = no_plano(o, d, m.mapa.altura(c.xz()));
        }
        let anda = e.px - self.px;
        // Pincel parado fica onde está, até entre uma pincelada e outra. O morro que cresce debaixo dele, e a câmera que
        // sobe junto, mudam o que o mouse vê, e não o que a mão quer. Com a câmera passeando ele vai junto com a mão.
        let risco = self.risco.take();
        let fica = risco.filter(|_| anda == Vec2::ZERO && e.roda == 0.0 && orb.parada());
        if let Some(q) = fica {
            c = vec3(q.x, m.mapa.altura(q), q.y);
        }
        (self.chao, self.na_vila) = (c, livre);
        self.px = e.px;
        self.cutucou += dt;
        let de_maos_livres = self.previa.is_none() && self.arruma.is_none();
        self.sobre = if livre && de_maos_livres { self.achar(o, d, m, atores, cenario) } else { None };
        let procura = livre && self.previa.is_none() && matches!(self.arruma, Some(Ferramenta::Mover | Ferramenta::Vestir(_))) && !matches!(self.aperto, Aperto::Arrasta(_));
        self.aponta = if procura { achar_coisa(o, d, m, cenario, self.arruma != Some(Ferramenta::Mover)) } else { None };

        if livre && e.roda != 0.0 {
            orb.zoom(e.roda, c.xz());
        }
        if e.anda != Vec2::ZERO {
            orb.andar(e.anda * orb.agora.dist * 0.85 * dt);
        }
        if let Some(p) = &mut self.previa {
            p.giro += e.gira_ja * 15.0;
            if let (Objeto::Obra(t), true) = (p.o, e.gira_ja != 0.0) {
                self.giros.retain(|x| x.0 != t);
                self.giros.push((t, p.giro));
            }
        } else if e.gira != 0.0 {
            orb.girar(e.gira * 95.0 * dt, 0.0);
        }

        // Botão direito: arrastando gira; um toque desiste da obra ou solta um vaga-lume.
        if e.dir.apertou && livre {
            self.dir = Some((e.px, false));
        }
        if let Some((de, mexeu)) = &mut self.dir {
            *mexeu |= e.px.distance(*de) > FOLGA;
            if *mexeu && e.dir.segura {
                orb.girar(-anda.x * 0.22, anda.y * 0.10);
            }
            if e.dir.soltou || !e.dir.segura {
                // Perder a janela tira o botão sem soltar, e largar assim não é clicar.
                let toque = e.dir.soltou && !*mexeu;
                self.dir = None;
                if toque && !e.so_olha && self.previa.take().is_none() && self.arruma.take().is_none() && m.largar_vagalume(c.xz()) {
                    feito.push(Feito::Vagalume);
                }
            }
        }

        if let (true, Some(Ferramenta::Vestir(cara)), Some(Coisa::Lugar(id))) = (e.esq.apertou && livre, self.arruma, self.aponta) {
            (self.aperto, self.cutucou) = (Aperto::Nada, 0.0);
            feito.push(Feito::Vestiu(id, cara));
            return feito;
        }
        // Com uma coisa na mão, ou uma ferramenta, o clique é dela: ninguém é cutucado sem querer.
        if e.esq.apertou && livre && self.aponta.is_some_and(|k| self.mudar(k, m, true)) {
            (self.aperto, self.gesto) = (Aperto::Nada, Dedos::Pinca);
            feito.push(Feito::Pegou);
            return feito;
        }
        if self.previa.is_some() {
            feito.extend(self.por(e, livre, c.xz(), m));
            (self.aperto, self.gesto) = (Aperto::Nada, Dedos::Pinca);
            return feito;
        }
        let (p, risca) = (c.xz(), livre && !e.so_olha && (e.esq.segura || e.esq.apertou));
        let pincel = if let Some(Ferramenta::Pincel(q)) = self.ferramenta(e.troca) { Some(q) } else { None };
        if !risca || pincel.is_none() {
            // Do apertar ao soltar é uma pincelada só, e desfazer volta ela inteira.
            m.levantar_pincel();
        }
        if let Some(q) = pincel {
            if risca && m.riscar(q, risco.unwrap_or(p), p, dt) {
                feito.push(Feito::Pincelou(q));
            }
            self.risco = (risca || fica.is_some()).then_some(p);
            (self.aperto, self.gesto) = (Aperto::Nada, if risca { Dedos::Punho } else { Dedos::Aponta });
            return feito;
        }

        // Quem já está na mão continua nela, mesmo que o botão aperte duas vezes sem soltar.
        if e.esq.apertou && livre && self.aperto != Aperto::Segura {
            self.aperto = Aperto::Talvez { quem: self.sobre, t: 0.0, px: e.px };
        }
        match &mut self.aperto {
            Aperto::Nada => {}
            Aperto::Talvez { quem, t, px } => {
                *t += dt;
                let (quem, longe) = (*quem, e.px.distance(*px) > FOLGA);
                let demorou = *t > TOQUE;
                if !e.esq.soltou && !e.esq.segura {
                    self.aperto = Aperto::Nada;
                } else if e.esq.soltou {
                    self.aperto = Aperto::Nada;
                    self.cutucou = 0.0;
                    self.escolhido = quem.filter(|q| !matches!(q, Alvo::Ladrao(_) | Alvo::Inseto(_)));
                    match quem {
                        Some(Alvo::Gnomo(id)) => m.cutucar(id),
                        Some(Alvo::Ladrao(id)) => m.cutucar_ladrao(id),
                        Some(Alvo::Inseto(id)) => m.cutucar_inseto(id),
                        Some(Alvo::Lugar(id)) => {
                            m.tocar(id);
                            if m.lugar(id).is_some_and(|l| l.tipo == Tipo::Pedra) {
                                feito.push(Feito::TocouPedra);
                            }
                        }
                        None => feito.push(Feito::TocouChao),
                    }
                } else if longe || demorou {
                    let pegou = match quem {
                        Some(Alvo::Gnomo(id)) => m.pegar(id),
                        Some(Alvo::Ladrao(id)) => m.pegar_ladrao(id),
                        Some(Alvo::Inseto(id)) => m.pegar_inseto(id),
                        _ => false,
                    };
                    if pegou {
                        self.aperto = Aperto::Segura;
                    } else if longe {
                        self.aperto = Aperto::Arrasta(c);
                    }
                }
            }
            Aperto::Arrasta(preso) => {
                let falta = *preso - no_plano(o, d, preso.y);
                orb.quer.alvo = (orb.quer.alvo + falta.xz()).clamp_length_max(19.0);
                orb.agora.alvo = orb.quer.alvo;
                if !e.esq.segura {
                    self.aperto = Aperto::Nada;
                }
            }
            Aperto::Segura => {
                // Com a mão grande dá para juntar outros pelo caminho.
                if let Some(Alvo::Gnomo(id)) = self.sobre
                    && !m.mao.is_empty()
                {
                    m.pegar(id);
                }
                if !e.esq.segura || m.mao.is_empty() {
                    m.soltar();
                    self.aperto = Aperto::Nada;
                }
            }
        }
        self.levar(o, d, m, atores, cenario, dt);

        self.gesto = match self.aperto {
            Aperto::Segura => Dedos::Pinca,
            Aperto::Arrasta(_) => Dedos::Punho,
            // Já vai fechando os dedos antes de pegar.
            Aperto::Talvez { quem: Some(Alvo::Gnomo(_) | Alvo::Ladrao(_) | Alvo::Inseto(_)), t, .. } if t > 0.07 => Dedos::Pinca,
            _ if self.cutucou < 0.16 => Dedos::Cutuca,
            _ if self.dir.is_some_and(|d| d.1) => Dedos::Aberta,
            _ => Dedos::Aponta,
        };
        feito
    }

    /// Leva quem está pendurado: a ponta do gorro fica debaixo do dedo e o corpo, na frente das obras.
    fn levar(&mut self, o: Vec3, d: Vec3, m: &mut Mundo, atores: &Atores, cenario: &Cenario, dt: f32) {
        let preso = m.mao.first().map(atores::alvo_de);
        let corpo = preso.map_or(0.0, |q| atores.altura(q));
        let p = no_plano(o, d, self.chao.y + if preso.is_some() { PENDURA + corpo } else { 0.0 });
        let longe = p.distance(o);
        let falta = if preso.is_some() { longe - ate_encostar(o, d, corpo, m, cenario).clamp(longe * 0.5, longe) } else { 0.0 };
        // Sai da frente na hora e volta sem pressa.
        self.recuo = if preso.is_none() { 0.0 } else { falta.max(self.recuo + (falta - self.recuo) * (1.0 - (-9.0 * dt).exp())) };
        m.mao_fora = -d * self.recuo;
        m.mira = if let Some(Alvo::Lugar(id)) = self.sobre { Some(id) } else { None };
        m.mover(p.xz().clamp_length_max(26.0), dt);
        if let Some(Alvo::Gnomo(id)) = preso
            && let Some(k) = m.indice(id)
        {
            // Olha para quem segura.
            let v = o.xz() - m.gnomos[k].p;
            m.gnomos[k].giro = v.x.atan2(v.y).to_degrees();
            self.sobre = m.recebe(m.gnomos[k].p, m.mira).map(|l| Alvo::Lugar(l.id));
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn raio_acha_o_segmento_e_a_distancia() {
        let (d, t) = raio_ate(vec3(0.0, 1.0, 10.0), Vec3::NEG_Z, vec3(0.3, 0.0, 0.0), vec3(0.3, 2.0, 0.0));
        assert!((d - 0.3).abs() < 1e-4 && (t - 10.0).abs() < 1e-4);
        // Segmento curto: conta a ponta mais perto, não a reta inteira.
        let (d, _) = raio_ate(vec3(0.0, 5.0, 10.0), Vec3::NEG_Z, Vec3::ZERO, Vec3::Y);
        assert!((d - 4.0).abs() < 1e-4);
        let caixa = |x: f32| na_caixa(vec3(x, 0.5, 10.0), Vec3::NEG_Z, vec3(-1.0, 0.0, -1.0), vec3(1.0, 1.0, 1.0));
        assert_eq!((caixa(0.0), caixa(2.0)), (Some(9.0), None));
        let p = no_plano(vec3(0.0, 10.0, 0.0), vec3(0.0, -1.0, 1.0).normalize(), 2.0);
        assert!(p.distance(vec3(0.0, 2.0, 8.0)) < 1e-3);
    }

    #[test]
    fn obra_nasce_virada_como_a_ultima_e_flor_cada_uma_de_um_jeito() {
        let mut mao = Mao::nova();
        let nasce = |mao: &mut Mao, t: Tipo| {
            mao.por_na_mao(Some(t));
            mao.previa.map_or(-1.0, |p| p.giro)
        };
        let flores: Vec<f32> = [Tipo::Flores, Tipo::Dedal, Tipo::Flores, Tipo::Flores, Tipo::Dedal, Tipo::Flores].map(|t| nasce(&mut mao, t)).into();
        for (k, a) in flores.iter().enumerate() {
            assert!(flores[..k].iter().all(|b| ((a - b + 180.0).rem_euclid(360.0) - 180.0).abs() > 20.0), "{flores:?}");
        }
        assert_eq!(nasce(&mut mao, Tipo::CasaCogumelo), 0.0);
        mao.giros.push((Tipo::CasaCogumelo, 90.0));
        assert_eq!((nasce(&mut mao, Tipo::CasaCogumelo), nasce(&mut mao, Tipo::Lenheiro)), (90.0, 0.0));
    }

    #[test]
    fn o_que_sumiu_da_vila_some_da_mao() {
        let mut m = Mundo::novo(3, simula::Moldes::de_teste());
        let mut mao = Mao::nova();
        let id = m.lugares.last().map_or(0, |l| l.id);
        assert!(mao.mudar(Coisa::Lugar(id), &m, false));
        mao.por(&Entrada::default(), true, Vec2::ZERO, &mut m);
        assert!(mao.previa.is_some());
        m.lugares.pop();
        mao.por(&Entrada::default(), true, Vec2::ZERO, &mut m);
        assert!(mao.previa.is_none());
    }
}
