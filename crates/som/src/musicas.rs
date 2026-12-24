//! As seis músicas da vila, compostas aqui mesmo. Todas saem do mesmo canto: o chamado "Bora, gnomo!"
//! (ré, si, mi, ré) e a resposta preguiçosa, "só mais um pouquinho" (dó, dó, si, lá).
use crate::Musica;
use crate::instrumentos::Inst::*;
use crate::partitura::Peca;

pub fn peca(m: Musica) -> Peca {
    match m {
        Musica::Titulo => titulo(),
        Musica::Manha => manha(),
        Musica::Servico => servico(),
        Musica::Tarde => tarde(),
        Musica::Noite => noite(),
        Musica::Perigo => perigo(),
    }
}

/// Semitons acima do escrito em que cada música soa: os efeitos afinados acompanham.
pub fn tom(m: Musica) -> f32 {
    match m {
        Musica::Manha => 2.0,
        Musica::Tarde => -2.0,
        _ => 0.0,
    }
}

/// Acalanto em três: caixinha de música perto da lareira. No fim a corda acaba e alguém dá corda de novo.
fn titulo() -> Peca {
    let mut p = Peca::nova("Acalanto da Vila", 3.0, 84.0, tom(Musica::Titulo), -1.0);
    p.canal(Caixinha, 0.0, 0.18, 0.35).canal(Kalimba, -2.0, 0.32, 0.25).canal(Pifano, -6.5, -0.2, 0.40).canal(Assobio, -8.0, 0.28, 0.45);
    p.canal(Violao, -5.0, -0.28, 0.18).canal(Sanfona, -15.0, 0.4, 0.3).canal(Baixo, -2.0, 0.0, 0.06).canal(Fogo, -13.0, 0.0, 0.0).canal(Catraca, -13.0, 0.18, 0.2);
    let canto = "D5 - B4 | E5 - D5 | C5 C5/B4 A4 | B4 A4 - | D5 - B4 | G5 - E5 | D5 D5/C5 B4/A4 | B4 G4 -";
    p.parte("G | C/G | G | D7");
    p.toca(Caixinha, 0.75, "D5 G5 B5 D6 B5 G5 | E5 G5 C6 E6 C6 G5 | D5 G5 B5 D6 B5 G5 | C5 F#5 A5 D6 A5 F#5");

    p.parte("G | C | Am7 | D7 | G | C | D7 | G");
    p.toca(Caixinha, 0.95, canto);
    p.toca(Violao, 0.7, "b 2 3 4 3 2");

    p.parte("G | D/F# | Am/E | D7 | G/B | C | D7 | G");
    p.toca(Kalimba, 1.0, canto);
    p.toca(Caixinha, 0.55, ". . . . . . | . . . F#5 A5 D6 | - - . . . . | . . . C5 D5 F#5 | G5 - - . . . | . . . E5 G5 C6 | - - - A5 F#5 - | G5 - - . . .");
    p.toca(Violao, 0.65, "b 2 3 4 3 2");
    p.toca(Baixo, 0.7, "G2 - - | F#2 - - | E2 - - | D2 - - | B2 - - | C3 - - | D3 - - | G2 - -");

    p.parte("C | D/C | Bm7 | Em | C | G/B | Am7 | D7");
    p.toca(Pifano, 0.8, "E5 - G5 | F#5 - -/E5 | D5 - F#5 | E5 - -/D5 | C5 D5 E5 | D5 - G4 | A4 - G4 | A4 C5 E5");
    p.toca(Kalimba, 0.5, ". . . . . . | . . 4 . 3 . | . . . . . . | . . 4 . 3 2");
    p.toca(Violao, 0.7, "b 2 3 4 3 2");
    p.toca(Baixo, 0.7, "C3 - - | C3 - - | B2 - - | E2 - - | C3 - - | B2 - - | A2 - - | D2 - -");
    p.toca(Sanfona, 0.6, "1+2+3 - -");

    p.parte("G | C | Am7 | D7 | G/B | C | D7 | G");
    p.toca(Assobio, 0.75, "D6 - B5 | E6 - D6 | C6 C6/B5 A5 | B5~ A5 - | D6 - B5 | G6 - E6 | D6 D6/C6 B5/A5 | B5~ G5 -");
    p.toca(Kalimba, 0.8, canto);
    p.toca(Caixinha, 0.45, "1 2 3 4 3 2");
    p.toca(Violao, 0.65, "b . 2+3 . 4 .");
    p.toca(Baixo, 0.75, "G2 - - | C3 - B2 | A2 - - | D3 - C3 | B2 - - | C3 - - | D3 - D2 | G2 - -");
    p.toca(Sanfona, 0.65, "1+2+3 - -");

    p.parte("G | G");
    p.toca(Caixinha, 0.65, "D5 G5 B5 D6 B5 G5 | D5 . . . . .");
    p.toca(Violao, 0.5, "b . . 3+4 - - | . . . . . .");
    p.toca(Catraca, 0.8, ". . . | . x -");
    p.andamento(35.0, 1.0).andamento(37.0, 0.6);
    p.fundo(Fogo, 0.75, 1.3);
    p
}

