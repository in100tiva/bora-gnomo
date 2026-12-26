//! Lugar certo rende mais: o que cada construção ganha ou perde por estar onde está.
use crate::mundo::Mundo;
use crate::obra::{Lugar, Tipo};
use glam::Vec2;

/// Uma razão, com o quanto: fração da produção, ou ânimo por noite quando é casa.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Bonus {
    pub nome: &'static str,
    pub quanto: f32,
}
const fn b(nome: &'static str, quanto: f32) -> Bonus {
    Bonus { nome, quanto }
}

/// Até onde a umidade do riacho chega, do meio da água.
const UMIDO: f32 = 6.5;
/// Daqui para fora a copa das árvores faz sombra.
const COPA: f32 = 15.0;
/// O fogo resseca o que está mais perto que isto dele.
const CALOR: f32 = 7.5;
/// Quantos enfeites diferentes contam para uma casa, e o que cada um dá.
const ENFEITES: usize = 4;
const POR_ENFEITE: f32 = 0.25;

/// Um lugar do tipo `t` em `p`, de verdade ou só imaginado. `fora` são os vizinhos que não contam; `mais` conta como se já estivesse de pé.
#[derive(Clone, Copy)]
struct Ali<'a> {
    t: Tipo,
    p: Vec2,
    fora: [Option<u32>; 2],
    mais: Option<&'a Lugar>,
}

