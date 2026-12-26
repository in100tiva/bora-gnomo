// O que é transparente: água do riacho, marcas no chão e partículas. Tudo depois dos sólidos.

// ---------- água ----------
// Riacho de maquete: resina escura e lisa que espelha a cena, com veios que descem na correnteza.
@group(2) @binding(0) var antes: texture_2d<f32>;      // a imagem do quadro anterior
@group(2) @binding(3) var prof: texture_depth_2d;      // o que há atrás da água

struct Agua {
  @builtin(position) pos: vec4f,
  @location(0) p: vec3f,
  @location(1) corre: vec4f,        // direção da correnteza, u já andados, u de lado a partir do eixo
}
@vertex fn vs_agua(@location(0) p: vec3f, @location(1) corre: vec4f) -> Agua {
  return Agua(q.vp * vec4f(p, 1.0), p, corre);
}
// Desenho esticado que desce o riacho, mais depressa no meio. Duas fases se revezam: assim a
// diferença de velocidade não estica o desenho sem fim.
fn veio(sw: vec2f, esc: vec2f) -> vec4f {
  let anda = 4.4 * exp(-sw.y * sw.y * 0.35) + 0.5;
  let a = fract(q.olho.w * 0.22);
  let b = fract(q.olho.w * 0.22 + 0.5);
  let na = textureSampleLevel(tex_ruido, smp_rep, vec2f(sw.x - anda * a, sw.y) * esc, 0.0);
  let nb = textureSampleLevel(tex_ruido, smp_rep, vec2f(sw.x - anda * b, sw.y) * esc + 0.41, 0.0);
  return mix(na, nb, abs(a * 2.0 - 1.0));
}
fn inclina(sw: vec2f, esc: vec2f, h: f32) -> vec2f {
  let e = 0.06;
  return vec2f(veio(sw + vec2f(e, 0.0), esc).r - h, veio(sw + vec2f(0.0, e), esc).r - h) / e;
}
fn longe_em(uv: vec2f) -> f32 {
  let d = textureLoad(prof, vec2i(uv * q.tela.xy), 0);
  return q.lente.z * q.lente.w / (q.lente.w - d * (q.lente.w - q.lente.z));
}
// Anda na direção do reflexo até passar por trás de algo que está na tela. `a` = quanto vale.
fn espelho(p: vec3f, r: vec3f, ruido: f32) -> vec4f {
  var t = 0.14 * (1.0 + ruido * 0.35);
  var de = 0.0;
  for (var k = 0; k < 16; k++) {
    let c = q.vp * vec4f(p + r * t, 1.0);
    let uv = c.xy / c.w * vec2f(0.5, -0.5) + 0.5;
    if (c.w <= 0.0 || any(uv <= vec2f(0.0)) || any(uv >= vec2f(1.0))) { break; }
    let atras = c.w - longe_em(uv);
    if (atras > 0.0 && atras < 0.30 + t * 0.35) {
      var ate = t;
      for (var j = 0; j < 4; j++) {
        let m = (de + ate) * 0.5;
        let c2 = q.vp * vec4f(p + r * m, 1.0);
        if (c2.w > longe_em(c2.xy / c2.w * vec2f(0.5, -0.5) + 0.5)) { ate = m; } else { de = m; }
      }
      let e = q.vp_ant * vec4f(p + r * ate, 1.0);
      let u = e.xy / e.w * vec2f(0.5, -0.5) + 0.5;
      let beira = min(min(u.x, u.y), min(1.0 - u.x, 1.0 - u.y));
      return vec4f(textureSampleLevel(antes, smp_lim, u, 0.0).rgb, smoothstep(0.0, 0.08, beira) * step(1.0, q.vento.w) * (1.0 - smoothstep(4.0, 13.0, ate)));
    }
    de = t;
    t *= 1.36;
  }
  return vec4f(0.0);
}
@fragment fn fs_agua(v: Agua) -> @location(0) vec4f {
  let vista = normalize(q.olho.xyz - v.p);
  let d = distance(q.olho.xyz, v.p);
  // Quanta água há entre a superfície e o que aparece atrás, no olhar e a prumo.
  let grosso = longe_em(v.pos.xy * q.tela.zw) - 1.0 / v.pos.w;
  let fina = grosso * vista.y;
  let sw = v.corre.zw;
  let longo = veio(sw, vec2f(0.040, 0.17));
  let curto = veio(sw + 7.0, vec2f(0.15, 0.40));
  // De longe a onda miúda é menor que um pixel: some antes de virar chuvisco.
  let miudo = saturate(1.35 - d * 0.022);
  let m = inclina(sw, vec2f(0.040, 0.17), longo.r) * 0.20 + inclina(sw + 7.0, vec2f(0.15, 0.40), curto.r) * 0.085 * miudo;
  var pg = vec2f(0.0);
  if (q.tempo.z > 0.0) { pg = (pingos(v.p.xz, 0.62) + pingos(v.p.zx + 5.3, 0.47)) * 0.75 * q.tempo.z * miudo; }
  let n = normalize(vec3f(-v.corre.x, 0.0, -v.corre.y) * m.x + vec3f(v.corre.y, 0.0, -v.corre.x) * m.y + vec3f(pg.x, 1.0, pg.y));
  let sol = sombra_sol(v.p, vec3f(0.0, 1.0, 0.0), v.pos.xy);
  let luz = sol * folhagem(v.p);
  // Corpo: âmbar no raso, verde-garrafa no fundo. A luz das folhas fica só no brilho: dentro da água
  // ela viraria disco de vitória-régia.
  let claro = q.sol_cor.rgb * sol * 0.28 + q.ceu.rgb;
  let turvo = 1.0 - exp(-grosso * 1.5);
  let corpo = mix(vec3f(0.070, 0.066, 0.030), vec3f(0.010, 0.036, 0.034), smoothstep(0.0, 0.42, fina)) * claro;
  // Reflexo: a própria cena, e onde ela não alcança, a copa das árvores com a neblina nas frestas.
  var r = reflect(-vista, n);
  r = normalize(vec3f(r.x, max(r.y, 0.03), r.z));
  // Lida já borrada: copa nítida no reflexo parece lasca boiando.
  let copa = textureSampleLevel(tex_ruido, smp_rep, (v.p.xz + r.xz / max(r.y, 0.2) * 12.0) * 0.024, 3.5).g;
  let fres = (0.030 + 0.97 * pow(1.0 - saturate(dot(n, vista)), 4.5)) * smoothstep(0.0, 0.05, fina);
  // Vista de cima, a água mostra o fundo: o desenho da copa só aparece no olhar rasante.
  let fora = cor_neblina(r) * mix(0.30, mix(0.13, 0.46, smoothstep(0.15, 0.60, copa)), smoothstep(0.35, 0.75, 1.0 - vista.y));
  let e = espelho(v.p, r, grao(v.pos.xy));
  var c = mix(corpo * turvo, mix(fora, e.rgb, e.a), fres);
  c += q.sol_cor.rgb * luz * brilho_ggx(n, vista, q.sol_dir.xyz, 0.14, vec3f(0.04));
  // Fogo e lampião brilhando na água.
  var s: Sup;
  s.p = v.p; s.n = n; s.cor = vec3f(0.02); s.rug = 0.24; s.ao = 1.0;
  c += luzes_perto(s, vista, vec3f(0.05)) * 1.6;
  // Espuma: rendada onde a água encosta em alguma coisa, e um fio ou outro acompanhando a corrente.
  let renda = veio(sw * 4.0 + 3.0, vec2f(0.6, 0.9)).r * 0.72 + curto.r * 0.28;
  let fio = smoothstep(0.70, 1.0, 1.0 - abs(longo.r - 0.58) * 7.0) * smoothstep(0.38, 0.62, curto.r);
  let encosta = smoothstep(0.015, 0.05, fina) * (1.0 - smoothstep(0.05, 0.19, fina));
  let neb = quanto_neblina(v.p, d);
  let espuma = 0.55 * (1.0 - neb) * saturate(smoothstep(0.50, 0.70, renda) * encosta + fio * mix(0.35, 0.75, miudo)) * smoothstep(0.0, 0.03, fina) + min(length(pg) * 0.34, 0.4) * (1.0 - neb);
  c = mix(c, vec3f(0.50, 0.53, 0.46) * (q.sol_cor.rgb * luz * 0.7 + q.ceu.rgb * 0.8), espuma);
  let a = 1.0 - (1.0 - turvo) * (1.0 - fres) * (1.0 - espuma);
  c = mix(c, cor_neblina(-vista) * a, neb) + q.halo.rgb * da_tela(v.pos.xy).g * q.halo.w * a;
  return vec4f(c, a);
}
// ---------- marcas no chão ----------

