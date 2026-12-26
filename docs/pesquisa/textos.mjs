// As linhas curtas do quadro, escritas à mão. Aqui se mexe em texto; em dados/ se mexe em número.
//
// Cada linha com número diz de onde ele veio em `de` (caminho dentro dos JSONs, ou "jogo" para o
// docs/03-desenho-do-jogo.md). montar.mjs procura cada número da linha naquele lugar e para com erro
// se não achar: assim um texto velho não sobrevive a uma pesquisa nova.
//
// `mesa` é a versão curta da linha, quando a do cartão é comprida demais para a mesa.
// `quem` é a assinatura embaixo da linha: [quem disse, caminho da fonte]. O mês sai da data da fonte, e o
// nome tem de ser o do site lido (montar.mjs confere).
// O cartão de uma peça tem até quatro blocos, sempre nesta ordem: lição, prova, levamos, evitamos. O nível de
// confiança nunca se escreve aqui: sai do JSON, e o que não tem nível lá aparece sem nível.

export const VEREDITO = {
  fatos: [
    { id: 'fato-rei', titulo: 'Cobrar já vendeu', n: '600 mil', t: 'cópias do The King is Watching, em que o povo só trabalha sob o olhar do rei.',
      quem: [['Anúncio da editora', 'mercado.mecanicas.0.fontes.1']], de: ['mercado.mecanicas.0', 'mercado.avisos.9'],
      prova: 'Foram mais de 200 mil em cerca de duas semanas, em ago/2025. O Raijin, de fora, estima 256,5 mil no total: estimativa não é venda.',
      levamos: 'A regra de cobrar na frente de tudo: na capa, no vídeo e no primeiro minuto do jogo.', evitamos: 'Contar só com a piada. Get to Work, Gnomes! já acorda gnomo que dorme.' },
    { id: 'fato-preco', titulo: 'O nosso preço tem público', n: '17,3%', t: 'dos aconchegantes de US$ 10 a 15 passam de mil avaliações. Na Steam inteira, 4,2%.',
      quem: [['Steam Page Analyzer', 'mercado.generos.1.fontes.0']], de: ['mercado.generos.1', 'mercado.generos.0', 'mercado.veredito'],
      prova: 'Entre US$ 5 e 10 são 7,8%; entre 15 e 20, 13,7%.',
      levamos: 'Miramos US$ 9,99 a 14,99 e fechamos com o jogo pronto.', evitamos: 'Vender como colônia funda: até US$ 15, menos de 5% das colônias passam de mil avaliações.' },
    { id: 'fato-mao', titulo: 'A mão passa na prova dura', n: '4,1%', t: 'dos jogos de ofício com a mão chegam a mil avaliações na régua mais dura. Colônia, 1,0%.',
      quem: [['How To Market A Game', 'mercado.generos.2.fontes.0']], de: ['mercado.generos.2', 'mercado.generos.0', 'mercado.avisos.0'],
      prova: 'Em 2025 foram 43 jogos de ofício com mil avaliações. De colônia, 2 acertos em 193.',
      levamos: 'Um gesto próprio por tarefa: cutucar, pegar, arremessar, dar corda.', evitamos: 'Botão de painel que faz sozinho o que a mão faria.' },
    { id: 'fato-dupla', titulo: 'Dupla pequena vende', n: '616 mil', t: 'cópias do Tiny Glade em menos de um mês, feito por 2 pessoas.',
      quem: [['GameDiscoverCo', 'mercado.mecanicas.5.fontes.0']], de: ['mercado.mecanicas.5', 'licoes.23'],
      prova: 'Saiu com 1.375.441 pessoas na lista de desejos, em out/2024.',
      levamos: 'Vila de mesa, bonita de qualquer lado, que o jogador quer fotografar.', evitamos: 'Ficar só na beleza: lá não há meta, e o tempo mediano é de 1 h 04 min.' },
  ],
};

// Segunda parte do veredito: a aposta. `prova` vai na mesa, embaixo da foto.
export const APOSTA = {
  trio: [
    { id: 'trio-luz', foto: 'lampiao', alt: 'Lampião da vila aceso por vaga-lumes', titulo: 'Cochilo vira luz', prova: 'Aposta nossa: não achamos jogo que confirme.', de: ['concorrentes.lacuna'],
      licao: 'Quem cochila de dia rende vaga-lume, e vaga-lume acende o lampião da noite.', provaLonga: 'Nenhum dos 32 vizinhos lidos paga o sono com defesa. Só teste com jogador responde se funciona.',
      levamos: 'A escolha de deixar dormir: quem acorda todo mundo produz muito e passa a noite no escuro.', evitamos: 'Sono que só atrapalha, com medidor que esvazia.' },
    { id: 'trio-casa', foto: 'bota', alt: 'A Bota Velha na nossa vila, com telhado, porta e chaminé', titulo: 'Casa de coisa perdida', prova: "Burglin' Gnomes, em que objeto comum vira tesouro: 7.791 avaliações.", de: ['mercado.avisos.6', 'concorrentes.lacuna'], fonte: 3844970,
      licao: 'Bota vira casa, régua vira ponte, estojo vira cama.', provaLonga: 'É o jogo de gnomo com mais avaliações entre os 32 lidos.',
      levamos: 'Cada objeto só entra na função que o tamanho permite.', evitamos: 'A bagunça em grupo pela internet: aqui a vila é para jogar sozinho e com calma.' },
    { id: 'trio-herdeiro', foto: 'herdeiro_perto', alt: 'Gnoma criança com um gorro grande demais', titulo: 'Herdeiro com mania', prova: 'Mewgenics, que cruza gerações de gatos: 1 milhão de cópias na primeira semana.', de: ['mercado.mecanicas.8', 'mecanicas.geracoes'],
      licao: 'O velho dorme pela última vez, e o herdeiro chega com o gorro dele.', provaLonga: 'Medieval Dynasty, que também tem gerações, soma 53.479 avaliações. Contraexemplo: Generation Exile, com 56.',
      levamos: 'Metade das vezes o herdeiro puxa a mania do velho.', evitamos: 'Filho que não puxa nada dos pais, queixa feita ao Wildermyth.' },
  ],
  entra: ['Mão que cutuca, pega e solta', 'Oito manias, cada uma com truque', 'Noite com quatro ladrões', 'Casa feita de coisa perdida', 'Velhice que deixa herdeiro'],
  fora: ['Combate direto', 'Fome que mata', 'Árvore de tecnologia', 'Multijogador', 'Vila no canto da tela, por enquanto'],
  risco: { id: 'risco', titulo: 'O risco é crescer demais', t: 'Os acertos rápidos levaram de 4 a 10 meses, com 2 pessoas. O nosso teto é de 27 tipos de lugar, 8 manias e 4 ladrões.',
    de: ['mercado.avisos.4', 'mercado.avisos.3', 'mercado.veredito', 'jogo'],
    prova: 'Super Fantasy Kingdom levou 4 anos de 1 pessoa. Jogo de construir e administrar é chamado de caro, complexo e demorado.',
    levamos: 'Uma ideia manda nas outras: a preguiça. Corte até caber em um ano.', evitamos: 'Somar colônia, deus, idle, gerações e defesa com o mesmo peso.' },
};