/// Ciranda de quem abre a janela: viola ponteada, pífano e roda de palmas no fim.
fn manha() -> Peca {
    let mut p = Peca::nova("Ciranda do Orvalho", 4.0, 108.0, tom(Musica::Manha), -0.9);
    p.balanco(1.0, 0.53);
    p.canal(Pifano, -5.0, -0.15, 0.30).canal(Assobio, -7.0, 0.35, 0.35).canal(Viola, -5.0, 0.30, 0.18).canal(Violao, -8.0, -0.35, 0.15).canal(Marimba, -5.0, -0.4, 0.2);
    p.canal(Baixo, -2.0, 0.0, 0.05).canal(Sanfona, -15.0, -0.3, 0.25).canal(Zabumba, -3.0, 0.05, 0.1).canal(Ganza, -15.0, 0.4, 0.12).canal(Palmas, -7.0, -0.1, 0.35).canal(Triangulo, -15.0, 0.45, 0.2);
    let canto = "E5 - D5 - . . B4 D5 | E5 - C5 - . . A4 C5 | D5 - B4 A4 G4 - A4 B4 | A4 - - - . . D5 B4 \
        | E5 - D5 - . . B4 D5 | G5 - E5 - . . E5 G5 | F#5 - D5 E5 F#5 - A5 F#5 | G5 - - - . . D5 B4";
    let ponteio = "b . 2 3 . 2 3 4 . 3 . 2 b . 3 2";
    // Na última vez o canto acaba na tônica, sem chamar a volta.
    let fim = &canto.replacen("G5 - - - . . D5 B4", "G5 - - - . . . .", 1);
    p.parte("G | C/G | G | D7/G");
    p.toca(Viola, 0.95, "G3 D4 G4 B4 D5 B4 G4 D4 | G3 E4 G4 C5 E5 C5 G4 E4 | G3 D4 G4 B4 D5 B4 G4 D4 | G3 D4 F#4 C5 D5 C5 . .");
    p.toca(Pifano, 0.8, ". . . . . . . . | . . . . . . . . | . . . . . . . . | . . . . . . D5 B4");

    p.parte("G | C | G | D7 | G | C | D7 | G");
    p.toca(Pifano, 0.9, canto);
    p.toca(Viola, 0.7, ponteio);
    p.toca(Baixo, 0.8, "b - . b f - . .");
    p.toca(Ganza, 0.8, "x? x x! x");

    p.parte("G | C | G | D7 | G | C | D7 | G");
    p.toca(Pifano, 0.9, canto);
    p.dupla(Assobio, 0.75, 2, canto);
    p.toca(Marimba, 0.75, ". . . . 3 2 . . | . . . . 3 1 . . | . . . . . . . . | . . 2 3 1 2 . .");
    p.toca(Viola, 0.65, ponteio);
    p.toca(Baixo, 0.85, "b - . b f - b .");
    p.toca(Zabumba, 0.75, "O . . x . . o .");
    p.toca(Ganza, 0.8, "x? x x! x");

    p.parte("F | C | G7 | G7 | F | C | Am7 | D7");
    let volta = "C5 - A4 C5 F5 - C5 A4 | G4 - C5 E5 D5 C5 - - | B4 - D5 G5 F5 - D5 B4 | G4 - - - . . . . \
        | C5 - A4 C5 F5 - C5 A4 | E5 - D5 C5 G4 - C5 D5 | E5 - C5 A4 C5 - E5 C5 | D5 - - - . . . .";
    p.toca(Viola, 1.05, volta);
    p.dupla(Viola, 0.8, -2, volta);
    p.toca(Pifano, 0.8, ". . . . . . . . | . . . . . . . . | . . . . . . . . | . . . . D5 B4 E5 D5 | . . . . . . . . | . . . . . . . . | . . . . . . . . | . . . . . . D5 B4");
    p.toca(Violao, 0.7, "b . *' . b . *' *'?");
    p.toca(Baixo, 0.8, "b - . . f - . f");
    p.toca(Ganza, 0.7, "x? x x! x");
    p.toca(Triangulo, 0.8, "O . . . . . x .");

    p.parte("G | C | G | D7 | G | C | D7 | G");
    p.toca(Pifano, 0.95, fim);
    p.dupla(Assobio, 0.75, 2, fim);
    p.toca(Marimba, 0.75, ". . . . 3 2 . . | . . . . 3 1 . . | . . . . . . . . | . . 2 3 1 2 . .");
    p.toca(Sanfona, 0.7, "1+2+3 - - -");
    p.toca(Viola, 0.65, ponteio);
    p.toca(Baixo, 0.9, "b - . b f - b .");
    p.toca(Zabumba, 0.8, "O . . x . . o .");
    p.toca(Ganza, 0.8, "x? x x! x");
    p.toca(Palmas, 0.75, ". x . x");
    p
}

