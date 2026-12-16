// All animation is driven by `u.phase` (0..1 over one loop) through whole-number
// multiples of 2*PI, so the image at phase 1.0 is identical to phase 0.0:
// the exported video loops perfectly. NEVER use raw time here.
//
// Rules for scene authors:
// - Animate only through ang(m) / orbit(m, r, off) with WHOLE-NUMBER m, or through
//   fract(h + k * u.phase * f32(g_motion)) with whole k (wraps exactly k times per loop).
// - Never feed phase into a hash or a cell id.
// - Colors come only from u.c0 (dark base) and accent(t) (c1..c3), so any palette works.
// - Keep the frame center calm (see edge()) so projected lyrics stay readable.
// - Budget: about 12 noise evaluations per pixel, small bounded loops.
// Each scene is one function plus one explicit `case` in fs; scene index order must match
// SCENES in recipe.rs.

struct U {
    res: vec2<f32>,
    phase: f32,
    scene: u32,
    motion: u32,      // whole cycles of the base motion per loop
    brightness: f32,
    vignette: f32,
    grain: f32,
    zoom: f32,
    seed: f32,
    overlay_count: u32, // number of overlay layers drawn on top of the base scene
    base_hue: f32,    // base scene hue shift in radians
    origin: vec2<f32>, // top-left of the render rectangle in framebuffer pixels
    base_sat: f32,    // base scene saturation multiplier
    _spare: f32,
    c0: vec4<f32>,    // background
    c1: vec4<f32>,    // accents
    c2: vec4<f32>,
    c3: vec4<f32>,
    ov_a: array<vec4<f32>, 8>, // per overlay: scene, strength, zoom, variation
    ov_b: array<vec4<f32>, 8>, // per overlay: speed multiplier (whole number), hue (rad), saturation
};
@group(0) @binding(0) var<uniform> u: U;

const TAU: f32 = 6.28318530718;
const PI: f32 = 3.14159265359;

// Screen position (height spans -1..1), set once in fs. Scenes use it through edge().
var<private> g_scr: vec2<f32>;
// Tweaks of the layer being drawn (base scene, then each overlay in turn). Scenes read these
// instead of the uniforms so every layer can have its own zoom, variation and speed.
var<private> g_zoom: f32 = 1.0;
var<private> g_seed: f32 = 0.0;
var<private> g_motion: u32 = 1u;

// Rotate the hue of `c` (radians) around the gray axis, then scale its saturation.
fn tint(c: vec3<f32>, hue: f32, sat: f32) -> vec3<f32> {
    let k = vec3<f32>(0.57735027);
    let ca = cos(hue);
    let sa = sin(hue);
    let r = c * ca + cross(k, c) * sa + k * dot(k, c) * (1.0 - ca);
    let l = dot(r, vec3<f32>(0.299, 0.587, 0.114));
    return mix(vec3<f32>(l), r, sat);
}

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
}

// Angle for harmonic m (m MUST be a whole number to keep the loop seamless).
fn ang(m: f32) -> f32 { return TAU * u.phase * f32(g_motion) * m; }
fn orbit(m: f32, r: f32, off: f32) -> vec2<f32> {
    let a = ang(m) + off;
    return r * vec2<f32>(cos(a), sin(a));
}
// Loop position for k whole laps per loop, offset by h: wraps exactly at the loop seam.
fn lap(h: f32, k: f32) -> f32 { return fract(h + k * u.phase * f32(g_motion)); }

// 0 in the middle of the screen, rising to 1 toward the edges (where detail may live).
fn edge() -> f32 {
    return smoothstep(0.1, 1.0, length(g_scr * vec2<f32>(0.55, 0.9)));
}
// The seed offset fs adds to uv. Compositional scenes subtract it so the layout stays put
// and use the seed only to vary their noise.
fn seed_off() -> vec2<f32> { return vec2<f32>(g_seed * 7.13, g_seed * 3.71); }

fn rot(a: f32) -> mat2x2<f32> {
    let c = cos(a);
    let s = sin(a);
    return mat2x2<f32>(c, s, -s, c);
}

fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(123.34, 456.21));
    q += dot(q, q + 45.32);
    return fract(q.x * q.y);
}
fn hash22(p: vec2<f32>) -> vec2<f32> {
    return vec2<f32>(hash21(p), hash21(p + vec2<f32>(19.19, 7.73)));
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let s = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash21(i), hash21(i + vec2<f32>(1.0, 0.0)), s.x),
        mix(hash21(i + vec2<f32>(0.0, 1.0)), hash21(i + vec2<f32>(1.0, 1.0)), s.x),
        s.y,
    );
}