// Quem fez, em quanto tempo e quanto vendeu. A venda por pessoa e mês é conta de montar.mjs, sobre
// estes números. `aberto` marca prazo que a fonte dá como "pouco mais de".
export const PEQUENO = {
  jogos: [
    { id: 'peq-orc', jogo: 'Sir, We Have an Orc Problem', faz: 'laço curto de melhoria', gente: 2, meses: 4, prazo: '4 meses e pouco', aberto: true, total: 200e3, vendeu: '200 mil cópias', de: 'mercado.generos.4', quem: [['How To Market A Game', 'mercado.generos.4.fontes.1']] },
    { id: 'peq-bills', jogo: 'Bills Must Be Paid', faz: 'laço curto de melhoria', gente: 2, meses: 7, prazo: '7 meses', total: 330e3, vendeu: '330 mil cópias em 20 dias', de: 'mercado.generos.4', quem: [['How To Market A Game', 'mercado.generos.4.fontes.1']] },
    { id: 'peq-tower', jogo: 'Tower Factory', faz: 'automação', gente: 1, meses: 16, prazo: '16 meses', total: 52e3, vendeu: '52 mil cópias em 1 ano', de: 'mercado.generos.6', quem: [['How To Market A Game', 'mercado.generos.6.fontes.3']] },
    { id: 'peq-dudes', jogo: 'How Many Dudes?', faz: 'baralho roguelike', gente: 7, meses: 12, prazo: '1 ano', total: 242e3, vendeu: '242 mil cópias em três semanas', de: 'mercado.generos.11', quem: [['How To Market A Game', 'mercado.generos.11.fontes.1']] },
  ],
  // O teto é decisão: 1 pessoa, até caber em um ano.
  nosso: { id: 'peq-nosso', jogo: 'Bora, Gnomo!', faz: 'colônia em miniatura', gente: 1, meses: 12, prazo: 'um ano', de: ['mercado.veredito', 'mercado.avisos.4.risco'],
    licao: 'Este é o nosso teto, não uma previsão: 1 pessoa e um ano, no máximo.', levamos: 'Se não couber no prazo, sai lugar da vila, não sai mania de gnomo.' },
  // Faturamento, em dólar. `nota` diz o que a fonte dá, ou não dá, da equipe.
  dolares: [
    { id: 'din-farmer', jogo: 'The Farmer Was Replaced', faz: 'máquina que solta a mão', v: '6,8', de: 'mercado.mecanicas.7', quem: [['AppMagic, estimativa', 'mercado.mecanicas.7.fontes.0']] },
    { id: 'din-rusty', jogo: "Rusty's Retirement", faz: 'fazenda no canto da tela', v: '4,5', de: 'mercado.generos.5', quem: [['AppMagic, estimativa', 'mercado.generos.5.fontes.2']] },
    { id: 'din-scritchy', jogo: 'Scritchy Scratchy', faz: 'raspar bilhete com a mão', v: '3', de: 'mercado.mecanicas.1', quem: [['AppMagic, estimativa', 'mercado.mecanicas.1.fontes.2']] },
    { id: 'peq-gnomes', jogo: 'Gnomes', faz: 'defesa com dia e noite', total: 367484, gente: 2, meses: 10, vendeu: 'US$ 367.484 em 4 meses', de: 'mercado.generos.3', quem: [['How To Market A Game', 'mercado.generos.3.fontes.1']] },
  ],
  contra: [
    { id: 'aviso-pedacos', titulo: 'Quatro já usam pedaços', t: 'Povo vigiado em The King is Watching, gnomo que dorme em Get to Work, Gnomes!, mão e noite em Masters of Albion, mão que arrasta em Dilly-draggy Taffy Town.',
      mesa: 'The King is Watching, Masters of Albion, Dilly-draggy Taffy Town e Get to Work, Gnomes!',
      quem: [['Steam', 'mercado.avisos.1.fontes.1']], de: ['mercado.avisos.1'],
      prova: 'Em avaliações, na mesma ordem: 11.214, 11, 691 e 1.913.', levamos: 'Mostrar logo no vídeo da loja o que sobra de só nosso: soneca que vira luz, herdeiro e casa de objeto.' },
    { id: 'aviso-cansa', titulo: 'Cutucar pede dia que fecha', t: 'Nos testes do The King is Watching a sessão saía curta. Refeito em partidas, ele passou de 11 horas.',
      quem: [['Resumo no daily.dev', 'mercado.avisos.5.fontes.0'], ['GameDiscoverCo', 'mercado.avisos.5.fontes.1']], de: ['mercado.avisos.5', 'jogo'],
      prova: 'As 11 horas são o tempo mediano, em menos de um mês de loja.', levamos: 'O dia fecha em 5 min 30 s, com noite, conta e recomeço.', evitamos: 'Cutucar sem fim, sem hora para parar.' },
    { id: 'aviso-venceu', titulo: 'Só olhamos vencedor', t: 'Os casos desta mesa deram certo. Na Steam inteira, a mediana é de 11 avaliações.', mesa: 'Na Steam inteira, a mediana é de 11 avaliações.',
      quem: [['Steam Niche Index', 'mercado.avisos.10.fontes.1']], de: ['mercado.avisos.10', 'mercado.avisos.7'],
      prova: 'A própria How To Market A Game avisa: o mais provável é o jogo feito na onda falhar.', levamos: 'Demo e teste com jogador antes de gastar o ano inteiro.' },
    { id: 'aviso-copia', titulo: 'Copiar ficou rápido', t: 'Needle In A Haystack Simulator tinha 8 imitações antes de sair. Piada única é fácil de copiar.', mesa: 'Needle In A Haystack Simulator tinha 8 imitações antes de sair.',
      quem: [['GamesRadar', 'mercado.avisos.8.fontes.1'], ['How To Market A Game', 'mercado.avisos.8.fontes.0']], de: ['mercado.avisos.8'],
      prova: 'Os outros sinais de jogo fácil de copiar: arte neutra, gênero convencional e conteúdo todo gerado por regra.', levamos: 'Demo pronta antes de mostrar a ideia em vídeo. A arte de miniatura conta a favor.' },
  ],
};