/// O xote do trabalho: o chamado, a preguiça, as palmas cobrando, e no meio um cochilo coletivo.
fn servico() -> Peca {
    let mut p = Peca::nova("Xote do Bora", 2.0, 78.0, tom(Musica::Servico), -3.4);
    p.balanco(0.5, 0.57);
    p.canal(Sanfona, -3.0, 0.12, 0.18).canal(Pifano, -6.0, -0.3, 0.28).canal(Assobio, -9.0, 0.35, 0.35).canal(Viola, -4.0, -0.4, 0.14).canal(Baixo, 0.0, 0.0, 0.04);
    p.canal(Zabumba, 0.0, 0.0, 0.1).canal(Triangulo, -7.0, 0.4, 0.12).canal(Ganza, -16.0, -0.4, 0.1).canal(Palmas, -5.0, -0.15, 0.4).canal(Coro, -7.0, 0.1, 0.45).canal(Estalo, -10.0, 0.3, 0.3);
    let canto = "D5 B4/E5 -/D5 - | - . . . | C5/C5 B4/A4 B4 - | A4 - . . | D5 B4/G5 -/E5 - | - . . . | D5/D5 C5/B4 A4 - | G4 - . .";
    let baixo = "G2 - . B2 D3 - . . | G2 - . D2 G2 - A2 B2 | C3 - . E3 G2 - . . | D3 - . C3 A2 - F#2 - \
        | G2 - . B2 D3 - . B2 | C3 - . G2 C3 - C#3 - | D3 - . A2 D3 - E3 F#3 | G3 - . D3 G2 - . .";
    let (zabumba, ferro, chop) = ("O . x o O . x .", "x? x? O x? x? x? O x?", ". . *' . . . *' .");
    let cobranca = ". . . . | . x x/x x | . . . . | . . . .";
    p.parte("G7 | C | G7 | D7");
    p.toca(Viola, 1.0, "G4/B4 D5/F5 -/D5 B4 | C5/E5 G5/E5 -/D5 C5 | G4/B4 D5/F5 -/D5 B4 | A4/C5 B4/A4 G4/F#4 D4");
    p.toca(Baixo, 0.85, "G2 - . . . . . . | C3 - . . . . . . | G2 - . . . . . . | D3 - . . D2 - . .");
    p.toca(Triangulo, 0.8, ". . . . | . . . . | x? x? O x? x? x? O x? | x? x? O x? x? x? O x?");
    p.toca(Zabumba, 0.7, ". . . . . . . . | . . . . . . . . | . . . . . . . . | . . . . o . o o");

    p.parte("G | G | C | D7 | G | C | D7 | G");
    p.toca(Sanfona, 0.95, canto);
    p.toca(Palmas, 0.75, cobranca);
    p.toca(Viola, 0.7, chop);
    p.toca(Baixo, 0.9, baixo);
    p.toca(Zabumba, 0.8, zabumba);
    p.toca(Triangulo, 0.8, ferro);

    p.parte("G | G | C | D7 | G | C | D7 | G");
    p.toca(Sanfona, 0.95, canto);
    p.toca(Pifano, 0.8, ". . . . | . B4/D5 E5/D5 B4/G4 | . . . . | . . ./D5 C5/A4 | . . . . | . E5/G5 A5/G5 E5/C5 | . . . . | . B4/D5 G5 -");
    p.toca(Viola, 0.7, chop);
    p.toca(Baixo, 0.9, baixo);
    p.toca(Zabumba, 0.85, zabumba);
    p.toca(Triangulo, 0.85, ferro);
    p.toca(Ganza, 0.8, "x? x x! x");

    p.parte("F | C | G | G | F | C | D7 | D7");
    p.toca(Pifano, 0.95, "A5 - G5/F5 - | G5 - E5/C5 - | D5 -/E5 D5/B4 - | G4/B4 D5 - . | A5 - G5/F5 - | G5 - E5/G5 - | F#5 -/G5 A5/F#5 - | D5 - . .");
    p.toca(Assobio, 0.7, "A5 - G5/F5 - | G5 - E5/C5 - | D5 -/E5 D5/B4 - | . . . . | A5 - G5/F5 - | G5 - E5/G5 - | F#5 -/G5 A5/F#5 - | D5 - . .");
    p.toca(Sanfona, 0.45, ". 1+2+3' . 1+2+3'");
    p.toca(Viola, 0.65, ". . 2 3 4 3 2 3");
    p.toca(Baixo, 0.9, "F2 - . A2 C3 - . . | C3 - . G2 E2 - . . | G2 - . B2 D3 - . B2 | G2 - . D3 G2 - . . | F2 - . A2 C3 - . . | C3 - . G2 C3 - C#3 - | D3 - . A2 D3 - . . | D3 - C3 - A2 - F#2 -");
    p.toca(Zabumba, 0.8, "O . . o O . x .");
    p.toca(Triangulo, 0.85, ferro);
    p.toca(Ganza, 0.8, "x? x x! x");

    // Breque: a banda inteira pega no sono, e o triângulo é o único que não percebeu.
    p.parte("G | C | G | D7");
    p.toca(Sanfona, 0.8, "D5 - G4~ - | E3+G3? - - . | . . . . | . . . .");
    p.toca(Assobio, 0.8, ". . . . | . . E6 A5~ | . . . . | . . . .");
    p.toca(Zabumba, 0.7, "O . . . | . . . . | . . . . | . . . .");
    p.toca(Triangulo, 0.9, ". . . . | . . . . | . . O . | . . . .");
    p.toca(Palmas, 0.95, ". . . . | . . . . | . . . . | x . x/x x");
    p.toca(Coro, 0.9, ". . . . | . . . . | . . . . | . . . D5'!");

    p.parte("G | G | C | D7 | G | C | D7 | G");
    p.toca(Sanfona, 1.0, canto);
    p.dupla(Pifano, 0.8, 2, "D5 B4/E5 -/D5 - | - . . . | C5/C5 B4/A4 B4 - | A4 - . . | D5 B4/G5 -/E5 - | - . . . | D5/D5 C5/B4 A4 - | B4 - . .");
    p.toca(Coro, 0.7, ". . . . | . D5' D5'/D5' D5' | . . . . | . . . . | . . . . | . E5' E5'/E5' E5' | . . . . | . . . .");
    p.toca(Palmas, 0.8, cobranca);
    p.toca(Viola, 0.75, chop);
    p.toca(Baixo, 0.95, baixo);
    p.toca(Zabumba, 0.9, zabumba);
    p.toca(Triangulo, 0.9, ferro);
    p.toca(Ganza, 0.85, "x? x x! x");

    p.parte("F | C | D7 | G");
    p.toca(Pifano, 0.95, "A5 - G5/F5 - | G5 - E5/C5 - | F#5 -/G5 A5/F#5 - | G5 - . .");
    p.toca(Assobio, 0.7, "A5 - G5/F5 - | G5 - E5/C5 - | F#5 -/G5 A5/F#5 - | G5 - . .");
    p.toca(Sanfona, 0.5, ". 1+2+3' . 1+2+3'");
    p.toca(Viola, 0.7, ". . 2 3 4 3 2 3");
    p.toca(Baixo, 0.9, "F2 - . A2 C3 - . . | C3 - . G2 E2 - . . | D3 - . A2 D3 - E3 F#3 | G3 - . D3 G2 - . .");
    p.toca(Zabumba, 0.85, "O . . o O . x .");
    p.toca(Triangulo, 0.85, ferro);
    p.toca(Ganza, 0.8, "x? x x! x");

    // A resposta vai ficando para trás, cada vez de mais longe.
    p.parte("D7 | G | D7 | G");
    p.toca(Sanfona, 0.8, "D5/D5 C5/B4 A4 - | G4 - . . | . . . . | . . . .");
    p.toca(Pifano, 0.65, ". . . . | . . . . | D5/D5 C5/B4 A4 - | G4 - . .");
    p.toca(Viola, 0.6, chop);
    p.toca(Baixo, 0.8, "D3 - . A2 D3 - . . | G2 - . D3 G2 - . . | D3 - . A2 D3 - . . | G2 - . . . . . .");
    p.toca(Zabumba, 0.65, "O . x o O . x . | O . x o O . x . | O . x o O . x . | O . . . . . . .");
    p.toca(Triangulo, 0.75, ferro);
    p.toca(Estalo, 0.8, ". . . . | . x . x | . . . . | . x . x");
    p
}

