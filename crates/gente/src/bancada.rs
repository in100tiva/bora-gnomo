//! Bancada: ferramentas que só os bonecos precisam. Tudo trabalha na pose de repouso, e o que é costurado
//! em cima de um pano herda os ossos dele, para dobrar junto.
use forja::esqueleto::Osso;
use forja::prelude::*;

/// Peça pronta em que se costura outra: diz onde um raio bate, a normal dali e os ossos do lugar.
pub struct Pano {
    m: Malha,
    arv: Arvore,
}

impl Pano {
    pub fn novo(m: &Malha) -> Self {
        Pano { m: m.clone(), arv: Arvore::nova(m) }
    }
    fn tri(&self, t: u32) -> [Vert; 3] {
        [0, 1, 2].map(|k| self.m.v[self.m.i[t as usize * 3 + k] as usize])
    }
    /// Ponto e normal onde a linha que sai de `o` na direção `d` toca o pano.
    pub fn tocar(&self, o: Vec3, d: Vec3) -> Option<(Vec3, Vec3)> {
        let d = d.normalize_or(Vec3::NEG_Z);
        let q = self.arv.acertar(o, d, 4.0)?;
        let [a, b, c] = self.tri(q.tri);
        let n = a.n * (1.0 - q.u - q.v) + b.n * q.u + c.n * q.v;
        Some((o + d * q.t, n.normalize_or(-d)))
    }
    /// O pano visto do eixo Y do corpo: ângulo em graus (0 = frente, 90 = esquerda) e altura.
    pub fn em_volta(&self, graus: f32, y: f32) -> Option<(Vec3, Vec3)> {
        let d = rumo(graus);
        self.tocar(vec3(0.0, y, 0.0) + d * 1.5, -d)
    }
    /// Volta fechada na altura `alt(ângulo)`, com a emenda nas costas.
    pub fn volta(&self, n: usize, alt: impl Fn(f32) -> f32) -> Vec<(Vec3, Vec3)> {
        (0..=n).map(|k| 180.0 + 360.0 * (k % n) as f32 / n as f32).filter_map(|a| self.em_volta(a, alt(a))).collect()
    }
    /// Empurra um caminho para fora do pano até sobrar `folga` u.
    pub fn afastar(&self, caminho: Vec<Vec3>, folga: f32) -> Vec<Vec3> {
        let fora = |p: Vec3| {
            let (r, d) = (vec2(p.x, p.z).length(), vec3(p.x, 0.0, p.z).normalize_or(Vec3::Z));
            let pano = self.tocar(vec3(0.0, p.y, 0.0) + d * 1.5, -d).map_or(0.0, |t| t.0.dot(d));
            d * r.max(pano + folga) + Vec3::Y * p.y
        };
        caminho.into_iter().map(fora).collect()
    }
    /// Prende a peça inteira no ponto do pano mais perto de `p`: ela acompanha sem entortar.
    pub fn pregar(&self, peca: Malha, p: Vec3) -> Malha {
        let (ossos, peso) = self.arv.mais_perto(p, 2.0, |_| true).map_or(([0; 2], 0.0), |(_, t, q)| self.ossos_em(t, q));
        peca.cada(|v| (v.ossos, v.peso) = (ossos, peso))
    }
    /// Dá a cada vértice da peça os ossos do ponto do pano mais perto dele.
    pub fn vestir(&self, peca: Malha) -> Malha {
        peca.cada(|v| {
            if let Some((_, t, q)) = self.arv.mais_perto(v.p, 2.0, |_| true) {
                (v.ossos, v.peso) = self.ossos_em(t, q);
            }
        })
    }
    fn ossos_em(&self, t: u32, q: Vec3) -> ([u8; 2], f32) {
        let v = self.tri(t);
        let (ab, ac, aq) = (v[1].p - v[0].p, v[2].p - v[0].p, q - v[0].p);
        let (d00, d01, d11) = (ab.dot(ab), ab.dot(ac), ac.dot(ac));
        let (d20, d21) = (aq.dot(ab), aq.dot(ac));
        let den = (d00 * d11 - d01 * d01).max(1e-14);
        let (b, c) = ((d11 * d20 - d01 * d21) / den, (d00 * d21 - d01 * d20) / den);
        let mut soma: Vec<(u8, f32)> = vec![];
        for (v, w) in v.iter().zip([1.0 - b - c, b, c]) {
            for (o, w) in [(v.ossos[0], w * (1.0 - v.peso)), (v.ossos[1], w * v.peso)] {
                match soma.iter_mut().find(|s| s.0 == o) {
                    Some(s) => s.1 += w,
                    None => soma.push((o, w)),
                }
            }
        }
        soma.sort_by(|a, b| b.1.total_cmp(&a.1));
        let (a, b) = (soma[0], soma.get(1).copied().unwrap_or(soma[0]));
        ([a.0, b.0], if a.0 == b.0 { 0.0 } else { (b.1 / (a.1 + b.1).max(1e-9)).clamp(0.0, 0.5) })
    }
}

