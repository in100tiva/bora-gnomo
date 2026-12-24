// Pinta a interface: cada peça é um retângulo que o fragmento recorta, tece, costura e ilumina.
struct Peca {
  ret: vec4f,    // centro e meio tamanho, em pixels
  cor: vec4f,
  cor2: vec4f,   // linha da costura, ou segunda cor
  forma: vec4f,  // tipo, raio do canto, a, b
  linha: vec4f,  // costura: recuo, ponto, grossura, fração feita; sombra: caminho até o pano, se ele é opaco
  tec: vec4f,    // material (-1 = liso), pixels por repetição, relevo, bisel
  uv: vec4f,     // pano: quanto da trama aparece, metal, verniz
  par: vec4f,    // giro, o que é (0 pano, 1 letra, 2 figura, 3 sombra, 4 fio de progresso, 5 cordão), borrão, semente
  corte: vec4f,  // x0, y0, x1, y1
}
struct Geral { tela: vec4f }  // largura, altura, tempo, pixels por unidade

@group(0) @binding(0) var<uniform> g: Geral;
@group(0) @binding(1) var<storage, read> pecas: array<Peca>;
@group(0) @binding(2) var m_cor: texture_2d_array<f32>;
@group(0) @binding(3) var m_rel: texture_2d_array<f32>;
@group(0) @binding(4) var rep: sampler;
@group(0) @binding(5) var t_letra: texture_2d<f32>;
@group(0) @binding(6) var t_fig: texture_2d<f32>;
@group(0) @binding(7) var lim: sampler;

const PI = 3.14159265;

struct V {
  @builtin(position) pos: vec4f,
  @location(0) p: vec2f,
  @location(1) uv: vec2f,
  @location(2) @interpolate(flat) i: u32,
}

@vertex fn vs(@builtin(vertex_index) v: u32, @builtin(instance_index) i: u32) -> V {
  let a = pecas[i];
  let c = vec2f(f32(v & 1u), f32(v >> 1u)) * 2.0 - 1.0;
  let qual = u32(a.par.y);
  var folga = 0.0;
  if (qual == 0u) { folga = 2.0; }
  if (qual == 3u) { folga = a.par.z * 1.5 + 1.0; }
  // O rabicho do balão sai do retângulo.
  if (a.forma.x == 5.0) { folga += abs(a.forma.w); }
  let b = a.ret.zw + folga;
  var p = c * b;
  let s = sin(a.par.x);
  let k = cos(a.par.x);
  var q = a.ret.xy + vec2f(p.x * k - p.y * s, p.x * s + p.y * k);
  // Sem giro, o retângulo já sai cortado: o que o recorte esconde não chega ao fragmento.
  if (a.par.x == 0.0) {
    let fica = min(max(q, a.corte.xy), a.corte.zw);
    p += fica - q;
    q = fica;
  }
  var o: V;
  o.pos = vec4f(q / g.tela.xy * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), 0.0, 1.0);
  o.p = p;
  o.uv = mix(a.uv.xy, a.uv.zw, p / b * 0.5 + 0.5);
  o.i = i;
  return o;
}

