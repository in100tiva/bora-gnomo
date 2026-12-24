//! O que fica em disco: a pasta do jogo, a partida, as opções e o que já foi esculpido.
use painel::{Opcoes, Resumo};
use simula::{Evento, Moldes, Mundo, Tom};
use std::fs::File;
use std::io::Write;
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
        ao_lado.into_iter().chain(crate::sistema::pasta_do_jogador()).find(|p| serve(p)).unwrap_or_else(|| std::env::temp_dir().join("bora-gnomo"))
    })
}

/// Grava ao lado e troca o nome: queda de luz no meio não estraga o que já existia.
fn gravar(nome: &str, texto: &str) -> std::io::Result<()> {
    let (meio, fim) = (pasta().join(format!("{nome}.tmp")), pasta().join(nome));
    let mut f = File::create(&meio)?;
    f.write_all(texto.as_bytes())?;
    // Sem isto o nome novo pode chegar ao disco antes do conteúdo.
    f.sync_all()?;
    drop(f);
    std::fs::rename(meio, fim)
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

/// Grava em outro fio, porque o disco pode demorar. `amanheceu` guarda antes a de ontem.
pub fn gravar_vila(m: &Mundo, amanheceu: bool) -> JoinHandle<Result<(), String>> {
    let texto = m.salvar();
    std::thread::spawn(move || {
        if amanheceu {
            let _ = std::fs::copy(pasta().join(VILA), pasta().join(ONTEM));
        }
        // O sistema põe um "(os error 5)" no fim da frase, que não diz nada a quem joga.
        gravar(VILA, &texto).map_err(|e| e.to_string().split(" (os error").next().unwrap_or_default().to_string())
    })
}
/// `None` se não há partida; `Err` se nem a de hoje nem a de ontem abrem.
pub fn abrir_vila(moldes: &Moldes) -> Option<Result<Mundo, String>> {
    let mut erro = None;
    for nome in [VILA, ONTEM] {
        let Ok(t) = std::fs::read(pasta().join(nome)) else { continue };
        match Mundo::abrir(&String::from_utf8_lossy(&t), moldes.clone()) {
            Ok(mut m) => {
                if nome == ONTEM {
                    m.eventos.push(Evento::Aviso { texto: "A vila de hoje não abriu. Esta é a de ontem.".into(), tom: Tom::Perigo });
                }
                return Some(Ok(m));
            }
            Err(e) => erro = erro.or(Some(Err(e))),
        }
    }
    erro
}
/// Vila nova não apaga a antiga: ela e a cópia de ontem ficam guardadas com outro nome.
pub fn aposentar_vila() {
    for nome in [ONTEM, VILA] {
        if let Some(livre) = (1..).map(|k| pasta().join(format!("vila-anterior-{k}.json"))).find(|p| !p.exists()) {
            let _ = std::fs::rename(pasta().join(nome), livre);
        }
    }
}
/// O que o título mostra da partida guardada. Se nenhuma cópia abre, o jogador fica sabendo.
pub fn resumo() -> Option<Resumo> {
    // Moldes de mentira bastam: daqui só saem o dia e quantos moram lá, e os de verdade ainda não foram lidos.
    match abrir_vila(&Moldes::de_teste())? {
        Ok(m) => Some(Resumo { dia: m.dia, moradores: m.gnomos.len() as u32 }),
        Err(e) => {
            let onde = pasta().join(VILA);
            crate::avisar(&format!("A vila guardada não abriu: {e}.\n\nO arquivo continua em {}. Começar uma vila nova não apaga ele.", onde.display()));
            None
        }
    }
}

/// `None` = primeira vez que o jogo abre.
pub fn opcoes() -> Option<Opcoes> {
    std::fs::read_to_string(pasta().join("opcoes.json")).ok().and_then(|t| serde_json::from_str(&t).ok())
}
pub fn gravar_opcoes(o: &Opcoes) {
    if let Ok(t) = serde_json::to_string_pretty(o) {
        let _ = gravar("opcoes.json", &t);
    }
}

#[cfg(test)]
mod testes {
    use super::*;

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
        std::fs::write(pasta().join(ONTEM), "").unwrap();
        assert_eq!(dia(), Some(None));
        aposentar_vila();
        assert_eq!(dia(), None);
        assert_eq!(std::fs::read_to_string(pasta().join("vila-anterior-2.json")).unwrap(), "{\"dia\":");
        // Segunda cópia aberta: a trava só solta quando a primeira fecha.
        let trava = trancar();
        assert!(trava.as_ref().is_some_and(Option::is_some) && trancar().is_none());
        drop(trava);
        assert!(trancar().is_some());
        std::fs::remove_dir_all(pasta()).unwrap();
    }
}
