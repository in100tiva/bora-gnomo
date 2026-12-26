// Fotografa o nosso jogo para o quadro e, no fim, monta o quadro de novo.
//
//   node fotos.mjs              tira só as que faltam em fotos/
//   node fotos.mjs heroi bota   tira de novo essas
//   node fotos.mjs tudo         tira todas de novo, em uns 6 minutos
//
// Cada receita é largura, altura e o que pedir ao jogo; as opções estão em crates/jogo/src/prova.rs.
// Na história chove nos dias 3 e 6 e neva no 8 e no 9; depois do 10 depende da semente. As fotos saem em dia de sol.
// Grava fotos/*.jpg e fotos/lista.json (nome, largura, altura), que montar.mjs põe dentro do index.html.
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const AQUI = path.dirname(fileURLToPath(import.meta.url));
const JOGO = process.env.BORA_GNOMO || path.join(AQUI, '../../pronto/bora-gnomo.exe');
const DESTINO = path.join(AQUI, 'fotos');
const RASCUNHO = path.join(os.tmpdir(), 'bora-gnomo-fotos');
const LARGURA_MAX = 1280;
const TOTAL_MAX = 8 * 1024 * 1024;

/** Uma construção pronta no pasto, com a vila desfocada atrás. */
const obra = (w, h, nome, resto) => `${w} ${h} --dia 1 --hora 12.4 --poe ${nome} --z 9.6 --segundos 1 ${resto}`;
/** Um morador posando na grama, na frente da lata de cogumelos. */
const pose = (w, h, dia, gnomo, gesto, resto) => `${w} ${h} --dia ${dia} --hora 12.4 --gnomo ${gnomo} --posa ${gesto} --x 6.5 --z 13 ${resto}`;
/** Um ladrão à luz da fogueira. */
const ladrao = (meia, resto) => `648 720 --dia 2 --hora 22 --ladrao ${meia} --x 1.8 --z 4.4 --vira 20 --giro 14 --tomba -6 --segundos 1.2 ${resto}`;
/** Uma das nove mecânicas da vila que cresce, sem interface, para os panos da fileira delas. */
const nove = (hora, resto, segundos = 1) => `880 750 --dia 1 --hora ${hora} --segundos ${segundos} ${resto}`;
/** O mesmo canto da vila, na hora pedida. */
const canto = (hora) => `1248 546 --dia 4 --hora ${hora} --x -1.4 --z -1.4 --dist 18 --giro 12`;

