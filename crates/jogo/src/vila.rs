//! Uma vila em andamento: anda a simulação e monta a cena de cada quadro.
use crate::acervo::Acervo;
use crate::atores::{self, Atores, QPS};
use crate::cenario::Cenario;
use crate::efeitos::Efeitos;
use crate::mao::{Mao, Objeto, Previa};
use glam::{Vec2, Vec3, vec2, vec3, vec4};
use motor::{Camera, Cena, Clima, Marca, Motor};
use painel::{Alvo, Ferramenta};
use simula::{Coisa, Evento, Fazer, Mundo, Tipo, mapa::LADOS};

pub struct Vila {
    pub mundo: Mundo,
    pub cenario: Cenario,
    pub atores: Atores,
    pub efeitos: Efeitos,
    /// Ponto mais alto de quem aparece na cena, para os balões.
    pub topos: Vec<(Alvo, Vec3)>,
    pub t: f32,
    pub noite: f32,
    /// Hora do relógio de sol na abertura, no lugar da hora da partida.
    pub hora_de_teatro: Option<f32>,
    /// Falta corpo para alguém: a vila só aparece quando o último ficar pronto.
    pub costurando: bool,
    vento: Vec2,
}

impl Vila {
    pub fn nova(mundo: Mundo, mt: &mut Motor, a: &Acervo) -> Vila {
        let cenario = Cenario::novo(&mundo.mapa, a);
        mt.terreno(&cenario.terreno(&mundo.mapa));
        let mut v = Vila { mundo, cenario, atores: Atores::novo(), efeitos: Efeitos::novo(), topos: vec![], t: 0.0, noite: 0.0, hora_de_teatro: None, costurando: true, vento: vec2(0.8, 0.6) };
        v.cenario.conferir(mt, &v.mundo, a, 1.0);
        v
    }
    /// Troca a partida. Se é a mesma vila, a mata fica; e fica o corpo de quem mora nas duas.
    pub fn trocar(&mut self, mundo: Mundo, mt: &mut Motor, a: &Acervo) {
        if mundo.semente != self.mundo.semente {
            self.cenario = Cenario::novo(&mundo.mapa, a);
            mt.terreno(&self.cenario.terreno(&mundo.mapa));
        }
        (self.mundo, self.efeitos, self.costurando) = (mundo, Efeitos::novo(), true);
        self.atores.esquecer();
        self.cenario.conferir(mt, &self.mundo, a, 1.0);
    }
    /// Veste quem ainda não tem corpo. Devolve quanto já foi, de 0 a 1, até o último ficar pronto.
    pub fn costurar(&mut self, mt: &mut Motor) -> Option<f32> {
        if !self.costurando {
            return None;
        }
        let f = self.atores.vestir(mt, &self.mundo);
        self.costurando = f < 1.0;
        self.costurando.then_some(f)
    }

    /// Cena de teatro em andamento: o último cochilo de alguém.
    pub fn teatro(&self) -> Option<Vec2> {
        self.mundo.gnomos.iter().find(|g| g.fazer == Fazer::Despedir).map(|g| g.p)
    }

    /// Anda a simulação em `passo` segundos e os enfeites (fogo, fumaça, vento) em `dt`.
    /// Devolve o que aconteceu.
    pub fn passar(&mut self, passo: f32, dt: f32, a: &Acervo) -> Vec<Evento> {
        self.t += dt;
        // Parada, a vila não marca passo no lugar; pulando a noite, os pés não disparam.
        self.atores.passo = passo.min(dt);
        if passo > 0.0 {
            self.mundo.passar(passo);
        }
        let ev = std::mem::take(&mut self.mundo.eventos);
        for e in &ev {
            self.cenario.evento(e, &self.mundo);
            self.atores.evento(e);
            self.efeitos.evento(e, &self.mundo);
            if let Evento::Tiro { de, .. } = e {
                self.atores.atirou(*de, &self.mundo);
            }
        }
        // O vento vira para o lado de onde vem o bando: gorro e varal contam antes de todo mundo.
        let quer = self.mundo.vento_do_bando().map_or(vec2(0.8, 0.6), |k| LADOS[k].1.normalize_or(Vec2::X) * 1.7);
        self.vento += (quer - self.vento) * (1.0 - (-0.8 * dt).exp());
        for b in &self.atores.batidas {
            self.efeitos.batida(b);
        }
        self.efeitos.passar(dt, &self.mundo, a, &self.atores, &self.cenario, self.noite, self.vento);
        ev
    }

