// A fileira das nove mecânicas da vila: as linhas curtas e a conta de cada pano. Quem chama é montar.mjs.
// A pesquisa inteira está em dados/nove/*.json: quatro frentes, a do público, e o que caiu quando as fontes foram abertas.
// Como em textos.mjs, a linha com número diz em `de` de onde ele saiu, e a montagem para se ele não estiver lá.

const LIDO = '26/12/2026'; // dia em que esta pesquisa fechou

// Na ordem em que foram pedidas. É também a ordem das colunas da tabela.
const NOME = { niveis: 'Níveis', predio: 'Predinho', casa: 'Casa', terreno: 'Terreno', girar: 'Girar', insetos: 'Insetos', lugar: 'Lugar', tempo: 'Tempo', sopa: 'Sopa' };

/** Uma lição para cada. `nosso` é a linha com o gorro: o que a 1.3 faz. `de` responde pelos números de l, prova e nao. */
const NOVE = [
  { id: 'niveis', t: 'O último nível é prêmio', alt: 'A mesma casa-cogumelo no primeiro e no terceiro nível',
    l: 'Cada nível a mais é visto por menos gente: 80,1%, 54,2% e 38,3% no SteamWorld Build.', nosso: 'Três bastam, e o próximo se vê antes de pagar.',
    prova: 'São os donos que chegaram à segunda, à terceira e à quarta classe de casa.',
    temos: 'Com o mouse no botão, o nível seguinte aparece meio transparente na vila, e a ficha põe o antes e o depois na mesma linha.',
    nao: 'Um quarto nível, e aviso fixo de que dá para melhorar: Manor Lords pôs um e tirou por reclamação.',
    de: ['crescer.mecanicas.0.licoes.1'], junto: ['crescer.mecanicas.0.licoes.4', 'crescer.mecanicas.0.ajustes.4'] },
  { id: 'predio', t: 'Casa alta pede um freio', alt: 'O predinho de caixas de fósforo com quatro andares e as gavetas abertas de sacada',
    l: 'Casa alta que só gasta madeira é posta no canto e esquecida, contou quem fez o Havendock.', nosso: 'Andar de cima pede mais cogumelo, e sai um por vez.',
    prova: 'Em 13/03/2025 ela deu lugar a outra, que pede material cada vez melhor.',
    temos: 'Do térreo ao quarto andar, a conta em cogumelo vai de 10 a 19. Desmontar tira o andar de cima e devolve metade dele.',
    nao: 'Crescer mais o predinho: só 10 das 450 críticas falam de prédio.',
    de: ['crescer.mecanicas.1.licoes.0', 'publico.contagem'] },
  { id: 'casa', t: 'A casa é o que mais puxa', alt: 'Casas-cogumelo enfeitadas, de noite, com as lanternas de vaga-lume acesas',
    l: 'É a mais elogiada das nove: das 76 críticas que falam de casa, 47 falam bem.', nosso: 'A cara de uma vai para outra com um clique.',
    prova: 'É também o primeiro motivo de gostar, em 31 das 230 positivas. E Tiny Glade passou a copiar o estilo de uma construção para outra em 23/09/2026.',
    temos: 'Levar esta cara põe a tinta e os enfeites em outra casa. A tinta é de graça, e enfeite tirado devolve o material.',
    nao: 'Pagar enfeite com bônus de humor: ele já vive no teto.',
    de: ['publico.contagem', 'arrumar.mecanicas.0.licoes.0'], junto: ['arrumar.mecanicas.0.ajustes.1'] },
  { id: 'terreno', t: 'Quem arruma quer desfazer', alt: 'O pincel levantando um morro no pasto da vila',
    l: 'Town to City ouviu o pedido de desfazer em dois dias, e só entregou seis meses depois.', nosso: 'Z desfaz as últimas quarenta mexidas.',
    prova: 'Chegou em 17/03/2026. No meio, duas pessoas contam que largaram a cidade ou o jogo.',
    temos: 'Ctrl troca o pincel pelo contrário dele, e Espaço para só o tempo. A pincelada inteira é uma mexida só.',
    nao: 'Ferramenta escondida: Town to City pôs o relevo dentro da pesquisa de um mapa, e há quem pergunte como abrir.',
    de: ['arrumar.mecanicas.1.licoes.0'], junto: ['publico.avisos.4'] },
  { id: 'girar', t: 'O giro fica na mão', alt: 'Uma casa na mão, virada, com a seta no chão mostrando a frente',
    l: 'Core Keeper passou a guardar o giro em 2025: girar de novo a cada peça parece defeito.', nosso: 'Cada obra nasce virada como a última.',
    prova: 'Terra Nil manteve o giro com Shift em 15/12/2023, e Satisfactory deu a escolha do giro inicial em 02/06/2026.',
    temos: 'Vale por tipo: casa lembra casa, cerca lembra cerca. Flor não tem frente, e nasce cada uma para um lado.',
    nao: 'Obra que se vira sozinha para o caminho: Fabledom tratou isso como defeito.',
    de: ['arrumar.mecanicas.2.licoes.0'], junto: ['arrumar.mecanicas.2.ajustes.1'] },
  { id: 'insetos', t: 'Ataque precisa de chave', alt: 'O besouro-serrote de feltro na frente do lenheiro, com um gnomo rachando lenha atrás',
    l: 'Nos seis jogos lidos, quem ataca a casa do jogador acabou dando a chave de desligar.', nosso: 'Soltos, mansos ou longe: quem joga escolhe.',
    prova: 'É a queixa número um: 26 das 220 críticas negativas. Das 42 que falam de ataque, 33 reclamam.',
    temos: 'Nenhum pedido da vila depende dos bichos. A mordida fica à vista, e quem está à toa remenda em 8 s, de graça.',
    nao: 'Mandar consertar peça por peça, com clique e custo.',
    de: ['mata.mecanicas.0.licoes.2', 'publico.contagem'], junto: ['mata.mecanicas.0.licoes.0'] },
  { id: 'lugar', t: 'O chão diz onde', alt: 'Uma lata de cogumelos na mão, com cruzes no chão do lado do riacho',
    l: 'Kingdoms and Castles pinta o chão do vermelho ao verde, para ninguém testar canto por canto.', nosso: 'Cruz onde rende mais, traço onde rende menos.',
    prova: 'Pintou em 19/06/2018, e TerraScape em 21/07/2026. Os dois, depois de lançar.',
    temos: 'Um fio vai da obra até o vizinho que entra na conta. Na ficha de quem está num canto ruim, o botão Mudar se acende.',
    nao: 'Mais regra: são dez, e nenhuma nota geral para a vila.',
    de: ['crescer.mecanicas.2.licoes.0'], junto: ['crescer.mecanicas.2.ajustes.3'] },
  { id: 'tempo', t: 'Tempo ruim dá alguma coisa', alt: 'Dois bonecos de neve com nariz de pimenta, na vila branca',
    l: 'Tempo ruim que só tira foi remendado depois de lançar, em três jogos.', nosso: 'Boneco de graça, e o nariz vira tempero.',
    prova: 'Kingdom em 04/04/2019, Against the Storm em 19/01/2023 e The Wandering Village em 04/11/2024. Nenhum tirou o perigo: puseram algo bom ao lado.',
    temos: 'Quando o sol volta, o boneco de neve derrete e deixa uma pimenta para a panela. O aviso da véspera começa pelo lado bom.',
    nao: 'Guerra de bola de neve: festa sozinha não salva a estação.',
    de: ['mata.mecanicas.1.licoes.0'], junto: ['mata.mecanicas.1.licoes.1'] },
  { id: 'sopa', t: 'A sorte tem teto', alt: 'A sopa no fogo, na panela da vila, com um gnomo de cesta ao lado',
    l: 'Acaso precisa de teto: azar seguido parece defeito do jogo, e não azar.', nosso: 'A primeira receita sai em duas idas à mata.',
    prova: 'No Potion Craft, o mesmo vendedor principal não vem mais de 2 vezes seguidas.',
    temos: 'Até a primeira receita o raro vem sempre. Antes, duas idas davam sopa boa em 72 de cada 100 vezes. A panela lembra o que já deu gororoba.',
    nao: 'Pedir que a pessoa guarde mistura de cabeça: quem lembra é o jogo.',
    de: ['panela.mecanicas.0.licoes.0'], junto: ['panela.mecanicas.0.licoes.1'] },
];