const RECEITAS = {
  // a capa: o gnomo apagado, por baixo da mão
  heroi: '1440 732 --dia 2 --hora 12.4 --gnomo 101 --posa Cochilar --x -3.2 --z 3.6 --vira 70 --dist 2.6 --sobe -0.3 --giro 8 --tomba 6 --segundos 6',
  // a vila inteira, sem interface, e as cinco horas do dia; a da neve é só do README
  vila_dia: '1920 1080 --dia 11 --hora 11.6',
  vila_noite: '1920 1080 --dia 10 --hora 22',
  vila_neve: '1920 1080 --dia 12 --hora 11.6',
  hora_amanhecer: canto(5.75),
  hora_manha: canto(7.5),
  hora_servico: canto(11.6),
  hora_tarde: canto(18.3),
  hora_noite: canto(22),
  // parede da preguiça
  sono_rede: '912 600 --dia 5 --hora 10 --acha soneca_rede --dist 3 --sobe -0.25 --giro 50 --tomba 14 --segundos 4',
  sono_barril: '780 600 --semente 11 --dia 2 --hora 9 --acha deitado --dist 3.4 --tomba -4 --giro 40 --segundos 3',
  sono_chao: '920 600 --dia 2 --hora 12.4 --gnomo 104 --posa Cochilar --vira 100 --dist 3 --sobe -0.5 --giro 20 --segundos 6',
  sono_enxada: pose(720, 792, 7, 104, 'Cochilar', '--vira 30 --dist 3.2 --sobe -0.1 --giro 20 --segundos 6'),
  sono_fingir: pose(936, 594, 11, 102, 'Fingir', '--vira 330 --dist 3.2 --sobe -0.1 --giro 10 --tomba -6 --segundos 2.2'),
  sono_birra: pose(760, 760, 11, 134, 'Empacar', '--vira 340 --dist 3.4 --giro 10 --tomba -6 --segundos 3'),
  // a vila de perto
  bota: '940 660 --dia 1 --hora 11 --x -6.4 --z -6.8 --dist 17 --sobe 2.5 --giro 22 --segundos 1',
  toca_tralha: '800 600 --dia 2 --hora 12 --x 12 --z 0.8 --dist 9.5 --sobe 0.6 --giro -66 --segundos 1',
  galpao: '800 600 --dia 2 --hora 12 --x 6.2 --z -7.8 --dist 11 --sobe 1 --giro 0 --segundos 1',
  fogueira: '800 600 --dia 1 --hora 19.4 --x 0 --z 0 --dist 8 --sobe 0.7 --giro 14 --segundos 3',
  lenheiro: '780 810 --dia 2 --hora 12 --x -10.8 --z 2.6 --dist 10.5 --sobe 0.7 --giro 50 --segundos 1',
  horta: '800 600 --dia 2 --hora 12 --x 6.6 --z 7.2 --dist 8.5 --sobe 0.3 --giro 0 --segundos 1',
  barril: '760 800 --dia 2 --hora 11 --x -2.4 --z -9.6 --dist 4.4 --sobe 0.2 --giro 20 --segundos 1',
  ponte_regua: '800 600 --dia 2 --hora 12 --x 17.2 --z -4.4 --dist 9 --sobe 0.2 --giro 24 --segundos 1',
  pedra_runa: '816 765 --dia 2 --hora 20 --x 0.4 --z -14.8 --dist 9 --sobe 1 --giro 12 --segundos 1',
  moita: '868 700 --dia 2 --hora 12 --x 11.2 --z 12.4 --dist 7 --sobe 0.5 --giro -128 --segundos 1',
  cogumelo_luz: '880 660 --dia 11 --hora 22 --x -3 --z 9 --dist 6 --sobe 0.5 --giro -14 --segundos 1',
  // o que o jogador ergue
  lampiao: '856 720 --dia 1 --hora 22 --poe Lampiao --z 9.6 --dist 6 --sobe 0.5 --giro 24 --segundos 1',
  casa_cogumelo: obra(750, 800, 'CasaCogumelo', '--dist 13 --sobe 1.3 --giro 20'),
  sineta: obra(810, 780, 'Sineta', '--dist 6.2 --sobe 0.3 --giro 22'),
  banquinho_velho: obra(760, 760, 'Banquinho', '--dist 6.4 --sobe 0.2 --giro 24'),
  moinho: obra(810, 720, 'Moinho', '--dist 12 --sobe 1.2 --giro 22'),
  predinho: obra(756, 882, 'Predio:3', '--dist 13.6 --sobe 2 --giro 42'),
  catapulta: obra(880, 700, 'Catapulta', '--dist 8.4 --sobe 0.3 --giro 38'),
  estilingue: obra(806, 780, 'Estilingue', '--dist 6.4 --sobe 0.3 --giro 24'),
  cesto_roldana: obra(828, 756, 'Cesto', '--dist 10 --sobe 1.3 --giro 24'),
  mirante: obra(756, 882, 'Mirante', '--dist 13.6 --sobe 2 --giro 22'),
  cama_estojo: obra(855, 646, 'Cama', '--dist 7.4 --sobe 0.2 --giro 22'),
  bola_gude: obra(880, 660, 'Bola', '--dist 4.8 --sobe 0.2 --giro 20'),
  caixinha_musica: obra(800, 660, 'Caixinha', '--dist 6.2 --sobe 0.5 --giro 26'),
  relogio_bolso: obra(780, 620, 'Relogio', '--dist 6 --sobe 0.6 --giro 18'),
  // um morador por mania, no gesto que o texto descreve
  mania_dorminhoco: '760 760 --dia 2 --hora 12.4 --gnomo 101 --posa Cochilar --vira 60 --dist 3 --sobe -0.3 --giro 20 --tomba 0 --segundos 6',
  mania_teimoso: pose(760, 760, 11, 107, 'Empacar', '--vira 20 --dist 3.3 --sobe -0.1 --giro 24 --tomba -6 --segundos 3'),
  mania_fingido: pose(760, 760, 11, 102, 'Fingir', '--vira 60 --dist 3.4 --giro 10 --tomba -6 --segundos 3'),
  mania_fujao: '760 760 --dia 2 --hora 12.4 --gnomo 104 --posa Parado --vira 160 --dist 3.3 --sobe -0.1 --giro 10 --tomba -6 --segundos 3',
  mania_tagarela: pose(760, 760, 11, 142, 'Conversar', '--vira 30 --dist 3.4 --sobe -0.1 --giro 10 --tomba -6 --segundos 3'),
  mania_caprichoso: pose(760, 760, 11, 119, 'Admirar', '--vira 30 --dist 3.4 --giro 10 --tomba -6 --segundos 3'),
  mania_docontra: pose(760, 760, 11, 134, 'Parado', '--vira 40 --dist 3.3 --sobe -0.1 --giro 10 --tomba -6 --segundos 3'),
  mania_medroso: '760 760 --dia 2 --hora 10 --acha barril --dist 3.8 --sobe 0.5 --tomba -4 --giro -60 --segundos 3',
  // mesma câmera nos dois, para a diferença de tamanho aparecer
  vo_cumbuca: pose(648, 720, 2, 100, 'Conversar', '--vira 25 --dist 3 --giro 8 --tomba -16 --sobe -0.1 --segundos 1.2'),
  herdeiro: pose(648, 720, 10, 146, 'Conversar', '--vira 30 --dist 3 --giro 8 --tomba -16 --sobe -0.1 --segundos 1.2'),
  herdeiro_perto: pose(860, 790, 10, 146, 'Conversar', '--vira 30 --dist 2.5 --giro 8 --tomba -16 --sobe -0.1 --segundos 1.2'),
  // o bando
  ladrao_meia_fina: ladrao('fina', '--dist 3.6 --sobe 0.05'),
  ladrao_meiao: ladrao('meiao', '--dist 4.2 --sobe -0.1'),
  ladrao_pe_frio: ladrao('pefrio', '--dist 3.6 --sobe 0.05'),
  ladrao_chule: ladrao('chule', '--dist 3.8 --sobe 0.2'),
  // uma para cada mecânica da vila que cresce; o morro e a sopa saem das telas do robô
  nove_niveis: nove(12.4, '--poe CasaCogumelo:1,CasaCogumelo:3 --passo 6 --z 9.6 --vira 40 --giro 42 --dist 17.6 --sobe 0.9'),
  nove_predio: nove(12.4, '--poe Predio:4 --z 9.6 --giro 34 --dist 14.6 --sobe 2.4'),
  nove_casa: nove(21.6, '--poe CasaCogumelo:2:3:8:5,CasaCogumelo:3:6:9:2 --enfeita --passo 5.6 --z 9.6 --vira 40 --giro 42 --dist 17.4 --sobe 1.1'),
  nove_girar: nove(12.4, '--previa CasaCogumelo --z 9.6 --vira 70 --giro 34 --dist 13.6 --sobe 0.6'),
  nove_insetos: nove(12.4, '--praga besouro --x -9.4 --z 4.6 --giro 24 --dist 7 --sobe 0.2', 0.4),
  nove_lugar: nove(12.4, '--previa Canteiro --x 12.2 --z 7.4 --vira -20 --giro 30 --dist 15.6 --tomba 34'),
  nove_tempo: nove(11.4, '--tempo neve --poe Boneco,Boneco --passo 4 --z 9.6 --vira 40 --giro 42 --dist 9.6 --sobe 0.1', 3),
};
// Telas com a interface: quem joga é o robô de teste. A cena dele, o nome da tela e, se for o caso, o recorte.
const TELAS = {
  jogo_dia: ['dias', 'dia11_vila'],
  jogo_noite: ['dias', 'dia10_quatro_meias'],
  jogo_balao: ['mao', 'resposta', 0, 330, 1240, 700],
  jogo_mao: ['mao', 'mao_perto', 800, 0, 534, 700],
  nove_terreno: ['vila', 'morro', 540, 234, 840, 716],
  nove_sopa: ['sopa', 'mexendo_boa', 660, 232, 840, 716],
};
// Sem receita: a mão recortada (o contorno está em quadro.js) e a bota atrás da névoa, de antes do conserto da luz.
const FIXAS = ['mao', 'bota_nevoa'];
const TODAS = [...Object.keys(RECEITAS), ...Object.keys(TELAS), ...FIXAS];

