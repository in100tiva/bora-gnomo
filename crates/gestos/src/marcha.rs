//! Quem anda. Os pés mandam: no apoio, o pé recua na mesma velocidade em que o corpo avança, então não
//! escorrega no chão. O pé esquerdo pousa no quadro 1 e o direito, meia volta depois.
use crate::corpo::{Jeito, Pe, base, em, pe};
use crate::ritmo::{Instante, lombada, sobe};
use forja::esqueleto::Osso::{Peito, Quadril, Raiz};
use glam::{Vec3, vec2, vec3};
use std::f32::consts::{PI, TAU};

/// Chão andado em uma volta (dois passos), em u. A passada é a maior que a perninha deles alcança: na
/// pressa da vila (uns 1,9 u/s) a volta ainda dura cinco quadros, e dá para ver o passo.
pub const ANDAR: f32 = 0.80;
pub const CORRER: f32 = 1.20;
pub const CARREGAR: f32 = 0.64;
pub const FURTIVO: f32 = 0.80;

struct Passada {
    passo: f32,
    /// Parte da volta que cada pé passa no chão.
    apoio: f32,
    /// Onde o calcanhar pousa, à frente do quadril.
    frente: f32,
    /// Quanto o pé sobe no ar.
    alto: f32,
    /// Graus da ponta erguida ao pousar e do calcanhar erguido ao sair.
    pousa: f32,
    sai: f32,
    /// Quanto o pé se demora no meio do voo: 0 = passa direto, 1 = para.
    demora: f32,
}

impl Passada {
    /// O pé no ponto `u` da passada; 0 é quando o calcanhar pousa.
    fn pe(&self, u: f32) -> Pe {
        let u = u.rem_euclid(1.0);
        let fim = self.frente - self.passo * self.apoio;
        if u < self.apoio {
            let k = u / self.apoio;
            pe(0.0, 0.0, self.frente - self.passo * u).ponta(-self.pousa * (1.0 - k / 0.2).max(0.0) + self.sai * sobe(k, 0.6, 1.0))
        } else {
            let k = (u - self.apoio) / (1.0 - self.apoio);
            let k = k + self.demora * (TAU * k).sin() / TAU;
            let anda = sobe(k, 0.0, 1.0);
            pe(0.0, self.alto * (PI * k.powf(0.8)).sin(), fim + (self.frente - fim) * anda).ponta(self.sai - (self.sai + self.pousa) * anda)
        }
    }
    /// A passada deste corpo, com `n` curtas no lugar de uma comprida. No chão, a perna alcança sempre o
    /// mesmo tanto: a curta (criança) faz o resto no ar, aos pulinhos, e a comprida fica mais plantada.
    fn no_corpo(mut self, n: f32, c: &Instante) -> Passada {
        let largo = 1.0 / (n * c.perna);
        let apoio = (self.apoio / largo).min(0.62);
        self.frente *= largo * apoio / self.apoio;
        self.passo *= largo;
        self.apoio = apoio;
        self.alto *= (1.0 - 0.4 * c.a.cansaco) / n.sqrt();
        self
    }
    fn pes(&self, u: f32) -> [Pe; 2] {
        [self.pe(u), self.pe(u + 0.5)]
    }
    /// Quanto o corpo sobe enquanto nenhum pé está no chão.
    fn pulo(&self, u: f32) -> Vec3 {
        let voo = (0.5 - self.apoio).max(1e-3);
        Vec3::Y * 0.25 * voo * lombada(u.rem_euclid(0.5), 0.5 - voo, 0.5)
    }
}

/// Velho dá o dobro de passos, com metade do tamanho.
fn miudo(c: &Instante) -> f32 {
    if c.a.velho > 0.5 { 2.0 } else { 1.0 }
}
/// Cosseno de uma volta.
fn vai(u: f32) -> f32 {
    (TAU * u).cos()
}

