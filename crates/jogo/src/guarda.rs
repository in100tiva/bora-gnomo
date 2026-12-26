//! O que fica em disco: a pasta do jogo, a partida, as opções e o que já foi esculpido.
use painel::{Opcoes, Resumo};
use simula::{Evento, Moldes, Mundo, Tom};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::thread::JoinHandle;

/// `dados` ao lado do programa ou, se ali não der para gravar, na pasta do usuário.
pub fn pasta() -> &'static Path {
    static P: OnceLock<PathBuf> = OnceLock::new();
    P.get_or_init(|| {
        if cfg!(test) {
            // Teste nunca encosta na pasta de verdade.
            let p = std::env::temp_dir().join(format!("bora-gnomo-teste-{}", std::process::id()));
            let _ = std::fs::create_dir_all(&p);
            return p;
        }
        let serve = |p: &Path| {
            let teste = p.join(".teste");
            let ok = std::fs::create_dir_all(p).is_ok() && std::fs::write(&teste, b"ok").is_ok();
            let _ = std::fs::remove_file(teste);
            ok
        };
        let ao_lado = std::env::current_exe().ok().and_then(|e| Some(e.parent()?.join("dados")));
        let onde: Vec<PathBuf> = ao_lado.into_iter().chain(crate::sistema::pasta_do_jogador()).chain([std::env::temp_dir().join("bora-gnomo")]).collect();
        let p = onde.iter().find(|p| serve(p)).unwrap_or(&onde[onde.len() - 1]).clone();
        trazer(&onde, &p);
        if onde.last() == Some(&p) {
            // Só sobrou a pasta temporária, que o sistema esvazia.
            crate::avisar("O jogo não consegue gravar na pasta dele: o disco pode estar cheio ou protegido. O que você jogar agora pode se perder quando o jogo fechar.\n\nSe você já tinha uma vila guardada nessa pasta, ela continua lá e volta quando der para gravar ali.");
        }
        p
    })
}
/// Quando a permissão muda (outro lugar, administrador), a pasta escolhida muda junto, e a vila vai atrás dela. Só não passa por
/// cima de outra vila: pode ser de outra pessoa.
fn trazer(onde: &[PathBuf], p: &Path) {
    let quando = |d: &Path| std::fs::metadata(d.join(VILA)).and_then(|m| m.modified()).ok();
    // Se a de hoje sumiu ou estragou, a de ontem diz de quem é a pasta e quanto se jogou.
    let que = |d: &Path| qual(&d.join(VILA)).or_else(|| qual(&d.join(ONTEM)));
    let serve = |d: &&PathBuf| match que(p) {
        // Só a mesma vila, e se lá se jogou mais. A data engana (relógio errado, duas cópias abertas) e só serve de desempate. Pasta sem
        // a de hoje fica de fora: a de ontem dela viria de novo a cada abertura.
        Some(a) => {
            // A de hoje daqui está lá e não se deixa ler: é de um dia depois da de ontem, não se sabe de que hora. Só sai do lugar para uma
            // que já passou desse dia.
            let aqui = if ler(&p.join(VILA)).is_err() { (a.1.0 + 1, f64::INFINITY) } else { a.1 };
            quando(d).and(que(d)).is_some_and(|b| b.0 == a.0 && (b.1, quando(d)) > (aqui, quando(p)))
        }
        // Nada daqui abre, e não se sabe de quem era: entra uma que abra, se for mais nova. Pasta vazia, na falta de outra, recebe até
        // a estragada, para o jogo avisar.
        None => quando(d) > quando(p) && (quando(p).is_none() && !p.join(ONTEM).exists() || que(d).is_some()),
    };
    // Uma volta para cada outra pasta. Entra a mais nova das que servem e abrem e, se a que sobrou tem mais jogo, entra por cima. Quando nada
    // daqui abria, é a primeira volta que diz de quem é a vila.
    for _ in 1..onde.len() {
        let Some(de) = onde.iter().filter(serve).max_by_key(|d| (que(d).is_some(), quando(d))) else { return };
        let copia = |nome: &str| std::fs::read(de.join(nome)).and_then(|d| motor::texturas::gravar(&p.join(nome), &d)).is_ok();
        // O daqui que não pode sumir sai com outro nome. Se não sai, nada vem por cima, nem quando ele se solta agora e se vê que tem mais jogo.
        let livre = |nome: &str| livra(&p.join(nome), que(de).map(|b| b.0)).is_ok_and(|la| la <= que(de));
        let vem = |nome: &str| std::fs::read(de.join(nome)).is_ok() && livre(nome) && copia(nome);
        // A que abre vem primeiro. Se ela não couber, mais nada vem: sozinha, a estragada tomaria o lugar da boa daqui.
        let [uma, outra] = if qual(&de.join(VILA)).is_none() && que(de).is_some() { [ONTEM, VILA] } else { [VILA, ONTEM] };
        if vem(uma) {
            vem(outra);
            // Só a de ontem veio: a de hoje daqui, menos jogada, ficaria na frente dela.
            if que(p) < que(de) {
                let _ = aposentar(&p.join(VILA));
            }
            copia(OPCOES);
        }
    }
}
/// Que vila é e quanto se jogou dela: o dia e os segundos, que só andam para a frente.
type Conta = (u64, (u64, f64));
/// Lê só isso, sem montar o mundo. Aqui nada pode entrar em pânico: o aviso de erro pede a pasta, que ainda está sendo escolhida, e o jogo
/// travaria.
fn qual(arq: &Path) -> Option<Conta> {
    conta(&ler(arq).ok()??)
}
fn conta(texto: &str) -> Option<Conta> {
    let v: serde_json::Value = serde_json::from_str(texto).ok()?;
    Some((v["semente"].as_u64()?, (v["dia"].as_u64()?, v["t"].as_f64()?)))
}

