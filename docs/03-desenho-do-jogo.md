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
| O maior risco dos parecidos é crescer demais | 27 lugares, 8 manias, 4 ladrões, 6 runas. A 1.2 abriu a vila: o que entrou está em "A vila que cresce", e nada além. A 1.3 não pôs mecânica nova: acertou as nove |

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
| Predinho de caixinhas | 4 | 12 + 9 e 10 cogumelos | Três camas por andar, até quatro andares |
| Cesto na roldana | 5 | 22 + 18 | Entrega perto de quem trabalha |
| Catapulta de colher | 5 | 30 + 22 | De dia manda gnomo ao posto; à noite, pedra |
| Mirante de carretel | 6 | 28 + 20 | Avisa cedo e mostra o ladrão no escuro |
| Bola de gude, caixinha de música, relógio de bolso | achado | 4 + 2 | O andarilho traz da mata |

Cada cópia custa 15% a mais. Desmontar devolve metade. Do predinho sai um andar por vez, o de cima primeiro. Casa, lata
e lampião têm três caras cada um: a cópia nova vem sempre com a cara menos repetida, para a vila não parecer carimbada.

**Runas** (fé): Galo 6, Assobio 10, Sonho 12, Fôlego 14, Mão grande 16, Lua 20.

## A vila que cresce (1.2)

Nove coisas novas, e uma regra para todas: **nada trava a partida.** Falta de material atrasa, nunca impede.

### Níveis

Lenheiro, lata de cogumelos, Bota, casa-cogumelo e predinho têm nível. Melhora-se na ficha do lugar, com
material e com gnomo martelando em volta. O lugar segue funcionando durante a reforma. Com o mouse no botão, o nível
seguinte aparece meio transparente na vila, e a ficha põe o antes e o depois na mesma linha.

| Lugar | Nível 2 (dia 3) | Nível 3 (dia 5) | O que muda na vista |
|---|---|---|---|
| Lenheiro | uma peça 25% mais ligeira, leva 4 | 56% mais ligeira, leva 5 | sótão de lenha; depois a serra de engrenagem |
| Lata | igual | igual | segunda lata em cima; depois a sombrinha de papel, que cobre |
| Casa-cogumelo | 3 camas | 4 camas | um cogumelo nasce no chapéu; depois outro, com bandeirinha |
| Bota | 8 camas | 10 camas | barraca no peito do pé; depois a torre no cano |

### Predinho de caixinhas

Caixas de fósforo empilhadas. Cada andar abriga três e ocupa o chão de uma: são até quatro andares, doze camas, em
um raio de 1,7 u. Solte uma caixinha em cima da outra, ou use o botão da ficha. Com cama sobrando chega gente todo
dia, e não só nos pares. A vila para em 28 moradores.

| Andar | Lenha | Cogumelo | Tralha |
|---|---|---|---|
| térreo | 12 | 10 | 9 |
| segundo | 8 | 12 | 7 |
| terceiro | 9 | 15 | 9 |
| quarto | 10 | 19 | 11 |

Numa ponta de cada caixa a gaveta puxada mostra a cama. Na outra há uma sacada, e ela conta quem mora ali: um cuida de
vaso, um estende roupa, um pesca na cama do vizinho de baixo e um olha a lua.

### Cada casa com a sua cara

Na ficha de toda casa há **Enfeitar**: cor do telhado, da parede e da porta, de graça, e oito enfeites que custam
pouco: lanternas de vaga-lume, bandeirinhas, floreira, trepadeira, cata-vento, guirlanda, caixa de correio e laço.
As lanternas acendem sozinhas toda noite. Cada enfeite faz quem dorme ali acordar mais disposto, e tirar um devolve o
material. **Levar esta cara** põe a tinta e os enfeites de uma casa em outra, com um clique: a tinta é de graça, e o
enfeite sai pelo preço de sempre.

### Arrumar a vila (tecla T)

- **Mudar de lugar:** pega construção, cerca, banco, pedra, moita. Só a fogueira, a ponte e as árvores não saem. É de graça.
- **Caminho e relva:** abre caminho de terra ou planta por cima. Em caminho anda-se 20% mais ligeiro, e o gnomo prefere ir por ele.
- **Subir, cavar e aplainar:** morro de até 1,4 u e vala rasa. Vigia e moinho no alto rendem mais.
- **Tirar:** guarda o enfeite que não se quer.
- **Desfazer:** Z volta a última mexida e Shift Z refaz, até quarenta seguidas. Vale para o que se ergueu, mudou, vestiu,
  pincelou ou mandou melhorar com a partida aberta. A pincelada inteira, do apertar ao soltar, é uma mexida só. Nada volta
  para cima do que se ergueu depois: espera o canto vagar.