/// A cor da lista que mais destoa das já usadas, com um pouco de sorte no meio.
pub fn destoar(lista: &[Vec3], usadas: &[Vec3], d: &mut Dado) -> Vec3 {
    let olho = |c: Vec3| c.map(f32::sqrt);
    let nota = |c: Vec3, sorte: f32| usadas.iter().map(|u| olho(c).distance(olho(*u))).fold(f32::MAX, f32::min).min(0.45) + sorte;
    let notas: Vec<f32> = lista.iter().map(|c| nota(*c, d.f() * 0.18)).collect();
    let k = (0..lista.len()).max_by(|&a, &b| notas[a].total_cmp(&notas[b])).unwrap_or(0);
    cor::variar(lista[k], d, 0.06)
}

/// Direção no chão: 0 graus = frente do boneco (+Z), 90 = esquerda dele (+X).
pub fn rumo(graus: f32) -> Vec3 {
    let (s, c) = graus.to_radians().sin_cos();
    vec3(s, 0.0, c)
}

/// Assa a sombra de contato, uma parte do corpo de cada vez. Se o braço e a barba em repouso escurecessem o
/// tronco, a mancha viajaria com o pano quando eles saíssem dali: no encontro de partes que se mexem, quem
/// escurece é o AO de tela do jogo.
pub fn assar(m: Malha) -> Malha {
    let parte = |v: &Vert| match v.ossos[usize::from(v.peso > 0.5)] {
        o if o == Osso::Barba as u8 || o == Osso::Cachecol as u8 => 1,
        o if (Osso::BracoE as u8..=Osso::MaoD as u8).contains(&o) => 2,
        _ => 0,
    };
    juntar((0..3).map(|k| {
        let i = m.i.as_chunks::<3>().0.iter().filter(|t| parte(&m.v[t[0] as usize]) == k).flatten().copied().collect();
        Malha { i, ..m.clone() }.compactar().assar_ao(0.35, 0.85, k == 0)
    }))
}

/// Esculpe e enxuga: `alvo` é o máximo de triângulos.
pub fn lapidar(b: &Barro, celula: f32, alvo: usize) -> Malha {
    b.esculpir(celula).simplificar(alvo, 0.006)
}

/// Dedo, chifre ou raiz de barro: tocos em fila, com raio próprio em cada ponto. `funde` é a emenda com o
/// que já existe.
pub fn rolico(c: &mut Barro, pts: &[(Vec3, f32)], funde: f32) {
    for (k, w) in pts.windows(2).enumerate() {
        c.toco(w[0].0, w[1].0, w[0].1, w[1].1).fundir(if k == 0 { funde } else { w[0].1 * 0.1 });
    }
}

/// Põe uma peça feita no plano XY (de frente para +Z) em `p`, olhando para `n`.
pub fn pousar(peca: Malha, (p, n): (Vec3, Vec3), cima: Vec3) -> Malha {
    peca.girar(olhar(n, cima)).mover_v(p)
}

/// Ponto a uma fração `t` (0..1) de uma linha de passos iguais.
pub fn na_linha(l: &[Vec3], t: f32) -> Vec3 {
    let s = t.clamp(0.0, 1.0) * (l.len() - 1) as f32;
    let k = (s as usize).min(l.len() - 2);
    l[k].lerp(l[k + 1], s - k as f32)
}

