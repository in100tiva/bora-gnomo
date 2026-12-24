//! O que cada mania veste: o pano do corpo, o calçado e a tralha que conta quem ela é.
use crate::aparencia::{Fase, Jeito};
use crate::bancada::*;
use crate::boneco::{Boneco, par};
use crate::tralha::*;
use forja::esqueleto::Osso;
use forja::prelude::*;

/// Material e cor de um pano.
pub type Tecido = (Mat, Vec3);

#[derive(Clone, Copy)]
pub struct Calcado {
    pub pano: Tecido,
    /// Altura do cano, em u.
    pub cano: f32,
    /// Bota de couro tem cadarço; pantufa tem pompom.
    pub pantufa: bool,
}

pub struct Traje {
    pub tronco: Tecido,
    pub manga: Tecido,
    pub mao: Tecido,
    /// Pé esquerdo e pé direito.
    pub pes: [Calcado; 2],
    /// Segunda cor da roupa: cachecol, bolsos, remendos.
    pub contra: Vec3,
}

const CREME: Vec3 = cor::hex(0xE2D3B0);
const VERMELHO: Vec3 = cor::hex(0xB23A2E);
const APOIO: [Vec3; 6] = [CREME, cor::FELTRO_MOSTARDA, cor::hex(0xC9774A), cor::hex(0x8C3B34), cor::hex(0x3F5F7E), cor::hex(0x6A4E74)];

impl Traje {
    pub fn de(b: &Boneco) -> Self {
        let a = &b.a;
        let mut d = b.dado(20);
        let contra = destoar(&APOIO, &[a.roupa_cor, a.gorro_cor], &mut d);
        let couro = cor::variar(*d.escolhe(&[cor::COURO, cor::hex(0x6E4128), cor::hex(0x9A6236)]), &mut d, 0.08);
        let bota = |c: Vec3, cano: f32| Calcado { pano: (Mat::Couro, c), cano, pantufa: false };
        let pano = |m: Mat| Traje { tronco: (m, a.roupa_cor), manga: (m, a.roupa_cor), mao: (Mat::Pele, a.pele), pes: [bota(couro, 0.120); 2], contra };
        match a.jeito {
            Jeito::Dorminhoco => Traje { pes: [Calcado { pano: (Mat::Feltro, contra), cano: 0.075, pantufa: true }; 2], ..pano(Mat::Trico) },
            Jeito::Teimoso => Traje { mao: (Mat::Couro, cor::COURO_CLARO), ..pano(Mat::Jeans) },
            Jeito::Fingido => pano(Mat::Feltro),
            Jeito::Fujao => pano(Mat::Trico),
            Jeito::Tagarela => {
                let camisa = (Mat::Linho, cor::variar(CREME, &mut d, 0.05));
                Traje { tronco: camisa, manga: camisa, ..pano(Mat::Linho) }
            }
            Jeito::Caprichoso => Traje { pes: [bota(cor::hex(0x5B3526), 0.105); 2], ..pano(Mat::Feltro) },
            Jeito::DoContra => Traje { pes: [bota(cor::hex(0x9A3B2C), 0.150), bota(cor::hex(0x3E6480), 0.085)], ..pano(Mat::Trico) },
            Jeito::Medroso => Traje { mao: (Mat::Trico, contra), ..pano(Mat::Trico) },
        }
    }
}

/// O boneco com o pano de base no corpo, pronto para receber o resto da roupa.
pub struct Prova<'a> {
    pub b: &'a Boneco,
    pub t: &'a Traje,
    pub corpo: Pano,
    pub mangas: Pano,
    pub calca: Pano,
}

