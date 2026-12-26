// Parte comum a todos os desenhos do mundo: dados do quadro, sombra, luz e neblina.
const PI = 3.14159265;
const TAU = 6.2831853;

struct Quadro {
  vp: mat4x4f,          // com o tremor de subpixel do TAA
  vp_limpa: mat4x4f,
  vp_ant: mat4x4f,      // do quadro anterior, sem tremor
  inv: mat4x4f,         // inversa de vp_limpa
  luz_vp: mat4x4f,
  olho: vec4f,          // xyz, w = tempo (s)
  sol_dir: vec4f,       // para o sol; w = maciez da sombra
  sol_cor: vec4f,       // rgb; w = força das manchas de folhagem
  ceu: vec4f,           // luz de cima; w = noite 0..1
  chao: vec4f,          // luz de baixo; w = segundos desde o quadro anterior
  neblina: vec4f,       // rgb; w = densidade com a distância
  neblina2: vec4f,      // raio onde começa, raio onde fecha, altura, opacidade máxima
  halo: vec4f,          // cor para o lado do sol; w = força dos raios
  tela: vec4f,          // tamanho interno e o inverso
  saida: vec4f,         // tamanho final e o inverso
  lente: vec4f,         // tangente de meia abertura em x e y, perto, longe
  foco: vec4f,          // distância, folga perto, folga longe, raio (px a 1080p)
  vento: vec4f,         // direção xz, força, número do quadro
  mapa: vec4f,          // lado do mundo, lado do mapa de sombra em u, texel da sombra em u, n de empurrões
  tom1: vec4f,          // exposição, contraste, saturação, vinheta
  tom2: vec4f,          // cor das sombras; w = força
  tom3: vec4f,          // cor das luzes; w = brilho estourado (bloom)
  tremor: vec4f,        // deslocamento de subpixel em pixels internos; z = da câmera ao que ela olha
  tempo: vec4f,         // chão molhado, neve acumulada, chuva caindo
  empurra: array<vec4f, 16>,  // x, z, raio, força
}
struct Luz { p: vec3f, raio: f32, cor: vec3f, resv: f32 }
struct Ficha { ladrilho: f32, penugem: f32, trans: f32, metal: f32 }

@group(0) @binding(0) var<uniform> q: Quadro;
@group(0) @binding(1) var smp_rep: sampler;
@group(0) @binding(2) var smp_lim: sampler;
@group(0) @binding(3) var smp_cmp: sampler_comparison;
@group(0) @binding(4) var tex_cor: texture_2d_array<f32>;
@group(0) @binding(5) var tex_rel: texture_2d_array<f32>;
@group(0) @binding(6) var<storage, read> fichas: array<Ficha>;
@group(0) @binding(7) var tex_ruido: texture_2d<f32>;   // R nuvem, G folhagem, B rajada, A grão
@group(0) @binding(8) var<storage, read> luzes: array<Luz>;
@group(0) @binding(9) var<storage, read> grade_luz: array<vec2u>;
@group(0) @binding(10) var<storage, read> ossos: array<mat3x4f>;
@group(0) @binding(11) var tex_alt: texture_2d<f32>;    // altura do terreno
@group(0) @binding(12) var tex_masc: texture_2d<f32>;   // R trilha, G relva, B folhiço, A contato
// O grupo 1 fica fora do passe de sombra, que escreve em tex_sombra.
@group(1) @binding(0) var tex_sombra: texture_depth_2d;
@group(1) @binding(1) var tex_tela: texture_2d<f32>;    // R cantos, G raios de sol, em meia resolução

// Ruído de gradiente intercalado: muda a cada quadro e o TAA alisa.
fn grao(px: vec2f) -> f32 {
  let p = px + 5.588238 * (q.vento.w % 64.0);
  return fract(52.9829189 * fract(dot(p, vec2f(0.06711056, 0.00583715))));
}
// O mesmo grão, só que cada ponto anda em passos de razão áurea: em poucos quadros a média já é a certa.
fn grao_ritmado(px: vec2f) -> f32 {
  return fract(52.9829189 * fract(dot(floor(px), vec2f(0.06711056, 0.00583715))) + 0.61803399 * (q.vento.w % 1024.0));
}
// ---------- sol ----------

