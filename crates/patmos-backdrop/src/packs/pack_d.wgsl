// ================================================================ Pack D: fluid & abstract color
// Every function/const here is prefixed `d_`. Animation only via ang/orbit/lap (whole numbers).

// Visible half-width of the frame in uv units (uv height spans about -1..1).
fn d_aspect() -> f32 { return u.res.x / max(u.res.y, 1.0) / max(g_zoom, 0.05); }

// Same falloff as edge(), at an arbitrary screen position.
fn d_edge_at(s: vec2<f32>) -> f32 {
    return smoothstep(0.1, 1.0, length(s * vec2<f32>(0.55, 0.9)));
}

// Fade detail toward `base` in the middle of the frame; lo is how much survives there.
fn d_calm(c: vec3<f32>, base: vec3<f32>, lo: f32) -> vec3<f32> {
    return mix(base, c, lo + (1.0 - lo) * edge());
}

// Smooth staircase: plateaus at whole numbers with soft steps of width k. Continuous.
fn d_stair(t: f32, k: f32) -> f32 {
    return floor(t) + smoothstep(0.5 - k, 0.5 + k, fract(t));
}

// ---------------------------------------------------------------- 0 Marbled Ink
fn d_marble(uv: vec2<f32>) -> vec3<f32> {
    let p = uv * 0.8;
    let o = orbit(1.0, 0.35, 0.0);
    let q = vec2<f32>(fbmn(p + o, 3), fbmn(p + vec2<f32>(5.2, 1.3) - o.yx, 3));
    let r = p + 1.8 * (q - 0.5);
    let s = fbmn(r * 1.4 + orbit(1.0, 0.25, 2.0) + vec2<f32>(3.1, 7.7), 3);
    // A gentle comb on top of the warp gives the classic marbled curls.
    let v = r.y * 1.1 + 0.35 * sin(r.x * 1.3 + ang(1.0)) + 2.4 * s;
    let t = v * 5.5;
    let fw = max(fwidth(t), 1e-4);
    let k = clamp(fw * 1.2, 0.08, 0.5);
    let st = d_stair(t, k);
    // Every other band is dark ink; the rest are palette pigments.
    let ink = 0.5 + 0.5 * cos(st * PI);
    let pig = accent(st * 0.37 + s * 1.5) * 0.8;
    var col = mix(u.c0.rgb * 0.9 + accent(st * 0.37) * 0.06, pig, ink * 0.9);
    // Thin pale veins where the bands meet.
    let fv = fract(t) - 0.5;
    let vein = exp(-fv * fv / (k * k * 0.25 + 1e-4));
    col += mix(vec3<f32>(1.0), accent(st * 0.37 + 1.0), 0.5) * vein * 0.12;
    return d_calm(col, u.c0.rgb + accent(0.5) * 0.06, 0.35);
}

// ---------------------------------------------------------------- 1 Liquid Plasma
fn d_plasma(uv: vec2<f32>) -> vec3<f32> {
    let p = uv;
    let w = vec2<f32>(
        fbmn(p * 0.6 + orbit(1.0, 0.4, 0.0), 2),
        fbmn(p * 0.6 + vec2<f32>(3.0, 7.0) + orbit(1.0, 0.4, 2.5), 2),
    );
    let q = p + 1.4 * (w - 0.5);
    let a = ang(1.0);
    var v = sin(q.x * 1.7 + a) + sin(q.y * 2.3 - a + 1.0);
    v += sin((q.x + q.y) * 1.2 - a + 2.0) + sin(length(q - vec2<f32>(1.0, 0.4)) * 2.6 + a);
    v *= 0.25;
    let t = v * 1.4 + w.x * 1.2 + 0.5;
    let lum = smoothstep(-0.9, 0.8, v);
    var col = mix(u.c0.rgb, accent(t), 0.15 + 0.7 * lum);
    // Glossy sheen riding the plasma's level lines.
    let ridge = pow(0.5 + 0.5 * cos(v * 7.0), 8.0);
    col += accent(t + 0.8) * ridge * 0.22 * lum;
    return d_calm(col, u.c0.rgb + accent(t) * 0.08, 0.4);
}