/// Linha do meio de um tubo de pano (gorro, meia), com um quadro (frente, esquerda) em cada ponto, sem torcer.
pub struct Eixo {
    pub p: Vec<Vec3>,
    frente: Vec<Vec3>,
}

impl Eixo {
    pub fn novo(pts: &[Vec3], frente: Vec3) -> Self {
        let p = curva(pts, 64);
        let mut f = frente;
        let mut ant = (p[1] - p[0]).normalize();
        let frente = (0..p.len())
            .map(|k| {
                let t = (p[(k + 1).min(p.len() - 1)] - p[k.saturating_sub(1)]).normalize_or(ant);
                f = Quat::from_rotation_arc(ant, t) * f;
                f = (f - t * f.dot(t)).normalize();
                ant = t;
                f
            })
            .collect();
        Eixo { p, frente }
    }
    /// Ponto, frente e esquerda na fração `s` do comprimento.
    pub fn em(&self, s: f32) -> (Vec3, Vec3, Vec3) {
        let t = self.rumo(s);
        let f = na_linha(&self.frente, s);
        let f = (f - t * f.dot(t)).normalize_or(Vec3::Z);
        (na_linha(&self.p, s), f, t.cross(f))
    }
    pub fn rumo(&self, s: f32) -> Vec3 {
        (na_linha(&self.p, s + 0.02) - na_linha(&self.p, s - 0.02)).normalize_or(Vec3::Y)
    }
    /// Fração do comprimento mais perto de um ponto.
    pub fn perto(&self, q: Vec3) -> f32 {
        let k = (0..self.p.len()).min_by(|&a, &b| self.p[a].distance(q).total_cmp(&self.p[b].distance(q))).unwrap_or(0);
        k as f32 / (self.p.len() - 1) as f32
    }
}

/// Dobra de pano mole num tubo: o de cima escorrega para dentro do de baixo, então a altura volta um pouco e a
/// volta estreita. Cada dobra tem lugar, fundura e o lado em que o pano mais sobra; `l` é o tamanho dela.
/// Devolve a altura e a largura já dobradas.
pub fn dobrar_pano(dobras: &[[f32; 3]], l: f32, ang: f32, v: f32) -> (f32, f32) {
    let (mut s, mut largo) = (v, 1.0);
    for &[onde, fundura, lado] in dobras {
        // A dobra corre um pouco inclinada, como ruga de verdade.
        let x = (v - onde) / l - 0.47 * (ang - lado + 50.0).to_radians().sin();
        let k = fundura * (0.42 + 0.58 * (0.5 + 0.5 * (ang - lado).to_radians().cos()));
        s -= 1.9 * l * k * x * (-x * x).exp();
        largo *= 1.0 + k * (0.085 * (-(x + 0.9) * (x + 0.9)).exp() - 0.10 * (-(x - 0.8) * (x - 0.8)).exp());
    }
    (s, largo)
}

/// Junta às fileiras de um tubo as que cada dobra precisa para sair redonda.
pub fn fileiras_das_dobras(mut nos: Vec<f32>, dobras: &[[f32; 3]], l: f32) -> Vec<f32> {
    for d in dobras {
        nos.retain(|x| (x - d[0]).abs() > 1.73 * l);
        nos.extend([-1.56, -1.02, -0.51, 0.0, 0.51, 1.02, 1.53].map(|x| d[0] + x * l));
    }
    nos.sort_by(f32::total_cmp);
    nos
}

/// Ponto e normal de um pano dado por fórmula: `em(graus, altura)`.
pub fn pele(em: impl Fn(f32, f32) -> Vec3, ang: f32, v: f32) -> (Vec3, Vec3) {
    let a = em(ang + 3.0, v) - em(ang - 3.0, v);
    let s = em(ang, v + 0.02) - em(ang, v - 0.02);
    (em(ang, v), a.cross(s).normalize_or(rumo(ang)))
}

