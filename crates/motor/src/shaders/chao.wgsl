// O terreno: grade gerada no próprio shader a partir da textura de altura, com quatro chãos
// (terra, folhiço, relva, lodo) que se misturam pelo relevo de cada um.
struct Sai {
  @builtin(position) pos: vec4f,
  @location(0) p: vec3f,
  @location(1) n: vec3f,
  @location(2) antes: vec4f,
}

// Ordem das camadas em `Mat`: 14 terra, 15 folhiço, 16 relva, 17 lodo.
const PRIMEIRO: i32 = 14;

@vertex fn vs(@builtin(vertex_index) k: u32) -> Sai {
  let n = textureDimensions(tex_alt).x;
  let g = vec2i(i32(k % n), i32(k / n));
  let lim = i32(n) - 1;
  let h = textureLoad(tex_alt, g, 0).r;
  let passo = q.mapa.x / f32(lim);
  let hx = textureLoad(tex_alt, vec2i(min(g.x + 1, lim), g.y), 0).r - textureLoad(tex_alt, vec2i(max(g.x - 1, 0), g.y), 0).r;
  let hz = textureLoad(tex_alt, vec2i(g.x, min(g.y + 1, lim)), 0).r - textureLoad(tex_alt, vec2i(g.x, max(g.y - 1, 0)), 0).r;
  var s: Sai;
  s.p = vec3f((f32(g.x) / f32(lim) - 0.5) * q.mapa.x, h, (f32(g.y) / f32(lim) - 0.5) * q.mapa.x);
  s.n = normalize(vec3f(-hx, 2.0 * passo, -hz));
  s.pos = q.vp * vec4f(s.p, 1.0);
  s.antes = q.vp_ant * vec4f(s.p, 1.0);
  return s;
}

struct Soma { cor: vec3f, rel: vec4f, pen: f32, tr: f32, k: f32 }
// Junta um dos quatro chãos. Quem tem relevo mais alto naquele ponto aparece por cima.
// Função chamada quatro vezes, e não laço com listas: lista com índice variável é lenta na placa.
fn camada(ac: ptr<function, Soma>, i: i32, w: f32, tom: vec3f, p: vec2f, mip: f32, o1: vec2f, o2: vec2f, manda: f32) {
  if (w < 0.08) { return; }
  let f = fichas[i];
  let l = 1.0 / f.ladrilho;
  let u = p * l;
  let m = mip + log2(l);
  var r = textureSampleLevel(tex_rel, smp_rep, u + o1, i, m);
  var c = textureSampleLevel(tex_cor, smp_rep, u + o1, i, m);
  if (manda < 0.999) {
    let r2 = textureSampleLevel(tex_rel, smp_rep, u + o2, i, m);
    let c2 = textureSampleLevel(tex_cor, smp_rep, u + o2, i, m);
    let t = smoothstep(-0.12, 0.12, (r2.a - r.a) * 0.8 + 1.0 - 2.0 * manda);
    r = mix(r, r2, t);
    c = mix(c, c2, t);
  }
  let k = exp2(14.0 * (r.a * 0.5 + w));
  let t = c.rgb * 2.0;
  (*ac).cor += mix(t, t * tom, c.a) * k;
  (*ac).rel += r * k;
  (*ac).pen += f.penugem * k;
  (*ac).tr += f.trans * k;
  (*ac).k += k;
}