// Lugar de um ponto no mapa de sombra: UV e profundidade. Fora do mapa, z = -1.
fn no_sol(p: vec3f) -> vec3f {
  let c = q.luz_vp * vec4f(p, 1.0);
  let uv = c.xy * vec2f(0.5, -0.5) + 0.5;
  let dentro = all(uv > vec2f(0.004)) && all(uv < vec2f(0.996)) && c.z < 1.0;
  return vec3f(uv, select(-1.0, c.z, dentro));
}
fn gira(o: vec2f, g: vec2f) -> vec2f { return vec2f(o.x * g.x - o.y * g.y, o.x * g.y + o.y * g.x); }
// Profundidade de quem tapa o sol neste ponto do mapa, e 1 se tapa.
fn tapa(uv: vec2f, z: f32) -> vec2f {
  let t = textureLoad(tex_sombra, vec2i(uv * (q.mapa.y / q.mapa.z)), 0);
  return select(vec2f(0.0), vec2f(t, 1.0), t < z - 0.0004);
}
fn passa_sol(uv: vec2f, z: f32) -> f32 { return textureSampleCompareLevel(tex_sombra, smp_cmp, uv, z - 0.0002); }
// Sombra de borda dura, para o que é pequeno ou borrado: fumaça, poeira, raio de sol.
fn sombra_curta(p: vec3f) -> f32 {
  let c = no_sol(p);
  if (c.z < 0.0) { return 1.0; }
  return passa_sol(c.xy, c.z);
}
// Sombra do sol, 0..1, mais macia quanto mais longe está quem a faz. Os pontos são os da espiral de
// girassol, já calculados, girados por um ângulo que muda a cada pixel e a cada quadro.
fn sombra_sol(p: vec3f, n: vec3f, px: vec2f) -> f32 {
  let ndl = saturate(dot(n, q.sol_dir.xyz));
  let c = no_sol(p + n * q.mapa.z * (1.0 + 2.2 * (1.0 - ndl)));
  if (c.z < 0.0) { return 1.0; }
  let a = grao(px) * TAU;
  let g = vec2f(cos(a), sin(a));
  let busca = q.sol_dir.w * 0.35 / q.mapa.y;
  var s = tapa(c.xy + gira(vec2f(0.3536, 0.0), g) * busca, c.z);
  s += tapa(c.xy + gira(vec2f(-0.4516, 0.4137), g) * busca, c.z);
  s += tapa(c.xy + gira(vec2f(0.0692, -0.7876), g) * busca, c.z);
  s += tapa(c.xy + gira(vec2f(0.5691, 0.7424), g) * busca, c.z);
  // A sombra some aos poucos antes da beira do mapa: cortada de uma vez, ela acaba numa linha reta no meio da mata.
  let b = abs(c.xy - 0.5);
  let some = smoothstep(0.455, 0.495, max(b.x, b.y));
  // Ninguém tapa, ou todos tapam: não há borda para alisar.
  if (s.y < 0.5) { return 1.0; }
  if (s.y > 3.5) { return some; }
  // A profundidade cobre 2x o lado do mapa.
  let dist = (c.z - s.x / s.y) * q.mapa.y * 2.0;
  let raio = clamp(dist * q.sol_dir.w * 0.11 / q.mapa.y, q.mapa.z / q.mapa.y * 0.9, busca);
  var luz = passa_sol(c.xy + gira(vec2f(0.2887, 0.0), g) * raio, c.z);
  luz += passa_sol(c.xy + gira(vec2f(-0.3687, 0.3377), g) * raio, c.z);
  luz += passa_sol(c.xy + gira(vec2f(0.0565, -0.6431), g) * raio, c.z);
  luz += passa_sol(c.xy + gira(vec2f(0.4647, 0.6061), g) * raio, c.z);
  luz += passa_sol(c.xy + gira(vec2f(-0.8528, -0.1508), g) * raio, c.z);
  luz += passa_sol(c.xy + gira(vec2f(0.8078, -0.5139), g) * raio, c.z);
  return max(luz / 6.0, some);
}