/// Bamboleio de pato: a barriga chega primeiro, o corpo inteiro tomba sobre o pé de apoio e os braços
/// abrem para equilibrar.
pub fn andar(c: &Instante) -> Jeito {
    let n = miudo(c);
    let u = (c.q - 1.0) / c.fim * n;
    // +1 quando o corpo está sobre o pé esquerdo, com o esquerdo à frente e no alto da passada.
    let (lado, frente, alto) = (vai(u - 0.25), vai(u), vai(2.0 * (u - 0.29)));
    // Braço solto, em pêndulo no ombro e longe da barriga.
    let braco = -vai(u - 0.06) * (1.0 - 0.5 * c.a.cansaco);
    let mao = |b: f32| {
        let (sen, cos) = (6.0 + 42.0 * b).to_radians().sin_cos();
        em(Peito, 0.355, 0.096 - 0.36 * cos, 0.36 * sen).cotovelo(0.3, -0.2, -1.0)
    };
    let p = Passada { passo: ANDAR, apoio: 0.48, frente: 0.165, alto: 0.10, pousa: 28.0, sai: 54.0, demora: 0.0 }.no_corpo(n, c);
    let mut j = Jeito {
        raiz: p.pulo(u),
        quadril: vec3(0.055 * lado, -0.030 + 0.026 * alto, 0.02),
        quadril_g: vec3(-9.0, -14.0 * frente, -14.0 * lado),
        barriga: vec3(-9.0, 4.0 * frente, -3.0 * lado),
        peito: vec3(8.0, 20.0 * frente, 1.0 * lado),
        cabeca: vec3(2.0 - 5.0 * alto, 6.0 * frente, -9.0 * lado),
        mao: [mao(braco), mao(-braco)],
        pe: p.pes(u),
        gorro: vec3(-2.0, 0.0, 5.0 * vai(u - 0.40)),
        ponta: vec3(-6.0 + 9.0 * vai(2.0 * (u - 0.42)), 0.0, 14.0 * vai(u - 0.42)),
        barba: 4.0 * vai(2.0 * u),
        ..base()
    };
    if c.a.velho > 0.5 {
        // Mão nas cadeiras, e a outra mal balança.
        let (l, balanco) = if c.canhoto() { (1, 0.4 * braco) } else { (0, -0.4 * braco) };
        j.mao[l] = em(Quadril, 0.07, 0.09, -0.16).cotovelo(1.0, 0.2, -0.6);
        j.mao[1 - l] = mao(balanco);
    }
    j
}

/// Pânico: braços para o alto se debatendo, boca aberta, corpo jogado para a frente das pernas.
pub fn correr(c: &Instante) -> Jeito {
    let n = miudo(c);
    let u = (c.q - 1.0) / c.fim * n;
    let (lado, frente, voa) = (vai(u - 0.2), vai(u), vai(2.0 * (u - 0.43)));
    let mao = |b: f32| em(Peito, 0.29 + 0.06 * b, 0.43 + 0.05 * b, 0.02 + 0.15 * b).cotovelo(1.0, -0.2, 0.1);
    let braco = -vai(u - 0.05);
    let p = Passada { passo: CORRER, apoio: 0.28, frente: 0.14, alto: 0.13, pousa: 8.0, sai: 60.0, demora: 0.0 }.no_corpo(n, c);
    Jeito {
        raiz: p.pulo(u),
        quadril: vec3(0.016 * lado, -0.036 + 0.016 * voa, 0.0),
        quadril_g: vec3(15.0, -15.0 * frente, -5.0 * lado),
        barriga: vec3(4.0, 4.0 * frente, 0.0),
        peito: vec3(4.0, 20.0 * frente, 3.0 * lado),
        cabeca: vec3(-6.0 - 5.0 * voa, 10.0 * frente, 6.0 * lado),
        pescoco: vec3(0.0, 0.0, 0.03),
        ombros: 0.03,
        mao: [mao(braco), mao(-braco)],
        pe: p.pes(u),
        gorro: vec3(-8.0, 0.0, 0.0),
        ponta: vec3(-20.0 - 8.0 * vai(2.0 * (u - 0.1)), 0.0, 8.0 * lado),
        barba: 18.0,
        boca: vec2(1.0, 0.95 + 0.15 * voa),
        testa: vec2(0.02, -12.0),
        ..base()
    }
}

/// Carga abraçada no peito (de 0,5 u, pelo meio): corpo jogado para trás, passo curto e a cara de lado,
/// para ver o caminho.
pub fn carregar(c: &Instante) -> Jeito {
    let n = miudo(c);
    let u = (c.q - 1.0) / c.fim * n;
    let (lado, frente, alto) = (vai(u - 0.31), vai(u), vai(2.0 * (u - 0.34)));
    let abraco = em(Peito, 0.23, -0.14 + 0.010 * alto, 0.31).cotovelo(1.0, -0.5, 0.0);
    let p = Passada { passo: CARREGAR, apoio: 0.53, frente: 0.165, alto: 0.065, pousa: 16.0, sai: 42.0, demora: 0.0 }.no_corpo(n, c);
    let j = Jeito {
        raiz: p.pulo(u),
        quadril: vec3(0.042 * lado, -0.052 + 0.016 * alto, 0.06),
        quadril_g: vec3(-17.0, -7.0 * frente, -9.0 * lado),
        barriga: vec3(-8.0, 0.0, 1.0 * lado),
        peito: vec3(-5.0, 6.0 * frente, 2.0 * lado),
        cabeca: vec3(6.0 - 3.0 * alto, 20.0, 20.0 - 4.0 * lado),
        pescoco: vec3(-0.03, 0.0, 0.0),
        ombros: 0.012,
        mao: [abraco; 2],
        pe: p.pes(u),
        carga: Some(vec3(0.0, 0.03, 0.09)),
        gorro: vec3(-3.0, 0.0, 0.0),
        ponta: vec3(-6.0 + 4.0 * vai(2.0 * (u - 0.44)), 0.0, 7.0 * vai(u - 0.45)),
        boca: vec2(0.7, 0.12),
        testa: vec2(0.0, 10.0),
        ..base()
    };
    if c.canhoto() { j.espelho() } else { j }
}