@fragment fn fs(v: Sai) -> Ponto {
  let uv = v.p.xz / q.mapa.x + 0.5;
  let m = textureSampleLevel(tex_masc, smp_lim, uv, 0.0);
  let nuvem = nuvens(v.p.xz);
  let media = nuvem.y;
  // Beira da água: o lodo aparece no barranco e dentro do leito.
  let molhado = saturate((0.02 - v.p.y) * 3.0 + (media - 0.5) * 0.8);
  var w = vec4f(m.r, m.b, m.g, 0.0);
  w = mix(w, vec4f(0.0, 0.0, 0.0, 1.0), smoothstep(0.25, 0.75, molhado));
  // No barranco a textura vista de cima esticaria: ali ela também anda com a altura.
  let nv = normalize(v.n);
  let ladeira = length(nv.xz);
  let pq = v.p.xz - nv.xz / max(ladeira, 1e-3) * v.p.y * smoothstep(0.2, 0.6, ladeira);
  let mip = log2(f32(textureDimensions(tex_cor).x)) + 0.5 * log2(max(length(dpdx(pq)) * length(dpdy(pq)), 1e-9)) - 0.25;
  // Dois recortes da mesma textura, trocados por uma nuvem, escondem a repetição.
  let idx = nuvem.x * 6.0 + media;
  let ia = floor(idx);
  let mist = smoothstep(0.38, 0.62, fract(idx));
  let oa = sin(vec2f(3.1, 7.3) * ia) * 0.5;
  let ob = sin(vec2f(3.1, 7.3) * (ia + 1.0)) * 0.5;
  // `o1` manda aqui; `o2` só é lido na faixa de troca, e ganha onde o relevo dele é mais alto.
  let o1 = select(oa, ob, mist > 0.5);
  let o2 = select(ob, oa, mist > 0.5);
  let manda = max(mist, 1.0 - mist);
  // Cores de base de cada chão, com variação larga para não ficar chapado.
  let quente = nuvem.x - 0.5;
  var ac: Soma;
  camada(&ac, PRIMEIRO, w.x, vec3f(0.205, 0.128, 0.072) * (1.0 + quente * 0.5), pq, mip, o1, o2, manda);
  camada(&ac, PRIMEIRO + 1, w.y, vec3f(0.190, 0.088, 0.036) * (1.0 + quente * 0.6), pq, mip, o1, o2, manda);
  camada(&ac, PRIMEIRO + 2, w.z, tom_relva(nuvem), pq, mip, o1, o2, manda);
  camada(&ac, PRIMEIRO + 3, w.w, vec3f(0.120, 0.092, 0.060), pq, mip, o1, o2, manda);
  let c = ac.cor / ac.k;
  let r = ac.rel / ac.k;
  var s: Sup;
  let i = (r.xy * 2.0 - 1.0) / max(sqrt(saturate(1.0 - dot(r.xy * 2.0 - 1.0, r.xy * 2.0 - 1.0))), 0.3);
  s.p = v.p;
  s.n = normalize(nv + vec3f(i.x, 0.0, i.y));
  // A água fica em -0,40: só o barranco brilha de molhado.
  let seco = smoothstep(-0.36, -0.12, v.p.y + (media - 0.5) * 0.1);
  // O contato escurece um pouco até a luz direta: miniatura apoiada na mesa.
  s.cor = c * mix(0.5, 1.0, seco) * (0.85 + 0.3 * media) * mix(0.72, 1.0, m.a);
  s.rug = clamp(r.b * mix(0.45, 1.0, seco), mix(0.1, 0.62, seco), 1.0);
  s.ao = m.a * mix(0.55, 1.0, r.a);
  s.penugem = ac.pen / ac.k;
  s.trans = ac.tr / ac.k;
  s.metal = 0.0;
  // Terra batida encharca e guarda poça nas partes baixas; a relva bebe a água.
  let terra = saturate(w.x * 1.3 - w.z);
  if (q.tempo.x > 0.0) {
    let agua = q.tempo.x * seco;
    s.cor *= 1.0 - agua * mix(0.16, 0.42, terra);
    s.rug = mix(s.rug, s.rug * 0.62, agua);
    let baixo = textureSampleLevel(tex_ruido, smp_rep, v.p.xz * 0.085 + 0.6, 0.0).r;
    let poca = agua * smoothstep(0.35, 0.75, terra) * smoothstep(0.52, 0.60, baixo + (0.5 - r.a) * 0.16) * smoothstep(0.980, 0.996, nv.y);
    if (poca > 0.0) {
      var nivel = nv;
      var anel = 0.0;
      if (q.tempo.z > 0.0) {
        let o = pingos(v.p.xz, 0.55) + pingos(v.p.zx + 3.7, 0.41);
        nivel = normalize(nv + vec3f(o.x, 0.0, o.y) * 0.55 * q.tempo.z);
        anel = min(length(o) * 0.5, 0.6) * q.tempo.z;
      }
      s.n = normalize(mix(s.n, nivel, poca));
      // Vista de cima a água quase não espelha: a poça ganha na cor o céu que ela mostraria.
      s.cor = mix(s.cor * (1.0 - 0.35 * poca), vec3f(0.15, 0.19, 0.24) + anel * 0.28, poca * 0.72);
      s.rug = mix(s.rug, 0.10, poca);
      s.ao = mix(s.ao, 1.0, poca * 0.6);
    }
  }
  if (q.tempo.y > 0.0) {
    // A neve enche primeiro os baixos. Onde se pisa ela derrete e mostra a terra.
    let cobre = frio(v.p.xz) * seco;
    let c0 = smoothstep(0.0, 0.34, cobre * 1.30 - 0.34 - r.a * 0.20 + (media - 0.5) * 0.5 - terra * 0.70);
    let fofo = textureSampleLevel(tex_ruido, smp_rep, v.p.xz * 0.23, 1.0).r - textureSampleLevel(tex_ruido, smp_rep, v.p.xz * 0.23 + vec2f(0.02, 0.013), 1.0).r;
    s.cor = mix(s.cor * (1.0 - 0.25 * cobre), NEVE * mix(0.80, 1.0, m.a) * (0.94 + 0.12 * media), c0);
    s.n = normalize(mix(s.n, normalize(nv + vec3f(fofo, 0.0, -fofo) * 1.6), c0));
    s.rug = mix(s.rug, 0.80, c0);
    s.ao = mix(s.ao, m.a, c0);
    s.penugem = mix(s.penugem, 0.12, c0);
    s.trans = mix(s.trans, 0.12, c0);
  }
  return guardar(s, 0.0, v.pos.xy, v.antes);
}