// Manchas de luz entre as folhas da copa, projetadas na direção do sol.
fn folhagem(p: vec3f) -> f32 {
  let s = q.sol_dir.xyz;
  let b = p.xz - s.xz / max(s.y, 0.12) * p.y;
  let t = q.olho.w;
  let bal = vec2f(sin(t * 0.31), cos(t * 0.23)) * 0.006 * q.vento.z;
  let g = textureSampleLevel(tex_ruido, smp_rep, b * 0.031 + bal, 0.0).g;
  let f = textureSampleLevel(tex_ruido, smp_rep, b.yx * 0.083 - bal * 1.7 + 0.37, 0.0).g;
  let m = smoothstep(0.30, 0.62, g * 0.66 + f * 0.40);
  // A clareira do meio pega sol; perto das árvores fica mais fechado.
  let borda = smoothstep(5.0, 24.0, length(p.xz));
  return mix(1.0, m, q.sol_cor.w * mix(0.45, 1.0, borda));
}

// ---------- superfície e luz ----------

struct Sup { p: vec3f, n: vec3f, cor: vec3f, rug: f32, ao: f32, penugem: f32, trans: f32, metal: f32 }

fn brilho_ggx(n: vec3f, v: vec3f, l: vec3f, rug: f32, f0: vec3f) -> vec3f {
  let h = normalize(v + l);
  let nh = saturate(dot(n, h));
  let nl = saturate(dot(n, l));
  let nv = saturate(dot(n, v)) + 0.02;
  let a = max(rug * rug, 0.02);
  let a2 = a * a;
  let d = a2 / (PI * pow(nh * nh * (a2 - 1.0) + 1.0, 2.0) + 1e-5);
  let k = a * 0.5;
  let g = 0.25 / ((nl * (1.0 - k) + k) * (nv * (1.0 - k) + k));
  let f = f0 + (1.0 - f0) * pow(1.0 - saturate(dot(v, h)), 5.0);
  return min(d * g * f * nl, vec3f(12.0));
}

fn luz_ambiente(n: vec3f) -> vec3f {
  let k = n.y * 0.5 + 0.5;
  // Um pouco da cor da neblina entra pelos lados.
  return mix(q.chao.rgb, q.ceu.rgb, k * k * (3.0 - 2.0 * k)) + q.neblina.rgb * (1.0 - abs(n.y)) * 0.08;
}

fn luzes_perto(s: Sup, v: vec3f, f0: vec3f) -> vec3f {
  let c = vec2i(floor(s.p.xz / 2.0)) + 24;
  if (any(c < vec2i(0)) || any(c >= vec2i(48))) { return vec3f(0.0); }
  let cel = grade_luz[u32(c.y * 48 + c.x)];
  // Barro, pano e madeira não espelham lâmpada: só o que é liso paga a conta do reflexo.
  let liso = s.rug < 0.55;
  var espalha = vec3f(0.0);
  var reflete = vec3f(0.0);
  for (var i = 0u; i < 8u; i++) {
    let id = (cel[i >> 2u] >> ((i & 3u) * 8u)) & 255u;
    if (id == 255u) { break; }
    let l = luzes[id];
    let d = l.p - s.p;
    let d2 = dot(d, d);
    let k = saturate(1.0 - d2 / (l.raio * l.raio));
    if (k <= 0.0) { continue; }
    let dir = d / sqrt(d2 + 1e-4);
    let nl = dot(s.n, dir);
    let att = k * k / (0.35 + d2);
    let dif = saturate((nl + 0.25) / 1.25);
    let passa = s.trans * saturate(-nl * 0.7 + 0.3);
    espalha += l.cor * (att * (dif + passa));
    if (liso) { reflete += l.cor * att * brilho_ggx(s.n, v, dir, max(s.rug, 0.25), f0); }
  }
  return (espalha * s.cor * (1.0 - s.metal) + reflete * 0.5) * mix(s.ao, 1.0, 0.35);
}