// Ordem de mercado.generos. `curto` é o nome na barra. `dura` é a taxa na régua dura (HTMAG) e `dinheiro`,
// a faixa em dólar: os dois são conferidos contra o gênero. `so: 'dura'` é gênero que a régua larga não mediu;
// `contagem` é o que contamos nós, sem nenhuma das duas. null fica fora da mesa: a pesquisa não achou taxa.
// `nosso` põe o gorro na linha: é prateleira em que o jogo entra.
export const GENEROS = [
  { curto: 'Colônia', nosso: true, dura: '1,0', dinheiro: '150 a 400 mil', licao: 'É a melhor chance da régua larga, e recebe menos jogos que aconchegante, idle ou automação.', levamos: 'O rótulo da página na loja, com mapa pequeno e poucos gnomos.', evitamos: 'O tamanho: é gênero caro e demorado.' },
  { curto: 'Aconchegante', nosso: true, licao: 'Os que estouraram no último ano têm um verbo na descrição: consertar, carimbar, costurar, varrer.', levamos: 'O clima. O nosso verbo é cutucar.', evitamos: 'Vender só a fofura, sem dizer o que se faz.' },
  { curto: 'Ofício com a mão', nosso: true, so: 'dura', licao: 'Na gestão, um botão limpa o banheiro. No ofício, você limpa.', levamos: 'A mão que desce do céu, com um gesto para cada tarefa.', evitamos: 'Painel no lugar do gesto.' },
  { curto: 'Defesa com torres', licao: 'Defesa pura fica abaixo da média da Steam. Ela se sustenta com outra camada, como erguer base.', levamos: 'O ladrão como prazo do dia: poucos, e com o lado avisado.', evitamos: 'Torre para administrar.' },
  { curto: 'Idle', dura: '2,8', licao: 'É onde equipe pequena acertou mais rápido em 2026.', levamos: 'O laço curto entre um dia e outro.', evitamos: 'O jogo que joga sozinho.' },
  { curto: 'Janelinha de mesa', contagem: true, licao: 'Ideia boa que já foi copiada. Vence quem ocupa pouco espaço e não cobra atenção.', levamos: 'Um modo extra, depois do lançamento.', evitamos: 'Fazer disso o produto.' },
  { curto: 'Automação', dura: '1,2', dinheiro: '200 a 500 mil', licao: 'Acerta quem cobra mais e entrega muitas horas.', levamos: 'A máquina como prêmio do meio do jogo.', evitamos: 'Máquina na capa.' },
  { curto: 'Construtor de cidade', dura: '0,5', dinheiro: '75 a 250 mil', licao: 'Quem escapa tem cara própria, como a praça bonita de Town to City.', levamos: 'Prédio novo como recompensa do dia.', evitamos: 'Planilha.' },
  { curto: 'Jogo de deus', contagem: true, licao: 'A etiqueta não ajuda, e os dois mais parecidos com a nossa mão foram mal.', levamos: 'A mão.', evitamos: 'O rótulo.' },
  { curto: 'Colecionar criaturas', licao: 'Vence o bicho com jeito próprio, que vira história para contar.', levamos: 'Gnomo com mania e família já faz esse papel.' },
  { curto: 'Survivors-like', licao: 'A porcentagem engana: a etiqueta é de maio de 2026, e jogo conhecido recebe etiqueta nova antes dos outros.', levamos: 'Uma regra simples segura o jogo.', evitamos: 'O gênero, que está fora do tema.' },
  { curto: 'Baralho roguelike', dura: '5,1', dinheiro: '100 a 300 mil', nota: 'todo roguelite', licao: 'Vence quem muda o jeito de jogar, com regra funda e muito teste.', levamos: 'Partida que sai diferente a cada vez, pelas manias.', evitamos: 'O gênero: abaixo de US$ 10 quase ninguém passa.' },
  null,
];

