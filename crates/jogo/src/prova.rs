//! O jogo sem janela, para conferir: tira foto da vila em qualquer hora, mede o quadro e joga sozinho
//! mexendo no mouse de verdade.
use crate::acervo::{Acervo, Progresso};
use crate::camera::{INICIO, Olhar, Orbita};
use crate::{figuras, guarda, icone, sistema};
use crate::janela::{self, Passeio};
use crate::jogo::{Fase, Jogo, montar, texturas};
use crate::mao::{Botao, Mao, Objeto, Previa};
use crate::titulo::ABERTURA;
use crate::vila::Vila;
use glam::{Vec2, Vec3, vec2, vec3};
use motor::gpu::Alvo as Quadro;
use motor::{Cena, Gpu, Id, Motor, Reserva, salvar_png};
use painel::{Alvo, Folha, Opcoes, Pedido};
use simula::{Ato, Evento, Fazer, Gnomo, Meia, Motivo, Mundo, Parte, Praga, Tempo, Tipo, Trama, robo::Robo};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant};
use winit::keyboard::KeyCode;

mod novas;

/// Lê `--nome valor`.
struct Args<'a>(&'a [String]);
impl Args<'_> {
    fn tem(&self, n: &str) -> bool {
        self.0.iter().any(|a| a == n)
    }
    fn texto(&self, n: &str) -> Option<&str> {
        self.0.iter().position(|a| a == n).and_then(|k| self.0.get(k + 1)).map(String::as_str)
    }
    fn num(&self, n: &str, padrao: f32) -> f32 {
        self.texto(n).and_then(|t| t.parse().ok()).unwrap_or(padrao)
    }
    fn tamanho(&self) -> (u32, u32) {
        self.texto("--tam").and_then(|t| t.split_once('x')).and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))).unwrap_or((1280, 720))
    }
}

const DT: f32 = 1.0 / 60.0;
const FORMATO: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// `None` se a linha de comando não pede prova nenhuma.
pub fn rodar(args: &[String]) -> Option<Result<(), String>> {
    let a = Args(args);
    if a.tem("--foto") {
        Some(foto(&a))
    } else if a.tem("--robo") {
        Some(robo(&a))
    } else if a.tem("--janela") {
        let (dia, hora) = (a.num("--dia", 8.0) as u32, a.num("--hora", 12.0));
        Some(janela::rodar(Some(Passeio::novo(a.num("--janela", 60.0), move |moldes| {
            let mut m = Mundo::novo(7, moldes);
            let _ = adiantar(&mut m, dia, hora);
            m
        }))))
    } else {
        None
    }
}

/// O jogador automático leva a vila até um dia e uma hora do relógio (depois da meia-noite, 24 em diante).
fn adiantar(m: &mut Mundo, dia: u32, hora: f32) -> Result<(), String> {
    let mut r = Robo::novo(1.0, false);
    while m.dia < dia || (m.dia == dia && m.relogio() < hora) {
        m.passar(1.0 / 30.0);
        r.passo(m, 1.0 / 30.0);
        m.eventos.clear();
    }
    if m.dia > dia { Err(format!("o dia {dia} não chega às {hora} h")) } else { Ok(()) }
}

/// Quem está agora numa situação que vale foto, pelo nome dela.
fn achar(m: &Mundo, nome: &str) -> Option<u32> {
    let posto = |g: &Gnomo| g.posto.and_then(|p| m.lugar(p.lugar)).map(|l| l.tipo);
    let dentro = |g: &Gnomo, t: Tipo| matches!(g.fazer, Fazer::Esconder(l) if m.lugar(l).is_some_and(|l| l.tipo == t));
    let todos = |f: &dyn Fn(&Gnomo) -> bool| m.gnomos.iter().filter(|g| f(g)).map(|g| g.id).collect::<Vec<_>>();
    let (v, n) = match nome {
        "soneca_alta" => (todos(&|g| g.fazer == Fazer::Cochilar && g.alto > 1.0), 1),
        "soneca_banquinho" => (todos(&|g| g.fazer == Fazer::Cochilar && posto(g) == Some(Tipo::Banquinho) && g.alto > 0.0), 1),
        "soneca_rede" => (todos(&|g| g.fazer == Fazer::Cochilar && g.cama.is_some()), 1),
        "banquinho" => (todos(&|g| g.fazer == Fazer::Trabalhar && posto(g) == Some(Tipo::Banquinho)), 1),
        "colheita" => (todos(&|g| g.fazer == Fazer::Trabalhar && posto(g) == Some(Tipo::Canteiro) && g.posto.is_some_and(|p| p.vaga == 1)), 1),
        "janta" => (todos(&|g| g.fazer == Fazer::Comer && m.sentado(g)), 3),
        "prosa" => (todos(&|g| matches!(g.fazer, Fazer::Conversar(_)) && m.sentado(g)), 1),
        "entrega" => (todos(&|g| matches!(g.fazer, Fazer::Descarregar(_))), 1),
        "entregas" => (todos(&|g| matches!(g.fazer, Fazer::Descarregar(_))), 2),
        "cesto" => (todos(&|g| matches!(g.fazer, Fazer::Descarregar(l) if m.lugar(l).is_some_and(|l| l.tipo == Tipo::Cesto))), 1),
        "herdeiro" => (todos(&|g| g.gorro_de.is_some() && matches!(g.fazer, Fazer::Trabalhar | Fazer::Andar(_))), 1),
        "obra" => (todos(&|g| matches!(g.fazer, Fazer::Construir(_))), 1),
        "obras" => (todos(&|g| matches!(g.fazer, Fazer::Construir(_))), 3),
        "costura" => (todos(&|g| m.costurando(g) && g.t > 3.0), 1),
        "barril" => (todos(&|g| dentro(g, Tipo::Barril)), 1),
        "deitado" => (todos(&|g| dentro(g, Tipo::BarrilDeitado)), 1),
        // Prestes a pular para cima do banco ou do posto.
        "senta" => (todos(&|g| matches!(g.fazer, Fazer::Andar(Motivo::Mesa | Motivo::Fogueira)) && m.mapa.assentos().iter().any(|a| a.0.distance(g.p) < 1.1)), 1),
        "sobe" => (todos(&|g| g.fazer == Fazer::Andar(Motivo::Posto) && g.posto.and_then(|p| m.lugar(p.lugar)).is_some_and(|l| l.tipo == Tipo::Mirante && l.p.distance(g.p) < 2.6)), 1),
        "vigia" => (todos(&|g| g.fazer == Fazer::Vigiar && g.alto > 1.0), 1),
        // Não devem aparecer nunca: anda e não chega, dorme em casa de dia.
        "travado" => (todos(&|g| matches!(g.fazer, Fazer::Andar(_)) && g.t > 60.0), 1),
        "de_dia" => (todos(&|g| m.parte == Parte::Servico && matches!(g.fazer, Fazer::Dormir(_))), 1),
        "danca" => {
            let l = m.ladroes.iter().find(|l| l.meia == Meia::Chule && l.fazer == Trama::Aprontar)?;
            return m.gnomos.iter().filter(|g| g.visivel()).min_by(|a, b| a.p.distance_squared(l.p).total_cmp(&b.p.distance_squared(l.p))).map(|g| g.id);
        }
        // O resto é o nome do que ele faz, com a mania na frente se ela importar: `Fingir`, `Medroso.Esconder`.
        _ => (todos(&|g| format!("{:?}.{:?}", g.jeito, g.fazer).contains(nome)), 1),
    };
    v.first().filter(|_| v.len() >= n).copied()
}

