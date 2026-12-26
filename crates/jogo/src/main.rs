//! Bora, Gnomo! — uma vila de gnomos preguiçosos que só trabalham se você cutucar.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod acervo;
mod atores;
mod camera;
mod cenario;
mod efeitos;
mod figuras;
mod guarda;
mod icone;
mod insetos;
mod janela;
mod jogo;
mod mao;
mod montagem;
mod prova;
mod sistema;
mod sons;
mod titulo;
mod vila;

use sistema::avisar;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(r) = prova::rodar(&args) {
        if let Err(e) = r {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return;
    }
    std::panic::set_hook(Box::new(|e| {
        let arq = guarda::pasta().join("erro.txt");
        let _ = std::fs::write(&arq, format!("{e}\n"));
        avisar(&format!("O jogo parou por um defeito. A vila está salva até o último amanhecer.\n\nO detalhe ficou em {}", arq.display()));
    }));
    let Some(_trava) = guarda::trancar() else { return avisar("O jogo já está aberto. Se não há janela dele, ele ainda está se fechando: espere uns segundos e abra de novo.") };
    if let Err(e) = janela::rodar(None) {
        avisar(&format!("Não deu para abrir o jogo: {e}"));
        std::process::exit(1);
    }
}
