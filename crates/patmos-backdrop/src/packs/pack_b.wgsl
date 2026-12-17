// Pack B: geometry and pattern. Crisp, antialiased shapes; detail toward the edges.
// Same contract as scenes.wgsl: animate only through ang / orbit / lap with whole numbers.

// One output pixel in uv units (for antialiasing widths).
fn b_px() -> f32 { return 2.0 / (u.res.y * max(g_zoom, 0.05)); }
// Motion cycles elapsed (0..motion over the loop). Only use it times a WHOLE number.
fn b_cyc() -> f32 { return ang(1.0) / TAU; }
// Half-width of the frame in uv units.
fn b_asp() -> f32 { return u.res.x / u.res.y / max(g_zoom, 0.05); }
// Filled shape from a signed distance (negative inside), softened over w.
fn b_fill(d: f32, w: f32) -> f32 { return 1.0 - smoothstep(-w, w, d); }
// Line of half-width hw along d = 0, softened over w.
fn b_line(d: f32, hw: f32, w: f32) -> f32 { return 1.0 - smoothstep(hw - w, hw + w, abs(d)); }
// Fade toward the dark base in the middle of the frame: k is how much survives at the center.
fn b_calm(col: vec3<f32>, k: f32) -> vec3<f32> { return mix(u.c0.rgb, col, k + (1.0 - k) * edge()); }
fn b_edge_at(s: vec2<f32>) -> f32 { return smoothstep(0.1, 1.0, length(s * vec2<f32>(0.55, 0.9))); }
fn b_screen(a: vec3<f32>, b: vec3<f32>) -> vec3<f32> {
    return 1.0 - (1.0 - a) * (1.0 - clamp(b, vec3<f32>(0.0), vec3<f32>(1.0)));
}
fn b_mod(x: vec2<f32>, m: vec2<f32>) -> vec2<f32> { return x - m * floor(x / m); }
// Pointy-top hex lattice (neighbor spacing 1): xy = local offset, zw = cell center.
fn b_hexcell(p: vec2<f32>) -> vec4<f32> {
    let s = vec2<f32>(1.0, 1.7320508);
    let a = b_mod(p, s) - s * 0.5;
    let b = b_mod(p - s * 0.5, s) - s * 0.5;
    let g = select(b, a, dot(a, a) < dot(b, b));
    return vec4<f32>(g, p - g);
}
// Hex "radius" (0.5 on the outline of a lattice cell).
fn b_hexd(g: vec2<f32>) -> f32 {
    let q = abs(g);
    return max(q.x, dot(q, vec2<f32>(0.5, 0.8660254)));
}

// ---------------------------------------------------------------- 0 Kaleidoscope Bloom
fn b_kaleido(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let px = b_px();
    let r = length(p);
    let n = 6.0;
    let sector = TAU / n;
    // Rotating by TAU/n per cycle is seamless for an n-fold pattern.
    let a0 = atan2(p.y, p.x) + ang(1.0) / n;
    let a = abs(fract(a0 / sector + 0.5) - 0.5) * sector;
    let q = vec2<f32>(cos(a), sin(a)) * r;
    var col = u.c0.rgb + accent(1.0) * 0.06 * smoothstep(2.2, 0.6, r);
    for (var i = 0; i < 6; i++) {
        let fi = f32(i);
        let c = vec2<f32>(0.5 + 0.3 * fi, 0.1 + 0.09 * sin(ang(1.0) + fi * 1.3));
        let rad = 0.16 + 0.06 * fi + 0.025 * sin(ang(2.0) + fi * 2.1);
        let d = length(q - c) - rad;
        let tone = accent(fi * 0.38 + 0.25 * sin(ang(1.0) + fi));
        col = b_screen(col, tone * b_fill(d, px) * 0.24);
        col += accent(fi * 0.38 + 0.7) * b_line(d, 0.0025, px) * 0.5;
    }
    // A thin bead ring and an outer ring frame the bloom.
    col += accent(1.6) * b_line(r - 0.36, 0.002, px) * 0.35;
    col += accent(1.8) * b_fill(length(q - vec2<f32>(cos(sector * 0.5), sin(sector * 0.5)) * 0.36) - 0.018, px) * 0.6;
    col += accent(1.8) * b_fill(length(q - vec2<f32>(0.36, 0.0)) - 0.012, px) * 0.6;
    col += accent(0.9) * b_line(r - 2.4, 0.003, px) * 0.4;
    return b_calm(col, 0.45);
}