fn foto(a: &Args) -> Result<(), String> {
    let t0 = Instant::now();
    let (gpu, _) = Gpu::abrir(|_| None)?;
    println!("placa: {} ({:.2?})", gpu.nome(), t0.elapsed());
    let t = Instant::now();
    let tex = texturas();
    println!("texturas em {:.2?}", t.elapsed());
    let t = Instant::now();
    let mut reserva = Reserva::default();
    let acervo = Acervo::abrir(&guarda::pasta().join("acervo"), &mut reserva, &Progresso::default());
    println!(
        "modelos em {:.2?}: {} mil triângulos, {:.0} MB",
        t.elapsed(),
        reserva.ni / 3000,
        (reserva.nv * 36 + reserva.ni * 4) as f32 / 1048576.0
    );

    let (w, h) = a.tamanho();
    let t = Instant::now();
    let mut mt = Motor::novo(gpu, reserva, &tex, FORMATO, w, h, a.num("--escala", 1.0));
    println!("motor em {:.2?}", t.elapsed());

    let t = Instant::now();
    let mut mundo = Mundo::novo(a.num("--semente", 7.0) as u64, acervo.moldes());
    adiantar(&mut mundo, a.num("--dia", 1.0) as u32, a.num("--hora", 8.0))?;
    // Segue jogando até a situação acontecer pela `--vez`.
    let mut achado = None;
    if let Some(nome) = a.texto("--acha") {
        let (mut r, mut vez, fim) = (Robo::novo(1.0, false), a.num("--vez", 1.0) as u32, mundo.dia + 8);
        while vez > 0 {
            let antes = achado.is_some();
            mundo.passar(1.0 / 30.0);
            r.passo(&mut mundo, 1.0 / 30.0);
            mundo.eventos.clear();
            achado = achar(&mundo, nome);
            vez -= u32::from(achado.is_some() && !antes);
            if mundo.dia > fim {
                return Err(format!("nada de {nome} em oito dias"));
            }
        }
        println!("{nome}: dia {}, {:.2} h, gnomo {achado:?}", mundo.dia, mundo.relogio());
    }
    println!("simulação em {:.2?}", t.elapsed());
    if a.tem("--lista") {
        mundo.lugares.iter().for_each(|l| println!("{:?} em {:.1} {:.1}, giro {:.0}", l.tipo, l.p.x, l.p.y, l.giro));
        mundo.gnomos.iter().for_each(|g| println!("{} {} {:?} {:?} em {:.1} {:.1}, giro {:.0}", g.id, g.nome, g.jeito, g.fazer, g.p.x, g.p.y, g.giro));
    }
    // Volta as obras do jogador ao meio do serviço, para ver andaime e parede subindo.
    if let Some(feito) = a.texto("--obra").and_then(|t| t.parse().ok()) {
        mundo.lugares.iter_mut().skip(simula::mapa::COMECO.len()).for_each(|l| l.obra = feito);
    }
    let obra = |nome: &str| serde_json::from_str::<Tipo>(&format!("\"{nome}\"")).map_err(|_| format!("não conheço a obra {nome}"));
    // Obras prontas e acesas no pasto limpo, em fila, para retrato: `--poe Moinho` ou, com o nível e a tinta, `--poe CasaCogumelo:3:5,Predio:2`.
    let fila: Vec<&str> = a.texto("--poe").into_iter().flat_map(|t| t.split(',')).collect();
    for (k, q) in fila.iter().enumerate() {
        let v: Vec<&str> = q.split(':').collect();
        let (t, n) = (obra(v[0])?, |k: usize, padrao: u8| v.get(k).and_then(|t| t.parse().ok()).unwrap_or(padrao));
        mundo.estoque = [99; 5];
        // Ergue um lampião, que já está liberado no primeiro dia, e troca pelo que foi pedido.
        let p = vec2(a.num("--x", 0.0) + a.num("--passo", 4.2) * (k as f32 - (fila.len() - 1) as f32 * 0.5), a.num("--z", 9.6));
        if fila.len() > 1 {
            // Em fila, nada do que nasceu no pasto fica na frente.
            mundo.mapa.enfeites.retain(|e| (e.p.x - p.x).abs() > 3.5 || e.p.y < p.y - 2.5);
        }
        let id = mundo.construir(Tipo::Lampiao, p, a.num("--vira", 0.0))?;
        mundo.lugares.iter_mut().filter(|l| l.id == id).for_each(|l| {
            (l.tipo, l.obra, l.aceso, l.nivel, l.dano, l.remendo) = (t, 1.0, true, n(1, 1).max(1) - 1, a.num("--dano", 0.0), a.tem("--remendo"));
            l.cara.cores = [n(2, 0), n(3, n(2, 0)), n(4, n(2, 0))];
            l.cara.adornos = if a.tem("--enfeita") { u8::MAX } else { 0 };
        });
    }
    // O céu do dia no lugar do que a semente mandou: `--tempo chuva` ou `--tempo neve`, já com o chão molhado ou branco.
    if let Some(t) = a.texto("--tempo") {
        let neva = t == "neve";
        (mundo.tempo, mundo.cai) = (if neva { Tempo::Neve } else { Tempo::Chuva }, 1.0);
        (mundo.molhado, mundo.neve) = if neva { (0.0, 1.0) } else { (1.0, 0.0) };
        mundo.lugares.iter_mut().for_each(|l| l.neve = mundo.neve);
    }
    // Insetos em fila perto de `--x --z`: `--praga formiga`.
    if let Some(nome) = a.texto("--praga") {
        let q = Praga::TODAS.into_iter().find(|q| format!("{q:?}").eq_ignore_ascii_case(nome)).ok_or("não conheço essa praga")?;
        mundo.soltar_praga(q, 2);
        for (k, i) in mundo.insetos.iter_mut().enumerate() {
            i.p = vec2(a.num("--x", 0.0) - 1.3 * k as f32, a.num("--z", 9.6));
        }
    }
    // Um morador no pasto, já na pose: `--gnomo 107 --posa Empacar`.
    if let Some(pose) = a.texto("--posa") {
        let ler = |t: String| serde_json::from_str(&t);
        let fazer = ler(format!("\"{pose}\"")).or_else(|_| ler(format!("{{\"{pose}\":0}}"))).map_err(|e| e.to_string())?;
        let (id, p) = (a.num("--gnomo", 100.0) as u32, vec2(a.num("--x", 0.0), a.num("--z", 9.6)));
        let g = mundo.gnomos.iter_mut().find(|g| g.id == id).ok_or("este gnomo não existe")?;
        (g.fazer, g.t, g.ate, g.p, g.alto, g.posto, g.giro) = (fazer, 0.0, f32::MAX, p, 0.0, None, a.num("--vira", 0.0));
    }
    // Um ladrão no lugar pedido, à vista: `--ladrao chule --x 2 --z 9`.
    if let (Some(meia), true) = (a.texto("--ladrao"), a.tem("--x")) {
        let meia = Meia::TODAS.into_iter().find(|m| format!("{m:?}").eq_ignore_ascii_case(meia)).ok_or("não conheço essa meia")?;
        mundo.ladroes.push(simula::Ladrao {
            id: 9000,
            meia,
            p: vec2(a.num("--x", 0.0), a.num("--z", 9.6)),
            alto: 0.0,
            giro: a.num("--vira", 0.0),
            vel: 0.0,
            v: Vec3::ZERO,
            fazer: if a.tem("--anda") { Trama::Chegar } else { Trama::Aprontar },
            t: 0.0,
            rota: vec![],
            saque: None,
            coragem: 9.0,
            visto: 1.0,
            lado: 0,
            alvo: None,
            apagou: 0,
            refem: None,
            percebido: true,
            foi: false,
            estaca: None,
            molhado: 0.0,
        });
        // Já no chão, com a vila a caminho: `--segundos` diz em que parte do castigo sai a foto.
        if a.tem("--pego") {
            mundo.ladroes.last_mut().into_iter().for_each(|l| l.coragem = 0.5);
            mundo.cutucar_ladrao(9000);
        }
    }
    let t = Instant::now();
    let mut vila = Vila::nova(mundo, &mut mt, &acervo);
    println!("vila montada em {:.2?}", t.elapsed());
    vila.atores.esperar(&mut mt, &vila.mundo);
    println!("moradores prontos em {:.2?}", t.elapsed());

    let mut o = Olhar::novo(
        a.num("--x", 0.0),
        a.num("--z", INICIO.alvo.y),
        a.num("--dist", INICIO.dist),
        a.num("--giro", INICIO.giro),
        a.num("--tomba", INICIO.tomba),
    );
    // A câmera acompanha um gnomo, ou o ladrão mais à vista do tipo pedido.
    let escolhido = achado.or_else(|| a.texto("--gnomo").and_then(|t| t.parse().ok()));
    let quem = |m: &Mundo| match (escolhido, a.texto("--ladrao")) {
        (Some(id), _) => m.gnomo(id).map(|g| (g.p, 1.0)),
        (_, Some(meia)) => m.ladroes.iter().filter(|l| format!("{:?}", l.meia).eq_ignore_ascii_case(meia)).max_by(|x, y| x.visto.total_cmp(&y.visto)).map(|l| (l.p, l.visto)),
        _ => None,
    };
    if a.tem("--ladrao") {
        for _ in 0..6000 {
            if quem(&vila.mundo).is_some_and(|(_, visto)| visto > 0.8) {
                break;
            }
            vila.passar(DT, DT, &acervo);
        }
        vila.atores.esperar(&mut mt, &vila.mundo);
    }
    o.alvo = quem(&vila.mundo).map_or(o.alvo, |q| q.0);
    // `--frente 20` olha o gnomo de cara, 20 graus para o lado.
    if let (true, Some(g)) = (a.tem("--frente"), escolhido.and_then(|id| vila.mundo.gnomo(id))) {
        o.giro = g.giro + a.num("--frente", 0.0);
    }
    let mut orb = Orbita::nova(o);
    let mut mao = Mao::nova();
    mao.escolhido = a.texto("--escolhe").and_then(|t| t.parse().ok()).map(Alvo::Gnomo);
    // O que se vê antes do clique: `--previa Predio --x 3 --z 9 --vira 45`.
    if let Some(nome) = a.texto("--previa") {
        let (t, p) = (obra(nome)?, vec2(a.num("--x", 0.0), a.num("--z", 9.6)));
        mao.previa = Some(Previa { o: Objeto::Obra(t), p, giro: a.num("--vira", 0.0), cabe: vila.mundo.cabe(t, p) });
    }
    // O próximo nível do que se pôs por último, como a ficha mostra: `--sonho`.
    vila.cenario.sonho = vila.mundo.lugares.last().filter(|_| a.tem("--sonho")).map(|l| l.id);
    // Uns segundos de verdade para mola, fumaça e poeira assentarem.
    let n = (a.num("--segundos", 2.5) / DT) as u32;
    let t = Instant::now();
    let mut cena = None;
    for _ in 0..n.max(1) {
        vila.passar(if a.tem("--parado") { 0.0 } else { DT }, DT, &acervo);
        if let Some((p, _)) = quem(&vila.mundo) {
            orb.pular(Olhar { alvo: p, ..o });
        }
        orb.degrau = escolhido.and_then(|id| vila.mundo.gnomo(id)).map_or(0.0, |g| g.alto) + a.num("--sobe", 0.0);
        orb.passar(DT, &vila.mundo.mapa, None);
        let cam = orb.camera(a.num("--desfoque", 1.0), vila.t);
        cena = Some(vila.cena(&mut mt, &acervo, cam, orb.agora.giro, DT, true, &mao));
    }
    println!("cena montada em {:.2} ms por quadro", t.elapsed().as_secs_f32() * 1000.0 / n.max(1) as f32);
    let cena = cena.ok_or("sem cena")?;
    println!(
        "corpos {}, luzes {}, partículas {}, ossos {}",
        cena.corpos.len(),
        cena.lampadas.len(),
        cena.particulas.len(),
        cena.ossos.len()
    );
    let px = mt.foto(&cena, a.num("--quadros", 24.0) as u32);
    let c = mt.contagem;
    println!(
        "triângulos {} mil + sombra {} mil, desenhos {}, plantas {}",
        c.triangulos / 1000,
        c.triangulos_sombra / 1000,
        c.desenhos,
        c.plantas
    );
    if a.tem("--medir") {
        medir(&mut mt, &cena, &acervo);
    }
    if let Some(ico) = a.texto("--icone") {
        let g = vila.mundo.gnomo(a.num("--gnomo", 104.0) as u32).ok_or("este gnomo não existe")?;
        let px = figuras::carinha(&mut mt, &vila.atores, g).ok_or("o corpo dele ainda não ficou pronto")?;
        icone::gravar(ico, &px, tela::CELULA as usize).map_err(|e| e.to_string())?;
    }
    let arq = a.texto("--foto").unwrap_or("foto.png");
    salvar_png(Path::new(arq), w, h, &px).map_err(|e| e.to_string())?;
    println!("{arq} ({:.1?} no total)", t0.elapsed());
    Ok(())
}