// fbm with `oct` octaves (each octave is one noise evaluation). Normalized to ~0..1.
fn fbmn(p: vec2<f32>, oct: i32) -> f32 {
    var v = 0.0;
    var a = 0.5;
    var t = 0.0;
    var q = p;
    for (var i = 0; i < oct; i++) {
        v += a * noise(q);
        t += a;
        q = rot(0.6) * q * 2.03 + vec2<f32>(17.0, 9.0);
        a *= 0.5;
    }
    return v / t;
}

// Accent gradient over c1..c3. t is folded with a triangle wave so any value maps smoothly.
fn accent(t: f32) -> vec3<f32> {
    let w = abs(fract(t * 0.5) * 2.0 - 1.0) * 2.0; // 0..2
    if (w < 1.0) { return mix(u.c1.rgb, u.c2.rgb, smoothstep(0.0, 1.0, w)); }
    return mix(u.c2.rgb, u.c3.rgb, smoothstep(0.0, 1.0, w - 1.0));
}

// ---------------------------------------------------------------- 0 Aurora
fn aurora(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    var col = u.c0.rgb;
    for (var i = 0; i < 4; i++) {
        let fi = f32(i);
        let y = p.y - 0.15 * fi + 0.12 * sin(p.x * (1.6 + 0.4 * fi) + ang(1.0) + fi + g_seed * (fi + 1.0));
        let n = fbmn(vec2<f32>(uv.x * 1.5, fi * 3.0) + orbit(1.0, 0.6, fi), 3);
        let band = exp(-abs(y) * 5.0) * (0.5 + 0.5 * n);
        col += band * accent(0.3 * fi + 0.2 * sin(ang(1.0) + fi)) * 0.8;
    }
    return col;
}

// ---------------------------------------------------------------- 1 Clouds
fn clouds(uv: vec2<f32>) -> vec3<f32> {
    let p = uv * 1.5;
    let q = vec2<f32>(fbmn(p + orbit(1.0, 0.5, 0.0), 4), fbmn(p + vec2<f32>(5.2, 1.3) + orbit(1.0, 0.5, 2.1), 4));
    let f = fbmn(p + 2.5 * q + orbit(1.0, 0.3, 4.0), 4);
    let d = smoothstep(0.25, 0.85, f);
    return mix(u.c0.rgb, accent(f * 1.8 + q.x + 0.2 * sin(ang(1.0))), d * 0.9);
}

// ---------------------------------------------------------------- 2 Bokeh
fn bokeh(uv: vec2<f32>) -> vec3<f32> {
    var col = u.c0.rgb + accent(0.5) * 0.04;
    let dim = 0.45 + 0.55 * edge();
    for (var layer = 0; layer < 3; layer++) {
        let fl = f32(layer);
        let scale = 1.4 + fl * 1.1;
        let p = uv * scale + vec2<f32>(fl * 5.3, fl * 2.9) + orbit(1.0, 0.25 + 0.15 * fl, fl * 2.0);
        let id = floor(p);
        let f = fract(p) - 0.5;
        let h = hash21(id + fl * 11.0);
        if (h < 0.3) { continue; }
        let base = (vec2<f32>(hash21(id + 3.1), hash21(id + 7.7)) - 0.5) * 0.2;
        let pos = base + orbit(1.0, 0.03 + 0.03 * h, h * TAU);
        let d = length(f - pos);
        let r = 0.1 + 0.24 * hash21(id + 5.5);  // disc + offset stays inside the cell
        let harm = 1.0 + floor(h * 2.0); // 1 or 2: whole numbers only
        let pulse = 0.5 + 0.5 * sin(ang(harm) + h * TAU);
        // Out-of-focus disc: soft edge with a faintly brighter rim.
        let disc = 1.0 - smoothstep(r * 0.8, r, d);
        let rim = smoothstep(r * 0.5, r * 0.9, d) * disc;
        let k = (disc * 0.55 + rim * 0.25) * (0.35 + 0.65 * pulse) * (0.8 - 0.15 * fl);
        col += k * accent(h * 2.0 + 0.3 * sin(ang(1.0))) * dim * 0.9;
    }
    return col;
}

// ---------------------------------------------------------------- 3 Waves
fn waves(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    var col = mix(u.c0.rgb, u.c0.rgb * 1.8 + vec3<f32>(0.01), clamp(0.5 - p.y * 0.5, 0.0, 1.0));
    for (var i = 0; i < 6; i++) {
        let fi = f32(i);
        let amp = 0.08 * (1.0 + 0.3 * sin(ang(2.0) + fi));
        let y = -0.5 + fi * 0.18 + amp * sin(p.x * (1.2 + 0.3 * fi) + ang(1.0) + fi * 1.7 + g_seed * (fi + 1.0));
        let m = smoothstep(0.012, 0.0, abs(p.y - y)) + smoothstep(0.25, 0.0, p.y - y) * step(0.0, p.y - y) * 0.15;
        col += m * accent(fi * 0.35 + 0.2 * sin(ang(1.0))) * 0.8;
    }
    return col;
}