// ---------------------------------------------------------------- 1 Polygon Rings
// Apothem distance to a regular n-gon: equals the apothem on the outline.
fn b_ngon(p: vec2<f32>, n: f32) -> f32 {
    let s = TAU / n;
    let a = atan2(p.y, p.x);
    let b = floor(a / s + 0.5) * s;
    return cos(a - b) * length(p);
}
fn b_polys(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let px = b_px();
    let side = max(b_asp() - 0.95, 0.9);
    var col = u.c0.rgb;
    for (var s = 0; s < 2; s++) {
        let sg = select(-1.0, 1.0, s == 1);
        let q = p - vec2<f32>(sg * side, 0.0);
        for (var k = 0; k < 7; k++) {
            let fk = f32(k);
            let n = 3.0 + f32(k % 4);
            let dir = select(-1.0, 1.0, k % 2 == 0) * sg;
            let rr = rot(ang(dir) / n + fk * 0.4) * q;
            let rad = 0.2 + 0.125 * fk + 0.015 * sin(ang(1.0) + fk);
            let d = b_ngon(rr, n) - rad;
            let tone = accent(fk * 0.3 + sg * 0.25);
            col += tone * (b_line(d, 0.003 + 0.0006 * fk, px) * 0.75 + exp(-abs(d) * 45.0) * 0.1);
            col += tone * b_fill(d, px) * 0.022;
        }
    }
    return b_calm(col, 0.3);
}

// ---------------------------------------------------------------- 2 Hex Glow
fn b_hexes(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let sc = 3.2;
    let px = b_px() * sc;
    let hc = b_hexcell(p * sc);
    let d = b_hexd(hc.xy);
    let c = hc.zw / sc;
    let h = hash21(floor(hc.zw * 2.0 + 0.5) + 3.7);
    let sweep = pow(0.5 + 0.5 * cos(TAU * (dot(c, vec2<f32>(0.33, 0.14)) - b_cyc())), 8.0);
    let tw = 0.5 + 0.5 * sin(ang(1.0 + floor(h * 2.0)) + h * TAU);
    let tone = accent(h * 0.7 + dot(c, vec2<f32>(0.25, 0.15)));
    let tile = b_fill(d - 0.45, px);
    let rim = b_line(d - 0.45, 0.012, px);
    var col = u.c0.rgb + accent(0.5) * 0.03;
    // Honeycomb line art; the passing light fills the cells it crosses.
    col += tone * rim * (0.22 + 0.7 * sweep + 0.15 * h * tw);
    let inner = (0.12 * h * tw + 0.6 * sweep) * (0.55 + 0.45 * d / 0.45);
    col = mix(col, b_screen(col, tone * inner), tile);
    return b_calm(col, 0.3);
}

