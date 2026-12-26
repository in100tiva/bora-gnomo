//! Do que acontece na vila para o que se ouve: lugar no estéreo, distância, vozes, música e ambiente.
use crate::atores::Batida;
use gestos::Gesto;
use glam::{Vec2, Vec3, vec3};
use motor::Camera;
use painel::{Alvo, Opcoes};
use simula::{Evento, Fase, Fazer, Gnomo, Mundo, Parte, Pincel, Praga, Tom, Trama, mapa::LADOS};
use som::{Ambiente, Efeito, Humor, Musica, Som, Voz};

pub struct Sons {
    som: Option<Som>,
    olho: Vec3,
    alvo: Vec3,
    volumes: [f32; 4],
    musica: Option<Musica>,
    /// Muda a cada som para dois iguais nunca saírem com o mesmo tom.
    vez: u32,
    espera: f32,
    /// Quanto falta para a próxima bolha da panela, e para o pincel do chão fazer barulho de novo.
    ferve: f32,
    risca: f32,
}

/// Voz de cada um: sai da semente, e não muda até a idade mudar.
fn voz(g: &Gnomo) -> Voz {
    let mut d = forja::ruido::Dado::novo(g.semente ^ 0x70);
    let (tom, aspereza) = match g.fase() {
        Fase::Crianca => (d.entre(1.45, 1.75), 0.1),
        Fase::Adulto => (d.entre(0.80, 1.25), d.entre(0.1, 0.5)),
        Fase::Velho => (d.entre(0.72, 0.95), d.entre(0.55, 0.9)),
    };
    Voz { tom, aspereza, velocidade: d.entre(0.85, 1.2), nasal: d.f() }
}

impl Sons {
    pub fn abrir(ligado: bool) -> Sons {
        Sons { som: if ligado { Som::abrir() } else { None }, olho: Vec3::ZERO, alvo: Vec3::ZERO, volumes: [-1.0; 4], musica: None, vez: 0, espera: 0.0, ferve: 0.0, risca: 0.0 }
    }

    pub fn volumes(&mut self, o: &Opcoes) {
        if o.volumes != self.volumes
            && let Some(s) = &self.som
        {
            self.volumes = o.volumes;
            s.volumes(o.volumes[0], o.volumes[1], o.volumes[2], o.volumes[3]);
        }
    }
    /// Janela minimizada não faz barulho.
    pub fn calar(&mut self, sim: bool) {
        if let Some(s) = &self.som {
            let [geral, musica, efeitos, vozes] = self.volumes;
            s.volumes(if sim { 0.0 } else { geral }, musica, efeitos, vozes);
        }
    }
    pub fn ouvido(&mut self, c: &Camera) {
        (self.olho, self.alvo) = (c.olho, c.alvo);
    }
    pub fn musica(&mut self, m: Option<Musica>) {
        if m != self.musica
            && let Some(s) = &self.som
        {
            self.musica = m;
            s.musica(m);
        }
    }

    /// Volume e lado de um ponto do mundo, para quem olha pela câmera.
    fn lugar(&self, p: Vec3) -> (f32, f32) {
        let frente = (self.alvo - self.olho).normalize_or(Vec3::NEG_Z);
        let dir = frente.cross(Vec3::Y).normalize_or(Vec3::X);
        let perto = self.olho.distance(self.alvo).max(6.0);
        // Longe do meio da tela some; perto da lente fica mais alto.
        let d = p.distance(self.alvo) / (perto * 0.62);
        let v = (13.0 / (perto + 4.0)).clamp(0.30, 1.0) / (1.0 + d * d);
        (v, ((p - self.alvo).dot(dir) / (perto * 0.55)).clamp(-1.0, 1.0) * 0.8)
    }