/// Quanto custa cada passe, o que pesa na cena e quanto se ganha tirando cada parte.
fn medir(mt: &mut Motor, cena: &Cena, a: &Acervo) {
    let alvo = mt.gpu.alvo("medida", mt.w, mt.h, FORMATO);
    let rodar = |mt: &mut Motor, c: &Cena, nome: &str| {
        let mut v: Vec<Vec<(&str, f32)>> = vec![];
        for _ in 0..60 {
            mt.desenhar(c, &alvo.v, |_, _, _| {});
            let _ = mt.gpu.dev.poll(wgpu::PollType::wait_indefinitely());
            v.push(mt.relogio.ms.clone());
        }
        // Outros programas usam a mesma placa: o quarto mais rápido das medidas é o que vale.
        type Medida = Vec<(&'static str, f32)>;
        let quarto = |f: &dyn Fn(&Medida) -> f32| {
            let mut x: Vec<f32> = v.iter().skip(4).map(f).collect();
            x.sort_by(f32::total_cmp);
            x[x.len() / 4]
        };
        let passe = |n: &str| quarto(&|m| m.iter().find(|p| p.0 == n).map_or(0.0, |p| p.1));
        println!(
            "{nome:>12}: total {:5.2} ms | sombra {:.2} ponto {:.2} canto {:.2} luz {:.2} transp {:.2} taa {:.2} foco {:.2} fim {:.2} | {} mil tri",
            quarto(&|m| m.iter().map(|p| p.1).sum()),
            passe("sombra"),
            passe("ponto"),
            passe("canto"),
            passe("luz"),
            passe("transparente"),
            passe("taa"),
            passe("meia") + passe("ladrilho") + passe("borrao"),
            passe("brilho") + passe("fim"),
            mt.contagem.triangulos / 1000
        );
    };
    rodar(mt, cena, "tudo");
    let mut peso: std::collections::HashMap<Id, (u32, u32, usize)> = Default::default();
    for b in &cena.corpos {
        let i = mt.reserva.de(b.malha);
        let esc = b.m.matrix3.x_axis.length();
        let n = mt.versao(&cena.camera, b.m.transform_point3(i.centro), i.raio * esc, esc, &cena.clima);
        let p = peso.entry(b.malha).or_default();
        *p = (p.0 + 1, p.1 + i.lods[n].n / 3, n);
    }
    let mut l: Vec<_> = peso.into_iter().collect();
    l.sort_by_key(|x| std::cmp::Reverse(x.1.1));
    for (id, (copias, tri, n)) in l.iter().take(16) {
        let nome = a.pecas().find(|p| p.id == *id || p.partes.iter().any(|q| q.id == *id)).map_or("(gnomo)", |p| p.nome.as_str());
        let i = mt.reserva.de(*id);
        println!(
            "  {tri:>7} tri em {copias} x {nome} (versão {n} de {:?}, raio {:.1})",
            i.lods.map(|l| l.n / 3),
            i.raio
        );
    }
    let baixos = cena.corpos.iter().filter(|b| mt.reserva.de(b.malha).raio < 6.0).copied().collect();
    rodar(mt, &Cena { corpos: baixos, ..cena.clone() }, "sem árvore");
    rodar(mt, &Cena { corpos: vec![], ..cena.clone() }, "sem peças");
    mt.plantar(vec![], &[]);
    rodar(mt, cena, "sem mato");
    rodar(mt, &Cena { corpos: vec![], ..cena.clone() }, "só chão");
}

/// Um jogador de mentira com mouse de verdade: aponta, clica, segura e arrasta em cima da tela pronta.
struct Jogador {
    j: Jogo,
    alvo: Quadro,
    pasta: PathBuf,
    n: u32,
    /// Só grava as fotos com este pedaço no nome.
    so: Option<String>,
    falhas: Vec<String>,
    /// O ffmpeg que recebe os quadros crus, e o tempo desde o último.
    filme: Option<(std::process::Child, f32)>,
}

impl Jogador {
    fn anda(&mut self, segundos: f32) {
        // Espera longa anda a 30 quadros por segundo: o jogo tem que aguentar, e o robô acaba antes.
        let dt = if segundos > 0.45 { DT * 2.0 } else { DT };
        for _ in 0..(segundos / dt).round().max(1.0) as u32 {
            self.j.quadro(dt, &self.alvo.v);
            // Sem janela ninguém segura o ritmo: sem esperar, os quadros se empilham na memória da placa.
            let _ = self.j.mt.gpu.dev.poll(wgpu::PollType::wait_indefinitely());
            if let Some((ff, t)) = &mut self.filme {
                *t += dt;
                if *t > 0.99 / 30.0 {
                    *t -= 1.0 / 30.0;
                    let px = self.j.mt.gpu.ler_pixels(&self.alvo);
                    if let Some(e) = ff.stdin.as_mut().and_then(|s| s.write_all(&px).err()) {
                        self.falhas.push(format!("filme: {e}"));
                        self.filme = None;
                        return;
                    }
                }
            }
        }
    }
    /// Quanto custa um quadro inteiro, esperando a placa terminar cada um. `mexe` leva a mão antes de cada quadro, de 0 a 1.
    fn medir(&mut self, nome: &str, mexe: impl Fn(&mut Self, f32)) {
        let mut v = vec![];
        for k in 0..240 {
            mexe(self, k as f32 / 239.0);
            let t = Instant::now();
            self.anda(DT);
            v.push(t.elapsed().as_secs_f32() * 1000.0);
        }
        v.sort_by(f32::total_cmp);
        println!("{nome} em {}x{}: meio {:.1} ms, 95% até {:.1} ms, pior {:.1} ms", self.alvo.w, self.alvo.h, v[120], v[228], v[239]);
    }
    /// Começa a filmar em 30 quadros por segundo. Precisa do ffmpeg no caminho do sistema.
    fn filmar(&mut self, arq: &str) -> Result<(), String> {
        let tam = format!("{}x{}", self.alvo.w, self.alvo.h);
        let ff = std::process::Command::new("ffmpeg")
            .args(["-hide_banner", "-loglevel", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgba", "-s", &tam, "-r", "30", "-i", "-", "-pix_fmt", "yuv420p", "-crf", "17", arq])
            .stdin(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| format!("ffmpeg: {e}"))?;
        self.filme = Some((ff, 0.0));
        Ok(())
    }
    /// Deixa modelos e moradores ficarem prontos.
    fn espera(&mut self) {
        while self.j.esperando() {
            self.anda(DT);
            std::thread::sleep(Duration::from_millis(4));
        }
    }
    /// Fotografa a tela como o jogador vê, com a interface.
    fn foto(&mut self, nome: &str) {
        self.n += 1;
        if self.so.as_ref().is_some_and(|s| !nome.contains(s.as_str())) {
            return;
        }
        let px = self.j.mt.gpu.ler_pixels(&self.alvo);
        let arq = self.pasta.join(format!("{:02}_{nome}.png", self.n));
        match salvar_png(&arq, self.alvo.w, self.alvo.h, &px) {
            Ok(()) => println!("{}", arq.display()),
            Err(e) => self.falhas.push(format!("{nome}: {e}")),
        }
    }
    fn confere(&mut self, deu: bool, o_que: &str) {
        println!("{} {o_que}", if deu { "ok   " } else { "FALHA" });
        if !deu {
            self.falhas.push(o_que.into());
        }
    }
    fn vila(&self) -> &Vila {
        self.j.vila.as_ref().expect("a vila já abriu")
    }
    fn mundo(&mut self) -> &mut Mundo {
        &mut self.j.vila.as_mut().expect("a vila já abriu").mundo
    }
    /// Pixel onde um ponto do mundo aparece.
    fn pixel(&self, p: Vec3) -> Vec2 {
        let t = vec2(self.alvo.w as f32, self.alvo.h as f32);
        self.j.orb.camera(0.0, 0.0).na_tela(p, t.x / t.y).map_or(t * 0.5, |(uv, _)| uv * t)
    }
    /// Leva o mouse até um ponto do mundo, sem pular; o alvo pode andar enquanto isso.
    fn leva(&mut self, onde: impl Fn(&Self) -> Vec3, segundos: f32) {
        let de = self.j.e.px;
        let n = (segundos / DT).ceil().max(1.0) as u32;
        for k in 1..=n {
            self.j.e.px = de.lerp(self.pixel(onde(self)), k as f32 / n as f32);
            self.anda(DT);
        }
    }
    fn botao(&mut self, desce: bool) {
        self.j.e.esq = Botao { apertou: desce, soltou: !desce, segura: desce };
        self.anda(DT);
    }
    fn toca(&mut self, onde: impl Fn(&Self) -> Vec3) {
        self.leva(onde, 0.35);
        self.botao(true);
        self.anda(0.05);
        self.botao(false);
    }
    /// Barriga de um gnomo.
    fn gnomo(&self, id: u32) -> Vec3 {
        let v = self.vila();
        v.atores.capsulas.iter().find(|c| c.quem == Alvo::Gnomo(id)).map_or(Vec3::ZERO, |c| (c.a + c.b) * 0.5)
    }
    fn ladrao(&self) -> Option<&simula::Ladrao> {
        self.vila().mundo.ladroes.first()
    }
    fn chao(&self, x: f32, z: f32) -> Vec3 {
        vec3(x, self.vila().mundo.mapa.altura(vec2(x, z)), z)
    }
    fn olhar(&mut self, o: Olhar) {
        self.j.orb.pular(o);
        self.j.mt.cortar();
        self.anda(0.4);
    }
    fn tecla(&mut self, k: KeyCode, espera: f32) {
        self.j.tecla(k);
        self.anda(espera);
    }
}

fn robo(a: &Args) -> Result<(), String> {
    let t0 = Instant::now();
    let (gpu, _) = Gpu::abrir(|_| None)?;
    let (w, h) = a.tamanho();
    let alvo = gpu.alvo("tela", w, h, FORMATO);
    let pasta = PathBuf::from(a.texto("--robo").unwrap_or("robo"));
    std::fs::create_dir_all(&pasta).map_err(|e| e.to_string())?;
    let op = Opcoes { qualidade: a.num("--qualidade", 1.0) as u8, ..Opcoes::default() };
    let mut r = Jogador { j: Jogo::novo(montar(gpu, FORMATO, w, h, &op), op, false, a.tem("--grava")), alvo, pasta, n: 0, so: a.texto("--so").map(str::to_string), falhas: vec![], filme: None };
    r.j.e.px = vec2(w as f32, h as f32) * 0.5;
    r.anda(0.1);
    r.foto("carregando");
    r.espera();
    println!("abriu em {:.2?}", t0.elapsed());
    if let Some(arq) = a.texto("--filme") {
        r.filmar(arq)?;
    }
    // Cada cena roda sozinha, para poder olhar uma sem esperar as outras.
    let cenas = a.texto("--cenas").unwrap_or("titulo,mao,dias,estaca,livro,vila,tempo,insetos,sopa").to_string();
    if cenas.contains("titulo") {
        r.anda(2.0);
        r.foto("titulo");
        r.j.pedir(Pedido::NovaVila);
        r.anda(0.1);
        r.foto("nova_vila");
        r.espera();
        for (k, q) in ABERTURA.iter().enumerate() {
            r.anda(q.dura * 0.6);
            r.foto(&format!("abertura{}", k + 1));
            r.anda(q.dura * 0.4);
        }
        r.anda(0.5);
        r.confere(matches!(r.j.fase, Fase::Vila), "a abertura termina na vila");
    }
    // Mesma semente sempre, para uma foto poder ser comparada com a de ontem.
    let mundo = Mundo::novo(a.num("--semente", 7.0) as u64, r.j.acervo.as_ref().ok_or("sem acervo")?.moldes());
    r.j.trocar(mundo);
    r.j.fase = Fase::Vila;
    r.espera();
    r.olhar(INICIO);
    r.anda(2.0);
    if cenas.contains("mao") {
        r.cena_mao();
    }
    // Os dias só andam para a frente, e o livro fica melhor com muito para contar.
    if cenas.contains("dias") {
        r.cena_dias(a.num("--de", 2.0) as u32, a.num("--ate", 99.0) as u32)?;
    }
    if cenas.contains("estaca") {
        r.cena_estaca()?;
    }
    if cenas.contains("livro") {
        r.cena_livro();
    }
    if cenas.contains("vida") {
        r.cena_vida()?;
    }
    // Estas começam cada uma na sua vila.
    if cenas.contains("vila") {
        r.cena_vila()?;
    }
    if cenas.contains("tempo") {
        r.cena_tempo()?;
    }
    if cenas.contains("insetos") {
        r.cena_insetos()?;
    }
    if cenas.contains("sopa") {
        r.cena_sopa()?;
    }
    // Só com `--grava`, porque joga na pasta `dados` de verdade.
    if a.tem("--grava") {
        r.cena_disco().map_err(|e| e.to_string())?;
    } else {
        println!("disco: só com --grava, que joga na pasta dados e guarda com outro nome a vila que estiver lá");
    }
    if let Some((mut ff, _)) = r.filme.take() {
        // Fechar a entrada avisa o ffmpeg que acabou.
        drop(ff.stdin.take());
        let _ = ff.wait();
    }

    if a.tem("--medir") {
        r.olhar(INICIO);
        r.medir("quadro", |_, _| {});
        println!("passes (ms): {:?}", r.j.mt.relogio.ms);
        // O pincel refaz o chão, o mato e a sombra de contato por onde passa.
        r.tecla(KeyCode::KeyT, 0.3);
        r.tecla(KeyCode::Digit4, 0.2);
        r.leva(|r| r.chao(-6.0, 6.0), 0.2);
        r.botao(true);
        r.medir("com o pincel", |r, k| r.j.e.px = r.pixel(r.chao(-6.0 + 12.0 * k, 6.0)));
        r.botao(false);
    }
    println!("robô terminou em {:.1?}", t0.elapsed());
    if r.falhas.is_empty() { Ok(()) } else { Err(format!("{} falhas: {}", r.falhas.len(), r.falhas.join("; "))) }
}

impl Jogador {
    /// Os primeiros minutos: cutucar, carregar, achar o escondido e construir.
    fn cena_mao(&mut self) {
        let r = self;
        r.foto("comeco");

        // Outro programa toma a frente com o botão apertado: a janela perde o botão sem ele soltar.
        r.leva(|r| r.gnomo(101), 0.35);
        r.botao(true);
        r.j.e.esq = Botao::default();
        r.anda(0.1);
        let n = r.mundo().contas.acordou;
        r.confere(n == 0, "perder a janela com o botão apertado não é clicar");

        r.toca(|r| r.gnomo(101));
        r.anda(0.12);
        r.foto("cutucao");
        r.anda(0.9);
        r.foto("resposta");
        let n = r.mundo().contas.acordou;
        r.confere(n > 0, "um toque acorda o dorminhoco");

        r.leva(|r| r.gnomo(104), 0.4);
        r.botao(true);
        r.anda(0.3);
        let lata = r.mundo().lugares.iter().find(|l| l.tipo == Tipo::Canteiro).map_or(Vec2::ZERO, |l| l.p);
        let acima = move |r: &Jogador| r.chao(lata.x, lata.y) + Vec3::Y * 2.2;
        r.leva(acima, 0.6);
        r.foto("pendurado");
        r.anda(0.4);
        r.anda(0.4);
        r.foto("pendurado_quieto");
        // De perto, com ele ainda na mão.
        r.olhar(Olhar::novo(lata.x, lata.y, 8.5, 14.0, -8.0));
        r.leva(acima, 0.4);
        r.anda(0.7);
        r.foto("mao_perto");
        r.olhar(INICIO);
        r.leva(acima, 0.4);
        // Soltar com a mão ainda andando é arremessar.
        r.anda(0.7);
        r.botao(false);
        r.anda(1.2);
        r.foto("no_posto");
        let p = r.mundo().gnomo(104).and_then(|g| g.posto).is_some();
        r.confere(p, "o fujão solto na lata fica no posto");

        let barril = r.mundo().lugares.iter().find(|l| l.tipo == Tipo::Barril).map_or(Vec2::ZERO, |l| l.p);
        r.toca(|r| r.chao(barril.x, barril.y) + Vec3::Y * 0.6);
        r.anda(0.5);
        r.foto("barril");

        r.tecla(KeyCode::KeyB, 0.8);
        r.foto("rolo");
        r.tecla(KeyCode::KeyB, 0.4);
        r.mundo().estoque = [60, 40, 60, 6, 9];
        r.j.pedir(Pedido::Obra(Some(Tipo::Lampiao)));
        let livre = (0..40).map(|k| simula::rumo(k as f32 * 47.0) * (3.5 + k as f32 * 0.25)).find(|p| r.vila().mundo.cabe(Tipo::Lampiao, *p).is_ok()).unwrap_or_default();
        r.leva(|r| r.chao(livre.x, livre.y), 0.4);
        r.anda(0.2);
        r.foto("previa");
        r.toca(|r| r.chao(livre.x, livre.y));
        r.anda(2.5);
        r.foto("obra");
        let p = r.mundo().lugares.iter().any(|l| l.tipo == Tipo::Lampiao);
        r.confere(p, "o lampião vai para o chão com um clique");
    }

    fn cena_livro(&mut self) {
        let r = self;
        // Uns dias de vida, para o livro ter o que contar.
        let _ = adiantar(r.mundo(), 3, 10.0);
        r.j.painel.limpar();
        r.anda(0.5);
        for (f, nome) in [(Folha::Moradores, "livro_moradores"), (Folha::Cronica, "livro_cronica"), (Folha::Bando, "livro_bando"), (Folha::Runas, "livro_runas"), (Folha::Fim, "livro_fim")] {
            r.j.painel.livro(f);
            r.anda(0.9);
            r.foto(nome);
            r.j.painel.voltar();
            r.anda(0.5);
        }
        let antes = r.mundo().t;
        r.tecla(KeyCode::Space, 0.6);
        r.foto("pausa");
        let depois = r.mundo().t;
        r.confere(depois - antes < 0.1, "a pausa para o tempo");
        // A régua da Música com o mouse fora da janela: ele não está em cima de nada, mas ainda leva a régua que já segurava.
        let aponta = |r: &mut Jogador, nome| {
            if let Some(b) = r.j.tela.onde(tela::id(nome)) {
                r.j.e.px = b.meio() * r.j.tela.k;
            }
            r.anda(DT);
        };
        let px = r.j.e.px;
        aponta(r, "Opções");
        r.botao(true);
        r.botao(false);
        r.anda(0.6);
        aponta(r, "Música");
        r.j.dentro = false;
        r.anda(DT);
        r.confere(!r.j.tela.ocupada, "fora da janela a mão não está em cima de nada");
        r.botao(true);
        r.j.e.px.x = r.alvo.w as f32 + 40.0;
        r.anda(DT);
        r.botao(false);
        r.confere(r.j.op.volumes[1] == 1.0, "a régua segue a mão que saiu da janela com o botão apertado");
        (r.j.e.px, r.j.dentro) = (px, true);
        r.tecla(KeyCode::Escape, 0.4);
        // Por cima da pausa: é quando se para o tempo para tirar a foto.
        r.tecla(KeyCode::KeyF, 0.1);
        let de = r.j.orb.quer.alvo;
        r.j.teclas.insert(KeyCode::KeyD);
        r.anda(0.3);
        r.j.teclas.clear();
        let andou = r.j.orb.quer.alvo.distance(de) > 0.3;
        r.confere(andou, "no modo foto aberto por cima da pausa as teclas levam a câmera");
        r.olhar(Olhar::novo(-7.0, 9.0, 9.0, 30.0, -8.0));
        r.foto("modo_foto");
        r.tecla(KeyCode::Escape, 0.1);
        r.tecla(KeyCode::Escape, 0.4);
    }

    /// Guardar, sair para o título e voltar; depois, um disco que recusa e uma vila que não se deixa ler.
    fn cena_disco(&mut self) -> std::io::Result<()> {
        let r = self;
        let agora = |r: &Jogador| {
            let m = &r.vila().mundo;
            (m.dia, m.estoque, m.gnomos.len(), m.lugares.len())
        };
        // O que já havia na pasta continua lá, com outro nome. A da rodada anterior tem a mesma semente e está mais adiante: ficaria no lugar.
        guarda::aposentar_vila();
        // Ir para outra janela grava: pode ser o sistema desligando, que fecha o jogo sem pedir.
        let quando = || std::fs::metadata(guarda::pasta().join("vila.json")).and_then(|m| m.modified()).ok();
        let velha = quando();
        r.j.largar();
        // A segunda espera a primeira chegar ao disco.
        r.j.largar();
        r.confere(quando() > velha, "ir para outra janela grava a vila");
        let antes = agora(r);
        r.j.pedir(Pedido::IrAoTitulo);
        r.espera();
        r.anda(0.6);
        r.foto("titulo_com_vila");
        // Clique duplo em "Nova vila": o segundo não passa pelo botão que nasce debaixo da mão.
        r.j.e.px = vec2(242.0, r.j.tela.h - 240.0) * r.j.tela.k;
        for desce in [true, false, true, false] {
            r.botao(desce);
            r.anda(0.06);
        }
        let ficou = matches!(r.j.fase, Fase::Titulo);
        r.confere(ficou, "clique duplo em Nova vila só abre a pergunta");
        r.anda(0.5);
        r.foto("titulo_pergunta");
        r.tecla(KeyCode::Escape, 0.5);
        // Vila nova pedida e abandonada no meio da abertura: a antiga continua no título.
        r.j.pedir(Pedido::NovaVila);
        r.espera();
        r.anda(1.0);
        let ainda = guarda::resumo().is_some();
        r.confere(ainda, "a vila antiga só sai de cena quando a abertura acaba");
        r.j.pedir(Pedido::IrAoTitulo);
        r.espera();
        r.anda(0.6);
        r.j.pedir(Pedido::Continuar);
        let depois = agora(r);
        r.confere(antes == depois, "a vila guardada volta igual");
        r.espera();
        r.anda(0.2);
        // Uma pasta com o nome do arquivo novo impede o jogo de criar ele.
        let muro = guarda::pasta().join("vila.json.tmp");
        let avisa = |r: &mut Jogador| r.mundo().eventos.iter().any(|e| matches!(e, Evento::Aviso { texto, .. } if texto.contains("não foi salva")));
        std::fs::create_dir(&muro)?;
        r.tecla(KeyCode::Space, 0.5);
        r.j.pedir(Pedido::Sair);
        let avisou = avisa(r);
        r.anda(0.6);
        r.foto("disco_recusa");
        let fica = avisou && !r.j.sair && !r.j.painel.parado();
        r.confere(fica, "vila que não grava segura a saída e fecha a pausa para mostrar o aviso");
        r.j.pedir(Pedido::Sair);
        let sai = r.j.sair;
        r.confere(sai, "quem manda sair de novo sai");
        // O disco volta, e ir para outra janela grava. Na falha seguinte o aviso tem de voltar, e se ler até no modo foto.
        let volta = |r: &mut Jogador| {
            let ido = std::fs::remove_dir(&muro);
            r.j.largar();
            while !r.j.discos.is_empty() {
                r.anda(DT);
            }
            ido
        };
        r.j.sair = false;
        volta(r)?;
        std::fs::create_dir(&muro)?;
        r.tecla(KeyCode::KeyF, 0.1);
        r.j.pedir(Pedido::Sair);
        let avisou = avisa(r);
        r.anda(0.6);
        r.foto("disco_recusa_na_foto");
        let fica = avisou && !r.j.sair && !r.j.foto;
        r.confere(fica, "disco que volta e falha de novo avisa de novo, mesmo no modo foto");
        // A despedida esconde a tela. Quem manda sair no meio dela lê o aviso do mesmo jeito: a mão parada onde ele fica passa a ter algo embaixo.
        // O primeiro da coluna começa entre 206 e 244, conforme o pedido da vila, e tem 45 ou mais de altura: em 248 sempre há um.
        volta(r)?;
        let inteira = r.mundo().clone();
        r.mundo().partida = Some(inteira.gnomos[0].id);
        (r.mundo().parte, r.mundo().hora) = (Parte::Tarde, 1e4);
        r.j.e.px = vec2(r.j.tela.w - 200.0, 248.0) * r.j.tela.k;
        r.anda(1.0);
        let some = !r.j.tela.ocupada;
        std::fs::create_dir(&muro)?;
        r.j.pedir(Pedido::Sair);
        r.anda(0.8);
        r.foto("disco_recusa_na_despedida");
        let le = r.j.tela.ocupada && !r.j.sair;
        r.confere(some && le, "no meio da despedida a recusa do disco também se lê");
        *r.mundo() = inteira;
        std::fs::remove_dir(muro)?;

        // Amanhece, e a de ontem fica guardada. Depois a de hoje não se deixa ler: uma pasta com o nome do arquivo faz o papel do arquivo que
        // outro programa segura.
        let [hoje, ontem] = ["vila.json", "vila-ontem.json"].map(|nome| guarda::pasta().join(nome));
        let titulo = |r: &mut Jogador| {
            r.j.pedir(Pedido::IrAoTitulo);
            r.espera();
            r.anda(0.1);
        };
        let dia = r.mundo().dia;
        (r.mundo().parte, r.mundo().hora) = (Parte::Noite, 1e4);
        r.anda(0.1);
        titulo(r);
        let inteira = std::fs::read(&hoje)?;
        let prende = || std::fs::remove_file(&hoje).and_then(|()| std::fs::create_dir(&hoje));
        let solta = || std::fs::remove_dir(&hoje).and_then(|()| std::fs::write(&hoje, &inteira));
        prende()?;
        r.j.pedir(Pedido::Continuar);
        r.espera();
        r.anda(0.6);
        r.foto("volta_de_ontem");
        r.mundo().estoque[0] += 1;
        let antes = agora(r);
        titulo(r);
        let ficou = hoje.is_dir();
        r.j.pedir(Pedido::Continuar);
        let depois = agora(r);
        r.confere(ficou && antes.0 == dia && antes == depois, "sem se ler a vila de hoje, o que se joga vai para a de ontem");
        solta()?;
        titulo(r);
        let mostra = r.j.resumo.is_some_and(|q| q.dia == dia + 1);
        r.confere(mostra && std::fs::read(&hoje)? == inteira, "a vila mais adiante fica no disco, e é ela que o título mostra");

        prende()?;
        std::fs::remove_file(&ontem)?;
        let avisos = sistema::AVISOS.load(Relaxed);
        r.j.pedir(Pedido::Continuar);
        let avisou = sistema::AVISOS.load(Relaxed) == avisos + 1;
        r.confere(avisou && matches!(r.j.fase, Fase::Titulo), "vila que não se deixa ler diz por que não abre");
        let avisou = guarda::resumo().is_none() && sistema::AVISOS.load(Relaxed) == avisos + 2;
        r.confere(avisou, "e quem abre o jogo com ela assim também fica sabendo");
        // Prendeu logo depois de gravada: o título não acha vila nenhuma, e o botão fica do mesmo jeito.
        titulo(r);
        r.confere(r.j.resumo.is_some(), "o botão Continuar fica no título, para quando ela se soltar");
        // O título apareceu sem a vila, que não se deixava ler. Ela se solta antes de se pedir vila nova, ou no meio da abertura.
        let mostra = |r: &Jogador| matches!(r.j.fase, Fase::Titulo) && r.j.resumo.is_some() && std::fs::read(&hoje).is_ok_and(|la| la == inteira);
        r.j.resumo = None;
        solta()?;
        r.j.pedir(Pedido::NovaVila);
        r.confere(mostra(r), "vila que se soltou não sai do caminho sem perguntar");
        r.j.resumo = None;
        prende()?;
        r.j.pedir(Pedido::NovaVila);
        r.espera();
        solta()?;
        r.tecla(KeyCode::Space, 0.1);
        r.confere(mostra(r), "nem se ela se solta no meio da abertura");
        r.espera();
        guarda::aposentar_vila();
        r.j.pedir(Pedido::Continuar);
        r.confere(r.j.resumo.is_none(), "sem arquivo nenhum, o botão Continuar sai do título");
        std::fs::write(&hoje, &inteira)?;
        r.j.pedir(Pedido::Continuar);
        r.confere(matches!(r.j.fase, Fase::Vila) && r.vila().mundo.dia == dia + 1, "e a vila abre quando se solta");
        Ok(())
    }

    /// A vila vivendo sozinha, de perto: serve para julgar o que só existe em movimento.
    fn cena_vida(&mut self) -> Result<(), String> {
        let r = self;
        // A luva fica num canto, longe de quem está sendo olhado.
        r.j.e.px = vec2(0.03, 0.62) * vec2(r.alvo.w as f32, r.alvo.h as f32);
        let lugar = |r: &mut Jogador, t: Tipo| r.mundo().lugares.iter().find(|l| l.tipo == t).map_or(Vec2::ZERO, |l| l.p);
        for (dia, hora, onde, dist, giro, dura) in [
            (4, 11.0, Some(Tipo::Lenheiro), 9.0, 20.0, 6.0),
            (4, 12.0, Some(Tipo::Canteiro), 9.0, -25.0, 5.0),
            (4, 13.0, None, 9.0, 10.0, 9.0),
            (4, 18.6, Some(Tipo::Fogueira), 10.0, 14.0, 6.0),
            (10, 12.0, Some(Tipo::Fogueira), 34.0, 14.0, 5.0),
        ] {
            adiantar(r.mundo(), dia, hora)?;
            r.j.painel.limpar();
            let p = onde.map(|t| lugar(r, t));
            r.olhar(Olhar::novo(p.unwrap_or_default().x, p.unwrap_or_default().y, dist, giro, -4.0));
            for _ in 0..(dura / DT) as u32 {
                // Sem lugar marcado, a câmera acompanha o andarilho.
                if p.is_none()
                    && let Some(q) = r.mundo().gnomo(104).map(|g| g.p)
                {
                    r.j.orb.mirar(q);
                }
                r.anda(DT);
            }
        }
        // A noite, atrás do ladrão mais à vista.
        adiantar(r.mundo(), 10, 20.4)?;
        r.olhar(Olhar::novo(0.0, 0.0, 13.0, 14.0, -4.0));
        for _ in 0..(16.0 / DT) as u32 {
            let q = r.mundo().ladroes.iter().max_by(|a, b| a.visto.total_cmp(&b.visto)).map(|l| l.p);
            if let Some(q) = q {
                r.j.orb.mirar(q);
            }
            r.anda(DT);
        }
        Ok(())
    }

    /// Um ladrão de cada, pego com o mouse: a vila finca a estaca, amarra, bate, joga gasolina e solta.
    fn cena_estaca(&mut self) -> Result<(), String> {
        let r = self;
        let dia = r.mundo().dia + 1;
        adiantar(r.mundo(), dia, 21.0)?;
        let hora = r.mundo().hora;
        for (k, meia) in Meia::TODAS.into_iter().enumerate() {
            let p = [vec2(5.0, 9.0), vec2(-4.5, 8.0), vec2(4.0, -8.5), vec2(-7.0, -3.0)][k];
            let m = r.mundo();
            m.ladroes.clear();
            (m.hora, m.trama.fila) = (hora, vec![(0.0, meia, 0)]);
            r.anda(DT);
            r.mundo().ladroes.iter_mut().for_each(|l| (l.p, l.visto) = (p, 1.0));
            r.j.painel.limpar();
            // A mão já está ali: longe dela e da luz, a meia some no escuro.
            r.j.e.px = vec2(r.alvo.w as f32, r.alvo.h as f32) * 0.5;
            r.olhar(Olhar::novo(p.x, p.y, 8.5, 14.0, -4.0));
            let nome = format!("{meia:?}").to_lowercase();
            // Cliques, ou a mão que levanta e joga.
            let corpo = |r: &Jogador| r.vila().atores.capsulas.iter().find(|c| matches!(c.quem, Alvo::Ladrao(_))).map_or(Vec3::ZERO, |c| (c.a + c.b) * 0.5);
            if meia == Meia::Meiao {
                r.leva(corpo, 0.3);
                r.botao(true);
                r.anda(0.35);
                r.leva(|r| r.chao(p.x + 4.0, p.y), 0.15);
                r.botao(false);
            } else {
                for _ in 0..8 {
                    if r.ladrao().is_some_and(|l| l.coragem > 0.0) {
                        r.toca(corpo);
                    }
                }
            }
            let (mut fotos, mut t) = (vec!["pego", "amarrar", "bater", "gasolina", "rir", "foge"].into_iter().peekable(), 0.0);
            let (mut bateu, mut levou, mut jorrou) = (false, false, false);
            while let Some(&quando) = fotos.peek() {
                let Some(l) = r.ladrao() else { break };
                let ja = match (quando, l.ato()) {
                    // Com a vila cheia a turma chega antes disso, e ele já está na estaca.
                    ("pego", _) => l.fazer == Trama::Estaca || l.fazer == Trama::Pego && l.t > 1.2,
                    ("amarrar", Some((Ato::Amarrar, s))) => s > 1.0,
                    ("bater", Some((Ato::Bater, s))) => s > 3.0,
                    ("gasolina", Some((Ato::Gasolina, s))) => s > 1.12,
                    ("rir", Some((Ato::Rir, s))) => s > 0.8,
                    ("foge", _) => l.fazer == Trama::Fugir && l.t > 0.9 && l.molhado == 1.0,
                    _ => false,
                };
                // Um clique no meio da surra também conta.
                if quando == "bater" && !bateu && l.ato().is_some_and(|a| a.0 == Ato::Bater && a.1 > 1.0) {
                    bateu = true;
                    r.toca(corpo);
                    // Tira a luva da frente, para a foto.
                    r.j.e.px = vec2(0.03, 0.62) * vec2(r.alvo.w as f32, r.alvo.h as f32);
                }
                if ja {
                    fotos.next();
                    r.foto(&format!("estaca_{nome}_{quando}"));
                }
                if let Some(q) = r.ladrao().filter(|l| l.preso()).map(|l| l.p) {
                    r.j.orb.mirar(q);
                }
                r.anda(DT);
                let v = r.vila();
                levou |= v.atores.batidas.iter().any(|b| b.gesto == gestos::Gesto::Surrar);
                jorrou |= r.ladrao().and_then(|l| v.mundo.do_galao(l)).zip(r.j.acervo.as_ref()).is_some_and(|(id, a)| v.atores.bico(id, a).is_some());
                t += DT;
                if t > 60.0 {
                    break;
                }
            }
            let falta = fotos.peek().copied();
            r.confere(falta.is_none() && levou && jorrou, &format!("{nome}: pega, vai para a estaca, apanha, toma o banho e foge{}", falta.map_or(String::new(), |f| format!(" (parou em {f})"))));
        }
        r.mundo().ladroes.clear();
        Ok(())
    }

    /// Pontos altos da história.
    fn cena_dias(&mut self, de: u32, ate: u32) -> Result<(), String> {
        let r = self;
        for (dia, hora, nome, o) in [
            (2, 10.0, "dia2_servico", Olhar::novo(4.0, 3.0, 20.0, 20.0, 0.0)),
            (2, 17.6, "dia2_tarde", Olhar::novo(0.0, 0.0, 24.0, -20.0, 0.0)),
            (3, 21.5, "dia3_noite", Olhar::novo(0.0, 0.0, 24.0, 14.0, 0.0)),
            (5, 12.0, "dia5_perto", Olhar::novo(-8.0, 4.0, 11.0, 30.0, 0.0)),
            (7, 22.5, "dia7_noite", Olhar::novo(0.0, -3.0, 30.0, 0.0, 0.0)),
            (8, 17.4, "dia8_despedida", Olhar::novo(-3.0, 9.0, 12.0, 10.0, -6.0)),
            (10, 23.0, "dia10_quatro_meias", Olhar::novo(0.0, 0.0, 30.0, 14.0, 0.0)),
            (11, 13.0, "dia11_vila", Olhar::novo(0.0, 0.0, 36.0, 14.0, 0.0)),
            (12, 13.0, "dia12_neve", Olhar::novo(0.0, 0.0, 36.0, 14.0, 0.0)),
        ] {
            if dia < de || dia > ate {
                continue;
            }
            adiantar(r.mundo(), dia, hora)?;
            r.j.painel.limpar();
            r.olhar(o);
            // Na despedida a câmera anda sozinha, e devagar.
            r.anda(if nome == "dia8_despedida" { 6.0 } else { 2.0 });
            r.foto(nome);
        }
        // A folha das figuras da 1.2 só guardava seis rostos.
        if ate >= 12 {
            let fotos: Vec<bool> = r.vila().mundo.gnomos.iter().map(|g| r.j.tela.tem_figura(&format!("gnomo_{}", g.id))).collect();
            r.confere(fotos.len() > 6 && !fotos.contains(&false), "todo morador tem foto, até quem chegou por último");
            r.j.painel.livro(Folha::Moradores);
            r.anda(0.9);
            r.foto("dia12_moradores");
            r.j.painel.voltar();
            r.anda(0.5);
        }
        Ok(())
    }
}
