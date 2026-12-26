'use strict';
/* Quadro de pesquisa do Bora, Gnomo!
   1. monta as seções com os dados e as fotos que montar.mjs pôs no fim do index.html
   2. move a câmera na mesa (em janela pequena a página rola, sem câmera)
   3. abre o cartão da peça, a lista de fontes e o filtro de marcadas
   Mexeu aqui? Rode "node montar.mjs": a página usa a cópia que está dentro do index.html. */
(() => {
  const D = window.DADOS, P = D.pecas, raiz = document.documentElement;
  const $ = (s, r = document) => r.querySelector(s), $$ = (s, r = document) => [...r.querySelectorAll(s)];
  // O endereço de cada foto nossa já está escrito na página: é o que deixa o painel do app do Claude abri-la.
  const FOTOS = Object.fromEntries($$('img', $('#t-fotos').content).map((i) => [i.dataset.n, i]));
  // número e unidade não se separam na quebra de linha, nem vaga-lume (fora de endereço, onde ele vem depois de barra)
  const esc = (s) => String(s ?? '').replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c])).replace(/(\d) (mil|milhão|milhões|cm|s|min|h|de 10)\b/g, '$1\u00a0$2').replace(/(R\$|US\$) (?=\d)/g, '$1\u00a0').replace(/(^|[\s(])(vaga-)(?=lume)/gi, '$1$2\u2060');
  const ic = (n, classe = '') => `<svg class="ic ${classe}" aria-hidden="true"><use href="#i-${n}"/></svg>`;
  const figura = (n, extra = '') => `<svg class="figura" aria-hidden="true" ${extra}><use href="#${n}"/></svg>`;
  /** O que ficou em cima da mesa. */
  const objeto = (n) => `<svg class="objeto ${n} so-mesa" aria-hidden="true"><use href="#o-${n}"/></svg>`;
  const vir = (n) => String(n).replace('.', ',');
  const preso = (min, v, max) => Math.max(min, Math.min(max, v));
  const gente = (n) => `${n} ${n > 1 ? 'pessoas' : 'pessoa'}`;
  const leitor = (t) => `<span class="so-leitor">${esc(t)}</span>`;

  // ---------------------------------------------------------------- 1. montagem

  /** Imagem por link. O lugar fica reservado; se a internet falhar, sobra um pano com o nome. */
  const foto = (p, classe = '') => `<span class="foto ${classe}" data-nome="${esc(p.o || p.g || p.t)}"><img src="${esc(p.i)}" data-reserva="${esc(p.I)}" alt="${esc(p.a)}" loading="lazy" decoding="async" draggable="false"></span>`;
  const imagem = (nome, alt) => { const f = FOTOS[nome], at = (a) => esc(f.getAttribute(a)); return `<img class="f-${nome}" src="${at('src')}" width="${at('width')}" height="${at('height')}" alt="${esc(alt)}" decoding="async" draggable="false">`; };
  /** Foto do nosso jogo: some com a peça quando fotos.mjs ainda não a fez. */
  const nossa = (nome, alt = '', classe = '') => (FOTOS[nome] ? `<span class="foto ${classe}">${imagem(nome, alt)}</span>` : '');
  const abre = (id, texto) => `<button type="button" class="abre" data-peca="${id}">${esc(texto)}</button>`;
  /** Peça padrão: imagem, título que afirma, uma linha. */
  const peca = (id, { classe = '', img = '', titulo = P[id].t, nivel = 3, resto = '', el = 'article', junto = '' } = {}) =>
    `<${el} class="peca ${classe}" data-id="${id}">${img}<h${nivel} class="nome">${abre(id, titulo)}${junto}</h${nivel}>${resto}</${el}>`;
  const disse = (p) => (p.q ? `<p class="disse">${esc(p.q)}</p>` : '');
  /** A linha da peça e quem disse. */
  const dito = (id, op = {}) => peca(id, { el: 'li', ...op, resto: `<p>${esc(P[id].m || P[id].l)}</p>${disse(P[id])}` });
  const itens = (l) => `<ul>${l.map((t) => `<li>${esc(t)}</li>`).join('')}</ul>`;
  /** Foto em cima, texto embaixo: nada cobre o assunto da imagem. */
  const quadrinho = (id, classe = '') => { const p = P[id]; return peca(id, { el: 'li', classe: `lad ${classe}`, img: foto(p), resto: `<p>${esc(p.l)} <span class="leve">${esc(p.o)}</span></p>` }); };

  // O contorno da mão na foto dela, em pixels: serve para recortar e para passar a linha em volta.
  const MAO = '94,5 60,22 51,45 50,115 57,118 57,262 45,275 28,300 22,325 30,355 50,378 72,397 71,412 67,420 70,450 73,480 72,510 62,540 60,565 80,575 120,582 160,583 200,582 240,575 259,560 257,540 247,515 245,480 250,440 253,415 257,411 257,388 263,360 267,330 271,290 265,258 250,240 225,236 210,243 200,225 185,208 165,204 145,215 135,230 131,228 131,118 137,115 138,45 128,20 110,8';
  const RECORTE = `polygon(${MAO.split(' ').map((p) => { const [x, y] = p.split(','); return `${(x / 2.9).toFixed(2)}% ${(y / 6).toFixed(2)}%`; }).join()})`;
  /** A piada do jogo em uma imagem: duas fotos nossas, o gnomo que dorme e a mão que desce do céu. */
  const colagem = (alt) => `<span class="colagem" role="img" aria-label="${esc(alt)}"><span class="colagem__chao">${imagem('heroi')}</span><span class="mao">
    <svg class="manga" viewBox="0 0 290 600" aria-hidden="true"><path d="M60 556 26 700-34 1900H352L294 700 258 556z"/><path class="ponto-manga" d="M76 590 46 706-8 1900M242 590 274 706 326 1900"/></svg>
    <span class="mao__foto" style="clip-path:${RECORTE}">${imagem('mao')}</span><svg class="mao__linha" viewBox="0 0 290 600" aria-hidden="true"><polygon points="${MAO}"/></svg></span></span>`;

  const monta = {
    veredito: () => `
      <figure class="heroi">${colagem('Um gnomo de gorro roxo e suéter amarelo dorme esparramado no chão, e o dedo da mão gigante encosta no gorro dele')}<figcaption class="tarja">Montagem com modelos do jogo</figcaption></figure>
      <ol class="fatos">${D.veredito.fatos.map((id) => { const p = P[id]; return `<li class="peca" data-id="${id}"><h2 class="numero"><button type="button" class="abre" data-peca="${id}">${leitor(`${p.t}: `)}${esc(p.n)}</button></h2><p>${esc(p.l)}</p>${disse(p)}</li>`; }).join('')}</ol>`,

    aposta() {
      const v = D.veredito;
      return `
        <ul class="trio">${v.trio.map((x) => peca(x.id, { el: 'li', img: nossa(P[x.id].foto, P[x.id].alt[0]), resto: `<p>${esc(x.prova)}</p>` })).join('')}</ul>
        ${peca(v.risco, { classe: 'risco retalho', resto: `<p>${esc(P[v.risco].l)}</p>` })}
        <div class="decide"><section class="entra"><h3 class="sub">${ic('agulha')}Entra</h3>${itens(v.entra)}</section>
          <section class="fora"><h3 class="sub">${ic('tesoura')}Fica de fora</h3>${itens(v.fora)}</section>${objeto('tesoura')}</div>`;
    },

    mercado() {
      const m = D.mercado, LARGA = 14, DURA = 6, gorro = `${figura('gorro')}${leitor('(o nosso jogo entra aqui)')}`;
      // o valor vai na ponta da barra; se a barra acaba antes da média da Steam, ele pula para depois da linha
      const barra = (v, texto, max, media = 0) => `<span class="pista"><i style="width:${(v / max) * 100}%"></i><span class="valor"${v < media ? ` style="--pulo:${((media - v) / max) * 100}%"` : ''}>${texto}</span></span>`;
      const linha = (g) => { const p = P[g.id], v = g.larga ?? g.conta, nota = g.conta != null ? 'contagem nossa' : g.larga != null && p.c === 'baixa' ? 'confiança baixa' : '';
        return `<li class="peca linha${nota ? ' duvida' : ''}" data-id="${g.id}"><h4 class="nome">${abre(g.id, p.t)}${g.nosso ? gorro : ''}</h4>${v == null ? `<span class="pista"><span class="valor" style="--pulo:${(m.media / LARGA) * 100}%"><em>a larga não mediu</em></span></span>` : barra(v, `${vir(v)}${nota ? ` <em>${nota}</em>` : ''}`, LARGA, m.media)}${g.dura == null ? '<span class="pista"></span>' : barra(g.dura, vir(g.dura.toFixed(1)), DURA)}<span class="dinheiro">${g.dinheiro ? `US$\u00a0${esc(g.dinheiro)}${g.nota ? '*' : ''}` : ''}</span></li>`; };
      const topo = (r) => `<p><b>${esc(r.nome)}</b> <span class="leve">${esc(r.q)}</span></p>`, nota = m.duas.find((g) => g.nota);
      const teto = 60, ate = (f) => f.cv === 5; // a fonte só diz "menos de 5%" até US$ 15
      return `
        <section class="reguas" style="--media:${m.media / LARGA}">
          <div class="linha topo"><p>De cada 100 lançados, quantos passam de mil avaliações</p>${m.reguas.map(topo).join('')}${topo(m.dinheiro)}</div>
          <p class="media"><span>Steam inteira, ${vir(m.media)}</span></p>
          <h3 class="bloco"><b>Medidos nas duas réguas</b> <span class="chave-gorro">${figura('gorro')}onde entramos</span></h3>
          <ol>${m.duas.map(linha).join('')}</ol>
          <h3 class="bloco"><b>Só na larga</b>${nota ? ` <span class="leve">* vale para ${esc(nota.nota)}</span>` : ''}</h3>
          <ol>${m.uma.map(linha).join('')}</ol>
          ${peca(m.comparar, { classe: 'comparar retalho', resto: `<p>${esc(P[m.comparar].l)}</p>` })}
        </section>
        ${peca(m.morador, { classe: 'morador', img: foto(P[m.morador]), resto: `<p>${esc(P[m.morador].l)}</p>${disse(P[m.morador])}` })}
        <section class="preco peca" data-id="${m.preco}"><h3 class="sub">${abre(m.preco, P[m.preco].t)}</h3>
          <p class="chave"><i class="claro"></i>aconchegante <i></i>colônia <span class="leve">% com mil avaliações, por preço em US$</span></p>
          <ol class="colunas">${m.faixas.map((f, i) => `<li><span class="par"><span style="--v:${f.av / teto}"><b>${vir(f.av)}</b><i class="claro"></i></span><span class="${ate(f) ? 'ate' : ''}" style="--v:${f.cv / teto}"><b>${ate(f) ? '&lt;5' : vir(f.cv)}</b><i></i></span></span><span class="faixa">${esc(f.r)}${i === m.faixaNossa ? ` <span class="meu">${figura('gorro')}nós</span>` : ''}</span></li>`).join('')}</ol>
          <p>${esc(P[m.preco].m)}</p></section>`;
    },

    pequeno() {
      const q = D.pequeno, MAX = 16;
      // uma linha por pessoa, do tamanho dos meses de trabalho
      const fio = (j, nosso) => { const p = P[j.id];
        return `<li class="peca fio${nosso ? ' nosso' : ''}" data-id="${j.id}"><h3 class="nome">${abre(j.id, p.t)}</h3>
          <div class="fio__gente" style="--m:${j.meses / MAX};--g:${j.gente}"><span class="fio__linhas">${'<i></i>'.repeat(j.gente)}</span><p>${gente(j.gente)}, ${esc(j.prazo)}${nosso ? ', no máximo' : ''}</p></div>
          ${nosso ? '<p class="fio__venda vazia"><span class="so-leitor">Ainda não saiu: sem venda.</span></p>' : `<p class="fio__venda">${esc(j.vendeu.replace(/ (em .*)$/, ''))}<span class="leve"> ${esc(/ em (.*)$/.exec(j.vendeu)?.[0].trim() || '')}</span></p><p class="fio__por"><b>${esc(j.por)}</b> <span>cópias<span class="so-pagina"> por pessoa e mês</span></span></p>`}</li>`; };
      const cifra = (x) => { const p = P[x.id]; return `<li class="peca cifra" data-id="${x.id}"><h4 class="nome">${abre(x.id, p.t)}</h4><span class="pista"><i style="width:${(x.v / q.dolares[0].v) * 58}%"></i><span class="valor">${esc(x.valor)}${x.foto ? ` <em>${esc(p.l.split(' de trabalho')[0])}</em>` : ''}</span></span></li>`; }, capa = q.dolares.find((x) => x.foto);
      return `
        <section class="fios">
          <div class="fio topo so-mesa"><p></p><p>Meses até o lançamento</p><p>Vendeu <span class="leve">How To Market A Game</span></p><p>Por pessoa e mês <span class="leve">conta nossa</span></p></div>
          <ol>${q.jogos.map((j) => fio(j)).join('')}${fio(q.nosso, true)}</ol>
          <p class="fios__eixo so-mesa" aria-hidden="true">${[0, 4, 8, 12, 16].map((n) => `<span style="left:${(n / MAX) * 100}%">${n}</span>`).join('')}</p>
        </section>
        <section class="cifras">${foto(P[capa.id])}<div><h3 class="sub">Em dólar, faturamento bruto</h3><ol>${q.dolares.map(cifra).join('')}</ol><p class="disse">${esc(P[q.dolares[0].id].q)}. Gnomes: ${esc(P[capa.id].q)}</p></div></section>
        <details class="recolhe contra retalho" open><summary><h3 class="sub">O que pesa contra</h3></summary><ul>${q.contra.map((id) => dito(id, { nivel: 4 })).join('')}</ul></details>`;
    },

    vender() {
      const v = D.vender, c = P[v.capa];
      return `
        <article class="capa-nossa peca" data-id="${v.capa}"><div class="capa-nossa__arte">${colagem('Rascunho de capa: a mão gigante cutuca um gnomo que dorme')}<p class="marca-do-jogo">Bora,<br>Gnomo!</p></div>
          <p class="leve">Rascunho de capa, com fotos do nosso jogo.</p><h3 class="sub">${abre(v.capa, c.t)}</h3><p>${esc(c.l)}</p>${disse(c)}</article>
        <details class="recolhe licoes" open><summary class="so-pagina"><h3 class="sub">As outras quatro lições</h3></summary><ol>${v.licoes.map((id) => dito(id)).join('')}</ol></details>
        ${dito(v.nome, { el: 'article', classe: 'sozinho retalho' })}`;
    },

    mecanicas() {
      const carta = (id) => { const p = P[id]; return peca(id, { el: 'li', nivel: 4, classe: 'mec', img: foto(p), resto: `<p class="custo">${esc(p.k)}</p><p class="porque">${esc(p.l)}</p><p class="prova">${esc(p.v)}</p>` }); };
      return D.mecanicas.map((g, i) => `<section class="${['primeiro', 'depois', 'cortada'][i]}"><h3 class="sub">${i === 2 ? ic('tesoura') : ''}${esc(g.nome)}</h3><ul>${g.ids.map(carta).join('')}</ul></section>`).join('')
        + `<svg class="objeto botoes so-mesa" viewBox="0 0 260 72" aria-hidden="true"><use href="#c-botao" x="0" y="6" width="60" height="60"/><use href="#c-botao" x="92" y="14" width="46" height="46"/><use href="#c-botao" x="172" y="2" width="68" height="68"/></svg>`;
    },

    quem() {
      const carta = (id) => { const p = P[id]; return peca(id, { el: 'li', classe: 'ana', img: foto(p), junto: ` <span class="de">${esc(p.o)}</span>`, resto: `<p class="entrou${p.go ? '' : ' leve'}">${p.go ? figura('gorro') : ic('alfinete')}${leitor(p.go ? 'Entrou:' : 'Guardada:')}<span>${esc(p.v)}</span></p><p class="corta">${ic('tesoura')}${leitor('Não repetir:')}<span>${esc(p.x[0].toUpperCase() + p.x.slice(1))}.</span></p>` }); };
      return `<ul class="legenda"><li>${figura('gorro')}entrou no nosso jogo</li><li>${ic('alfinete')}guardada para depois</li><li>${ic('tesoura')}não repetir</li></ul><ul class="grandes">${D.quem.grandes.map(carta).join('')}</ul>`;
    },
    quem2: () => D.quem.lista.map((g) => `<section class="grupo"><h3 class="nome">${esc(g.nome)}</h3><ul>${g.ids.map((id) => { const p = P[id]; return `<li class="peca curta" data-id="${id}">${foto(p, 'capa')}<div><h4 class="nome">${abre(id, p.t)}${p.go ? `${figura('gorro')}${leitor('(entrou)')}` : ''}</h4><p class="leve">${esc(p.o)}</p></div></li>`; }).join('')}</ul></section>`).join(''),

    vizinhos() {
      const v = D.vizinhos, [W, H] = v.tamanho, pct = (n, t) => `${((n / t) * 100).toFixed(3)}%`, f = v.fita;
      const ponta = (m) => [preso(m.l, m.ax, m.l + m.w), preso(m.t, m.ay, m.t + m.h)], longe = (m) => { const [x, y] = ponta(m); return Math.hypot(x - m.ax, y - m.ay) > 2; };
      const nome = (m) => `<li class="peca" data-id="${m.id}">${abre(m.id, m.nome)}</li>`;
      return `
        <div class="mapa-janela"><div class="mapa">
          <svg class="mapa__fios" viewBox="0 0 ${W} ${H}" aria-hidden="true"><path d="${v.mapa.filter(longe).map((m) => `M${m.ax} ${m.ay}L${ponta(m).join(' ')}`).join('')}"/></svg>
          <ul>${v.mapa.map((m) => `<li class="peca ponto${m.capa ? ' capa' : ''}${v.destaque.some((d) => d.id === m.id) ? ' forte' : ''}" data-id="${m.id}" style="left:${pct(m.l, W)};top:${pct(m.t, H)};width:${pct(m.w, W)};height:${pct(m.h, H)}">${m.capa ? foto(P[m.id], 'capa') : ''}<p>${abre(m.id, m.nome)}</p></li>`).join('')}</ul>
          <svg class="mapa__eixos" viewBox="0 0 ${W} ${H}" aria-hidden="true"><path d="M${W / 2} 30V${H - 30}M6 ${v.eixo}H${W - 6}"/></svg>
          <p class="eixo cima">${esc(v.eixoY[1])}</p><p class="eixo baixo">${esc(v.eixoY[0])}</p><p class="eixo esq" style="top:${pct(v.eixo, H)}">${esc(v.eixoX[0])}</p><p class="eixo dir" style="top:${pct(v.eixo, H)}">${esc(v.eixoX[1])}</p>
          <svg class="mapa__alfinetes" viewBox="0 0 ${W} ${H}" aria-hidden="true">${v.mapa.map((m) => `<circle cx="${m.ax}" cy="${m.ay}" r="5"/>`).join('')}</svg>
          <div class="nosso-ponto peca" data-id="${v.leitura}" style="left:${pct(v.nosso[0], W)};top:${pct(v.nosso[1], H)}">${figura('gorro')}<p>${abre(v.leitura, 'Bora, Gnomo!')}</p></div>
        </div></div>
        <div class="lado">
          <h3 class="sub">Os mais parecidos</h3>
          <ul class="lista-viz">${v.destaque.map((d) => peca(d.id, { el: 'li', nivel: 4, resto: `<p>${esc(d.linha)}</p>` })).join('')}</ul>
          <h3 class="nome fora-mapa">Fora do mapa, sem posição avaliada</h3>
          <ul class="lista-viz">${v.fora.map((x) => peca(x.id, { el: 'li', nivel: 4, junto: ` <span class="leve">${esc(x.quando)}</span>` })).join('')}</ul>
        </div>
        <section class="datas"><h3 class="sub">Quando saem</h3>
          <div class="metro" style="--alto:${f.h}px"><ol class="metro__meses" aria-hidden="true">${f.meses.map((m) => `<li style="top:${m.y}px"><b>${m.nome}</b>${m.ano}</li>`).join('')}</ol>
            <svg class="metro__fios" viewBox="0 0 26 ${f.h}" aria-hidden="true"><path d="${f.marcos.map((m) => `M0 ${m.y + 1}H7L19 ${m.ly + 1}H26`).join('')}"/></svg>
            <ol class="metro__jogos">${f.marcos.map((m) => `<li class="${m.hoje ? 'hoje' : 'peca'}"${m.hoje ? '' : ` data-id="${m.id}"`} style="top:${m.ly}px"><span class="dia-mes">${m.quando}</span> ${m.hoje ? 'hoje' : abre(m.id, m.nome)}</li>`).join('')}</ol></div>
          <h3 class="nome">2027, sem dia</h3><ul class="sem-dia">${f.semDia.map(nome).join('')}</ul></section>`;
    },

    arte: () => `<ul class="mural">${D.arte.panos.arte[0].map((id, i) => quadrinho(id, i ? '' : 'grande')).join('')}</ul>`,
    gnomos: () => D.arte.panos.gnomos.map((l) => `<ul class="mural">${l.map((id) => quadrinho(id)).join('')}</ul>`).join(''),
    preguica: () => `<ul class="poses">${D.preguica.map((x, i) => peca(x.vai, { el: 'li', titulo: x.titulo, classe: ['p-rede', 'p-media', 'p-media'][i] || 'p-curta', img: nossa(x.foto, x.alt), resto: `<p>${esc(x.t)}</p>` })).join('')}
      <li class="peca balao" data-id="${D.jogo.telaBalao}"><p>${abre(D.jogo.telaBalao, P[D.jogo.telaBalao].l)}</p></li></ul>`,

    luz() {
      const c = D.arte.certo, [nao, sim] = D.arte.par, lado = (img, sinal, t, id) => `<li class="${sinal === 'Não' ? 'nao' : 'sim'}${id ? ' peca' : ''}"${id ? ` data-id="${id}"` : ''}>${img}<p><b>${sinal}</b> ${id ? abre(id, `${P[id].t}.`) : esc(t)}${id ? ` <span class="leve">${esc(P[id].o)}</span>` : ''}</p></li>`;
      return `
        <div class="pares">
          <section class="peca" data-id="${c.id}"><h3 class="sub">${abre(c.id, P[c.id].t)}</h3><ul class="dupla">${lado(nossa(c.fotos[0], P[c.id].alt[0]), 'Não', c.nao)}${lado(nossa(c.fotos[1], P[c.id].alt[1]), 'Sim', c.sim)}</ul></section>
          <section><h3 class="sub">Noite azul, nunca breu</h3><ul class="dupla menor">${lado(foto(P[nao]), 'Não', '', nao)}${lado(foto(P[sim]), 'Sim', '', sim)}</ul></section>
        </div>
        <ul class="mural">${D.arte.panos.luz[0].map((id) => quadrinho(id)).join('')}</ul>`;
    },

    medida() {
      const a = D.arte, NOMES = a.horas[0].cores.map(([n]) => n);
      // desenho de cada coisa: figura, largura e altura em cm, na mesma escala
      const F = { 0: ['c-bota', 40, 42], 4: ['c-livro', 22.9, 15], 1: ['c-lapis', 4, 19], 2: ['c-regua', 30, 9], 3: ['c-lata', 10.5, 4], 7: ['c-lampada', 6.4, 11], 12: ['c-tenis', 6.7, 6.7], 17: ['c-botao', 2.03, 2.03] };
      const medida = (f, l, h) => `<span class="desenho"><svg class="figura" style="--l:${l};--h:${h}" aria-hidden="true"><use href="#${f}"/></svg></span>`;
      return `
        <div class="paletas"><ul class="paletas__nomes" aria-hidden="true">${NOMES.map((n) => `<li>${esc(n)}</li>`).join('')}</ul>
          <ol class="horas">${a.horas.map((h) => peca(h.id, { el: 'li', titulo: h.nome, classe: h.foto ? '' : 'sem-foto', img: nossa(h.foto, `A vila na hora: ${h.nome.toLowerCase()}`) || '<span class="foto molde">ainda sem foto</span>', resto: `<p>${esc(P[h.id].l)}</p><ul class="amostras">${h.cores.filter(([n]) => NOMES.includes(n)).map(([n, c]) => `<li style="background:${c}"><span>${esc(n)}</span></li>`).join('')}</ul>` })).join('')}</ol></div>
        <ul class="regua">
          <li class="gnomo-medida">${medida('gnomo', 15.3, a.gnomo[1])}<h3 class="nome">Gnomo</h3><p class="leve">${a.gnomo[0]} cm de alto, ${a.gnomo[1]} com o gorro</p></li>
          ${a.regua.map((o) => peca(o.id, { el: 'li', titulo: o.nome, img: medida(...F[o.i]), resto: `<p class="vira">vira ${esc(o.vira)}</p><p class="leve">${esc(o.t)}</p>` })).join('')}
        </ul>
        <button type="button" class="botao passa" id="b-objetos">Ver as ${a.objetos.length} coisas</button>`;
    },

    jogo() {
      const j = D.jogo, L = ['gnomo-dorme', 'mao', 'lampada', 'meia'];
      const tela = (id, classe, t) => `<figure class="peca tela ${classe}" data-id="${id}">${nossa([P[id].foto].flat()[0], P[id].alt[0])}<figcaption>${abre(id, t)}</figcaption></figure>`;
      return `
        ${tela(j.telaDia, 'tela-grande', 'O jogo rodando: dia 11, hora do serviço.')}
        ${tela(j.telaNoite, 'tela-noite', 'Dia 10: noite das Quatro Meias.')}
        ${tela(j.telaBalao, 'tela-balao', 'Eles respondem, em gnomês.')}
        <section class="peca laco" data-id="${j.lacoId}"><h3 class="sub">${abre(j.lacoId, 'Quatro passos, sem parar')}</h3>
          <ol>${j.laco.map((x, i) => `<li>${figura(L[i])}<div><b>${esc(x.t)}</b><p>${esc(x.curto)}</p></div></li>`).join('')}</ol></section>
        <div class="pe-do-jogo"><p>${esc(j.cochilo)}</p><button type="button" class="botao" id="b-vila">Ver os ${j.vila.length} lugares</button></div>`;
    },

    gente() {
      const j = D.jogo;
      return `
        <ul class="manias">${j.manias.map((m) => peca(m.id, { el: 'li', img: nossa(m.foto, P[m.id].alt[0]), resto: `<p>${esc(m.sinal)}.</p><p class="truque">${ic('agulha')}${leitor('Truque:')}<span>${esc(m.truque)}.</span></p>` })).join('')}</ul>
        <section class="escada"><h3 class="sub">A mão se aposenta aos poucos</h3><ol>${j.escada.map((e) => peca(e.id, { el: 'li', nivel: 4, titulo: e.nome, img: nossa(e.foto, P[e.id].alt[0]), resto: `<p>${esc(e.t)}</p>` })).join('')}</ol></section>
        ${peca(j.voId, { classe: 'vo', img: `<span class="par-vo">${nossa('vo_cumbuca', P[j.voId].alt[0])}${nossa('herdeiro', P[j.voId].alt[1])}</span>`, resto: `<p>${esc(P[j.voId].l)}</p>` })}`;
    },

    noite() {
      const j = D.jogo, cor = (i, n) => D.arte.horas[i + 1].cores.find((c) => c[0] === n)[1];
      return `
        <section class="bando peca" data-id="${j.noiteId}"><h3 class="sub">${abre(j.noiteId, 'O Bando da Meia-Noite')} <span class="leve">${esc(j.bando)}</span></h3>
          <ul>${j.ladroes.map((l) => peca(l.id, { el: 'li', nivel: 4, img: nossa(l.foto, P[l.id].alt[0]), resto: `<p>${esc(l.faz)}.</p><p class="truque">${ic('agulha')}${leitor('Como espantar:')}<span>${esc(l.espanta)}.</span></p>` })).join('')}</ul></section>
        <section class="peca dia" data-id="${j.diaId}"><h3 class="sub">${abre(j.diaId, j.diaTitulo)}</h3>
          <ol>${j.dia.map((f, i) => `<li style="--s:${f.pct}"><p class="faixa" style="background:${cor(i, i === 3 ? 'sombra' : 'luz')}"><b>${esc(f.t)}</b> <span>${f.s} s, ${f.pct}%</span></p><p>${esc(f.curto[0].toUpperCase() + f.curto.slice(1))}.</p></li>`).join('')}</ol></section>
        <section class="minutos peca" data-id="${j.minutosId}"><h3 class="sub">${abre(j.minutosId, 'Cinco minutos sem tutorial')}</h3>
          <ol>${j.passos.map(([s, t]) => `<li><b>${esc(s)}</b><span>${esc(t)}</span></li>`).join('')}</ol></section>${objeto('agulha')}`;
    },

    nove: () => `<ul class="nove">${D.nove.cartas.map((c) => peca(c.id, { el: 'li', titulo: c.nome, img: nossa(P[c.id].foto, P[c.id].alt[0]), resto: `<p>${esc(P[c.id].l)}</p><p class="entrou">${figura('gorro')}${leitor('No nosso jogo:')}<span>${esc(c.nosso)}</span></p>` })).join('')}</ul>`,

    vinte() {
      const v = D.nove, DIZ = { sim: 'tem inteira', parte: 'tem em parte', nao: 'não tem' }, tem = (m) => `<i class="tem ${m}"></i>`, MAX = Math.max(...v.vozes.flatMap((x) => [x.bem, x.mal]));
      const lado = (classe, n, diz) => `<span class="${classe}"><i style="--v:${n / MAX}"></i><b>${n}${leitor(diz)}</b></span>`;
      return `
        <table class="matriz"><thead><tr><th scope="col"><span class="so-leitor">Jogo</span><span class="legenda-tem" aria-hidden="true">${tem('sim')}inteira ${tem('parte')}em parte ${tem('nao')}não</span></th>${v.colunas.map((c) => `<th scope="col"><span>${esc(c)}</span></th>`).join('')}</tr></thead>
          <tbody>${v.jogos.map((j) => `<tr class="peca" data-id="${j.id}"><th scope="row" class="nome">${abre(j.id, j.nome)}</th>${j.tem.map((m) => `<td>${tem(m)}${leitor(DIZ[m])}</td>`).join('')}</tr>`).join('')}</tbody>
          <tfoot><tr><th scope="row">Têm inteira</th>${v.inteiras.map((n) => `<td>${n}</td>`).join('')}</tr></tfoot></table>
        <div class="vozes"><h3 class="sub">Do que mais puxa ao que mais espanta</h3>
          <p class="vozes__topo"><span>reclamam, das ${v.negativas} negativas</span><span>elogiam, das ${v.positivas} positivas</span></p>
          <ol>${v.vozes.map((x) => `<li class="peca voz" data-id="${x.id}"><h4 class="nome">${abre(x.id, x.nome)}</h4>${lado('mal', x.mal, ' reclamam')}${lado('bem', x.bem, ' elogiam')}</li>`).join('')}</ol></div>
        ${dito(v.leitura, { el: 'article', classe: 'leitura' })}
        ${dito(v.decima, { el: 'article', classe: 'decima retalho' })}`;
    },

    mestres: () => `<ul class="mestres">${D.nove.mestres.map((m) => { const p = P[m.id]; return peca(m.id, { el: 'li', titulo: m.nome, junto: ` <span class="de">${esc(p.o)}</span>`, img: foto(p), resto: `<p class="truque">${ic('agulha')}${leitor('Deu certo:')}<span>${esc(m.certo)}</span></p><p class="corta">${ic('tesoura')}${leitor('Irritou:')}<span>${esc(m.irritou)}</span></p>` }); }).join('')}</ul>`,

    mudou() {
      const v = D.nove, grupo = (classe, sinal, titulo, ids) => `<section class="${classe}"><h3 class="sub">${sinal}${titulo}</h3><ul>${ids.map((id) => peca(id, { el: 'li', nivel: 4, resto: `<p>${esc(P[id].l)}</p>` })).join('')}</ul></section>`;
      return `
        <section class="trocas"><div class="troca topo so-mesa"><p></p><p>Como era na 1.2</p><p class="chave-gorro">${figura('gorro')}Como ficou na 1.3</p></div>
          <ol>${v.mudou.map((x) => `<li class="peca troca" data-id="${x.id}"><h3 class="nome">${abre(x.id, P[x.id].t)}</h3><p class="era">${esc(x.antes)}</p><p class="ficou">${esc(P[x.id].l)}</p></li>`).join('')}</ol></section>
        ${dito(v.humor, { el: 'article', classe: 'humor retalho' })}
        ${grupo('caidas', ic('tesoura'), 'Cinco das que caíram, e por quê', v.caiu)}
        ${grupo('guardadas', ic('alfinete'), 'Guardadas', v.guardado)}
        ${grupo('ficam', figura('gorro'), 'Ficam assim', v.fica)}`;
    },
  };

  /** As duas datas de um vizinho, o preço e a contagem, na mesma tabela. */
  function tabelaVizinhos() {
    const v = D.vizinhos, l = (id, nota, m) => `<tr class="peca" data-id="${id}"><th scope="row">${abre(id, P[id].t)}</th><td class="n" data-r="Parecido">${nota}</td><td class="n" data-r="Avaliações">${esc((m.aval || '').replace(' positivas', ''))}</td><td class="n" data-r="Preço">${esc(m.preco || '')}</td><td data-r="Demo">${esc(m.demo || '')}</td><td data-r="Lançamento">${esc(m.lanca)}</td></tr>`;
    return `<table class="empilha"><thead><tr><th scope="col">Jogo</th><th scope="col" class="n">Parecido</th><th scope="col" class="n">Avaliações, % positivas</th><th scope="col" class="n">Preço cheio</th><th scope="col">Demo</th><th scope="col">Lançamento</th></tr></thead><tbody>${v.mapa.map((m) => l(m.id, m.nota, m)).join('')}${v.fora.map((f) => l(f.id, 'sem nota', { lanca: f.quando })).join('')}</tbody></table>`;
  }
  const tabelaObjetos = () => `<table><thead><tr><th scope="col">Coisa</th><th scope="col">Vira</th><th scope="col" class="n">cm</th><th scope="col" class="n">Gnomos</th></tr></thead><tbody>${D.arte.objetos.map((o) => `<tr class="peca" data-id="${o.id}"><th scope="row">${abre(o.id, o.nome)}${o.baixa ? ' <span class="baixa">estimado</span>' : ''}</th><td>${esc(o.vira)}</td><td class="n">${vir(o.cm)}</td><td class="n">${vir(o.gnomos)}</td></tr>`).join('')}</tbody></table>`;
  /** Tudo que já está na vila e tudo que se constrói nela. */
  const catalogo = () => `<ul class="catalogo">${D.jogo.vila.map((o) => peca(o.id, { el: 'li', img: nossa(o.foto, o.nome), resto: `<p>${esc(o.serve)}</p><p class="quando">${esc(o.quando)}</p>` })).join('')}</ul>`;

  for (const [id, f] of Object.entries(monta)) $(`#c-${id}`).innerHTML = f();
  $('#sem-script').remove();

  // Foto que não veio: tenta o endereço inteiro, depois mostra o pano com o nome. Se nenhuma vier, a página diz por quê.
  const deFora = () => $$('.foto[data-nome] img', $('#mundo'));
  let faltou = 0;
  const falhou = (img) => { const r = img.dataset.reserva; if (r && r !== img.src) { img.removeAttribute('data-reserva'); img.src = r; return; } img.closest('.foto')?.classList.add('sem'); if (img.closest('.foto[data-nome]') && ++faltou === 3) semInternet(); };
  let dito_ = false;
  function semInternet() { if (dito_ || deFora().some((i) => i.naturalWidth)) return; dito_ = true; raiz.classList.add('sem-internet'); avisa('As fotos dos outros jogos vêm da internet e não abriram aqui. As lições continuam todas na mesa.', 9000); }
  document.addEventListener('error', (e) => { if (e.target instanceof HTMLImageElement) falhou(e.target); }, true);

  // ---------------------------------------------------------------- 2. câmera

  const mesa = $('#mesa'), mundo = $('#mundo'), panos = $$('.pano'), abas = $$('#abas a'), barra = $('#abas');
  // Daqui para cima é mesa; abaixo, página que rola. Só aqui: quadro.css obedece à classe na-mesa.
  const MESA = matchMedia('(min-width: 900px) and (min-height: 480px)'), calma = matchMedia('(prefers-reduced-motion: reduce)');
  const cam = { x: 0, y: 0, s: 1 };
  let quadro = 0, parou = 0;

  const lugar = {}; // id da seção -> retângulo na mesa
  for (const p of panos) {
    const [x, y, w, h] = p.dataset.lugar.split(' ').map(Number);
    lugar[p.id] = { x, y, w, h };
    for (const [k, v] of Object.entries(lugar[p.id])) p.style.setProperty(`--${k}`, `${v}px`);
    p.tabIndex = -1;
  }
  const todos = Object.values(lugar), BORDA = { x0: Math.min(...todos.map((r) => r.x)) - 190, y0: Math.min(...todos.map((r) => r.y)) - 170, x1: Math.max(...todos.map((r) => r.x + r.w)) + 90, y1: Math.max(...todos.map((r) => r.y + r.h)) + 60 };
  lugar.tudo = { x: BORDA.x0, y: BORDA.y0, w: BORDA.x1 - BORDA.x0, h: BORDA.y1 - BORDA.y0, topo: 60 }; // de longe, os botões ficam acima da mesa
  // Seções de mais de um pano: a mesma tecla passa para a parte seguinte.
  const PARTES = { veredito: ['veredito', 'aposta'], mercado: ['mercado', 'pequeno', 'vender'], quem: ['quem', 'quem2'], arte: ['arte', 'gnomos', 'preguica', 'luz', 'medida'], jogo: ['jogo', 'gente', 'noite'], nove: ['nove', 'vinte', 'mestres', 'mudou'] };
  const mae = (id) => Object.keys(PARTES).find((k) => PARTES[k].includes(id)) || id;

  /** A linha que costura a mesa: sai de cada pano, entra no seguinte e, no fim da fileira, volta por baixo dela. */
  function costura() {
    const svg = $('#costura'), Y = 46, FOLGA = 78, ate = (r) => r.y + r.h, d = { linha: '', nossa: '' };
    panos.slice(1).forEach((p, i) => {
      const a = lugar[panos[i].id], b = lugar[p.id], x0 = a.x + a.w + (i ? 8 : 146), y0 = a.y + Y, x1 = b.x - FOLGA, y1 = b.y + Y;
      const meio = (Math.max(...todos.filter((r) => r !== lugar.tudo && Math.abs(r.y - a.y) < 60).map(ate)) + b.y) / 2;
      d[mae(p.id) === 'jogo' && p.id !== 'jogo' ? 'nossa' : 'linha'] += b.x > a.x ? `M${x0} ${y0}C${x0 + 40} ${y0} ${x1 - 40} ${y1} ${x1} ${y1}` : `M${x0} ${y0}c110 0 110 ${meio - y0} 0 ${meio - y0}H${x1}c-110 0-110 ${y1 - meio} 0 ${y1 - meio}`;
    });
    const v = lugar.veredito;
    svg.style.cssText = `left:${BORDA.x0}px;top:${BORDA.y0}px;width:${lugar.tudo.w}px;height:${lugar.tudo.h}px`;
    svg.setAttribute('viewBox', `${BORDA.x0} ${BORDA.y0} ${lugar.tudo.w} ${lugar.tudo.h}`);
    svg.innerHTML = `<path class="alinhavo" d="${d.linha}"/><path class="alinhavo nosso" d="${d.nossa}"/><use href="#o-carretel" x="${v.x + v.w + 60}" y="${v.y}" width="84" height="102"/><use href="#o-tesoura" x="6700" y="1010" width="600" height="344"/><use href="#o-giz" x="380" y="2820" width="440" height="144"/>`;
    // de longe o título cresce, e a linha dele começa mais adiante
    for (const p of panos) { const t = $('.titulo', p); p.style.setProperty('--titulo-w', `${t.offsetWidth}px`); }
  }

  /** O espaço que sobra entre os botões de cima e as abas. Em janela baixa eles encostam na beira. */
  const folga = () => { const baixa = innerHeight < 700; return { x: innerWidth >= 1272 ? 48 : 24, t: baixa ? 4 : 14, b: innerHeight - barra.getBoundingClientRect().top + (baixa ? 6 : 8) }; };
  const prende = (c) => { // a mesa nunca foge da tela
    const w = innerWidth / c.s, h = innerHeight / c.s, x = preso(BORDA.x0 - w * 0.4, -c.x / c.s, BORDA.x1 - w * 0.6), y = preso(BORDA.y0 - h * 0.4, -c.y / c.s, BORDA.y1 - h * 0.6);
    c.x = -x * c.s; c.y = -y * c.s; return c;
  };
  /** Câmera que mostra o retângulo inteiro, acima das abas. */
  function enquadra(r) {
    const f = folga(), t = r.topo || f.t, h = innerHeight - t - f.b, s = Math.min((innerWidth - f.x * 2) / r.w, h / r.h, r.max || 1.5);
    return { s, x: innerWidth / 2 - (r.x + r.w / 2) * s, y: t + (h - r.h * s) / 2 - r.y * s };
  }
  const leitura = () => enquadra(lugar.mercado).s;
  const limite = (s) => preso(enquadra(lugar.tudo).s * 0.8, s, 5);
  const pinta = () => { quadro = 0; mundo.style.transform = `translate(${cam.x}px,${cam.y}px) scale(${cam.s})`; };

  let onde = 'veredito';    // a seção do endereço e da aba acesa
  let encaixe = onde;       // a seção enquadrada por inteiro; null depois que a pessoa mexe na mesa
  let centro = null;        // o ponto da mesa no meio da tela e a escala perto da de leitura, para sobreviver à mudança de janela
  const endereco = (id) => { try { history.replaceState(history.state, '', `#${id}`); } catch { /* file:// às vezes recusa */ } };

  /** Enquanto anda, a mesa vira uma folha só (rápido). Ao parar, o texto é redesenhado nítido. */
  const mexe = () => { encaixe = null; mundo.classList.add('andando'); escondeDica(); clearTimeout(parou); parou = setTimeout(pousa, 140); if (!quadro) quadro = requestAnimationFrame(pinta); };
  function pousa() {
    mundo.classList.remove('andando'); mundo.classList.toggle('longe', !junto && cam.s < leitura() * 0.55);
    if (junto) { marcaAba(''); return; }
    const v = vista(); marcaAba(v); if (v !== onde) { onde = v; endereco(v); }
    centro = { x: (innerWidth / 2 - cam.x) / cam.s, y: (innerHeight / 2 - cam.y) / cam.s, perto: cam.s / leitura() };
  }

  // O único movimento coreografado: a câmera recua, atravessa a mesa e pousa (van Wijk e Nuij, 2003).
  let voo = 0, alvo = null; // para onde a câmera está indo: o passo do zoom soma sobre ele, e não sobre o meio do caminho
  const cancela = () => { cancelAnimationFrame(voo); voo = 0; alvo = null; };
  function vai(destino, depois) {
    cancela(); escondeDica();
    const chega = () => { voo = 0; alvo = null; Object.assign(cam, destino); pinta(); pousa(); depois?.(); };
    if (calma.matches || document.hidden) { chega(); return; }
    const olho = (c) => [(innerWidth / 2 - c.x) / c.s, (innerHeight / 2 - c.y) / c.s, innerWidth / c.s], [ax, ay, aw] = olho(cam), [bx, by, bw] = olho(destino);
    const rho = 1.15, dx = bx - ax, dy = by - ay, d2 = dx * dx + dy * dy, d1 = Math.sqrt(d2);
    let S, em;
    if (d1 < 1) { S = Math.log(bw / aw) / rho; em = (t) => [ax + t * dx, ay + t * dy, aw * Math.exp(rho * t * S)]; S = Math.abs(S) < 1e-3 ? 0 : S; } else {
      const r2 = rho * rho, b0 = (bw * bw - aw * aw + r2 * r2 * d2) / (2 * aw * r2 * d1), b1 = (bw * bw - aw * aw - r2 * r2 * d2) / (2 * bw * r2 * d1), r0 = Math.log(Math.sqrt(b0 * b0 + 1) - b0), r1 = Math.log(Math.sqrt(b1 * b1 + 1) - b1), ch = Math.cosh(r0);
      S = (r1 - r0) / rho;
      em = (t) => { const s = t * S, u = (aw / (r2 * d1)) * (ch * Math.tanh(rho * s + r0) - Math.sinh(r0)); return [ax + u * dx, ay + u * dy, (aw * ch) / Math.cosh(rho * s + r0)]; };
    }
    if (!S) { chega(); return; }
    alvo = destino;
    const dura = preso(480, Math.abs(S) * 420, 950), t0 = performance.now(), leva = (t) => (t < 0.5 ? 4 * t * t * t : 1 - (-2 * t + 2) ** 3 / 2);
    mundo.classList.add('andando'); clearTimeout(parou);
    const passo = (agora) => {
      const t = Math.min(1, (agora - t0) / dura); if (t === 1) { chega(); return; }
      const [x, y, w] = em(leva(Math.max(0, t))), s = innerWidth / w; cam.s = s; cam.x = innerWidth / 2 - x * s; cam.y = innerHeight / 2 - y * s; pinta(); voo = requestAnimationFrame(passo);
    };
    voo = requestAnimationFrame(passo);
  }

  /** Leva a uma seção. O foco vai junto: o Tab seguinte entra na primeira peça dela. */
  function pula(id, seco) {
    if (!lugar[id]) return;
    if (!folha.hidden && history.state?.folha) { fecha(true, () => pula(id, seco)); return; } // no celular o cartão tem lugar no histórico: sai dele primeiro
    fecha(true);
    const pano = $(`#${id}`);
    if (!MESA.matches) { if (!pano) return; onde = id; endereco(id); if (!seco) pano.focus({ preventScroll: true }); pano.scrollIntoView({ behavior: calma.matches || seco ? 'auto' : 'smooth', block: 'start' }); return; }
    if (junto) filtra(false, true); // escolher uma seção sai do filtro
    onde = encaixe = id; endereco(id);
    if (seco) { cancela(); escondeDica(); Object.assign(cam, enquadra(lugar[id])); pinta(); pousa(); } else { (pano || document.activeElement)?.focus?.({ preventScroll: true }); vai(enquadra(lugar[id])); }
  }
  const escolhe = (id) => { const l = PARTES[id], i = l && MESA.matches && encaixe === onde ? l.indexOf(onde) : -1; pula(l ? l[(i + 1) % l.length] : id); };

  /** Seção que está no meio da tela; de longe, "tudo". */
  function vista() {
    if (cam.s < leitura() * 0.55) return 'tudo';
    const cx = (innerWidth / 2 - cam.x) / cam.s, cy = (innerHeight / 2 - cam.y) / cam.s;
    return panos.reduce((m, { id }) => { const r = lugar[id], d = Math.hypot((r.x + r.w / 2 - cx) / r.w, (r.y + r.h / 2 - cy) / r.h); return d < m[1] ? [id, d] : m; }, ['', Infinity])[0];
  }
  function marcaAba(v) {
    for (const a of abas) { const id = a.hash.slice(1), sim = id === mae(v), l = PARTES[id]; if (sim) a.setAttribute('aria-current', 'true'); else a.removeAttribute('aria-current'); if (l) a.dataset.parte = sim && MESA.matches ? `${l.indexOf(v) + 1} de ${l.length}` : ''; }
  }
  // Na página que rola, a aba e o endereço acompanham a seção que está no meio da tela.
  const olheiro = new IntersectionObserver((es) => {
    const e = es.find((x) => x.isIntersecting); if (!e || MESA.matches) return;
    $$('img', e.target).forEach((i) => { i.loading = 'eager'; }); // a fila que anda de lado já vem pronta
    onde = e.target.id; marcaAba(onde); endereco(onde); const a = $('[aria-current]', barra); barra.scrollTo({ left: a.offsetLeft - (barra.clientWidth - a.offsetWidth) / 2, behavior: calma.matches ? 'auto' : 'smooth' });
  }, { rootMargin: '-45% 0px -54%' });

  const aproxima = (f, x = innerWidth / 2, y = innerHeight / 2) => { const s = limite(cam.s * f), k = s / cam.s; cam.x = x - (x - cam.x) * k; cam.y = y - (y - cam.y) * k; cam.s = s; prende(cam); mexe(); };
  const arrasta = (dx, dy) => { cam.x += dx; cam.y += dy; prende(cam); mexe(); };
  const passoZoom = (f) => { const c = alvo || cam, s = limite(c.s * f), k = s / c.s, w = innerWidth / 2, h = innerHeight / 2; encaixe = null; vai(prende({ s, x: w - (w - c.x) * k, y: h - (h - c.y) * k })); };

  // Ponteiros: um arrasta, dois aproximam. Clique que não andou 5 px continua sendo clique.
  const dedos = new Map();
  let andou = 0, segurou = false;
  mesa.addEventListener('pointerdown', (e) => {
    if (!MESA.matches || e.button > 1) return;
    cancela(); dedos.set(e.pointerId, { x: e.clientX, y: e.clientY }); if (dedos.size === 1) { andou = 0; segurou = false; }
  });
  addEventListener('pointermove', (e) => {
    const d = dedos.get(e.pointerId); if (!d) return;
    const dx = e.clientX - d.x, dy = e.clientY - d.y;
    if (dedos.size === 1) {
      andou = Math.max(andou, Math.hypot(dx, dy));
      if (!segurou) { if (andou < 5) return; segurou = true; mesa.classList.add('pegando'); try { mesa.setPointerCapture(e.pointerId); } catch { /* ponteiro já solto */ } }
      arrasta(dx, dy);
    } else {
      const outro = [...dedos].find(([k]) => k !== e.pointerId)[1], antes = Math.hypot(d.x - outro.x, d.y - outro.y), agora = Math.hypot(e.clientX - outro.x, e.clientY - outro.y);
      segurou = true; cam.x += dx / 2; cam.y += dy / 2; if (antes > 0) aproxima(agora / antes, (e.clientX + outro.x) / 2, (e.clientY + outro.y) / 2);
    }
    d.x = e.clientX; d.y = e.clientY;
  });
  const solta = (e) => { if (dedos.delete(e.pointerId) && !dedos.size) mesa.classList.remove('pegando'); };
  addEventListener('pointerup', solta); addEventListener('pointercancel', solta);
  addEventListener('click', (e) => { if (segurou && mesa.contains(e.target)) { e.stopPropagation(); e.preventDefault(); } segurou = false; }, true);
  mesa.addEventListener('dragstart', (e) => e.preventDefault());

  // Roda do mouse aproxima no ponteiro; dois dedos no trackpad deslizam; pinça chega como ctrl + roda.
  let tipo = '', ultima = 0;
  mesa.addEventListener('wheel', (e) => {
    if (!MESA.matches) return;
    e.preventDefault(); cancela();
    const agora = performance.now();
    if (agora - ultima > 180) { const w = Math.abs(e.wheelDeltaY || 0); tipo = e.deltaMode || (!e.deltaX && w >= 120 && w % 120 === 0) || (!e.deltaX && Math.abs(e.deltaY) >= 100) ? 'roda' : 'dedos'; }
    ultima = agora;
    const linha = e.deltaMode === 1 ? 32 : 1, dy = preso(-240, e.deltaY * linha, 240);
    if (e.ctrlKey) aproxima(Math.exp(-dy * (Math.abs(dy) >= 100 ? 0.0022 : 0.01)), e.clientX, e.clientY);
    else if (tipo === 'roda') aproxima(Math.exp(-dy * 0.0022), e.clientX, e.clientY);
    else arrasta(-e.deltaX * linha, -dy);
  }, { passive: false });
  // Chegar numa peça com Tab leva a câmera, não a barra de rolagem; a etiqueta espera a câmera pousar.
  mesa.addEventListener('scroll', () => { if (MESA.matches) mesa.scrollTo(0, 0); });
  mesa.addEventListener('focusin', (e) => {
    const pano = e.target.closest('.pano'); if (e.target === pano || !e.target.matches(':focus-visible')) return;
    const el = e.target.closest('.peca'), etiqueta = () => { if (el && e.target === document.activeElement) mostraDica(el); };
    if (MESA.matches && pano) {
      mesa.scrollTo(0, 0);
      const r = (el || e.target).getBoundingClientRect();
      if (r.left < 0 || r.top < 0 || r.right > innerWidth || r.bottom > innerHeight - folga().b) { if (!junto) encaixe = pano.id; vai(enquadra(junto || lugar[pano.id]), etiqueta); return; }
    }
    etiqueta();
  });

  // ---------------------------------------------------------------- 3. etiqueta, cartão, fontes, marcadas

  const dica = $('#dica'), folha = $('#folha'), aviso = $('#aviso'), topoMarcadas = $('#marcadas-topo');
  let espera = 0, dono = null;
  let junto = null, deOnde = null; // o lugar das marcadas reunidas; a câmera de antes do filtro
  function escondeDica() { clearTimeout(espera); if (!dica.hidden) dica.hidden = true; }
  /** O que a etiqueta mostra é só o que a peça não mostra. */
  const textoDica = (id, el) => { const p = P[id], b = (r) => p.b?.find((x) => x[0] === r)?.[1], d = (r) => p.d?.find((x) => x[0] === r)?.[1], linhas = (...l) => l.filter(Boolean);
    const l = /^viz-/.test(id) ? linhas(`<b>${esc(p.t)}</b>`, esc(p.l), esc(linhas(d('Avaliações') && !/^ainda/.test(d('Avaliações')) ? `${d('Avaliações').replace(', ', ' avaliações, ')}` : 'Ainda sem avaliação', /^R/.test(d('Preço cheio') || '') && d('Preço cheio')).join('. ')), esc(`Lançamento: ${d('Lançamento')}${d('Demo') ? `; demo: ${d('Demo')}` : ''}`))
      : /^genero-/.test(id) ? linhas(d('Lançados por ano') && `Lançados: ${esc(d('Lançados por ano'))}.`) : /^peq-/.test(id) ? linhas(esc(b('A nossa conta'))) : /^obj-/.test(id) ? linhas(esc(b('Na vila'))) : /^tem-/.test(id) ? linhas(esc(p.l)) : /^voz-./.test(id) && p.d ? linhas(`Falam dela: ${esc(d('Falam dela'))}.`, esc(b('Vira queixa'))) : el.classList.contains('curta') ? linhas(esc(p.v), esc(`Não repetir: ${p.x}.`)) : [];
    return l.map((x) => `<span>${x}</span>`).join(''); };
  /** Ao lado da peça, onde houver lugar; em cima se não houver. Nunca embaixo, para não cobrir a próxima. No mapa ela abre do lado de fora, para não tapar vizinho. */
  function mostraDica(el) {
    const id = el.dataset.id || el.dataset.peca; if (!P[id] || (!folha.hidden && folha.dataset.de === id)) return;
    const html = textoDica(id, el); if (!html) return;
    dica.innerHTML = html; dica.hidden = false;
    const r = el.getBoundingClientRect(), d = dica.getBoundingClientRect(), V = 12, fora = el.closest('.mapa')?.getBoundingClientRect().right;
    let x = (fora || r.right) + V, y = r.top + r.height / 2 - d.height / 2;
    if (x + d.width > innerWidth - V) x = r.left - V - d.width;
    if (x < V) { x = preso(V, r.left + r.width / 2 - d.width / 2, innerWidth - d.width - V); y = r.top - d.height - V; }
    dica.style.left = `${x}px`; dica.style.top = `${preso(V, y, innerHeight - folga().b - d.height)}px`;
  }
  mesa.addEventListener('pointerover', (e) => {
    if (e.pointerType !== 'mouse') return;
    const el = e.target.closest?.('.peca'); if (el === dono) return;
    dono = el; escondeDica(); if (el && !dedos.size) espera = setTimeout(() => mostraDica(el), 350);
  });
  mesa.addEventListener('pointerleave', () => { dono = null; escondeDica(); });
  mesa.addEventListener('focusout', escondeDica);

  // Marcadas ficam neste navegador; onde ele não deixa guardar, valem até fechar a página.
  const COFRE = 'bora-gnomo:marcadas', SECAO = Object.fromEntries(abas.map((a) => [a.hash.slice(1), a.textContent]));
  const marcadas = new Set((() => { try { return JSON.parse(localStorage.getItem(COFRE)) || []; } catch { return []; } })().filter((id) => P[id]));
  const filtrando = () => raiz.classList.contains('so-marcadas');
  const textoMarca = (id) => (marcadas.has(id) ? `Marcada, ${marcadas.size} no total` : 'Marcar');
  function pintaMarcadas() {
    // de onde a peça veio e o que o número dela mede: é o que se lê quando ela sai do lugar
    $$('.peca[data-id]').forEach((el) => { const id = el.dataset.id, sim = marcadas.has(id); el.classList.toggle('marcada', sim); if (sim && P[id].s) el.dataset.de = `${SECAO[P[id].s]}${P[id].u ? `: ${P[id].u}` : ''}`; });
    $('#n-marcadas').textContent = marcadas.size;
  }
  function marca(id) {
    if (marcadas.has(id)) marcadas.delete(id); else marcadas.add(id);
    aviso.hidden = true;
    try { localStorage.setItem(COFRE, JSON.stringify([...marcadas])); } catch { /* sem armazenamento */ }
    pintaMarcadas(); if (filtrando()) filtra(marcadas.size > 0);
    const b = $('.marcar', folha); if (b && folha.dataset.de === id) { b.setAttribute('aria-pressed', marcadas.has(id)); $('span', b).textContent = textoMarca(id); }
  }
  // Na página, os textos compridos de Mercado começam recolhidos.
  const recolhe = () => $$('details.recolhe').forEach((d) => { d.open = MESA.matches || (filtrando() && !!$('.marcada', d)); $('summary', d).tabIndex = MESA.matches ? -1 : 0; });
  function filtra(liga, fica) {
    if (liga && !marcadas.size) { avisa('Nada marcado ainda. Abra uma peça e toque em Marcar.'); return; }
    raiz.classList.toggle('so-marcadas', liga); topoMarcadas.hidden = !liga; $('#b-marcadas').setAttribute('aria-pressed', liga); recolhe();
    if (!MESA.matches) { if (liga) scrollTo(0, 0); return; }
    if (liga) { if (!junto) deOnde = { ...cam }; reune(); vai(enquadra(junto)); } else if (junto) { espalha(); if (!fica) vai(deOnde); }
  }
  function espalha() { $$('.junta', mundo).forEach((el) => { el.classList.remove('junta'); el.style.transform = ''; }); junto = null; }
  /** Na mesa, as marcadas vêm para perto umas das outras. Cada uma aparece uma vez, no maior tamanho que tem. */
  function reune() {
    espalha(); cancela(); mundo.classList.remove('longe'); pinta();
    const maior = {}, V = 40, ROTULO = 34, MIN = 250; // o rótulo de onde ela veio pede um lugar em cima e uma largura mínima
    for (const el of $$('.marcada', mundo)) {
      const r = el.getBoundingClientRect(), p = { el, x: (r.left - cam.x) / cam.s, y: (r.top - cam.y) / cam.s, w: r.width / cam.s, h: r.height / cam.s }, m = maior[el.dataset.id];
      if (p.w && !el.parentElement.closest('.marcada') && !(m && m.w * m.h > p.w * p.h)) maior[el.dataset.id] = p;
    }
    const l = Object.values(maior).sort((a, b) => b.h - a.h), larg = (p) => Math.max(p.w, P[p.el.dataset.id].u ? MIN * 1.7 : MIN), maisLarga = Math.max(...l.map(larg));
    // em fileiras, da mais alta para a mais baixa; das larguras testadas, fica a que deixa tudo maior na tela
    const poe = (teto) => { let x = 0, y = 0, alto = 0, w = 0; for (const p of l) { if (x && x + larg(p) > teto) { x = 0; y += alto + V; alto = 0; } p.px = x; p.py = y + ROTULO; x += larg(p) + V; alto = Math.max(alto, p.h + ROTULO); w = Math.max(w, x - V); } return { x: 0, y: 0, w, h: y + alto, topo: 92, max: 1.3 }; };
    const teto = Array.from({ length: 40 }, (_, i) => maisLarga + i * 100).reduce((m, v) => (enquadra(poe(v)).s > enquadra(poe(m)).s ? v : m));
    junto = poe(teto); junto.x = (BORDA.x0 + BORDA.x1 - junto.w) / 2; junto.y = (BORDA.y0 + BORDA.y1 - junto.h) / 2;
    for (const p of l) { p.el.classList.add('junta'); p.el.style.transform = `translate(${junto.x + p.px - p.x}px,${junto.y + p.py - p.y}px)`; }
  }
  let somem = 0;
  function avisa(t, ms = 4200) { aviso.textContent = t; aviso.hidden = false; clearTimeout(somem); somem = setTimeout(() => { aviso.hidden = true; }, ms); }

  // o desenho da seta anda grudado na última palavra; decisão nossa não tem página para abrir
  const elo = ([titulo, url, quando]) => `<li>${url ? `<a href="${esc(url)}" target="_blank" rel="noreferrer noopener">${esc(titulo).replace(/\S+$/, (fim) => `<span class="junto">${fim}${ic('sai')}</span>`)}</a>` : esc(titulo)} <span class="quando">${esc(quando)}</span></li>`;
  const NIVEL = { alta: ['Confiança alta', 3], media: ['Confiança média', 2], baixa: ['Confiança baixa', 1] };
  const ICONE = { Levamos: 'agulha', Truque: 'agulha', 'Como espantar': 'agulha', 'No nosso jogo': 'agulha', 'O que deu certo': 'agulha', Evitamos: 'tesoura', 'O que irritou': 'tesoura', 'Não copiar': 'tesoura' };
  const cabecaFolha = (titulo, extra = '') => `<header class="folha__topo"><h2 id="folha-titulo" class="folha__titulo">${esc(titulo)}</h2>${extra}<button type="button" class="botao so-icone fechar" aria-label="Fechar">${ic('fecha')}</button></header>`;

  let volta = null, lista = null; // quem abriu o cartão; a lista de onde ele saiu, para poder voltar a ela
  function abreFolha(html, de, el, larga) {
    volta = el || document.activeElement; escondeDica();
    // no celular o cartão cobre a tela: o gesto de voltar fecha o cartão, não a página. Manual: senão o navegador rola até a âncora do endereço
    if (folha.hidden && !MESA.matches) try { history.scrollRestoration = 'manual'; history.pushState({ folha: true }, ''); } catch { /* file:// às vezes recusa */ }
    folha.innerHTML = html; folha.dataset.de = de; folha.classList.toggle('larga', !!larga);
    // do lado oposto ao da peça, para ela continuar à vista; a câmera não se mexe
    const r = el && mesa.contains(el) && (el.closest('.peca') || el).getBoundingClientRect(); folha.dataset.lado = r && r.left + r.width / 2 > innerWidth / 2 ? 'esq' : 'dir';
    folha.hidden = false; folha.scrollTop = 0; folha.focus({ preventScroll: true });
    for (const b of ['fontes', 'teclas']) $(`#b-${b}`).setAttribute('aria-expanded', de === b);
  }
  const naTela = (el) => { const r = el.getBoundingClientRect(); return el.isConnected && r.width > 0 && r.right > 0 && r.bottom > 0 && r.left < innerWidth && r.top < innerHeight; };
  /** calado: quem fechou já sabe para onde vai o foco. */
  function fecha(calado, depois) {
    if (folha.hidden) return;
    folha.hidden = true; folha.innerHTML = ''; for (const b of ['fontes', 'teclas']) $(`#b-${b}`).setAttribute('aria-expanded', 'false');
    if (history.state?.folha) { if (depois) addEventListener('popstate', depois, { once: true }); history.back(); }
    if (calado !== true && volta && naTela(volta)) volta.focus({ preventScroll: true }); volta = null;
  }
  addEventListener('popstate', () => { fecha(); setTimeout(() => { history.scrollRestoration = 'auto'; }); });

  function abrePeca(id, el) {
    const p = P[id]; if (!p) return;
    const img = p.I ? foto({ ...p, i: p.I }, 'inteira') : [p.foto || []].flat().map((f, i) => nossa(f, p.alt?.[i] || p.t, 'inteira modelo')).join(''), leg = p.cr || (p.foto ? p.leg || 'Modelo do nosso jogo' : '');
    const [conf, pontos] = NIVEL[p.c] || [], bloco = ([r, t]) => `<section><h3>${ICONE[r] ? ic(ICONE[r]) : ''}${esc(r)}</h3><p>${esc(t)}</p></section>`;
    abreFolha(`${cabecaFolha(p.t, lista ? `<button type="button" class="botao so-icone voltar" aria-label="Voltar">${ic('seta', 'vira')}</button>` : '')}
      <p class="folha__acoes"><button type="button" class="botao marcar" aria-pressed="${marcadas.has(id)}" data-marca="${id}">${ic('alfinete')}<span>${textoMarca(id)}</span></button>${p.go ? `<button type="button" class="botao" data-peca="${p.go}">No nosso jogo: ${esc(P[p.go].t)}</button>` : ''}</p>
      ${p.g ? `<p class="folha__obra">${esc(p.g)}</p>` : ''}
      ${img ? `<figure>${img}${leg ? `<figcaption>${esc(leg)}</figcaption>` : ''}</figure>` : ''}
      <p class="folha__linha">${p.n ? `<b>${esc(p.n)}</b> ` : ''}${esc(p.l)}</p>
      ${p.cores ? `<ul class="cores">${p.cores.map(([n, c]) => `<li><i style="background:${c}"></i>${esc(n)}<code>${c}</code></li>`).join('')}</ul>` : ''}
      ${p.passos ? `<ol class="passos">${p.passos.map(([t, r]) => `<li><b>${esc(t)}.</b> ${esc(r)}</li>`).join('')}</ol>` : ''}
      ${(p.b || []).map(bloco).join('')}
      ${p.fala ? `<section><h3>Ele diz</h3><ul class="falas">${p.fala.map((f) => `<li>${esc(f)}</li>`).join('')}</ul></section>` : ''}
      ${p.d ? `<dl class="dados">${p.d.map(([r, v]) => `<div><dt>${esc(r)}</dt><dd>${esc(v)}</dd></div>`).join('')}</dl>` : ''}
      ${p.nota ? `<p class="nota">${esc(p.nota)}</p>` : ''}
      ${p.nosso ? `<p class="conf">${figura('gorro')}Decidido por nós, não medido</p>` : conf ? `<p class="conf" data-n="${pontos}"><i></i><i></i><i></i>${conf}</p>` : `<p class="conf">${esc(p.nivel)}</p>`}
      ${p.f.length ? `<section><h3>${p.f.length > 1 ? 'Fontes' : 'Fonte'}</h3><ul class="elos">${p.f.map(elo).join('')}</ul></section>` : ''}`, id, el);
  }
  const abreFontes = (el) => abreFolha(`${cabecaFolha('Fontes')}<p>Tudo foi lido até ${esc(D.lido)}, e as nove mecânicas, até ${esc(D.nove.lido)}. A data ao lado é a da página: publicação, última edição ou consulta.</p>${D.fontes.map((g) => `<details><summary>${esc(g.nome)} <span class="quando">${g.itens.length}</span></summary><ul class="elos">${g.itens.map(elo).join('')}</ul></details>`).join('')}`, 'fontes', el);
  const TECLAS = [['1 a 9', 'pulam de seção; repetir passa para a próxima parte'], ['0', 'mostra a mesa inteira'], ['+ e \u2212', 'aproximam e afastam'], ['Setas', 'andam pela mesa'], ['Tab', 'passa de peça em peça, a partir da seção aberta'], ['Enter', 'abre o cartão da peça'], ['M', 'marca a peça em foco ou embaixo do mouse'], ['Esc', 'fecha o cartão e sai das marcadas']];
  const abreTeclas = (el) => abreFolha(`${cabecaFolha('Teclas')}<dl class="dados teclas">${TECLAS.map(([k, t]) => `<div><dt>${k}</dt><dd>${t}</dd></div>`).join('')}</dl><section><h3>Mouse e dedo</h3><p>Arraste para andar. A roda aproxima onde está o ponteiro. No trackpad, dois dedos deslizam e a pinça aproxima.</p></section>`, 'teclas', el);
  // Listas que não cabem na mesa: [título, uma linha, a tabela]
  const LISTAS = {
    'b-lista': () => [`Os ${D.vizinhos.mapa.length + D.vizinhos.fora.length} vizinhos`, `Do mais parecido para o menos. A nota é nossa. Preço e avaliações lidos na Steam em ${D.lido}.`, tabelaVizinhos()],
    'b-objetos': () => ['Coisas perdidas', `O gnomo tem ${D.arte.gnomo[0]} cm. A coluna diz quantos gnomos cabem no maior lado de cada coisa.`, tabelaObjetos()],
    'b-vila': () => ['Lugares da vila', D.jogo.copia, catalogo()],
  };

  // No mapa o alfinete também abre, e o dedo não precisa acertar a letra: vale o vizinho mais perto, a até 22 px.
  function maisPerto(e) {
    const m = !junto && e.target.closest('.mapa'); if (!m) return null;
    const r = m.getBoundingClientRect(), k = r.width / D.vizinhos.tamanho[0], x = (e.clientX - r.left) / k, y = (e.clientY - r.top) / k;
    const d = (p) => k * Math.min(Math.hypot(x - p.ax, y - p.ay), Math.hypot(x - preso(p.l, x, p.l + p.w), y - preso(p.t, y, p.t + p.h)));
    const p = D.vizinhos.mapa.reduce((a, b) => (d(b) < d(a) ? b : a));
    return d(p) <= 22 ? $(`[data-peca="${p.id}"]`, m) : null;
  }

  document.addEventListener('click', (e) => {
    const t = e.target.closest('button, a, summary') || maisPerto(e), alterna = (de, f) => { if (folha.dataset.de === de && !folha.hidden) fecha(); else { lista = null; f(t); } };
    if (!t) { if (!folha.hidden && mesa.contains(e.target)) fecha(); return; }
    if (t.tagName === 'SUMMARY') { if (MESA.matches && mesa.contains(t)) e.preventDefault(); return; }
    if (t.dataset.peca) { lista = folha.contains(t) ? { html: folha.innerHTML, de: folha.dataset.de, larga: folha.classList.contains('larga'), desceu: folha.scrollTop } : null; abrePeca(t.dataset.peca, folha.contains(t) ? volta : t); }
    else if (t.classList.contains('voltar')) { const l = lista; lista = null; abreFolha(l.html, l.de, volta, l.larga); folha.scrollTop = l.desceu; pintaMarcadas(); }
    else if (t.dataset.marca) marca(t.dataset.marca);
    else if (t.classList.contains('fechar')) fecha();
    else if (t.id === 'b-fontes') alterna('fontes', abreFontes);
    else if (t.id === 'b-teclas') alterna('teclas', abreTeclas);
    else if (t.id === 'b-marcadas') { fecha(true); filtra(!filtrando()); }
    else if (t.id === 'b-solta') filtra(false);
    else if (t.id === 'b-mais') passoZoom(1.5); else if (t.id === 'b-menos') passoZoom(1 / 1.5);
    else if (LISTAS[t.id]) { lista = null; const [titulo, linha, html] = LISTAS[t.id](); abreFolha(`${cabecaFolha(titulo)}<p>${esc(linha)}</p>${html}`, t.id, t, true); pintaMarcadas(); }
    else if (t.matches('#abas a')) { e.preventDefault(); escolhe(t.hash.slice(1)); }
    else if (t.matches('a[data-pula]')) { e.preventDefault(); pula(t.hash.slice(1)); }
  });
  folha.addEventListener('wheel', (e) => e.stopPropagation());

  addEventListener('keydown', (e) => {
    if (e.key === 'Escape') { if (!folha.hidden) fecha(); else if (filtrando()) filtra(false); return; }
    if (e.ctrlKey || e.metaKey || e.altKey || !MESA.matches || e.target.closest?.('input, textarea')) return;
    const n = '123456789'.indexOf(e.key), setas = { ArrowLeft: [1, 0], ArrowRight: [-1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] }[e.key];
    if (e.key.length === 1 && n >= 0) escolhe(abas[n].hash.slice(1));
    else if (e.key === '0') pula('tudo');
    else if (e.key === '+' || e.key === '=') passoZoom(1.5); else if (e.key === '-') passoZoom(1 / 1.5);
    else if (e.key.toLowerCase() === 'm') { const el = e.target.closest?.('.peca') || dono; if (el?.dataset.id) marca(el.dataset.id); }
    else if (setas && !folha.contains(e.target)) { e.preventDefault(); cancela(); arrasta(setas[0] * 110, setas[1] * 110); }
  });

  // ---------------------------------------------------------------- partida

  pintaMarcadas();
  const doEndereco = () => (lugar[location.hash.slice(1)] ? location.hash.slice(1) : '');
  /** A janela mudou: a seção enquadrada continua enquadrada; quem passeava volta ao mesmo ponto da mesa, na mesma distância. */
  function reajusta() {
    cancela();
    if (filtrando()) { deOnde ??= enquadra(lugar[onde]); reune(); Object.assign(cam, enquadra(junto)); }
    else if (encaixe || !centro) Object.assign(cam, enquadra(lugar[encaixe || onde]));
    else { cam.s = limite(centro.perto * leitura()); cam.x = innerWidth / 2 - centro.x * cam.s; cam.y = innerHeight / 2 - centro.y * cam.s; }
    pinta(); pousa();
  }
  /** Troca entre a mesa e a página que rola. */
  function arruma() {
    raiz.classList.toggle('na-mesa', MESA.matches); recolhe();
    if (MESA.matches) { olheiro.disconnect(); encaixe = onde; costura(); reajusta(); return; }
    cancela(); espalha(); mundo.style.transform = ''; mundo.classList.remove('andando', 'longe'); panos.forEach((p) => olheiro.observe(p));
    const j = $('.mapa-janela'); j.scrollLeft = j.scrollWidth; // o mapa que não cabe começa pelo nosso canto
  }
  onde = doEndereco() || onde; arruma(); raiz.classList.remove('montando');
  if (!MESA.matches && location.hash) { const id = onde; requestAnimationFrame(() => pula(id, true)); }
  addEventListener('resize', () => { if (MESA.matches) reajusta(); });
  MESA.addEventListener('change', () => { const id = onde; arruma(); if (!MESA.matches) pula(id === 'tudo' ? 'veredito' : id, true); });
  addEventListener('hashchange', () => { const id = doEndereco(); if (id && id !== onde) pula(id); });
  document.fonts?.ready.then(() => { if (MESA.matches) costura(); }); // a largura dos títulos só vale com a letra certa
  addEventListener('load', () => {
    // com a primeira seção na tela, as outras fotos vêm em seguida: ao pular, elas já estão lá
    if (MESA.matches && !navigator.connection?.saveData) setTimeout(() => { deFora().forEach((i) => { i.loading = 'eager'; }); setTimeout(semInternet, 8000); }, 300); // o aviso serve ao painel que segura o pedido sem dar erro
  });

  // Janela para os testes: nada aqui é usado pela página.
  window.QUADRO = { cam, lugar, pula, vai, enquadra, vista, leitura, folga, PARTES, get onde() { return onde; }, get voando() { return !!voo; } };
})();