/// O texto do arquivo, ou `None` se não há arquivo. O que está lá e não se deixa ler (outro programa segura, falta permissão, só existe na
/// nuvem) é `Err`: pode ser uma vila boa, e nada passa por cima dela.
fn ler(arq: &Path) -> std::io::Result<Option<String>> {
    match std::fs::read(arq) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        // Um byte estragado não impede de ler: quem diz se a vila abre é `Mundo::abrir`.
        t => t.map(|t| Some(String::from_utf8_lossy(&t).into_owned())),
    }
}
/// A frase do sistema, sem o "(os error 5)", que não diz nada a quem joga, e sem o ponto: quem avisa põe o seu.
pub fn frase(e: std::io::Error) -> String {
    e.to_string().split(" (os error").next().unwrap_or_default().trim_end_matches('.').to_string()
}
fn gravar(nome: &str, texto: &str) -> std::io::Result<()> {
    motor::texturas::gravar(&pasta().join(nome), texto.as_bytes())
}

/// Só uma cópia do jogo por pasta: duas gravariam a mesma partida, uma por cima da outra. O sistema solta a
/// trava sozinho quando o programa acaba. `None` = já há outra aberta.
pub fn trancar() -> Option<Option<File>> {
    let f = File::options().create(true).write(true).truncate(false).open(pasta().join(".aberto")).ok();
    match f.as_ref().map(File::try_lock) {
        Some(Err(std::fs::TryLockError::WouldBlock)) => None,
        _ => Some(f),
    }
}

const VILA: &str = "vila.json";
/// A vila do amanhecer anterior, para o dia em que a de hoje não abrir.
const ONTEM: &str = "vila-ontem.json";
const OPCOES: &str = "opcoes.json";

