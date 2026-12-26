//! Por onde dá para andar: grade de meio passo e busca A*, que prefere a terra batida e corta em linha reta.
use crate::mapa::{MARGEM, Mapa, corpo};
use crate::obra::{Lugar, Moldes, Tipo};
use glam::{IVec2, Vec2, ivec2, vec2};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

const N: i32 = 128;
const PASSO: f32 = 0.5;
const ORIGEM: f32 = -(N as f32) * PASSO * 0.5;
/// Custo de uma célula: na terra batida e no mato. A diferença é o quanto se anda mais ligeiro no caminho.
const BATIDA: i32 = 10;
const MATO: i32 = 12;
/// Mais perto que isto não compensa procurar caminho.
const PERTO: f32 = 5.0;

#[derive(Clone, Debug)]
pub struct Grade {
    livre: Vec<bool>,
    batida: Vec<bool>,
}

impl Default for Grade {
    fn default() -> Self {
        Grade { livre: vec![true; (N * N) as usize], batida: vec![false; (N * N) as usize] }
    }
}

fn celula(p: Vec2) -> IVec2 {
    ((p - ORIGEM) / PASSO).floor().as_ivec2()
}
fn centro(c: IVec2) -> Vec2 {
    (c.as_vec2() + 0.5) * PASSO + ORIGEM
}

impl Grade {
    pub fn nova(mapa: &Mapa, lugares: &[Lugar], moldes: &Moldes) -> Self {
        // Círculos fechados: o que as construções ocupam, menos a folga do corpo do gnomo.
        let mut c: Vec<(Vec2, f32)> = vec![];
        for l in lugares.iter().filter(|l| l.tipo != Tipo::Ponte) {
            c.extend(moldes.de(l.tipo).pegada.iter().map(|q| (l.no_mundo(vec2(q.x, q.y)), q.z + 0.12)));
        }
        c.extend(mapa.arvores.iter().map(|a| (a.p, 2.4 * a.escala)));
        c.extend(mapa.assentos().iter().map(|a| (a.0, 0.45)));
        c.extend(mapa.enfeites.iter().filter(|e| corpo(e.nome) > 0.0).map(|e| (e.p, corpo(e.nome) * e.escala)));
        let ponte = lugares.iter().find(|l| l.tipo == Tipo::Ponte).map_or(vec2(17.2, -4.4), |l| l.p);
        let livre = (0..N * N)
            .map(|k| {
                let p = centro(ivec2(k % N, k / N));
                let na_ponte = (p.y - ponte.y).abs() < 0.45 && (p.x - ponte.x).abs() < 3.4;
                p.length() < 31.0 && (na_ponte || mapa.dist_riacho(p) > MARGEM + 0.35) && (na_ponte || c.iter().all(|(o, r)| o.distance_squared(p) > r * r))
            })
            .collect();
        Grade { livre, batida: Self::terra(mapa) }
    }

    /// O pincel passou: muda onde o chão é de terra, e nada mais.
    pub fn repintar(&mut self, mapa: &Mapa) {
        self.batida = Self::terra(mapa);
    }

    /// Onde o chão é de terra batida: trilha, pátio e o que o jogador abriu.
    fn terra(mapa: &Mapa) -> Vec<bool> {
        let mut v = vec![false; (N * N) as usize];
        let mut marca = |p: Vec2, r: f32| {
            let n = (r / PASSO).ceil() as i32;
            for y in -n..=n {
                for x in -n..=n {
                    let c = celula(p) + ivec2(x, y);
                    if c.x >= 0 && c.y >= 0 && c.x < N && c.y < N && centro(c).distance(p) < r {
                        v[(c.y * N + c.x) as usize] = true;
                    }
                }
            }
        };
        for t in &mapa.trilhas {
            for w in t.windows(2) {
                let n = (w[0].distance(w[1]) / 0.3).ceil().max(1.0) as i32;
                (0..=n).for_each(|k| marca(w[0].lerp(w[1], k as f32 / n as f32), 0.7));
            }
        }
        mapa.batidos.iter().for_each(|c| marca(vec2(c.x, c.y), c.z + 0.5));
        for k in 0..N * N {
            if let Some(caminho) = mapa.pintado(centro(ivec2(k % N, k / N))) {
                v[k as usize] = caminho;
            }
        }
        v
    }