/// Ossos do pano na fração `s` do comprimento; `corrente` diz onde cada osso começa. Como `esqueleto::prender`,
/// mas medido ao longo do pano: a ponta que cai continua sendo da ponta, mesmo pendurada mais baixo que a base.
pub fn ossos_na_linha(s: f32, corrente: &[(Osso, f32)], macio: f32) -> ([u8; 2], f32) {
    let k = (1..corrente.len()).min_by(|&a, &b| (s - corrente[a].1).abs().total_cmp(&(s - corrente[b].1).abs())).unwrap_or(0);
    let (antes, depois) = (corrente[k - 1].0 as u8, corrente[k].0 as u8);
    let x = (s - corrente[k].1) / macio;
    if x < 0.0 { ([antes, depois], (0.5 + 0.5 * x).max(0.0)) } else { ([depois, antes], (0.5 - 0.5 * x).max(0.0)) }
}

/// Fita grossa ao longo de um caminho; se ele termina onde começou, ela fecha. `fora(t, p)` diz para onde
/// olha o lado chato; `corte(t)` devolve largura e espessura. O veio (U) acompanha o comprimento.
pub fn fita(caminho: &[Vec3], fora: impl Fn(f32, Vec3) -> Vec3, corte: impl Fn(f32) -> (f32, f32), lados: usize, passos: usize) -> Malha {
    let l = reamostrar(caminho, 60);
    let fecha = l[0].distance(l[59]) < 1e-4;
    let em = |t: f32| na_linha(&l, if fecha { t.rem_euclid(1.0) } else { t });
    superficie(passos, lados, |u, v| {
        let p = em(u);
        let eixo = (em(u + 0.03) - em(u - 0.03)).normalize_or(Vec3::Y);
        let n = fora(u, p);
        let n = (n - eixo * n.dot(eixo)).normalize_or(eixo.any_orthonormal_vector());
        let (larg, esp) = corte(u);
        let (s, c) = (v * TAU).sin_cos();
        p + eixo.cross(n) * (c * larg * 0.5) + n * (s * esp * 0.5)
    })
}

/// Mecha de lã: nasce cheia, engorda no meio e termina em ponta redonda.
pub fn mecha(pts: &[Vec3], fora: impl Fn(Vec3) -> Vec3, larg: f32, esp: f32, lados: usize, passos: usize) -> Malha {
    let cheia = |t: f32| (0.70 + 0.30 * degrau(0.0, 0.35, t)) * (1.0 - t.powf(3.2)).max(0.0).powf(0.62) + 0.01;
    fita(&curva(pts, 40), |_, p| fora(p), |t| (larg * cheia(t), esp * cheia(t)), lados, passos).mat(Mat::Barba)
}

/// Pano grosso assentado sobre outro. `onde(u, v)` dá o ângulo em volta do corpo e a altura; a beirada
/// mergulha no pano de baixo, e assim a espessura aparece sem sobrar fresta.
pub fn manto(pano: &Pano, nu: usize, nv: usize, esp: f32, onde: impl Fn(f32, f32) -> (f32, f32)) -> Malha {
    let miolo = |t: f32, n: usize| ((t * (n + 2) as f32 - 1.0) / n as f32).clamp(0.0, 1.0);
    let beira = |t: f32, n: usize| (t.min(1.0 - t) * (n + 2) as f32).clamp(0.0, 1.0);
    let m = superficie(nu + 2, nv + 2, |u, v| {
        let (ang, y) = onde(miolo(u, nu), miolo(v, nv));
        let (p, n) = pano.em_volta(ang, y).unwrap_or((rumo(ang) * 0.1 + Vec3::Y * y, rumo(ang)));
        p + n * esp * (1.4 * beira(u, nu).min(beira(v, nv)) - 0.4)
    });
    pano.vestir(m.normais(75.0))
}

/// Ponto de linha grossa, barato: as pontas entram no pano. 18 triângulos.
pub fn pontinho(a: Vec3, b: Vec3, n: Vec3, r: f32) -> Malha {
    let alto = n * r * 0.55;
    tubo(&[a - n * r, a.lerp(b, 0.22) + alto, a.lerp(b, 0.78) + alto, b - n * r], |_| r, 3, Ponta::Aberta).mat(Mat::Corda)
}