/** O jogo em que cada mecânica melhor aparece. certo e irritou vão na mesa; o resto, no cartão. A ficha inteira está em `de`. */
const CENA = 'https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/';
const MESTRES = [
  { id: 'niveis', de: 'crescer.mecanicas.0.jogos.4', cena: `${CENA}690830/ss_dbc1c23ffd249f0c8b07aae6312f33aa63a0e8eb.jpg?t=1797348380`,
    certo: 'A obra mostra o nível que vem, e não parece casa nova.', irritou: 'Sem patrulha, a casa desce de nível quase na hora.',
    l: 'A casa melhora sozinha quando o bairro cumpre o que se pede, e desce se a patrulha falha.', b: ['Desde 14/12/2023 a obra mostra um passo mais adiante. Antes ela voltava para o alicerce e parecia casa nova.', 'A casa perde o nível logo que a patrulha falha, reclama um jogador em 23/12/2026.', 'O nível seguinte aparece na vila antes de pagar. Lugar nosso não desce de nível.'] },
  { id: 'predio', de: 'crescer.mecanicas.1.jogos.2', cena: `${CENA}1291340/ss_989ff1808d9416c7b22da3e16ee54874697b1cea.jpg?t=1797531434`,
    certo: 'Encaixar é o prêmio: 95% gostam, sem pontuação.', irritou: '8 das 20 críticas positivas pedem gente morando nela.',
    l: 'Só se põe bloco, tira bloco e escolhe a cor. Cada clique é um andar, e escada e jardim nascem sozinhos.', b: ['O encaixe é o prêmio: 95% de avaliações positivas num jogo sem dinheiro nem meta.', 'A cidade é vazia: 8 das 20 críticas positivas mais votadas pedem moradores.', 'Cada andar do predinho mostra quem mora ali: vaso, varal, vara de pescar e um que olha a lua.'] },
  { id: 'casa', de: 'arrumar.mecanicas.0.jogos.1', cena: `${CENA}2198150/ss_c9086858afd32f9c2bd49c164ddc2494af1e7f31.jpg?t=1797256555`,
    certo: 'Um balde copia o estilo de uma casa para outra.', irritou: 'Antes dele, pintar janela por janela cansava.',
    l: 'Uma ferramenta com ícone de balde copia o estilo de um prédio, muro, escada, cerca ou janela e aplica em outro.', b: ['Chegou na versão final em 23/09/2026, com animação própria. Tudo é livre: não há preço nem estoque.', 'Copiar e colar foi pedido no próprio dia da estreia, em 23/09/2024, e levou dois anos.', 'Levar esta cara, no painel Enfeitar. O que faltar de enfeite sai pelo preço de sempre.'] },
  { id: 'terreno', de: 'arrumar.mecanicas.1.jogos.0', cena: `${CENA}3115220/005d9abe0e09e6fedda1ad9010b9b93e703631ed/ss_005d9abe0e09e6fedda1ad9010b9b93e703631ed.jpg?t=1797346956`,
    certo: 'Pôs os quatro pedidos do topo numa atualização só.', irritou: 'Seis meses sem desfazer, e gente que largou a cidade.',
    l: 'Rua, água e relevo se fazem com pincel. Um atalho troca o pincel de rua pela borracha por um instante.', b: ['O estúdio perguntou em outubro o que mais queriam, e em 17/03/2026 entregou desfazer, relevo e água.', 'Em 03/10/2025 um jogador conta que largou a cidade depois de estragar as ruas.', 'Desfazer em tudo que a mão arruma, e o atalho: aqui é Ctrl, e vale para todo pincel.'] },
  { id: 'girar', de: 'arrumar.mecanicas.2.jogos.3', cena: `${CENA}1593030/ss_6cd1cb55eaa724b291f669f8d9d17b88ecb1f2e9.jpg?t=1776447714`,
    certo: 'Com Shift, o giro de um prédio fica para o próximo.', irritou: 'Quase nove meses girando de novo a cada prédio.',
    l: 'Com Shift a pessoa põe vários prédios em seguida. Até o fim de 2023 o giro se perdia a cada um.', b: ['Uma linha na nota de 15/12/2023 resolveu.', 'Foram quase nove meses assim, desde a estreia, em 28/03/2023.', 'O giro fica mesmo sem Shift, e volta na próxima obra do mesmo tipo.'] },
  { id: 'insetos', de: 'mata.mecanicas.0.jogos.0', nome: 'Oddsparks', cena: `${CENA}1817800/ss_7887b94ba6f6e2f3ca39a99dba8be07474c8e71d.jpg?t=1791461895`,
    certo: 'O estrago aparece, para o lugar e sai sem perda.', irritou: 'No fim, a luta com gosma vira obrigação.',
    l: 'Gosmas saem de ninhos e cobrem as construções de uma região. A que fica suja para de trabalhar, mas não é destruída.', b: ['Antes de construir, o mapa já mostra se aquele ponto vai ser atacado e o tamanho do perigo.', 'Quem jogou 97,5 horas gostou de quase tudo e detestou as últimas 20, de luta obrigatória.', 'Estrago à vista que a vila remenda sozinha, e a chave para não ter bicho nenhum.'] },
  { id: 'lugar', de: 'crescer.mecanicas.2.jogos.4', cena: 'https://clan.steamstatic.com/images/28579201/a6d9ba3e817316062d071a4efde29a88a1c925c0.png?w=960&fm=jpg',
    certo: 'Perto vale mais que longe, e o chão mostra em degradê.', irritou: 'Alcance curto: o estúdio teve de aumentar dois.',
    l: 'Cada fonte de felicidade alcança até certa distância, e o efeito cai conforme se afasta.', b: ['O degradê acabou com o tudo ou nada: a vila não precisa ficar coberta por inteiro.', 'O alcance da estátua pequena cresceu em 2022, e o da fonte grande, em 2023.', 'Chão marcado com a peça na mão. A marca tem forma, cruz ou traço, e não depende da cor.'] },
  { id: 'tempo', de: 'mata.mecanicas.1.jogos.2', cena: `${CENA}1336490/ss_c72741bd63e61c8d952fed96bd0ba6c554a665b1.jpg?t=1797516394`,
    certo: 'A chuva apressa as oficinas e continua perigosa.', irritou: 'A praga igual todo dia parecia imposto.',
    l: 'O jogo se passa debaixo de chuva. A água tirada do poço apressa as oficinas, e usar demais atrai uma praga.', b: ['Um lado bom, sem tirar o perigo: 52,3% dos donos já venceram uma partida sem nenhuma morte.', 'A praga antiga nascia sozinha, igual todo dia. O estúdio refez em 19/01/2023.', 'Chuva que enche a lata de cogumelos, e neve que deixa uma pimenta.'] },
  { id: 'sopa', de: 'panela.mecanicas.0.jogos.3', cena: `${CENA}1210320/ss_76d4a5ca38e4a9543a7106346c5c9c162474c689.jpg?t=1793194728`,
    certo: '74,8% fecham o capítulo I, e quase tudo é misturar.', irritou: 'Em 3 ou 4 horas já se repete a mesma poção.',
    l: 'Achar a receita é a parte boa; repetir é a chata. O livro guarda cada poção com a sua figura.', b: ['74,8% dos donos fecham o capítulo I. Desde 12/12/2023, um clique na figura refaz a poção.', 'Uma crítica conta que, às 3 ou 4 horas de jogo, já se faz a mesma poção sem parar.', 'Clicar numa receita do Livro põe os ingredientes dela na panela.'] },
];

