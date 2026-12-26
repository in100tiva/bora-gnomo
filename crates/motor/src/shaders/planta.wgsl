// Mato: milhares de cópias pequenas que balançam com o vento e abrem caminho para quem passa.
struct Ent {
  @location(0) p: vec3f,
  @location(1) n: vec2f,
  @location(2) uv: vec2f,
  @location(3) cor: vec4f,
  @location(4) a: vec4u,
  @location(6) i0: vec4f,           // posição, escala
  @location(7) i1: vec4f,           // cor do pé, giro
}
struct Sai {
  @builtin(position) pos: vec4f,
  @location(0) p: vec3f,
  @location(1) n: vec3f,
  @location(2) uv: vec2f,
  @location(3) cor: vec4f,
  @location(4) @interpolate(flat) mat: f32,
  @location(5) antes: vec4f,
  @location(6) brilho: f32,
  @location(7) neve: f32,
}

// Lugar de `Folha` em `Mat`. O que é folha e é verde acompanha o tom do gramado; flor e folha seca ficam com a cor delas.
const FOLHA: u32 = 26u;

// Lugar no mundo e, em w, quanto a rajada deita este ponto.
fn no_mundo(e: Ent) -> vec4f {
  let cs = vec2f(cos(e.i1.w), sin(e.i1.w));
  // A neve pesa: o mato abaixa.
  let l = e.p * e.i0.w * vec3f(1.0, 1.0 - 0.42 * frio(e.i0.xz), 1.0);
  var p = e.i0.xyz + vec3f(l.x * cs.x + l.z * cs.y, l.y, l.z * cs.x - l.x * cs.y);
  let bal = f32(e.a.z) / 255.0;
  var f = 0.0;
  if (bal > 0.0) {
    let t = q.olho.w;
    let fase = dot(e.i0.xz, vec2f(0.9, 1.3));
    // Rajada: uma onda larga que atravessa a clareira, sempre no mesmo rumo. Se seguisse o vento, cada grau que
    // ele vira valeria pelo tempo todo já passado, e o mato tremeria.
    let r = textureSampleLevel(tex_ruido, smp_rep, e.i0.xz * 0.013 - vec2f(0.8, 0.6) * t * 0.035, 0.0).b;
    f = q.vento.z * bal * (0.05 + 0.22 * r * r);
    let osc = sin(t * 1.9 + fase) * 0.6 + sin(t * 3.7 + fase * 2.3 + e.p.x * 4.0) * 0.3;
    var d = q.vento.xy * f * (1.0 + osc);
    // Quem passa empurra.
    for (var k = 0u; k < u32(q.mapa.w); k++) {
      let g = q.empurra[k];
      let v = e.i0.xz - g.xy;
      let dist = length(v);
      let forca = saturate(1.0 - dist / g.z);
      d += v / (dist + 0.05) * forca * forca * bal * g.w;
    }
    let alt = max(l.y, 0.05);
    p.x += d.x * alt * 2.2;
    p.z += d.y * alt * 2.2;
    p.y -= dot(d, d) * alt * 1.6;
  }
  return vec4f(p, f);
}

@vertex fn vs(e: Ent) -> Sai {
  var s: Sai;
  let n = oct(e.n);
  let cs = vec2f(cos(e.i1.w), sin(e.i1.w));
  let m = no_mundo(e);
  s.p = m.xyz;
  s.n = vec3f(n.x * cs.x + n.z * cs.y, n.y, n.z * cs.x - n.x * cs.y);
  s.uv = e.uv;
  var tom = e.i1.rgb;
  if ((e.a.x & 127u) == FOLHA && e.cor.g > e.cor.r) {
    // Folha deitada mostra o lado claro: a rajada passa pelo gramado como uma onda de luz.
    tom *= tom_relva(nuvens(e.i0.xz)) / RELVA * (1.0 + 1.6 * min(m.w, 0.3));
  }
  s.cor = vec4f(e.cor.rgb * e.cor.rgb * tom, e.cor.a);
  s.mat = f32(e.a.x & 127u);
  s.brilho = f32(e.a.w) / 255.0;
  // Mais branco em cima, onde o floco para.
  s.neve = frio(e.i0.xz) * saturate(0.30 + 2.2 * e.p.y * e.i0.w);
  s.pos = q.vp * vec4f(s.p, 1.0);
  s.antes = q.vp_ant * vec4f(s.p, 1.0);
  return s;
}
@vertex fn vs_sombra(e: Ent) -> @builtin(position) vec4f {
  return q.luz_vp * vec4f(no_mundo(e).xyz, 1.0);
}

@fragment fn fs(v: Sai, @builtin(front_facing) frente: bool) -> Ponto {
  let c = i32(v.mat + 0.5);
  let f = fichas[c];
  let kx = 1.0 / f.ladrilho;
  let t = textureSample(tex_cor, smp_rep, v.uv * kx, c);
  let r = textureSample(tex_rel, smp_rep, v.uv * kx, c);
  var s: Sup;
  s.p = v.p;
  let i = r.xy * 2.0 - 1.0;
  var n = normalize(v.n);
  // O avesso também olha para cima: folha fina acende dos dois lados. Virado para o chão, meio tufo sairia marrom.
  if (!frente) { n = vec3f(-n.x, abs(n.y), -n.z); }
  // A normal puxa para cima: moita iluminada como volume, sem folha preta solta.
  n = normalize(mix(n, vec3f(0.0, 1.0, 0.0), 0.35));
  s.n = entortar(n, dpdx(v.p), dpdy(v.p), -vec2f(dot(i, dpdx(v.uv)), dot(i, dpdy(v.uv))));
  let base = t.rgb * 2.0;
  s.cor = mix(base, base * v.cor.rgb, t.a);
  // Folha fina não espelha: contra o sol a relva acende por dentro, não fica branca. Molhada, brilha um pouco.
  s.rug = clamp(r.b, 0.62, 1.0) * (1.0 - 0.30 * q.tempo.x);
  s.cor *= 1.0 - 0.14 * q.tempo.x;
  s.ao = v.cor.a * r.a;
  s.penugem = f.penugem;
  s.trans = f.trans;
  s.metal = 0.0;
  if (v.neve > 0.0) {
    let cobre = smoothstep(0.30, 0.62, v.neve * 0.85 + (r.a - 0.5) * 0.4) * 0.92;
    s.cor = mix(s.cor, NEVE, cobre);
    s.trans = mix(s.trans, 0.25, cobre);
  }
  return guardar(s, v.brilho * (0.15 + 2.6 * q.ceu.w), v.pos.xy, v.antes);
}