// ---------------------------------------------------------------- 4 Light Rays
// God rays fanning down from a source above the top-left of the frame, through soft haze.
fn rays(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let src = vec2<f32>(-0.6 + 0.08 * sin(ang(1.0)), 1.55);
    let d = p - src;
    let a = atan2(d.x, -d.y); // source sits above the frame, so no branch cut on screen
    let r = length(d);
    let s = vec2<f32>(g_seed * 3.1, 0.0);
    // Shafts: angular noise, drifting sideways on slow orbits.
    let n1 = noise(vec2<f32>(a * 8.0, 0.5) + s + orbit(1.0, 0.45, 0.0));
    let n2 = noise(vec2<f32>(a * 19.0, 4.5) + s + orbit(1.0, 0.6, 2.0));
    let beams = smoothstep(0.35, 1.0, n1 * 0.75 + n2 * 0.4);
    let haze = fbmn(p * vec2<f32>(0.9, 1.6) + vec2<f32>(g_seed, 0.0) + orbit(1.0, 0.3, 1.0), 3);
    let fall = exp(-r * 0.45) * smoothstep(0.0, 0.9, r);
    var col = u.c0.rgb + accent(0.5) * 0.08 * (0.4 + haze) * exp(-r * 0.4);
    col += accent(a * 1.2 + 0.4 * haze) * beams * fall * (0.3 + 0.6 * haze) * (0.65 + 0.35 * edge());
    col += accent(1.8) * exp(-r * 1.4) * 0.35;
    return col;
}

// ---------------------------------------------------------------- 5 Starfield
fn starfield(uv: vec2<f32>) -> vec3<f32> {
    var col = u.c0.rgb;
    let neb = fbmn(uv * 0.7 + orbit(1.0, 0.15, 0.0), 3);
    col += accent(neb * 2.0) * smoothstep(0.35, 0.8, neb) * 0.18;
    let dim = 0.45 + 0.55 * edge();
    for (var layer = 0; layer < 3; layer++) {
        let fl = f32(layer);
        let scale = 5.0 + fl * 4.0;
        // Parallax: nearer (bigger, sparser) layers drift further on the same slow circle.
        let p = uv * scale + orbit(1.0, 0.16 * (3.0 - fl) * scale / 5.0 * 0.35, 0.7) + vec2<f32>(fl * 31.7, fl * 17.3);
        let id = floor(p);
        let f = fract(p) - 0.5;
        let h = hash21(id + fl * 7.1);
        if (h < 0.3) { continue; }
        let pos = (hash22(id + 2.3) - 0.5) * 0.5;
        let d = length(f - pos);
        let size = (0.018 + 0.03 * hash21(id + 9.4)) * (1.3 - 0.25 * fl);
        let tw = 0.65 + 0.35 * sin(ang(1.0 + floor(h * 3.0)) + h * 91.0);
        let core = exp(-d * d / (size * size));
        let halo = exp(-d * d / (size * size * 5.0)) * 0.2;
        let tint = mix(vec3<f32>(1.0), accent(h * 5.0), 0.55);
        col += tint * (core + halo) * tw * dim * (1.4 - 0.3 * fl);
    }
    return col;
}

// ---------------------------------------------------------------- 6 Horizon (sunrise sky)
fn horizon(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let hz = -0.5;
    let above = p.y - hz;
    let g = exp(-max(above, 0.0) * 1.5);         // 1 at the horizon, fading upward
    var col = mix(u.c0.rgb, accent(0.4 + 1.5 * g), clamp(g * 0.95, 0.0, 1.0));
    let sun = vec2<f32>(0.95, hz + 0.06 + 0.03 * sin(ang(1.0)));
    let sd = length((p - sun) * vec2<f32>(0.7, 1.0));
    col += accent(2.0) * (exp(-sd * 3.0) * 0.35 + exp(-sd * 12.0) * 0.25);
    // Long soft cloud bands drifting on a slow orbit.
    let cq = vec2<f32>(p.x * 0.6, p.y * 4.0) + vec2<f32>(g_seed * 2.3, 0.0) + orbit(1.0, 0.5, 0.0);
    let cn = fbmn(cq, 4);
    let band = smoothstep(0.5, 0.78, cn) * smoothstep(hz - 0.05, hz + 0.35, p.y) * (1.0 - smoothstep(0.4, 1.1, p.y) * 0.6);
    let lit = mix(u.c0.rgb * 1.5 + accent(0.2) * 0.25, accent(1.6), g * 0.8 + 0.2 * exp(-sd * 1.5));
    col = mix(col, lit, band * 0.75);
    // Below the horizon: a dimmed, softened reflection of the glow.
    if (above < 0.0) {
        let ripple = 0.85 + 0.15 * sin(p.y * 40.0 + 3.0 * noise(vec2<f32>(p.x * 3.0, p.y * 18.0) + orbit(1.0, 0.8, 0.0)));
        let refl = mix(u.c0.rgb, accent(1.9), exp(above * 4.0) * 0.6) * ripple;
        col = mix(refl, col, smoothstep(-0.02, 0.0, above));
        col += accent(2.0) * exp(-abs(p.x - sun.x) * 3.0) * exp(above * 6.0) * 0.18;
    }
    return col;
}