export const MERCADO = {
  reguas: [
    { nome: 'Régua larga', quem: [['Steam Niche Index', 'mercado.avisos.0.fontes.0']] },
    { nome: 'Régua dura', quem: [['How To Market A Game', 'mercado.avisos.0.fontes.1']] },
  ],
  dinheiro: { t: 'Faturamento bruto', quem: [['Estimativa', 'mercado.generos.0.fontes.2']] },
  comparar: { id: 'regua', titulo: 'Compara, não promete', t: 'A larga conta todo jogo com a etiqueta. A\u00a0dura põe cada acerto em um gênero só.', de: ['mercado.avisos.0', 'mercado.generos.0'],
    prova: 'Colônia tem 13,7% em uma e 1,0% na outra. O faturamento é estimado, bruto, e só de quem passou de 100 avaliações.', levamos: 'Comparar gêneros dentro da mesma régua, e nunca prometer a taxa a ninguém.' },
  // a frase da colônia sobe para a mesa, com a foto de um dos dois jogos que ela cita
  morador: { id: 'morador', titulo: 'Morador teimoso vence', t: 'Vence quem tem morador com vontade própria e sistemas que se cruzam.', de: ['mercado.generos.0'], img: 294100, quem: [['Leitura nossa de RimWorld e Timberborn', 'mercado.generos.0.fontes.0']],
    prova: 'Com construção de base, 23,1% das colônias passam de mil avaliações; com gestão, 22%.', levamos: 'Oito manias que se cruzam com sono, noite e vizinho.', evitamos: 'Mapa grande e muito gnomo: colônia é gênero caro e demorado.' },
  // Chance de mil avaliações por faixa de preço: [faixa em dólar, aconchegante, colônia]. A fonte dá um
  // número só para a colônia até US$ 15.
  faixas: [['até 5', '2,7%', '5%'], ['5 a 10', '7,8%', '5%'], ['10 a 15', '17,3%', '5%'], ['15 a 20', '13,7%', '13,3%'], ['mais de 20', '45,2%', '55,8%']],
  faixaNossa: 2,
  preco: { id: 'preco', titulo: 'Preço escolhe o rótulo', t: 'De US$ 10 a 15 acerta o aconchegante, não a colônia. Miramos US$ 9,99 a 14,99 (R$ 31 a 47) e fechamos com o jogo pronto. A história dura uns 60 minutos, e a vila segue sem fim.',
    mesa: 'Miramos US$ 9,99 a 14,99 (R$ 31 a 47) e fechamos com o jogo pronto. A\u00a0história dura uns 60 minutos, e a vila segue sem fim.', de: ['jogo', 'mercado.veredito', 'mercado.generos.0', 'mercado.generos.1', 'mercado.lancamento.6', 'mercado.lancamento.7'],
    prova: 'Colônia até US$ 15 acerta menos de 5%. Preço alto anda junto com jogo maior e não é a causa do acerto.', levamos: 'Na loja, o jogo é colônia aconchegante em miniatura.', evitamos: 'Cobrar como colônia grande um jogo de história curta.' },
};

// "Como se vende": cinco lições de lançamento e o nosso rascunho de capa.
export const VENDER = {
  capa: { id: 'vende-capa', titulo: 'Mão e gnomo dormindo', t: 'Os pequenos que estouraram vendem uma ação que cabe em uma linha.', de: 'mercado.lancamento.0', quem: [['Steam Page Analyzer', 'mercado.lancamento.0.fontes.0']],
    prova: 'Consertar consoles, carimbar cartas, cortar vestidos, varrer folhas: cada um diz o que se faz.', levamos: 'A mão gigante cutucando um gnomo que dorme.', evitamos: 'Vila ao longe, que não explica nada.' },
  licoes: [
    { id: 'vende-demo', titulo: 'Demo meses antes', t: 'Bills Must Be Paid foi de 528 para mais de 61 mil na lista de desejos, depois da demo.', de: 'mercado.lancamento.2', quem: [['How To Market A Game', 'mercado.lancamento.2.fontes.0']],
      prova: 'Na mediana, 19,3% de quem joga uma demo põe o jogo na lista de desejos.', levamos: 'Demo com 2 ou 3 dias de vila, meses antes do festival de demos da Steam.' },
    { id: 'vende-idioma', titulo: 'Dez idiomas de saída', t: '66% dos jogadores da Steam não usam inglês. Chinês entra no primeiro dia.', de: 'mercado.lancamento.9', quem: [['Valve, no GameDev Reports', 'mercado.lancamento.9.fontes.0']],
      prova: 'Dos 43 jogos que abrimos na loja, 38 têm 10 idiomas ou mais.', levamos: 'Pouco texto na tela, para traduzir barato.' },
    { id: 'vende-lista', titulo: 'Data só com lista cheia', t: 'A meta é 8 mil na lista de desejos antes de marcar o dia do lançamento.', de: 'mercado.lancamento.4', quem: [['How To Market A Game', 'mercado.lancamento.4.fontes.0']],
      prova: 'O calendário pessoal da Steam pede de 8 mil a 30 mil para mostrar um jogo.', levamos: 'Com a lista cheia, data marcada cedo: o calendário mostra o jogo até 2 meses antes.' },
    { id: 'vende-video', titulo: 'Vídeo só acende', t: 'Em How Many Dudes?, dois vídeos deram 769 na lista de desejos. A demo deu 36.946.', de: 'mercado.lancamento.5', quem: [['How To Market A Game', 'mercado.lancamento.5.fontes.0']],
      prova: 'A demo ficou 24 dias na vitrine de grátis, no Natal de 2025.', levamos: 'Uma cena curta por mania de gnomo, e a demo pouco antes do Natal.' },
  ],
  nome: { id: 'aviso-nome', titulo: 'Gnomo sozinho some', t: 'A busca da Steam por gnomes já devolve seis títulos. O nosso leva outra palavra forte: Bora.', de: ['mercado.avisos.6'], quem: [['Steam', 'mercado.avisos.6.fontes.0']],
    prova: "Os maiores são Burglin' Gnomes, com 7.791 avaliações, e Gnomes, com 1.892.", levamos: 'Nome com verbo, que já diz o que fazer.', evitamos: 'Gnome solto no título.' },
};