fn caixa(p: vec2f, b: vec2f, r: f32) -> f32 {
  let q = abs(p) - b + r;
  return length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

// Distância andada no contorno até o ponto dele mais perto de p, e o comprimento da volta toda.
fn volta(p: vec2f, b: vec2f, r: f32) -> vec2f {
  let a = max(b - r, vec2f(0.0));
  let arco = PI * 0.5 * r;
  let total = 4.0 * (a.x + a.y + arco);
  let lados = vec4f(2.0 * a.x + arco, 2.0 * a.y + arco, 2.0 * a.x + arco, 2.0 * a.y + arco);
  let q = abs(p) - a;
  if (q.x > 0.0 && q.y > 0.0) {
    // Canto: 0 = cima-direita, 1 = baixo-direita, 2 = baixo-esquerda, 3 = cima-esquerda.
    let canto = select(select(3, 2, p.y > 0.0), select(0, 1, p.y > 0.0), p.x > 0.0);
    let ang = atan2(q.y, q.x);
    let f = select(PI * 0.5 - ang, ang, canto == 1 || canto == 3) * r;
    if (canto == 0) { return vec2f(2.0 * a.x + f, total); }
    if (canto == 1) { return vec2f(lados.x + 2.0 * a.y + f, total); }
    if (canto == 2) { return vec2f(lados.x + lados.y + 2.0 * a.x + f, total); }
    return vec2f(lados.x + lados.y + lados.z + 2.0 * a.y + f, total);
  }
  if (b.y - abs(p.y) < b.x - abs(p.x)) {
    if (p.y < 0.0) { return vec2f(p.x + a.x, total); }
    return vec2f(lados.x + lados.y + a.x - p.x, total);
  }
  if (p.x > 0.0) { return vec2f(lados.x + p.y + a.y, total); }
  return vec2f(lados.x + lados.y + lados.z + a.y - p.y, total);
}

fn triangulo(p: vec2f, a: vec2f, b: vec2f, c: vec2f) -> f32 {
  let e0 = b - a; let e1 = c - b; let e2 = a - c;
  let v0 = p - a; let v1 = p - b; let v2 = p - c;
  let q0 = v0 - e0 * saturate(dot(v0, e0) / dot(e0, e0));
  let q1 = v1 - e1 * saturate(dot(v1, e1) / dot(e1, e1));
  let q2 = v2 - e2 * saturate(dot(v2, e2) / dot(e2, e2));
  let s = sign(e0.x * e2.y - e0.y * e2.x);
  let d = min(min(vec2f(dot(q0, q0), s * (v0.x * e0.y - v0.y * e0.x)), vec2f(dot(q1, q1), s * (v1.x * e1.y - v1.y * e1.x))), vec2f(dot(q2, q2), s * (v2.x * e2.y - v2.y * e2.x)));
  return -sqrt(d.x) * sign(d.y);
}

// Distância até a borda da peça: negativa dentro.
fn borda(a: Peca, p: vec2f) -> f32 {
  let b = a.ret.zw;
  let r = a.forma.y;
  let x = a.forma.z;
  let y = a.forma.w;
  switch u32(a.forma.x) {
    case 1u: { return (length(p / b) - 1.0) * min(b.x, b.y); }
    case 2u: { return max(length(p) - b.x, x - length(p)); }
    // Picote de tesoura: dente de altura x a cada y pixels, contado lado por lado para a quina cair no vão.
    case 3u: {
      let n = max(round(2.0 * b / y), vec2f(2.0));
      let q = abs(p) - b + x * abs(fract((p.yx / b.yx * 0.5 + 0.5) * n.yx) - 0.5) * 2.0;
      return length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0);
    }
    // Etiqueta: dois cantos cortados à esquerda e um furo.
    case 4u: {
      let corta = (-p.x + abs(p.y) - b.x - b.y + x) * 0.70710678;
      let furo = y - length(p - vec2f(-b.x + x * 0.95, 0.0));
      return max(max(caixa(p, b, r), corta), select(furo, -1e4, y <= 0.0));
    }
    // Balão: x = para onde pende o rabicho, y = comprimento (negativo = para cima). O triângulo nasce
    // no meio do balão e sai pela borda já com 13 pontos de cada lado, para não deixar vinco na emenda.
    case 5u: {
      let px = g.tela.w;
      let alto = b.y + abs(y);
      let c = clamp(x * 0.6, -b.x + r + 14.0 * px, b.x - r - 14.0 * px);
      let meio = 13.0 * px * alto / max(abs(y), 1.0);
      let t = triangulo(p, vec2f(c - meio, 0.0), vec2f(c + meio, 0.0), vec2f(x, sign(y) * alto));
      return min(caixa(p, b, r), t);
    }
    // Fita com rabo de andorinha de x pixels nas duas pontas.
    case 6u: { return max(caixa(p, b, r), (b.y * (1.0 - (b.x - abs(p.x)) / x) - abs(p.y)) / sqrt(1.0 + b.y * b.y / (x * x))); }
    // Papel rasgado à mão.
    case 7u: {
      // Ondas em número inteiro por volta, para o rasgo emendar onde o contorno fecha.
      let v = volta(p, b, r);
      let q = 2.0 * PI * v.x / v.y;
      let n = round(v.y * vec3f(0.11, 0.29, 0.71) / (2.0 * PI * g.tela.w));
      let s = a.par.w * 97.0;
      return caixa(p, b, r) + x * (0.5 + 0.22 * sin(q * n.x + s) + 0.17 * sin(q * n.y + 1.7 + s) + 0.11 * sin(q * n.z + 4.1 + s));
    }
    // Dois panos que se encontram no meio da altura.
    case 8u: { return max(caixa(p, b, r), fresta(a, p.x) - abs(p.y)); }
    // Agulha deitada: o furo fica à esquerda e a ponta à direita.
    case 9u: {
      let fina = abs(p.y) - b.y * (1.0 - pow(saturate(p.x / b.x * 0.5 + 0.5), 2.4));
      let furo = (1.0 - length((p + vec2f(b.x - 3.4 * b.y, 0.0)) / (b.y * vec2f(1.9, 0.42)))) * b.y * 0.42;
      return max(max(caixa(p, b, b.y), fina), furo);
    }
    // Triângulo de pé: x = largura do bico.
    case 10u: {
      let he = b.y - r;
      let r1 = max(x * 0.5 - r, 0.0);
      let r2 = b.x - r;
      let q = vec2f(abs(p.x), p.y);
      let k1 = vec2f(r2, he);
      let k2 = vec2f(r2 - r1, 2.0 * he);
      let ca = vec2f(q.x - min(q.x, select(r2, r1, q.y < 0.0)), abs(q.y) - he);
      let cb = q - k1 + k2 * saturate(dot(k1 - q, k2) / dot(k2, k2));
      let s = select(1.0, -1.0, (cb.x < 0.0) && (ca.y < 0.0));
      return s * sqrt(min(dot(ca, ca), dot(cb, cb))) - r;
    }
    // Meia elipse assentada, com os dois cantos de baixo arredondados.
    case 11u: {
      let q = vec2f(p.x, p.y - b.y + r);
      let e = vec2f(b.x - r, 2.0 * (b.y - r));
      let k0 = length(q / e);
      let curva = select(k0 * (k0 - 1.0) / max(length(q / (e * e)), 1e-6), -min(e.x, e.y), k0 < 1e-3);
      let d = vec2f(curva, q.y);
      return min(max(d.x, d.y), 0.0) + length(max(d, vec2f(0.0))) - r;
    }
    case 12u: { return max(length(p) - b.x, length(p - vec2f(x, y + b.x * 1.6)) - b.x * 1.6); }
    // Meia: x = largura do pé, y = quanto ele desce. O calcanhar fica em cima e o bico embaixo; o peito do
    // pé junta macio.
    case 13u: {
      let cano = caixa(p + vec2f(x * 0.25, y * 0.5), vec2f(b.x - x * 0.25, b.y - y * 0.5), r);
      let pe = caixa(p - vec2f(b.x - x * 0.5, 0.0), vec2f(x * 0.5, b.y), min(x * select(0.30, 0.46, p.y > 0.0), b.y));
      let k = 16.0 * g.tela.w * saturate((p.y + b.y) / (2.0 * b.y - y)) + 1e-3;
      let h = max(k - abs(cano - pe), 0.0) / k;
      return min(cano, pe) - h * h * k * 0.25;
    }
    default: { return caixa(p, b, r); }
  }
}