// ---------------------------------------------------------------- 2 Liquid Chrome
fn d_chrome(uv: vec2<f32>) -> vec3<f32> {
    let p0 = uv * 1.1;
    let sw = vec2<f32>(
        noise(p0 * 0.5 + orbit(1.0, 0.5, 0.0)),
        noise(p0 * 0.5 + vec2<f32>(9.0, 4.0) + orbit(1.0, 0.5, 2.0)),
    ) - 0.5;
    let p = p0 + sw * 1.2;
    // Height field from a few rotated sine swells, with an analytic gradient.
    var g = vec2<f32>(0.0);
    for (var i = 0; i < 5; i++) {
        let fi = f32(i);
        let th = fi * 1.13 + g_seed * 0.7;
        let k = vec2<f32>(cos(th), sin(th)) * (3.2 + 1.3 * fi);
        let m = f32(1 - 2 * (i % 2));
        let ph = dot(k, p) + ang(m) + fi * 1.7;
        let amp = 0.5 / (1.0 + fi * 0.6);
        g += amp * k * cos(ph);
    }
    let n = normalize(vec3<f32>(-g * 0.3, 1.0));
    let r = vec3<f32>(2.0 * n.z * n.x, 2.0 * n.z * n.y, 2.0 * n.z * n.z - 1.0);
    // Studio environment: dark floor, palette sky, a bright horizon streak.
    let sky = smoothstep(-0.25, 0.55, r.y);
    var env = mix(u.c0.rgb * 0.5 + accent(0.2) * 0.04, accent(1.1 + r.x * 0.7) * 0.9, sky);
    env += accent(2.0) * exp(-abs(r.y - 0.08) * 22.0) * 0.5;
    let spec = pow(max(dot(r, normalize(vec3<f32>(-0.4, 0.6, 0.7))), 0.0), 40.0);
    env += mix(vec3<f32>(1.0), accent(1.8), 0.4) * spec * 0.5;
    return d_calm(env, u.c0.rgb + accent(1.0) * 0.05, 0.4);
}

// ---------------------------------------------------------------- 3 Flow Strands
fn d_strands(uv: vec2<f32>) -> vec3<f32> {
    let p = uv;
    let n1 = fbmn(p * 0.55 + orbit(1.0, 0.3, 0.0), 3);
    let n2 = fbmn(p * 1.3 + vec2<f32>(4.0, 2.0) + orbit(1.0, 0.2, 1.7), 2);
    // Level lines of a stream function are the streamlines of a smooth flow.
    let psi = p.y * 0.9 + 1.1 * n1 + 0.22 * n2 + 0.12 * sin(p.x * 0.8 + ang(1.0));
    let t = psi * 24.0;
    let fw = max(fwidth(t), 1e-4);
    let id = floor(t);
    let f = fract(t) - 0.5;
    let h = hash21(vec2<f32>(id, 7.0));
    let core = 1.0 - smoothstep(0.0, fw * 1.2 + 0.05, abs(f));
    let soft = exp(-f * f * 14.0);
    let pulse = 0.5 + 0.5 * sin(p.x * 1.4 - ang(1.0 + floor(h * 2.0)) + h * TAU);
    var k = (core * 0.55 + soft * 0.3) * (0.25 + 0.75 * h) * (0.35 + 0.65 * pulse);
    // Where strands get denser than pixels, fall back to their average glow.
    k = mix(k, 0.22, smoothstep(0.25, 0.6, fw));
    var col = u.c0.rgb + accent(n1 * 2.0) * 0.06;
    col += accent(h * 1.2 + n1 * 1.6 + p.x * 0.08) * k * (0.2 + 0.8 * edge()) * 1.1;
    return col;
}