// ---------------------------------------------------------------- 3 Flowing Lines
fn b_lines(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let px = b_px();
    var acc = vec3<f32>(0.0);
    var haze = vec3<f32>(0.0);
    for (var j = 0; j < 2; j++) {
        let fj = f32(j);
        let sg = select(1.0, -1.0, j == 1);
        let f1 = 0.8 + 0.25 * fj;
        let a1 = p.x * f1 + ang(1.0) * sg + fj * 2.0 + g_seed;
        let yc = sg * 0.64 + 0.15 * sin(a1);
        let dyc = 0.15 * f1 * cos(a1);
        let f2 = 0.55 + 0.2 * fj;
        let a2 = p.x * f2 - ang(1.0) + fj * 1.3 + g_seed * 0.7;
        let w = 0.2 * sin(a2);
        let dw = 0.2 * f2 * cos(a2);
        for (var i = 0; i < 18; i++) {
            let t = f32(i) / 17.0 * 2.0 - 1.0;
            let slope = dyc + dw * t;
            let d = (p.y - (yc + w * t)) / sqrt(1.0 + slope * slope);
            acc += accent(t * 0.6 + fj + 0.5) * b_line(d, 0.0022, px);
        }
        let g = (p.y - yc) / (abs(w) + 0.06);
        haze += accent(fj + 0.5) * exp(-g * g) * 0.07;
    }
    let col = u.c0.rgb + haze + acc * 0.6 / (1.0 + 0.35 * acc);
    return b_calm(col, 0.5);
}

// ---------------------------------------------------------------- 4 Rainbow Arcs
fn b_arcs(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let px = b_px();
    let k = 6.0;
    let aa = px * k;
    var col = u.c0.rgb;
    let cx = b_asp() * 0.92;
    for (var s = 0; s < 2; s++) {
        let sg = select(-1.0, 1.0, s == 1);
        let r = length(p - vec2<f32>(sg * cx, -1.1));
        // Bands travel outward 4 per cycle; colors repeat every 4 bands, so the loop is exact.
        let v = r * k - 4.0 * b_cyc() + f32(s) * 2.0;
        let id = floor(v);
        let f = fract(v);
        let band = smoothstep(0.1, 0.1 + aa * 1.5, f) * (1.0 - smoothstep(1.0 - aa * 1.5, 1.0, f));
        let reach = smoothstep(2.3, 1.1, r);
        let tone = accent(id * 0.5) * (0.7 + 0.4 * f);
        col = mix(col, tone, band * reach * 0.85);
        col += accent(id * 0.5) * b_line(f - 0.97, 0.004 * k, aa) * reach * 0.15;
    }
    return b_calm(col, 0.35);
}

// ---------------------------------------------------------------- 5 Diamond Lattice
fn b_diamonds(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let sc = 3.0;
    let q = rot(PI * 0.25) * p * sc;
    let px = b_px() * sc;
    let id = floor(q);
    let f = fract(q) - 0.5;
    let cu = rot(-PI * 0.25) * (id + 0.5) / sc;
    let wave = 0.5 + 0.5 * sin(length(cu * vec2<f32>(0.6, 1.0)) * 3.0 - ang(1.0));
    let h = hash21(id + 11.0);
    let s = 0.14 + 0.22 * wave;
    let d = max(abs(f.x), abs(f.y));
    let tone = accent(dot(cu, vec2<f32>(0.35, 0.2)) + 0.6 * wave + 0.3 * h);
    var col = u.c0.rgb + tone * 0.03;
    col += tone * b_line(0.5 - d, 0.008, px) * 0.14;
    col += tone * b_line(d - s - 0.07, 0.012, px) * (0.15 + 0.4 * wave);
    let facet = 0.88 + 0.12 * clamp((f.y - f.x) / max(s, 0.05), -1.0, 1.0);
    col = mix(col, (tone * (0.4 + 0.55 * wave) + u.c0.rgb * 0.3) * facet, b_fill(d - s, px) * 0.9);
    return b_calm(col, 0.3);
}