/** O que entrou na 1.3, com o antes e o depois. Número do nosso jogo mora no documento. */
const MUDOU = [
  { id: 'pedido', t: 'Pedido parado', antes: 'Em 33 de 48 vilas, um se perdia para sempre.', l: 'Dá a vez, volta depois, e nenhum se perde.', medido: 1, de: ['panela.mecanicas.1.ajustes.0'],
    porque: 'Um pedido que ninguém cumpria segurava os nove de trás, e o dos vaga-lumes sumia na Noite das Quatro Meias. Timberborn largou a fila única em 2026.' },
  { id: 'sopa', t: 'Primeira sopa boa', antes: 'Com duas idas à mata, 72 de cada 100 vezes.', l: 'Sempre, mande para onde mandar.', medido: 1, de: ['panela.mecanicas.0.ajustes.0'],
    porque: 'Mandar duas vezes para o mesmo lado quase nunca dava certo. O Potion Craft também põe teto no azar.' },
  { id: 'desfazer', t: 'Pincelada errada', antes: 'Consertava-se na mão, por cima.', l: 'Z desfaz e Shift Z refaz, até quarenta vezes.', de: ['arrumar.mecanicas.1.ajustes.0'],
    porque: 'Tiny Glade tem desde o primeiro dia. Em Town to City levou seis meses, e houve quem desistisse no meio.' },
  { id: 'chao', t: 'Onde a obra rende', antes: 'Andava-se com ela até o número mudar.', l: 'O chão marca, e um fio vai até o vizinho.', de: ['crescer.mecanicas.2.ajustes.0', 'crescer.mecanicas.2.ajustes.1'],
    porque: 'Quatro estúdios mexeram nisso depois de lançar. O fio vem do Civilization VII, que pôs setas saindo de cada vizinho.' },
  { id: 'bichos', t: 'Bichos do mato', antes: 'Vinham para todo mundo.', l: 'Soltos, mansos ou longe, nas opções.', de: ['mata.mecanicas.0.ajustes.2'],
    porque: 'O que irritou nos outros foi a chave valer só em partida nova, custar conquista ou juntar bicho e ladrão. A nossa vale na hora e não tranca pedido.' },
  { id: 'mordida', t: 'Mordida de besouro', antes: 'Sarava sozinha, e ninguém via.', l: 'Fica à vista até alguém à toa remendar.', de: ['mata.mecanicas.0.ajustes.0'],
    porque: 'Em Kingdom e em Palworld, estrago pequeno a vila resolve sem gastar. O retalho xadrez fica até o amanhecer, para se ver que alguém cuidou.' },
  { id: 'cara', t: 'Vestir outra casa', antes: 'Até onze cliques em cada uma.', l: 'Levar esta cara, e um clique veste.', de: ['arrumar.mecanicas.0.ajustes.1'],
    porque: 'Três jogos já têm isso. Em Town to City, repetir a decoração casa por casa é queixa de fórum.' },
  { id: 'andar', t: 'Andar de predinho', antes: 'Dez cogumelos cada um, e desmontar levava o prédio.', l: 'Os de cima pedem 12, 15 e 19, e sai um por vez.', de: ['crescer.mecanicas.1.ajustes.1', 'crescer.mecanicas.1.ajustes.2'],
    porque: 'Havendock trocou a casa alta e barata porque era erguer e esquecer. Townscaper tira um bloco por vez.' },
];