// Quanto cada pano se afasta do meio: nada até forma.z, e daí até a direita abre forma.w.
fn fresta(a: Peca, x: f32) -> f32 {
  let f = saturate((x - a.forma.z) / max(a.ret.z - a.forma.z, 1.0));
  return a.forma.w * f * f * (1.6 - 0.6 * f);
}

fn abre(c: vec3f) -> vec3f { return pow(c, vec3f(2.2)); }
fn fecha(c: vec3f) -> vec3f { return pow(max(c, vec3f(0.0)), vec3f(1.0 / 2.2)); }

// Um ponto de linha deitado: x ao longo, y atravessado. Devolve cobertura e brilho.
fn ponto(p: vec2f, meio: f32, grosso: f32) -> vec2f {
  let y = p.y + p.x * 0.07;
  let d = length(vec2f(max(abs(p.x) - meio + grosso, 0.0), y)) - grosso;
  // Luz de cima e as voltas da linha torcida, que só aparecem em linha grossa o bastante.
  let torce = sin((p.x + y * 1.3) / grosso * 2.4) * smoothstep(1.2, 2.4, grosso);
  return vec2f(saturate(0.5 - d), 0.88 + 0.24 * clamp(-y / grosso, -1.0, 1.0) + 0.09 * torce);
}