    /// Monta a cena vista por `camera`.
    #[allow(clippy::too_many_arguments)]
    pub fn cena(&mut self, mt: &mut Motor, a: &Acervo, camera: Camera, giro_cam: f32, dt: f32, passo_a_passo: bool, mao: &Mao) -> Cena {
        // Na abertura o céu é sempre o mesmo.
        let (clima, cai) = match self.hora_de_teatro {
            Some(h) => (Clima::da_hora(h), (0.0, 0.0)),
            None => (Clima::da_hora(self.mundo.relogio()).com_tempo(self.mundo.queda(), self.mundo.molhado, self.mundo.neve), self.mundo.queda()),
        };
        self.noite = clima.noite;
        let mut c = Cena::nova(camera, clima);
        (c.t, c.dt) = (self.t, dt);
        (c.vento, c.vento_forca) = (self.vento.normalize_or(Vec2::X), self.vento.length() * (1.0 + 0.6 * cai.0));
        let t12 = if passo_a_passo { (self.t * QPS).floor() / QPS } else { self.t };
        self.cenario.conferir(mt, &self.mundo, a, dt);
        self.cenario.acesa = self.hora_de_teatro.is_some();
        self.cenario.levando = if let Some(Previa { o: Objeto::Muda(k), .. }) = mao.previa { Some(k) } else { None };
        self.cenario.veste = if let (Some(Ferramenta::Vestir(cara)), Some(Coisa::Lugar(id))) = (mao.arruma, mao.aponta) { Some((id, cara)) } else { None };
        // Com o céu fechado a vila acende as janelas de dia.
        self.cenario.compor(&mut c, &self.mundo, a, self.noite.max(0.45 * cai.0.max(cai.1)), t12, mt.w as f32 / mt.h as f32);
        let ponte = atores::base_da_ponte(&self.mundo.mapa);
        let (mundo, atores) = (&self.mundo, &mut self.atores);
        let realce = atores::na_mao(mundo).or(mao.sobre);
        atores.compor(&mut c, mt, mundo, a, passo_a_passo, realce, &|p| atores::piso(mundo, ponte, p));
        self.efeitos.compor(&mut c, mundo, a, atores, self.noite, cai, t12, giro_cam);

        if mao.na_vila && mundo.mao.is_empty() && self.hora_de_teatro.is_none() && !self.cenario.inteiro {
            c.marcas.push(Marca::Sombra { p: vec2(mao.chao.x, mao.chao.z), raio: 0.50, cor: vec4(0.0, 0.0, 0.0, 0.30) });
        }
        let lugar = |id: u32| mundo.lugar(id);
        // Quem está na mão vai parar aqui.
        if let (Some(Alvo::Gnomo(_)), Some(Alvo::Lugar(id))) = (realce, mao.sobre)
            && let Some(l) = lugar(id)
        {
            let raio = l.tipo.raio() + 0.3;
            c.marcas.push(Marca::Anel { p: l.p, raio: raio / 0.86, tracos: (raio * 9.0).round().max(8.0), cor: vec4(1.0, 0.80, 0.36, 0.95) });
        }
        let anel = |p: Vec2, raio: f32| Marca::Anel { p, raio: raio / 0.86, tracos: (raio * 14.0).round().max(8.0), cor: vec4(1.0, 0.93, 0.78, 0.9) };
        if let Some(p) = &mao.previa {
            self.cenario.previa(&mut c, mundo, a, p);
        } else if let Some(f) = mao.arruma {
            // O que a mão pegaria, ou o tanto de chão que o pincel cobre.
            let alvo = match f {
                Ferramenta::Mover | Ferramenta::Vestir(_) => mao.aponta.and_then(|k| mundo.onde_esta(k)).map(|(p, _, raio)| (p, raio + 0.15)),
                Ferramenta::Pincel(q) => mao.na_vila.then(|| (vec2(mao.chao.x, mao.chao.z), q.raio())),
            };
            c.marcas.extend(alvo.map(|(p, raio)| anel(p, raio)));
        } else if let Some(e) = mao.escolhido {
            let onde = match e {
                Alvo::Gnomo(id) => mundo.gnomo(id).filter(|g| g.visivel()).map(|g| (g.p, 0.62)),
                Alvo::Lugar(id) => lugar(id).map(|l| (l.p, l.tipo.raio() + 0.15)),
                Alvo::Ladrao(_) | Alvo::Inseto(_) => None,
            };
            c.marcas.extend(onde.map(|(p, raio)| anel(p, raio)));
            if let Alvo::Lugar(id) = e
                && let Some(l) = lugar(id).filter(|l| l.luz() > 0.0 && l.tipo != Tipo::Fogueira)
            {
                c.marcas.push(Marca::Alcance { p: l.p, raio: l.luz(), cor: vec4(1.0, 0.85, 0.5, 0.35) });
            }
        }

        if self.cenario.inteiro {
            // Na foto não sai anel nem alcance.
            c.marcas.retain(|m| matches!(m, Marca::Sombra { .. }));
        }
        self.topos.clear();
        // O balão de quem está pendurado sai de cima da luva, que de longe ocupa um décimo da altura da tela.
        let parte = 0.20 * crate::mao::cresce(c.camera.olho.distance(c.camera.alvo));
        let luva = |t: Vec3| Vec3::Y * (c.camera.olho.distance(t) * (c.camera.fov.to_radians() * 0.5).tan() * parte);
        let preso = atores::na_mao(&self.mundo);
        self.topos.extend(self.atores.capsulas.iter().filter_map(|k| self.atores.topo(k.quem).map(|t| (k.quem, if preso == Some(k.quem) { t + luva(t) } else { t }))));
        self.topos.extend(self.mundo.lugares.iter().filter_map(|l| {
            let y = self.cenario.tamanho(l.id)?.1.y;
            Some((Alvo::Lugar(l.id), vec3(l.p.x, self.mundo.mapa.altura(l.p) + y, l.p.y)))
        }));
        c
    }
}