// ---------------------------------------------------------------- particle helper
// One layer of soft particles, one per column, each on its own periodic vertical track.
// dir = +1 rises, -1 falls. Returns color (rgb) accumulated by the layer.
fn drift_layer(uv: vec2<f32>, fl: f32, dir: f32, cw: f32, rad: f32, sway: f32, glow: f32) -> vec3<f32> {
    let period = 2.8;
    let x = uv.x / cw + fl * 0.37;
    let col = floor(x);
    var acc = vec3<f32>(0.0);
    for (var j = -1; j <= 1; j++) {
        let c = col + f32(j);
        let h = hash21(vec2<f32>(c, fl * 13.7 + 1.0));
        let h2 = hash21(vec2<f32>(c * 1.7 + 3.1, fl * 5.3 + 2.0));
        let k = 1.0 + floor(h2 * 2.0);           // 1 or 2 laps per loop
        let t = lap(h, dir * k);
        let py = (t + hash21(vec2<f32>(c * 0.73, fl + 21.0))) * period; // varied birth heights
        let dy = (fract((uv.y - py) / period + 0.5) - 0.5) * period;
        let wob = sway * sin(TAU * (t + h)) + 0.5 * sway * sin(TAU * 2.0 * t + h * 7.0);
        let pcx = c + 0.5 + (h2 - 0.5) * 0.4 + wob;   // particle x in column units
        let d = length(vec2<f32>((x - pcx) * cw, dy));
        let r = rad * (0.6 + 0.8 * hash21(vec2<f32>(c, fl + 40.0)));
        let life = sin(PI * t);                   // 0 at the wrap: hides the seam
        let shape = exp(-d * d / (r * r)) + glow * exp(-d * d / (r * r * 12.0));
        acc += accent(h * 3.0 + fl * 0.5) * shape * life * life;
    }
    return acc;
}

// ---------------------------------------------------------------- 7 Embers
fn embers(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let heat = fbmn(vec2<f32>(uv.x * 1.2, uv.y * 0.8) + orbit(1.0, 0.4, 0.0), 3);
    var col = u.c0.rgb + accent(0.3 + heat) * smoothstep(0.3, -1.3, p.y) * (0.25 + 0.3 * heat);
    var parts = vec3<f32>(0.0);
    for (var layer = 0; layer < 5; layer++) {
        let fl = f32(layer);
        parts += drift_layer(uv, fl, 1.0, 0.13 + 0.05 * fl, 0.009 + 0.004 * fl, 0.35, 0.4) * (1.0 - 0.12 * fl);
    }
    col += parts * (0.35 + 0.65 * edge()) * 1.8;
    return col;
}

// ---------------------------------------------------------------- 8 Snowfall
fn snowfall(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    var col = u.c0.rgb + accent(0.2) * 0.07 * smoothstep(-0.6, 1.2, p.y);
    var parts = vec3<f32>(0.0);
    for (var layer = 0; layer < 4; layer++) {
        let fl = f32(layer);
        // far layers: small and dim; near layers: large and very soft (defocused)
        let rad = 0.008 + 0.012 * fl * fl * 0.5;
        let w = select(0.9, 0.35, layer == 3);
        parts += drift_layer(uv, fl, -1.0, 0.12 + 0.05 * fl, rad, 0.45, 0.25) * w;
    }
    let lum = vec3<f32>(dot(parts, vec3<f32>(0.333)));
    col += mix(parts, lum, 0.4) * (0.4 + 0.6 * edge()) * 1.3;
    return col;
}

// ---------------------------------------------------------------- 9 Silk
fn silk(uv: vec2<f32>) -> vec3<f32> {
    let p = rot(0.45) * uv;
    let w = fbmn(p * 0.5 + orbit(1.0, 0.3, 0.0), 3);
    // Fold height: a few long sine folds bent by a slow noise warp.
    let v = p.y * 1.3 + 0.55 * sin(p.x * 0.9 + ang(1.0)) + 0.3 * sin(p.x * 1.7 - ang(1.0) + 1.3) + 1.8 * w;
    let fold = sin(v * 4.5);
    let slope = cos(v * 4.5);
    // Light from above: the side of each fold facing it glows, the other falls into shadow.
    let diffuse = 0.5 + 0.5 * slope;
    let sheen = pow(max(slope * 0.5 + 0.5 * fold, 0.0), 6.0);
    let tone = accent(v * 0.18 + w * 0.8);
    var col = u.c0.rgb + tone * (0.05 + 0.55 * diffuse * diffuse);
    col += accent(v * 0.18 + w * 0.8 + 0.6) * sheen * 0.55;
    return mix(u.c0.rgb + tone * 0.08, col, 0.6 + 0.4 * edge());
}

