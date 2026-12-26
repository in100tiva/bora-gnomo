// Junta a pesquisa (dados/*.json), o desenho do jogo (../03-desenho-do-jogo.md) e as linhas curtas (textos.mjs)
// e põe tudo dentro do index.html, com a lista de fotos e uma cópia de quadro.js. A fileira das nove mecânicas da vila,
// que veio de uma segunda pesquisa (dados/nove/*.json), mora em nove.mjs.
//
//   node montar.mjs
//
// Por que dentro da página: aberta com dois cliques, ela não pode buscar JSON; aberta no painel do app do Claude,
// ela não pode carregar script de fora. Mexeu em dados/, textos.mjs, fotos/ ou quadro.js? Rode de novo.
//
// Nada é gravado, e o erro diz onde, quando: uma linha cita número que não está na fonte dela; a assinatura diz um
// site e a fonte é outro; uma fonte está sem data ou sem nome; o mesmo jogo aparece com dois totais de avaliação;
// um cartão repete título, repete parágrafo de outro ou passa de 90 palavras; ou um nome cobre outro no mapa.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import * as T from './textos.mjs';
import { fazNove } from './nove.mjs';

const AQUI = path.dirname(fileURLToPath(import.meta.url));
const json = (n) => JSON.parse(fs.readFileSync(path.join(AQUI, n), 'utf8'));
const D = Object.fromEntries(['mercado', 'mecanicas', 'analogos', 'concorrentes', 'arte', 'nove/crescer', 'nove/arrumar', 'nove/mata', 'nove/panela', 'nove/publico'].map((n) => [n.replace('nove/', ''), json(`dados/${n}.json`)]));
const FOTOS = json('fotos/lista.json');
const ARQUIVO_DOC = path.join(AQUI, '..', '03-desenho-do-jogo.md');
const DOC = fs.readFileSync(ARQUIVO_DOC, 'utf8').replace(/\r/g, '');
const LIDO = '24/12/2026'; // dia em que a pesquisa fechou
// Sem endereço de propósito: o desenho é decisão nossa, e link para o próprio quadro não prova nada.
const DOC_FONTE = ['docs/03-desenho-do-jogo.md: decisão nossa, sem fonte externa', '', `versão de ${fs.statSync(ARQUIVO_DOC).mtime.toLocaleDateString('pt-BR')}`];

// ---------- miudezas ----------
const erros = [];
const semAcento = (s) => String(s || '').normalize('NFD').replace(/[\u0300-\u036f]/g, '');
const maiuscula = (s) => s[0].toUpperCase() + s.slice(1);
const minuscula = (s) => s[0].toLowerCase() + s.slice(1);
const milhar = (n) => (n == null ? '' : n.toLocaleString('pt-BR'));
const decimal = (n) => String(n).replace('.', ',');
const pct = (n) => `${decimal(n)}%`;
const real = (n) => (n == null ? '' : `R$ ${n.toFixed(2).replace('.', ',')}`);
const data = (d) => String(d || '').replace(/(\d{4})-(\d{2})-(\d{2})/g, '$3/$2/$1');
const palavras = (s) => String(s || '').trim().split(/\s+/).filter(Boolean).length;
const frases = (s, n) => s.split(/(?<=[.!?])\s+(?=[A-ZÀ-Ú])/).slice(0, n).join(' ');
const MESES = 'jan fev mar abr mai jun jul ago set out nov dez'.split(' ');
const mes = (d) => { const m = /(\d{4})-(\d{2})/.exec(d) || (([, dd, mm, a]) => [0, a, mm])(/(\d+)\/(\d+)\/(\d+)/.exec(d)); return `${MESES[m[2] - 1]}/${m[1]}`; };
const loja = (appid) => `https://store.steampowered.com/app/${appid}/`;
const host = (u) => { try { return new URL(u).hostname.replace(/^www\./, ''); } catch { return u; } };
const reEsc = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
/** Captura da Steam em 600×338, para a peça; a foto grande e o cartão usam o endereço inteiro do JSON. */
const menor = (u, larga) => { const w = larga ? 960 : 500;
  return larga ? u : u.replace(/(steamstatic.*ss_[0-9a-f]+)(?:\.1920x1080)?\.jpg/, '$1.600x338.jpg')
    .replace(/(wikimedia.*\/)1280px-/, `$1${w}px-`).replace(/(wikimedia\.org\/wikipedia\/commons)(\/.\/..\/)([^/]+)$/, `$1/thumb$2$3/${w}px-$3`); };

const no = (caminho) => {
  const [arquivo, ...resto] = caminho.split('.');
  const raiz = D[arquivo] ? [D[arquivo], ...resto] : [D.mecanicas, arquivo, ...resto]; // 'licoes.3' mora em mecanicas
  const v = raiz.reduce((o, k) => o?.[k]);
  if (v === undefined) erros.push(`caminho não existe: ${caminho}`);
  return v;
};
const textoDe = (v) => (typeof v === 'number' ? `${v} ${decimal(v)} ${milhar(v)}` : v && typeof v === 'object' ? Object.values(v).map(textoDe).join(' ') : String(v ?? ''));

/** Todo número da linha precisa aparecer, igual, em algum dos lugares citados. */
function confere(linha, onde, dono) {
  const fonte = [].concat(onde).map((c) => (c === 'jogo' ? DOC : typeof c === 'string' ? textoDe(no(c)) : textoDe(c))).join(' ');
  for (const [n] of linha.matchAll(/\d+(?:[.,]\d+)*/g)) {
    if (!new RegExp(`(?<![\\d]|\\d[.,])${reEsc(n)}(?!\\d|[.,]\\d)`).test(fonte)) erros.push(`${dono}: o número ${n} não está na fonte (${linha})`);
  }
  return linha;
}
// Quem assina a linha tem de ser o site que foi lido, e não quem o site cita.
const QUEM_ASSINA = { 'gamespress.com': /editora/, 'howtomarketagame.com': /How To Market A Game|HTMAG/, 'steampageanalyzer.com': /Steam Page Analyzer|Steam Niche Index/, 'newsletter.gamediscover.co': /GameDiscoverCo/, 'daily.dev': /daily\.dev/, 'gamedevreports.substack.com': /GameDev Reports/, 'appmagic.rocks': /AppMagic/, 'store.steampowered.com': /^Steam$/, 'gamesradar.com': /GamesRadar/ };
/** "How To Market A Game, jul/2026": quem disse, com o mês da própria fonte. */
const assina = (quem) => quem.map(([nome, c]) => { const f = no(c), h = host(f?.url || '').replace(/^app\./, '');
  if (!/^(Leitura nossa|Estimativa)/.test(nome) && !(QUEM_ASSINA[h] || /(?!)/).test(nome)) erros.push(`a linha assina "${nome}", e a fonte lida é ${h} (${c})`);
  return `${nome}, ${mes(f.data)}`; }).join('; ');