// `nevoa` = quanto da cor vai ser coberta pela neblina: quando é quase tudo, a luz é a simples.
fn iluminar(s: Sup, px: vec2f, nevoa: f32) -> vec3f {
  let v = normalize(q.olho.xyz - s.p);
  let l = q.sol_dir.xyz;
  let nl = dot(s.n, l);
  let nv = saturate(dot(s.n, v));
  let f0 = mix(vec3f(0.04), s.cor, s.metal);
  var sol = 0.0;
  let some = nevoa > 0.78 + 0.12 * grao(px.yx);
  if (some) { sol = 0.55 * folhagem(s.p); }
  else if (nl > -0.3 || s.trans > 0.0) { sol = sombra_sol(s.p, s.n, px) * folhagem(s.p); }
  // Barro e pano espalham a luz: a passagem para a sombra é macia.
  let abre = 0.12 + 0.25 * s.penugem + 0.12 * s.trans;
  let dif = saturate((nl + abre) / (1.0 + abre));
  let base = s.cor * (1.0 - s.metal);
  // Superfície muito áspera se sombreia sozinha: sem isto, contra o sol, pano e relva ficam brancos.
  let espelho = 1.0 - 0.88 * smoothstep(0.50, 0.85, s.rug);
  var c = q.sol_cor.rgb * sol * (base * dif + brilho_ggx(s.n, v, l, s.rug, f0) * espelho);
  // Luz que atravessa folha, orelha e cera: puxa para o tom quente da própria cor.
  let passa = s.trans * saturate(-nl * 0.75 + 0.25) * (0.35 + 0.65 * pow(saturate(dot(-v, l)), 3.0));
  c += q.sol_cor.rgb * mix(sol, 1.0, 0.15) * passa * base * vec3f(1.25, 1.1, 0.65) * 1.4;
  // Penugem: borda clara contra a luz.
  let pen = pow(1.0 - nv, 2.5) * s.penugem;
  c += (q.sol_cor.rgb * sol * (0.25 + 0.75 * saturate(nl + 0.5)) * 0.55 + luz_ambiente(s.n) * 0.7) * pen * sqrt(base + 0.02);
  // Ambiente. A fresta escurece puxando para a cor do material, não para o cinza.
  let ao = pow(vec3f(s.ao), vec3f(1.0) - s.cor * 0.55);
  let f = f0 + (max(vec3f(1.0 - s.rug), f0) - f0) * pow(1.0 - nv, 5.0);
  c += luz_ambiente(s.n) * base * ao;
  c += luz_ambiente(reflect(-v, s.n)) * f * ao * (1.0 - s.rug * 0.75) * espelho;
  if (some) { return c; }
  return c + luzes_perto(s, v, f0);
}

// ---------- neblina ----------

fn cor_neblina(dir: vec3f) -> vec3f {
  let k = saturate(dot(dir, q.sol_dir.xyz));
  let sobe = saturate(dir.y * 1.5 + 0.35);
  return mix(q.neblina.rgb * mix(0.82, 1.10, sobe), q.halo.rgb, pow(k, 5.0) * 0.55);
}
fn quanto_neblina(p: vec3f, d: f32) -> f32 {
  let n = textureSampleLevel(tex_ruido, smp_rep, p.xz * 0.016 + vec2f(q.olho.w * 0.0035, q.olho.w * 0.0014), 0.0).r;
  let r = length(p.xz) + (n - 0.5) * 9.0;
  // Fecha a mata atrás da vila. O que está entre a câmera e a vila continua limpo.
  let borda = smoothstep(q.neblina2.x, q.neblina2.y, r) * smoothstep(0.75, 1.30, d / q.tremor.z);
  let baixa = exp(-max(p.y, 0.0) / q.neblina2.z);
  let longe = 1.0 - exp(-d * q.neblina.w);
  return saturate(1.0 - (1.0 - borda * mix(0.72, 1.0, baixa)) * (1.0 - longe)) * q.neblina2.w;
}
fn nevoa_em(p: vec3f) -> f32 { return quanto_neblina(p, distance(p, q.olho.xyz)); }
fn com_neblina(c: vec3f, p: vec3f, nevoa: f32, raios: f32) -> vec3f {
  return mix(c, cor_neblina(normalize(p - q.olho.xyz)), nevoa) + q.halo.rgb * raios * q.halo.w;
}
// Sombra de canto e raios de sol deste ponto da tela.
fn da_tela(px: vec2f) -> vec2f { return textureSampleLevel(tex_tela, smp_lim, px * q.tela.zw, 0.0).rg; }