    fn vale(&self, c: IVec2) -> bool {
        c.x >= 0 && c.y >= 0 && c.x < N && c.y < N && self.livre[(c.y * N + c.x) as usize]
    }
    /// Aqui o chão é de terra batida? Nela se anda mais ligeiro.
    pub fn no_caminho(&self, p: Vec2) -> bool {
        let c = celula(p);
        c.x >= 0 && c.y >= 0 && c.x < N && c.y < N && self.batida[(c.y * N + c.x) as usize]
    }
    /// Quanto custa ir de `a` a `b` em linha reta, na conta da busca.
    fn peso(&self, a: Vec2, b: Vec2) -> f32 {
        let n = (a.distance(b) / (PASSO * 0.5)).ceil().max(1.0) as i32;
        let soma: i32 = (0..n).map(|k| if self.no_caminho(a.lerp(b, (k as f32 + 0.5) / n as f32)) { BATIDA } else { MATO }).sum();
        a.distance(b) / PASSO * soma as f32 / n as f32
    }
    pub fn aberto(&self, p: Vec2) -> bool {
        self.vale(celula(p))
    }
    /// O ponto livre mais perto, procurando em anéis.
    pub fn perto(&self, p: Vec2) -> Vec2 {
        let c = celula(p);
        if self.vale(c) {
            return p;
        }
        for r in 1..24 {
            let anel = (-r..=r).flat_map(|i| [ivec2(i, -r), ivec2(i, r), ivec2(-r, i), ivec2(r, i)]);
            if let Some(q) = anel.map(|d| c + d).filter(|q| self.vale(*q)).map(centro).min_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p))) {
                return q;
            }
        }
        Vec2::ZERO
    }
    /// Dá para ir de `a` a `b` em linha reta?
    fn reta(&self, a: Vec2, b: Vec2) -> bool {
        let n = (a.distance(b) / (PASSO * 0.5)).ceil().max(1.0) as i32;
        (0..=n).all(|k| self.aberto(a.lerp(b, k as f32 / n as f32)))
    }

    /// Pontos a seguir de `a` até `b`, sem incluir `a`. O fim pode ficar dentro de um lugar fechado
    /// (posto, cama): o último trecho é em linha reta.
    pub fn rota(&self, a: Vec2, b: Vec2) -> Vec<Vec2> {
        let (ini, fim) = (self.perto(a), self.perto(b));
        let direto = self.reta(ini, fim);
        let mut pts = if direto && ini.distance(fim) < PERTO { vec![fim] } else { self.busca(ini, fim, direto) };
        if ini != a {
            pts.insert(0, ini);
        }
        if fim != b {
            pts.push(b);
        }
        pts
    }

    /// `direto`: em linha reta também dá, então o caminho só vale se for mais ligeiro.
    fn busca(&self, a: Vec2, b: Vec2, direto: bool) -> Vec<Vec2> {
        let (ca, cb) = (celula(a), celula(b));
        let i = |c: IVec2| (c.y * N + c.x) as usize;
        let falta = |c: IVec2| {
            let d = (c - cb).abs();
            10 * d.max_element() + 4 * d.min_element()
        };
        let mut custo = vec![i32::MAX; (N * N) as usize];
        let mut veio = vec![IVec2::MAX; (N * N) as usize];
        let mut fila = BinaryHeap::from([(Reverse(falta(ca)), ca.x, ca.y)]);
        custo[i(ca)] = 0;
        while let Some((_, x, y)) = fila.pop() {
            let c = ivec2(x, y);
            if c == cb {
                break;
            }
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let q = c + ivec2(dx, dy);
                    // Na diagonal os dois lados precisam estar livres: ninguém raspa a quina.
                    if q == c || !self.vale(q) || !self.vale(ivec2(q.x, c.y)) || !self.vale(ivec2(c.x, q.y)) {
                        continue;
                    }
                    let anda = if self.batida[i(q)] { BATIDA } else { MATO };
                    let g = custo[i(c)] + if dx != 0 && dy != 0 { anda * 14 / 10 } else { anda };
                    if g < custo[i(q)] {
                        custo[i(q)] = g;
                        veio[i(q)] = c;
                        fila.push((Reverse(g + falta(q)), q.x, q.y));
                    }
                }
            }
        }
        // Ilhado: vai em linha reta em vez de travar.
        if custo[i(cb)] == i32::MAX || (direto && self.peso(a, b) <= custo[i(cb)] as f32 * 1.02) {
            return vec![b];
        }
        let mut l = vec![(b, custo[i(cb)])];
        let mut c = cb;
        while c != ca {
            c = veio[i(c)];
            l.push((centro(c), custo[i(c)]));
        }
        l.reverse();
        let (l, gasto): (Vec<Vec2>, Vec<i32>) = l.into_iter().unzip();
        // Estica a corda: pula todo ponto que dá para cortar em linha reta sem sair da terra batida à toa.
        let (mut r, mut k) = (vec![], 0);
        while k + 1 < l.len() {
            let mut j = (k + 28).min(l.len() - 1);
            while j > k + 1 && !(self.reta(l[k], l[j]) && self.peso(l[k], l[j]) <= (gasto[j] - gasto[k]) as f32 * 1.03) {
                j -= 1;
            }
            r.push(l[j]);
            k = j;
        }
        r
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::mapa::{COMECO, LADOS};

    fn grade() -> (Mapa, Grade) {
        let (mapa, moldes) = (Mapa::novo(3), Moldes::de_teste());
        let lugares: Vec<Lugar> = COMECO.iter().enumerate().map(|(k, &(t, x, z, g))| Lugar::novo(k as u32, t, vec2(x, z), g)).collect();
        let g = Grade::nova(&mapa, &lugares, &moldes);
        (mapa, g)
    }

    #[test]
    fn chega_em_todo_lado_sem_pisar_na_agua() {
        let (mapa, g) = grade();
        for (nome, p) in LADOS {
            let r = g.rota(p, vec2(6.0, -4.6));
            let (mut a, mut anda) = (p, 0.0);
            for q in r {
                for k in 0..=20 {
                    let m = a.lerp(q, k as f32 / 20.0);
                    let ponte = (m.y + 4.4).abs() < 0.8 && (m.x - 17.2).abs() < 3.6;
                    assert!(ponte || mapa.dist_riacho(m) > MARGEM * 0.8, "{nome}: molhou o pé em {m}");
                }
                anda += a.distance(q);
                a = q;
            }
            assert!(a.distance(vec2(6.0, -4.6)) < 0.01, "{nome} não chegou");
            assert!(anda < p.distance(a) * 1.8, "{nome} deu volta demais: {anda}");
        }
    }

    #[test]
    fn rota_desvia_da_casa() {
        let (_, g) = grade();
        let casa = vec2(-7.6, -7.0);
        let r = g.rota(casa + vec2(-5.0, 0.0), casa + vec2(5.0, 0.0));
        assert!(r.len() >= 2, "atravessou a bota: {r:?}");
    }
}
