// ================================================================ Pack E: vertical bars
// Every function/const here is prefixed `e_`. Bars sit at random spots (some cells stay empty);
// the layout depends only on the seed. Animation only via ang()/orbit() with whole numbers.

struct EBar {
    cx: f32,    // center x
    half: f32,  // half width
    tilt: f32,  // shear: x offset per unit of y
    fade: f32,  // 0..1 fade in/out over the loop
    h: f32,     // per-bar random 0..1 (color / texture)
    on: f32,    // 1 if this cell holds a bar
};

// The bar owned by cell `id`. cw = cell width, hw = width spread, tilt_max = max slant.
fn e_bar(id: f32, cw: f32, hw: f32, tilt_max: f32) -> EBar {
    let s = g_seed * 1.37;
    let h = hash21(vec2<f32>(id, s + 3.0));
    let h2 = hash21(vec2<f32>(id + 0.5, s + 9.0));
    let h3 = hash21(vec2<f32>(id - 0.5, s + 15.0));
    let h4 = hash21(vec2<f32>(id + 0.25, s + 21.0));
    var b: EBar;
    b.cx = (id + 0.2 + 0.6 * h3) * cw;
    b.half = cw * (0.12 + hw * h);
    b.tilt = (h4 - 0.5) * 2.0 * tilt_max;
    // Fade in and out once or twice per loop, each bar at its own moment.
    let k = 1.0 + floor(h3 * 2.0);
    b.fade = smoothstep(0.05, 0.85, 0.5 + 0.5 * sin(ang(k) + h * TAU));
    b.h = h;
    b.on = step(0.38, h2);
    return b;
}

// Bars thin out toward the middle of the frame so lyrics stay readable.
fn e_calm() -> f32 { return 0.2 + 0.8 * edge(); }

fn e_bg(p: vec2<f32>) -> vec3<f32> { return u.c0.rgb + accent(p.x * 0.15) * 0.04; }

// ---------------------------------------------------------------- 0 Fading Bars
fn e_fading(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let cw = 0.16;
    let aa = max(fwidth(p.x), 1e-4);
    var col = e_bg(p);
    let id0 = floor(p.x / cw);
    for (var o = -1; o <= 1; o++) {
        let b = e_bar(id0 + f32(o), cw, 0.3, 0.0);
        let d = abs(p.x - b.cx);
        let cov = (1.0 - smoothstep(b.half - aa, b.half + aa * 3.0 + 0.012, d)) * b.on * b.fade;
        // Soft vertical falloff so bars dissolve rather than end in hard lines.
        let v = 0.55 + 0.45 * cos(p.y * 1.4 + b.h * TAU);
        col = mix(col, accent(b.h * 2.0) * (0.6 + 0.5 * v), cov * 0.85 * e_calm());
    }
    return col;
}

// ---------------------------------------------------------------- 1 Slanted Bars
fn e_slanted(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let cw = 0.2;
    let aa = max(fwidth(p.x), 1e-4);
    var col = e_bg(p);
    let id0 = floor(p.x / cw);
    for (var o = -1; o <= 1; o++) {
        let b = e_bar(id0 + f32(o), cw, 0.3, 0.14);
        let d = abs(p.x - b.cx - p.y * b.tilt);
        let cov = (1.0 - smoothstep(b.half - aa, b.half + aa * 3.0 + 0.01, d)) * b.on * b.fade;
        col = mix(col, accent(b.h * 2.0 + 0.2) * 0.95, cov * 0.9 * e_calm());
    }
    return col;
}

// ---------------------------------------------------------------- 2 Textured Bars
fn e_textured(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let cw = 0.28;
    let aa = max(fwidth(p.x), 1e-4);
    var col = e_bg(p);
    let id0 = floor(p.x / cw);
    for (var o = -1; o <= 1; o++) {
        let b = e_bar(id0 + f32(o), cw, 0.35, 0.05);
        let lx = p.x - b.cx - p.y * b.tilt;
        let cov = (1.0 - smoothstep(b.half - aa, b.half + aa * 2.0, abs(lx))) * b.on;
        if (cov > 0.002) {
            // Fine vertical grain plus a slow mottling, both drifting in a closed loop.
            let drift = orbit(1.0, 0.35, b.h * TAU);
            let grain = fbmn(vec2<f32>(lx * 70.0, p.y * 0.8 + b.h * 31.0) + drift, 3);
            let mott = fbmn(vec2<f32>(lx * 6.0, p.y * 1.3) + vec2<f32>(b.h * 17.0, 4.0) + drift * 0.5, 2);
            let tex = 0.6 * grain + 0.4 * mott;
            var bc = accent(b.h * 2.0 + tex * 0.9) * (0.35 + 1.1 * tex);
            // Rounded shading across the bar.
            let u2 = lx / b.half;
            bc *= 0.75 + 0.25 * sqrt(max(1.0 - u2 * u2, 0.0));
            col = mix(col, bc, cov * b.fade * 0.95 * e_calm());
        }
    }
    return col;
}

// ---------------------------------------------------------------- 3 Glowing Bars
fn e_glow(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let cw = 0.2;
    var col = e_bg(p);
    let id0 = floor(p.x / cw);
    for (var o = -2; o <= 2; o++) {
        let b = e_bar(id0 + f32(o), cw, 0.2, 0.04);
        let d = abs(p.x - b.cx - p.y * b.tilt);
        let w = b.half * 0.45;
        let core = exp(-(d * d) / (w * w));
        let halo = exp(-d / (b.half * 3.0));
        let tube = accent(b.h * 2.0 + 0.4);
        // Hot white-ish core, colored halo; brightness breathes with the fade.
        let glow = mix(tube, vec3<f32>(1.0), 0.55) * core * 0.9 + tube * halo * 0.4;
        col += glow * b.on * (0.25 + 0.75 * b.fade) * e_calm();
    }
    return col;
}

// ---------------------------------------------------------------- 4 Solid Bars
fn e_solid(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let cw = 0.24;
    let aa = max(fwidth(p.x), 1e-4);
    var col = e_bg(p);
    let id0 = floor(p.x / cw);
    for (var o = -1; o <= 1; o++) {
        let b = e_bar(id0 + f32(o), cw, 0.4, 0.0);
        // Flat opaque bars that sway sideways a little.
        let sway = 0.03 * sin(ang(1.0) + b.h * TAU);
        let d = abs(p.x - b.cx - sway);
        let cov = (1.0 - smoothstep(b.half - aa, b.half + aa, d)) * b.on;
        col = mix(col, accent(b.h * 2.0 + 0.3) * 0.9, cov * e_calm());
    }
    return col;
}

fn pack_e(i: u32, uv: vec2<f32>) -> vec3<f32> {
    switch i {
        case 0u: { return e_fading(uv); }
        case 1u: { return e_slanted(uv); }
        case 2u: { return e_textured(uv); }
        case 3u: { return e_glow(uv); }
        case 4u: { return e_solid(uv); }
        default: { return u.c0.rgb; }
    }
}