// Altura do terreno em qualquer ponto, interpolada.
fn altura(xz: vec2f) -> f32 {
  let n = vec2f(textureDimensions(tex_alt)) - 1.0;
  let g = clamp((xz / q.mapa.x + 0.5) * n, vec2f(0.0), n - 0.001);
  let i = vec2i(floor(g));
  let f = fract(g);
  let a = textureLoad(tex_alt, i, 0).r;
  let b = textureLoad(tex_alt, i + vec2i(1, 0), 0).r;
  let c = textureLoad(tex_alt, i + vec2i(0, 1), 0).r;
  let d = textureLoad(tex_alt, i + vec2i(1, 1), 0).r;
  return mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
}

// As duas nuvens que mudam o chão de um lugar para outro: uma larga e uma média.
fn nuvens(xz: vec2f) -> vec2f {
  return vec2f(textureSampleLevel(tex_ruido, smp_rep, xz * 0.021, 0.0).r, textureSampleLevel(tex_ruido, smp_rep, xz.yx * 0.11 + 0.31, 0.0).r);
}
// Verde da relva em cada lugar: fundo onde é úmido, vivo no meio, dourado onde o sol bate o dia todo. O chão e o mato
// fazem a mesma conta, e por isso a touceira tem a cor do gramado de onde ela sai.
const RELVA = vec3f(0.056, 0.106, 0.023);
fn tom_relva(nuvem: vec2f) -> vec3f {
  let t = saturate(0.5 + (nuvem.x - 0.5) * 1.7 + (nuvem.y - 0.5) * 0.6);
  return mix(mix(vec3f(0.031, 0.070, 0.021), RELVA, smoothstep(0.0, 0.5, t)), vec3f(0.092, 0.133, 0.028), smoothstep(0.5, 1.0, t));
}

// ---------- chuva e neve ----------

const NEVE = vec3f(0.74, 0.80, 0.90);
// Perto da fogueira, que arde no meio da vila, a neve não para.
fn frio(xz: vec2f) -> f32 {
  if (q.tempo.y <= 0.0) { return 0.0; }
  let r = length(xz);
  if (r > 5.0) { return q.tempo.y; }
  return q.tempo.y * smoothstep(1.9, 3.3, r + (textureSampleLevel(tex_ruido, smp_rep, xz * 0.13, 0.0).r - 0.5) * 2.2);
}
// Molha e cobre de neve uma superfície. `ceu` = quanto dela está a descoberto; `nu` = ruído que quebra a beira da neve.
fn ao_tempo(s: ptr<function, Sup>, ceu: f32, sobe: f32, nu: f32) {
  let agua = q.tempo.x * ceu * smoothstep(-0.4, 0.6, sobe);
  if (agua > 0.0) {
    (*s).cor *= 1.0 - 0.26 * agua;
    (*s).rug = mix((*s).rug, (*s).rug * 0.42, agua);
    (*s).penugem *= 1.0 - 0.6 * agua;
  }
  if (q.tempo.y > 0.0) {
    let cobre = smoothstep(0.30, 0.62, sobe * 0.75 + nu * 0.45 - (1.0 - frio((*s).p.xz) * ceu) * 1.1);
    (*s).cor = mix((*s).cor, NEVE, cobre);
    (*s).rug = mix((*s).rug, 0.78, cobre);
    (*s).penugem = mix((*s).penugem, 0.22, cobre);
    (*s).trans = mix((*s).trans, 0.25, cobre);
    (*s).metal *= 1.0 - cobre;
  }
}
fn sorte(p: vec2f) -> f32 { return fract(sin(dot(p, vec2f(12.9898, 78.233))) * 43758.547); }
// Anéis de pingo na água parada: cada quadrado do chão tem um, que nasce num ponto sorteado, abre e some.
fn pingos(xz: vec2f, lado: f32) -> vec2f {
  let g = floor(xz / lado);
  let t = q.olho.w * 1.7 + sorte(g) * 9.0;
  let k = floor(t);
  let c = (g + 0.3 + 0.4 * vec2f(sorte(g + k), sorte(g.yx - k))) * lado;
  let d = (xz - c) / lado;
  let r = length(d) + 1e-4;
  let f = fract(t);
  return d / r * sin((r - f * 0.36) * 70.0) * (1.0 - smoothstep(0.0, 0.09, abs(r - f * 0.36))) * (1.0 - f);
}

