Ladrão pego agora vai para a estaca. Esta versão também conserta o que podia custar a sua vila e deixa mouse, caneta, som e janela mais firmes. **Já joga? Feche o jogo e instale por cima:** a vila, as opções e as fotos continuam.

**Ladrão na estaca**

- Todo ladrão pego larga o que levava e cai no chão. Os gnomos vêm correndo, amarram ele numa estaca, batem e jogam gasolina. Depois ele foge pingando.
- Clique no ladrão amarrado e você bate também.

**A sua vila**

- Dois cliques em "Nova vila" não passam mais direto pela pergunta, e a vila antiga só sai de cena quando a abertura acaba.
- O jogo também grava quando você troca de janela. Antes, desligar o computador com ele aberto perdia tudo desde o último amanhecer.
- Se a pasta do jogo muda de permissão, a vila vai junto, em vez de sumir do título.
- A cópia de ontem não é mais trocada por uma vila estragada.
- Se o sistema não deixa ler a vila guardada, o jogo avisa, e a nova não passa por cima dela. Antes, ela podia sumir sem aviso.
- Se a placa de vídeo para de responder, a vila é gravada antes de o jogo fechar.
- Se nenhuma pasta aceita gravação, o jogo avisa ao abrir, em vez de deixar você jogar à toa.
- Se o disco recusa a gravação quando você manda fechar, o jogo não fecha: ele avisa, até no meio de uma despedida, e tenta vir para a frente, se estava minimizado ou atrás de outra janela. Só fecha sem guardar se você mandar de novo.

**Mouse, caneta e teclado**

- Clique duplo não mexe mais no painel que acabou de abrir, nem na vila atrás dele. Trocar de janela com o botão apertado também não conta como clique.
- Se você aperta Espaço enquanto clica depressa no mesmo lugar da vila, o clique que já vinha não aperta mais o botão da pausa que abriu ali.
- A mão não some mais quando você vai a outra janela e volta com o mouse parado.
- O dedo continua funcionando depois que a caneta se afasta da tela.
- As réguas das opções aceitam um toque rápido.
- Pelas setas, só um botão fica aceso por vez, e todas as opções são alcançadas.
- No modo foto aberto por cima da pausa, as teclas levam a câmera.

**Janela, som e imagem**

- A janela responde enquanto o jogo se prepara e continua viva enquanto é arrastada.
- A música não some mais no meio de uma troca.
- No Linux com dois monitores, o jogo abre no principal.
- O que aparece ou some enquanto se mexe não deixa mais rastro, e a sombra não acaba numa linha reta no meio da mata.
- Com "Movimento de massinha" desligado, os gnomos trocam de pose sem estalo. Em monitor bem largo, as árvores da beira não somem de uma vez.

**A sua vila sumiu do título na 1.0.0?** Abra esta versão antes: se o jogo só tinha trocado de pasta, ela volta sozinha. Se não voltou, feche o jogo e abra a pasta da vila. No Windows, cole `%LOCALAPPDATA%\Programs\Bora Gnomo\dados` na barra de endereço de qualquer pasta (se você escolheu outro lugar ao instalar, é a `dados` de lá). No Linux, é `~/.local/share/bora-gnomo`; a pasta `.local` fica escondida, e Ctrl+H mostra.

- **Há ali um `vila-anterior-` com um número?** Foi um clique em "Nova vila". Leve o `vila.json`, se houver um, para a área de trabalho. Depois dê o nome `vila.json` ao `vila-anterior-` de número maior (se o Windows não mostra o `.json` no fim dos nomes, escreva só `vila`). O número logo abaixo costuma ser a mesma vila, um dia antes. Se depois dela você começou mais de uma, procure nos números menores.
- **Não há, ou não era ela, e você usa Windows?** Veja se existe a pasta `%APPDATA%\Bora, Gnomo!`, que o jogo usa quando não pode gravar na outra. Se o `vila-anterior-` estiver nela, siga ali o passo de cima. Se há um `vila.json` em cada pasta, leve o de data mais nova para a área de trabalho, com o `vila-ontem.json` que estiver junto dele, e abra o jogo: a antiga volta.

**Windows 10 ou 11:** baixe o arquivo que termina em `-windows.exe` e abra. Se aparecer "O Windows protegeu o computador", clique em **Mais informações** e depois em **Executar assim mesmo**: o aviso sai porque o instalador não tem assinatura paga.

**Linux Mint 21 e 22, e LMDE 7:** baixe o arquivo que termina em `.deb` e dê dois cliques. O jogo aparece no menu, em Jogos.

Na primeira vez que abrir esta versão, o jogo esculpe os modelos de novo, em uns 20 segundos. Pede placa de vídeo com Vulkan ou, no Windows, DirectX 12.