// ---------------------------------------------------------------- 4 Fluted Glass
fn d_blobs(q: vec2<f32>) -> vec3<f32> {
    let asp = d_aspect();
    var col = u.c0.rgb;
    for (var i = 0; i < 5; i++) {
        let fi = f32(i);
        let h = hash21(vec2<f32>(fi * 1.7, g_seed + 5.0));
        let x0 = (fi / 4.0 - 0.5) * 1.7 * asp;
        let c = vec2<f32>(x0, 0.35 * sin(fi * 2.3 + h * 4.0)) + orbit(1.0, 0.45 + 0.2 * h, fi * 1.9 + h * TAU) * vec2<f32>(1.2, 0.9);
        let d = q - c;
        let w = smoothstep(0.62, 0.0, length(d) * (0.9 + 0.5 * h));
        col = mix(col, accent(fi * 0.55 + h) * 1.1, w * 0.9);
    }
    return col;
}
fn d_fluted(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let wd = 0.2;
    let sx = p.x / wd;
    let s = fract(sx) - 0.5;
    let fw = max(fwidth(sx), 1e-4);
    // Each flute is a little cylindrical lens: it shifts and stretches its slice of the scene.
    let q = vec2<f32>(p.x - s * wd * 1.6, p.y + 0.06 * s * s);
    var col = d_blobs(q);
    let shade = 0.8 + 0.2 * cos(s * PI);
    let hl = pow(smoothstep(0.1, 0.45, s), 3.0) * 0.12;
    let groove = mix(0.7, 1.0, smoothstep(0.0, fw * 1.5, 0.5 - abs(s)));
    col = col * shade * groove + accent(1.9) * hl * (0.4 + 0.6 * edge());
    return d_calm(col, u.c0.rgb + accent(0.6) * 0.06, 0.55);
}

// ---------------------------------------------------------------- 5 Oil Slick
fn d_oil(uv: vec2<f32>) -> vec3<f32> {
    let p = uv * 0.9;
    let w = vec2<f32>(
        fbmn(p + orbit(1.0, 0.3, 0.0), 2),
        fbmn(p + vec2<f32>(6.0, 2.0) + orbit(1.0, 0.3, 3.0), 2),
    );
    let th = fbmn(p * 1.3 + 2.2 * w + orbit(1.0, 0.15, 1.0), 4);
    let mask = smoothstep(0.38, 0.52, th);
    // Thin-film interference: the palette cycles quickly with film thickness.
    let bands = th * 14.0 + w.x * 2.0;
    let iri = accent(bands);
    let sheen = 0.5 + 0.5 * cos(bands * PI + 1.0);
    var col = u.c0.rgb * 0.85 + accent(w.y * 2.0) * 0.04;
    col += iri * mask * (0.3 + 0.45 * sheen);
    let rim = exp(-pow((th - 0.4) * 22.0, 2.0));
    col += mix(vec3<f32>(1.0), accent(bands + 1.0), 0.5) * rim * 0.15;
    return d_calm(col, u.c0.rgb * 0.9 + accent(0.5) * 0.05, 0.35);
}

