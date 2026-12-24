# Análise do vídeo: como o jogo dos gnomos foi feito

Fontes: [vídeo principal](https://www.youtube.com/watch?v=Nt20UFmbK3I) (trecho 0:00–7:09) e
[vídeo sobre a ferramenta de modelagem](https://www.youtube.com/watch?v=x0QeEkXwP9w), ambos do canal MagmaDev.
Os números abaixo foram lidos na tela do vídeo.

## 1. O processo, na ordem em que ele fez

1. **Ideia em uma frase.** "Gnomos preguiçosos": o jogador é uma espécie de deus que precisa fazê-los trabalhar.
2. **Pesquisa antes de código.** Jogos parecidos, mecânicas extraídas de cada um, painel visual, notas de mercado e
   um veredito do que o jogo é e do que ele não é. A primeira pesquisa saiu do assunto e foi refeita.
3. **Modelos 100% por código.** Nada de gerador de 3D por IA. Seis agentes trabalharam só nisso.
4. **Texturas e imagens-guia** com gerador de imagem; **música** composta por código; **163 efeitos** gerados.
5. **Motor, jogo, telas e testes** em C++ puro, sem engine pronta.
6. **Revisão automática.** Partidas jogadas por robô, comparação de imagens antes/depois, medição de cintilação com a
   câmera parada e tempo de quadro medido sem trava de vídeo.

## 2. Onde foi o esforço

| Etapa | Parte do esforço |
|---|---|
| Modelos 3D | 55% |
| Motor, jogo, telas e testes | 14% |
| Resumos e coordenação | 8% |
| Pesquisa, direção de arte e texturas | 5% |
| Músicas, arte da interface, efeitos e consertos | 18% |

Leitura: **o visual vem da modelagem**, não do motor. Mais da metade do trabalho foi construir peça por peça.

## 3. Como funciona a ferramenta de modelagem dele

- Cada modelo é um **script curto** que chama uma **biblioteca pronta** (construtor de peças, validação de geometria,
  mapeamento e pintura). O script é pequeno porque a biblioteca carrega o trabalho repetido.
- Uma pasta por modelo, com um arquivo de especificação que mantém o padrão visual.
- Variações saem **copiando o script base e acrescentando peças**, para manter a família parecida.
- Textura procedural com ruído e **sombra de contato calculada** onde as peças se encostam.
- Defeitos típicos que ele encontrou: peça flutuando, peça na posição errada, sombra só em algumas faces, exagero na
  sombra de contato. A correção é editar o script e gerar de novo.

## 4. O que faz a imagem parecer uma miniatura de verdade

1. Foco estreito: perto e longe desfocados.
2. Sol baixo e quente com sombras compridas e manchas de luz entre folhas.
3. Volumes redondos e tortos, com costura, remendo e desgaste. Nenhuma quina viva.
4. Objetos humanos perdidos viram arquitetura: bota, lápis, régua, lata, carretel, botão.
5. Vegetação densa e variada no chão; neblina só no fundo.

## 5. O jogo em si

- Mão que cutuca, pega e solta. Gnomo solto num posto trabalha por um tempo e depois dá um jeito de fugir.
- Cochilo rende luz para a noite; trabalho rende material. Os dois são necessários.
- Manias por gnomo (dorminhoco, teimoso, enrolão, fujão) e envelhecimento por gerações.
- Desejos em cadeia ensinam o jogo. A noite traz ladrões por uma direção avisada antes.
- Construções liberadas por dia, incluindo as que trabalham sozinhas.

## 6. O que muda na nossa versão

| Dele | Nosso | Motivo |
|---|---|---|
| C++ | Rust | Um executável leve, sem instalar nada |
| Texturas geradas por IA | Texturas geradas por código | Custo zero e executável pequeno |
| 163 efeitos gerados por IA | Efeitos sintetizados por código | Custo zero |
| Nome, personagens e falas dele | Nome, vila, elenco e falas próprios | Dá para publicar sem conflito com o autor |
| PC forte | Vídeo integrado como alvo | Tem que rodar bem neste computador |