// ---------------------------------------------------------------- 6 Sunburst
fn b_sunburst(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let px = b_px();
    let dd = p - vec2<f32>(0.0, -1.45);
    let r = max(length(dd), 1e-3);
    let a = atan2(dd.x, dd.y); // 0 straight up; the branch cut points down, off screen
    // 14 light/dark wedge pairs, turning one pair per cycle.
    let v = a / TAU * 14.0 + b_cyc();
    let aa = px / r * 14.0 / TAU;
    let mask = smoothstep(0.25 - aa, 0.25 + aa, abs(fract(v) - 0.5));
    let glow = exp(-r * 0.85);
    let base = mix(u.c0.rgb, accent(1.0 + r * 0.25), clamp(glow * 1.1, 0.0, 1.0));
    let alt = mix(u.c0.rgb, accent(0.4 + r * 0.25), clamp(glow * 1.35 + 0.07, 0.0, 1.0));
    var col = mix(base, alt, mask * (0.35 + 0.65 * edge()));
    // Fine counter-turning rays.
    let v2 = a / TAU * 42.0 - b_cyc();
    let aa2 = px / r * 42.0 / TAU;
    col += accent(1.7) * b_line(fract(v2) - 0.5, 0.03, aa2) * glow * 0.18;
    col += accent(1.9) * exp(-r * 2.4) * 0.35;
    return col;
}

// ---------------------------------------------------------------- 7 Sliding Bands
fn b_bands(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let px = b_px();
    let dir = vec2<f32>(cos(0.5), sin(0.5));
    let perp = vec2<f32>(-dir.y, dir.x);
    let k = 1.8;
    let bend = 0.25 * sin(dot(p, perp) * 1.1 + ang(1.0));
    // Bands slide 4 per cycle and colors repeat every 4 bands: seamless.
    let v = (dot(p, dir) + bend) * k - 4.0 * b_cyc();
    let id = floor(v);
    let f = fract(v);
    let aa = px * k * 1.5;
    let tone = mix(accent(id * 0.5), accent(id * 0.5 + 0.5), smoothstep(0.0, 1.0, f));
    let shade = mix(0.55 + 0.45 * f, 0.55, smoothstep(1.0 - aa, 1.0, f));
    var col = mix(u.c0.rgb, tone * shade, 0.85);
    col += tone * b_line(f - 0.94, 0.008, aa) * 0.25;
    return b_calm(col, 0.25);
}

// ---------------------------------------------------------------- 8 Halftone Waves
fn b_halftone(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let g = 0.075;
    let px = b_px();
    var q = p / g;
    let odd = fract(floor(q.y) * 0.5) * 2.0;
    q.x += 0.5 * odd;
    let id = floor(q);
    let f = fract(q) - 0.5;
    let c = (id + 0.5 - vec2<f32>(0.5 * odd, 0.0)) * g;
    let w1 = sin(c.x * 2.1 + c.y * 0.8 + ang(1.0));
    let w2 = sin(length(c - vec2<f32>(0.0, -1.6)) * 4.0 - ang(2.0));
    let w3 = sin(c.y * 2.6 - c.x * 0.6 - ang(1.0) + 1.0);
    let fld = clamp(0.5 + 0.2 * (w1 + w2 + 0.8 * w3), 0.0, 1.0);
    let e = b_edge_at(g_scr - (p - c) * g_zoom);
    let rad = 0.47 * fld * (0.2 + 0.8 * e);
    let tone = accent(fld * 1.2 + c.x * 0.15);
    var col = u.c0.rgb + accent(0.6) * 0.04;
    col = mix(col, tone * (0.55 + 0.45 * fld), b_fill(length(f) - rad, px / g));
    return col;
}