struct Marca {
  @builtin(position) pos: vec4f,
  @location(0) uv: vec2f,
  @location(1) cor: vec4f,
  @location(2) @interpolate(flat) k: vec4f,   // tipo, parâmetro, raio, tempo
  @location(3) p: vec3f,
}
// Grade 12x12 que veste o relevo do chão.
@vertex fn vs_marca(@builtin(vertex_index) vi: u32, @location(0) c: vec4f, @location(1) cor: vec4f, @location(2) k: vec4f) -> Marca {
  let cel = vi / 6u;
  let qx = array<vec2u, 6>(vec2u(0, 0), vec2u(0, 1), vec2u(1, 1), vec2u(0, 0), vec2u(1, 1), vec2u(1, 0))[vi % 6u];
  let g = vec2f(vec2u(cel % 12u, cel / 12u) + qx) / 12.0 * 2.0 - 1.0;
  let cs = vec2f(cos(c.w), sin(c.w));
  let l = g * c.z;
  let xz = c.xy + vec2f(l.x * cs.x + l.y * cs.y, l.y * cs.x - l.x * cs.y);
  var s: Marca;
  s.p = vec3f(xz.x, altura(xz) + 0.03, xz.y);
  // Puxa um fio para a câmera: não briga com a grama rasteira. O ponto de costura vem mais, por cima do capim alto; quem
  // está mesmo na frente dele, como uma casa, continua na frente.
  s.pos = q.vp * vec4f(s.p + normalize(q.olho.xyz - s.p) * select(0.06, 1.1, k.x > 3.5), 1.0);
  s.uv = g;
  s.cor = cor;
  s.k = vec4f(k.x, k.y, c.z, k.z);
  return s;
}
@fragment fn fs_marca(v: Marca) -> @location(0) vec4f {
  let r = length(v.uv);
  let ang = atan2(v.uv.y, v.uv.x);
  let px = fwidth(r) + 1e-4;
  let beira = fwidth(v.uv) * 1.2 + 1e-4;
  let esp = 0.055 / v.k.z;
  var a = 0.0;
  var cor = v.cor.rgb;
  if (v.k.x < 0.5) {
    // Anel de escolha: tracejado de linha de costura, girando devagar.
    let traco = smoothstep(0.30, 0.36, abs(fract(ang / TAU * v.k.y + q.olho.w * 0.05) - 0.5) + 0.12);
    a = (1.0 - smoothstep(esp, esp + px * 1.5, abs(r - 0.86))) * traco;
  } else if (v.k.x < 1.5) {
    // Alcance: miolo leve com a borda marcada.
    a = (1.0 - smoothstep(0.985 - px, 0.985, r)) * (0.10 + 0.55 * smoothstep(1.0 - esp * 3.0, 1.0 - esp * 1.2, r) + 0.12 * smoothstep(0.6, 1.0, r));
  } else if (v.k.x < 2.5) {
    // Sombra macia de quem está no ar.
    a = pow(saturate(1.0 - r), 1.6);
  } else if (v.k.x < 3.5) {
    // Onda que abre e some (toque do dedo).
    let f = v.k.y;
    a = (1.0 - smoothstep(0.0, 0.10, abs(r - f * 0.95))) * (1.0 - f);
  } else {
    // Ponto de costura: cruz onde a obra renderia mais, traço onde renderia menos. Linha grossa de ponta redonda, com um fio
    // escuro em volta para se ler também na grama ao sol.
    let u = abs(v.uv);
    let deitado = length(vec2f(max(u.x - 0.58, 0.0), u.y));
    let em_pe = length(vec2f(u.x, max(u.y - 0.58, 0.0)));
    let fio = min(deitado, select(9.0, em_pe, v.k.y > 0.5));
    let grosso = max(beira.x, beira.y);
    a = 1.0 - smoothstep(0.34, 0.34 + grosso, fio);
    cor = mix(vec3f(0.05, 0.07, 0.04), v.cor.rgb * 1.5, 1.0 - smoothstep(0.21, 0.21 + grosso, fio));
  }
  let luz = 0.35 + 0.65 * saturate(dot(q.sol_cor.rgb + q.ceu.rgb, vec3f(0.3)));
  let d = length(q.olho.xyz - v.p);
  let al = a * v.cor.a * (1.0 - quanto_neblina(v.p, d));
  return vec4f(cor * luz * al, al);
}

