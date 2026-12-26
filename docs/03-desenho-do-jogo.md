# Bora, Gnomo! — desenho do jogo

Este é o documento que o código segue. Os números daqui estão em `crates/simula`, e um jogador
automático joga doze dias inteiros a cada teste para conferir se eles ainda funcionam.

## Em uma frase

**Eles só trabalham se você cutucar.** Você é o Dedo: uma mão que desce do céu e tenta fazer uma
vila de gnomos preguiçosos sobreviver à noite.

- **Gênero na loja:** colônia aconchegante em miniatura. Nunca "god game": só 14 de 252 jogos com essa
  etiqueta passaram de mil análises (5,6%), contra 13,7% das simulações de colônia na mesma régua.
- **Preço-alvo:** US$ 9,99 a 14,99 (R$ 31 a 47).
- **Tamanho de uma partida:** história em 11 dias de jogo, cerca de 60 minutos. Depois segue sem fim.

## Por que este jogo (o que a pesquisa mandou)

| Achado | O que fizemos com ele |
|---|---|
| *The King is Watching* passou de 600 mil cópias com "só trabalham sob o olhar do rei" | Aqui é o toque, não o olhar. E o gnomo responde: cada mania pede um toque diferente |
| Simulação de colônia tem a melhor taxa entre os gêneros olhados | Trabalho, estoque, obras e moradores com nome |
| "Aconchegante + construção" sobe para 23,4% | Sem derrota, sem fome mortal, sem pressa. A noite aperta, mas leva no máximo um quinto |
| Companheiro de mesa lotou: 144 lançamentos em novembro de 2026 | Fica para depois do lançamento, como modo extra |
| O maior risco dos parecidos é crescer demais | 26 lugares, 8 manias, 4 ladrões, 6 runas. E só |

## O laço

1. **Olhe.** Quem parou? O sinal está no corpo: gorro caído, martelo que não encosta, barril tremendo.
2. **Cutuque, pegue ou deixe.** Os três são certos, em horas diferentes.
3. **Gaste** o que eles juntaram em luz, cama e defesa.
4. **Segure a noite.** O que passou do cadeado do galpão está em jogo.

A tensão que sustenta tudo: **cochilo de dia vira vaga-lume, e vaga-lume acende o lampião da noite.**
Quem acorda todo mundo produz muito e passa a noite no escuro.

## O dia

Um dia dura 5 min 30 s: manhã 45 s, serviço 150 s, fim de tarde 60 s e noite 75 s.
O primeiro é mais curto. A partida grava sozinha a cada amanhecer.

- **Manhã:** café em volta da fogueira, um cogumelo por boca.
- **Serviço:** cada um no seu posto, até bater a preguiça.
- **Fim de tarde:** últimos minutos de luz. Gorros e varal apontam para o lado de onde vem o bando.
- **Noite:** janta, casa, vigias acordados e ladrões na mata.

## Recursos

| | De onde vem | Para que serve |
|---|---|---|
| **Lenha** | Lenheiro (11 s por peça), moinho | Quase toda obra |
| **Cogumelo** | Lata de cogumelos (11 s) | Café e janta |
| **Tralha** | Toca da tralha (17 s) | Obras com peça de gente grande |
| **Vaga-lume** | Cochilo de dia (um a cada 12 s) | Um por lampião e um por casa, toda noite |
| **Fé** | Desejos, ladrão pego, gnomo achado, pedra das runas | Runas |

O galpão tranca 10 de cada. Só o que passa disso pode ser roubado.

## A preguiça

- **Fôlego:** cada gnomo trabalha de 30 a 50 s e boceja. O bocejo dura 5 s: é o melhor momento de cutucar.
- **Cutucão certo:** acorda e trabalha em dobro por 20 s. A mão bem usada rende 1,9 vez a vila sozinha.
- **Cutucão injusto** (em quem trabalha): perde um quarto da peça e ele fica magoado.
- **Terceiro cutucão em 30 s:** birra de 15 s.
- **Sono atrasado:** cada vez que é acordado sem descansar, o fôlego encurta 18%. Dormir 22 s zera.
- **Preguiça pega:** um vizinho a menos de 5 passos pode parar junto.

### As oito manias

| Mania | Sinal no corpo | Truque |
|---|---|---|
| Dorminhoco | Gorro caído no olho | Deixe dormir: rende luz em dobro |
| Cabeça-dura | Finca o pé e cruza os braços | Não cutuque: pegue e solte no posto |
| Fingido | Martela sem encostar, sem poeira e sem som | Cutuque no meio do teatro |
| Andarilho | Trouxinha nas costas, olho na mata | Deixe sumir às vezes: volta com um achado |
| Tagarela | Mãos abanando, o vizinho para junto | De dia longe dos outros, à noite perto do vigia |
| Caprichoso | Refaz e não entrega | Cutuque só quando ele se afasta para admirar |
| Do contra | Roupa do avesso | Ponha na cama que ele vai trabalhar |
| Medroso | Barril tremendo, com dois olhos | Ponha de vigia: ouve o ladrão antes de todos |

A mania começa escondida. O jogador descobre quando usa o truque certo, e ela entra no Livro.

## A noite: o Bando da Meia-Noite

São pés de meia que perderam o par e roubam para achar o outro.

| Ladrão | O que faz | Como pegar |
|---|---|---|
| Meia-Fina | Corre, enche o saco e foge | Um cutucão |
| Meião | Pesado. Leva barril com gnomo dentro | Pegue e arremesse |
| Pé-Frio | Apaga até três lampiões | Solte um vaga-lume perto dele |
| Chulé | O fedor expulsa os vigias | Abane com a mão |