// Ordem de mercado.mecanicas. `t` é por que paga; `n` é a prova; `img` é o appid do jogo da foto. O grupo sai
// da nota de encaixe, que é nossa. Contagem de avaliação é a da loja da Steam, que está em analogos.
export const GRUPOS_MECANICA = [
  { nome: 'Vem primeiro', de: 9 }, { nome: 'Vem depois', de: 7 }, { nome: 'Fica de fora', de: 0 },
];
export const MECANICAS = [
  { titulo: 'Cobrar é o jogo', t: 'Uma regra só, que cabe em uma frase e já obriga a escolher quem acordar.', n: 'The King is Watching: 600 mil cópias, diz a editora.', img: 2753900,
    levamos: 'O cutucão é a primeira coisa que a mão faz, antes de qualquer menu.', evitamos: 'Repetir sem fim. Cada mania pede um toque diferente.' },
  { titulo: 'A mão vende', t: 'O gesto se entende sem legenda.', n: 'Scritchy Scratchy, de raspar bilhete, passou de US$ 3 milhões.', img: 3948120,
    levamos: 'Gnomo esperneando no ar, gorro que cai, baque na madeira.', evitamos: 'Corpo demais ao mesmo tempo: tem de rodar em PC fraco.' },
  { titulo: 'Defeito vira história', t: 'Mania cruzada rende muita cena com pouca arte.', n: 'RimWorld: 213.887 avaliações, 97% positivas.', de: ['analogos.jogos.4'], img: 294100, cena: 1,
    levamos: 'A mania aparece no corpo e no barulho do gnomo.', evitamos: 'Ficha de atributos.' },
  { titulo: 'Noite dá prazo', t: 'O mesmo mapa serve a dois momentos.', n: 'Thronefall: 95% de aprovação. Masters of Albion: 66%.', de: ['analogos.jogos.19', 'mercado.mecanicas.3'], img: 2239150,
    levamos: 'As duas metades conversam: o sono do dia acende a noite.', evitamos: 'Contar só com a divisão. O dia precisa ter graça própria.' },
  { titulo: 'Fofo que morde', t: 'O susto vem do texto, da pose e do som, sem regra nova.', n: 'Cult of the Lamb: 115.426 avaliações, 95% positivas.', de: ['analogos.jogos.20'], img: 1313140,
    levamos: 'Acordar quem só quer dormir é a piada. A velhice dá o peso.', evitamos: 'Sangue e castigo cruel, que espantam o público aconchegante.' },
  { titulo: 'Olhar já vende', t: 'Foto de jogador divulga o jogo.', n: 'Tiny Glade: 616 mil cópias em menos de um mês.', img: 2198150,
    levamos: 'Lente de miniatura e sol baixo, com modo foto: pausa, câmera solta e moldura.', evitamos: 'Luz bonita que só roda em PC caro.' },
  { titulo: 'Procurar diverte', t: 'Usa o cenário que já existe.', n: 'Dos jogos de achar objeto, 10,3% passam de mil avaliações.', img: 435400,
    levamos: 'Barril que treme, moita com gorro: cada coisa perdida vira esconderijo.', evitamos: 'Travar o dia de quem não acha.' },
  { titulo: 'Máquina é prêmio', t: 'Dá horas de jogo com regra, sem fase nova.', n: 'The Farmer Was Replaced: US$ 6,8 milhões.', img: 2060160,
    levamos: 'No começo você cutuca; no fim, a vila anda.', evitamos: 'Máquina que resolve tudo. Cada uma pede um gnomo por perto.' },
  { titulo: 'Herdeiro traz de volta', t: 'Outra barba, outra mania: motivo para voltar amanhã.', n: 'Mewgenics: 1 milhão de cópias na primeira semana.', img: 686060,
    levamos: 'Chega depois da primeira hora e dá peso ao fofo.', evitamos: 'Pôr na capa. Quem vende é o cutucão.' },
  { titulo: 'Rodada curta prende', t: 'Duas duplas fizeram a sua em 4 a 7 meses.', n: 'Bills Must Be Paid: 330 mil cópias em 20 dias.', img: 4421010,
    levamos: 'O dia de poucos minutos já é a rodada, com uma escolha por noite.', evitamos: 'Virar só número subindo.' },
  { titulo: 'Canto da tela lotou', t: 'O jogo fica aberto o dia inteiro num canto da tela.', n: 'De 232 lançados até setembro, 7 chegaram a mil avaliações.', img: 2666510, cena: 1,
    levamos: 'O tema cabe, como modo extra: gnomo enrolando enquanto você trabalha.', evitamos: 'Estrear aí. Cena 3D ligada o dia todo pesa em PC simples.' },
];

// Quem já fez. Os seis grandes têm a captura que mostra o momento da lição: [appid, qual captura do JSON].
export const ANALOGOS_GRANDES = [[1330360, 1], [322330, 0], [1121640, 1], [3314070, 1], [2198150, 1], [2666510, 0]];
// Ordem em que os grupos se empilham na lista: dois por coluna.
export const GRUPOS_ANALOGOS = ['Mão de deus', 'Noite perigosa', 'Gente com vontade própria', 'Miniatura e diorama', 'Automação aconchegante', 'Gerações'];
// appid: [título, o que levamos, o que não repetir, onde entrou no jogo]. O quarto é o id de uma peça de
// "Nosso jogo" ou o nome da obra no documento; sem ele, é ideia guardada, e o quadro diz isso.
export const ANALOGOS = {
  1996630: ['Tapa tem preço', 'Cutucão acelera por segundos, mas irrita', 'controle sem ajuste', 'escada-0'],
  25990: ['Convite chama', 'Doce no posto chama, e cada um decide se vai', 'travar no cenário'],
  352720: ['A mão cansa', 'Arremessar gasta o fôlego da mão', 'prometer tudo'],
  1330360: ['Mão tem turno', 'De dia a mão cutuca; de noite, espanta ladrão', 'tutorial confuso', 'noite'],
  294100: ['Mania se mede', 'Dorminhoco trabalha menos, e o cochilo rende mais', 'cobrar pelo básico', 'mania-0'],
  975370: ['Cisma vira arte', 'Gnomo cisma com um objeto e faz peça única', 'regra escondida'],
  457140: ['Dormir rende', 'Ele apaga em qualquer lugar; deixar dá vaga-lume', 'crise sem pausa', 'laco'],
  3314070: ['Objeto chama gente', 'Quem foge do posto vai ao barril', 'perder o jogo salvo', 'Barril'],
  1336490: ['Fuga dá aviso', 'Arruma a trouxa antes de sair, e dá para pegar', 'letra miúda', 'mania-3'],
  1817800: ['Gente é esteira', 'Gnomo leva a carga; se cochila, a fila para', 'jogar fora no fim'],
  2666510: ['Fica para depois', 'Vila que roda sozinha num canto da tela', 'ajuda que atrapalha'],
  979120: ['Corda acaba', 'Brinquedo trabalha até a corda acabar', 'demolir a cada nível', 'Moinho de corda'],
  1062090: ['Bicho na roda', 'Gnomo gira a roda; cansado, dorme e ela para', 'desafio que acaba'],
  2198150: ['Peça se ajeita', 'Bota ao lado da lata ganha degrau, sem menu', 'pouca peça'],
  1291340: ['Vizinho muda', 'Lápis ao lado de lápis vira cerca', 'esgotar rápido'],
  1121640: ['Carinho convence', 'O cabeça-dura obedece se gostar da mão', 'obrigar a maltratar'],
  701160: ['Leva uma só', 'Ele pega uma coisa e corre com ela nas costas', 'ciclo repetido', 'ladrao-0'],
  322330: ['Luz protege', 'Trecho apagado é por onde o ladrão entra', 'punir sem ensinar', 'Lampião'],
  323190: ['A conta chega', 'Acordar quem precisa dormir cobra depois', 'um erro e fim', 'dia'],
  2239150: ['Ataque avisa', 'O fim de tarde mostra de que lado vem', 'lugar fixo de obra', 'dia'],
  1313140: ['Velho tem cargo', 'Velho não carrega: ganha função na vila', 'pedido a toda hora', 'Banquinho do velho'],
  246110: ['Mania é herança', 'O herdeiro pode puxar a mania do velho', 'ritmo lento', 'vo'],
  763890: ['Lenda volta', 'Gnomo marcante visita outra partida', 'filho que não puxa'],
  1253920: ['Defeito paga', 'Gnomo difícil some, mas volta com achado', 'melhoria miúda', 'mania-3'],
};