const saida = (nome) => path.join(DESTINO, `${nome}.jpg`);
const jogar = (...args) => execFileSync(JOGO, args, { stdio: 'ignore' });
const encolher = (png, nome, [x, y, w, h] = []) => execFileSync('ffmpeg', ['-v', 'error', '-y', '-i', png,
  '-vf', `${w ? `crop=${w}:${h}:${x}:${y},` : ''}scale='min(${LARGURA_MAX},iw)':-2:flags=lanczos`, '-q:v', '4', saida(nome)]);

const pedidas = process.argv.slice(2);
const estranha = pedidas.find((n) => n !== 'tudo' && !RECEITAS[n] && !TELAS[n]);
if (estranha) throw new Error(`não tenho receita de ${estranha}`);
const tirar = (lista) => Object.keys(lista).filter((n) => pedidas.includes('tudo') || pedidas.includes(n) || !fs.existsSync(saida(n)));

fs.mkdirSync(DESTINO, { recursive: true });
fs.mkdirSync(RASCUNHO, { recursive: true });
for (const nome of tirar(RECEITAS)) {
  const [w, h, ...args] = RECEITAS[nome].split(' ');
  const png = path.join(RASCUNHO, `${nome}.png`);
  jogar('--foto', png, '--tam', `${w}x${h}`, ...args);
  encolher(png, nome);
}
const telas = tirar(TELAS);
if (telas.length) {
  // o robô numera as telas: as de uma rodada anterior saem antes, para o nome achar só a de agora
  const doRobo = () => fs.readdirSync(RASCUNHO).filter((f) => /^\d\d_/.test(f));
  doRobo().forEach((f) => fs.unlinkSync(path.join(RASCUNHO, f)));
  jogar('--robo', RASCUNHO, '--cenas', [...new Set(telas.map((n) => TELAS[n][0]))].join(), '--tam', '1920x1080');
  for (const nome of telas) encolher(path.join(RASCUNHO, doRobo().find((f) => f.slice(3) === `${TELAS[nome][1]}.png`)), nome, TELAS[nome].slice(2));
}

// foto que saiu da lista sai da pasta: o que está em fotos/ é só o que o quadro e o README usam
for (const f of fs.readdirSync(DESTINO)) if (/\.jpg$/.test(f) && !TODAS.includes(f.slice(0, -4))) fs.unlinkSync(path.join(DESTINO, f));
const lista = {};
for (const nome of TODAS) lista[nome] = execFileSync('ffprobe', ['-v', 'error', '-select_streams', 'v:0', '-show_entries',
  'stream=width,height', '-of', 'csv=p=0', saida(nome)], { encoding: 'utf8' }).trim().split(',').map(Number);

const total = TODAS.reduce((s, n) => s + fs.statSync(saida(n)).size, 0);
if (total > TOTAL_MAX) throw new Error(`fotos somam ${(total / 1048576).toFixed(1)} MB; o teto é 8 MB`);
fs.writeFileSync(path.join(DESTINO, 'lista.json'), `${JSON.stringify(lista)}\n`);
console.log(`${TODAS.length} fotos, ${(total / 1048576).toFixed(2)} MB`);
await import('./montar.mjs');
