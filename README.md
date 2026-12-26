# Bora, Gnomo!

Eles só trabalham se você cutucar. Você é uma mão que desce do céu e tenta fazer uma vila de gnomos
preguiçosos sobreviver à noite.

[![Cenas do jogo: predinho de caixinhas, casa enfeitada, neve, formigas, sopa na panela e ladrão na estaca](docs/amostra.webp)](../../raw/main/docs/filme.mp4)

Estas cenas são do [filme da versão 1.2.0](../../raw/main/docs/filme.mp4), de 1 minuto e 49 segundos, com o som do jogo. O
navegador baixa o arquivo.

Feito em Rust, sem motor pronto. Modelos, texturas, animação, música e efeitos saem de código: não há
nenhum arquivo de arte no projeto, só as duas fontes das letras.

## Instalar

Os instaladores estão na [página de versões](../../releases/latest).

### Windows 10 ou 11

1. Baixe e abra o arquivo que termina em `-windows.exe`. Ele não pede senha de administrador.
2. Se aparecer "O Windows protegeu o computador", clique em **Mais informações** e depois em **Executar assim
   mesmo**. O aviso sai porque o instalador não tem assinatura paga.

### Linux Mint 21 e 22, e LMDE 7

1. Baixe o arquivo que termina em `.deb`.
2. Dê dois cliques nele e mande instalar. Pelo terminal, na pasta em que ele está:

```sh
sudo apt install ./bora-gnomo_*_amd64.deb
```

O jogo aparece no menu, em Jogos. Serve também para Ubuntu 22.04 em diante.

Nos dois, o jogo pede placa de vídeo com Vulkan (no Windows, DirectX 12 também serve). Na primeira vez ele
esculpe os modelos, em uns 20 segundos.

## Jogar

![A vila de dia, com o jogo rodando](docs/pesquisa/fotos/jogo_dia.jpg)

| Com a mão | Teclado |
|---|---|
| Clique: cutuca gnomo, ladrão e inseto, e abre a ficha do lugar | `WASD` ou setas: anda pela vila |
| Segure e solte: pega o gnomo e põe em outro posto | `Q` e `E`: gira a câmera, ou o que está na mão; `R`: um quarto de volta |
| Solte com a mão em movimento: arremessa | `B`: rolo de obras; `L`: livro; `P`: panela |
| Arraste o chão: anda; roda: aproxima | `T`: arruma a vila; `X`: tira o enfeite da mão |
| Botão direito à noite: solta um vaga-lume | `Z`: desfaz; `Shift` + `Z`: refaz; `Ctrl`: o pincel faz o contrário |
| | `Espaço`: pausa (arrumando, para só o tempo); `N`: pula noite calma |
| | `F`: modo foto; `F11`: tela cheia; `Esc`: volta |

Tela de toque também serve: o dedo faz as vezes do botão esquerdo. Só abre uma cópia do jogo por vez.

Lenheiro, lata e casas sobem de nível, e caixinha em cima de caixinha vira predinho. Cada casa ganha a sua cor e os seus
enfeites, e passa a cara para outra com um clique. Com `T` quase tudo muda de lugar, e dá para abrir caminho e levantar
morro. `Z` desfaz. Onde a coisa fica conta: lata perto do riacho cresce mais, casa com enfeite em volta acorda de bom
humor. Com a obra na mão, o chão mostra onde ela rende mais.

Chuva, neve e inseto vêm da mata. Não gosta de inseto? Nas opções dá para deixar todos longe. Da mata vem também o que vai na
panela: são dez sopas para descobrir, e nem todas ajudam.

![A mesma vila num dia de neve, com o predinho de caixinhas](docs/pesquisa/fotos/vila_neve.jpg)

De noite, o bando das meias vem roubar. Ladrão pego vai para a estaca: os gnomos amarram, batem, jogam gasolina e
soltam. Clique nele e você bate também.

![A vila de noite](docs/pesquisa/fotos/vila_noite.jpg)

## Onde fica a partida