export const MAPA = {
  // Capa para os mais parecidos e para quem marca os extremos; o resto é ponto com nome.
  capas: [4447620, 3552150, 3165650, 5105420, 1581480, 2863640, 4954270, 3844970],
  // nome curto, quando o da loja não cabe
  nomes: { 1330360: 'Fata Deum', 1505940: 'Orc Warchief', 1817800: 'Oddsparks', 2016460: 'Tales of the Shire', 3391220: 'GNOPE', 4447620: 'Get to Work', 768200: 'Smalland', 4139890: 'Trollheim: Gnomes', 1028730: 'Creo' },
  // O eixo de cima a baixo foi conferido olhando uma captura de cada loja. Duas notas dadas pelo texto estavam
  // altas: a captura mostra 3D digital realista. Os JSONs não mudam; a nota nova vale só aqui.
  visto: { quando: '24/12/2026', y: { 4508810: -0.4, 3165650: -0.4 } },
};
export const VIZINHOS = {
  4447620: 'Acordar gnomo já é o jogo. Não cita vila nem noite.',
  3552150: 'A mão pega, carrega e atira. O mundo tem 8 ilhas.',
  3165650: 'Obra de dia, defesa à noite. A loja não cita preguiça.',
  1505940: 'Tapa em preguiçoso custa afeto. O tom é de guerra.',
  5105420: 'Tem o feltro. Não cita humor, mão nem teimosia.',
};
export const VIZINHOS_AO_LADO = [4447620, 3552150, 3165650, 1505940, 5105420];
// A fita de datas vai de novembro de 2026 a abril de 2027; quem só diz "2027" fica na ponta.
export const FITA = { de: '2026-11-01', ate: '2027-05-01' };

// Os dois que a lista de concorrentes não tem: só o que mecanicas.diferenciais.2 diz deles.
export const FORA_DO_MAPA = [
  { id: 'viz-3625210', appid: 3625210, nome: 'Loafing Town', quando: 'lançado em 06/11/2025', t: 'A mão que pega bonecos já existe.', aberto: 'Não achamos jogo que peça delicadeza com quem dorme.' },
  { id: 'viz-3842050', appid: 3842050, nome: 'Ornelia', quando: 'ainda sem data', t: 'A mão que pega bonecos aparece na página da loja.' },
];