/// Toada de rede: duas violas em terças, tarde caindo.
fn tarde() -> Peca {
    let mut p = Peca::nova("Toada da Rede", 4.0, 76.0, tom(Musica::Tarde), -1.2);
    p.canal(Viola, -1.0, 0.18, 0.25).canal(Violao, -4.5, -0.3, 0.18).canal(Sanfona, -7.0, -0.1, 0.30).canal(Baixo, -0.5, 0.0, 0.05).canal(Kalimba, -6.0, 0.42, 0.35);
    p.canal(Pifano, -11.0, -0.35, 0.45).canal(Zabumba, -5.0, 0.0, 0.1).canal(Ganza, -18.0, 0.35, 0.15);
    let dedos = "b . 2 3 4 3 2 3 b . 2 3 4 3 2 3";
    p.parte("G D7/F# | Em7 D7");
    p.toca(Violao, 0.9, dedos);
    p.toca(Kalimba, 0.6, ". . . . . . . . | . . . . . 4 3 4");

    let canto = "D5 - - B4 E5 - D5 - | B4 - - - . B4 C5 D5 | E5 - - D5 C5 - A4 C5 | B4 - D5 - A4 - - .";
    p.parte("G D7/F# | Em7 G7/D | C Cm6 | G/B D7");
    p.toca(Viola, 1.0, canto);
    p.dupla(Viola, 0.75, -2, canto);
    p.toca(Violao, 0.7, dedos);
    p.toca(Baixo, 0.8, "G2 - F#2 - | E2 - D2 - | C3 - C3 - | B2 - D2 -");

    let resposta = "D5 - - B4 E5 - D5 - | G5 - - - . G5 F5 E5 | E5 - - D5 C5 - D5 Eb5 | D5 - C5 A4 G4 - - -";
    p.parte("G D7/F# | Em7 G7/D | C Cm6 | D7 G");
    p.toca(Viola, 1.0, resposta);
    p.dupla(Viola, 0.75, -2, resposta);
    p.toca(Violao, 0.75, dedos);
    p.toca(Baixo, 0.85, "G2 - F#2 - | E2 - D2 - | C3 - C3 - | D3 - G2 -");
    p.toca(Ganza, 0.8, "x? x x! x x? x x! x");
    p.toca(Zabumba, 0.7, "O . . . . . o .");

    p.parte("Em B7/D# | Em7/D A7/C# | C G/B | Am7 D7 | Em B7/D# | Em7/D A7/C# | C Cm6 | G/D D7");
    p.toca(Sanfona, 0.85, "G5 - F#5 E5 F#5 - - B4 | E5 - D5 E5 C#5 - - A4 | C5 - - E5 D5 - - B4 | C5 - B4 A4 D5 - - - \
        | G5 - F#5 E5 F#5 - - D#5 | E5 - - G5 E5 - - C#5 | E5 - D5 C5 Eb5 - D5 C5 | B4 - - D5 A4 - - .");
    p.toca(Violao, 0.75, dedos);
    p.toca(Viola, 0.5, ". . . . . . . . | . . . . . . . . | . . . . . . . . | . . . . . D5 E5 F#5 | G5 - . . . . . . | . . . . . . . . | . . . . . . . . | . . . . . . . .");
    p.toca(Baixo, 0.85, "E3 - D#3 - | D3 - C#3 - | C3 - B2 - | A2 - D3 - | E3 - D#3 - | D3 - C#3 - | C3 - C3 - | D3 - D2 -");
    p.toca(Ganza, 0.8, "x? x x! x x? x x! x");
    p.toca(Zabumba, 0.7, "O . . . . . o .");

    p.parte("G D7/F# | Em7 G7/D | C Cm6 | D7 G");
    p.toca(Viola, 1.0, resposta);
    p.dupla(Viola, 0.75, -2, resposta);
    p.toca(Kalimba, 0.7, ". . . . . . . . | . . . B5 G5 D5 . . | . . . . . . . . | . . . . . B4 D5 G5");
    p.toca(Pifano, 0.65, ". . . . . . . . | . . . . . . . . | G5 - - - A5 - - - | F#5 - - - G5 - - -");
    p.toca(Violao, 0.75, dedos);
    p.toca(Baixo, 0.85, "G2 - F#2 - | E2 - D2 - | C3 - C3 - | D3 - G2 -");
    p.toca(Ganza, 0.8, "x? x x! x x? x x! x");
    p.toca(Zabumba, 0.7, "O . . . . . o .");

    p.parte("C Cm6 | G");
    p.toca(Viola, 0.85, "E5 - - D5 Eb5 - - D5 | D5 - - - - - . .");
    p.dupla(Viola, 0.65, -2, "E5 - - D5 Eb5 - - D5 | D5 - - - - - . .");
    p.toca(Violao, 0.7, "b . 2 3 4 3 2 3 b . 2 3 4 3 2 3 | b . 2 3 4 - - - . . . . . . . .");
    p.toca(Baixo, 0.75, "C3 - C3 - | G2 - - .");
    p.andamento(0.0, 1.0).andamento(22.5, 1.0).andamento(24.0, 0.78);
    p
}