// ---------------------------------------------------------------- 10 Lava Lamp (metaballs)
fn lava(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    var field = 0.0;
    var hue = 0.0;
    for (var i = 0; i < 6; i++) {
        let fi = f32(i);
        let h = hash21(vec2<f32>(fi, g_seed + 3.0));
        let m = 1.0 + floor(h * 2.0);
        // Blobs rise and sink along the sides like a lava lamp; the middle stays quieter.
        let side = select(-1.0, 1.0, i % 2 == 0);
        let c = vec2<f32>(
            side * (0.85 + 0.45 * h) + 0.25 * sin(ang(1.0) + fi * 2.1),
            0.85 * sin(ang(m) * side + fi * 1.3 + h * TAU),
        );
        let r = 0.28 + 0.14 * h;
        let d = dot(p - c, p - c);
        let f = exp(-d / (r * r));
        field += f;
        hue += f * (fi * 0.37 + h);
    }
    hue = hue / max(field, 1e-3);
    let body = smoothstep(0.45, 0.6, field);
    let inner = smoothstep(0.5, 1.8, field);
    var col = u.c0.rgb + accent(hue) * smoothstep(0.05, 0.5, field) * 0.1;
    // Lit like wax in a lamp: a glowing core, darker toward the rim.
    col = mix(col, mix(accent(hue) * 0.45, accent(hue + 0.6) * 1.05, inner), body * 0.9);
    return mix(u.c0.rgb, col, 0.55 + 0.45 * edge());
}

// ---------------------------------------------------------------- 11 Mesh Gradient
fn mesh(uv: vec2<f32>) -> vec3<f32> {
    let p0 = uv - seed_off();
    let p = p0 + 0.25 * (vec2<f32>(fbmn(p0 * 0.8 + orbit(1.0, 0.3, 0.0) + g_seed, 2), fbmn(p0 * 0.8 + vec2<f32>(4.0, 1.0) + orbit(1.0, 0.3, 2.0), 2)) - 0.5);
    var acc = u.c0.rgb * 0.35;
    var wsum = 0.35;
    for (var i = 0; i < 5; i++) {
        let fi = f32(i);
        let h = hash21(vec2<f32>(fi * 3.3, g_seed + 1.0));
        let c = vec2<f32>(1.2 * cos(ang(1.0) + fi * 1.9 + h), 0.7 * sin(ang(select(1.0, 2.0, i > 2)) + fi * 2.7));
        let d = p - c;
        let w = exp(-dot(d, d) * 2.2);
        acc += accent(fi * 0.45) * w;
        wsum += w;
    }
    let col = acc / wsum;
    return mix(u.c0.rgb, col, 0.85 - 0.25 * (1.0 - edge()));
}

// ---------------------------------------------------------------- 12 Caustics
// Voronoi edge web: small value where two cells meet. Points sway on whole-number orbits.
fn web(p: vec2<f32>, salt: f32) -> f32 {
    let id = floor(p);
    let f = fract(p);
    var f1 = 9.0;
    var f2 = 9.0;
    for (var j = -1; j <= 1; j++) {
        for (var i = -1; i <= 1; i++) {
            let o = vec2<f32>(f32(i), f32(j));
            let h = hash22(id + o + salt);
            let pt = o + 0.5 + 0.35 * sin(vec2<f32>(ang(1.0), ang(1.0) + 1.57) * select(1.0, -1.0, h.x > 0.5) + h * TAU);
            let d = length(f - pt);
            if (d < f1) { f2 = f1; f1 = d; } else if (d < f2) { f2 = d; }
        }
    }
    return f2 - f1;
}
fn caustics(uv: vec2<f32>) -> vec3<f32> {
    let warp = vec2<f32>(noise(uv * 1.1 + orbit(1.0, 0.5, 0.0)), noise(uv * 1.1 + vec2<f32>(7.0, 3.0) + orbit(1.0, 0.5, 2.0))) - 0.5;
    let p = uv * 1.6 + warp * 0.8;
    let a = exp(-web(p, 0.0) * 9.0);
    let b = exp(-web(p * 1.37 + vec2<f32>(3.1, 1.7), 11.0) * 11.0);
    let light = a * 0.65 + b * 0.45 + a * b * 0.8;
    let depth = clamp(0.5 + 0.35 * uv.y + 0.4 * warp.x, 0.0, 1.0);
    var col = mix(u.c0.rgb, mix(u.c0.rgb, accent(0.3), 0.35), depth);
    col += accent(0.8 + depth + warp.y) * light * (0.18 + 0.32 * edge()) * (0.5 + 0.5 * depth);
    return col;
}