// ---------------------------------------------------------------- 9 Paper Layers
fn b_paper(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let px = b_px();
    var col = u.c0.rgb + accent(1.0) * 0.06 * (1.0 - abs(p.y));
    // Bottom: five layers, back to front, each casting a soft shadow on the one behind.
    for (var i = 0; i < 5; i++) {
        let fi = f32(i);
        let h = hash21(vec2<f32>(fi, 4.0 + g_seed));
        let fr = 0.9 + 0.5 * h + 0.2 * fi;
        let m = select(1.0, -1.0, i % 2 == 1);
        let yb = -0.3 - 0.13 * fi + 0.09 * sin(p.x * fr + ang(m) + h * TAU)
            + 0.03 * sin(p.x * fr * 2.3 - ang(m) + fi);
        let dd = p.y - yb;
        col *= 1.0 - exp(-max(dd, 0.0) * 20.0) * 0.45;
        let tone = mix(u.c0.rgb * 1.2, accent(0.2 + fi * 0.35), 0.35 + 0.14 * fi);
        col = mix(col, tone * (1.0 - 0.25 * clamp(-dd * 2.5, 0.0, 1.0)), b_fill(dd, px));
    }
    // Top: three layers hanging down.
    for (var i = 0; i < 3; i++) {
        let fi = f32(i);
        let h = hash21(vec2<f32>(fi, 9.0 + g_seed));
        let fr = 0.8 + 0.6 * h + 0.25 * fi;
        let m = select(-1.0, 1.0, i % 2 == 1);
        let yt = 0.62 + 0.11 * fi + 0.07 * sin(p.x * fr + ang(m) + h * TAU)
            + 0.025 * sin(p.x * fr * 2.1 + ang(m) + fi * 2.0);
        let dd = yt - p.y;
        col *= 1.0 - exp(-max(dd, 0.0) * 20.0) * 0.45;
        let tone = mix(u.c0.rgb * 1.2, accent(1.4 + fi * 0.3), 0.3 + 0.15 * fi);
        col = mix(col, tone * (1.0 - 0.25 * clamp(-dd * 2.5, 0.0, 1.0)), b_fill(dd, px));
    }
    return col;
}

// ---------------------------------------------------------------- 10 Venn Circles
fn b_venn(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let px = b_px();
    let asp = b_asp();
    let n = clamp(ceil(asp * 1.4) + 1.0, 4.0, 9.0);
    var col = u.c0.rgb;
    for (var row = 0; row < 2; row++) {
        let sg = select(-1.0, 1.0, row == 1);
        for (var i = 0; i < 9; i++) {
            let fi = f32(i);
            if (fi >= n) { break; }
            let h = hash21(vec2<f32>(fi, f32(row) + 9.0));
            let x = (fi / (n - 1.0) * 2.0 - 1.0) * asp * 0.95 + sg * 0.25;
            let m = select(1.0, -1.0, (i + row) % 2 == 0);
            let c = vec2<f32>(x, sg * (0.95 + 0.1 * h)) + orbit(m, 0.16, h * TAU + fi);
            let rad = 0.42 + 0.22 * h + 0.04 * sin(ang(2.0) + fi);
            let d = length(p - c) - rad;
            let tone = accent(fi * 0.45 + h + f32(row) * 0.8);
            col = b_screen(col, tone * b_fill(d, px) * 0.3);
            col += tone * b_line(d, 0.0028, px) * 0.45;
            col += tone * b_line(d + 0.05, 0.0018, px) * 0.18;
        }
    }
    return b_calm(col, 0.4);
}

// ---------------------------------------------------------------- 11 Iso Cubes
fn b_cubes(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let sc = 2.6;
    let px = b_px() * sc;
    let hc = b_hexcell(p * sc);
    let g = hc.xy;
    let c = hc.zw / sc;
    // Three faces: whichever of the up / lower-left / lower-right directions g leans toward.
    let dT = g.y;
    let dL = dot(g, vec2<f32>(-0.8660254, -0.5));
    let dR = dot(g, vec2<f32>(0.8660254, -0.5));
    let mx = max(dT, max(dL, dR));
    let mn = min(dT, min(dL, dR));
    let mid = dT + dL + dR - mx - mn;
    let ed = (mx - mid) / 1.7320508;
    var shade = 0.42;
    if (dT >= mx) { shade = 1.0; } else if (dL >= mx) { shade = 0.68; }
    let h = hash21(floor(hc.zw * 2.0 + 0.5) + 1.3);
    let sweep = pow(0.5 + 0.5 * cos(TAU * (dot(c, vec2<f32>(0.24, -0.12)) - b_cyc())), 6.0);
    let tone = accent(h * 0.6 + c.x * 0.12 + c.y * 0.1);
    let lit = shade * (0.4 + 0.25 * h) + 0.45 * sweep * shade;
    let lines = max(b_line(ed, 0.014, px), b_line(b_hexd(g) - 0.5, 0.014, px));
    var col = mix(u.c0.rgb, tone, clamp(lit, 0.0, 1.0) * 0.85);
    col = mix(col, u.c0.rgb * 0.7, lines * 0.85);
    return b_calm(col, 0.3);
}