// Contorno de um polígono: distância com sinal, distância andada até o pé e o comprimento da volta.
fn em_volta_de(p: vec2f, lados: array<vec2f, 6>) -> vec3f {
  var v = lados;
  var perto = 1e12;
  var onde = 0.0;
  var andado = 0.0;
  var s = 1.0;
  for (var i = 0u; i < 6u; i++) {
    let a = v[i];
    let e = v[(i + 1u) % 6u] - a;
    let w = p - a;
    let l = length(e);
    let k = saturate(dot(w, e) / (l * l));
    let q = w - e * k;
    if (dot(q, q) < perto) { perto = dot(q, q); onde = andado + k * l; }
    // Os parênteses impedem que o compilador leia "<" e ">" como tipo.
    let c = vec3<bool>((w.y >= 0.0), (w.y < e.y), (e.x * w.y > e.y * w.x));
    if (all(c) || !any(c)) { s = -s; }
    andado += l;
  }
  return vec3f(s * sqrt(perto), onde, andado);
}

// Ponto da curva de Bézier A, B, C mais perto de p: a posição dele e o parâmetro (0..1).
fn na_curva(p: vec2f, A: vec2f, B: vec2f, C: vec2f) -> vec3f {
  let a = B - A;
  let b = A - 2.0 * B + C;
  let d = A - p;
  let kk = 1.0 / dot(b, b);
  let kx = kk * dot(a, b);
  let ky = kk * (2.0 * dot(a, a) + dot(d, b)) / 3.0;
  let kz = kk * dot(d, a);
  let q0 = ky - kx * kx;
  let q = kx * (2.0 * kx * kx - 3.0 * ky) + kz;
  let h = q * q + 4.0 * q0 * q0 * q0;
  var t = vec2f(0.0);
  if (h >= 0.0) {
    let x = (vec2f(sqrt(h), -sqrt(h)) - q) * 0.5;
    let u = sign(x) * pow(abs(x), vec2f(1.0 / 3.0));
    t = vec2f(saturate(u.x + u.y - kx));
  } else {
    let z = sqrt(-q0);
    let v = acos(q / (q0 * z * 2.0)) / 3.0;
    t = saturate(vec2f(2.0 * cos(v), -sin(v) * 1.7320508 - cos(v)) * z - kx);
  }
  let p0 = A + (2.0 * a + b * t.x) * t.x;
  let p1 = A + (2.0 * a + b * t.y) * t.y;
  if (dot(p - p0, p - p0) <= dot(p - p1, p - p1)) { return vec3f(p0, t.x); }
  return vec3f(p1, t.y);
}