/** Cinco das que caíram, uma de cada jeito de cair. `era` é a sugestão; o motivo inteiro vem do JSON. */
const CAIU = [
  { id: 'conforto', t: 'Casa melhorada dá conforto', l: 'O humor já vive no teto: não mudaria nada.', de: 'crescer.mecanicas.0.ajustes.0', era: 'Cada nível daria um pouco de humor a quem dorme ali.' },
  { id: 'porta', t: 'Porta que se vira sozinha', l: 'Fabledom tratou isso como defeito.', de: 'arrumar.mecanicas.2.ajustes.1', era: 'A frente da obra acompanharia o caminho mais perto.' },
  { id: 'treino', t: 'Besouro de treino, sem aviso', l: 'Na estreia, os outros avisam mais, não menos.', de: 'mata.mecanicas.0.ajustes.1', era: 'No dia 7, o aviso só sairia depois da primeira dentada.' },
  { id: 'conta', t: 'Conta da neve na tela', l: 'A nossa neve não é crise: a lenha costuma dar.', de: 'mata.mecanicas.1.ajustes.1', era: 'Embaixo da lenha e do cogumelo ficaria escrito quanto falta.' },
  { id: 'guerra', t: 'Guerra de bola de neve', l: 'Festa sem presente não segura a estação.', de: 'mata.mecanicas.1.ajustes.3', era: 'Quem está à toa brincaria uns segundos no fim da tarde.' },
];
const GUARDADO = [
  { id: 'quintal', t: 'A casa leva o quintal junto', l: 'Hoje ela muda sozinha, e os enfeites ficam.', de: 'arrumar.mecanicas.1.ajustes.3', porque: 'A modificação que move várias coisas de uma vez em Cities: Skylines tem 3.556.961 assinantes.' },
  { id: 'pincel', t: 'Três tamanhos de pincel', l: 'Town to City mexeu nisso duas vezes.', de: 'arrumar.mecanicas.1.ajustes.4', porque: 'Pincel maior em 01/10/2025, e uma tecla de tamanho em 17/03/2026. A prova é de um jogo só.' },
];
const FICA = [
  { id: 'niveis', t: 'Três níveis', l: 'O quarto seria visto por pouca gente.', de: 'crescer.mecanicas.0.ajustes.4', porque: '38,3% dos donos de SteamWorld Build chegam à quarta classe de casa, contra 80,1% na segunda.' },
  { id: 'regras', t: 'Dez regras de lugar', l: 'Regra nova só entra se outra sair.', de: 'crescer.mecanicas.2.ajustes.3', porque: 'Com uma peça na mão valem no máximo três. Os autores de ISLANDERS perguntavam sempre se dava para simplificar.' },
];