- **Ctrl** troca o pincel pelo contrário dele: abre e fecha caminho, sobe e cava. **Espaço**, com a ferramenta na mão, para
  só o tempo. Pincel parado fica onde está, mesmo com o morro crescendo debaixo dele.

### Rotação

Q e E giram 15° e R gira 90°, para obra, enfeite e o que se muda de lugar. A seta no chão mostra para onde fica a frente.
Cada obra nasce virada como a última do mesmo tipo. Flor não tem frente: nasce cada uma para um lado.

### Lugar certo rende mais

A conta aparece ao posicionar, linha por linha, e depois na ficha. Com a obra na mão, o chão marca com cruz onde ela rende
mais e com traço onde rende menos, e um fio vai até o vizinho que entra na conta. Na ficha de quem está num canto ruim, o
botão Mudar se acende.

| Quem | Onde | Quanto |
|---|---|---|
| Lata | a menos de 6,5 u do riacho | +25% |
| Lata | pires d'água ao lado (não soma com o riacho) | +15% |
| Lata | na sombra: a mais de 15 u da fogueira, debaixo da sombrinha, ou encostada na Bota ou num predinho de dois andares | +20% |
| Lata | a menos de 7,5 u da fogueira | −15% |
| Lenheiro | na beira da mata, a mais de 15 u da fogueira | +25% |
| Toca | a menos de 6,5 u do riacho | +20% |
| Casa | enfeites a menos de 3 u da parede: conta cada tipo uma vez, até quatro | +0,25 de ânimo por noite cada um |
| Casa | lenheiro, sineta ou moinho a menos de 2,5 u da parede | −0,5 de ânimo por noite |
| Pedra das runas | sem lenheiro, sineta nem moinho a menos de 5 u | +20% |
| Estilingue, catapulta e moinho | no alto (0,5 u ou mais) | +20% |

### Tempo

Cada dia tem sol, chuva ou neve, e a véspera avisa. Nos dez primeiros, chove no 3 e no 6 e neva no 8 e no 9: a
despedida da Vó é na neve. Depois do dia 10, um em quatro chove e um em cinco neva.

- **Chuva:** lata +40%, lenheiro −20%. Ninguém dorme no chão: quem está à toa corre para casa. Meia molhada pesa: o bando anda 20% mais devagar.
- **Neve:** a lata rende a metade se não estiver coberta. De noite a fogueira come lenha (4, mais uma para cada três
  gnomos) e a janta gasta metade a mais. Sem lenha, todos acordam moles. Anda-se 20% mais devagar fora do caminho. A
  neve junta nos postos e alguém larga tudo para varrer. O ladrão deixa pegada e não se esconde no escuro. Boneco de
  neve é de graça: quando o sol volta ele derrete e deixa o nariz, uma pimenta para a panela. Um nariz por nevasca.

### Insetos

De dia: a formiga estreia no dia 4 e o besouro, no 7. Depois do dia 10, dois dias em cada cinco trazem um deles.
Na neve não vem nenhum.

| Inseto | O que quer | Como espantar |
|---|---|---|
| Formigas, em fila | Cada uma leva dois cogumelos do galpão, até sobrarem seis | Um peteleco em cada, ou um gnomo solto em cima da fila |
| Besouro-serrote | Rói uma construção até quebrar, em 24 s. O do dia 7 para no meio | Três petelecos, ou pegue e arremesse para a mata |

- **Mudar de lugar** o que eles querem dá tempo, e só: eles vão atrás.
- **Mordida:** fica à vista e o lugar rende 15% menos. Quem está à toa vai lá e remenda em 8 s, de graça e sem clique. O
  retalho xadrez fica até o amanhecer.
- **Quebra:** o lugar para de funcionar até ser **consertado**: um terço do material e alguém martelando. Sem material
  eles remendam com barbante, e demora o dobro.
- **Espantalho:** afasta inseto num raio de 6 u. Depois de seis sustos ele desmancha, e um clique arruma de graça.
- **Bichos do mato**, nas opções: soltos, mansos (mordem e não quebram) ou longe. Nenhum pedido da vila depende deles.

### Sopa na panela

Clique na panela da fogueira. Dali se manda alguém buscar ingrediente numa das quatro bandas da mata; soltar um gnomo na
beira da mata faz o mesmo. São seis ingredientes: bolota, urtiga, mel, amora, pimenta e cogumelo-azul. Três
deles, mais quatro cogumelos e duas lenhas, dão uma sopa que vale um dia inteiro.