export const ARTE = {
  // Quais referências entram em cada parte, na ordem em que se encaixam. A primeira de `arte` é a grande.
  panos: { arte: [[2, 0, 1, 3, 4, 6, 5]], gnomos: [[7, 8, 11, 10, 9, 12], [22, 19, 20, 18, 21]], luz: [[13, 14, 15, 16, 17, 24, 25, 26]] },
  par: [27, 23], // a noite: o que não fazer e o que fazer
  nomes: ['Gnomos', 'Matéria'],
  // nome da obra que não cabe embaixo da foto; no cartão vai inteiro
  obras: { 1: 'The Plucky Squire', 7: 'John Bauer, 1911', 8: 'John Bauer', 20: 'Pinóquio', 27: 'John Bauer, 1914' },
  // Índice em arte.referencias: [título, a lição, no nosso jogo, não copiar]. É leitura nossa de uma imagem.
  linhas: [
    ['Móvel vira prédio', 'Uma luminária comum já dá a escala.', 'Lâmpada queimada é poste de vaga-lumes.', 'Esticar o objeto para caber.'],
    ['Brinquedo vira castelo', 'Bloco e bandeirinha bastam.', 'Dado vira banquinho, sem esculpir nada.', 'Cor forte em tudo: aqui são 4 cores e 1 destaque.'],
    ['Livro aberto é tenda', 'Virado, já é abrigo. Fogo dentro mostra que mora gente.', 'Livro de lombada para cima vira telhado.', 'O breu em volta.'],
    ['Barco que virou casa', 'Troca a função, não a forma.', 'A bota vira casa e continua bota.', 'Reforma que esconde o objeto.'],
    ['Uma casa de marco', 'Casa alta orienta de qualquer ponto.', 'A Bota Velha se vê de toda a vila.', 'O desenho chapado, sem volume.'],
    ['Inseto dá a escala', 'Bicho conhecido mede melhor que placa.', 'Botão, dado e lápis fazem esse papel.', 'Grama realista, folha por folha.'],
    ['Poucos móveis bastam', 'Duas paredes e um chão já são uma casa.', 'Móvel de 4,5 a 9 cm, no tamanho do gnomo.', 'Encher a cena de enfeite.'],
    ['Gorro, nariz e barba', 'Três massas fazem um gnomo.', 'As três se leem de longe em todos.', 'Barba até o chão em todo mundo: é só do velho.'],
    ['Rosto nunca repete', 'Mudam o nariz, a barba e as costas.', 'Oito manias, oito silhuetas.', 'Trocar só a cor do gorro.'],
    ['Corpo de uma forma', 'Forma simples se repete bem em bando.', 'Dorminhoco em pera, cabeça-dura em bloco.', 'O olho grande: o nosso é conta de vidro.'],
    ['Silhueta pelo chapéu', 'Dá para reconhecer em preto.', 'O gorro conta o humor antes do rosto.', 'O traço de livro ilustrado.'],
    ['Mão e nariz grandes', 'A mobília segue a escala do boneco.', 'Cama, mesa e porta têm medida de gnomo.', 'Enfeite sem função.'],
    ['Gesto claro', 'Sem roupa nem detalhe, os braços contam tudo.', 'A pose mostra a preguiça antes do balão.', 'Boneco liso: o nosso tem tricô e remendo.'],
    ['Sol baixo', 'Luz cor de mel, sombra marrom.', 'O sol nunca passa de 38 graus.', 'Câmera no ombro de um herói.'],
    ['Luz que atravessa', 'Luz por trás mostra de que a coisa é feita.', 'Ela atravessa nariz, orelha, folha e vela.', 'Corpo inteiro translúcido.'],
    ['Foco de maquete', 'Topo e base borrados: parece objeto na mesa.', 'O desfoque segue a distância até o foco.', 'Borrar a mão ou um aviso.'],
    ['Raio que aponta', 'O feixe mostra o caminho.', 'Um raio de sol marca o posto no primeiro dia.', 'O resto da cena na penumbra.'],
    ['Uma luz forte', 'Poucas luzes, todas de lado.', 'Uma luz principal, com sombra de borda nítida.', 'Luz de todos os lados.'],
    ['Maquete de verdade', 'Papel, madeira e lâmpada reais.', 'Até 5 materiais em cada construção.', 'Uma textura nova para cada casa.'],
    ['Costura que se vê', 'Ponto e botão grandes aparecem na escala do boneco.', 'Pesponto e tricô maiores que o real.', 'Trama fina, que some de longe.'],
    ['Veio faz a madeira', 'Resina pintada passa por madeira.', 'Veio e nó exagerados em toda tábua.', 'Brilho de resina.'],
    ['Torto conta a idade', 'Telhado torto, parede manchada.', 'Toda peça nossa é um pouco torta.', 'Sombra quase preta.'],
    ['Cada um com seu brilho', 'Barro, pano, vidro e louça brilham diferente.', 'Feltro fosco, latão vivo, vidro com reflexo.', 'Um brilho só para tudo.'],
    ['Azul com janela acesa', 'O olho vai direto ao abrigo.', 'Janela acesa diz quem está em casa.', 'Escurecer tudo por igual.'],
    ['Lampião na névoa', 'Halo curto; o resto continua legível.', 'Cada lampião ilumina só em volta dele.', 'Névoa na frente da vila.'],
    ['Clareira na mata', 'Moldura escura, centro claro.', 'Mata escura em volta, vila clara no meio.', 'O desenho em 2D.'],
    ['Pontos pequenos', 'Muita luz pequena vale mais que um holofote.', 'Vaga-lumes pela vila inteira.', 'Mancha grande de luz quente.'],
    ['Montanha preta', 'Medo e abrigo no mesmo quadro.', 'A mata pesa, e a vila acolhe.', 'O fundo preto: a nossa noite é azul.'],
  ],
  // Certo e errado com foto do nosso jogo.
  certo: { id: 'par-nevoa', titulo: 'Névoa só atrás da vila', fotos: ['bota_nevoa', 'bota'], nao: 'Névoa na frente lava a cor', sim: 'Névoa atrás, cor inteira',
    licao: 'A mesma casa-bota, em duas fotos nossas: com névoa na frente, some; com névoa atrás, salta.', levamos: 'A névoa mora atrás da vila e esconde o fim do mundo.', evitamos: 'Névoa entre a câmera e o gnomo.' },
  // As cinco paletas da pesquisa (arte.paletas), com a hora do jogo em que cada uma vale e a foto do mesmo canto da vila.
  horas: [
    { nome: 'Amanhecer', titulo: 'O sol também boceja', foto: 'hora_amanhecer', paleta: 0, t: 'Névoa rasa e gorro molhado de orvalho.' },
    { nome: 'Manhã', titulo: 'Café antes de tudo', foto: 'hora_manha', paleta: 1, t: 'Luz limpa, grama verde-clara.' },
    { nome: 'Serviço', titulo: 'Hora de render', foto: 'hora_servico', paleta: 2, t: 'Sol alto, sombra curta.' },
    { nome: 'Fim de tarde', titulo: 'Último aviso', foto: 'hora_tarde', paleta: 3, t: 'Sol rasteiro, sombra comprida.' },
    { nome: 'Noite', titulo: 'Cochilo virou luz', foto: 'hora_noite', paleta: 4, t: 'Azul fundo, ponto quente onde tem gente.' },
  ],
  // índice em arte.objetos, na ordem da régua: [índice, nome, de que lado se mede, o que vira]
  regua: [[0, 'Bota', 'de alto', 'casa de família'], [4, 'Livro aberto', 'de comprido', 'tenda'], [1, 'Lápis', 'de alto', 'poste'], [2, 'Régua', 'de comprido', 'ponte'], [3, 'Lata', 'de comprido', 'canteiro'], [7, 'Lâmpada', 'de alto', 'luz de rua'], [12, 'Bola de tênis', 'de largo', 'duas camas'], [17, 'Botão', '', 'prato']],
  // detalhe do JSON que fala de outro objeto, e não do nosso
  detalhes: { 0: 'Sala no pé, quarto no cano. Na nossa vila a bota é maior que a real, para a porta e a janela aparecerem.' },
};