// ---------------------------------------------------------------- 13 Mandala (kaleidoscope)
fn mandala(uv: vec2<f32>) -> vec3<f32> {
    let p = (uv - seed_off());
    let r = length(p);
    let n = 8.0;
    let sector = TAU / n;
    // Rotating by TAU/n per loop is seamless for an n-fold symmetric pattern.
    let a0 = atan2(p.y, p.x) + ang(1.0) / n;
    let a = abs(fract(a0 / sector + 0.5) - 0.5) * sector;
    let q = vec2<f32>(cos(a), sin(a)) * r;
    let pat = fbmn(q * 1.8 + vec2<f32>(g_seed * 1.7, 0.0) + orbit(1.0, 0.25, 0.0), 3);
    let rings = 0.5 + 0.5 * cos(r * 9.0 - ang(1.0) + pat * 4.0);
    let petals = 0.5 + 0.5 * cos(a * n * 2.0 + r * 3.0 - pat * 3.0);
    let shape = smoothstep(0.45, 0.85, pat * 0.6 + rings * 0.25 + petals * 0.3);
    let reach = smoothstep(0.3, 1.2, r) * exp(-max(r - 1.6, 0.0) * 1.2);
    var col = u.c0.rgb + accent(r * 0.6 + pat) * shape * reach * 0.8;
    col += accent(1.5) * exp(-r * 1.6) * 0.08;
    return col;
}

// ---------------------------------------------------------------- 14 Light Leaks
fn leaks(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    var col = u.c0.rgb;
    for (var i = 0; i < 5; i++) {
        let fi = f32(i);
        let h = hash21(vec2<f32>(fi, g_seed + 7.0));
        // Anchors sit around the border; each one slides gently along it.
        let ax = fi / 5.0 * TAU + 0.6 + h;
        let base = vec2<f32>(cos(ax) * 2.0, sin(ax) * 1.25);
        let c = base + orbit(1.0, 0.3, fi * 1.6 + h * TAU) * vec2<f32>(1.0, 0.5);
        // Elongated along the border, so the light bleeds in from the edges.
        let dir = rot(-ax + 0.3 * sin(ang(1.0) + fi));
        let d = dir * (p - c);
        let g = exp(-(d.x * d.x * 2.2 + d.y * d.y * 0.45));
        let pulse = 0.8 + 0.2 * sin(ang(1.0) + fi * 2.0);
        col += accent(fi * 0.5 + 0.2 * sin(ang(1.0))) * g * pulse * 0.9;
    }
    // one soft diagonal streak, like light skimming a lens
    let s = rot(0.5) * p;
    let streak = exp(-pow((s.y + 0.15 * sin(s.x * 0.8 + ang(1.0))) * 2.2, 2.0)) * smoothstep(0.3, 1.6, abs(s.x));
    col += accent(1.2) * streak * 0.12;
    return col;
}

// ---------------------------------------------------------------- 15 Nebula
fn nebula(uv: vec2<f32>) -> vec3<f32> {
    let p = uv * 0.9;
    let q = vec2<f32>(fbmn(p + orbit(1.0, 0.3, 0.0), 3), fbmn(p + vec2<f32>(5.2, 1.3) + orbit(1.0, 0.3, 2.5), 3));
    let f = fbmn(p * 1.4 + 2.0 * q + orbit(1.0, 0.2, 4.0), 4);
    let gas = smoothstep(0.22, 0.75, f);
    let dust = smoothstep(0.35, 0.75, q.y);
    var col = u.c0.rgb;
    col += accent(q.x * 2.5 + f) * gas * (0.4 + 0.6 * dust) * 1.1;
    col += accent(2.0) * pow(gas, 4.0) * 0.25;
    // sparse soft stars, one per cell
    let sp = uv * 9.0;
    let id = floor(sp);
    let h = hash21(id + 77.0);
    let sd = length(fract(sp) - 0.5 - (hash22(id) - 0.5) * 0.6);
    let tw = 0.7 + 0.3 * sin(ang(1.0 + floor(h * 2.0)) + h * 50.0);
    col += vec3<f32>(step(0.7, h) * exp(-sd * sd * 900.0) * tw * 0.8);
    return mix(u.c0.rgb, col, 0.6 + 0.4 * edge());
}