/// Pespunte sobre uma linha de pontos com normal. `ponto` é o comprimento de cada um e `vao` o espaço entre eles.
pub fn pespunte(linha: &[(Vec3, Vec3)], ponto: f32, vao: f32, r: f32, c: Vec3) -> Malha {
    let mut ac = vec![0.0f32];
    for w in linha.windows(2) {
        ac.push(ac[ac.len() - 1] + w[0].0.distance(w[1].0));
    }
    let total = ac[ac.len() - 1];
    let em = |s: f32| {
        let k = ac.partition_point(|&a| a <= s).clamp(1, linha.len() - 1);
        let t = ((s - ac[k - 1]) / (ac[k] - ac[k - 1]).max(1e-6)).clamp(0.0, 1.0);
        (linha[k - 1].0.lerp(linha[k].0, t), linha[k - 1].1.lerp(linha[k].1, t).normalize_or(Vec3::Y))
    };
    let n = (total / (ponto + vao)).round().max(1.0);
    let passo = total / n;
    let meio = passo * 0.5 * ponto / (ponto + vao);
    juntar((0..n as usize).map(|k| {
        let s = (k as f32 + 0.5) * passo;
        let ((a, _), (_, nn), (b, _)) = (em(s - meio), em(s), em(s + meio));
        pontinho(a, b, nn, r)
    }))
    .cor(c)
}

/// Remendo costurado por cima do pano. A mão vem de `o` na direção `d`; `giro` em graus.
pub struct Remendo {
    pub tam: Vec2,
    pub giro: f32,
    pub mat: Mat,
    pub cor: Vec3,
    pub linha: Vec3,
    pub semente: u64,
}

impl Remendo {
    pub fn em(&self, pano: &Pano, o: Vec3, d: Vec3) -> Malha {
        let Some((c, n)) = pano.tocar(o, d) else { return Malha::nova() };
        let q = olhar(n, Vec3::Y) * Quat::from_rotation_z(self.giro.to_radians());
        let mut dado = Dado::novo(self.semente);
        let torto = [dado.mm(0.10), dado.mm(0.10), dado.mm(0.10)];
        let esp = self.tam.min_element() * 0.07;
        // Quadrado de cantos moles e lados tortos, colado no pano ponto a ponto.
        let plano = |x: f32, y: f32| {
            let canto = 1.0 - 0.13 * x * x * y * y;
            vec2(x * (canto + torto[0] * y), y * (canto + torto[1] * x) + torto[2] * x * x) * self.tam * 0.5
        };
        let colado = |x: f32, y: f32, alto: f32| {
            let p = plano(x, y);
            let (p, n) = pano.tocar(c + q * p.extend(0.12), q * Vec3::NEG_Z).unwrap_or((c + q * p.extend(0.0), n));
            (p + n * alto, n)
        };
        const N: usize = 4;
        let trapo = superficie(N + 2, N + 2, |u, v| {
            // A primeira e a última carreira descem até o pano: é a espessura do remendo.
            let lin = |t: f32| ((t * (N + 2) as f32 - 1.0) / N as f32 * 2.0 - 1.0).clamp(-1.0, 1.0);
            let k = ((u.min(1.0 - u)).min(v.min(1.0 - v)) * (N + 2) as f32).clamp(0.0, 1.0);
            colado(lin(u) * (1.04 - 0.04 * k), lin(v) * (1.04 - 0.04 * k), esp * (2.0 * k - 1.0)).0
        })
        .normais(75.0)
        .pintar(self.mat, self.cor);
        let r = (self.tam.min_element() * 0.055).clamp(0.0055, 0.03);
        let pontos = juntar((0..8).map(|k| {
            let t = [-0.5, 0.5][k % 2] + dado.mm(0.12);
            let (a, b) = match k / 2 {
                0 => (vec2(t, 0.70), vec2(t, 1.26)),
                1 => (vec2(0.70, t), vec2(1.26, t)),
                2 => (vec2(t, -0.70), vec2(t, -1.26)),
                _ => (vec2(-0.70, t), vec2(-1.26, t)),
            };
            let desvio = dado.mm(0.10);
            let ((a, na), (b, _)) = (colado(a.x, a.y, esp), colado(b.x + desvio, b.y - desvio, 0.0));
            pontinho(a, b, na, r)
        }))
        .cor(self.linha);
        pano.vestir(trapo.com(pontos))
    }
}