    fn tom(&mut self, folga: f32) -> f32 {
        self.vez = self.vez.wrapping_add(1);
        1.0 + ((self.vez as f32 * 0.618_034).fract() * 2.0 - 1.0) * folga
    }
    /// Som sem lugar: botão, sino do dia, prêmio.
    pub fn solto(&mut self, e: Efeito, v: f32) {
        if let Some(s) = &self.som {
            s.tocar(e, v, 0.0, 1.0);
        }
    }
    pub fn em(&mut self, e: Efeito, v: f32, p: Vec3) {
        let (perto, lado) = self.lugar(p);
        let folga = self.tom(0.07);
        // Som com nota segue a música; fora do tom dela soaria errado.
        let tom = if som::efeitos::afinado(e) { 1.0 } else { folga };
        if perto * v > 0.015
            && let Some(s) = &self.som
        {
            s.tocar(e, v * perto, lado, tom);
        }
    }

    /// O pincel andando no chão, com a mão em `p`.
    pub fn riscar(&mut self, q: Pincel, p: Vec3) {
        if self.risca <= 0.0 {
            self.risca = 0.26;
            self.em(if q == Pincel::Relva { Efeito::Moita } else { Efeito::Cavar }, 0.45, p);
        }
    }

    pub fn batida(&mut self, b: &Batida) {
        use Efeito::*;
        let (e, v) = match (b.gesto, b.lugar) {
            (Gesto::Cortar, _) => (Machado, 0.55),
            (Gesto::Serrar, _) => (Serra, 0.35),
            (Gesto::Colher, _) => (Colher, 0.35),
            (Gesto::Cavucar, _) => (Cavar, 0.45),
            (Gesto::Descarregar, _) => (Largar, 0.40),
            (Gesto::Escalar, _) => (Passo, 0.16),
            (Gesto::Construir, _) => (Martelo, 0.5),
            (Gesto::Dormir | Gesto::DormirSentado | Gesto::DormirEmPe, _) => (Ronco, 0.40),
            (Gesto::Bocejar, _) => (Bocejo, 0.55),
            (Gesto::Birra, _) => (Resmungo, 0.45),
            (Gesto::Surrar, _) => (Paulada, 0.8),
            (Gesto::Encharcar, _) => (Gasolina, 1.0),
            (Gesto::Varrer, _) => (Vassoura, 0.6),
            (Gesto::Correr, _) => (Passo, 0.22),
            (Gesto::Andar | Gesto::Carregar, _) => (Passo, 0.10),
            _ => return,
        };
        // Ladrão de meia não faz barulho de bota.
        let v = if matches!(b.quem, Alvo::Ladrao(_)) { v * 0.4 } else { v };
        self.em(e, v, b.p);
    }