// ---------------------------------------------------------------- 6 Smoke Plumes
fn d_smoke_n(p: vec2<f32>, t: f32) -> f32 {
    let q = p - vec2<f32>(0.0, t * 1.4);
    let w = noise(q * vec2<f32>(1.2, 0.8) + vec2<f32>(5.0, 1.0));
    return fbmn(vec2<f32>(q.x * 2.4 + 1.6 * w, q.y * 1.2), 3);
}
fn d_smoke(uv: vec2<f32>) -> vec3<f32> {
    let p0 = uv - seed_off();
    let asp = d_aspect();
    // Two copies of the rising smoke, half a loop apart, cross-faded: seamless upward flow.
    let t = lap(0.0, 1.0);
    let a = d_smoke_n(uv, t);
    let b = d_smoke_n(uv + vec2<f32>(13.7, 5.3), fract(t + 0.5));
    let wa = sin(PI * t) * sin(PI * t);
    let wb = 1.0 - wa;
    let n = 0.5 + (a * wa + b * wb - 0.5) / sqrt(wa * wa + wb * wb);
    var env = 0.0;
    var hue = 0.0;
    for (var i = 0; i < 4; i++) {
        let fi = f32(i);
        let side = select(-1.0, 1.0, i % 2 == 0);
        let cx = side * asp * (0.42 + 0.4 * floor(fi * 0.5));
        let wid = 0.12 + 0.22 * clamp(p0.y + 1.0, 0.0, 2.5);
        let sway = 0.18 * sin(p0.y * 1.8 + ang(1.0) * side + fi * 2.0);
        let dx = (p0.x - cx - sway) / wid;
        let e = exp(-dx * dx);
        env += e;
        hue += e * fi * 0.45;
    }
    hue /= max(env, 1e-3);
    env = min(env, 1.0) * smoothstep(1.3, -0.4, p0.y);
    let wisp = pow(1.0 - abs(n * 2.0 - 1.0), 5.0);
    let dens = env * (wisp * 0.8 + smoothstep(0.45, 0.8, n) * 0.35);
    var col = u.c0.rgb + accent(0.3) * 0.05 * smoothstep(0.5, -1.0, p0.y);
    col += accent(hue + 0.3 + n * 1.2 + (p0.y + 1.0) * 0.3) * dens * 1.1;
    col += accent(hue + 1.8) * pow(dens, 3.0) * 0.3;
    col += accent(1.5) * exp(-(p0.y + 1.1) * 2.5) * 0.2 * (0.6 + 0.4 * n);
    return d_calm(col, u.c0.rgb + accent(0.3) * 0.05, 0.4);
}

// ---------------------------------------------------------------- 7 Watercolor
fn d_water(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let asp = d_aspect();
    let w = vec2<f32>(
        fbmn(uv * 0.9 + orbit(1.0, 0.25, 0.0), 2),
        fbmn(uv * 0.9 + vec2<f32>(8.0, 3.0) + orbit(1.0, 0.25, 2.0), 2),
    ) - 0.5;
    let f = fbmn(uv * 2.2 + 1.2 * w + vec2<f32>(2.0, 9.0), 4) - 0.5;
    var col = u.c0.rgb + accent(0.5) * 0.03;
    // Washes of pigment around the frame; their ragged rims come from the shared noise.
    for (var i = 0; i < 6; i++) {
        let fi = f32(i);
        let h = hash21(vec2<f32>(fi * 3.1, g_seed + 2.0));
        let ax = (fi + 0.5) / 6.0 * TAU + h * 0.7;
        let c = vec2<f32>(cos(ax) * asp * 0.85, sin(ax) * 0.95) + orbit(1.0, 0.12, h * TAU);
        let rr = 0.45 + 0.3 * h;
        let d = length((p - c) * vec2<f32>(0.8, 1.0)) / rr;
        let x = 1.0 + 0.35 * f + 0.25 * w.x * sin(fi * 2.0) - d; // > 0 inside the wash
        let m = smoothstep(0.0, 0.025, x);
        // Pigment piles up at the drying edge; the middle stays thin and bright.
        let dens = 0.35 + 0.65 * exp(-x * 14.0);
        let tone = accent(fi * 0.62 + h + w.y);
        col = mix(col, tone * (0.65 + 0.35 * dens), m * dens * 0.85);
    }
    return d_calm(col, u.c0.rgb + accent(0.5) * 0.03, 0.6);
}