/// Quanto a escada desce debaixo dele em uma volta, em u.
pub const DEGRAUS: f32 = 0.449;

/// Escada de mão: o pé de um lado sobe junto com a mão do outro, dois degraus de cada vez, de joelho aberto
/// e nariz para cima.
pub fn escalar(c: &Instante) -> Jeito {
    let u = c.q / c.fim;
    // Preso ao degrau, o membro desce com ele de 1 a 0; solto, volta por fora.
    let membro = |u: f32| {
        let u = u.rem_euclid(1.0) * 2.0;
        if u < 1.0 { (1.0 - u, 0.0) } else { (sobe(u, 1.0, 2.0), lombada(u, 1.0, 2.0)) }
    };
    let mao = |u: f32| {
        let (y, fora) = membro(u);
        em(Raiz, 0.13, 0.68 + 0.5 * DEGRAUS * y, 0.215 - 0.06 * fora).cotovelo(1.0, -0.7, -0.2)
    };
    let pe = |u: f32| {
        let (y, fora) = membro(u);
        pe(0.02, 0.5 * DEGRAUS * y / c.perna, (0.10 - 0.05 * fora) / c.perna).abre(34.0).ponta(10.0 * y)
    };
    // +1 enquanto o corpo se puxa pela mão esquerda.
    let lado = vai(u - 0.25);
    Jeito {
        quadril: vec3(0.035 * lado, 0.012 * vai(2.0 * u), 0.015),
        quadril_g: vec3(4.0, 0.0, -9.0 * lado),
        barriga: vec3(-4.0, 0.0, 4.0 * lado),
        peito: vec3(2.0, -10.0 * lado, 5.0 * lado),
        cabeca: vec3(-20.0, 0.0, -6.0 * lado),
        ombros: 0.025,
        mao: [mao(u), mao(u + 0.5)],
        pe: [pe(u + 0.5), pe(u)],
        ponta: vec3(-10.0, 0.0, 12.0 * vai(u - 0.45)),
        boca: vec2(0.7, 0.10),
        testa: vec2(0.0, 8.0),
        ..base()
    }
}

/// Ladrão de desenho animado: na ponta dos pés, joelho lá em cima, patinhas na frente do peito. De
/// vez em quando espia por cima do ombro.
pub fn furtivo(c: &Instante) -> Jeito {
    // Aqui ninguém pula: perna curta também dobra os passos.
    let n = if c.perna < 0.8 { 2.0 } else { miudo(c) };
    let u = (c.q - 1.0) / c.fim * n;
    let (lado, frente) = (vai(u - 0.31), vai(u));
    // Um joelho de cada vez: +1 com o esquerdo no alto.
    let joelho = lombada((u + 0.02).rem_euclid(1.0), 0.6, 1.0) - lombada((u + 0.52).rem_euclid(1.0), 0.6, 1.0);
    let mao = |b: f32| em(Peito, 0.15, 0.07 + 0.075 * b, 0.27 - 0.02 * b).cotovelo(0.9, -0.6, 0.2);
    let p = Passada { passo: FURTIVO, apoio: 0.52, frente: 0.18, alto: 0.17, pousa: -30.0, sai: 54.0, demora: 0.9 }.no_corpo(n, c);
    let olha = if c.vez(3) { lombada(c.q, 2.0, 10.0).sqrt() } else { 0.0 };
    let mut pes = p.pes(u);
    for p in &mut pes {
        // No alto o pé vem para a frente: coxa deitada, canela pendurada.
        p.p.z += 0.65 * p.p.y;
        p.ponta = p.ponta.max(16.0);
    }
    Jeito {
        raiz: p.pulo(u),
        quadril: vec3(0.034 * lado, -0.030 + 0.035 * joelho.abs(), -0.01),
        quadril_g: vec3(14.0, -8.0 * frente, -12.0 * lado),
        barriga: vec3(10.0, 10.0 * olha, 0.0),
        peito: vec3(12.0, 6.0 * frente + 25.0 * olha, 3.0 * lado),
        cabeca: vec3(4.0 - 4.0 * joelho.abs(), 22.0 * lado * (1.0 - olha) + 105.0 * olha, 5.0 * lado),
        pescoco: vec3(0.0, -0.02, 0.05),
        ombros: 0.035,
        mao: [mao(-joelho), mao(joelho)],
        pe: pes,
        ponta: vec3(-10.0 - 6.0 * joelho.abs(), 0.0, 8.0 * vai(u - 0.45)),
        boca: vec2(0.8, 0.05),
        testa: vec2(0.0, 16.0),
        ..base()
    }
}