/// Noite em seis: kalimba de vaga-lume, violão baixinho, e o tema do sono na caixinha.
fn noite() -> Peca {
    let mut p = Peca::nova("Vaga-lume", 2.0, 50.0, tom(Musica::Noite), 0.0);
    p.canal(Kalimba, -3.0, 0.25, 0.35).canal(Violao, 0.0, -0.15, 0.30).canal(Caixinha, -4.0, 0.1, 0.5).canal(Pifano, -12.0, -0.3, 0.7).canal(Baixo, -2.0, 0.0, 0.08).canal(Ar, -15.0, 0.0, 0.0).canal(Sanfona, -17.0, -0.4, 0.4);
    let (em, c, g, d) = ("E4 B4 E5 G5 E5 B4", "C4 G4 E5 B4 E5 G4", "B3 G4 D5 B4 D5 G4", "A3 F#4 D5 A4 D5 F#4");
    let (am, bm) = ("A3 G4 C5 E5 C5 G4", "B3 F#4 D5 A4 D5 F#4");
    let chao = [em, c, g, d].join(" | ");
    let chao8 = [em, c, g, d, em, c, am, bm].join(" | ");
    let canto = "B4 - - G4 - - | C5 - - B4 - - | A4 - G4 D4 - G4 | A4 - - F#4 - - | B4 - - G4 - - | E5 - - C5 - - | C5 - B4 A4 - G4 | F#4 - - - - .";
    p.parte("Em9 | CM7 | G/B | D/F#");
    p.toca(Kalimba, 0.8, &chao);
    p.toca(Caixinha, 0.45, ". . . . . . | . . . . B6 . | . . . . . . | . . F#6 . . .");

    p.parte("Em9 | CM7 | G/B | D/F# | Em9 | CM7 | Am7 | Bm7");
    p.toca(Violao, 1.0, canto);
    p.toca(Kalimba, 0.6, &chao8);
    p.toca(Baixo, 0.75, "E2 - | C3 - | B2 - | F#2 - | E2 - | C3 - | A2 - | B2 -");

    p.parte("C | D | Bm7 | Em | C | G/B | Am7 | D7");
    p.toca(Caixinha, 0.85, "E5 - - G5 - - | F#5 - - - - E5 | D5 - - F#5 - - | E5 - - - - D5 | C5 - D5 E5 - - | D5 - - G4 - - | A4 - - G4 - - | A4 - - F#4 - -");
    p.toca(Violao, 0.55, "b 2 3 4 3 2");
    p.toca(Baixo, 0.75, "C3 - | D3 - | B2 - | E2 - | C3 - | B2 - | A2 - | D2 -");
    p.toca(Sanfona, 0.6, "1+2+3 -");

    p.parte("Em9 | CM7 | G/B | D/F# | Em9 | CM7 | Am7 | Bm7");
    p.toca(Violao, 0.9, canto);
    p.toca(Pifano, 0.7, ". . . . . . | . . . . . . | . . . . . . | . . . D5 - F#5 | G5 - - - - - | G5 - - E5 - - | E5 - - - - - | D5 - - - - .");
    p.toca(Kalimba, 0.6, &chao8);
    p.toca(Baixo, 0.75, "E2 - | C3 - | B2 - | F#2 - | E2 - | C3 - | A2 - | B2 -");

    p.parte("Em9 | CM7 | G/B | D/F#");
    p.toca(Kalimba, 0.65, &chao);
    p.toca(Violao, 0.7, "B4 - - G4 - - | - - - - . . | . . . . . . | . . . . . .");
    p.toca(Caixinha, 0.45, ". . . . . . | . . E6 . . . | . . . . . D6 | . . . . . .");
    p.toca(Baixo, 0.6, "E2 - | C3 - | B2 - | F#2 -");
    p.fundo(Ar, 0.8, 0.0);
    p
}