// ---------------------------------------------------------------- 8 Grain Waves
fn d_gwaves(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let s = g_seed;
    var col = u.c0.rgb + accent(0.5) * 0.05 * (1.0 - abs(p.y));
    var lit = 0.0;
    // Two sheets hanging from the top, then four rising from the bottom (back to front).
    for (var i = 0; i < 6; i++) {
        let fi = f32(i);
        let top = i < 2;
        let j = select(fi - 2.0, fi, top);
        let dir = select(-1.0, 1.0, i % 2 == 0);
        let wave = 0.11 * sin(p.x * (0.8 + 0.22 * j) + ang(1.0) * dir + fi * 1.7 + s * (fi + 1.0))
            + 0.045 * sin(p.x * 2.0 - ang(1.0) * dir + fi * 3.1);
        let base = select(-0.42 - 0.15 * j, 0.62 + 0.16 * j, top);
        let y = base + wave;
        let d = select(p.y - y, y - p.y, top); // > 0 outside the sheet
        let fw = max(fwidth(d), 1e-4);
        let inside = 1.0 - smoothstep(-fw, fw, d);
        // Soft shadow the sheet casts on what lies behind it.
        col *= 1.0 - 0.35 * exp(-max(d, 0.0) * 9.0) * (1.0 - inside);
        let lum = 0.3 + 0.7 * exp(min(d, 0.0) * 2.6);
        let tone = accent(fi * 0.42 + p.x * 0.12 + 0.25 * sin(ang(1.0) + fi));
        col = mix(col, tone * lum * 0.8 + u.c0.rgb * 0.2, inside);
        lit = mix(lit, lum, inside);
    }
    // Static film grain (pixel-locked, never animated).
    let gr = hash21(floor(g_scr * u.res.y * 0.5) + 0.37) - 0.5;
    col += gr * (0.02 + 0.03 * lit);
    return col;
}

// ---------------------------------------------------------------- 9 Ribbons
fn d_ribbons(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    var col = u.c0.rgb + accent(0.4) * 0.05 * (0.6 + 0.4 * p.y);
    for (var i = 0; i < 4; i++) {
        let fi = f32(i);
        let h = hash21(vec2<f32>(fi, g_seed + 4.0));
        let dir = select(-1.0, 1.0, i % 2 == 0);
        let fr = 0.6 + 0.35 * h;
        let ph = p.x * fr + ang(1.0) * dir + h * TAU;
        let ph2 = p.x * 1.7 - ang(1.0) + fi * 2.0;
        let base = select(-0.62 - 0.2 * floor(fi * 0.5), 0.6 + 0.2 * floor(fi * 0.5), i % 2 == 1);
        let yc = base + 0.24 * sin(ph) + 0.07 * sin(ph2);
        let slope = 0.24 * fr * cos(ph) + 0.07 * 1.7 * cos(ph2);
        // Twist: the ribbon's visible width breathes and it flips from front to back.
        let tw = cos(p.x * (0.5 + 0.3 * h) - ang(1.0) * dir + fi * 2.3);
        let wd = 0.12 * (0.08 + 0.92 * abs(tw));
        let dy = (p.y - yc) / sqrt(1.0 + slope * slope);
        let fw = max(fwidth(dy), 1e-4);
        let inside = 1.0 - smoothstep(wd - fw, wd + fw, abs(dy));
        col *= 1.0 - 0.3 * exp(-pow(max(abs(dy + 0.04) - wd, 0.0) * 12.0, 2.0)) * (1.0 - inside);
        let v = clamp(dy / wd, -1.0, 1.0);
        let face = smoothstep(-0.2, 0.2, tw);
        let tone = mix(accent(fi * 0.55 + 0.2), accent(fi * 0.55 + 1.1), face);
        let shade = 0.3 + 0.7 * abs(tw);
        let sheen = pow(max(1.0 - abs(v - 0.35 * tw), 0.0), 6.0) * abs(tw);
        let rim = smoothstep(0.6, 1.0, abs(v)) * 0.12;
        let rib = tone * shade * 0.85 + accent(fi * 0.55 + 1.7) * sheen * 0.4 + tone * rim;
        col = mix(col, rib, inside);
    }
    return d_calm(col, u.c0.rgb + accent(0.4) * 0.05, 0.6);
}