const CURTO = { 1817800: 'Oddsparks', 2495100: 'Hello Kitty Island' };
/** Nome próprio de modo de jogo que o quadro não usa na tela. */
const NOTA = { 2489330: 'Colônia de ratinhos numa ilha que se cava e se empilha, com inverno, tempestade e piratas. Um dos modos vem sem pirata nenhum, e a casa melhora no mesmo lugar desde 05/12/2025.' };
/** Jogos citados que não têm ficha nem estão entre os vinte. */
const CITADOS = { 2134770: 'SteamWorld Build', 2368930: 'ISLANDERS: New Shores', 1621690: 'Core Keeper', 1324130: 'Stranded: Alien Dawn', 768200: 'Smalland', 3216520: 'Sandcastle', 2481240: 'HavenCraft', 4018550: 'Cat Isle' };
const PAGINA = { 'steamcommunity.com/sharedfiles/filedetails/?id=1619685021': 'Oficina da Steam: Move It, modificação de Cities: Skylines', 'steamcommunity.com/sharedfiles/filedetails/?id=1847484971': 'Oficina da Steam: guia de pontos de ISLANDERS' };
const TIPO = [[/store\.steampowered\.com\/news\/app\/(\d+)/, 'Nota do estúdio na Steam'], [/store\.steampowered\.com\/appreviewhistogram\/(\d+)/, 'Críticas por mês na Steam'], [/store\.steampowered\.com\/app\/(\d+)/, 'Loja da Steam'], [/steamcommunity\.com\/stats\/(\d+)/, 'Conquistas na Steam'],
  [/steamcommunity\.com\/app\/(\d+)\/positivereviews/, 'Críticas positivas mais votadas'], [/steamcommunity\.com\/app\/(\d+)\/negativereviews/, 'Críticas negativas mais votadas'], [/steamcommunity\.com\/app\/(\d+)\/discussions/, 'Fórum na Steam']];