- **Dia 1:** um só espia e vai embora.
- **Dias 2 a 5:** um tipo novo por vez. **Dia 6:** folga.
- **Dia 7:** quatro, de dois lados. **Dia 8:** folga, por causa da despedida.
- **Dia 10:** Noite das Quatro Meias, com oito. Depois cresce devagar, com folga a cada quatro noites.

Não existe derrota. O bando leva no máximo um quinto do que havia de cada coisa.

### A estaca

Todo ladrão pego larga o que levava e cai no chão, vendo estrela. Até quatro gnomos vêm correndo:

1. Fincam uma estaca e amarram o ladrão nela (1,6 s).
2. Batem nele com vassoura, concha e martelo (6,8 s). Clique no ladrão e você bate também.
3. Um joga um galão de gasolina enquanto os outros pulam (3,6 s). Ninguém risca fósforo.
4. Riem e soltam. Ele foge pingando para a mata.

- **Quem vem:** os livres mais perto, mesmo dormindo. Criança não vem. Quem está de vigia só sai do posto se não houver outro.
- **Vários pegos:** cada um espera a sua turma, e o castigo segue mesmo se o dia nascer no meio.
- **Ninguém pode vir:** depois de 40 s no chão, ele foge.

## O que se constrói

| Obra | Dia | Lenha + tralha | Para que serve |
|---|---|---|---|
| Lampião | 1 | 5 + 2 | Guarda um vaga-lume por noite; ladrão detesta luz |
| Casa-cogumelo | 2 | 14 + 5 e 6 cogumelos | Duas camas |
| Estilingue | 2 | 8 + 5 | Posto de vigia |
| Barril | 2 | 4 + 1 | Alguém vai se esconder ali; melhor saber onde |
| Sineta | 3 | 8 + 10 | Um toque acorda todos em volta |
| Banquinho do velho | 3 | 12 + 4 | O velho cutuca por você |
| Cama de estojo | 3 | 10 + 9 | Cochilo rende metade a mais |
| Outra lata | 4 | 16 + 8 | Mais dois postos de comida |
| Moinho de corda | 4 | 24 + 16 | Um clique dá corda para o dia todo: uma lenha a cada 24 s |
| Cesto na roldana | 5 | 22 + 18 | Entrega perto de quem trabalha |
| Catapulta de colher | 5 | 30 + 22 | De dia manda gnomo ao posto; à noite, pedra |
| Mirante de carretel | 6 | 28 + 20 | Avisa cedo e mostra o ladrão no escuro |
| Bola de gude, caixinha de música, relógio de bolso | achado | 4 + 2 | O andarilho traz da mata |

Cada cópia custa 15% a mais. Desmontar devolve metade. Casa, lata e lampião têm três caras cada um: a cópia
nova vem sempre com a cara menos repetida, para a vila não parecer carimbada.

**Runas** (fé): Galo 6, Assobio 10, Sonho 12, Fôlego 14, Mão grande 16, Lua 20.

## Gerações

Gnomo nasce criança, vira adulto no 3º dia, velho no 40º e dá o **último cochilo** no 47º.
A fundadora, Vó Cumbuca, começa a partida com 40 dias. No dia 8 o jogador a leva na mão até um canto
bonito da vila. Os outros vêm em volta. Onde ela dormiu nasce um cogumelo que acende sozinho para
sempre, e no dia seguinte chega um herdeiro com o gorro dela, que fica grande.

É o momento de contar para um amigo. Por isso naquela noite não vem ladrão.

Para a despedida doer, a Vó precisa de um lugar dela antes. Quando está à toa, ela senta na mesinha de
costura feita de carretel e remenda os gorros da vila. Depois do dia 8, qualquer um pode sentar ali, mas é raro.

## Os primeiros cinco minutos

1. A mão desce, a vila finge que não viu.
2. Um dorme no chão, bem no meio da tela. **Cutuque.**
3. Um está à toa. **Segure e solte** na lata de cogumelos.
4. Um barril treme e tem dois olhos. **Toque nele.**
5. O lenheiro martela sem fazer barulho. **Pegue no flagra.**
6. Cai a tarde: erga um lampião e deixe alguém cochilar para acendê-lo.

São 29 desejos assim, um por vez, sem janela de tutorial. Cada um diz o que fazer com a mão, e os que o
jogador já cumpriu sem saber somem no mesmo pacote. Depois da história, cinco se repetem
para sempre, cada vez maiores.

## Cara e som

- **Tudo é feito de coisa:** feltro costurado, madeira riscada, linha, latão. As pessoas têm o tamanho de
  um dedal e moram em bota, lata de sardinha e estojo.
- **Animação em 12 quadros por segundo**, como boneco de massa filmado foto a foto. Câmera, mão e botões
  andam a 60. Dá para trocar nas opções.
- **Efeito também é de teatro:** fumaça é algodão, fogo é chama recortada, o "Zzz" é de feltro.
- **Luz:** sol baixo com mancha de folha durante o dia; noite azul com pontos quentes. A neblina só mora
  atrás da vila, para esconder o fim do mundo.
- **Gnomo fala gnomês:** sílabas inventadas, uma voz para cada um. O balão traduz.
- **Som, música e modelos saem de código.** Nenhum arquivo de fora além da fonte das letras.

## O que ficou de fora de propósito

Árvore de tecnologia, combate direto, fome que mata, dinheiro, multijogador, mapa gerado do zero e modo
janelinha de mesa. O último entra na lista de depois do lançamento.