    pub fn evento(&mut self, e: &Evento, m: &Mundo) {
        use Efeito::*;
        let chao = |p: Vec2| vec3(p.x, m.mapa.altura(p), p.y);
        let onde_g = |id: &u32| m.gnomo(*id).map_or(Vec3::ZERO, |g| chao(g.p));
        let onde_l = |id: &u32| m.ladroes.iter().find(|l| l.id == *id).map_or(self.alvo, |l| chao(l.p));
        let lugar = |id: &u32| m.lugar(*id).map_or(Vec3::ZERO, |l| chao(l.p));
        let inseto = |id: &u32| m.insetos.iter().find(|i| i.id == *id).map_or(self.alvo, |i| chao(i.p));
        match e {
            Evento::Cutucou { g, .. } => self.em(Cutucar, 1.0, onde_g(g)),
            Evento::Achou { g } => {
                self.em(Achou, 0.9, onde_g(g));
                self.em(PortaAbre, 0.4, onde_g(g));
            }
            Evento::Acordou { g } => self.em(Susto, 0.7, onde_g(g)),
            Evento::Pegou { g } => self.em(Pegar, 0.9, onde_g(g)),
            Evento::Soltou { g, posto } => self.em(if *posto { Largar } else { Soltar }, 0.8, onde_g(g)),
            Evento::Caiu { g } => self.em(Largar, 1.0, onde_g(g)),
            Evento::Molhou { p, .. } => self.em(Efeito::Soltar, 1.0, chao(*p)),
            Evento::Fala { g, texto, humor } => {
                if let Some(q) = m.gnomo(*g) {
                    let (perto, lado) = self.lugar(chao(q.p));
                    let h = [Humor::Neutro, Humor::Feliz, Humor::Bravo, Humor::Sonolento, Humor::Assustado, Humor::Triste][*humor as usize];
                    let silabas = (texto.chars().filter(|c| "aeiouáéíóúâêôãõ".contains(c.to_ascii_lowercase())).count() as u32).clamp(2, 9);
                    if let Some(s) = &self.som {
                        s.falar(voz(q), h, silabas, 0.35 + 0.5 * perto, lado);
                    }
                }
            }
            Evento::Parte(p) => match p {
                Parte::Manha => self.solto(Amanhece, 0.8),
                Parte::Noite => self.solto(Anoitece, 0.8),
                _ => {}
            },
            Evento::ObraNova(id) => self.em(Largar, 0.9, lugar(id)),
            Evento::ObraPronta(id) => self.em(ObraPronta, 1.0, lugar(id)),
            Evento::Chegou(_) => self.solto(Nascimento, 0.7),
            Evento::Revelou(_) => self.solto(Achou, 0.6),
            Evento::Ultimo { .. } => self.solto(Despedida, 0.9),
            Evento::LadraoChegou(id) => self.em(LadraoRisada, 0.8, onde_l(id)),
            Evento::CutucouLadrao(id) => self.em(Acerto, 0.9, onde_l(id)),
            Evento::LadraoPegou { l, .. } => self.em(LadraoRouba, 0.9, onde_l(l)),
            Evento::LadraoRoubou { .. } => self.solto(LadraoRisada, 0.6),
            Evento::LadraoCaiu { l, .. } => self.em(Largar, 1.0, onde_l(l)),
            Evento::Estaca { p, .. } => self.em(Machado, 1.0, chao(*p)),
            Evento::LadraoSolto(id) => {
                let p = onde_l(id);
                self.em(LadraoFoge, 0.9, p);
                self.em(Risada, 0.8, p);
            }
            Evento::LampiaoApagou(id) => self.em(Fogueira, 0.7, lugar(id)),
            Evento::LampiaoAcendeu(id) => self.em(Tilintar, 0.7, lugar(id)),
            Evento::Tiro { de, grande, .. } => self.em(if *grande { Barril } else { Estilingue }, 0.9, chao(*de)),
            Evento::Sino(id) => self.em(Alarme, 1.0, lugar(id)),
            Evento::Corda(id) => self.em(Moinho, 0.9, lugar(id)),
            Evento::Runa(_) => self.solto(FeGanha, 1.0),
            Evento::Achado(_) => self.solto(Achou, 0.8),
            Evento::Recusou(_) => self.solto(Erro, 0.6),
            Evento::Enfeitou(id) | Evento::Arrumou(id) | Evento::Remendou(id) => self.em(if matches!(e, Evento::Enfeitou(_)) { Soltar } else { ObraPronta }, 0.9, lugar(id)),
            Evento::Mudou(p) => self.em(Soltar, 0.9, chao(*p)),
            Evento::Varreu(id) => self.em(Moita, 0.7, lugar(id)),
            // Chegam pela beira da mata, quase sempre fora da tela.
            Evento::Praga { praga, lado } => self.em(if *praga == Praga::Besouro { Zumbido } else { Moita }, 1.6, chao(LADOS[*lado].1)),
            Evento::CutucouInseto(id) => self.em(Acerto, 0.8, inseto(id)),
            Evento::InsetoFugiu { i, p, .. } => {
                let voa = m.insetos.iter().any(|x| x.id == *i && x.praga == Praga::Besouro);
                self.em(if voa { Zumbido } else { LadraoFoge }, 0.8, chao(*p));
            }
            Evento::InsetoPegou { i, .. } => self.em(Colher, 0.9, inseto(i)),
            Evento::InsetoLevou { .. } => self.solto(LadraoRouba, 0.6),
            Evento::Roeu(id) => self.em(Roer, 0.8, lugar(id)),
            Evento::Quebrou(id) => self.em(Quebra, 1.0, lugar(id)),
            Evento::Espantou(id) => self.em(Tilintar, 1.0, lugar(id)),
            Evento::Colheu { p, .. } => self.em(Colher, 0.9, chao(*p)),
            Evento::PanelaNoFogo => self.em(Borbulha, 1.0, Vec3::ZERO),
            Evento::Sopa(k) => self.em(if simula::sopa::da_sopa(*k).2 { SopaPronta } else { Resmungo }, 1.0, Vec3::ZERO),
            Evento::Aviso { tom: Tom::Perigo, .. } => self.solto(Alarme, 0.35),
            _ => {}
        }
    }