// A parede da preguiça: poses do nosso jogo. O cartão de cada uma é o da mania ou do lugar que ela mostra.
export const PREGUICA = [
  { foto: 'sono_rede', alt: 'Gnoma de gorro azul dormindo numa rede feita de calça jeans', titulo: 'Rede de calça', t: 'Quem deita aqui só sai no colo.', vai: 'lugar-7' },
  { foto: 'sono_barril', alt: 'Gnoma de gorro azul deitada na palha, dentro de um barril tombado', titulo: 'Achou um barril', t: 'Largou o posto e sumiu.', vai: 'lugar-8' },
  { foto: 'sono_chao', alt: 'Gnoma de gorro laranja dormindo de barriga para cima na grama', titulo: 'Cinco minutinhos', t: '“Dos compridos.”', vai: 'mania-0' },
  { foto: 'sono_enxada', alt: 'Gnoma dormindo em pé, apoiada na enxada', titulo: 'Dorme em pé', t: 'De longe, parece trabalho.', vai: 'mania-0' },
  { foto: 'sono_fingir', alt: 'Gnoma de gorro vermelho com o martelo parado no ar e a outra mão na cintura', titulo: 'Martelo de enfeite', t: 'Não sai poeira nenhuma.', vai: 'mania-2' },
  { foto: 'sono_birra', alt: 'Gnomo de barba e gorro rosa, de cara virada e braços cruzados', titulo: 'Fez birra', t: 'Três cutucões, 15 s parado.', vai: 'mania-1' },
];

export const JOGO = {
  // títulos do laço, como estão no documento, e a linha curta da mesa
  laco: ['Quem parou?', 'Cada mania pede um jeito.', 'Em luz, cama e defesa.', 'O bando quer a sobra.'],
  // [parte, segundos, o que acontece]; nome e segundos são conferidos no documento
  dia: [['Manhã', 45, 'café em volta da fogueira'], ['Serviço', 150, 'cada um no posto, até a preguiça bater'], ['Fim de tarde', 60, 'últimos minutos de luz; o gorro aponta o bando'], ['Noite', 75, 'janta, vigia acordado e ladrão na mata']],
  // segundo de cada um dos seis passos, em mecanicas.primeiros_5_minutos; null é passo que ninguém cronometrou, e fica fora da mesa
  passos: [0, 8, 25, 105, null, 180],
  // o que a foto de cada mania mostra (fotos.mjs, na ordem do documento), para quem ouve a página
  poses: ['dormindo deitado na grama, de boca aberta', 'de cara fechada, largo e quadrado', 'alto e fino, de lado, com o martelo parado no ar', 'de costas, com a trouxa amarela', 'de braços para cima e boca aberta', 'de bigode comprido e gravata-borboleta', 'com uma bota azul e outra vermelha', 'encolhido dentro do barril, debaixo do gorro azul'],
  // lugares que já estão na vila ou que ninguém constrói, com o nome que têm no jogo
  naVila: [['Bota Velha', 'bota', 'A casa da família: dormem seis.'], ['Ponte de régua', 'ponte_regua', 'Trinta centímetros por cima do riacho.'], ['Rede de calça', 'sono_rede', 'Lugar bom de cochilo, e cochilo rende vaga-lume.'], ['Barril deitado', 'sono_barril', 'Esconderijo de quem largou o posto.'],
    ['Pedra das runas', 'pedra_runa', 'Dá fé, e fé compra runa.'], ['Moita', 'moita', 'Tem um túnel por dentro. Às vezes, tem gnomo.'], ['Cogumelo de luz', 'cogumelo_luz', 'Nasce onde um velho deu o último cochilo e acende sozinho.']],
};

// De onde veio cada peça do jogo. Só entra par escolhido à mão: [de quem, o que lemos, onde está, qual das fontes
// de lá (sem número, todas)]. `null` é ideia nossa, e o cartão diz isso. Sem par, não há bloco.
export const RAIZES = {
  laco: ['The Sims', 'Com Sims espertos demais, o jogador ficava sem função, contou Will Wright.', 'licoes.1'],
  dia: ['Kingdom', 'O dia lá dura cerca de 4 min.', 'licoes.11', 0],
  minutos: ['Plants vs. Zombies', 'O autor pede no máximo 8 palavras na tela e que se aprenda fazendo.', 'licoes.12', 0],
  noite: ['Thronefall', 'Tudo que foi destruído volta de graça de manhã.', 'licoes.17', 0],
  despedida: ['Wildermyth', 'Tirou a morte por velhice para o jogador não ter medo de se apegar.', 'licoes.13', 1],
  escada: {
    'Na mão': ['Black & White', 'O estúdio não queria painel de ícones: a mão é a interface.', 'licoes.4'],
    Sineta: ['Cult of the Lamb', 'Passou a deixar agir em vários seguidores de uma vez.', 'licoes.0', 0],
    'Banquinho do velho': ['Cult of the Lamb', 'Lá o idoso para de trabalhar. Aqui ele ganha cargo.', 'licoes.14'],
    'Moinho de corda': ['Cult of the Lamb', 'Com o culto automatizado, o fim do jogo ficaria um pouco chato.', 'licoes.21'],
  },
  manias: {
    Dorminhoco: ['Oxygen Not Included', 'O duplicante narcoléptico dorme do nada.', 457140],
    'Cabeça-dura': ['Dungeon Keeper', 'O tapa acelera, mas a criatura perde vida e se irrita.', 'licoes.3'],
    Fingido: ['Pikmin 4', 'Lá, quem está parado aparece em um contador. Aqui, no corpo.', 'diferenciais.3', 0],
    Andarilho: ['Rogue Legacy 2', 'Lá, traço que atrapalha dá ouro extra.', 1253920],
    Tagarela: ['Dwarf Fortress', 'Um anão em surto fere outros, que também surtam.', 'licoes.6', 0],
    Caprichoso: ['Dwarf Fortress', 'De tempos em tempos um anão larga tudo para fazer uma obra única.', 975370],
    'Do contra': null,
    Medroso: ['Kingdom', 'O perigo é avisado antes, pela música.', 'licoes.19', 0],
  },
  ladroes: {
    'Meia-Fina': ['Kingdom', 'O bicho da noite pega uma coisa e corre.', 701160],
    'Meião': ['Kingdom', 'Lá o roubo só tira. Aqui o barril pode voltar com gnomo dentro.', 'diferenciais.4'],
    'Pé-Frio': ["Don't Starve Together", 'No escuro total o jogador é atacado: toda noite pede luz.', 322330],
    'Chulé': null,
  },
};
// A pesquisa foi escrita antes de as manias ganharem nome; no quadro vale o nome do jogo.
export const NOMES_NO_JOGO = { teimoso: 'cabeça-dura', 'enrolão': 'fingido', 'fujão': 'andarilho' };