/// Na ponta do pé: pizzicato, estalo de dedo e silêncio. Medo de desenho animado.
fn perigo() -> Peca {
    let mut p = Peca::nova("Pé ante Pé", 4.0, 112.0, tom(Musica::Perigo), -1.0);
    p.balanco(1.0, 0.56);
    p.canal(Pizz, 0.0, 0.15, 0.25).canal(Baixo, 0.5, -0.05, 0.10).canal(Marimba, -4.5, -0.35, 0.25).canal(Sanfona, -8.0, 0.3, 0.3).canal(Estalo, -7.0, 0.35, 0.4).canal(Tique, -12.0, -0.45, 0.2);
    p.canal(Zabumba, -4.0, 0.0, 0.15).canal(Triangulo, -8.0, 0.3, 0.4).canal(Assobio, -13.0, 0.3, 0.5).canal(Kalimba, -7.0, 0.45, 0.3);
    let canto = "B4' . G4' . C5' . B4' . | . . . . E5'/F5' E5' D#5' E5' | C5' . A4' . D5' . C5' . | . . . . F#5'/G5' F#5' E5' D#5' \
        | B4' . G4' . E5' . B4' . | . . . . G4'/Bb4' A4' G4' E4' | A4' . C5' . B4' . D#5' . | E5'! . . . . . . .";
    let pes = "E2' . B2' . E2' . B2' . | E2' . B2' . D#2' . D2' . | A2' . E3' . A2' . E2' . | B2' . F#2' . B2' . A2' . \
        | G2' . B2' . E2' . D2' . | C3' . G2' . C3' . G2' . | F#2' . A2' . B2' . B2' . | E2' . B2' . E2' . . .";
    p.parte("Em | Em | Em | B7");
    p.toca(Baixo, 0.85, "E2' . . . B2' . . . | E2' . . . B2' . . . | E2' . B2' . E2' . D2' . | D#2' . F#2' . B2' . . .");
    p.toca(Tique, 0.8, "x . o . x . o .");
    p.toca(Estalo, 0.7, ". . . . . . . . | . . . . . . . . | . . x . . . x . | . . x . . . x .");

    p.parte("Em | Em | Am | B7 | Em | C7 | F#m7b5 B7 | Em");
    p.toca(Pizz, 1.0, canto);
    p.toca(Baixo, 0.95, pes);
    p.toca(Estalo, 0.8, ". . x . . . x .");
    p.toca(Tique, 0.7, "x . o . x . o .");

    p.parte("Em | Em | Am | B7 | Em | C7 | F#m7b5 B7 | Em");
    p.toca(Pizz, 1.0, canto);
    p.toca(Marimba, 0.8, ". . 2+3' . . . 2+3' . | . . 2+3' . . . . . | . . 2+3' . . . 2+3' . | . . 2+3' . . . . .");
    p.toca(Kalimba, 0.7, ". . . . . . . . | B5' . . . . . . . | . . . . . . . . | D#6' . . . . . . . | . . . . . . . . | Bb5' . . . . . . . | . . . . . . . . | . . B5' . E6' . . .");
    p.toca(Baixo, 1.0, pes);
    p.toca(Zabumba, 0.6, "o . . . o . . .");
    p.toca(Estalo, 0.85, ". . x . . . x .");
    p.toca(Tique, 0.7, "x . o . x . o .");

    p.parte("Em | F | Em | F | Am | Em | F#7 | B7");
    p.toca(Sanfona, 0.8, "G4 - - F#4 G4 - - . | A4 - - G#4 A4 - - . | B4 - - A#4 B4 - - . | C5 - - B4 C5 - - . | . . . . . . . . | . . . . . . . . | . . . . . . . . | . . . . . . . .");
    p.toca(Pizz, 1.0, ". . . . . . . E5' | . . . . . . . F5' | . . . . . . . E5' | . . . . . . . F5' | E5' . C5' . A4' . E4' . | . . . . G4'/G4' G4' F#4' E4' | F#4' . A#4' . C#5' . E5' . | D#5'! . . . . . . .");
    p.toca(Baixo, 1.0, "E2' . . E2' . . E2' . | F2' . . F2' . . F2' . | E2' . . E2' . . E2' . | F2' . . F2' . . F2' . | A2' . . A2' . . A2' . | E2' . . E2' . . E2' . | F#2' . . F#2' . . F#2' . | B2'! . . . . . . .");
    p.toca(Zabumba, 0.75, "o . . o . . o . | o . . o . . o . | o . . o . . o . | o . . o . . o . | o . . o . . o . | o . . o . . o . | o . . o . . o o | O . . . . . . .");
    p.toca(Assobio, 0.7, ". . . . . . . . | . . . . . . . . | . . . . . . . . | . . . . . . . . | . . . . . . . . | . . . . . . . . | . . . . . . . . | . . B5 - F#5~ - - .");

    p.parte("Em | B7 | Em | Em");
    p.toca(Pizz, 0.85, "B4' . G4' . C5' . B4' . | . . . . F#5'/G5' F#5' E5' D#5' | E5' . . . . . . . | . . . . . . . .");
    p.toca(Baixo, 0.85, "E2' . B2' . E2' . B2' . | B2' . F#2' . B2' . . . | E2' . . . B2' . . . | E2' . . . . . . .");
    p.toca(Estalo, 0.7, ". . x . . . x . | . . x . . . x . | . . . . . . . . | . . . . . . . .");
    p.toca(Tique, 0.75, "x . o . x . o .");
    p.toca(Triangulo, 0.9, ". . . . . . . . | . . . . . . . . | . . . . . . . . | . . . . O . . .");
    p
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::base::energia_ouvida;
    use crate::partitura::TAXA_MUSICA;

    /// Nota forte no acorde ou resolvendo por grau, alcance de cada instrumento, grave limpo, duração.
    #[test]
    fn toda_peca_esta_bem_escrita() {
        let erros: Vec<String> = Musica::TODOS.iter().flat_map(|&m| peca(m).conferir().into_iter().map(move |e| format!("{m:?}: {e}"))).collect();
        assert!(erros.is_empty(), "{erros:#?}");
        for &m in Musica::TODOS {
            let s = peca(m).duracao();
            assert!((60.0..=100.0).contains(&s), "{m:?} dura {s}");
        }
    }

    /// Volume combinado, sem estourar, centrada no zero, e a volta ao começo não estala.
    #[test]
    fn toda_musica_e_limpa_e_emenda() {
        for &m in Musica::TODOS {
            let s = crate::sintetizar_musica(m);
            let mut energia = 0.0;
            for c in 0..2 {
                let x: Vec<f32> = s.iter().map(|q| q[c]).collect();
                let n = x.len();
                let pico = x.iter().fold(0.0f32, |p, v| p.max(v.abs()));
                assert!(x.iter().all(|v| v.is_finite()) && pico < 0.86, "{m:?}: pico {pico}");
                assert!((x.iter().sum::<f32>() / n as f32).abs() < 1e-3, "{m:?}: fora do centro");
                let salto = |i: usize| (x[(i + 1) % n] - x[i % n]).abs();
                assert!(salto(n - 1) <= (n - 8000..n - 1).chain(n..n + 8000).map(salto).fold(0.0, f32::max), "{m:?}: estala na emenda");
                let e = energia_ouvida(&x, 0.4, TAXA_MUSICA);
                assert!(e.windows(25).all(|w| w.iter().any(|v| *v > 1e-6)), "{m:?}: buraco no meio");
                energia += e.iter().sum::<f32>() / e.len() as f32;
            }
            let lufs = -0.691 + 10.0 * energia.log10();
            assert!((-21.5..-18.5).contains(&lufs), "{m:?}: {lufs} LUFS");
        }
    }
}