@fragment fn fs(v: V) -> @location(0) vec4f {
  let a = pecas[v.i];
  let dpx = dpdx(v.p);
  let dpy = dpdy(v.p);
  let d = borda(a, v.p);
  let incl = vec2f(dpdx(d), dpdy(d));
  let dux = dpdx(v.uv);
  let duy = dpdy(v.uv);
  if (any(v.pos.xy < a.corte.xy) || any(v.pos.xy >= a.corte.zw)) { discard; }

  switch u32(a.par.y) {
    // Letra. Título grande ganha brilho de linha bordada.
    case 1u: {
      let k = textureSampleGrad(t_letra, lim, v.uv, dux, duy).r * a.cor.a;
      // Em janela pequena a linha não afina mais, senão vira xadrez.
      let bord = 1.0 + a.par.z * sin((v.pos.x + v.pos.y * 1.7) * 1.35 / max(g.tela.w, 1.0));
      return vec4f(a.cor.rgb * bord * k, k);
    }
    case 2u: {
      // Meio ponto do nível mais grosso para dentro da célula, senão a beira mistura a figura vizinha do mapa.
      let lado = f32(textureDimensions(t_fig).x);
      let h = 0.5 * exp2(max(ceil(log2(max(length(dux), length(duy)) * lado)), 0.0)) / lado;
      let t = textureSampleGrad(t_fig, lim, clamp(v.uv, a.uv.xy + h, a.uv.zw - h), dux, duy);
      // cor2.a: quanto a figura vira silhueta de uma cor só.
      let c = mix(t.rgb * a.cor.rgb, a.cor2.rgb * t.a, a.cor2.a);
      // Foto torta: a beira do corte sai macia, não em degraus.
      return vec4f(c, t.a) * a.cor.a * select(1.0, saturate(0.5 - d), a.par.x != 0.0);
    }
    case 3u: {
      // O pedaço que o próprio pano, opaco, vai tapar nem é pintado: linha.xy leva da sombra até ele.
      if (a.linha.z > 0.0 && borda(a, v.p + a.linha.xy) < -1.0) { discard; }
      let k = 1.0 - smoothstep(-a.par.z, a.par.z, d);
      return vec4f(a.cor.rgb, 1.0) * (k * a.cor.a);
    }
    // Fio de progresso: a linha vai sendo costurada por cima do risco de giz, reta ou em volta de um
    // círculo, que começa no alto e gira para a direita.
    case 4u: {
      let grosso = a.linha.z;
      var l = a.ret.z * 2.0;
      var x = v.p.x + a.ret.z;
      var y = v.p.y;
      if (a.forma.x == 1.0) {
        let raio = a.ret.z - grosso - 1.0;
        l = 2.0 * PI * raio;
        let ang = atan2(v.p.x, -v.p.y);
        x = select(ang, ang + 2.0 * PI, ang < 0.0) * raio;
        y = raio - length(v.p);
      }
      let n = max(round(l / a.linha.y), 2.0);
      let passo = l / n;
      let i = floor(clamp(x / passo, 0.0, n - 0.001));
      let q = vec2f(x - (i + 0.5) * passo, y);
      let feito = saturate(a.linha.w * n - i);
      let giz = ponto(q, passo * 0.28, grosso * 0.40).x * a.cor2.a;
      let meio = passo * 0.41;
      // O ponto cresce de onde a agulha entrou.
      let fio = ponto(vec2f(q.x + meio * (1.0 - feito), q.y), max(meio * feito, grosso), grosso);
      let k = fio.x * step(0.01, feito) * a.cor.a;
      let c = a.cor2.rgb * giz * (1.0 - k) + a.cor.rgb * fio.y * k;
      return vec4f(c, giz * (1.0 - k) + k);
    }
    // Cordão torcido que segue uma curva; com borrão, a sombra dele.
    case 5u: {
      let q = na_curva(v.p, a.uv.xy, a.uv.zw, a.linha.xy);
      let grosso = a.linha.z;
      let r = v.p - q.xy;
      let dr = length(r) - grosso;
      if (a.par.z > 0.0) { return vec4f(a.cor.rgb, 1.0) * (1.0 - smoothstep(-a.par.z, a.par.z, dr)) * a.cor.a; }
      let nc = r / grosso;
      let luz = 0.62 + 0.55 * dot(nc, normalize(vec2f(-0.42, -0.72)));
      let tg = (1.0 - q.z) * (a.uv.zw - a.uv.xy) + q.z * (a.linha.xy - a.uv.zw);
      let lado = dot(nc, vec2f(-tg.y, tg.x) / max(length(tg), 1e-4));
      let ao_longo = q.z * (length(a.uv.zw - a.uv.xy) + length(a.linha.xy - a.uv.zw)) * 0.9;
      let torce = sin(ao_longo / grosso * 1.8 + lado * 1.6) * smoothstep(1.0, 2.2, grosso);
      let k = saturate(0.5 - dr) * a.cor.a;
      return vec4f(a.cor.rgb * (luz + 0.10 * torce) * k, k);
    }
    default: {}
  }

  let dentro = saturate(0.5 - d);
  if (dentro <= 0.0) { discard; }
  // Cor chapada, como o véu da tela inteira: não há trama, quina nem costura para calcular.
  if (a.tec.x < 0.0 && a.tec.w <= 0.0 && a.linha.z <= 0.0) { return vec4f(a.cor.rgb, 1.0) * a.cor.a * dentro; }
  var c = abre(a.cor.rgb);
  var n = vec2f(0.0);
  if (a.tec.x >= 0.0) {
    var uv = v.p / a.tec.y + vec2f(a.par.w, a.par.w * 0.37);
    // O pano se afasta inteiro, com a trama junto.
    if (a.forma.x == 8.0) { uv.y -= sign(v.p.y) * fresta(a, v.p.x) / a.tec.y; }
    if (a.forma.x == 2.0) {
      // Argola é uma tira dobrada em roda: o veio acompanha a volta, um número inteiro de vezes.
      let voltas = max(round(PI * (a.ret.z + a.forma.z) / a.tec.y), 1.0);
      uv = vec2f((atan2(v.p.y, v.p.x) / (2.0 * PI) + 0.5) * voltas, length(v.p) / a.tec.y + a.par.w);
    }
    let m = i32(a.tec.x);
    // O pano está sempre de frente: o nível da textura é o mesmo na peça toda, sem precisar de derivada.
    let nivel = log2(f32(textureDimensions(m_cor).x) / a.tec.y);
    var t = textureSampleLevel(m_cor, rep, uv, m, nivel);
    if (a.uv.x < 1.0) {
      // Trama calma: primeiro saem as manchas largas, que num pano grande se repetem como xadrez; depois o
      // que sobrou se mistura com a cor média do material, que é o último nível da textura.
      let media = textureSampleLevel(m_cor, rep, uv, m, 12.0);
      let manchas = textureSampleLevel(m_cor, rep, uv, m, f32(textureNumLevels(m_cor)) - 4.0);
      let limpa = t.rgb * mix(vec3f(1.0), media.rgb / max(manchas.rgb, vec3f(0.01)), saturate(3.0 - 3.0 * a.uv.x));
      t = mix(media, vec4f(limpa, t.a), a.uv.x);
    }
    let r = textureSampleLevel(m_rel, rep, uv, m, nivel);
    c = t.rgb * 2.0 * mix(vec3f(1.0), c, t.a) * mix(1.0, r.a, 0.5 * a.uv.x);
    n = (r.xy * 2.0 - 1.0) * a.tec.z;
    if (a.forma.x == 2.0) {
      let e = normalize(v.p);
      n = vec2f(-e.y, e.x) * n.x + e * n.y;
    }
  }
  // Quina arredondada e tecido no relevo pegam a mesma luz, de cima à esquerda.
  if (a.tec.w > 0.0) {
    let k = smoothstep(-a.tec.w, 0.0, d);
    n += incl / max(length(incl), 1e-4) * k * k * 0.85;
  }
  let nn = normalize(vec3f(n, 1.0));
  let luz = max(dot(nn, normalize(vec3f(-0.42, -0.72, 0.95))) / 0.754, 0.12);
  if (a.uv.y > 0.0) {
    // Metal polido mostra o que está em volta: a janela em cima, a linha escura do horizonte e o rebatido
    // da mesa embaixo.
    let menor = min(a.ret.z, a.ret.w);
    let e = (v.p.y + v.p.x * 0.25 * menor / a.ret.z) / menor * 0.72 + n.y * 1.1 + n.x * 0.35;
    let brilha = mix(mix(0.72, 1.50, smoothstep(-1.15, -0.50, e)), 0.40, smoothstep(-0.42, 0.02, e)) + 0.55 * smoothstep(0.10, 0.85, e);
    c = mix(c * brilha, vec3f(1.0), saturate(brilha - 1.12) * 1.3);
  } else {
    c *= 0.22 + 0.78 * luz;
  }
  // Verniz: um brilho só, onde a quina olha para a luz.
  if (a.uv.z > 0.0) { c += vec3f(0.55) * a.uv.z * pow(max(dot(nn, vec3f(-0.177, -0.304, 0.936)), 0.0), 90.0); }
  let px = g.tela.w;
  c *= mix(1.0, 0.62, smoothstep(-1.6 * px, 0.0, d) * step(0.0, a.tec.x));
  var s = fecha(c);
  let pano = a.cor.a;

  if (a.linha.z > 0.0 && a.cor2.a > 0.0) {
    // A linha anda paralela à borda de verdade, `rec` para dentro.
    let rec = a.linha.x;
    // Daqui para lá nem a linha nem o afundado do pano aparecem.
    let longe = 4.0 * a.linha.z + 1.0;
    var ds = 0.0;
    var u = vec2f(0.0);
    if (a.forma.x == 1.0 || a.forma.x == 2.0) {
      let raio = min(a.ret.z, a.ret.w) - rec;
      ds = length(v.p) - raio;
      u = vec2f((atan2(v.p.y, v.p.x) + PI) * raio, 2.0 * PI * raio);
    } else if (a.forma.x == 4.0) {
      let b = a.ret.zw - rec;
      let x = max(a.forma.z - rec * 0.586, 1.0);
      let q = em_volta_de(v.p, array<vec2f, 6>(vec2f(x - b.x, -b.y), vec2f(b.x, -b.y), b, vec2f(x - b.x, b.y), vec2f(-b.x, b.y - x), vec2f(-b.x, x - b.y)));
      ds = q.x;
      u = q.yz;
    } else if (a.forma.x == 6.0) {
      // Fita leva duas costuras, uma em cada beira, que param antes do corte das pontas.
      ds = abs(v.p.y) - a.ret.w + rec;
      u = vec2f(v.p.x + a.ret.z, 2.0 * a.ret.z);
      if (abs(v.p.x) > a.ret.z - a.forma.z * (1.0 - abs(v.p.y) / a.ret.w) - rec * 1.4) { ds = 1e4; }
    } else if (a.forma.x == 10.0) {
      // A costura do triângulo encolhe com ele: a base sobe `rec` e os lados entram `rec`.
      let bico = max(a.forma.z * 0.5 - rec, 1.0);
      let b = a.ret.zw - rec * vec2f(1.35, 1.0);
      let alto = -b.y + rec * select(0.0, 0.9, a.forma.z < rec * 2.0);
      let q = em_volta_de(v.p, array<vec2f, 6>(vec2f(-bico, alto), vec2f(bico, alto), mix(vec2f(bico, alto), b, 0.5), b, vec2f(-b.x, b.y), mix(vec2f(-b.x, b.y), vec2f(-bico, alto), 0.5)));
      ds = q.x;
      u = q.yz;
    } else if (a.forma.x == 11.0) {
      // Só a curva leva costura; anda-se pelo ângulo, corrigido pela elipse.
      let e = vec2f(a.ret.z, 2.0 * a.ret.w) - rec;
      let q = vec2f(v.p.x, v.p.y - a.ret.w);
      let k0 = length(q / e);
      ds = k0 * (k0 - 1.0) / max(length(q / (e * e)), 1e-6);
      let volta_e = PI * (1.5 * (e.x + e.y) - sqrt(e.x * e.y));
      u = vec2f((atan2(q.y / e.y, q.x / e.x) + PI) / (2.0 * PI) * volta_e, volta_e);
      if (q.y > -rec) { ds = 1e4; }
    } else if (a.forma.x == 12.0) {
      // A costura segue o alto do morro.
      let raio = a.ret.z * 1.6 - rec;
      let q = v.p - vec2f(a.forma.z, a.forma.w + a.ret.z * 1.6);
      ds = length(q) - raio;
      u = vec2f((atan2(q.y, q.x) + PI) * raio, 2.0 * PI * raio);
    } else if (a.forma.x == 13.0) {
      // Contorno torto demais para medir: anda-se deitado ou em pé, conforme o lado.
      ds = d + rec;
      let fora = abs(dpx * incl.x + dpy * incl.y);
      u = vec2f(select(v.p.y, v.p.x, fora.y > fora.x), 4.0 * (a.ret.z + a.ret.w));
    } else {
      let b = a.ret.zw - rec;
      let r = max(a.forma.y - rec * 0.6, 5.0 * px);
      ds = caixa(v.p, b, r);
      if (abs(ds) < longe) { u = volta(v.p, b, r); }
    }
    if (abs(ds) >= longe) { return vec4f(s, 1.0) * pano * dentro; }
    let nper = max(round(u.y / (a.linha.y * 1.5)), 3.0);
    let per = u.y / nper;
    let q = vec2f((fract(u.x / per) - 0.5) * per, ds);
    // O pano afunda onde a linha aperta.
    s *= 1.0 - 0.22 * exp(-ds * ds / (a.linha.z * a.linha.z * 3.0));
    let f = ponto(q, a.linha.y * 0.5, a.linha.z);
    // A linha cobre o pano com a opacidade dela, mesmo quando não há pano.
    let fio = f.x * a.cor2.a;
    return vec4f(s * pano * (1.0 - fio) + a.cor2.rgb * f.y * fio, pano * (1.0 - fio) + fio) * dentro;
  }
  return vec4f(s, 1.0) * pano * dentro;
}