export function fazNove({ D, no, confere, conf, peca, menor, data, frases, site, pagina, unicas, tabela, erros, DOC_FONTE }) {
  const FRENTES = ['crescer', 'arrumar', 'mata', 'panela'], mecs = FRENTES.flatMap((f) => D[f].mecanicas), fichas = mecs.flatMap((m) => m.jogos), P = D.publico, IDS = Object.keys(NOME);
  const ajustes = mecs.flatMap((m) => m.ajustes), nCaiu = ajustes.filter((a) => a.caiu).length;
  if (P.mecanicas.map((m) => m.id).join() !== IDS.join()) erros.push('dados/nove/publico.json mudou a ordem das nove mecânicas');

  // ---------- fontes: a ficha do jogo sabe o título e o dia da página; sem ficha, o nome sai do endereço ----------
  const JOGO = new Map([...Object.entries(CITADOS).map(([id, n]) => [+id, n]), ...P.jogos.map((j) => [j.appid, j.nome]), ...fichas.map((j) => [j.appid, j.nome])]);
  const lida = new Map(fichas.flatMap((j) => j.fontes.map((f) => [f.url, [`${j.nome}: ${f.titulo}`, f.url, data(f.data)]])));
  const elo = (u) => { if (lida.has(u)) return lida.get(u);
    const [, tipo] = TIPO.find(([r]) => r.test(u)) || [], jogo = tipo && JOGO.get(+TIPO.find(([r]) => r.test(u))[0].exec(u)[1]);
    if (tipo && !jogo) erros.push(`fonte de jogo sem nome: ${u}`);
    return [tipo ? `${tipo}: ${jogo}` : PAGINA[u.replace(/^https?:\/\/(www\.)?/, '')] || `${site(u)}: ${pagina(u).replace(/[-_]/g, ' ')}`, u, `lida em ${LIDO}`]; };
  const elos = (caminhos) => unicas([].concat(caminhos).flatMap((c) => (no(c)?.fontes || []).map((f) => elo(typeof f === 'string' ? f : f.url))));
  const enderecos = (s) => [...s.matchAll(/https?:\/\/[^\s"')\]]+/g)].map(([u]) => elo(u.replace(/[.,;]$/, '')));

  const MEDIDA = [DOC_FONTE[0].replace('decisão nossa', 'medida nossa'), ...DOC_FONTE.slice(1)];

  // ---------- as nove, uma lição para cada ----------
  if (NOVE.map((x) => x.id).join() !== IDS.join()) erros.push('nove.NOVE não segue a ordem de nove.NOME');
  if (tabela('### Lugar certo rende mais').length !== 10) erros.push('nove.mjs diz "dez regras de lugar", e o desenho tem outra conta');
  const cartas = NOVE.map((x) => { confere([x.l, x.prova, x.nao].join(' '), x.de, `nove-${x.id}`); confere(`${x.nosso} ${x.temos}`, 'jogo', `nove-${x.id}, no nosso jogo`);
    return { nome: NOME[x.id], nosso: x.nosso, id: peca(`nove-${x.id}`, { s: 'nove', t: x.t, g: NOME[x.id], l: x.l, foto: `nove_${x.id}`, alt: [x.alt], leg: 'Cena do nosso jogo, na versão 1.3', b: [['Prova', x.prova], ['No nosso jogo', x.temos], ['Evitamos', x.nao]], c: conf(x.de), f: [...elos([...x.de, ...(x.junto || [])]), DOC_FONTE] }) }; });

  // ---------- quem tem cada uma, e o que as críticas dizem ----------
  const TEM = { sim: 'Tem inteira', parte: 'Tem em parte', nao: 'Não tem' }, conta = (j, v) => IDS.filter((k) => j.tem[k] === v).length;
  const jogos = [...P.jogos].sort((a, b) => conta(a, 'nao') - conta(b, 'nao') || conta(b, 'sim') - conta(a, 'sim') || a.nome.localeCompare(b.nome)).map((j) => ({ tem: IDS.map((k) => j.tem[k]), nome: CURTO[j.appid] || j.nome,
    id: peca(`tem-${j.appid}`, { s: 'nove', t: j.nome, l: NOTA[j.appid] || j.nota, b: Object.entries(TEM).map(([v, r]) => [r, IDS.filter((k) => j.tem[k] === v).map((k, i) => (i ? NOME[k].toLowerCase() : NOME[k])).join(', ')]), d: [['Lançamento', String(j.ano)], ['Lido em', LIDO]], nivel: 'Leitura nossa da loja e das notas do estúdio', f: unicas(j.fontes.map(elo)) }) }));
  if (jogos.some((j) => j.tem.some((v) => !TEM[v]))) erros.push('publico.jogos tem uma marca que não é sim, parte nem nao');
  const T = P.contagem.total, [, POS, NEG] = /\((\d+) positivas, (\d+) negativas/.exec(P.contagem.como) || [], LIDAS = +/(\d+) no total/.exec(P.contagem.como)?.[1];
  if (+POS + +NEG !== LIDAS) erros.push('publico.contagem.como não fecha a soma das críticas');
  // do que mais puxa ao que mais espanta: elogio em crítica positiva menos queixa em crítica negativa
  const vozes = P.mecanicas.map((m) => { const c = T[m.id]; return { nome: NOME[m.id], bem: c.bem_em_positiva, mal: c.mal_em_negativa, id: peca(`voz-${m.id}`, { s: 'nove', u: 'críticas que reclamam e que elogiam', t: `${NOME[m.id]}: o que dizem`, l: `Elogiada em ${c.bem_em_positiva} das ${POS} positivas e reclamada em ${c.mal_em_negativa} das ${NEG} negativas.`,
    b: [['Vira queixa', frases(m.risco, 1)], ['Na página da loja', frases(m.na_loja, 2)]], d: [['Falam dela', `${c.falam} das ${LIDAS} críticas`], ['Pedem mais', String(c.pedem)]], nivel: 'Contagem de um leitor só', f: unicas(m.prova.flatMap(enderecos)) }) }; }).sort((a, b) => (b.bem - b.mal) - (a.bem - a.mal) || b.bem - a.bem);
  const leitura = peca('voz-leitura', { s: 'nove', t: 'Reclamar não é largar', m: 'Com todas as letras, só duas das 220 negativas contam que saíram por isso. Quem marcou as críticas foi um leitor só.', l: confere('Com todas as letras, só duas das 220 negativas contam que saíram por uma das nove.', 'publico.contagem', 'voz-leitura'),
    b: [['Como contamos', confere('As 10 positivas e as 10 negativas mais votadas de cada jogo, em inglês, lidas uma a uma. São 23 jogos: os vinte da tabela, Sandcastle, HavenCraft e Cat Isle.', 'publico.contagem', 'voz-leitura')], ['A ressalva', 'Quem marcou cada uma foi um leitor só, e a mesma crítica pode contar em mais de uma mecânica.']], nivel: 'Contagem de um leitor só', f: elos('publico.respostas.1') });
  const decima = peca('nove-decima', { s: 'nove', t: 'Por que não uma décima', m: confere('Havendock foi de 91% para 53% de críticas positivas enquanto somava ilha, robô e final. As datas batem, mas não provam a causa.', 'publico.avisos.0', 'nove-decima'), l: confere('Havendock foi de 91% para 53% de críticas positivas enquanto somava ilha, robô e final.', 'publico.avisos.0', 'nove-decima'),
    b: [['A ressalva', confere('São os mesmos meses de 2023 e de 2025. As datas batem, e há crítica dizendo isso, mas não prova a causa.', 'publico.avisos.0', 'nove-decima')], ['O contrário', confere("Rusty's Retirement somou inverno e bicho e seguiu com 97% ou mais: o novo ficou fora do caminho.", 'publico.avisos.1', 'nove-decima')]], nivel: 'Datas que batem, sem prova de causa', f: elos(['publico.avisos.0', 'publico.avisos.1']) });

  // ---------- um mestre para cada ----------
  if (MESTRES.map((x) => x.id).join() !== IDS.join()) erros.push('nove.MESTRES não segue a ordem de nove.NOME');
  const mestres = MESTRES.map((x) => { const j = no(x.de), nome = x.nome || j.nome; confere([x.certo, x.irritou, x.l, x.b[0], x.b[1]].join(' '), x.de, `mestre-${x.id}`);
    return { nome: NOME[x.id], certo: x.certo, irritou: x.irritou, id: peca(`mestre-${x.id}`, { s: 'nove', t: nome, g: `Mestre em: ${NOME[x.id].toLowerCase()}`, o: nome, l: x.l, i: menor(x.cena), I: x.cena, a: `Cena de ${nome}`, b: [['O que deu certo', x.b[0]], ['O que irritou', x.b[1]], ['Levamos', x.b[2]]], c: conf(x.de), f: elos(x.de) }) }; });

  // ---------- o que mudou, o que caiu, o que ficou guardado ----------
  const mudou = MUDOU.map((x) => { confere(`${x.antes} ${x.l}`, 'jogo', `mudou-${x.id}`); confere(x.porque, x.de, `mudou-${x.id}`);
    return { antes: x.antes, id: peca(`mudou-${x.id}`, { s: 'nove', t: x.t, l: x.l, b: [['Na 1.2', x.antes], ['Por quê', x.porque]], nivel: x.medido ? 'Medido no nosso jogo, com a fonte conferida' : 'Sugestão da pesquisa, com a fonte conferida', f: [...elos(x.de), x.medido ? MEDIDA : DOC_FONTE] }) }; });
  const daLista = (grupo, lista, faz) => lista.map((x) => { const a = no(x.de); if (!!a.caiu !== (grupo === 'caiu')) erros.push(`${grupo}-${x.id}: o JSON diz outra coisa sobre ter caído`); return peca(`${grupo}-${x.id}`, { s: 'nove', t: x.t, l: x.l, b: faz(x, a), nivel: 'Conferida abrindo as fontes', f: elos(x.de) }); });
  const caiu = daLista('caiu', CAIU, (x, a) => { confere(x.era, x.de, `caiu-${x.id}`); return [['Era assim', x.era], ['Por que caiu', data(a.caiu)]]; });
  const guardado = daLista('guardado', GUARDADO, (x) => [['Por quê', confere(x.porque, x.de, `guardado-${x.id}`)]]);
  const fica = daLista('fica', FICA, (x) => [['Por quê', confere(x.porque, x.de, `fica-${x.id}`)]]);
  const HUMOR = 'Em 36 vilas jogadas pelo robô, quem cuida dos gnomos passa de 72% a 97% do serviço com o humor cheio. Nada que pague em humor muda a partida.';
  const humor = peca('nove-humor', { s: 'nove', t: 'O humor vive no teto', l: confere(HUMOR, 'jogo', 'nove-humor'), b: [['O que isso derrubou', 'Cinco sugestões que pagavam em humor, entre elas casa que dá mais conforto e enfeite que alcança mais longe.'], ['O que fica em aberto', 'Depois do dia 4, quando vem o predinho, a casa pequena só tem a beleza a seu favor.']], nivel: 'Medido no nosso jogo', f: [MEDIDA] });

  const ids = [...cartas, ...jogos, ...vozes, ...mestres, ...mudou].map((x) => x.id).concat(leitura, decima, caiu, guardado, fica, humor);
  return { ids, dados: { lido: LIDO, colunas: IDS.map((k) => NOME[k]), cartas, jogos, inteiras: IDS.map((k) => P.jogos.filter((j) => j.tem[k] === 'sim').length), positivas: +POS, negativas: +NEG, lidas: LIDAS, vozes, leitura, decima, mestres, mudou, caiu, guardado, fica, humor },
    // o que está escrito à mão no index.html: [frase, quanto ela diz, quanto a pesquisa tem]
    escrito: [['42 jogos', 42, new Set(fichas.map((j) => j.appid || j.nome)).size], ['450 críticas', 450, LIDAS], ['Vinte jogos', 20, jogos.length], ['15 caíram', 15, nCaiu], ['De 45 sugestões', 45, ajustes.length], ['26 entraram', 26, ajustes.length - nCaiu - GUARDADO.length - FICA.length], ['2 ficaram guardadas', 2, GUARDADO.length], ['2 pediam para não mexer', 2, FICA.length], ['Nenhum tem as nove inteiras', 0, jogos.filter((j) => j.tem.every((v) => v === 'sim')).length]] };
}
