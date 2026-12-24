// Junta em LICENCAS.txt a licença de tudo que vai dentro do programa: as bibliotecas e as duas fontes.
// Refaça quando o Cargo.lock mudar: node instalador/licencas.mjs
import { execFileSync } from 'node:child_process';
import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const aqui = dirname(fileURLToPath(import.meta.url));
const raiz = join(aqui, '..');
const ler = (...p) => readFileSync(join(...p), 'utf8').replaceAll('\r', '').trim();

// O que o jogo usa em cada sistema, sem ferramenta de compilação nem de teste.
const usa = new Map();
for (const alvo of ['x86_64-pc-windows-msvc', 'x86_64-unknown-linux-gnu']) {
  const m = JSON.parse(execFileSync('cargo', ['metadata', '--format-version', '1', '--locked', '--filter-platform', alvo], { cwd: raiz, maxBuffer: 1 << 28 }));
  const pacote = new Map(m.packages.map(p => [p.id, p]));
  const no = new Map(m.resolve.nodes.map(n => [n.id, n]));
  const fila = new Set([m.packages.find(p => p.name === 'jogo').id]);
  for (const id of fila) {
    const p = pacote.get(id);
    if (p.source) usa.set(`${p.name} ${p.version}`, p);
    no.get(id).deps.filter(d => d.dep_kinds.some(k => k.kind === null)).forEach(d => fila.add(d.pkg));
  }
}

// Texto igual aparece uma vez só, com a lista de quem o usa.
const textos = new Map();
const juntar = (texto, quem) => textos.set(texto, [...(textos.get(texto) ?? []), quem]);
for (const [quem, p] of [...usa].sort(([a], [b]) => (a < b ? -1 : 1))) {
  const pasta = dirname(p.manifest_path);
  const arquivos = readdirSync(pasta, { withFileTypes: true }).filter(a => a.isFile() && /^(licen[cs]e|copying|notice|unlicense)/i.test(a.name)).map(a => a.name);
  if (arquivos.length) arquivos.forEach(a => juntar(ler(pasta, a), quem));
  else juntar(`Licença: ${p.license}. O pacote não traz o texto; ele está em ${p.repository ?? 'https://crates.io/crates/' + p.name}.`, quem);
}
juntar(ler(raiz, 'crates/tela/fontes/LICENCA-londrina-solid.txt'), 'fonte Londrina Solid');
juntar(ler(raiz, 'crates/tela/fontes/LICENCA-overlock.txt'), 'fonte Overlock');

const risco = '='.repeat(80);
const partes = [...textos].map(([texto, quem]) => `${risco}\n${quem.join(', ')}\n${risco}\n\n${texto}\n`);
writeFileSync(join(aqui, 'LICENCAS.txt'), `Bora, Gnomo! usa estas bibliotecas e fontes de código aberto. Obrigado a quem as fez.\n\n${partes.join('\n')}`);
console.log(`${usa.size} bibliotecas e 2 fontes, ${textos.size} textos`);