// ---------------------------------------------------------------- 10 Vortex
fn d_vortex(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let r = length(p) + 1e-4;
    let a = atan2(p.y, p.x);
    let lr = log(r);
    // Three logarithmic arms turning a third of a revolution per loop (seamless: 3-fold).
    let s = 3.0 * (a + 1.5 * lr) - ang(1.0);
    let cs = vec2<f32>(cos(s), sin(s));
    let n = fbmn(cs * 1.4 + vec2<f32>(lr * 0.9 + g_seed, 0.0) + orbit(1.0, 0.3, 0.0), 4);
    let arm = pow(0.5 + 0.5 * cos(s + 3.0 * (n - 0.5)), 1.5);
    let dens = smoothstep(0.2, 0.9, arm * 0.65 + n * 0.55);
    let reach = smoothstep(0.15, 1.0, r) * exp(-max(r - 2.0, 0.0) * 0.4);
    var col = u.c0.rgb + accent(lr * 0.6 + 0.3) * 0.05;
    col += accent(lr * 0.8 + n * 1.5 + 0.3) * dens * reach * 0.8;
    col += accent(1.9) * pow(dens, 4.0) * reach * 0.2;
    col += accent(2.0) * exp(-r * 3.5) * 0.1;
    return d_calm(col, u.c0.rgb + accent(0.5) * 0.05, 0.35);
}

// ---------------------------------------------------------------- 11 Moire
fn d_moire(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let c1 = vec2<f32>(-0.7, 0.2) + orbit(1.0, 0.35, 0.0);
    let c2 = vec2<f32>(0.7, -0.2) + orbit(1.0, 0.35, PI + 1.0);
    let kk = 34.0;
    let r1 = length(p - c1) * kk;
    let r2 = length(p - c2) * kk;
    let fw = max(fwidth(r1), fwidth(r2));
    let l1 = pow(0.5 + 0.5 * cos(r1), 3.0);
    let l2 = pow(0.5 + 0.5 * cos(r2), 3.0);
    let beat = 0.5 + 0.5 * cos(r1 - r2);
    // Where the rings get finer than pixels, show only their large-scale interference.
    let vis = 1.0 - smoothstep(0.8, 2.2, fw);
    let m = mix(0.1 + 0.15 * beat, l1 * l2 * 1.3, vis) * (0.4 + 0.6 * beat);
    let wash = accent((r1 - r2) / kk * 0.6 + 0.4);
    var col = u.c0.rgb + wash * 0.08;
    col += accent(beat * 0.8 + length(p) * 0.25 + 0.3) * m * 0.9;
    return d_calm(col, u.c0.rgb + wash * 0.06, 0.25);
}

// ---------------------------------------------------------------- 12 Orbs
fn d_orbs(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let asp = d_aspect();
    var col = u.c0.rgb + accent(0.6) * 0.04;
    let lt = normalize(vec3<f32>(-0.5, 0.6, 0.65));
    for (var i = 0; i < 7; i++) {
        let fi = f32(i);
        let h = hash21(vec2<f32>(fi * 2.7, g_seed + 9.0));
        let ax = (fi + 0.5) / 7.0 * TAU + h * 0.5;
        let anchor = vec2<f32>(cos(ax) * asp * 0.8, sin(ax) * 0.74);
        let c = anchor + orbit(1.0 + floor(h * 2.0), 0.1 + 0.06 * h, h * TAU) * vec2<f32>(1.5, 0.8);
        let rr = 0.13 + 0.17 * h;
        let d = (p - c) / rr;
        let len = length(d);
        let fw = max(fwidth(len), 1e-4);
        let inside = 1.0 - smoothstep(1.0 - fw, 1.0 + fw, len);
        let tone = accent(h * 3.0 + 0.3);
        col += tone * exp(-max(len - 1.0, 0.0) * 3.0) * 0.12 * (1.0 - inside);
        let dz = sqrt(max(1.0 - len * len, 0.0));
        let n = vec3<f32>(d, dz);
        let diff = max(dot(n, lt), 0.0);
        let rf = 2.0 * dot(lt, n) * n - lt;
        let spec = pow(max(rf.z, 0.0), 28.0);
        let fres = pow(1.0 - dz, 2.5);
        let body = accent(h * 3.0 + 0.3 + n.y * 0.35 - n.x * 0.2);
        let orb = u.c0.rgb * 0.3 + body * (0.12 + 0.68 * diff) + accent(h * 3.0 + 1.2) * fres * 0.5
            + mix(vec3<f32>(1.0), body, 0.3) * spec * 0.55;
        col = mix(col, orb, inside);
    }
    return col;
}

