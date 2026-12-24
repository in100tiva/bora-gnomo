// Serve esta pasta em http://127.0.0.1:4197 para o painel do app do Claude, que não dá internet a arquivo aberto
// pelo caminho: por aqui as fotos dos outros jogos aparecem. No navegador comum não precisa: dois cliques no index.html.
// Só esta máquina enxerga, só leitura, e nada fora da pasta.
import http from 'node:http';
import fs from 'node:fs';
import path from 'node:path';

const RAIZ = import.meta.dirname, PORTA = 4197;
const TIPO = { '.html': 'text/html; charset=utf-8', '.css': 'text/css; charset=utf-8', '.js': 'text/javascript; charset=utf-8', '.jpg': 'image/jpeg', '.woff2': 'font/woff2' };

http.createServer((pede, manda) => {
  const nega = (n) => { manda.writeHead(n); manda.end(); };
  let alvo; try { alvo = path.join(RAIZ, decodeURIComponent(new URL(pede.url, 'http://x').pathname)); } catch { return nega(400); }
  if (alvo === RAIZ + path.sep) alvo = path.join(RAIZ, 'index.html');
  const tipo = TIPO[path.extname(alvo).toLowerCase()];
  if (pede.method !== 'GET' || !tipo || !alvo.startsWith(RAIZ + path.sep)) return nega(404);
  fs.readFile(alvo, (erro, corpo) => { if (erro) return nega(404); manda.writeHead(200, { 'content-type': tipo, 'cache-control': 'no-store' }); manda.end(corpo); });
}).listen(PORTA, '127.0.0.1', () => console.log(`quadro em http://127.0.0.1:${PORTA}`));