// ---------------------------------------------------------------- 12 Crosshatch Flow
fn b_hatch(uv: vec2<f32>) -> vec3<f32> {
    let p = uv;
    let px = b_px();
    let n1 = fbmn(p * 0.45 + orbit(1.0, 0.25, 0.0), 3);
    let n2 = fbmn(p * 0.45 + vec2<f32>(5.3, 2.1) + orbit(1.0, 0.25, 2.0), 3);
    let k = 16.0;
    let d1 = vec2<f32>(cos(0.6), sin(0.6));
    let d2 = vec2<f32>(cos(2.2), sin(2.2));
    // Lines drift two spacings per cycle: whole number, seamless.
    let a = dot(p, d1) * k + n1 * 9.0 - 2.0 * b_cyc();
    let b = dot(p, d2) * k + n2 * 9.0 + 2.0 * b_cyc();
    let aa = (k + 4.0) * px;
    let la = b_line(fract(a) - 0.5, 0.07, aa);
    let lb = b_line(fract(b) - 0.5, 0.07, aa);
    let ma = smoothstep(0.35, 0.62, n2);
    let mb = smoothstep(0.38, 0.65, n1);
    var col = u.c0.rgb + accent(n1 * 2.0) * 0.04;
    col += accent(0.3 + n1 * 1.5) * la * (0.2 + 0.6 * ma) * 0.6;
    col += accent(1.3 + n2 * 1.5) * lb * (0.2 + 0.6 * mb) * 0.6;
    col += accent(2.0) * la * lb * ma * mb * 0.35;
    return b_calm(col, 0.25);
}

// ---------------------------------------------------------------- 13 Guilloche
fn b_rosette(q: vec2<f32>, px: f32, sg: f32) -> vec3<f32> {
    let r = length(q);
    let th = atan2(q.y, q.x);
    let ri = 1.0 / max(r, 0.05);
    var acc = vec3<f32>(0.0);
    for (var i = 0; i < 14; i++) {
        let fi = f32(i);
        let ph = fi / 14.0 * TAU;
        let a1 = 9.0 * th + ph + ang(sg);
        let a2 = 4.0 * th - ang(sg) + fi * 0.3;
        let f = 0.66 + 0.12 * sin(a1) + 0.035 * sin(a2);
        let df = 1.08 * cos(a1) + 0.14 * cos(a2);
        let d = (r - f) / sqrt(1.0 + df * df * ri * ri);
        acc += accent(fi / 14.0 * 2.0 + sg * 0.3) * b_line(d, 0.0022, px);
    }
    for (var i = 0; i < 8; i++) {
        let fi = f32(i);
        let a1 = 6.0 * th + fi / 8.0 * TAU - ang(sg);
        let f = 0.3 + 0.07 * sin(a1);
        let df = 0.42 * cos(a1);
        let d = (r - f) / sqrt(1.0 + df * df * ri * ri);
        acc += accent(1.5 + fi / 8.0) * b_line(d, 0.002, px) * 0.8;
    }
    acc += accent(1.0) * smoothstep(0.95, 0.2, r) * 0.05;
    return acc;
}
fn b_guilloche(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let px = b_px();
    let side = max(b_asp() - 1.0, 0.95);
    var acc = b_rosette(p - vec2<f32>(-side, 0.0), px, 1.0) + b_rosette(p - vec2<f32>(side, 0.0), px, -1.0);
    let col = u.c0.rgb + acc * 0.7 / (1.0 + 0.3 * acc);
    return b_calm(col, 0.4);
}

