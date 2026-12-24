// Faz tecido.jpg: o feltro verde-musgo da mesa, fibra por fibra, sem emenda nas bordas.
//
//   node tecido.mjs
//
// Tudo é desenhado com as coordenadas dando a volta no azulejo, por isso ele se repete sem costura.
import fs from 'node:fs';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const AQUI = path.dirname(fileURLToPath(import.meta.url));
const N = 1024;                    // lado do azulejo, em pixels
const COR = [0.302, 0.045, 134];   // a mesma cor de --feltro no quadro.css (OKLCH)
const TETO = 400 * 1024;

let semente = 7;
const sorte = () => { // mulberry32: sempre o mesmo feltro
  semente = (semente + 0x6d2b79f5) | 0;
  let t = Math.imul(semente ^ (semente >>> 15), 1 | semente);
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};

const luz = new Float32Array(N * N);
const pinga = (x, y, v) => {
  const x0 = Math.floor(x), y0 = Math.floor(y), fx = x - x0, fy = y - y0;
  for (const [i, j, p] of [[0, 0, (1 - fx) * (1 - fy)], [1, 0, fx * (1 - fy)], [0, 1, (1 - fx) * fy], [1, 1, fx * fy]])
    luz[(((y0 + j) % N + N) % N) * N + ((x0 + i) % N + N) % N] += v * p;
};

// Manchas largas: o pelo assentado para um lado e para o outro.
for (const [celulas, forca] of [[3, 0.004], [8, 0.008], [21, 0.012], [64, 0.01]]) {
  const g = Array.from({ length: celulas * celulas }, () => sorte() * 2 - 1);
  const s = (t) => t * t * (3 - 2 * t), em = (i, j) => g[(j % celulas) * celulas + (i % celulas)];
  for (let y = 0; y < N; y++) for (let x = 0; x < N; x++) {
    const u = (x / N) * celulas, v = (y / N) * celulas, i = u | 0, j = v | 0, a = s(u - i), b = s(v - j);
    luz[y * N + x] += forca * ((em(i, j) * (1 - a) + em(i + 1, j) * a) * (1 - b) + (em(i, j + 1) * (1 - a) + em(i + 1, j + 1) * a) * b);
  }
}

// Fibras: riscos curtos e tortos, metade mais clara, metade mais escura.
const fibra = (comprimento, forca, curva) => {
  let x = sorte() * N, y = sorte() * N, a = sorte() * Math.PI * 2, k = (sorte() - 0.5) * curva;
  for (let p = 0; p < comprimento; p += 0.7) {
    pinga(x, y, forca * 0.7 * Math.sin((Math.PI * p) / comprimento));
    x += Math.cos(a) * 0.7; y += Math.sin(a) * 0.7; a += k; k += (sorte() - 0.5) * 0.004;
  }
};
for (let i = 0; i < 130000; i++) fibra(10 + sorte() * 30, (sorte() < 0.52 ? -1 : 1) * (0.01 + sorte() * 0.019), 0.16);
for (let i = 0; i < 5200; i++) fibra(24 + sorte() * 46, 0.024 + sorte() * 0.034, 0.12);

const canal = (v) => { const s = v <= 0.0031308 ? 12.92 * v : 1.055 * Math.max(v, 0) ** (1 / 2.4) - 0.055; return Math.max(0, Math.min(255, Math.round(s * 255))); };
const dados = Buffer.alloc(N * N * 3);
for (let i = 0; i < N * N; i++) {
  // o pelo claro é amansado: letra de giz ou do gorro precisa de 4,5:1 até em cima da fibra mais clara
  const v = luz[i] > 0.02 ? 0.02 + (luz[i] - 0.02) * 0.4 : luz[i], L = COR[0] + Math.max(-0.075, Math.min(0.05, v)), C = COR[1] * (1 + luz[i] * 2), h = ((COR[2] - luz[i] * 160) * Math.PI) / 180;
  const a = C * Math.cos(h), b = C * Math.sin(h);
  const l = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3, m = (L - 0.1055613458 * a - 0.0638541728 * b) ** 3, s = (L - 0.0894841775 * a - 1.291485548 * b) ** 3;
  dados[i * 3] = canal(4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s);
  dados[i * 3 + 1] = canal(-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s);
  dados[i * 3 + 2] = canal(-0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s);
}

const saida = path.join(AQUI, 'tecido.jpg');
for (let q = 3; ; q++) {
  execFileSync('ffmpeg', ['-v', 'error', '-y', '-f', 'rawvideo', '-pix_fmt', 'rgb24', '-s', `${N}x${N}`, '-i', '-', '-q:v', String(q), saida], { input: dados });
  const peso = fs.statSync(saida).size;
  if (peso <= TETO) { console.log(`tecido.jpg: ${N}×${N}, ${(peso / 1024).toFixed(0)} KB, qualidade ${q}`); break; }
  if (q > 20) throw new Error('não coube em 400 KB');
}