| Lado da mata | Comum | Raro |
|---|---|---|
| Norte | bolota | pimenta |
| Oeste | amora | pimenta |
| Sul | mel | cogumelo-azul |
| Riacho | urtiga | cogumelo-azul |

Até a vila inventar a primeira sopa, o raro vem sempre: duas idas à mata, para onde for, já dão uma sopa boa.

Dez misturas têm nome e entram no Livro quando descobertas. Dois ingredientes fazem a sopa e o terceiro é tempero. Três
diferentes nunca dão errado, e a panela diz isso. O resto é gororoba: enche a barriga e estraga o humor. A panela lembra a
mistura que já deu gororoba, e gororoba não apaga a sopa boa que ainda está valendo. Clicar numa receita do Livro põe os
ingredientes dela na panela.

| Sopa | O que faz por um dia |
|---|---|
| Fogo no bucho | neve e chuva não atrapalham ninguém |
| Sonho azul | cochilo rende metade a mais de luz |
| Sopa de peito aberto | vigia acerta mais forte e ninguém se esconde |
| Caldo claro | toda luz da vila alcança mais longe |
| Caldo grosso | todos trabalham 25% mais ligeiro |
| Canja de pé leve | todos andam 25% mais ligeiro |
| Rancho da Vó | ninguém gasta cogumelo para comer |
| Chá de abraço | bom humor geral, ninguém faz birra |
| Pé de meia (ruim) | trabalham menos, mas inseto não chega perto |
| Melado pesado (ruim) | a preguiça vem mais cedo |

### O que a segunda pesquisa mudou (1.3)

Em 26/12/2026 as nove mecânicas passaram pelo mesmo caminho do jogo inteiro: pesquisa, conferência e conta na nossa vila.

| Achado | O que fizemos |
|---|---|
| *Town to City* ouviu o pedido de desfazer dois dias depois de sair, e só entregou seis meses depois, em 17/03/2026 | Z e Shift Z, em tudo que a mão arruma |
| De 450 críticas lidas, 42 falam de ataque, e 33 delas reclamam. O *Farthest Frontier* pôs chave para desligar | Bichos do mato nas opções, mordida que alguém à toa remenda, besouro do dia 7 que não quebra nada |
| A casa é o que mais se elogia: 47 de 76 críticas que falam dela | Levar a cara de uma casa para outra, e enfeite tirado devolve o material |
| O *TerraScape* e o *Kingdoms and Castles* pintam no chão o que rende; o *Against the Storm* acende o botão de mudar | Cruz e traço no chão, fio até o vizinho, botão Mudar aceso |
| No *Havendock*, casa que só gastava madeira era erguer e esquecer | Os andares de cima do predinho pedem mais cogumelo: 12, 15 e 19 |
| Conta nossa: duas idas à mata, para lados quaisquer, davam sopa boa em só 72 de cada 100 vezes | O raro vem sempre até a primeira receita |
| Conta nossa: em 33 de 48 vilas, um pedido se perdia para sempre na Noite das Quatro Meias | Pedido parado dá a vez e volta depois |

Ficaram guardados, nesta ordem: a casa levar o quintal junto quando muda de lugar, e três tamanhos de pincel. Quinze
sugestões caíram na conferência, e nenhuma está no jogo: enfeite que dá mais conforto, porta que se vira sozinha para o
caminho, treino de besouro antes da estreia, guerra de bola de neve, e outras.

O humor da vila já vive no teto. Em 36 vilas jogadas pelo robô, do dia 2 em diante, quem cuida dos gnomos passa de 72% a
97% do serviço com ele cheio. Nada que pague em humor muda a partida, e foi isso que derrubou cinco das quinze.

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

São 38 desejos assim, um por vez, sem janela de tutorial. Cada um diz o que fazer com a mão, e os que o
jogador já cumpriu sem saber somem no mesmo pacote. **Depois** troca o pedido por outro, e o que amanhece sem ter andado dá
a vez sozinho: feito um dia, ainda vale fé. Quando a coisa acontece antes, como a formiga ou a noite grande, o pedido dela
passa na frente. Depois da história, cinco se repetem para sempre, cada vez maiores.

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
janelinha de mesa. O último entra na lista de depois do lançamento. Na 1.2 também ficaram de fora: cavar lago,
mudar o riacho, mudar árvore de lugar e trocar a mobília de dentro das casas, que ninguém vê.