// ---------------------------------------------------------------- 14 Prism Facets
fn b_facets(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let sc = 2.4;
    let px = b_px() * sc;
    let q = p * sc;
    let s = vec2<f32>(q.x - q.y * 0.57735027, q.y * 1.15470054);
    let cell = floor(s);
    let f = fract(s);
    let up = f.x + f.y > 1.0;
    let ff = select(f, 1.0 - f, up);
    let ed = min(min(ff.x, ff.y), 1.0 - ff.x - ff.y) * 0.8660254;
    let h = hash21(cell + select(vec2<f32>(0.0), vec2<f32>(0.5, 0.0), up) + 5.1);
    let cs = cell + select(vec2<f32>(1.0 / 3.0), vec2<f32>(2.0 / 3.0), up);
    let cen = vec2<f32>(cs.x + 0.5 * cs.y, cs.y * 0.8660254) / sc;
    let sweep = pow(0.5 + 0.5 * cos(TAU * (dot(cen, vec2<f32>(0.22, 0.11)) + b_cyc())), 5.0);
    let tw = 0.5 + 0.5 * sin(ang(1.0 + floor(h * 3.0)) + h * TAU);
    let tone = accent(cen.x * 0.22 + cen.y * 0.35 + h * 0.3);
    // Each triangle is a low pyramid: three faces, lit from the upper left.
    let b3 = 1.0 - ff.x - ff.y;
    let fl = select(1.0, -1.0, up);
    let li = normalize(vec2<f32>(-0.45, 0.9));
    let s1 = dot(vec2<f32>(-0.8660254, 0.5) * fl, li);
    let s2 = dot(vec2<f32>(0.0, -1.0) * fl, li);
    let s3 = dot(vec2<f32>(0.8660254, 0.5) * fl, li);
    var m1 = ff.x;
    var sa = s1;
    var m2 = ff.y;
    var sb = s2;
    if (ff.y < ff.x) { m1 = ff.y; sa = s2; m2 = ff.x; sb = s1; }
    if (b3 < m1) { m2 = m1; sb = sa; m1 = b3; sa = s3; } else if (b3 < m2) { m2 = b3; sb = s3; }
    let sh = mix(0.5 * (sa + sb), sa, smoothstep(0.0, px * 1.8, m2 - m1));
    let lit = (0.3 + 0.25 * h + 0.2 * tw * h + 0.45 * sweep) * (0.72 + 0.38 * sh);
    var col = mix(u.c0.rgb, tone, clamp(lit, 0.0, 1.0) * 0.85);
    col = mix(col, u.c0.rgb * 0.8, (1.0 - smoothstep(0.008, 0.008 + px * 1.5, ed)) * 0.75);
    return b_calm(col, 0.25);
}

fn pack_b(i: u32, uv: vec2<f32>) -> vec3<f32> {
    switch i {
        case 0u: { return b_kaleido(uv); }
        case 1u: { return b_polys(uv); }
        case 2u: { return b_hexes(uv); }
        case 3u: { return b_lines(uv); }
        case 4u: { return b_arcs(uv); }
        case 5u: { return b_diamonds(uv); }
        case 6u: { return b_sunburst(uv); }
        case 7u: { return b_bands(uv); }
        case 8u: { return b_halftone(uv); }
        case 9u: { return b_paper(uv); }
        case 10u: { return b_venn(uv); }
        case 11u: { return b_cubes(uv); }
        case 12u: { return b_hatch(uv); }
        case 13u: { return b_guilloche(uv); }
        case 14u: { return b_facets(uv); }
        default: { return u.c0.rgb; }
    }
}