// ---------------------------------------------------------------- 16 Contours
fn contours(uv: vec2<f32>) -> vec3<f32> {
    let p = uv * 0.8;
    let hgt = fbmn(p + orbit(1.0, 0.25, 0.0), 4) + 0.1 * sin(p.x * 1.5 + ang(1.0));
    let levels = 9.0;
    let v = hgt * levels - lap(0.0, 1.0);    // lines creep uphill, one level per loop
    let fw = max(fwidth(v), 1e-4);
    let dist = 0.5 - abs(fract(v) - 0.5);    // distance to the nearest contour level
    let ln = 1.0 - smoothstep(fw * 1.0, fw * 2.6, dist);
    var col = mix(u.c0.rgb, u.c0.rgb + accent(hgt * 2.0) * 0.12, smoothstep(0.3, 0.8, hgt));
    col += accent(hgt * 2.5) * ln * (0.25 + 0.55 * edge()) * 0.7;
    return col;
}

// ---------------------------------------------------------------- 17 Constellation
fn seg(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let t = clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0);
    return length(pa - ba * t);
}
fn cpoint(id: vec2<f32>) -> vec2<f32> {
    let h = hash22(id);
    let m = 1.0 + floor(h.x * 2.0);
    return (h - 0.5) * 0.5 + 0.22 * vec2<f32>(sin(ang(m) + h.y * TAU), cos(ang(1.0) + h.x * TAU));
}
fn constellation(uv: vec2<f32>) -> vec3<f32> {
    let p = uv * 2.6;
    let id = floor(p);
    let gv = fract(p) - 0.5;
    var pts: array<vec2<f32>, 9>;
    for (var i = 0; i < 9; i++) {
        let o = vec2<f32>(f32(i % 3 - 1), f32(i / 3 - 1));
        pts[i] = cpoint(id + o) + o;
    }
    var lines = 0.0;
    for (var i = 0; i < 9; i++) {
        if (i == 4) { continue; }
        let l = length(pts[4] - pts[i]);
        lines += smoothstep(0.018, 0.004, seg(gv, pts[4], pts[i])) * smoothstep(1.25, 0.7, l);
    }
    lines += smoothstep(0.018, 0.004, seg(gv, pts[1], pts[3])) * smoothstep(1.25, 0.7, length(pts[1] - pts[3]));
    lines += smoothstep(0.018, 0.004, seg(gv, pts[1], pts[5])) * smoothstep(1.25, 0.7, length(pts[1] - pts[5]));
    lines += smoothstep(0.018, 0.004, seg(gv, pts[7], pts[3])) * smoothstep(1.25, 0.7, length(pts[7] - pts[3]));
    lines += smoothstep(0.018, 0.004, seg(gv, pts[7], pts[5])) * smoothstep(1.25, 0.7, length(pts[7] - pts[5]));
    var dots = 0.0;
    for (var i = 0; i < 9; i++) {
        let d = length(gv - pts[i]);
        let h = hash21(id + vec2<f32>(f32(i % 3 - 1), f32(i / 3 - 1)) + 5.0);
        let tw = 0.7 + 0.3 * sin(ang(1.0) + h * TAU);
        dots += (exp(-d * d * 900.0) + 0.25 * exp(-d * d * 60.0)) * tw;
    }
    let tone = fbmn(uv * 0.5 + orbit(1.0, 0.2, 0.0), 2);
    let k = 0.3 + 0.7 * edge();
    var col = u.c0.rgb + accent(tone * 2.0) * 0.08;
    col += accent(tone * 2.0 + 0.5) * min(lines, 1.0) * 0.28 * k;
    col += mix(vec3<f32>(1.0), accent(tone * 2.0 + 1.0), 0.5) * dots * 0.8 * k;
    return col;
}

// ---------------------------------------------------------------- 18 Stained Glass
fn glass(uv: vec2<f32>) -> vec3<f32> {
    let p = uv * 2.0;
    let id = floor(p);
    let f = fract(p);
    var f1 = 9.0;
    var f2 = 9.0;
    var cell = vec2<f32>(0.0);
    for (var j = -1; j <= 1; j++) {
        for (var i = -1; i <= 1; i++) {
            let o = vec2<f32>(f32(i), f32(j));
            let h = hash22(id + o);
            let pt = o + 0.5 + 0.32 * sin(vec2<f32>(ang(1.0), ang(1.0)) + h * TAU);
            let d = length(f - pt);
            if (d < f1) {
                f2 = f1;
                f1 = d;
                cell = id + o;
            } else if (d < f2) {
                f2 = d;
            }
        }
    }
    let h = hash21(cell + 0.5);
    let breathe = 0.6 + 0.4 * sin(ang(1.0) + h * TAU);
    let lead = smoothstep(0.03, 0.12, f2 - f1);
    let glow = 1.0 - smoothstep(0.0, 0.8, f1);
    let tint = accent(h * 4.0);
    var col = mix(u.c0.rgb * 0.7, tint * (0.4 + 0.4 * glow) * breathe, lead);
    return mix(u.c0.rgb, col, 0.45 + 0.55 * edge());
}