    /// O que se ouve sem ninguém fazer nada: vento, bichos, água e fogo, conforme a hora e a distância.
    pub fn ambiente(&mut self, m: &Mundo, noite: f32, dt: f32) {
        let zoom = self.olho.distance(self.alvo);
        let perto = |p: Vec2| {
            let d = vec3(p.x, 0.0, p.y).distance(self.alvo) / (zoom * 0.5).max(5.0);
            (15.0 / (zoom + 5.0)).min(1.0) / (1.0 + d * d)
        };
        let agua = m.mapa.dist_riacho(Vec2::new(self.alvo.x, self.alvo.z));
        let dormindo = m.gnomos.iter().filter(|g| matches!(g.fazer, Fazer::Dormir(_))).count() as f32;
        let hora = m.relogio();
        let (chuva, neva) = m.queda();
        // Com o céu caindo e com a neve no chão, a mata se cala.
        let mata = (1.0 - chuva.max(neva)) * (1.0 - 0.7 * m.neve);
        if let Some(s) = &self.som {
            s.ambiente(Ambiente {
                vento: 0.25 + 0.012 * zoom + 0.1 * noite + 0.20 * chuva + 0.12 * neva,
                passaros: mata * (1.0 - noite) * if hora < 9.0 { 1.0 } else { 0.55 },
                grilos: mata * noite * 0.8,
                riacho: (1.0 / (1.0 + (agua / 7.0).powi(2))) * 0.8,
                fogo: perto(Vec2::ZERO) * (0.5 + 0.5 * noite),
                ronco_da_colina: noite * (dormindo / 10.0).min(1.0) * 0.6,
                chuva: chuva * 0.9,
            });
        }
        self.risca -= dt;
        self.ferve -= dt;
        if m.panela.fogo.is_some() && self.ferve < 0.0 {
            self.ferve = 1.3 + 0.6 * self.tom(1.0);
            self.em(Efeito::Borbulha, 0.7, Vec3::ZERO);
        }
        // De vez em quando um bicho da mata, sempre fora da tela.
        self.espera -= dt;
        if self.espera < 0.0 {
            self.espera = 14.0 + 16.0 * self.tom(1.0);
            let p = simula::rumo(self.vez as f32 * 137.5) * 24.0;
            if noite > 0.7 && mata > 0.5 {
                self.em(if self.vez.is_multiple_of(2) { Efeito::Coruja } else { Efeito::Sapo }, 1.4, vec3(p.x, 3.0, p.y));
            }
        }
    }

    pub fn musica_da_hora(&mut self, m: &Mundo) {
        let perigo = m.parte == Parte::Noite && m.ladroes.iter().any(|l| l.percebido && l.coragem > 0.0 && l.fazer != Trama::Fugir);
        self.musica(Some(match m.parte {
            _ if perigo => Musica::Perigo,
            Parte::Manha => Musica::Manha,
            Parte::Servico => Musica::Servico,
            Parte::Tarde => Musica::Tarde,
            Parte::Noite => Musica::Noite,
        }));
    }
}