// ---------- partículas ----------

struct Part {
  @builtin(position) pos: vec4f,
  @location(0) uv: vec2f,
  @location(1) cor: vec4f,
  @location(2) @interpolate(flat) k: vec4f,   // tipo, semente, luz própria, livre
  @location(3) p: vec3f,
}
@vertex fn vs_part(@builtin(vertex_index) vi: u32, @location(0) c: vec4f, @location(1) cor: vec4f, @location(2) k: vec4f, @location(3) eixo: vec4f) -> Part {
  let g = array<vec2f, 6>(vec2f(-1, -1), vec2f(1, -1), vec2f(1, 1), vec2f(-1, -1), vec2f(1, 1), vec2f(-1, 1))[vi];
  let frente = normalize(q.olho.xyz - c.xyz);
  let lado = normalize(cross(vec3f(0.0, 1.0, 0.0), frente));
  let cima = cross(frente, lado);
  let cs = vec2f(cos(eixo.x), sin(eixo.x));
  let r = vec2f(g.x * cs.x - g.y * cs.y, g.x * cs.y + g.y * cs.x) * vec2f(1.0, eixo.y);
  var s: Part;
  s.p = c.xyz + (lado * r.x + cima * r.y) * c.w;
  s.pos = q.vp * vec4f(s.p, 1.0);
  s.uv = g;
  s.cor = cor;
  s.k = k;
  return s;
}
@fragment fn fs_part(v: Part) -> @location(0) vec4f {
  let r = length(v.uv);
  var a = 0.0;
  var n = vec3f(0.0, 1.0, 0.0);
  if (v.k.x < 0.5) {
    // Tufo de algodão: fumaça e poeira.
    let t = textureSampleLevel(tex_ruido, smp_rep, v.uv * 0.09 + v.k.y, 0.0).r;
    let f = textureSampleLevel(tex_ruido, smp_rep, v.uv * 0.27 + v.k.y * 3.1, 0.0).r;
    // O último fator zera antes da beira do quadrado, que senão corta o tufo reto.
    a = smoothstep(0.0, 0.55, 1.0 - r - (1.0 - t) * 0.42 - (f - 0.5) * 0.35) * smoothstep(1.0, 0.72, r);
    let z = sqrt(saturate(1.0 - r * r));
    let d = normalize(q.olho.xyz - v.p);
    n = normalize(d * z + vec3f(0.0, 1.0, 0.0) * v.uv.y * 0.8 + vec3f(f - 0.5, 0.3, t - 0.5));
  } else if (v.k.x < 1.5) {
    // Ponto de luz: vaga-lume, faísca.
    let m = saturate(1.0 - r);
    a = pow(m, 3.0) * 0.55 + smoothstep(0.80, 0.93, m) * 1.6;
  } else {
    // Cisco no ar.
    a = smoothstep(1.0, 0.2, r);
  }
  let d = length(q.olho.xyz - v.p);
  let neb = quanto_neblina(v.p, d);
  a *= v.cor.a;
  if (v.k.x < 0.5) {
    // O tufo se desfaz perto do chão e de qualquer peça: sem isto a panela o corta em linha reta.
    let atras = longe_em(v.pos.xy * q.tela.zw) - 1.0 / v.pos.w;
    a *= smoothstep(0.0, 0.35, v.p.y - altura(v.p.xz) + 0.05) * smoothstep(0.0, 0.28, atras);
  }
  if (v.k.z > 0.0) {
    // Luz própria soma em vez de cobrir.
    return vec4f(v.cor.rgb * a * v.k.z * (1.0 - neb), 0.0);
  }
  var s: Sup;
  s.p = v.p; s.n = n; s.cor = v.cor.rgb; s.rug = 1.0; s.ao = 1.0; s.penugem = 0.0; s.trans = 0.4; s.metal = 0.0;
  let sol = sombra_curta(v.p) * folhagem(v.p);
  var c = v.cor.rgb * (q.sol_cor.rgb * sol * saturate(dot(n, q.sol_dir.xyz) * 0.5 + 0.5) + luz_ambiente(n));
  // Fumaça só esquenta de leve perto do fogo: com a luz inteira ela virava chiclete.
  c += luzes_perto(s, n, vec3f(0.0)) * select(1.0, 0.35, v.k.x < 0.5);
  // E guarda a cor do algodão: céu azul mais brasa vermelha dariam fumaça roxa.
  if (v.k.x < 0.5) { c = mix(c, v.cor.rgb * dot(c, vec3f(1.0)) / dot(v.cor.rgb, vec3f(1.0)), 0.65); }
  c = mix(c, cor_neblina(normalize(v.p - q.olho.xyz)), neb);
  return vec4f(c * a, a);
}