impl Mundo {
    /// As outras construções de pé, com o vão entre a parede delas e a deste lugar.
    fn vizinhos<'a>(&'a self, q: Ali<'a>) -> impl Iterator<Item = (&'a Lugar, f32)> {
        self.lugares.iter().filter(move |l| !q.fora.contains(&Some(l.id)) && l.obra >= 1.0).chain(q.mais).map(move |l| (l, l.p.distance(q.p) - l.tipo.raio() - q.t.raio()))
    }

    /// Tem alguma coisa por cima que segura sol e neve? Diz o quê.
    fn sombra(&self, q: Ali) -> Option<&'static str> {
        let perto = |serve: fn(&Lugar) -> bool, vao: f32| self.vizinhos(q).any(|(l, d)| serve(l) && d < vao);
        if q.p.length() > COPA {
            Some("Sombra da mata")
        } else if perto(|l| l.tipo == Tipo::Sombrinha, 1.3) {
            Some("Debaixo da sombrinha")
        } else if perto(|l| l.tipo == Tipo::Bota || (l.tipo == Tipo::Predio && l.nivel > 0), 1.5) {
            Some("Sombra de casa alta")
        } else {
            None
        }
    }

    /// Tudo o que um lugar do tipo `t` ganha e perde em `p`. `menos` é ele mesmo, quando já existe.
    pub fn bonus(&self, t: Tipo, p: Vec2, menos: Option<u32>) -> Vec<Bonus> {
        self.ganha(Ali { t, p, fora: [menos, None], mais: None })
    }

    /// Quem ganha ou perde com uma coisa do tipo `t` posta em `p`, e quanto. `menos` é ela mesma, quando só muda de lugar.
    pub fn quem_ganha(&self, t: Tipo, p: Vec2, menos: Option<u32>) -> Vec<(u32, f32)> {
        let nova = Lugar::novo(u32::MAX, t, p, 0.0);
        let soma = |l: &Lugar, mais| self.ganha(Ali { t: l.tipo, p: l.p, fora: [Some(l.id), menos], mais }).iter().map(|b| b.quanto).sum::<f32>();
        // Mais longe que isto, nada do que está aqui se mede de parede a parede.
        let perto = |l: &&Lugar| Some(l.id) != menos && l.obra >= 1.0 && l.p.distance(p) < 14.0;
        self.lugares.iter().filter(perto).map(|l| (l.id, soma(l, Some(&nova)) - soma(l, None))).filter(|x| x.1.abs() > 0.01).collect()
    }

    fn ganha(&self, q: Ali) -> Vec<Bonus> {
        let (t, p, mut v) = (q.t, q.p, vec![]);
        let umido = self.mapa.dist_riacho(p) < UMIDO;
        let barulho = |vao: f32| self.vizinhos(q).find(|(l, d)| matches!(l.tipo, Tipo::Lenheiro | Tipo::Sineta | Tipo::Moinho) && *d < vao).map(|x| x.0.tipo);
        match t {
            Tipo::Canteiro => {
                if umido {
                    v.push(b("Beira do riacho", 0.25));
                } else if self.vizinhos(q).any(|(l, d)| l.tipo == Tipo::Pires && d < 1.8) {
                    v.push(b("Pires d'água perto", 0.15));
                }
                v.extend(self.sombra(q).map(|nome| b(nome, 0.20)));
                if p.length() < CALOR {
                    v.push(b("Calor da fogueira", -0.15));
                }
            }
            Tipo::Lenheiro if p.length() > COPA => v.push(b("Beira da mata", 0.25)),
            Tipo::Toca if umido => v.push(b("Barranco do riacho", 0.20)),
            Tipo::Pedra if barulho(5.0).is_none() => v.push(b("Longe do barulho", 0.20)),
            Tipo::Estilingue | Tipo::Catapulta | Tipo::Moinho if self.no_alto(p) => v.push(b("No alto", 0.20)),
            _ if t.casa() => {
                // Cinco cercas valem uma: o que alegra é a variedade.
                let mut tipos: Vec<Tipo> = self.vizinhos(q).filter(|(l, d)| l.tipo.enfeite() && *d < 3.0).map(|x| x.0.tipo).collect();
                tipos.sort_by_key(|t| *t as usize);
                tipos.dedup();
                if !tipos.is_empty() {
                    v.push(b("Enfeite por perto", POR_ENFEITE * tipos.len().min(ENFEITES) as f32));
                }
                match barulho(2.5) {
                    Some(Tipo::Lenheiro) => v.push(b("Barulho do lenheiro", -0.5)),
                    Some(Tipo::Sineta) => v.push(b("Barulho da sineta", -0.5)),
                    Some(_) => v.push(b("Barulho do moinho", -0.5)),
                    None => {}
                }
            }
            _ => {}
        }
        v
    }

    /// Guarda em cada lugar o que ele ganha onde está agora.
    pub(crate) fn refazer_bonus(&mut self) {
        for k in 0..self.lugares.len() {
            let l = &self.lugares[k];
            let (t, p, id) = (l.tipo, l.p, Some(l.id));
            let bonus = self.bonus(t, p, id).iter().map(|b| b.quanto).sum();
            // A lata de terceiro nível traz a própria sombrinha: segura a neve, e só.
            let coberto = t == Tipo::Canteiro && (l.nivel >= 2 || self.sombra(Ali { t, p, fora: [id, None], mais: None }).is_some());
            (self.lugares[k].bonus, self.lugares[k].coberto) = (bonus, coberto);
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::obra::Moldes;
    use crate::{Fazer, Parte, Posto, rumo};
    use glam::vec2;

    fn nomes(m: &Mundo, t: Tipo, p: Vec2) -> Vec<&'static str> {
        m.bonus(t, p, None).iter().map(|b| b.nome).collect()
    }
    fn por(m: &mut Mundo, t: Tipo, p: Vec2) -> u32 {
        let id = m.proximo;
        m.proximo += 1;
        m.lugares.push(Lugar::novo(id, t, p, 0.0));
        m.refazer_grade();
        id
    }

    #[test]
    fn cada_lugar_tem_o_seu_canto() {
        let mut m = Mundo::novo(3, Moldes::de_teste());
        let meio = vec2(-3.0, 9.0);
        assert!(m.bonus(Tipo::Canteiro, meio, None).is_empty());
        let beira = m.mapa.riacho[52] - vec2(5.0, 0.0);
        assert_eq!(nomes(&m, Tipo::Canteiro, beira)[0], "Beira do riacho");
        assert_eq!(nomes(&m, Tipo::Canteiro, vec2(-16.0, 5.0)), ["Sombra da mata"]);
        assert_eq!(nomes(&m, Tipo::Canteiro, vec2(-1.0, 6.5)), ["Calor da fogueira"]);
        assert_eq!(nomes(&m, Tipo::Lenheiro, vec2(-16.0, 5.0)), ["Beira da mata"]);
        assert_eq!(nomes(&m, Tipo::Pedra, meio), ["Longe do barulho"]);
        assert!(nomes(&m, Tipo::Pedra, vec2(-7.0, 6.0)).is_empty(), "o lenheiro faz barulho ali");
        // Pires e sombrinha fazem no seco o que o riacho e a mata fazem na beira.
        por(&mut m, Tipo::Pires, meio + vec2(4.2, 0.0));
        por(&mut m, Tipo::Sombrinha, meio + vec2(-3.6, 0.0));
        assert_eq!(nomes(&m, Tipo::Canteiro, meio), ["Pires d'água perto", "Debaixo da sombrinha"]);
        // Num morro o moinho pega mais vento.
        assert!(nomes(&m, Tipo::Moinho, vec2(-4.0, 13.0)).is_empty());
        for _ in 0..60 {
            m.pincelar(crate::terreno::Pincel::Subir, vec2(-4.0, 13.0), 0.05);
        }
        assert_eq!(nomes(&m, Tipo::Moinho, vec2(-4.0, 13.0)), ["No alto"]);
    }

    #[test]
    fn casa_gosta_de_enfeite_diferente_e_odeia_barulho() {
        let mut m = Mundo::novo(3, Moldes::de_teste());
        let p = vec2(-3.0, 9.0);
        let soma = |m: &Mundo| m.bonus(Tipo::CasaCogumelo, p, None).iter().map(|b| b.quanto).sum::<f32>();
        assert_eq!(soma(&m), 0.0);
        for (k, t) in [Tipo::Cerca, Tipo::Cerca, Tipo::Cerca, Tipo::Flores, Tipo::Dedal, Tipo::Catavento, Tipo::Bandeirinhas].into_iter().enumerate() {
            por(&mut m, t, p + rumo(k as f32 * 50.0) * 4.0);
        }
        assert_eq!(soma(&m), 1.0, "quatro tipos contam, o resto não");
        por(&mut m, Tipo::Moinho, p + vec2(0.0, -6.0));
        assert_eq!(soma(&m), 0.5);
    }

    /// Predinho de dois andares faz sombra. Tirou o de cima, a lata do lado sente na hora.
    #[test]
    fn a_sombra_vai_embora_com_o_andar() {
        let mut m = Mundo::novo(3, Moldes::de_teste());
        let lata = por(&mut m, Tipo::Canteiro, vec2(-3.0, 9.0));
        let predio = por(&mut m, Tipo::Predio, vec2(1.8, 9.0));
        m.lugares.iter_mut().filter(|l| l.id == predio).for_each(|l| l.nivel = 1);
        m.refazer_bonus();
        assert_eq!(m.lugar(lata).map(|l| (l.coberto, l.bonus)), Some((true, 0.2)));
        assert!(m.desmontar(predio));
        assert_eq!(m.lugar(lata).map(|l| (l.coberto, l.bonus)), Some((false, 0.0)));
    }

    /// O que a tela promete é o que sai do posto depois: o bônus do canto, e os 15% que a mordida tira.
    #[test]
    fn lata_na_beira_do_riacho_rende_mesmo_mais() {
        let colhe = |perto: bool, dano: f32| {
            let mut m = Mundo::novo(3, Moldes::de_teste());
            let p = if perto { m.mapa.riacho[52] - vec2(5.0, 0.0) } else { vec2(-3.0, 9.0) };
            let id = por(&mut m, Tipo::Canteiro, p);
            let ganho = m.lugar(id).map_or(0.0, |l| l.bonus);
            m.lugares.iter_mut().filter(|l| l.id == id).for_each(|l| l.dano = dano);
            (m.parte, m.hora) = (Parte::Servico, 0.0);
            m.gnomos[0].posto = Some(Posto { lugar: id, vaga: 0 });
            (m.gnomos[0].disposicao, m.gnomos[0].folego) = (7.0, 9e9);
            m.mudar(0, Fazer::Trabalhar, f32::MAX);
            let mut t = 0.0;
            while m.gnomos[0].carga.is_none() {
                m.trabalhar(0, 0.01);
                t += 0.01;
            }
            (t, ganho)
        };
        let ((seco, _), (umido, ganho), (mordida, _)) = (colhe(false, 0.0), colhe(true, 0.0), colhe(false, 0.3));
        assert!(ganho >= 0.25 && (seco / umido - 1.0 - ganho).abs() < 0.02, "{seco} s no seco e {umido} s na beira, com {ganho}");
        assert!((seco / mordida - 0.85).abs() < 0.02, "{seco} s inteira e {mordida} s mordida");
    }
}