// ---------------------------------------------------------------- 19 Ripples
fn ripples(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    var grad = vec2<f32>(0.0);
    var hgt = 0.0;
    for (var i = 0; i < 4; i++) {
        let fi = f32(i);
        let h = hash21(vec2<f32>(fi, g_seed + 2.0));
        let s = vec2<f32>(select(-1.5, 1.5, i % 2 == 1), select(0.85, -0.85, i > 1)) + orbit(1.0, 0.25, fi * 2.0 + h * TAU);
        let d = p - s;
        let r = max(length(d), 1e-3);
        // Rings travel outward: the phase term is a whole-number harmonic, so it loops.
        let w = r * 15.0 - ang(3.0) + h * TAU;
        let fall = exp(-r * 0.8) * smoothstep(0.0, 0.3, r);
        hgt += sin(w) * fall;
        grad += (d / r) * cos(w) * fall;
    }
    // Light the surface from the upper left: slopes facing it catch a soft sheen.
    let lit = dot(grad, normalize(vec2<f32>(-0.6, 0.8))) * 0.9;
    let glint = pow(clamp(lit, 0.0, 1.0), 2.0);
    let depth = 0.5 + 0.5 * p.y / 1.2;
    var col = mix(u.c0.rgb, mix(u.c0.rgb, accent(0.4 + 0.3 * hgt), 0.3), clamp(depth, 0.0, 1.0));
    col += accent(0.7 + 0.4 * hgt) * (clamp(lit, -0.3, 1.0) * 0.22 + glint * 0.6);
    return mix(u.c0.rgb, max(col, u.c0.rgb * 0.5), 0.55 + 0.45 * edge());
}

fn scene_color(sc: u32, uv: vec2<f32>) -> vec3<f32> {
    var c = vec3<f32>(0.0);
    switch sc {
        case 0u: { c = aurora(uv); }
        case 1u: { c = clouds(uv); }
        case 2u: { c = bokeh(uv); }
        case 3u: { c = waves(uv); }
        case 4u: { c = rays(uv); }
        case 5u: { c = starfield(uv); }
        case 6u: { c = horizon(uv); }
        case 7u: { c = embers(uv); }
        case 8u: { c = snowfall(uv); }
        case 9u: { c = silk(uv); }
        case 10u: { c = lava(uv); }
        case 11u: { c = mesh(uv); }
        case 12u: { c = caustics(uv); }
        case 13u: { c = mandala(uv); }
        case 14u: { c = leaks(uv); }
        case 15u: { c = nebula(uv); }
        case 16u: { c = contours(uv); }
        case 17u: { c = constellation(uv); }
        case 18u: { c = glass(uv); }
        case 19u: { c = ripples(uv); }
        default: { c = dispatch_packs(sc, uv); }
    }
    return c;
}

@fragment
fn fs(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let px = frag.xy - u.origin;
    // +y is up: (0,0) is the center, the frame spans -1..1 vertically.
    let screen = vec2<f32>(px.x * 2.0 - u.res.x, u.res.y - px.y * 2.0) / u.res.y;
    g_scr = screen;
    g_zoom = u.zoom;
    g_seed = u.seed;
    g_motion = u.motion;
    let base = scene_color(u.scene, screen / max(g_zoom, 0.05) + seed_off());
    // Tint only what the scene adds to its background so the background color is preserved.
    var c = u.c0.rgb + tint(base - u.c0.rgb, u.base_hue, u.base_sat);
    // Overlays add only what they draw on top of their own background, so sparse layers
    // (sparkles, lanterns...) sit over anything without washing it out. Speed multipliers are
    // whole numbers, so every layer still closes the loop exactly.
    for (var i = 0u; i < min(u.overlay_count, 8u); i = i + 1u) {
        let a = u.ov_a[i];
        g_zoom = a.z;
        g_seed = a.w;
        g_motion = u32(u.ov_b[i].x + 0.5);
        let o = scene_color(u32(a.x + 0.5), screen / max(g_zoom, 0.05) + seed_off());
        let b = u.ov_b[i];
        c += tint(max(o - u.c0.rgb, vec3<f32>(0.0)), b.y, b.z) * a.y;
    }
    // Vignette keeps edges calm for text; brightness caps overall contrast.
    let v = 1.0 - u.vignette * dot(screen * 0.5, screen * 0.5);
    c = c * v * u.brightness;
    // Static (time-independent) dither: hides gradient banding, keeps the loop exact.
    c += (hash21(px) - 0.5) * u.grain / 255.0;
    // `_spare` is the layer opacity. Premultiplied so a line change can fade the
    // picture toward black without a second compositing pass.
    let rgb = clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)) * u._spare;
    return vec4<f32>(rgb, u._spare);
}