O jogo grava sozinho ao amanhecer, ao trocar de janela e ao sair. No Windows, tudo fica na pasta `dados`, ao lado do programa
(instalado, em `%LOCALAPPDATA%\Programs\Bora Gnomo\dados`), ou em `%APPDATA%\Bora, Gnomo!`, se ali não der para gravar. No
Linux, em `~/.local/share/bora-gnomo`. Desinstalar não apaga a partida.

- `vila.json`: a partida. `vila-ontem.json` é a do amanhecer anterior: entra no lugar se a de hoje não abrir. Se a de hoje
  abrir depois, é ela que vale.
- `vila-anterior-1.json`, `-2`…: as vilas que você deixou para começar outra. Cada uma deixa duas: a cópia do dia
  anterior e, com o número seguinte, a última. Para voltar a ela, feche o jogo, tire dali o `vila.json` e dê esse nome à última.
  Também fica ali a vila que o sistema não deixou ler: a nova não passa por cima dela.
- `opcoes.json` e a pasta `fotos`, do modo foto.
- O resto são os modelos já esculpidos. Se apagar, o jogo esculpe de novo ao abrir.

## O que tem aqui

- [docs/filme.mp4](../../raw/main/docs/filme.mp4): o filme da versão 1.2.0, gravado pelo robô, com o som do jogo.
- [docs/pesquisa](docs/pesquisa): o quadro de pesquisa e conceito. Abra o `index.html` no navegador.
- [docs/01-analise-do-video.md](docs/01-analise-do-video.md): como o jogo do vídeo foi feito.
- [docs/02-guia-da-forja.md](docs/02-guia-da-forja.md): como se esculpe uma peça por código.
- [docs/03-desenho-do-jogo.md](docs/03-desenho-do-jogo.md): as regras, os números e o motivo de cada um.
- [instalador](instalador): o que monta e prova os instaladores.

| Pasta em `crates` | O que faz |
|---|---|
| `forja` | Escultura: volumes, costura, corda, telha, textura |
| `casas` `postos` `praca` `mata` `quintal` `engenhocas` `gente` `letreiro` | As peças |
| `gestos` | Animação dos gnomos e dos ladrões, a 12 quadros por segundo |
| `motor` | Desenho na placa de vídeo (Vulkan, com DirectX 12 de reserva) |
| `simula` | As regras da vila, sem nada de tela |
| `som` | Música, efeitos e a fala dos gnomos |
| `tela` `painel` | Interface de costura |
| `jogo` | Junta tudo |
| `vitrine` | Só para ver uma peça enquanto se esculpe |

## Mexer no código

Pede [Rust](https://rustup.rs) 1.91 ou mais novo. No Linux, também `sudo apt install build-essential pkg-config libasound2-dev`.

```sh
cargo test --workspace
cargo build --release -p jogo
```

O programa sai em `target/release`. Os testes da interface abrem a placa de vídeo; num computador sem ela, ligue antes a
variável `ACEITA_PLACA_SIMULADA`.

O próprio jogo se fotografa e se joga sozinho, sem abrir janela. É assim que se confere uma mudança:

```sh
bora-gnomo --foto vila.png --dia 6 --hora 11
bora-gnomo --robo fotos-do-robo
```

Com `--grava` o robô também confere a vila guardada: disco que recusa, arquivo estragado, arquivo que não se deixa ler. Ele joga
na pasta `dados`, e a vila que estiver lá fica com outro nome.

As fotos do quadro também saem daí. Se a cara do jogo mudar, isto refaz todas em uns 3 minutos (pede Node e
ffmpeg, e o programa em `pronto/`):

```sh
node docs/pesquisa/fotos.mjs tudo
```

Para publicar uma versão: suba o número em `Cargo.toml`, escreva `instalador/NOVIDADES.md` e envie a etiqueta
`v` com o mesmo número. O GitHub compila, instala e joga nos dois sistemas antes de publicar.

## Licenças

As letras são Londrina Solid e Overlock, as duas com licença aberta (SIL OFL). Elas e as bibliotecas usadas
estão em [instalador/LICENCAS.txt](instalador/LICENCAS.txt), que vai junto na instalação.