// ---------- fontes: o rótulo sai do endereço, para nunca dizer um site e abrir outro ----------
const vizinhoPorId = (id) => D.concorrentes.jogos.find((j) => j.appid === id);
const analogoPorId = (id) => D.analogos.jogos.find((j) => j.appid === id);
const nomeDaObra = (o) => o.replace(/\s*[:(].*$/, '');
const NOME = new Map([...D.arte.referencias.map((r) => [+/\/app\/(\d+)/.exec(r.pagina_url)?.[1], nomeDaObra(r.obra)]), ...D.mercado.mecanicas.flatMap((m) => m.exemplos.map((e) => [e.appid, e.jogo])), ...D.concorrentes.jogos.map((j) => [j.appid, j.nome]), ...D.analogos.jogos.map((j) => [j.appid, j.nome]), ...T.FORA_DO_MAPA.map((j) => [j.appid, j.nome])]);
const SITES = { 'howtomarketagame.com': 'How To Market A Game', 'steampageanalyzer.com': 'Steam Page Analyzer', 'newsletter.gamediscover.co': 'GameDiscoverCo', 'pcgamer.com': 'PC Gamer', 'gamesradar.com': 'GamesRadar', 'gamedeveloper.com': 'Game Developer', 'salon.com': 'Salon', 'escapistmagazine.com': 'The Escapist', 'nichegamer.com': 'Niche Gamer', 'vice.com': 'Vice', 'engadget.com': 'Engadget', 'windowscentral.com': 'Windows Central', 'doi.org': 'Artigo científico', 'dl.digra.org': 'Artigo da DiGRA', 'tynansylvester.com': 'Tynan Sylvester', 'eremitegames.com': 'Eremite Games', 'wildermyth.itch.io': 'Wildermyth no itch.io', 'turnbasedlovers.com': 'Turn Based Lovers', 'gamedevreports.substack.com': 'GameDev Reports', 'fullcleared.com': 'FullCleared', 'stardewvalleywiki.com': 'Wiki do Stardew Valley', 'pikminwiki.com': 'Pikipedia, a wiki do Pikmin', 'dwarffortresswiki.org': 'Wiki do Dwarf Fortress', 'rimworldwiki.com': 'Wiki do RimWorld' };
const WIKI = { dungeonkeeper: 'Dungeon Keeper', oxygennotincluded: 'Oxygen Not Included', sims: 'The Sims', 'the-wandering-village': 'The Wandering Village', kingdomthegame: 'Kingdom', dontstarve: "Don't Starve", 'cult-of-the-lamb': 'Cult of the Lamb', 'rogue-legacy-2': 'Rogue Legacy 2' };
const site = (u) => { const h = host(u); return SITES[h] || (/\.fandom\.com$|\.wiki\.gg$|\.paradoxwikis\.com$/.test(h) ? `Wiki ${WIKI[h.split('.')[0]] || maiuscula(h.split('.')[0].replace(/-/g, ' '))}` : /wikipedia\.org$/.test(h) ? 'Wikipédia' : /wikimedia\.org$/.test(h) ? 'Wikimedia Commons' : h); };
const pagina = (u) => { try { return decodeURIComponent(new URL(u).pathname.split('/').filter(Boolean).pop() || '').replace(/_/g, ' '); } catch { return ''; } };
function rotulo(f, sobre) {
  if (f.titulo) return f.titulo;
  // página de demo ou de continuação tem número próprio: leva o nome do jogo que a citou e o que foi lido nela
  const u = f.url, app = /(?:\/app\/|gameid=)(\d+)/.exec(u), jogo = (app && (NOME.get(+app[1]) || (sobre && f.dado && `${sobre}, ${f.dado}`))) || '';
  if (app && !jogo) erros.push(`fonte de jogo sem nome: ${u}`);
  if (/^https:\/\/store\.steampowered\.com\/app\//.test(u)) return `Loja da Steam: ${jogo}`;
  if (/steamcommunity\.com\/app\/\d+\/(\w+)/.test(u)) return `${/reviews/.test(u) ? 'Críticas' : 'Fórum'} na Steam: ${jogo}`;
  if (/^https:\/\/api\.steampowered\.com/.test(u)) return `Conquistas na Steam: ${jogo}`;
  if (/^https:\/\/raijin\.gg/.test(u)) return `Raijin: ${jogo}`;
  const wiki = /wikipedia\.org|fandom\.com|wiki\.gg|wiki\.com|wiki\.org/.test(u) ? pagina(u) : '', assunto = f.diz?.replace(/\.$/, '') || [sobre, f.para || f.dado].filter(Boolean).join(', ');
  return `${site(u)}: ${[wiki, assunto].filter(Boolean).join('; ')}`;
}
const fontes = (lista, sobre) => (lista || []).map((f) => (typeof f === 'string' ? [rotulo({ url: f }, sobre), f, `lida até ${LIDO}`] : [rotulo(f, sobre), f.url, data(f.data)]));
const daLoja = (id) => [`Loja da Steam: ${NOME.get(id)}`, loja(id), LIDO];
/** Fontes do nó mais próximo que as tem, subindo pelo caminho. */
const fontesDe = (caminhos) => [].concat(caminhos).flatMap((c) => {
  if (c === 'jogo') return [DOC_FONTE];
  if (c.startsWith('concorrentes.')) return [vizinhoPorId(5105420), vizinhoPorId(4447620)].flatMap((j) => fontes(j.fontes, j.nome));
  for (let p = c.split('.'); p.length > 1; p.pop()) { const v = no(p.join('.')); if (v?.fontes) return fontes(v.fontes, v.tema ? minuscula(v.tema) : v.nome || ''); }
  return [];
});
/** Nível de confiança: o mais baixo entre os lugares citados que têm um no JSON. Sem nenhum, a tela diz que não há. */
const NIVEIS = ['baixa', 'media', 'alta']; // 'média' e 'media' convivem nos JSONs
const conf = (lugares) => { const l = [].concat(lugares).filter((c) => c !== 'jogo').flatMap((c) => { if (typeof c !== 'string') return c.confianca ? [c.confianca] : [];
  for (let p = c.split('.'); p.length > 1; p.pop()) { const v = no(p.join('.')); if (v?.confianca) return [v.confianca]; } return []; }).map((c) => NIVEIS.indexOf(semAcento(c)));
  if (l.includes(-1)) erros.push(`nível de confiança desconhecido em ${lugares}`); return NIVEIS[Math.min(...l)]; };
const unicas = (l) => [...new Map(l.map((f) => [f[1], f])).values()];

// ---------- contagem de avaliação: uma só por jogo ----------
// A loja da Steam (analogos) conta quem comprou nela. O Raijin e a lista de vizinhos somam todas as origens e dão
// mais. No quadro vale a da loja; a outra vai em uma nota no cartão, com o nome de quem contou.
const DA_LOJA = new Map(D.analogos.jogos.map((j) => [j.appid, [j.avaliacoes, j.pct_positivas]]));
const OUTRA = new Map(); // appid -> [total, %] de quem conta diferente
for (const j of [...D.mercado.mecanicas.flatMap((m) => m.exemplos), ...D.concorrentes.jogos]) {
  if (!j.avaliacoes) continue;
  const v = [j.avaliacoes, j.pct_positivas], antes = OUTRA.get(j.appid), da = DA_LOJA.get(j.appid);
  if (antes && antes[0] !== v[0]) erros.push(`${NOME.get(j.appid)} tem dois totais fora da loja: ${antes[0]} e ${v[0]}`);
  if (!da || da[0] !== v[0]) OUTRA.set(j.appid, v);
}
const total = (appid, n, p) => DA_LOJA.get(appid) || [n, p];
const notaDaConta = (id) => (DA_LOJA.has(id) && OUTRA.has(id) ? `Avaliações pela loja da Steam. O Raijin soma todas as origens e dá mais: ${milhar(OUTRA.get(id)[0])}.` : undefined);

// ---------- peças: tudo que se abre com um clique ----------
// t título, l a lição, b os blocos (até quatro), passos uma lista em ordem, d linhas de número, f as fontes.
const pecas = {};
const noJogo = (s) => s.replace(/(?<![a-zà-ú])(teimoso|enrolão|fujão)(?![a-zà-ú])/gi, (v) => { const n = T.NOMES_NO_JOGO[v.toLowerCase()]; return v[0] === v[0].toUpperCase() ? maiuscula(n) : n; });
const peca = (id, p) => {
  if (pecas[id]) erros.push(`peça repetida: ${id}`);
  const b = (p.b || []).filter(([, t]) => t).map(([r, t]) => [r, noJogo(t)]), rs = b.map(([r]) => r), n = palavras([p.l, ...b.map((x) => x[1]), ...(p.passos || []).flat(), ...(p.fala || [])].join(' '));
  if (new Set(rs).size !== rs.length) erros.push(`${id}: título de bloco repetido no cartão (${rs.join(', ')})`);
  if (b.length > 4) erros.push(`${id}: ${b.length} blocos, e o cartão tem até quatro`);
  if (n > 90) erros.push(`${id}: o cartão tem ${n} palavras, e o teto é 90`);
  pecas[id] = { ...p, b: b.length ? b : undefined, f: unicas(p.f || []) };
  return id;
};
/** Os quatro blocos de uma lição, sempre na mesma ordem. */
const blocos = (x) => [['Prova', [x.prova, x.provaLonga].filter(Boolean).join(' ')], ['Levamos', x.levamos], ['Evitamos', x.evitamos]];
const textoTodo = (x) => [x.n, x.t, x.mesa, x.licao, x.prova, x.provaLonga, x.levamos, x.evitamos].filter(Boolean).join(' ');
/** Uma lição de textos.mjs: confere os números, assina e junta as fontes; a que assina a linha vem primeiro. */
const licao = (x, s, mais = {}) => { confere(textoTodo(x), x.de, x.id);
  return peca(x.id, { s, t: x.titulo, n: x.n, l: x.licao || x.t, m: x.mesa, q: x.quem && assina(x.quem), b: blocos(x), c: conf(x.de),
    f: [...(x.quem || []).flatMap(([, c]) => fontes([no(c)])), ...fontesDe(x.de), ...(x.fonte ? [daLoja(x.fonte)] : [])], ...mais }); };

// Veredito e a aposta
const veredito = { fatos: T.VEREDITO.fatos.map((x) => licao(x, 'veredito')), entra: T.APOSTA.entra, fora: T.APOSTA.fora, risco: licao(T.APOSTA.risco, 'veredito'),
  trio: T.APOSTA.trio.map((x) => ({ prova: x.prova, id: licao(x, 'veredito', { foto: x.foto, alt: [x.alt], leg: 'Modelo do nosso jogo' }) })) };
if (veredito.fatos.length !== 4) erros.push('o veredito pede quatro fatos');

// Mercado: pequeno também paga
const Q = T.PEQUENO, emMil = (n) => { const v = n / 1000; return `${decimal(v % 1 ? v.toFixed(1) : v)} mil`; }, gente = (n) => `${n} ${n > 1 ? 'pessoas' : 'pessoa'}`;
const lido = (s) => { const n = parseFloat(s.replace(/\./g, '').replace(',', '.')); return /mil/.test(s) ? n * 1000 : n; };
const equipe = (x) => { const txt = textoDe(no(x.de)), prazo = x.prazo || `${x.meses} meses`;
  if (!txt.includes(`${x.gente} pessoa`) || !txt.includes(prazo.replace(/ e pouco$/, '')) || !txt.includes(x.jogo)) erros.push(`${x.jogo}: equipe, prazo ou nome não batem com ${x.de}`);
  if (lido(x.vendeu.replace(/^US\$ /, '').match(/^[\d.,]+( mil)?/)[0]) !== x.total) erros.push(`${x.jogo}: total ${x.total} difere de "${x.vendeu}"`);
  confere(`${x.vendeu} ${prazo}`, x.de, x.jogo); };
const pequenos = Q.jogos.map((x) => { equipe(x);
  const n = x.total / (x.gente * x.meses), por = `${x.aberto ? 'até ' : ''}${emMil(Math.round(n / 100) * 100)}`;
  return { gente: x.gente, meses: x.meses, prazo: x.prazo, n, por, vendeu: x.vendeu, id: peca(x.id, { s: 'mercado', u: 'cópias por pessoa e mês', t: x.jogo, g: maiuscula(x.faz), l: `${gente(x.gente)}, ${x.prazo}: ${x.vendeu}.`, q: assina(x.quem), c: conf(x.de),
    b: [['A nossa conta', `${x.vendeu.replace(/ cópias.*/, '')} divididos por ${gente(x.gente)} e ${x.meses} meses: ${por} cópias por pessoa e mês. Não desconta taxa de loja nem gasto.`]], f: [...x.quem.flatMap(([, c]) => fontes([no(c)])), ...fontesDe(x.de)] }) };
}).sort((a, b) => b.n - a.n);
{ const t = Q.nosso.de.map((c) => textoDe(no(c))).join(' '); if (!t.includes('um ano') || !t.includes('1 pessoa')) erros.push('o teto de 1 pessoa e um ano saiu da pesquisa'); }
const pequeno = { jogos: pequenos, contra: Q.contra.map((x) => licao(x, 'mercado')),
  nosso: { gente: Q.nosso.gente, meses: Q.nosso.meses, prazo: Q.nosso.prazo, id: peca(Q.nosso.id, { s: 'mercado', t: Q.nosso.jogo, g: maiuscula(Q.nosso.faz), l: Q.nosso.licao, b: [['Levamos', Q.nosso.levamos]], f: [DOC_FONTE, ...fontesDe(Q.nosso.de)], nosso: 1 }) },
  dolares: Q.dolares.map((x) => { if (x.total) equipe(x); else confere(x.v, x.de, x.jogo);
    if (!textoDe(no(x.de)).includes(x.jogo)) erros.push(`${x.jogo} não está em ${x.de}`);
    const v = x.total ? x.total / 1e6 : lido(x.v), valor = x.total ? `US$ ${milhar(x.total)}` : `US$ ${x.v} milhões`, viz = vizinhoPorId(3133060);
    return { v, valor, foto: !!x.total, id: peca(x.id, { s: 'mercado', u: 'faturamento bruto', t: x.jogo, g: maiuscula(x.faz), l: x.total ? `${gente(x.gente)}, ${x.meses} meses de trabalho: ${x.vendeu}.` : `Passou de ${valor}.`, q: assina(x.quem), c: conf(x.de), ...(x.total ? { i: menor(viz.imagem_jogo), I: viz.imagem_jogo, a: `Cena de ${x.jogo}` } : {}),
      b: [['O que falta', x.total ? 'É venda bruta, sem taxa de loja nem gasto, e parte veio de pacotes e da oferta do dia.' : `Faturamento bruto, por estimativa de fora. A fonte não diz equipe nem prazo de ${x.jogo}.`]], f: [...x.quem.flatMap(([, c]) => fontes([no(c)])), ...fontesDe(x.de)] }) }; }) };
if (!/pacote do Gnomes|oferta do dia/.test(no('mercado.lancamento.11').dado)) erros.push('mercado.lancamento.11 não fala mais do pacote e da oferta do dia do Gnomes');
pecas['peq-gnomes'].f.push(...fontes(no('mercado.lancamento.11').fontes.slice(1, 2)).filter(([, u]) => !pecas['peq-gnomes'].f.some((f) => f[1] === u)));

// Mercado: as duas réguas
if (T.GENEROS.length !== D.mercado.generos.length) erros.push('textos.GENEROS não acompanha mercado.generos');
const generos = D.mercado.generos.map((g, i) => { const x = T.GENEROS[i]; if (!x) return null;
  if (x.dura) confere(x.dura, [g, D.mercado.avisos[0]], `${x.curto}, régua dura`);
  if (x.dinheiro) confere(x.dinheiro, { t: g.receita_tipica }, `${x.curto}, em dólar`);
  confere([x.licao, x.levamos, x.evitamos].join(' '), g, x.curto);
  const p = pct(g.pct_mil_avaliacoes), larga = x.contagem || x.so ? null : g.pct_mil_avaliacoes, dura = x.so ? g.pct_mil_avaliacoes : x.dura ? lido(x.dura) : null;
  const prova = x.so ? `${p} passam de mil avaliações na régua dura. A larga não mediu este gênero.` : x.contagem ? `${p} passam de mil avaliações, em contagem nossa.` : `${p} passam de mil avaliações na régua larga${x.dura ? `, e ${x.dura}% na dura` : ''}.`;
  return { nosso: x.nosso, larga, dura, conta: x.contagem ? g.pct_mil_avaliacoes : undefined, dinheiro: x.dinheiro, nota: x.nota, id: peca(`genero-${i}`, { s: 'mercado', u: 'de cada 100 lançados, quantos passam de mil avaliações', t: x.curto, l: x.licao, b: blocos({ ...x, prova }), c: conf(g),
    d: [['Lançados por ano', g.jogos_ano], ...(x.dinheiro ? [['Faturamento bruto', `US$ ${x.dinheiro}, estimativa de quem passa de 100 avaliações`]] : [])], f: fontes(g.fontes) }) }; }).filter(Boolean);
const M = T.MERCADO;
M.faixas.forEach(([, a, c]) => { confere(a, 'mercado.generos.1.preco_tipico', 'faixa do aconchegante'); confere(c, 'mercado.generos.0.preco_tipico', 'faixa da colônia'); });
confere('4,2', 'mercado.generos.1.leitura', 'média da Steam');
if (!D.mercado.generos[0].preco_tipico.includes('menos de 5% até US$ 15')) erros.push('a faixa de colônia até US$ 15 mudou');
const LARGA_DE = (g) => g.larga ?? g.conta ?? -1;
const mercado = { media: 4.2, reguas: M.reguas.map((r) => ({ nome: r.nome, q: assina(r.quem) })), dinheiro: { nome: M.dinheiro.t, q: assina(M.dinheiro.quem) },
  // Cada bloco cai do maior para o menor. Quem só a régua dura mediu fecha o primeiro.
  duas: generos.filter((g) => g.dura != null).sort((a, b) => LARGA_DE(b) - LARGA_DE(a)), uma: generos.filter((g) => g.dura == null).sort((a, b) => LARGA_DE(b) - LARGA_DE(a)),
  comparar: licao(M.comparar, 'mercado'), morador: licao(M.morador, 'mercado', { i: menor(analogoPorId(M.morador.img).imagens[0]), I: analogoPorId(M.morador.img).imagens[0], a: `Cena de ${NOME.get(M.morador.img)}` }),
  faixas: M.faixas.map(([r, a, c]) => ({ r, av: lido(a), cv: lido(c) })), faixaNossa: M.faixaNossa, preco: licao(M.preco, 'mercado') };

// Mercado: como se vende
const vender = { capa: licao(T.VENDER.capa, 'mercado'), licoes: T.VENDER.licoes.map((x) => licao(x, 'mercado')), nome: licao(T.VENDER.nome, 'mercado') };

// Mecânicas. Capturas dos jogos que não estão nos outros JSONs: lidas na API da loja em 24/12/2026.
const LOJA = 'https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/';
const CAPTURAS = {
  2753900: 'bcc1b6c146b2420210e72118fc33074db1e6bafd/ss_bcc1b6c146b2420210e72118fc33074db1e6bafd.jpg',
  3948120: '5b152c24f21ad7f8d19f4ceb28dc810793825e51/ss_5b152c24f21ad7f8d19f4ceb28dc810793825e51.jpg', // o bilhete meio raspado
  435400: 'ss_5cda037d48f0603bfc1268b1090d8a0f0f1780b3.jpg',
  2060160: 'cbc6d11bbfc223effb9025e4ecdcc55317f0d9d5/ss_cbc6d11bbfc223effb9025e4ecdcc55317f0d9d5.jpg',
  686060: 'b76bf94de0b466797f9455a6da347507020a9966/ss_b76bf94de0b466797f9455a6da347507020a9966.jpg',
  4421010: '03bff9601fc4f1796f799317b010f19170b1397d/ss_03bff9601fc4f1796f799317b010f19170b1397d.jpg',
};
const captura = (appid, cena = 0) => (CAPTURAS[appid] ? `${LOJA}${appid}/${CAPTURAS[appid]}` : analogoPorId(appid)?.imagens[cena] || vizinhoPorId(appid)?.imagem_jogo);
const mecanicas = T.GRUPOS_MECANICA.map((g) => ({ nome: g.nome, ids: [] }));
D.mercado.mecanicas.forEach((m, i, l) => {
  const x = T.MECANICAS[i], jogo = m.exemplos.find((e) => e.appid === x.img), foto = captura(x.img, x.cena), custo = m.custo === 'medio' ? 'médio' : m.custo;
  if (!jogo || !foto) erros.push(`mecânica ${i}: sem jogo ou sem foto`);
  if (i && m.encaixe > l[i - 1].encaixe) erros.push('mercado.mecanicas saiu da ordem de encaixe');
  confere([x.t, x.n, x.levamos, x.evitamos].join(' '), [m, ...(x.de || [])], x.titulo);
  mecanicas[T.GRUPOS_MECANICA.findIndex((g) => m.encaixe >= g.de)].ids.push(peca(`mec-${i}`, { s: 'mecanicas', t: x.titulo, g: jogo.jogo, l: x.t, v: x.n, k: `encaixe ${m.encaixe}, custo ${custo}`, i: menor(foto), I: foto, a: `Cena de ${jogo.jogo}`,
    b: blocos({ ...x, prova: x.n }), d: [['Encaixe, nota nossa', `${m.encaixe} de 10`], ['Custo de fazer', custo]], c: conf(m), f: [...fontes(m.fontes), ...fontes(m.exemplos.map((e) => ({ url: e.fonte, data: e.lido_em })))] }));
});
const nMecanicas = D.mercado.mecanicas.length;

// ---------- vizinhos ----------
const antecipado = (j) => /antecipado/.test(`${j.data} ${j.situacao}`), diaDe = (j) => /^\d{4}-\d{2}-\d{2}/.exec(j.data)?.[0];
const lancaDe = (j) => { const d = diaDe(j) || /^\d{4}/.exec(j.data)?.[0]; return [!d ? 'sem data' : d.length === 4 ? `${d}, sem dia` : data(d), /prevista/.test(j.data) && d.length > 4 && 'previsto', antecipado(j) && 'acesso antecipado'].filter(Boolean).join(', '); };
const demoDe = (j) => { const m = /demo(?: grátis desde (\S+))?/.exec(j.situacao); return !m ? '' : m[1] ? `desde ${data(m[1])}` : 'sim'; };
const listaVizinhos = [...D.concorrentes.jogos].sort((a, b) => b.sobreposicao - a.sobreposicao), PONTO = D.concorrentes.mapa.pontos, VISTO = T.MAPA.visto;
const curto = (j) => T.MAPA.nomes[j.appid] || j.nome.replace(/\s+[-:].*$|:.*$/, '');
const mapa = listaVizinhos.map((j) => {
  const p = PONTO.find((q) => q.nome === j.nome), [n, pp] = total(j.appid, j.avaliacoes, j.pct_positivas), preco = j.preco_cheio_brl ? real(j.preco_cheio_brl) : '';
  if (!p) erros.push(`sem ponto no mapa: ${j.nome}`);
  const dados = { nota: j.sobreposicao, demo: demoDe(j), lanca: lancaDe(j), aval: n ? `${milhar(n)}, ${pp}% positivas` : '', preco };
  return { ...dados, x: p.x, y: VISTO.y[j.appid] ?? p.y, nome: curto(j), id: peca(`viz-${j.appid}`, { s: 'vizinhos', t: j.nome, l: j.pitch, i: j.imagem, I: j.imagem_jogo, a: `Capa de ${j.nome}`, c: conf(j), nota: notaDaConta(j.appid),
    b: [['Faz bem', j.faz_bem], ['Deixa aberto', j.deixa_aberto]], f: fontes(j.fontes, j.nome),
    d: [['Parecido conosco', `nota ${j.sobreposicao}, dada por nós, de 1 a ${listaVizinhos[0].sobreposicao}`], ...(dados.demo ? [['Demo', dados.demo]] : []), ['Lançamento', dados.lanca], ['Avaliações', dados.aval || 'ainda não tem'], ['Preço cheio', preco || 'ainda não tem'], ['Lido em', data(j.fontes[0].data)]] }) };
});
const noQuadrante = mapa.filter((m) => m.x > 0 && m.y > 0);
if (noQuadrante.length !== 1 || noQuadrante[0].id !== 'viz-5105420') erros.push(`o nosso canto do mapa mudou: ${noQuadrante.map((m) => m.nome).join(', ')}. Reveja o título e a linha do Hearthfelt`);
const fora = T.FORA_DO_MAPA.map((j) => {
  confere(`${j.quando} ${j.t}`, 'mecanicas.diferenciais.2', j.nome);
  if (!no('mecanicas.diferenciais.2').risco.includes(j.nome)) erros.push(`${j.nome} não está em diferenciais.2`);
  return { quando: j.quando, id: peca(j.id, { s: 'vizinhos', t: j.nome, l: j.t, b: [['Deixa aberto', j.aberto]], d: [['Lançamento', j.quando], ['No mapa', 'sem posição: não foi avaliado']], f: [daLoja(j.appid)] }) };
});
// A fita de datas: cada jogo no seu dia; o nome desce até caber, para um não tapar o outro.
const DIA = (d) => Date.parse(`${d}T00:00:00Z`) / 864e5, FITA = { h: 380, passo: 25, de: DIA(T.FITA.de), ate: DIA(T.FITA.ate) };
const naFita = (d) => Math.round(((DIA(d) - FITA.de) / (FITA.ate - FITA.de)) * FITA.h), diaMes = (d) => data(d).slice(0, 5);
const marcos = [...listaVizinhos.filter((j) => diaDe(j) && DIA(diaDe(j)) >= FITA.de).map((j) => ({ id: `viz-${j.appid}`, nome: curto(j), d: diaDe(j) })), { hoje: true, nome: 'hoje', d: '2026-12-24' }]
  .sort((a, b) => a.d.localeCompare(b.d)).map((m) => ({ ...m, quando: diaMes(m.d), y: naFita(m.d) }));
marcos.reduce((antes, m) => (m.ly = Math.max(m.y, antes + FITA.passo)), -Infinity);
if (marcos.some((m) => m.y > FITA.h)) erros.push('há jogo com data depois do fim da fita: mude textos.FITA');
const fita = { h: FITA.h, marcos, semDia: listaVizinhos.filter((j) => /^2027 /.test(j.data)).map((j) => ({ id: `viz-${j.appid}`, nome: curto(j) })),
  meses: Array.from({ length: 6 }, (_, i) => { const m = (10 + i) % 12, a = 2026 + (i > 1); return { nome: MESES[m], ano: m === 10 || m === 0 ? a : '', y: naFita(`${a}-${String(m + 1).padStart(2, '0')}-01`) }; }) };

/** Largura de cada letra em Alegreya Sans de 17 px, medida no navegador e arredondada a meio pixel. */
const LETRAS = [[3, "'"], [4, ' il:.,'], [5, 'jI!f-'], [5.5, 'rtJ'], [6.5, '1cs'], [7, 'vzL357'], [7.5, 'xyF2'], [8, 'aekES4689'], [8.5, 'bgopquT'], [9, 'dhnBCPYZ0'], [10, 'KRVAGX'], [11, 'UDOQ'], [11.5, 'wHN'], [13.5, 'mM'], [15, 'W']];
const largura = (s) => ([...s].reduce((w, c) => w + (LETRAS.find(([, l]) => l.includes(c))?.[0] ?? 9), 0) * 18) / 17;
/** Assenta capas e nomes no mapa: cada um perto do seu ponto, sem cobrir ninguém e sem encostar nos eixos.
 *  Cada nome tem uma lista de lugares possíveis, já com o custo do que não muda (tamanho do fio, alfinete dos
 *  outros). A busca escolhe a combinação. A semente é fixa: o mesmo dado dá o mesmo desenho. */
function assenta(itens, W, H, EIXO, presos) {
  let semente = 9; const acaso = (n) => Math.floor((semente = (semente * 48271) % 2147483647) / 2147483647 * n);
  const caixa = (x, y, w, h) => [x - w / 2, y - h / 2, x + w / 2, y + h / 2], bate = (a, b, f) => a[0] - f < b[2] && a[2] + f > b[0] && a[1] - f < b[3] && a[3] + f > b[1];
  // o fio passa por cima da caixa? (Liang e Barsky)
  const corta = (a, b, c, d, r) => { let de = 0, ate = 1; for (const [p, q] of [[a - c, a - r[0]], [c - a, r[2] - a], [b - d, b - r[1]], [d - b, r[3] - b]]) { if (!p) { if (q < 0) return false; } else if (p < 0) de = Math.max(de, q / p); else ate = Math.min(ate, q / p); } return de < ate; };
  const lado = (a, b, p, q, x, y) => (p - a) * (y - b) - (q - b) * (x - a);
  const cruza = (n, a, m, b) => lado(n.ax, n.ay, a.x, a.y, m.ax, m.ay) * lado(n.ax, n.ay, a.x, a.y, b.x, b.y) < 0 && lado(m.ax, m.ay, b.x, b.y, n.ax, n.ay) * lado(m.ax, m.ay, b.x, b.y, a.x, a.y) < 0;
  const alcance = (n) => (n.capa ? 90 : 64), todos = itens.map((_, i) => i);
  const aoAlcance = itens.map((n, i) => todos.filter((j) => { const m = itens[j], a = alcance(n) + alcance(m); return j !== i && Math.abs(n.ax - m.ax) < (n.w + m.w) / 2 + a && Math.abs(n.ay - m.ay) < (n.h + m.h) / 2 + a; }));
  const lugares = itens.map((n) => {
    const l = [], passo = n.capa ? 9 : 6, ALCANCE = alcance(n);
    for (let cy = n.ay - n.h / 2 - ALCANCE; cy <= n.ay + n.h / 2 + ALCANCE; cy += passo) for (let cx = n.ax - n.w / 2 - ALCANCE; cx <= n.ax + n.w / 2 + ALCANCE; cx += passo) {
      const r = caixa(cx, cy, n.w, n.h);
      if (r[0] < 2 || r[1] < 2 || r[2] > W - 2 || r[3] > H - 2 || presos.some((p) => bate(r, caixa(p.x, p.y, p.w, p.h), 4))) continue;
      // ninguém atravessa eixo, e ninguém troca de canto
      if ((cx - W / 2) * (n.ax - W / 2) < 0 || (cy - EIXO) * (n.ay - EIXO) < 0 || (r[0] < W / 2 + 5 && r[2] > W / 2 - 5) || (r[1] < EIXO + 5 && r[3] > EIXO - 5)) continue;
      const x = Math.max(r[0], Math.min(r[2], n.ax)), y = Math.max(r[1], Math.min(r[3], n.ay)), f = Math.hypot(x - n.ax, y - n.ay);
      if (n.capa ? n.ax > r[0] + 4 && n.ax < r[2] - 4 && n.ay > r[1] + 4 && n.ay < r[3] - 4 : f < 9) continue; // o alfinete fica na beira da capa, e nunca em cima de um nome
      let c = f * 2 + (f / 14) ** 3 + Math.hypot(cx - n.ax, cy - n.ay) * 0.1; // fio comprido custa cada vez mais
      for (const m of itens) if (m !== n) { const alfinete = caixa(m.ax, m.ay, 15, 15); if (bate(r, alfinete, 1)) c += 1400; else if (corta(n.ax, n.ay, x, y, alfinete)) c += 500; }
      l.push({ r, x, y, c });
    }
    if (!l.length) erros.push(`no mapa não sobrou lugar para ${n.nome}`);
    return l.sort((a, b) => a.c - b.c);
  });
  if (lugares.some((l) => !l.length)) return itens;
  const par = (n, a, m, b) => (bate(a.r, b.r, 5) ? 3000 : 0) + (corta(n.ax, n.ay, a.x, a.y, b.r) ? 500 : 0) + (corta(m.ax, m.ay, b.x, b.y, a.r) ? 500 : 0) + (cruza(n, a, m, b) ? 400 : 0);
  const custo = (i, a, e, teto) => { let c = a.c; for (const j of aoAlcance[i]) { if (c >= teto) break; c += par(itens[i], a, itens[j], e[j]); } return c; };
  const desce = (e, quais) => { // cada um vai para o melhor lugar que tem, até ninguém querer se mexer
    for (let mudou = true, k = 0; mudou && k < 8; k++) { mudou = false; for (const i of quais) { let melhor = custo(i, e[i], e, Infinity); for (const a of lugares[i]) { if (a.c >= melhor) break; const c = custo(i, a, e, melhor); if (c < melhor) { melhor = c; e[i] = a; mudou = true; } } } }
    return itens.reduce((s, n, i) => s + e[i].c + aoAlcance[i].reduce((t, j) => (j > i ? t + par(n, e[i], itens[j], e[j]) : t), 0), 0);
  };
  const vizinhanca = itens.map((c) => todos.toSorted((a, b) => Math.hypot(itens[a].ax - c.ax, itens[a].ay - c.ay) - Math.hypot(itens[b].ax - c.ax, itens[b].ay - c.ay)).slice(0, 9));
  const cortes = (e) => itens.flatMap((n, i) => itens.filter((_, j) => j !== i && corta(n.ax, n.ay, e[i].x, e[i].y, e[j].r)).map((m) => `o fio de ${n.nome} passa por cima de ${m.nome}`));
  let fica = null, menorCusto = Infinity;
  // a busca às vezes para num beco: tenta de novo, com outro sorteio, enquanto um fio cortar um nome
  for (let vez = 0; vez < 8 && (!fica || cortes(fica).length); vez++) {
    let aqui = lugares.map((l) => l[0]), custoAqui = desce(aqui, todos);
    // empurra três vizinhos para longe e deixa a redondeza assentar de novo; no começo aceita piorar um pouco
    for (let k = 0, VEZES = 1200; k < VEZES; k++) {
      const e = [...aqui], perto = vizinhanca[acaso(itens.length)];
      for (let q = 0; q < 3; q++) { const i = perto[acaso(perto.length)]; e[i] = lugares[i][acaso(Math.min(500, lugares[i].length))]; }
      const c = desce(e, perto); if (c < custoAqui + 200 * (1 - k / VEZES)) { aqui = e; custoAqui = c; } if (c < menorCusto) { menorCusto = c; fica = e; }
    }
  }
  itens.forEach((n, i) => { const a = fica[i]; n.x = (a.r[0] + a.r[2]) / 2; n.y = (a.r[1] + a.r[3]) / 2; });
  for (const t of cortes(fica)) console.warn(`mapa: ${t}`);
  itens.forEach((n, i) => itens.forEach((m, j) => {
    if (j > i && bate(fica[i].r, fica[j].r, 0)) erros.push(`no mapa, ${n.nome} cobre ${m.nome}`);
    if (j !== i && bate(fica[i].r, caixa(m.ax, m.ay, 8, 8), 0)) erros.push(`no mapa, ${n.nome} cobre o alfinete de ${m.nome}`);
  }));
  return itens;
}
// A metade de baixo é mais alta que a de cima: é onde estão quase todos. O cartão do mapa diz isso.
const MAPA = { w: 820, h: 500, margem: 26, eixo: 180 }, NOSSO = D.concorrentes.mapa.nosso;
const px = (x) => Math.round(MAPA.margem + ((x + 1) / 2) * (MAPA.w - 2 * MAPA.margem)), py = (y) => Math.round(MAPA.eixo - y * (y >= 0 ? MAPA.eixo - MAPA.margem : MAPA.h - MAPA.margem - MAPA.eixo));
const lugares = assenta(mapa.map((m) => { const app = +m.id.slice(4), capa = T.MAPA.capas.includes(app); return { m, nome: m.nome, capa, ax: px(m.x), ay: py(m.y), w: Math.max(capa ? 110 : 0, Math.ceil(largura(m.nome) * (capa || T.VIZINHOS_AO_LADO.includes(app) ? 1.05 : 1)) + 4), h: capa ? 75 : 22 }; }), MAPA.w, MAPA.h, MAPA.eixo,
  // o nosso ponto e os nomes dos quatro lados também ocupam lugar
  [{ x: px(NOSSO.x) - 8, y: py(NOSSO.y) + 26, w: 160, h: 96 }, { x: MAPA.w / 2, y: 13, w: 124, h: 26 }, { x: MAPA.w / 2, y: MAPA.h - 13, w: 184, h: 26 }, { x: 58, y: MAPA.eixo - 17, w: 116, h: 28 }, { x: MAPA.w - 108, y: MAPA.eixo - 17, w: 216, h: 28 }]);
for (const n of lugares) Object.assign(n.m, { capa: n.capa, ax: n.ax, ay: n.ay, l: Math.round(n.x - n.w / 2), t: Math.round(n.y - n.h / 2), w: n.w, h: n.h });
const vizinhos = { mapa, fora, fita, tamanho: [MAPA.w, MAPA.h], eixo: MAPA.eixo, nosso: [px(NOSSO.x), py(NOSSO.y)], eixoX: D.concorrentes.mapa.eixo_x, eixoY: D.concorrentes.mapa.eixo_y,
  destaque: T.VIZINHOS_AO_LADO.map((a) => ({ id: `viz-${a}`, linha: confere(T.VIZINHOS[a], vizinhoPorId(a), NOME.get(a)) })),
  leitura: peca('mapa', { s: 'vizinhos', t: 'Como lemos o mapa', l: 'As posições são avaliação nossa, com confiança baixa.', nivel: 'Avaliação nossa, confiança baixa', f: fontesDe('concorrentes.mapa'),
    b: [['Da ordem à teimosia', 'O lugar saiu do texto e das etiquetas da loja, sem jogar.'], ['De digital a feito à mão', `Saiu de uma captura da loja de cada jogo, vista em ${VISTO.quando}.`], ['No desenho', 'O alfinete marca o ponto. A capa ou o nome se afasta para não cobrir o vizinho. A metade de baixo está mais alta, porque é lá que quase todos ficam.']] }) };

// ---------- arte ----------
const refs = D.arte.referencias, A = T.ARTE, naArte = [...A.panos.arte.flat(), ...A.panos.gnomos.flat(), ...A.panos.luz.flat(), ...A.par];
if (A.linhas.length !== refs.length || naArte.toSorted((a, b) => a - b).join() !== refs.map((_, i) => i).join()) erros.push(`textos.ARTE não cobre as ${refs.length} referências, cada uma uma vez`);
refs.forEach((r, i) => { const [t, l, nosso, nao] = A.linhas[i]; confere(A.linhas[i].join(' '), [r, D.arte], `referência ${i}`);
  peca(`ref-${i}`, { s: 'arte', t, g: r.obra, o: A.obras[i] || nomeDaObra(r.obra), l, i: menor(r.imagem_url, A.panos.arte[0][0] === i), I: r.imagem_url, a: `${r.titulo}: ${r.obra}`, cr: r.credito, nivel: 'Leitura nossa de uma imagem', b: [['No nosso jogo', nosso], ['Não copiar', nao]],
    f: [[`${site(r.pagina_url).replace('store.steampowered.com', 'Loja da Steam')}: ${r.obra}`, r.pagina_url, `lida até ${LIDO}`]] }); });
const CORES = [['luz', 'sol'], ['sombra', 'sombra'], ['neblina', 'neblina'], ['chão', 'chao'], ['destaque', 'destaque'], ['vaga-lume', 'vaga_lume']], PAL = D.arte.paletas;
if (A.horas.length !== PAL.length) erros.push(`textos.ARTE.horas tem ${A.horas.length} das ${PAL.length} paletas`);
const horas = A.horas.map((h, i) => { const p = PAL[h.paleta], cores = CORES.filter(([, k]) => p[k]).map(([n, k]) => [n, p[k]]);
  if (i && !semAcento(p.momento).startsWith({ 'Manhã': 'manha', 'Serviço': 'tarde', 'Fim de tarde': 'entardecer', Noite: 'noite' }[h.nome])) erros.push(`${h.nome} está com a paleta de ${p.momento}`);
  return { nome: h.nome, t: h.t, foto: h.foto, cores, id: peca(`hora-${i}`, { s: 'arte', t: h.titulo, g: h.nome, foto: h.foto, alt: [`A vila na hora: ${h.nome.toLowerCase()}`], leg: 'O mesmo canto da nossa vila, em cena do jogo', l: h.t, cores, b: [['O clima', frases(p.clima, 2)]], f: fontes(p.fontes), c: conf(p) }) }; });
// Coisa perdida que já virou modelo nosso ganha a foto no cartão.
const FOTO_COISA = { 0: 'bota', 2: 'ponte_regua', 3: 'horta', 7: 'lampiao', 16: 'bola_gude', 21: 'cama_estojo', 23: 'catapulta', 29: 'relogio_bolso', 30: 'mirante' };
// uma casa basta: a medida como a fonte deu fica em "Medida", no cartão
const uma = (n) => Math.round(n * 10) / 10, chute = (o) => semAcento(o.confianca) === 'baixa', cm = (n) => decimal(uma(n)), emGnomos = (n) => `${cm(n)} ${uma(n) >= 2 ? 'gnomos' : 'gnomo'}`;
const objetos = D.arte.objetos.map((o, i) => ({ nome: o.objeto, vira: o.vira, cm: uma(o.maior_lado_cm), gnomos: uma(o.em_gnomos), baixa: chute(o), id: peca(`obj-${i}`, { s: 'arte', u: 'o gnomo tem 15 cm', t: o.objeto, foto: FOTO_COISA[i], alt: [i ? `${o.objeto} na nossa vila` : 'A Bota Velha, a casa-bota da nossa vila'], leg: 'Modelo do nosso jogo', g: `Vira ${minuscula(o.vira)}`, l: `${cm(o.maior_lado_cm)} cm, ${emGnomos(o.em_gnomos)}.`,
  b: [['Na vila', A.detalhes[i] || o.detalhe]], d: [['Medida', o.tamanho_cm.replace(/[\d,]+(?: (?:×|a) [\d,]+)*(?<!,)/g, '$& cm')], ['Em gnomos de 15 cm', cm(o.em_gnomos)], ['Para o gnomo parece ter', `${decimal(o.parece_ter_m)} m`]], f: o.fonte ? fontes([{ url: o.fonte, data: o.data, para: `medida de ${o.objeto.toLowerCase()}` }]) : [], c: conf(o) }) }));
const VIRA = (s) => semAcento(s).toLowerCase();
const regua = A.regua.map(([i, nome, lado, vira]) => { const o = objetos[i], q = VIRA(o.vira); // a função tem de ser a do JSON, ainda que com outra palavra
  if (!VIRA(vira).split(/\s+/).some((p) => p.length > 3 && q.includes(p.slice(0, 5))) && !(i === 7 && q.includes('poste'))) erros.push(`${nome} vira "${vira}" na régua e "${o.vira}" no JSON`);
  return { id: o.id, i, nome, cm: o.cm, t: `${cm(o.cm)} cm${lado ? ` ${lado}` : ''}`, vira }; });
confere('15 21', 'arte.gnomo', 'altura do gnomo');
const par = A.certo, arte = { panos: Object.fromEntries(Object.entries(A.panos).map(([p, l]) => [p, l.map((x) => x.map((i) => `ref-${i}`))])), par: A.par.map((i) => `ref-${i}`), horas, objetos, regua, gnomo: [D.arte.gnomo.altura_cm, D.arte.gnomo.altura_com_gorro_cm],
  certo: { fotos: par.fotos, nao: par.nao, sim: par.sim, id: peca(par.id, { s: 'arte', t: par.titulo, l: par.licao, foto: par.fotos, alt: ['A casa-bota atrás da névoa, lavada', 'A mesma casa-bota, nítida'], leg: 'Duas fotos do nosso jogo', b: [['Levamos', par.levamos], ['Evitamos', par.evitamos]], f: [DOC_FONTE], nosso: 1 }) } };
if (!/neblina só mora\s+atrás da vila/.test(DOC)) erros.push('o documento não diz mais que a neblina só mora atrás da vila');

// ---------- nosso jogo, direto do documento ----------
const trecho = (titulo) => { const i = DOC.indexOf(titulo); if (i < 0) erros.push(`sumiu do documento: ${titulo}`); const r = DOC.slice(i + titulo.length); const f = r.search(/\n#{2,3} /); return f < 0 ? r : r.slice(0, f); };
const limpa = (s) => s.replace(/\*\*|\*/g, '').replace(/\s+/g, ' ').trim();
const tabela = (titulo) => trecho(titulo).split('\n').filter((l) => /^\|/.test(l)).slice(2).map((l) => l.split('|').slice(1, -1).map(limpa));
const lista = (titulo, marca) => trecho(titulo).split(/\n(?=\s*(?:\d+\.|-) )/).map((l) => l.trim()).filter((l) => marca.test(l)).map((l) => limpa(l.replace(marca, '').split(/\n\n/)[0]));
/** "Olhe. Quem parou? ..." vira [título, resto]. */
const parte = (s, sep) => { const i = s.indexOf(sep); return [s.slice(0, i), s.slice(i + sep.length).trim()]; };
const doDoc = (frase) => { if (!limpa(DOC).toLowerCase().includes(frase.toLowerCase().replace(/\.$/, ''))) erros.push(`o documento não diz mais: ${frase}`); return frase; };
/** De onde veio: só par escolhido à mão. undefined não gera bloco; null é ideia nossa. */
const raiz = (r) => (r === undefined ? [] : [['De onde veio', r ? `${r[0]}. ${r[1]}` : 'Ideia nossa, sem jogo de referência.']]);
const raizFontes = (r) => { if (!r) return []; const [quem, linha, onde, qual] = r, v = typeof onde === 'number' ? analogoPorId(onde) : no(onde);
  if (!v || !semAcento(textoDe(v)).toLowerCase().includes(semAcento(quem).toLowerCase())) erros.push(`a origem "${quem}" não aparece em ${onde}`);
  confere(linha, v, `origem ${quem}`);
  return typeof onde === 'number' ? [...fontes(v.fontes, v.nome), daLoja(onde)] : fontes(qual === undefined ? v.fontes : [v.fontes[qual]], minuscula(v.tema || v.ideia?.split(/[:.]/)[0] || ' ').trim()); };

const R = T.RAIZES, J = T.JOGO;
// `nosso` troca o nível de confiança por "decisão nossa": regra do jogo não é achado de pesquisa
const doJogo = (id, p, r) => peca(id, { s: 'jogo', nosso: 1, ...p, b: [...(p.b || []), ...raiz(r)], f: [DOC_FONTE, ...raizFontes(r)] });
const daRaiz = (grupo, nome) => { if (!(nome in R[grupo])) erros.push(`${nome} não tem par em textos.RAIZES.${grupo}: mudou de nome no documento?`); return R[grupo][nome]; };
const FOTOS_MANIA = ['dorminhoco', 'teimoso', 'fingido', 'fujao', 'tagarela', 'caprichoso', 'docontra', 'medroso'];
const manias = tabela('### As oito manias').map(([nome, sinal, truque], i) => { const m = D.mecanicas.manias[i], foto = `mania_${FOTOS_MANIA[i]}`;
  return { foto, sinal, truque, id: doJogo(`mania-${i}`, { t: nome, l: `${sinal}.`, foto, alt: [`Gnomo ${J.poses[i]}`], fala: m.falas, b: [['Truque', `${truque}.`], ['O que rende', m.recompensa]] }, daRaiz('manias', nome)) }; });
if (manias.length !== 8) erros.push(`o documento tem ${manias.length} manias`);
const FOTO_LADRAO = ['ladrao_meia_fina', 'ladrao_meiao', 'ladrao_pe_frio', 'ladrao_chule'];
const ladroes = tabela('## A noite: o Bando da Meia-Noite').map(([nome, faz, espanta], i) => ({ nome, faz, espanta, foto: FOTO_LADRAO[i], id: doJogo(`ladrao-${i}`, { t: nome, l: `${faz}.`, foto: FOTO_LADRAO[i], alt: [`${nome}, ladrão feito de meia, de olhos acesos`], b: [['Como espantar', `${espanta}.`]] }, daRaiz('ladroes', nome)) }));
if (ladroes.length !== 4) erros.push(`o documento tem ${ladroes.length} ladrões`);
const laco = lista('## O laço', /^\d+\.\s*/).map((l, i) => { const [t, r] = parte(l, l.startsWith('Gaste') ? ' ' : '. '); return { t, curto: J.laco[i], r: maiuscula(r) }; });
if (laco.length !== J.laco.length) erros.push('o laço do documento mudou de tamanho');
const segundos = J.dia.reduce((s, d) => s + d[1], 0), DIA_TITULO = `Um dia dura ${Math.floor(segundos / 60)} min ${segundos % 60} s`;
confere(J.dia.map((f) => f[1]).join(' '), 'jogo', 'duração do dia');
doDoc(DIA_TITULO);
const dia = lista('## O dia', /^-\s*/).map((l, i) => { const [t, r] = parte(l, ':'), f = J.dia[i] || []; if (t !== f[0]) erros.push(`fase do dia mudou: ${t}`); return { t, s: f[1], pct: Math.round((f[1] / segundos) * 100), curto: f[2], r: maiuscula(r) }; });
if (dia.reduce((s, f) => s + f.pct, 0) !== 100) erros.push('as quatro partes do dia não somam 100%');

// Os lugares da vila: os cinco do primeiro dia, os que já estão por perto e os que se constrói. São 27 no código e no documento, sem contar o que só enfeita.
const recursos = tabela('## Recursos'), CASA_CHEIA = 'Tranca 10 de cada. Só o que passa disso pode ser roubado.';
doDoc(`O galpão t${CASA_CHEIA.slice(1)}`);
const FOTO_OBRA = { 'Lampião': 'lampiao', Barril: 'barril', 'Cama de estojo': 'cama_estojo', 'Bola de gude': 'bola_gude', 'Caixinha de música': 'caixinha_musica', 'Relógio de bolso': 'relogio_bolso', 'Casa-cogumelo': 'casa_cogumelo', Estilingue: 'estilingue', Sineta: 'sineta', 'Banquinho do velho': 'banquinho_velho', 'Moinho de corda': 'moinho', 'Predinho de caixinhas': 'predinho', 'Cesto na roldana': 'cesto_roldana', 'Catapulta de colher': 'catapulta', 'Mirante de carretel': 'mirante' };
const COPIA = 'Outra lata'; // mais uma lata de cogumelos: é cópia, não lugar novo
const lugar = (i, nome, foto, l, d) => ({ nome, foto, serve: l, quando: 'Já está na vila', id: doJogo(`lugar-${i}`, { t: nome, foto, alt: [nome], l, d }) });
const lugaresDaVila = [...[['Lenheiro', 'lenheiro', 0], ['Lata de cogumelos', 'horta', 1], ['Toca da tralha', 'toca_tralha', 2], ['Galpão', 'galpao', CASA_CHEIA], ['Fogueira', 'fogueira', dia[0].r]].map(([nome, foto, de], i) => { const r = recursos[de];
  if (r && !r[1].includes(nome)) erros.push(`o documento mudou de onde vem: ${r[0]}`);
  return lugar(i, nome, foto, r ? `Dá ${r[0].toLowerCase()}, para ${minuscula(r[2])}.` : de, r ? [['Tempo por peça', /\d+ s/.exec(r[1])[0]]] : undefined); }), ...J.naVila.map(([nome, foto, l], i) => lugar(5 + i, nome, foto, l))];
const obras = tabela('## O que se constrói').filter(([nome]) => nome !== COPIA).flatMap(([nomes, quando, custo, serve]) => nomes.split(', ').map((n) => [maiuscula(n), quando, custo, serve])).map(([nome, quando, custo, serve], i) => ({ nome, serve: `${serve}.`, foto: FOTO_OBRA[nome], quando: /\d/.test(quando) ? `A partir do dia ${quando}` : 'Vem da mata, com o andarilho',
  id: doJogo(`obra-${i}`, { t: nome, l: `${serve}.`, foto: FOTO_OBRA[nome], alt: [nome], d: [['Dia', quando], ['Lenha e tralha', custo]] }, R.escada[nome]) }));
const vila = [...lugaresDaVila, ...obras];
if (vila.length !== 27 || !DOC.includes('27 lugares')) erros.push(`a lista de lugares tem ${vila.length}, e o documento fala em 27`);
for (const o of vila) if (!FOTOS[o.foto]) erros.push(`lugar sem foto: ${o.nome}`);
const obraPor = (n) => obras.find((x) => x.nome === n) || (erros.push(`obra sumiu: ${n}`), {});
const escada = [{ nome: 'Na mão', t: 'Um cutucão por gnomo.', foto: 'jogo_mao', id: doJogo('escada-0', { t: 'Na mão', l: 'Um cutucão por gnomo.', foto: 'jogo_mao', alt: ['A mão gigante pinça uma gnoma pelo gorro, em cima da lata de cogumelos, em cena do jogo'], leg: 'Cena do nosso jogo', b: [['Como é', D.mecanicas.automacao[0].exemplo]] }, R.escada['Na mão']) },
  ...['Sineta', 'Banquinho do velho', 'Moinho de corda'].map((n) => { const o = obraPor(n); return { nome: n, t: o.serve, foto: o.foto, id: o.id }; })];
const minutos = lista('## Os primeiros cinco minutos', /^\d+\.\s*/), CRONO = D.mecanicas.primeiros_5_minutos.map((p) => p.segundo);
if (minutos.length !== 6 || J.passos.length !== 6) erros.push(`o cartão dos cinco minutos diz seis passos, e o documento tem ${minutos.length}`);
for (const s of J.passos) if (s !== null && !CRONO.includes(s)) erros.push(`passo aos ${s} s não está em primeiros_5_minutos`);
const desejos = /São (\d+) desejos/.exec(DOC)?.[1] || (erros.push('o documento não diz mais quantos desejos existem'), '');
const relogio = (s) => (s < 60 ? `${s} s` : `${Math.floor(s / 60)} min${s % 60 ? ` ${s % 60} s` : ''}`);
const cara = Object.fromEntries(trecho('## Cara e som').split(/\n(?=- )/).map((l) => /^- \*\*(.+?)[:.]?\*\*[,.:]?\s*([\s\S]+)$/.exec(l.trim())).filter(Boolean).map(([, t, r]) => [t, frases(maiuscula(limpa(r)), 1)]));
const daCara = (t) => { if (!cara[t]) erros.push(`"Cara e som" não fala mais de: ${t}`); return cara[t]; };
const vagaLume = recursos.find((r) => r[0] === 'Vaga-lume') || [];
const geracoes = trecho('## Gerações').split('\n\n').map(limpa).filter(Boolean);
const jogo = { manias, ladroes, laco, dia, diaTitulo: DIA_TITULO, vila, escada, passos: minutos.flatMap((t, i) => (J.passos[i] === null ? [] : [[relogio(J.passos[i]), t]])),
  bando: doDoc('São pés de meia que perderam o par e roubam para achar o outro.'), copia: doDoc('Cada cópia custa 15% a mais. Desmontar devolve metade.'), cochilo: doDoc('Cochilo de dia vira vaga-lume, e vaga-lume acende o lampião da noite.'),
  telaDia: doJogo('tela-dia', { t: 'A vila rodando', l: 'Dia 11, hora do serviço, com a interface do jogo.', foto: ['jogo_dia', 'vila_dia'], alt: ['A vila inteira de dia, com a fita métrica dos recursos, o pedido da vila e o relógio', 'A mesma vila de dia, sem interface'], leg: 'Duas fotos do jogo rodando', b: [['Feita de coisa', daCara('Tudo é feito de coisa')], ['Animada em 12 quadros por segundo', daCara('Animação em 12 quadros por segundo')], ['Iluminada', daCara('Luz')]] }),
  telaNoite: doJogo('tela-noite', { t: 'Noite das Quatro Meias', l: 'Dia 10: o bando inteiro, vindo de dois lados.', foto: ['jogo_noite', 'vila_noite'], alt: ['A vila à noite, com os lampiões acesos e o aviso de que o bando chegou', 'A mesma vila à noite, sem interface'], leg: 'Duas fotos do jogo rodando', b: [['De onde vem a luz', `${vagaLume[1]}.`], ['Quanto gasta', `${vagaLume[2]}.`]] }),
  telaBalao: doJogo('tela-balao', { t: 'Eles respondem', l: '“Eu tava só piscando devagar.”', foto: 'jogo_balao', alt: ['Um gnomo de gorro roxo responde num balão de fala, com a ficha dele aberta no canto'], leg: 'Cena do nosso jogo', b: [['Como falam', 'Em gnomês. O balão traduz.'], ['A voz', daCara('Gnomo fala gnomês')]] }),
  lacoId: doJogo('laco', { t: 'O laço', l: 'Quem acorda todo mundo passa a noite no escuro.', foto: 'hora_servico', alt: ['A vila na hora do serviço'], leg: 'Cena do nosso jogo', passos: laco.map((x) => [x.t, x.r]) }, R.laco),
  diaId: doJogo('dia', { t: DIA_TITULO, l: 'Do café à janta, com um prazo que escurece.', foto: 'hora_tarde', alt: ['Fim de tarde na vila, com sombra comprida'], leg: 'Cena do nosso jogo', passos: dia.map((f) => [`${f.t}, ${f.s} s`, f.r]) }, R.dia),
  noiteId: doJogo('noite', { t: 'A noite não tem derrota', l: doDoc('O bando leva no máximo um quinto do que havia de cada coisa.'), foto: 'hora_noite', alt: ['A vila à noite, com pontos de luz'], leg: 'Cena do nosso jogo', passos: lista('## A noite: o Bando da Meia-Noite', /^-\s*/).map((l) => parte(l, ':').map(limpa)) }, R.noite),
  minutosId: doJogo('minutos', { t: 'Cinco minutos sem tutorial', l: `São os seis primeiros de ${desejos} desejos, um por vez.`, foto: 'hora_manha', alt: ['A primeira manhã da vila'], leg: 'Cena do nosso jogo', b: [['De onde vêm os tempos', 'Do roteiro dos primeiros cinco minutos, na pesquisa de mecânicas. O sexto, do lenheiro que martela sem fazer barulho, ficou fora da mesa: ninguém cronometrou ainda.']] }, R.minutos),
  voId: doJogo('vo', { t: 'O último cochilo', l: 'No dia 8, Vó Cumbuca dorme e vira luz. No dia seguinte chega um herdeiro com o gorro dela.', foto: ['vo_cumbuca', 'herdeiro'], alt: ['Vó Cumbuca, a fundadora, de óculos, tranças brancas e gorro verde-água', 'A herdeira, ainda criança, com o gorro da Vó, que fica grande nela'], leg: 'Vó Cumbuca e um gnomo criança, modelos nossos', b: [['A idade', frases(geracoes[0], 1)], ['O herdeiro', frases(D.mecanicas.geracoes.heranca, 2)]] }, R.despedida),
};
for (const t of ['No dia 8 o jogador a leva na mão', 'no dia seguinte chega um herdeiro com o gorro dela', 'sílabas inventadas, uma voz para cada um. O balão traduz.']) doDoc(t);

// A parede da preguiça aponta para o cartão da mania ou do lugar que a foto mostra.
const preguica = T.PREGUICA.map((x) => { confere(x.t, 'jogo', x.titulo); if (!pecas[x.vai]) erros.push(`${x.titulo}: não existe a peça ${x.vai}`); return x; });

// ---------- quem já fez: vem depois do jogo porque cada um aponta para onde entrou nele ----------
const nomesDeGrupo = [...new Set(D.analogos.jogos.map((j) => maiuscula(j.grupo)))];
if (T.GRUPOS_ANALOGOS.map(semAcento).sort().join() !== nomesDeGrupo.map(semAcento).sort().join()) erros.push('textos.GRUPOS_ANALOGOS não acompanha analogos');
const analogo = (j, cena) => { const x = T.ANALOGOS[j.appid];
  if (!x) { erros.push(`sem título: ${j.nome}`); return ''; }
  if (x[1].length > 60) erros.push(`${j.nome}: a linha passa de 60 letras`);
  const onde = x[3] && (pecas[x[3]] ? x[3] : vila.find((o) => o.nome === x[3])?.id);
  if (x[3] && !onde) erros.push(`${j.nome}: "${x[3]}" não existe no nosso jogo`);
  const [n, p] = total(j.appid), foto = j.imagens[cena ?? 0];
  return peca(`ana-${j.appid}`, { s: 'quem', gr: maiuscula(j.grupo), t: x[0], x: x[2], g: j.nome, o: curto(j).replace(/ (Gold|HD|Coleção).*$/, ''), v: `${x[1]}.`, l: j.como_funciona, go: onde || undefined, i: cena === undefined ? j.capa : menor(foto), I: foto, a: cena === undefined ? `Capa de ${j.nome}` : `Cena de ${j.nome}`, nota: notaDaConta(j.appid),
    b: [['Levamos', j.o_que_levamos], ['Evitamos', j.o_que_evitar]], c: conf(j),
    d: [['No nosso jogo', onde ? 'entrou' : 'ideia guardada, fora do desenho'], ['Avaliações', `${milhar(n)}, ${p}% positivas`], ['Preço cheio', j.preco], ['Lançamento', data(j.lancamento)], ['Lido em', data(D.analogos.consultado_em)]],
    f: [...fontes(j.fontes, j.nome), [`Loja da Steam: ${j.nome}`, j.loja_url, data(D.analogos.consultado_em)]] }); };
const grandes = T.ANALOGOS_GRANDES.map(([id, cena]) => analogo(analogoPorId(id), cena));
const quem = { grandes, lista: T.GRUPOS_ANALOGOS.map((nome) => ({ nome, ids: D.analogos.jogos.filter((j) => maiuscula(j.grupo) === nome && !grandes.includes(`ana-${j.appid}`)).map((j) => analogo(j)) })) };
const nLista = quem.lista.flatMap((g) => g.ids).length;

// ---------- as nove mecânicas da vila ----------
const nove = fazNove({ D, no, confere, conf, peca, menor, data, frases, site, pagina, unicas, tabela, erros, DOC_FONTE });

// ---------- todas as fontes ----------
const porTitulo = (l) => l.sort((a, b) => a[0].localeCompare(b[0], 'pt-BR'));
const painel = [
  ['Mercado', [...D.mercado.generos, ...D.mercado.avisos, ...D.mercado.lancamento].flatMap((x) => fontes(x.fontes))],
  ['Mecânicas que pagam', D.mercado.mecanicas.flatMap((_, i) => pecas[`mec-${i}`].f)],
  ['Quem já fez', D.analogos.jogos.flatMap((j) => pecas[`ana-${j.appid}`].f)],
  ['Vizinhos', [...mapa, ...fora].flatMap((x) => pecas[x.id].f)],
  ['Arte', [...refs.map((_, i) => pecas[`ref-${i}`].f[0]), ...[...PAL, ...D.arte.principios].flatMap((p) => fontes(p.fontes)), ...D.arte.objetos.flatMap((_, i) => pecas[`obj-${i}`].f)]],
  ['Nosso jogo', [DOC_FONTE, ...[...D.mecanicas.licoes, ...D.mecanicas.diferenciais].flatMap((v) => fontes(v.fontes, minuscula(v.tema || v.ideia.split(/[:.]/)[0]).trim()))]],
  ['As nove mecânicas', nove.ids.flatMap((id) => pecas[id].f)],
].map(([nome, l]) => ({ nome, itens: porTitulo(unicas(l)) }));

// ---------- o que não pode passar ----------
for (const [dono, l] of [...painel.map((g) => [g.nome, g.itens]), ...Object.entries(pecas).map(([id, p]) => [id, p.f])]) for (const [t, u, q] of l) {
  if (!q) erros.push(`${dono}: fonte sem data (${t}, ${u})`);
  if (!t || /undefined|: *$|^Página/.test(t)) erros.push(`${dono}: fonte sem nome (${u})`);
  if (/^Raijin:/.test(t) !== /raijin\.gg/.test(u)) erros.push(`${dono}: o rótulo "${t}" não é do endereço ${u}`);
  if (u[0] === '#') erros.push(`${dono}: a fonte "${t}" aponta para o próprio quadro`);
}
const jaDito = new Map(); // parágrafo -> cartão
for (const [id, p] of Object.entries(pecas)) {
  if (!p.nosso && !p.nivel && !p.c) p.nivel = 'A pesquisa não deu nível de confiança';
  if (/\bcozy\b|god game|undefined/i.test([p.t, p.l, p.v, ...(p.b || []).flat()].join(' ').replace(/The God Sim/g, ''))) erros.push(`${id}: palavra que não devia estar na tela: ${[p.t, p.l, ...(p.b || []).flat()].join(' | ')}`);
  for (const t of [p.l, ...(p.b || []).map((b) => b[1])]) if (palavras(t) >= 8) { if (jaDito.has(t)) erros.push(`${id} e ${jaDito.get(t)} trazem o mesmo parágrafo: ${t}`); jaDito.set(t, id); }
  const visivel = [p.l, p.v, ...(p.b || []).map((b) => b[1]), ...(p.d || []).map((d) => d[1])].join(' | ');
  for (const [a, [n]] of OUTRA) if (DA_LOJA.has(a) && new RegExp(`(?<![\\d.,])${reEsc(milhar(n))}(?![.,]?\\d)( avaliações|, \\d+% positivas)`).test(visivel)) erros.push(`${id}: ${NOME.get(a)} aparece com o total do Raijin (${milhar(n)}), e no quadro vale o da loja`);
}

// ---------- a página ----------
const PAGINA = path.join(AQUI, 'index.html'), ABRE = '<!-- montar:inicio', FECHA = '<!-- montar:fim -->', html = fs.readFileSync(PAGINA, 'utf8'), de = html.indexOf(ABRE), ate = html.indexOf(FECHA);
if (de < 0 || ate < de) erros.push(`index.html perdeu as marcas ${ABRE} e ${FECHA}`);
// Títulos e subtítulos moram em index.html, escritos à mão: se a pesquisa mudar, a montagem para em vez de deixar a tela mentir.
const escrito = html.slice(0, de).replace(/&nbsp;/g, ' '), G = D.mercado.generos;
for (const [frase, certo, n] of [['quatro fatos', 4, veredito.fatos.length], ['os três', 3, veredito.trio.length], ['dos 32 vizinhos', 32, mapa.length], [`larga (${decimal(G[0].pct_mil_avaliacoes)})`, 1, 1], [`dura (${T.GENEROS[0].dura})`, 1, 1], [`dura (${decimal(G[2].pct_mil_avaliacoes)})`, 1, 1], ['Cinco lições', 5, vender.licoes.length + 1], ['Onze mecânicas', 11, nMecanicas], ['Vinte e quatro jogos', 24, D.analogos.jogos.length], ['Dezoito', 18, nLista], ['34 em lista', 34, mapa.length + fora.length], ['Seis jeitos', 6, preguica.length], ['o gnomo tem 15 cm', 15, arte.gnomo[0]], ...nove.escrito])
  if (!escrito.includes(frase) || n !== certo) erros.push(`index.html: "${frase}" não bate com a pesquisa, que tem ${n}`);
const JS = fs.readFileSync(path.join(AQUI, 'quadro.js'), 'utf8');
if (/<\/script|<!--/i.test(JS)) erros.push('quadro.js tem "</script" ou "<!--", que fecharia a página no meio');

if (erros.length) { console.error(`Parei: ${erros.length} problema(s).\n- ${erros.join('\n- ')}`); process.exit(1); }
const saida = JSON.stringify({ lido: LIDO, pecas, veredito, pequeno, mercado, vender, mecanicas, quem, vizinhos, arte, preguica, jogo, nove: nove.dados, fontes: painel }).replace(/</g, '\\u003c');
const fotos = Object.entries(FOTOS).map(([n, [w, h]]) => `<img data-n="${n}" src="fotos/${n}.jpg" width="${w}" height="${h}" alt="">`).join('\n');
fs.writeFileSync(PAGINA, `${html.slice(0, de)}${ABRE}: daqui até o fim é cópia feita por montar.mjs. Mexa em quadro.js, textos.mjs ou dados/ e rode "node montar.mjs". -->
<template id="t-fotos">
${fotos}
</template>
<script>window.DADOS = ${saida};</script>
<script>
${JS.trim()}
</script>
${html.slice(ate)}`);
fs.writeFileSync(path.join(AQUI, 'dados.js'), `// Gerado por montar.mjs, igual ao que vai dentro do index.html. Não edite: mexa em dados/*.json ou em textos.mjs.\nwindow.DADOS = ${saida};\n`);
console.log(`index.html: ${Object.keys(pecas).length} peças, ${painel.reduce((s, g) => s + g.itens.length, 0)} fontes, ${Object.keys(FOTOS).length} fotos nossas, ${(fs.statSync(PAGINA).size / 1024).toFixed(0)} KB`);