impl Prova<'_> {
    /// Tudo que se veste por cima do tronco, das mangas e da calça.
    pub fn enfeites(&self) -> Malha {
        let (b, t) = (self.b, self.t);
        let mut m = self.punhos();
        m.somar(match b.a.jeito {
            Jeito::Dorminhoco => self.barra().com(self.gola(t.tronco)).com(self.cama_nas_costas()),
            Jeito::Teimoso => self.avental().com(self.gola(t.manga)),
            Jeito::Fingido => self.casaco(cor::hex(0x4A3226)).com(self.gola((Mat::Feltro, t.tronco.1 * 0.9))).com(self.bolso(42.0, 0.13, vec2(0.085, 0.070))),
            Jeito::Fujao => self.barra().com(self.fuga()),
            Jeito::Tagarela => self.colete().com(self.gola(t.manga)),
            Jeito::Caprichoso => self.casaco(cor::hex(0xD9A93A)).com(self.gola((Mat::Feltro, cor::hex(0xEFE8D8)))).com(self.apuro()),
            Jeito::DoContra => self.barra().com(self.gola((Mat::Trico, t.contra))).com(self.avesso()),
            Jeito::Medroso => self.barra().com(self.cachecol(1.35, &[&[(0.055, 0.86), (0.075, 0.55), (0.070, 0.16), (0.085, -0.22)], &[(0.030, 0.84), (-0.020, 0.50), (-0.035, 0.24)]])),
        });
        let gasta = b.a.fase == Fase::Velho || b.dado(21).chance(0.5);
        if gasta && b.a.jeito != Jeito::Caprichoso {
            let mut d = b.dado(22);
            let l = if d.chance(0.5) { 1.0 } else { -1.0 };
            let joelho = b.em(par(l, Osso::CanelaE, Osso::CanelaD));
            let cor = destoar(&APOIO, &[b.a.calca_cor], &mut d);
            let r = Remendo { tam: vec2(0.080, 0.072) * b.k, giro: d.mm(14.0), mat: Mat::Feltro, cor, linha: cor::LINHA, semente: d.u() as u64 };
            m.somar(r.em(&self.calca, joelho + vec3(0.0, 0.012 * b.k, 0.5), Vec3::NEG_Z));
        }
        m
    }

    /// Cinta fechada em volta do corpo, na altura `alt(ângulo)`: barra de suéter, cinto, gola, correia.
    fn cinta(&self, alt: impl Fn(f32) -> f32, larg: f32, esp: f32) -> Malha {
        let (p, n): (Vec<Vec3>, Vec<Vec3>) = self.corpo.volta(28, alt).into_iter().unzip();
        let fora = |t: f32, p: Vec3| na_linha(&n, t) * vec3(1.0, 0.5, 1.0) + vec3(p.x, 0.0, p.z).normalize_or(Vec3::Z) * 0.6;
        self.corpo.vestir(fita(&p, fora, |_| (larg, esp), 6, 22))
    }
    fn gola(&self, pano: Tecido) -> Malha {
        let b = self.b;
        self.cinta(|_| b.tronco_y(0.965), 0.062 * b.k, 0.052 * b.k).pintar(pano.0, pano.1).trocar_uv()
    }
    /// Barra grossa do suéter, de tricô em pé.
    fn barra(&self) -> Malha {
        let b = self.b;
        let y = b.m.perna - (b.f.saia - 0.020) * b.k;
        self.cinta(|_| y, 0.056 * b.k, 0.040 * b.k).pintar(self.t.tronco.0, self.t.tronco.1 * 0.92).trocar_uv()
    }
    /// Linha sobre o tronco num ângulo só, de `y0` a `y1`.
    fn vertical(&self, graus: f32, y0: f32, y1: f32) -> Vec<(Vec3, Vec3)> {
        (0..=14).filter_map(|i| self.corpo.em_volta(graus, mistura(y0, y1, i as f32 / 14.0))).collect()
    }
    fn botoes(&self, onde: &[(f32, f32)], r: f32, folga: f32, c: Vec3) -> Malha {
        let b = self.b;
        let um = |&(g, q): &(f32, f32)| self.corpo.em_volta(g, b.tronco_y(q)).map(|(p, n)| pousar(botaozinho(r * b.k, 9, c, cor::LINHA), (p + n * folga * b.k, n), Vec3::Y));
        self.corpo.vestir(juntar(onde.iter().filter_map(um)))
    }
    fn bolso(&self, graus: f32, q: f32, tam: Vec2) -> Malha {
        let b = self.b;
        let r = Remendo { tam: tam * b.k, giro: b.dado(25).mm(5.0), mat: Mat::Feltro, cor: self.t.contra, linha: cor::LINHA, semente: 3 };
        r.em(&self.corpo, rumo(graus) * 0.8 + Vec3::Y * b.tronco_y(q), -rumo(graus))
    }

    /// Punhos das mangas, dobra da calça e beira das botas.
    fn punhos(&self) -> Malha {
        let (b, t) = (self.b, self.t);
        let (k, g) = (b.k, b.k * b.f.membro);
        // Quem usa casaco mostra a camisa no punho; os outros têm punho do próprio pano.
        let claro = matches!(b.a.jeito, Jeito::Caprichoso | Jeito::Fingido);
        let pano = if claro { (Mat::Feltro, cor::hex(0xEFE8D8)) } else { (t.manga.0, t.manga.1 * 0.92) };
        let mut m = Malha::nova();
        for (l, pe) in [1.0, -1.0].into_iter().zip(t.pes) {
            let (cotovelo, mao, osso) = (b.em(par(l, Osso::AntebracoE, Osso::AntebracoD)), b.em(par(l, Osso::MaoE, Osso::MaoD)), par(l, Osso::AntebracoE, Osso::AntebracoD));
            let sobe = (cotovelo - mao).normalize();
            m.somar(punho(mao - sobe * 0.004 * k, sobe, 0.050 * g, 0.040 * k, 0.012 * k).pintar(pano.0, pano.1).osso(osso as u8));
            let kb = k * b.f.bota;
            let osso = par(l, Osso::CanelaE, Osso::CanelaD);
            let x = b.em(osso).x;
            let beira = if pe.pantufa { (Mat::Trico, CREME) } else { (Mat::Couro, pe.pano.1 * 1.35) };
            let y = pe.cano * kb;
            m.somar(punho(vec3(x, y, -0.016 * kb), Vec3::Y, 0.056 * kb, 0.034 * kb, 0.013 * kb).pintar(beira.0, beira.1).osso(osso as u8));
            if b.m.perna - y > 0.13 * k {
                m.somar(punho(vec3(x, y + 0.030 * kb, -0.006), Vec3::Y, 0.062 * g, 0.036 * k, 0.012 * k).pintar(Mat::Jeans, b.a.calca_cor * 1.18).osso(osso as u8));
            }
        }
        m
    }

    /// Cinto de couro com um achado no lugar da fivela.
    fn cinto(&self, altura: f32, larg: f32, c: Vec3) -> Malha {
        let b = self.b;
        let y = b.tronco_y(altura);
        let m = self.cinta(|_| y, larg * b.k, 0.040 * b.k).pintar(Mat::Couro, c);
        if !b.dado(23).chance(0.6) {
            return m.com(self.botoes(&[(0.0, altura)], 0.036, 0.022, cor::hex(0xD8C8A4)));
        }
        let Some((p, n)) = self.corpo.em_volta(0.0, y) else { return m };
        m.com(self.corpo.vestir(pousar(clipe(0.125 * b.k), (p + n * 0.024 * b.k, n), Vec3::Y)))
    }

    /// Correia atravessada: ombro direito, peito, quadril esquerdo e volta pelas costas.
    fn correia(&self, c: Vec3) -> Malha {
        let b = self.b;
        let (baixo, alto) = (b.tronco_y(0.10), b.tronco_y(0.96));
        self.cinta(|a| mistura(baixo, alto, 0.5 - 0.5 * (a - 90.0).to_radians().cos()), 0.036 * b.k, 0.026 * b.k).pintar(Mat::Couro, c)
    }

    /// Dorminhoco: o travesseiro vai junto para onde for.
    fn cama_nas_costas(&self) -> Malha {
        let b = self.b;
        let m = self.correia(cor::COURO_CLARO);
        let Some((p, n)) = self.corpo.em_volta(180.0, b.tronco_y(0.56)) else { return m };
        let fronha = cor::hex(0xEADFC6);
        let fofo = travesseiro(0.35 * b.k, 0.23 * b.k, fronha, b.grao(24, 1.0)).girar_z(9.0);
        let fofo = pousar(fofo, (p + n * 0.044 * b.k, n), Vec3::Y).osso(Osso::Peito as u8);
        let cor = destoar(&APOIO, &[fronha], &mut b.dado(24));
        let r = Remendo { tam: vec2(0.080, 0.070) * b.k, giro: 12.0, mat: Mat::Linho, cor, linha: cor::LINHA * 0.7, semente: 7 };
        let r = r.em(&Pano::novo(&fofo), p + vec3(0.07, 0.02, -0.5) * b.k, Vec3::Z);
        m.com(fofo).com(r)
    }

    /// Teimoso: avental de couro com alça no pescoço, cinto largo e lápis atrás da orelha.
    fn avental(&self) -> Malha {
        let (b, corpo) = (self.b, &self.corpo);
        let k = b.k;
        let (y0, y1) = (b.m.perna - (b.f.saia - 0.012) * k, b.tronco_y(0.80));
        let meio = |v: f32| mistura(80.0, 40.0, degrau(0.46, 0.66, v));
        let onde = |u: f32, v: f32| ((2.0 * u - 1.0) * meio(v), mistura(y0, y1, v));
        let couro = cor::hex(0x8F5E38);
        let mut m = manto(corpo, 8, 6, 0.016 * k, onde).pintar(Mat::Couro, couro).triplanar();
        for u in [0.07, 0.93] {
            let beira = (0..=16).map(|i| onde(u, 0.03 + 0.94 * i as f32 / 16.0)).filter_map(|(g, y)| corpo.em_volta(g, y)).map(|(p, n)| (p + n * 0.017 * k, n));
            m.somar(corpo.vestir(pespunte(&beira.collect::<Vec<_>>(), 0.044 * k, 0.028 * k, 0.0062 * k, cor::LINHA)));
        }
        let alca: Vec<Vec3> = [(-37.0, 0.77), (-62.0, 0.90), (-110.0, 0.975), (-180.0, 0.985), (-250.0, 0.975), (-298.0, 0.90), (-323.0, 0.77)].iter().filter_map(|&(g, q)| corpo.em_volta(g, b.tronco_y(q))).map(|(p, n)| p + n * 0.006 * k).collect();
        m.somar(corpo.vestir(fita(&curva(&alca, 40), |_, p| vec3(p.x, 0.12 * degrau(b.tronco_y(0.8), b.tronco_y(0.95), p.y), p.z), |_| (0.034 * k, 0.020 * k), 4, 16).pintar(Mat::Couro, couro * 0.8)));
        m.somar(self.cinto(0.33, 0.064, cor::hex(0x55331F)));
        m.com(lapis(0.17 * k).girar_x(78.0).girar_y(-12.0).mover_v(b.rosto(0.60, 0.60, -0.02)).osso(Osso::Cabeca as u8))
    }

    /// Casaco de feltro fechado na frente, com lapela e botões; atrás, meio cinto e a fenda de sentar.
    fn casaco(&self, metal: Vec3) -> Malha {
        let (b, corpo) = (self.b, &self.corpo);
        let (k, cor) = (b.k, self.t.tronco.1);
        let y0 = b.m.perna - (b.f.saia - 0.014) * k;
        // Aba de cima passando por cima da de baixo.
        let mut m = manto(corpo, 3, 6, 0.013 * k, |u, v| (mistura(-9.0, 26.0 - 14.0 * v, u), mistura(y0, b.tronco_y(0.70), v))).pintar(Mat::Feltro, cor * 1.05).triplanar();
        for l in [1.0, -1.0] {
            let lapela = manto(corpo, 3, 4, 0.020 * k, |u, v| (l * mistura(3.0, 9.0 + 34.0 * v, if l > 0.0 { u } else { 1.0 - u }), mistura(b.tronco_y(0.56), b.tronco_y(0.92), v)));
            m.somar(lapela.pintar(Mat::Feltro, cor * 0.80).triplanar());
        }
        let y = b.tronco_y(0.36);
        m.somar(manto(corpo, 3, 4, 0.018 * k, |u, v| (mistura(177.0, 236.0, u), mistura(y0, y, v))).pintar(Mat::Feltro, cor * 1.05).triplanar());
        m.somar(manto(corpo, 6, 1, 0.034 * k, |u, v| (mistura(130.0, 230.0, u), y + (v - 0.5) * 0.070 * k)).pintar(Mat::Feltro, self.t.contra).triplanar());
        m.somar(self.botoes(&[(143.0, 0.36), (217.0, 0.36)], 0.024, 0.036, metal));
        m.com(self.botoes(&[(-1.0, 0.02), (-1.0, 0.24), (-1.0, 0.46)], 0.0235, 0.015, metal))
    }

    /// Caprichoso: gravata-borboleta e fita métrica no pescoço.
    fn apuro(&self) -> Malha {
        let (b, corpo) = (self.b, &self.corpo);
        let k = b.k;
        let mut m = Malha::nova();
        if let Some((p, n)) = corpo.em_volta(0.0, b.tronco_y(0.90)) {
            m.somar(pousar(gravata(0.195 * k, self.t.contra), (p + n * 0.030 * k, n * vec3(1.0, 0.3, 1.0)), Vec3::Y).osso(Osso::Peito as u8));
        }
        // A fita dá a volta na nuca e desce dos dois lados do peito.
        let onde = |g: f32, q: f32| corpo.em_volta(g, b.tronco_y(q)).map_or(Vec3::ZERO, |t| t.0);
        let caminho = [(34.0, 0.10), (40.0, 0.40), (46.0, 0.66), (62.0, 0.86), (112.0, 0.955), (180.0, 0.965), (248.0, 0.955), (298.0, 0.86), (314.0, 0.66), (320.0, 0.42), (324.0, 0.24)].map(|(g, q)| onde(g, q));
        let caminho = corpo.afastar(curva(&caminho, 40), 0.022 * k);
        let fora = |_: f32, p: Vec3| vec3(p.x, 0.16 * degrau(b.tronco_y(0.7), b.tronco_y(0.95), p.y), p.z);
        let amarelo = fita(&caminho, fora, |_| (0.036 * k, 0.008 * k), 4, 26).pintar(Mat::Papel, cor::hex(0xE9BE3C));
        let risco = |t: f32| {
            let p = na_linha(&caminho, t);
            let traco = superficie(1, 1, |u, v| vec3((u - 0.5) * 0.024, (v - 0.5) * 0.007, 0.0) * k);
            pousar(traco, (p + rumo(p.x.atan2(p.z).to_degrees()) * 0.005 * k, vec3(p.x, 0.0, p.z)), Vec3::Y).pintar(Mat::Barro, cor::hex(0x3A2A20))
        };
        m.com(corpo.vestir(amarelo.com(juntar([0.015, 0.05, 0.085, 0.12, 0.155, 0.19, 0.985, 0.95, 0.915, 0.88, 0.845].map(risco)))))
    }

    /// Tagarela: colete que não fecha na barriga, com presilha nas costas.
    fn colete(&self) -> Malha {
        let (b, corpo) = (self.b, &self.corpo);
        let k = b.k;
        let (y0, y1) = (b.m.perna - (b.f.saia - 0.012) * k, b.tronco_y(0.90));
        let abre = |v: f32| 30.0 - 12.0 * v;
        let mut m = manto(corpo, 14, 6, 0.018 * k, |u, v| (mistura(abre(v), 360.0 - abre(v), u), mistura(y0, y1, v))).pintar(Mat::Feltro, b.a.roupa_cor).triplanar();
        for l in [1.0, -1.0] {
            let beira = (0..=12).map(|i| i as f32 / 12.0).filter_map(|v| corpo.em_volta(l * (abre(v) + 6.5), mistura(y0 + 0.02, y1, 0.75 * v))).map(|(p, n)| (p + n * 0.018 * k, n));
            m.somar(corpo.vestir(pespunte(&beira.collect::<Vec<_>>(), 0.046 * k, 0.034 * k, 0.0064 * k, cor::LINHA)));
        }
        let y = b.tronco_y(0.36);
        m.somar(manto(corpo, 4, 1, 0.030 * k, |u, v| (mistura(150.0, 210.0, u), y + (v - 0.5) * 0.040 * k)).pintar(Mat::Feltro, self.t.contra).triplanar());
        m.somar(self.botoes(&[(156.0, 0.36), (204.0, 0.36)], 0.015, 0.032, cor::hex(0x6B3B26)));
        m.com(self.botoes(&[(0.0, 0.06), (0.0, 0.27), (0.0, 0.48)], 0.023, 0.003, cor::hex(0x6B3B26))).com(self.bolso(56.0, 0.24, vec2(0.10, 0.08)))
    }

    /// Fujão: cachecol jogado para trás, trouxa nas costas e correia no peito.
    fn fuga(&self) -> Malha {
        let b = self.b;
        let k = b.k;
        let mut m = self.correia(cor::COURO).com(self.cachecol(1.0, &[]));
        let ao_vento = [vec3(0.055, -0.012, 0.115), vec3(0.150, 0.038, 0.040), vec3(0.176, 0.030, -0.075), vec3(0.200, -0.060, -0.185), vec3(0.235, -0.080, -0.300), vec3(0.265, -0.150, -0.400)].map(|q| b.em(Osso::Cabeca) + q * k);
        m.somar(self.ponta(&ao_vento, 0.088 * k, |u| vec3(0.15, 0.4 + 0.8 * (PI * u).sin(), 1.0 - 2.4 * u)));
        if let Some((c, n)) = self.corpo.em_volta(188.0, b.tronco_y(0.80)) {
            let mut d = b.dado(27);
            let pano = destoar(&[VERMELHO, cor::hex(0xD0A03C), cor::hex(0x4F7C94)], &[b.a.roupa_cor, self.t.contra], &mut d);
            let trouxa = trouxa(0.27 * k, pano, b.grao(28, 1.0)).girar_z(-14.0).girar_y(10.0).mover_v(c + n * 0.075 * k);
            let r = Remendo { tam: vec2(0.075, 0.068) * k, giro: 16.0, mat: Mat::Linho, cor: CREME, linha: cor::LINHA, semente: 11 };
            let r = r.em(&Pano::novo(&trouxa), c + vec3(-0.03, -0.12, -0.6) * k, Vec3::Z);
            m.somar(trouxa.com(r).osso(Osso::Peito as u8));
        }
        m
    }

    /// Do contra: suéter do avesso, com costura aparente, etiqueta na nuca e os bolsos da calça para fora.
    fn avesso(&self) -> Malha {
        let (b, corpo) = (self.b, &self.corpo);
        let k = b.k;
        let y0 = b.m.perna + 0.015 * k;
        let mut m = juntar([(55.0, 0.60), (-55.0, 0.60), (180.0, 0.78)].map(|(g, q)| corpo.vestir(self.chuleio(&self.vertical(g, y0, b.tronco_y(q))))));
        for l in [1.0, -1.0] {
            let (ombro, mao) = (b.em(par(l, Osso::BracoE, Osso::BracoD)), b.em(par(l, Osso::MaoE, Osso::MaoD)));
            let d = (mao - ombro).normalize();
            // Por fora e um pouco à frente do braço.
            let fora = (d.cross(Vec3::Z) * -l + Vec3::Z * 0.45).normalize();
            let linha: Vec<(Vec3, Vec3)> = (0..=14).map(|i| ombro.lerp(mao, 0.04 + 0.80 * i as f32 / 14.0)).filter_map(|p| self.mangas.tocar(p + fora * 0.4, -fora)).collect();
            m.somar(self.mangas.vestir(self.chuleio(&linha)));
            let p = vec3(l * b.f.barriga.x * 0.84, b.m.perna - 0.004, 0.030) * vec3(k, 1.0, k);
            let bolso = [p + vec3(-l * 0.03, 0.03, 0.0) * k, p + vec3(l * 0.030, -0.020, 0.004) * k, p + vec3(l * 0.036, -0.100, 0.010) * k];
            m.somar(mecha(&bolso, |_| vec3(l, 0.2, 0.1), 0.100 * k, 0.036 * k, 7, 5).pintar(Mat::Feltro, CREME).osso(Osso::Quadril as u8));
        }
        if let Some((p, n)) = corpo.em_volta(172.0, b.tronco_y(0.86)) {
            let etiqueta = fita(&[vec3(0.0, 0.034, -0.004), vec3(0.0, 0.0, 0.008), vec3(0.0, -0.052, 0.018)].map(|q| q * k), |_, _| Vec3::Z, |_| (0.085 * k, 0.007 * k), 4, 3).pintar(Mat::Papel, cor::hex(0xF1EBDD));
            let pontos = [-1.0, 1.0].map(|x| pontinho(vec3(x * 0.030, 0.030, 0.004) * k, vec3(x * 0.030, 0.006, 0.010) * k, Vec3::Z, 0.0058 * k).cor(VERMELHO));
            m.somar(pousar(etiqueta.com(juntar(pontos)).girar_z(-7.0), (p + n * 0.014 * k, n), Vec3::Y).osso(Osso::Peito as u8));
        }
        m.com(self.cinto(0.14, 0.046, cor::COURO))
    }
    /// Emenda saltada com pontos de chuleio por cima.
    fn chuleio(&self, linha: &[(Vec3, Vec3)]) -> Malha {
        let k = self.b.k;
        let (p, n): (Vec<Vec3>, Vec<Vec3>) = linha.iter().copied().unzip();
        let emenda = fita(&p, |u, _| na_linha(&n, u), |_| (0.028 * k, 0.040 * k), 5, 8).pintar(Mat::Trico, self.t.tronco.1 * 1.12);
        let eixo = (p[p.len() - 1] - p[0]).normalize_or(Vec3::Y);
        let quantos = (comprimento(&p) / (0.048 * k)).round().max(2.0);
        let ponto = |i: usize| {
            let u = (i as f32 + 0.5) / quantos;
            let n = na_linha(&n, u).normalize_or(Vec3::Z);
            let (c, lado) = (na_linha(&p, u) + n * 0.020 * k, n.cross(eixo) * 0.024 * k);
            pontinho(c - lado - n * 0.012 * k + eixo * 0.009 * k, c + lado - n * 0.012 * k - eixo * 0.009 * k, n, 0.0072 * k)
        };
        emenda.com(juntar((0..quantos as usize).map(ponto)).cor(self.t.contra))
    }

    fn listras(&self) -> [Vec3; 2] {
        let clara = self.t.contra.element_sum() > 1.1;
        [self.t.contra, if clara { self.b.a.gorro_cor * 0.85 } else { CREME }]
    }
    /// Rolo de tricô no pescoço, com as pontas soltas. Cada ponta é dada por (x, altura no tronco).
    fn cachecol(&self, gordo: f32, pontas: &[&[(f32, f32)]]) -> Malha {
        let b = self.b;
        let k = b.k;
        let p = b.em(Osso::Cabeca);
        let volta = |raio: f32, y: f32, torto: f32| {
            let l: Vec<Vec3> = (0..=24).map(|i| 180.0 + 15.0 * (i % 24) as f32).map(|a| p + rumo(a) * vec3(raio, 0.0, raio * 0.94) * k + Vec3::Y * (y + 0.010 * (a + torto).to_radians().sin()) * k).collect();
            let bojo = move |u: f32| 1.0 + 0.10 * (TAU * 3.0 * u + torto).sin();
            fita(&l, |_, q| vec3(q.x, 0.03, q.z), |u| (0.078 * gordo * k * bojo(u), 0.058 * gordo * k * bojo(u)), 7, 20)
        };
        let mut m = volta(0.112, -0.012, 40.0);
        if gordo > 1.2 {
            m.somar(volta(0.140, -0.066, 190.0));
        }
        let mut m = listrar(m, 0.080 * k, self.listras()).osso(Osso::Peito as u8);
        for (i, pts) in pontas.iter().enumerate() {
            let l: Vec<Vec3> = pts.iter().map(|&(x, q)| vec3(x * k, b.tronco_y(q), 0.05 * k)).collect();
            // Abaixo da barra o pano cai reto, sem seguir a perna.
            let l = self.corpo.afastar(curva(&l, 14), 0.022 * k * (1.0 + i as f32));
            let frente = l.iter().map(|q| q.z).fold(0.0, f32::max);
            let l: Vec<Vec3> = l.iter().map(|q| if q.y < b.m.perna { vec3(q.x, q.y, q.z.max(frente * 0.93)) } else { *q }).collect();
            m.somar(self.ponta(&l, 0.092 * k, |_| vec3(0.25, 0.1, 1.0)));
        }
        m
    }
    /// Ponta solta do cachecol, com franja, no osso `Cachecol`.
    fn ponta(&self, l: &[Vec3], larg: f32, fora: impl Fn(f32) -> Vec3) -> Malha {
        let k = self.b.k;
        let c = curva(l, 30);
        let pano = fita(&c, |u, _| fora(u), |u| (larg * (0.72 + 0.28 * degrau(0.0, 0.3, u)), larg * 0.36), 6, 12);
        let mut m = listrar(pano, 0.080 * k, self.listras());
        let (fim, d) = (c[29], (c[29] - c[26]).normalize());
        let lado = d.cross(fora(1.0)).normalize_or(Vec3::X);
        m.somar(juntar((0..5).map(|i| i as f32 / 2.0 - 1.0).map(|x| {
            let a = fim + lado * x * larg * 0.40 - d * 0.008;
            tubo(&[a, a + (d + lado * x * 0.25) * 0.045 * k], |u| larg * 0.095 * (1.0 - 0.5 * u), 4, Ponta::Plana)
        }))
        .pintar(Mat::Corda, self.t.contra));
        m.osso(Osso::Cachecol as u8)
    }
}

/// Rolo na ponta de um tubo de pano: `p` é o começo, `eixo` aponta para o lado do corpo.
fn punho(p: Vec3, eixo: Vec3, r: f32, alto: f32, gordo: f32) -> Malha {
    let perfil = [vec2(r * 0.88, 0.0), vec2(r + gordo, alto * 0.14), vec2(r + gordo * 0.9, alto * 0.82), vec2(r * 0.92, alto)];
    torno(&perfil, 10, 100.0).girar(Quat::from_rotation_arc(Vec3::Y, eixo)).mover_v(p)
}

/// Listras atravessadas de tricô, da largura `passo`.
fn listrar(m: Malha, passo: f32, cores: [Vec3; 2]) -> Malha {
    m.mat(Mat::Trico).cada(|v| v.cor = cores[(v.uv.x / passo) as usize % 2])
}