// Onde o pixel cai na tela, em UV, descontado o tremor deste quadro.
fn uv_firme(px: vec2f) -> vec2f { return (px - q.tremor.xy) * q.tela.zw; }
// Normal dobrada num quadrado: dois números em vez de três.
fn oct(e: vec2f) -> vec3f {
  var n = vec3f(e, 1.0 - abs(e.x) - abs(e.y));
  let t = saturate(-n.z);
  n.x += select(t, -t, n.x >= 0.0);
  n.y += select(t, -t, n.y >= 0.0);
  return normalize(n);
}
fn para_oct(v: vec3f) -> vec2f {
  let n = v / (abs(v.x) + abs(v.y) + abs(v.z));
  let dobra = (1.0 - abs(n.yx)) * select(vec2f(-1.0), vec2f(1.0), n.xy >= vec2f(0.0));
  return select(dobra, n.xy, n.z >= 0.0);
}

// O que cada ponto da tela guarda antes de receber luz. A luz vem depois, uma vez por ponto: com
// triângulo pequeno, iluminar junto com o desenho repetia a conta várias vezes no mesmo lugar.
struct Ponto {
  @location(0) cor: vec4f,    // cor / 1,25; a = luz própria
  @location(1) sup: vec4f,    // normal dobrada, aspereza
  @location(2) mat: vec4f,    // luz ambiente que chega, penugem, translúcido, metal
  @location(3) vel: vec2f,    // quanto andou na tela desde o quadro anterior, em UV
}
fn guardar(s: Sup, acende: f32, px: vec2f, antes: vec4f) -> Ponto {
  var o: Ponto;
  o.cor = vec4f(s.cor * 0.8, sqrt(saturate(acende / 8.0)));
  o.sup = vec4f(para_oct(s.n) * 0.5 + 0.5, s.rug, 1.0);
  o.mat = vec4f(s.ao, s.penugem, s.trans, s.metal);
  o.vel = uv_firme(px) - (antes.xy / antes.w * vec2f(0.5, -0.5) + 0.5);
  return o;
}
fn fim(c: vec3f, px: vec2f) -> vec4f {
  // O grão esconde os degraus do formato compacto de cor.
  return vec4f(max(c, vec3f(0.0)) * (1.0 + (grao(px) - 0.5) * 0.02), 1.0);
}

// Entorta a normal pela inclinação do relevo, sem precisar de tangente (Mikkelsen).
// `dh` = quanto a altura muda por pixel em x e em y.
fn entortar(n: vec3f, px_p: vec3f, py_p: vec3f, dh: vec2f) -> vec3f {
  let r1 = cross(py_p, n);
  let r2 = cross(n, px_p);
  let det = dot(px_p, r1);
  let g = sign(det) * (dh.x * r1 + dh.y * r2);
  return normalize(abs(det) * n - g);
}