/// Grava em outro fio, porque o disco pode demorar. `amanheceu` guarda antes a de ontem.
pub fn gravar_vila(m: &Mundo, amanheceu: bool) -> JoinHandle<Result<(), String>> {
    let texto = m.salvar();
    std::thread::spawn(move || {
        let [hoje, ontem] = [VILA, ONTEM].map(|nome| pasta().join(nome));
        // As duas contas saem de texto: na memória `t` é `f32` e, com 5.1 nos dois, a que está lá pareceria mais adiante.
        let esta = conta(&texto).ok_or("o relógio dela estragou")?;
        // Lê uma vez só: entre uma leitura e outra, o arquivo pode prender ou se soltar.
        let la = ler(&hoje);
        let abre = || matches!(&la, Ok(Some(t)) if Mundo::abrir(t, Moldes::de_teste()).is_ok());
        let vira_ontem = match la.as_ref().map(|t| t.as_deref().and_then(conta)) {
            // Não há nada, ou o que há nem se reconhece.
            Ok(None) => false,
            // Só a que abre vira a de ontem: uma estragada passaria por cima da única boa.
            Ok(Some(la)) if la.0 == esta.0 && la.1 <= esta.1 => amanheceu && abre(),
            // Esta mesma, mais adiante: não se deixou ler em "Continuar", e se seguiu da de ontem. Fica ela, e é ela que abre na próxima vez. A
            // de agora só se grava quando passar dela.
            Ok(Some(la)) if la.0 == esta.0 && abre() => return Ok(()),
            // Ainda não se deixa ler, e o dia da de ontem, de onde se seguiu, não acabou. A de hoje é de um dia depois: fica no lugar, e o que
            // se joga vai para a de ontem.
            Err(_) if qual(&ontem).is_some_and(|o| (o.0, o.1.0) == (esta.0, esta.1.0)) => return gravar(ONTEM, &texto).map_err(frase),
            // Outra vila, ou o que pode ser outra: sai com outro nome, em vez de sumir. Se não sai, esta não passa por cima. Arquivo preso se
            // solta sozinho. Sem permissão, não: a pessoa precisa saber o que mover.
            _ => {
                aposentar(&hoje).map_err(|e| match e.kind() {
                    std::io::ErrorKind::PermissionDenied => format!("{}. Mova o {VILA} para outra pasta", frase(e)),
                    _ => frase(e),
                })?;
                false
            }
        };
        // A de ontem de outra vila sai já: abriria no lugar desta.
        if qual(&ontem).is_some_and(|o| o.0 != esta.0) {
            let _ = aposentar(&ontem);
        }
        if vira_ontem && livra(&ontem, Some(esta.0)).is_ok() {
            let _ = std::fs::copy(&hoje, &ontem);
        }
        gravar(VILA, &texto).map_err(frase)
    })
}
/// `None` se não há partida; `Err` se há e nem a de hoje nem a de ontem abrem.
pub fn abrir_vila(moldes: &Moldes) -> Option<Result<Mundo, String>> {
    let mut lidas = [VILA, ONTEM].map(|nome| ler(&pasta().join(nome)));
    // As duas são do mesmo dia, e a de hoje prendeu depois de gravada: o que se jogou dali em diante foi para a de ontem, e a última é ela. Em
    // dias diferentes vale a de hoje, mesmo atrás: alguém pode ter posto ali uma cópia antiga, para voltar atrás.
    if let [Some(hoje), Some(ontem)] = lidas.each_ref().map(|t| conta(t.as_ref().ok()?.as_deref()?))
        && (hoje.0, hoje.1.0) == (ontem.0, ontem.1.0)
        && hoje.1 < ontem.1
    {
        lidas.reverse();
    }
    let mut erro = None;
    for (k, texto) in lidas.into_iter().enumerate() {
        match texto.map_err(frase).and_then(|t| t.map(|t| Mundo::abrir(&t, moldes.clone())).transpose()) {
            Ok(Some(mut m)) => {
                if k == 1 {
                    m.eventos.push(Evento::Aviso { texto: "A vila de hoje não abriu. Esta é a de ontem. Tente de novo pelo título: se abrir, é a de hoje que vale.".into(), tom: Tom::Perigo });
                }
                return Some(Ok(m));
            }
            Ok(None) => {}
            Err(e) => erro = erro.or(Some(Err(e))),
        }
    }
    erro
}
/// Vila nova não apaga a antiga: ela e a cópia de ontem ficam guardadas com outro nome.
pub fn aposentar_vila() {
    for nome in [ONTEM, VILA] {
        // Se não deu, quem gravar tenta de novo.
        let _ = aposentar(&pasta().join(nome));
    }
}
/// Deixa `arq` livre para a vila `esta`, e diz quanto se jogou da que já está lá. Outra vila sai com outro nome, em vez de sumir, e também o
/// que não se deixa ler: pode ser outra. Com `Err` ela não saiu, e nada pode passar por cima.
fn livra(arq: &Path, esta: Option<u64>) -> std::io::Result<Option<Conta>> {
    match ler(arq).map(|t| t.as_deref().and_then(conta)) {
        Ok(la) if la.is_none_or(|la| Some(la.0) == esta) => Ok(la),
        _ => aposentar(arq).map(|()| None),
    }
}
fn aposentar(de: &Path) -> std::io::Result<()> {
    let livre = (1..).map(|k| de.with_file_name(format!("vila-anterior-{k}.json"))).find(|p| !p.exists()).unwrap_or_default();
    // Arquivo que outro programa está lendo não troca de nome, mas se deixa copiar.
    std::fs::rename(de, &livre).or_else(|_| std::fs::copy(de, &livre).map(|_| ()))
}
/// O que o título mostra da partida guardada. Se nenhuma cópia abre, o jogador fica sabendo.
pub fn resumo() -> Option<Resumo> {
    // Moldes de mentira bastam: daqui só saem o dia e quantos moram lá, e os de verdade ainda não foram lidos.
    match abrir_vila(&Moldes::de_teste())? {
        Ok(m) => Some(Resumo::de(&m)),
        Err(e) => {
            nao_abriu(&e);
            None
        }
    }
}
/// A caixa que diz por que não há como continuar, e que nada foi apagado.
pub fn nao_abriu(e: &str) {
    crate::avisar(&format!("A vila guardada não abriu: {e}.\n\nSe outro programa está usando o arquivo, feche o jogo e abra de novo daqui a pouco.\n\nEla continua na pasta {}. Começar uma vila nova não apaga ela: só troca o nome do arquivo para vila-anterior.", pasta().display()));
}