// ---------------------------------------------------------------- 13 Liquid Grid
fn d_grid(uv: vec2<f32>) -> vec3<f32> {
    let hgt = fbmn(uv * 0.7 + orbit(1.0, 0.3, 0.0), 3);
    let w = vec2<f32>(
        fbmn(uv * 0.9 + vec2<f32>(4.0, 1.0) + orbit(1.0, 0.25, 2.0), 2),
        fbmn(uv * 0.9 + vec2<f32>(1.0, 7.0) + orbit(1.0, 0.25, 4.0), 2),
    ) - 0.5;
    let q = (uv - seed_off()) * (1.0 + 0.3 * (hgt - 0.5)) + 0.4 * w;
    let g = q * 4.5;
    let fwv = max(fwidth(g), vec2<f32>(1e-4));
    let gl = 0.5 - abs(fract(g) - 0.5); // distance to the nearest grid line, per axis
    let lx = 1.0 - smoothstep(0.0, fwv.x * 1.3 + 0.015, gl.x);
    let ly = 1.0 - smoothstep(0.0, fwv.y * 1.3 + 0.015, gl.y);
    let glow = exp(-gl.x * 14.0) + exp(-gl.y * 14.0);
    let fade = 1.0 - smoothstep(0.2, 0.5, max(fwv.x, fwv.y));
    let line = mix(0.25, max(lx, ly) * 0.8 + glow * 0.18, fade);
    let lit = clamp(0.55 + 1.6 * dot(w, vec2<f32>(-0.7, 0.7)), 0.0, 1.2);
    var col = u.c0.rgb + accent(hgt * 2.0) * smoothstep(0.35, 0.8, hgt) * 0.18;
    col += accent(hgt * 2.2 + 0.5) * line * (0.25 + 0.75 * smoothstep(0.25, 0.75, hgt)) * lit;
    return d_calm(col, u.c0.rgb + accent(hgt * 2.0) * 0.05, 0.25);
}

// ---------------------------------------------------------------- 14 Halftone Flow
fn d_halftone(uv: vec2<f32>) -> vec3<f32> {
    let rg = 0.785398;
    let p = rot(rg) * (uv - seed_off());
    let cs = 0.075;
    let gp = p / cs;
    let id = floor(gp);
    let f = fract(gp) - 0.5;
    let local = rot(-rg) * ((id + 0.5) * cs);   // cell center, layout space
    let cp = local + seed_off();                // cell center, seeded noise space
    let v = fbmn(cp * 0.8 + orbit(1.0, 0.35, 0.0), 3);
    let hue = fbmn(cp * 0.45 + vec2<f32>(3.0, 8.0) + orbit(1.0, 0.25, 2.0), 2);
    let amt = smoothstep(0.3, 0.75, v) * (0.15 + 0.85 * d_edge_at(local * g_zoom));
    let rad = 0.47 * sqrt(amt);
    let d = length(f);
    let fw = max(fwidth(d), 1e-4);
    let dm = 1.0 - smoothstep(rad - fw, rad + fw, d);
    var col = u.c0.rgb + accent(hue * 2.5) * amt * 0.06;
    col += accent(hue * 2.5 + v) * dm * 0.85;
    return col;
}

fn pack_d(i: u32, uv: vec2<f32>) -> vec3<f32> {
    switch i {
        case 0u: { return d_marble(uv); }
        case 1u: { return d_plasma(uv); }
        case 2u: { return d_chrome(uv); }
        case 3u: { return d_strands(uv); }
        case 4u: { return d_fluted(uv); }
        case 5u: { return d_oil(uv); }
        case 6u: { return d_smoke(uv); }
        case 7u: { return d_water(uv); }
        case 8u: { return d_gwaves(uv); }
        case 9u: { return d_ribbons(uv); }
        case 10u: { return d_vortex(uv); }
        case 11u: { return d_moire(uv); }
        case 12u: { return d_orbs(uv); }
        case 13u: { return d_grid(uv); }
        case 14u: { return d_halftone(uv); }
        default: { return u.c0.rgb; }
    }
}