/// `None` = primeira vez que o jogo abre.
pub fn opcoes() -> Option<Opcoes> {
    std::fs::read_to_string(pasta().join(OPCOES)).ok().and_then(|t| serde_json::from_str(&t).ok()).map(Opcoes::no_limite)
}
pub fn gravar_opcoes(o: &Opcoes) {
    if let Ok(t) = serde_json::to_string_pretty(o) {
        let _ = gravar(OPCOES, &t);
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use simula::Parte;
    use std::time::{Duration, SystemTime};

    /// Uma vila com `tanto` de jogo, quatro por dia. O 5.1 da memória, que é `f32`, não é igual ao 5.1 do arquivo.
    fn jogada(semente: u64, tanto: u32) -> Mundo {
        let mut m = Mundo::novo(semente, Moldes::de_teste());
        (m.dia, m.t) = (1 + tanto / 4, 5.1 * tanto as f32);
        m
    }
    fn com(mut m: Mundo, muda: impl FnOnce(&mut Mundo)) -> Mundo {
        muda(&mut m);
        m
    }
    /// Deixa só o sistema mexer no arquivo, ou devolve a permissão da pasta. Assim ele não se lê nem muda de nome, mas o Windows ainda troca
    /// outro por cima, pela permissão da pasta.
    #[cfg(windows)]
    fn negar(arq: &Path, sim: bool) {
        let como: &[&str] = if sim { &["/inheritance:r", "/grant:r", "*S-1-5-18:F"] } else { &["/reset"] };
        assert!(std::process::Command::new("icacls").arg(arq).args(como).output().unwrap().status.success());
    }

    #[test]
    fn vila_estragada_cai_na_de_ontem_e_nada_se_perde() {
        let moldes = Moldes::de_teste();
        let mut m = Mundo::novo(1, moldes.clone());
        let dia = || abrir_vila(&moldes).map(|r| r.map(|m| (m.dia, m.eventos.len())).ok());
        assert_eq!(dia(), None);
        for d in [1, 2] {
            m.dia = d;
            gravar_vila(&m, true).join().unwrap().unwrap();
        }
        assert_eq!(dia(), Some(Some((2, 0))));
        assert_eq!(resumo().map(|r| (r.dia, r.moradores)), Some((2, m.gnomos.len() as u32)));
        std::fs::write(pasta().join(VILA), "{\"dia\":").unwrap();
        assert_eq!(dia(), Some(Some((1, 1))), "abre a de ontem e avisa");
        // Amanhece com a de hoje estragada, cortada ou com dados fora do lugar: ela não passa por cima da de ontem, a única que abre.
        let mut fora = m.clone();
        fora.gnomos.clear();
        for estragada in ["{\"dia\":", &*fora.salvar()] {
            std::fs::write(pasta().join(VILA), estragada).unwrap();
            gravar_vila(&m, true).join().unwrap().unwrap();
            std::fs::write(pasta().join(VILA), "{\"dia\":").unwrap();
            assert_eq!(dia(), Some(Some((1, 1))), "a de ontem continua boa");
        }
        std::fs::write(pasta().join(ONTEM), "").unwrap();
        assert_eq!(dia(), Some(None));
        aposentar_vila();
        assert_eq!(dia(), None);
        assert_eq!(std::fs::read_to_string(pasta().join("vila-anterior-2.json")).unwrap(), "{\"dia\":");
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            gravar_vila(&m, false).join().unwrap().unwrap();
            // Um antivírus lendo o arquivo: os outros também leem, e ninguém troca o nome dele.
            let _preso = File::options().read(true).share_mode(1).open(pasta().join(VILA)).unwrap();
            aposentar_vila();
            assert!(pasta().join("vila-anterior-3.json").exists());
        }
        // Ficou no lugar a mesma vila mais adiante: é ela que continua, com a de ontem dela, até se passar dela. Se ficou outra, as duas saem
        // com outro nome. Gravar de novo a de agora não guarda nada.
        let de = |semente, tanto| conta(&jogada(semente, tanto).salvar());
        let abre = || abrir_vila(&moldes).and_then(Result::ok).map(|m| (conta(&m.salvar()), !m.eventos.is_empty()));
        for (semente, tanto, vale, ontem) in [(2, 8, 8, false), (2, 12, 12, true), (2, 11, 12, true), (2, 13, 13, true), (3, 21, 21, false), (3, 21, 21, false)] {
            gravar_vila(&jogada(semente, tanto), tanto == 12).join().unwrap().unwrap();
            assert_eq!((abre(), pasta().join(ONTEM).exists()), (Some((de(semente, vale), false)), ontem));
        }
        let mut ha: Vec<_> = std::fs::read_dir(pasta()).unwrap().filter_map(|a| std::fs::read_to_string(a.unwrap().path()).ok()).collect();
        ha.retain(|t| conta(t).is_some_and(|q| q.0 > 1));
        ha.sort();
        assert_eq!(ha, [(2, 8), (2, 13), (3, 21)].map(|(semente, tanto)| jogada(semente, tanto).salvar()));
        // Jogou-se o mesmo tanto: vale a de agora.
        for n in [1, 2] {
            gravar_vila(&com(jogada(3, 21), |m| m.estoque[0] = n), false).join().unwrap().unwrap();
            assert_eq!(abrir_vila(&moldes).unwrap().map(|m| m.estoque[0]), Ok(n));
        }
        // Outra vila, com um byte que o disco estragou: ainda abre, e nem por isso some.
        let ainda = |t: &[u8]| std::fs::read_dir(pasta()).unwrap().any(|a| std::fs::read(a.unwrap().path()).is_ok_and(|la| la == t));
        let mut torta = jogada(4, 3).salvar().into_bytes();
        torta.splice(1..1, *b"\"x\":\"\xff\",");
        std::fs::write(pasta().join(VILA), &torta).unwrap();
        assert_eq!(abre(), Some((de(4, 3), false)));
        gravar_vila(&jogada(3, 21), false).join().unwrap().unwrap();
        assert!(ainda(&torta));
        // O que está lá não se deixa ler (aqui, são pastas): o título não diz que não há nada, e a de agora entra sem apagar aquilo.
        let [hoje, ontem] = [VILA, ONTEM].map(|nome| pasta().join(nome));
        for arq in [&hoje, &ontem] {
            let _ = std::fs::remove_file(arq);
            std::fs::create_dir(arq).unwrap();
        }
        let motivo = abrir_vila(&moldes).unwrap().unwrap_err();
        assert!(!motivo.is_empty() && !motivo.contains("os error") && !motivo.ends_with('.'), "{motivo:?} não cabe no aviso");
        gravar_vila(&jogada(3, 17), false).join().unwrap().unwrap();
        assert_eq!((abre(), ontem.is_dir()), (Some((de(3, 17), false)), true));
        // A de ontem só sai quando vai ser trocada, e no amanhecer seguinte há outra.
        gravar_vila(&jogada(3, 20), true).join().unwrap().unwrap();
        assert_eq!(qual(&ontem), de(3, 17));
        // A de hoje não se deixa ler, e se seguiu da de ontem. Até acabar o dia da de ontem, a de hoje nem sai do lugar, e nada do que se joga se
        // perde. Depois ela sai com outro nome: já não se sabe quem está mais adiante.
        std::fs::remove_file(&hoje).unwrap();
        std::fs::create_dir(&hoje).unwrap();
        for tanto in [18, 19] {
            gravar_vila(&jogada(3, tanto), false).join().unwrap().unwrap();
            assert_eq!((abre(), hoje.is_dir()), (Some((de(3, tanto), true)), true));
        }
        gravar_vila(&jogada(3, 20), true).join().unwrap().unwrap();
        assert_eq!((abre(), qual(&ontem)), (Some((de(3, 20), false)), de(3, 19)));
        // As duas do mesmo dia, e a de ontem mais adiante: abre ela, sem dizer que é a anterior. Se ela nem abre, a de hoje é que é a anterior. Com
        // a de ontem atrás, ou de outro dia, vale a de hoje.
        for (la, ca, inteira, vale) in [(18, 19, false, (18, true)), (18, 19, true, (19, false)), (19, 18, true, (19, false)), (9, 19, true, (9, false))] {
            std::fs::write(&hoje, jogada(3, la).salvar()).unwrap();
            std::fs::write(&ontem, com(jogada(3, ca), |m| m.gnomos.retain(|_| inteira)).salvar()).unwrap();
            assert_eq!(abre(), Some((de(3, vale.0), vale.1)));
        }
        // A que só estragou dá lugar à de agora. Se ainda se vê que é outra, ou que está mais adiante, sai com outro nome: pode ser de uma versão
        // mais nova do jogo.
        let nova = com(jogada(3, 40), |m| m.gnomos.clear()).salvar();
        for estragada in ["estragada", &*nova] {
            std::fs::write(&hoje, estragada).unwrap();
            gravar_vila(&jogada(3, 19), false).join().unwrap().unwrap();
            assert_eq!(abre(), Some((de(3, 19), false)));
        }
        assert!(ainda(nova.as_bytes()));
        // Ficou no lugar a de ontem de outra pessoa: a de hoje também não passa por cima dela ao amanhecer.
        let dela = jogada(5, 1).salvar();
        std::fs::write(&ontem, &dela).unwrap();
        gravar_vila(&jogada(3, 20), true).join().unwrap().unwrap();
        assert!(ainda(dela.as_bytes()));
        // Outro programa segura uma vila de verdade. Se é a de hoje e ela nem troca de nome, a de agora não começa a gravar.
        #[cfg(windows)]
        for (k, (arq, deixa, gravou)) in (6..).zip([(&hoje, 0, false), (&hoje, 4, true), (&ontem, 2, true)]) {
            use std::os::windows::fs::OpenOptionsExt;
            let dela = jogada(5, k).salvar();
            std::fs::write(arq, &dela).unwrap();
            let preso = File::options().read(true).share_mode(deixa).open(arq).unwrap();
            let r = gravar_vila(&jogada(3, 20), true).join().unwrap();
            drop(preso);
            assert_eq!(r.is_ok(), gravou);
            assert!(ainda(dela.as_bytes()), "a de outra pessoa sumiu");
            assert!(!pasta().join("vila.json.tmp").exists(), "começou a gravar por cima");
        }
        // Sem permissão ela não se solta sozinha: o aviso diz o que mover.
        #[cfg(windows)]
        {
            let dela = jogada(5, 9).salvar();
            std::fs::write(&hoje, &dela).unwrap();
            negar(&hoje, true);
            let r = gravar_vila(&jogada(3, 20), true).join().unwrap();
            negar(&hoje, false);
            assert!(r.is_err_and(|e| e.ends_with(". Mova o vila.json para outra pasta")) && ainda(dela.as_bytes()));
        }
        // O que não se leria de volta não passa por cima de nada.
        assert!(gravar_vila(&com(jogada(3, 20), |m| m.t = f32::NAN), false).join().unwrap().is_err());
        // Segunda cópia aberta: a trava só solta quando a primeira fecha.
        let trava = trancar();
        assert!(trava.as_ref().is_some_and(Option::is_some) && trancar().is_none());
        drop(trava);
        assert!(trancar().is_some());
        std::fs::remove_dir_all(pasta()).unwrap();
    }

    #[test]
    fn a_vila_vai_atras_da_pasta_e_nao_passa_por_cima_de_outra() {
        let raiz = std::env::temp_dir().join(format!("bora-gnomo-teste-pastas-{}", std::process::id()));
        let onde = ["ao-lado", "do-jogador", "temporaria"].map(|n| raiz.join(n));
        onde.iter().for_each(|d| std::fs::create_dir_all(d).unwrap());
        let de = |semente, tanto| jogada(semente, tanto).salvar();
        // Uma vila com a data de tantos segundos atrás.
        let poe = |k: usize, texto: &str, ha| {
            std::fs::write(onde[k].join(VILA), texto).unwrap();
            File::options().write(true).open(onde[k].join(VILA)).unwrap().set_modified(SystemTime::now() - Duration::from_secs(ha)).unwrap();
        };
        let ler = |k: usize, nome| std::fs::read_to_string(onde[k].join(nome)).unwrap_or_default();
        // O jogo abre gravando nesta pasta: que vila fica nela?
        let abre = |k: usize| {
            trazer(&onde, &onde[k]);
            ler(k, VILA)
        };
        // A pasta ao lado do programa deixou de aceitar gravação, e a outra está vazia: vem a última que se usou.
        poe(0, &de(7, 5), 60);
        poe(2, &de(8, 20), 90);
        assert_eq!(abre(1), de(7, 5));
        // Jogou mais na outra, e a primeira voltou a aceitar.
        poe(1, &de(7, 9), 30);
        assert_eq!(abre(0), de(7, 9));
        // Se duas servem, entra a mais jogada, e não a mais nova. Também na pasta vazia, e já na primeira abertura.
        poe(0, &de(7, 5), 60);
        poe(2, &de(7, 10), 90);
        assert_eq!(abre(0), de(7, 10));
        std::fs::remove_file(onde[0].join(VILA)).unwrap();
        assert_eq!(abre(0), de(7, 10));
        // Daqui em diante há sempre, na terceira, a de outra pessoa: mais jogada e com data de agora.
        poe(2, &de(8, 20), 0);
        // A velha não passa por cima da nova, nem com data de agora: o relógio do computador pode ter voltado.
        for ha in [90, 0] {
            poe(0, &de(7, 9), 30);
            poe(1, &de(7, 2), ha);
            assert_eq!(abre(0), de(7, 9));
        }
        // E a mais jogada entra mesmo com data velha.
        poe(1, &de(7, 11), 90);
        assert_eq!(abre(0), de(7, 11));
        // Se nas duas se jogou o mesmo tanto, valem as opções da última que se usou.
        for (ha, valem) in [(0, "de lá"), (90, "daqui")] {
            std::fs::write(onde[0].join(OPCOES), "daqui").unwrap();
            std::fs::write(onde[1].join(OPCOES), "de lá").unwrap();
            poe(0, &de(7, 11), 30);
            poe(1, &de(7, 11), ha);
            abre(0);
            assert_eq!(ler(0, OPCOES), valem);
        }
        // A daqui estragou: a de ontem diz de quem é, e a boa da outra pasta entra no lugar.
        std::fs::copy(onde[0].join(VILA), onde[0].join(ONTEM)).unwrap();
        poe(0, "", 30);
        poe(1, "outra estragada", 0);
        assert_eq!(abre(0), "");
        poe(1, &de(7, 12), 90);
        assert_eq!(abre(0), de(7, 12));
        // A daqui sumiu: a de ontem é a única boa, e a menos jogada não passa por cima dela.
        std::fs::remove_file(onde[0].join(VILA)).unwrap();
        std::fs::write(onde[1].join(ONTEM), de(7, 1)).unwrap();
        poe(1, &de(7, 2), 0);
        assert_eq!((abre(0), ler(0, ONTEM)), (String::new(), de(7, 11)));
        // Nem a de ontem abre: entra uma que abra, se for mais nova. Senão tudo fica como está, e o jogo avisa.
        std::fs::remove_file(onde[0].join(ONTEM)).unwrap();
        std::fs::remove_file(onde[1].join(ONTEM)).unwrap();
        std::fs::remove_file(onde[2].join(VILA)).unwrap();
        poe(0, "estragada", 30);
        for (texto, ha) in [("outra estragada", 0), (&*de(7, 3), 90)] {
            poe(1, texto, ha);
            assert_eq!(abre(0), "estragada");
        }
        poe(1, &de(7, 3), 0);
        assert_eq!(abre(0), de(7, 3));
        // Pasta vazia recebe a que abre. Se não há, a estragada: sem ela o título só ofereceria vila nova, sem dizer por quê.
        poe(1, &de(7, 3), 90);
        poe(2, "estragada", 0);
        for fica in [de(7, 3), "estragada".into()] {
            std::fs::remove_file(onde[0].join(VILA)).unwrap();
            assert_eq!(abre(0), fica);
            std::fs::remove_file(onde[1].join(VILA)).unwrap_or_default();
        }
        // Lá só sobrou a de ontem: ela não vem, porque viria de novo a cada abertura.
        std::fs::write(onde[1].join(ONTEM), de(7, 4)).unwrap();
        poe(0, &de(7, 2), 30);
        assert_eq!((abre(0), ler(0, ONTEM)), (de(7, 2), String::new()));
        // Lá a de hoje estragou e a de ontem abre: vêm as duas, haja aqui uma estragada, uma menos jogada ou nada.
        poe(1, "outra estragada", 20);
        for daqui in ["estragada", &*de(7, 2)] {
            poe(0, daqui, 30);
            assert_eq!((abre(0), ler(0, ONTEM)), ("outra estragada".into(), de(7, 4)));
            std::fs::remove_file(onde[0].join(ONTEM)).unwrap();
        }
        std::fs::remove_file(onde[0].join(VILA)).unwrap();
        assert_eq!(abre(0), "outra estragada");
        // Nada mais jogado é coberto pelo que vem, nem a de ontem daqui.
        poe(0, &de(7, 1), 30);
        std::fs::write(onde[0].join(ONTEM), de(7, 6)).unwrap();
        std::fs::write(onde[1].join(ONTEM), de(7, 1)).unwrap();
        assert_eq!((abre(0), ler(0, ONTEM)), (de(7, 1), de(7, 6)));
        std::fs::write(onde[1].join(ONTEM), de(7, 4)).unwrap();
        // A de hoje de lá nem se deixa ler (é uma pasta): vem só a de ontem, e a menos jogada daqui sai da frente dela.
        std::fs::remove_file(onde[0].join(ONTEM)).unwrap();
        std::fs::remove_file(onde[1].join(VILA)).unwrap();
        std::fs::create_dir(onde[1].join(VILA)).unwrap();
        poe(0, &de(7, 2), 30);
        assert_eq!((abre(0), ler(0, ONTEM), ler(0, "vila-anterior-1.json")), (String::new(), de(7, 4), de(7, 2)));
        std::fs::remove_dir(onde[1].join(VILA)).unwrap();
        std::fs::remove_file(onde[0].join("vila-anterior-1.json")).unwrap();
        // O que há aqui não se deixa ler (são pastas) e pode ser uma vila boa. A estragada de lá não entra: o jogo avisa com o que há.
        for k in [0, 1] {
            std::fs::remove_file(onde[k].join(ONTEM)).unwrap();
        }
        for nome in [ONTEM, VILA] {
            std::fs::create_dir(onde[0].join(nome)).unwrap();
            poe(1, "outra estragada", 0);
            abre(0);
            assert!(onde[0].join(ONTEM).is_dir() && !onde[0].join(VILA).is_file());
        }
        // Entra a que abre, e só sai daqui a que dá lugar a ela, com outro nome.
        for (tanto, saiu) in [(5, [true, false]), (6, [true, true])] {
            poe(1, &de(7, tanto), 0);
            assert_eq!(abre(0), de(7, tanto));
            assert_eq!([1, 2].map(|k| onde[0].join(format!("vila-anterior-{k}.json")).is_dir()), saiu);
            std::fs::write(onde[1].join(ONTEM), de(7, 5)).unwrap();
        }
        // A de ontem daqui é de outra pessoa, e se lê: também sai com outro nome.
        std::fs::write(onde[0].join(ONTEM), de(8, 3)).unwrap();
        poe(1, &de(7, 7), 0);
        assert_eq!((abre(0), ler(0, "vila-anterior-3.json")), (de(7, 7), de(8, 3)));
        // Daqui só a de ontem se lê. A de hoje (uma pasta) é de um dia depois dela, e só sai para uma que já passou desse dia.
        std::fs::remove_file(onde[0].join(VILA)).unwrap();
        std::fs::create_dir(onde[0].join(VILA)).unwrap();
        std::fs::write(onde[0].join(ONTEM), de(7, 7)).unwrap();
        for (tanto, fica) in [(11, true), (12, false)] {
            poe(1, &de(7, tanto), 0);
            abre(0);
            assert_eq!(onde[0].join(VILA).is_dir(), fica);
        }
        // A daqui é de outra pessoa, não se lê e nem sai do lugar: nada vem por cima.
        #[cfg(windows)]
        {
            poe(0, &de(8, 12), 30);
            negar(&onde[0].join(VILA), true);
            trazer(&onde, &onde[0]);
            negar(&onde[0].join(VILA), false);
            assert_eq!(ler(0, VILA), de(8, 12));
        }
        // O disco recusa aqui justo a que abre, porque há uma pasta com o nome do arquivo novo: a estragada não vem sozinha por cima da única
        // boa.
        for (recusa, boa) in [(ONTEM, VILA), (VILA, ONTEM)] {
            let [aqui, la] = ["aqui", "la"].map(|n| raiz.join(boa).join(n));
            std::fs::create_dir_all(aqui.join(format!("{recusa}.tmp"))).unwrap();
            std::fs::create_dir_all(&la).unwrap();
            for (arq, texto) in [(aqui.join(boa), de(7, 2)), (la.join(boa), "estragada".into()), (la.join(recusa), de(7, 4))] {
                std::fs::write(arq, texto).unwrap();
            }
            trazer(&[aqui.clone(), la], &aqui);
            assert_eq!(std::fs::read_to_string(aqui.join(boa)).unwrap(), de(7, 2));
        }
        std::fs::remove_dir_all(raiz).unwrap();
    }

    /// Também na vila sem fim: com muitas horas de jogo `t`, que é `f32`, já não sente um quadro, e quem cresce é o dia.
    #[test]
    fn quem_jogou_mais_sempre_conta_mais() {
        for t in [0.0, 1e7] {
            let (mut m, mut antes) = (jogada(7, 0), None);
            m.t = t;
            for _ in 0..3 {
                let agora = conta(&m.salvar());
                assert!(agora > antes, "{agora:?} não passou de {antes:?}");
                antes = agora;
                // O último quadro da noite.
                (m.parte, m.hora) = (Parte::Noite, 1e4);
                m.passar(0.01);
            }
        }
    }
}
