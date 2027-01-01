// ================================================================ Pack C: celebration & particles
// Joyful, festive particle backdrops. Every particle lives in a cell whose id never depends on
// phase; motion comes from lap()/orbit()/ang() with whole numbers only.

// One particle of a scrolling cell grid (see c_part).
struct c_P {
    d: vec2<f32>, // pixel minus particle center
    h: f32,       // per-particle hash
    g: vec2<f32>, // two more per-particle hashes (g also sets the jitter)
    t: f32,       // the column's lap position 0..1
};

// Cell grid whose columns (width cs.x) each scroll vertically by exactly `rows` cells per lap,
// with k = 1..kv whole laps per loop chosen per column. Row ids wrap mod `rows`, so the pattern
// repeats with period rows*cs.y and the wrap of lap() is invisible: the loop is seamless.
// dir = +1 rises, -1 falls. (jx, jy) picks the neighbor cell (-1..1).
fn c_part(uv: vec2<f32>, cs: vec2<f32>, rows: f32, dir: f32, salt: f32, kv: f32, jx: i32, jy: i32) -> c_P {
    let col = floor(uv.x / cs.x) + f32(jx);
    let hc = hash21(vec2<f32>(col * 0.731 + 1.3, salt * 1.17 + 0.5));
    let k = 1.0 + floor(hash21(vec2<f32>(col * 1.913 + 7.1, salt + 3.7)) * kv);
    let t = lap(hc, k);
    let y = uv.y - dir * t * rows * cs.y;
    let row = floor(y / cs.y) + f32(jy);
    let rid = row - rows * floor(row / rows);
    let key = vec2<f32>(col * 1.37 + salt * 0.31, rid * 2.11 + salt * 1.7);
    let h = hash21(key);
    let g = hash22(key + 5.3);
    let c = vec2<f32>((col + 0.5 + (g.x - 0.5) * 0.5) * cs.x, (row + 0.5 + (g.y - 0.5) * 0.5) * cs.y);
    return c_P(vec2<f32>(uv.x, y) - c, h, g, t);
}

// Static cell grid (no scrolling): same layout rules as c_part.
fn c_cell(uv: vec2<f32>, cs: f32, salt: f32, jx: i32, jy: i32) -> c_P {
    let id = floor(uv / cs) + vec2<f32>(f32(jx), f32(jy));
    let key = id * vec2<f32>(1.37, 2.11) + salt * 1.7;
    let h = hash21(key);
    let g = hash22(key + 5.3);
    let c = (id + 0.5 + (g - 0.5) * 0.5) * cs;
    return c_P(uv - c, h, g, 0.0);
}

fn c_box(q: vec2<f32>, hs: vec2<f32>) -> f32 {
    let d = abs(q) - hs;
    return length(max(d, vec2<f32>(0.0))) + min(max(d.x, d.y), 0.0);
}

// ---------------------------------------------------------------- C0 Confetti
// Tumbling paper rectangles fluttering down; flipping makes them catch the light.
fn c_confetti(uv: vec2<f32>) -> vec3<f32> {
    var col = u.c0.rgb + accent(0.8) * 0.05 * smoothstep(-1.2, 1.2, uv.y - seed_off().y);
    let dim = 0.2 + 0.8 * edge();
    for (var layer = 0; layer < 2; layer++) {
        let fl = f32(layer);
        let cs = vec2<f32>(0.15, 0.15) * (1.0 + 0.7 * fl);
        let rows = select(12.0, 8.0, layer == 1);
        let q0 = uv + vec2<f32>(fl * 3.7, 0.0);
        let aa = mix(0.007, 0.0035, fl);
        for (var j = -1; j <= 1; j++) {
            for (var i = -1; i <= 1; i++) {
                let c = c_part(q0, cs, rows, -1.0, 11.0 + fl * 7.0, 2.0, i, j);
                if (c.h < 0.5) { continue; }
                let m = 1.0 + floor(c.g.x * 2.0);
                let sgn = select(1.0, -1.0, c.g.y > 0.5);
                let sway = vec2<f32>(0.18 * cs.x * sin(ang(1.0) + c.h * TAU), 0.0);
                let q = rot(ang(m) * sgn + c.h * TAU) * (c.d - sway);
                let flip = cos(ang(m + 1.0) + c.g.y * TAU);
                let sz = 0.7 + 0.6 * fract(c.h * 7.3);
                let hs = vec2<f32>(0.25 * cs.x, 0.11 * cs.x * max(abs(flip), 0.12)) * sz;
                let sd = c_box(q, hs);
                let a = 1.0 - smoothstep(-aa, aa, sd);
                if (a <= 0.0) { continue; }
                let tint = accent(c.h * 6.0 + fl * 0.7);
                let glint = pow(abs(flip), 10.0);
                let shade = tint * (0.6 + 0.5 * abs(flip)) + accent(c.h * 6.0 + 1.0) * glint * 0.4;
                col = mix(col, shade, a * dim * (0.7 + 0.3 * fl));
            }
        }
    }
    return col;
}

// ---------------------------------------------------------------- C1 Fireworks
fn c_burst(p: vec2<f32>, c: vec2<f32>, h: f32, rad: f32) -> vec3<f32> {
    let t = lap(h, 1.0);
    let s = t / 0.6;
    if (s >= 1.0) { return vec3<f32>(0.0); }
    let r = rad * (1.0 - pow(1.0 - s, 3.0));
    let d = p - c + vec2<f32>(0.0, 0.2 * s * s); // the whole bloom droops as it fades
    let n = 22.0;
    let a = atan2(d.y, d.x);
    let j = floor(a / TAU * n + 0.5);
    let aj = j / n * TAU + 0.5 * h;
    let hj = hash21(vec2<f32>(j + 40.0, h * 17.0));
    let dir = vec2<f32>(cos(aj), sin(aj));
    let head = dir * r * (0.78 + 0.22 * hj);
    let tl = head * mix(0.25, 0.85, s);
    let sd = seg(d, tl, head);
    let w = 0.004 + 0.004 * (1.0 - s);
    let trail = exp(-sd * sd / (w * w)) * 0.55;
    let dh = length(d - head);
    let spark = exp(-dh * dh / 0.00012) * (0.75 + 0.25 * sin(hj * 40.0 + s * 22.0));
    let fade = pow(1.0 - s, 1.6) * smoothstep(0.0, 0.03, s);
    let dc = length(p - c);
    let bloom = exp(-dc / (r + 0.06) * 2.2) * 0.14;
    let flash = exp(-dc * 9.0) * pow(1.0 - s, 8.0) * 0.8;
    let tint = accent(h * 5.0);
    let hot = accent(h * 5.0 + 0.8);
    return (tint * (trail + bloom) + hot * (spark * 1.2 + flash)) * fade;
}
fn c_fireworks(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    var col = u.c0.rgb + accent(0.3) * 0.07 * smoothstep(-0.3, -1.3, p.y);
    let w = 1.8;
    let ti = floor(p.x / w);
    let lx = vec2<f32>(p.x - (ti + 0.5) * w, p.y);
    var acc = vec3<f32>(0.0);
    for (var b = 0; b < 3; b++) {
        let fb = f32(b);
        let hb = hash22(vec2<f32>(ti * 3.1 + fb, g_seed + 9.0));
        let c = vec2<f32>((hb.x - 0.5) * 0.45, select(0.2 + 0.5 * hb.y, -0.45 - 0.15 * hb.y, b == 2));
        let rad = 0.34 + 0.16 * hb.y;
        acc += c_burst(lx, c, fb / 3.0 + 0.25 * hb.x + ti * 0.37, rad);
    }
    col += acc * (0.15 + 0.85 * pow(edge(), 1.3)) * 2.0;
    return col;
}

// ---------------------------------------------------------------- C2 Glitter Rise
// Tiny four-point glints rising and twinkling.
fn c_glitter(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    var col = u.c0.rgb + accent(1.0) * 0.08 * smoothstep(0.3, -1.3, p.y);
    var acc = vec3<f32>(0.0);
    for (var layer = 0; layer < 2; layer++) {
        let fl = f32(layer);
        let cs = vec2<f32>(0.11, 0.11) * (1.0 + 0.6 * fl);
        let rows = select(18.0, 11.0, layer == 1);
        let q0 = uv + vec2<f32>(fl * 2.3, 0.0);
        for (var j = -1; j <= 1; j++) {
            for (var i = -1; i <= 1; i++) {
                let c = c_part(q0, cs, rows, 1.0, 3.0 + fl * 5.0, 2.0, i, j);
                if (c.h < 0.58) { continue; }
                let m = 1.0 + floor(c.g.x * 3.0);
                let tw = pow(0.5 + 0.5 * sin(ang(m) + c.h * 41.0), 3.0);
                let d = c.d - vec2<f32>(0.15 * cs.x * sin(ang(1.0) + c.h * TAU), 0.0);
                let q = select(d, rot(0.785) * d, c.g.y > 0.6);
                let r = 0.006 * (1.0 + 0.6 * fl);
                let dd = dot(d, d);
                let core = exp(-dd / (r * r));
                let arm = 0.03 * (1.0 + 0.5 * fl) * (0.3 + 0.7 * tw);
                let ww = 0.0035 * (1.0 + 0.4 * fl);
                let arms = exp(-abs(q.x) / ww - abs(q.y) / arm) + exp(-abs(q.y) / ww - abs(q.x) / arm);
                let halo = exp(-dd / (r * r * 14.0)) * 0.22;
                acc += accent(c.h * 5.0 + fl) * (core + arms * 0.7 + halo) * (0.2 + 0.8 * tw);
            }
        }
    }
    col += acc * (0.25 + 0.75 * edge()) * 1.1;
    return col;
}

// ---------------------------------------------------------------- C3 Sky Lanterns
fn c_lanterns(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    var col = mix(u.c0.rgb, u.c0.rgb * 1.4 + accent(0.2) * 0.08, smoothstep(1.0, -1.0, p.y));
    col += accent(1.7) * 0.12 * exp(-(p.y + 1.1) * 2.2);
    let dim = 0.3 + 0.7 * edge();
    for (var layer = 0; layer < 2; layer++) {
        let fl = f32(layer);
        let cs = vec2<f32>(0.26, 0.26) * (1.0 + 0.95 * fl);
        let rows = select(8.0, 4.0, layer == 1);
        let q0 = uv + vec2<f32>(fl * 4.1, 0.0);
        let s = cs.x * 0.15;
        let blur = mix(0.007, 0.004, fl);
        let bright = mix(0.6, 1.0, fl);
        for (var j = -1; j <= 1; j++) {
            for (var i = -1; i <= 1; i++) {
                let c = c_part(q0, cs, rows, 1.0, 21.0 + fl * 3.0, 1.0, i, j);
                if (c.h < 0.42) { continue; }
                let sway = vec2<f32>(0.18 * cs.x * sin(ang(1.0) + c.h * TAU), 0.0);
                let q = rot(0.1 * sin(ang(1.0) + c.h * TAU + 1.2)) * (c.d - sway);
                let hgt = s * 1.25;
                let v = clamp(q.y / hgt * 0.5 + 0.5, 0.0, 1.0);
                let wv = mix(s * 0.68, s * 0.95, v);
                let sd = c_box(q, vec2<f32>(wv, hgt) - s * 0.15) - s * 0.15;
                let a = 1.0 - smoothstep(-blur, blur, sd);
                let flick = 0.88 + 0.08 * sin(ang(3.0) + c.h * TAU) + 0.04 * sin(ang(7.0) + c.g.x * TAU);
                let tint = accent(0.7 + c.h * 0.7);
                let inner = exp(-pow((q.y + hgt * 0.9) / (hgt * 1.1), 2.0));
                let ribs = 0.93 + 0.07 * cos(q.x / s * 8.0);
                let body = tint * (0.55 + 1.1 * inner) * ribs * flick * (0.75 + 0.25 * smoothstep(0.0, -s * 0.5, sd));
                let hd = q + vec2<f32>(0.0, hgt * 0.3);
                let halo = exp(-dot(hd, hd) / (s * s * 5.0)) * 0.45 + exp(-dot(hd, hd) / (s * s * 12.0)) * 0.12;
                col += tint * halo * flick * bright * dim;
                col = mix(col, body * bright + u.c0.rgb * 0.3, a * dim * 0.95);
            }
        }
    }
    return col;
}

// ---------------------------------------------------------------- C4 Bubbles
fn c_bubbles(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let n = fbmn(uv * 0.6 + orbit(1.0, 0.2, 0.0), 2);
    var col = u.c0.rgb + accent(0.4 + n) * 0.07 * n + accent(1.2) * 0.05 * smoothstep(-0.2, 1.2, p.y);
    var acc = vec3<f32>(0.0);
    for (var layer = 0; layer < 2; layer++) {
        let fl = f32(layer);
        let cs = vec2<f32>(0.3, 0.3) * (1.0 + 0.85 * fl);
        let rows = select(7.0, 4.0, layer == 1);
        let q0 = uv + vec2<f32>(fl * 1.9, 0.0);
        for (var j = -1; j <= 1; j++) {
            for (var i = -1; i <= 1; i++) {
                let c = c_part(q0, cs, rows, 1.0, 31.0 + fl * 4.0, 1.0, i, j);
                if (c.h < 0.45) { continue; }
                let r = cs.x * (0.13 + 0.12 * c.g.x);
                var d = c.d - vec2<f32>(0.15 * cs.x * sin(ang(1.0) + c.h * TAU), 0.0);
                let wob = 0.04 * sin(ang(2.0) + c.h * TAU);
                d = d * vec2<f32>(1.0 + wob, 1.0 - wob);
                let x = length(d) / r;
                if (x > 1.6) { continue; }
                let e = d / r;
                let rim = exp(-pow((x - 1.0) / 0.07, 2.0));
                let film = pow(clamp(x, 0.0, 1.0), 5.0) * (1.0 - smoothstep(0.97, 1.03, x)) * 0.45;
                let hue = 0.7 * e.x + 0.9 * e.y + x * 0.8 + c.h * 3.0 + 0.4 * sin(ang(1.0) + c.h * TAU);
                let s1 = e - vec2<f32>(-0.4, 0.42);
                let s2 = e - vec2<f32>(0.32, -0.36);
                let spec = exp(-dot(s1, s1) / 0.025) + 0.35 * exp(-dot(s2, s2) / 0.008);
                acc += accent(hue) * (rim * 0.8 + film) + accent(hue + 1.2) * spec * 0.8;
            }
        }
    }
    col += acc * (0.25 + 0.75 * edge());
    return col;
}

// ---------------------------------------------------------------- C5 Petals
fn c_petals(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    var col = u.c0.rgb + accent(0.3) * 0.07 * smoothstep(-1.0, 1.3, p.y + 0.3 * p.x);
    let dim = 0.2 + 0.8 * edge();
    for (var layer = 0; layer < 2; layer++) {
        let fl = f32(layer);
        let cs = vec2<f32>(0.2, 0.2) * (1.0 + 0.9 * fl);
        let rows = select(10.0, 5.0, layer == 1);
        let q0 = uv + vec2<f32>(fl * 2.7, 0.0);
        let aa = mix(0.008, 0.004, fl);
        for (var j = -1; j <= 1; j++) {
            for (var i = -1; i <= 1; i++) {
                let c = c_part(q0, cs, rows, -1.0, 41.0 + fl * 6.0, 2.0, i, j);
                if (c.h < 0.58) { continue; }
                let m = 1.0 + floor(c.g.x * 2.0);
                let sgn = select(1.0, -1.0, c.g.y > 0.5);
                let sway = vec2<f32>(0.25 * cs.x * sin(ang(1.0) + c.h * TAU), 0.08 * cs.x * sin(ang(2.0) + c.g.x * TAU));
                var q = rot(ang(m) * sgn + c.h * TAU) * (c.d - sway);
                let fx = max(abs(cos(ang(1.0) + c.g.y * TAU)), 0.22);
                q.x = q.x / fx;
                let s = cs.x * (0.19 + 0.07 * c.g.x);
                let yy = clamp(q.y / s, -1.0, 1.0);
                let wv = s * 0.8 * sqrt(max((1.0 - yy) * (1.0 + yy), 0.0)) * (0.6 + 0.4 * (yy * 0.5 + 0.5)) + s * 0.03;
                let notch = 0.2 * s * exp(-pow(q.x / (0.14 * s), 2.0));
                let tipd = select(-q.y - s, q.y - (s - notch), q.y > 0.0);
                let sd = max((abs(q.x) - wv) * fx, tipd);
                let a = 1.0 - smoothstep(-aa, aa, sd);
                if (a <= 0.0) { continue; }
                let t = yy * 0.5 + 0.5;
                let tint = mix(accent(1.0 + c.h * 0.8) * 0.65, accent(1.4 + c.h * 0.8) * 1.05, t);
                let vein = 0.9 + 0.1 * smoothstep(0.0, 0.12 * s, abs(q.x));
                col = mix(col, tint * vein * (0.65 + 0.35 * fx), a * dim * (0.75 + 0.2 * fl));
            }
        }
    }
    return col;
}

// ---------------------------------------------------------------- C7 Light Balloons
fn c_balloons(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    var col = u.c0.rgb + accent(0.5) * 0.06 * smoothstep(-1.2, 1.0, p.y);
    let dim = 0.25 + 0.75 * edge();
    let ldir = normalize(vec3<f32>(-0.45, 0.55, 0.7));
    for (var layer = 0; layer < 2; layer++) {
        let fl = f32(layer);
        let cs = vec2<f32>(0.27, 0.27) * (1.0 + 0.7 * fl);
        let rows = select(8.0, 5.0, layer == 1);
        let q0 = uv + vec2<f32>(fl * 3.3, 0.0);
        let aa = mix(0.007, 0.004, fl);
        let bright = mix(0.65, 1.0, fl);
        for (var j = -1; j <= 1; j++) {
            for (var i = -1; i <= 1; i++) {
                let c = c_part(q0, cs, rows, 1.0, 51.0 + fl * 2.0, 1.0, i, j);
                if (c.h < 0.5) { continue; }
                let s = cs.x * 0.15;
                let sway = vec2<f32>(0.15 * cs.x * sin(ang(1.0) + c.h * TAU), 0.0);
                let q = rot(0.12 * sin(ang(1.0) + c.h * TAU + 0.8)) * (c.d - sway - vec2<f32>(0.0, s * 1.2));
                let rx = s * 0.82 * (1.0 + 0.12 * clamp(q.y / s, -1.0, 1.0));
                let e2 = vec2<f32>(q.x / rx, q.y / s);
                let e = length(e2);
                let sdf = (e - 1.0) * s * 0.85;
                let a = 1.0 - smoothstep(-aa, aa, sdf);
                let tint = accent(c.h * 6.0);
                // string below the knot
                let sy = -q.y - s;
                let sxw = q.x - 0.06 * s * sin(sy / s * 5.0 + ang(2.0) + c.h * TAU);
                let strg = exp(-sxw * sxw / 0.000012) * step(0.0, sy) * exp(-max(sy, 0.0) / (s * 1.6)) * 0.35;
                let knot = exp(-(q.x * q.x + (sy - 0.05 * s) * (sy - 0.05 * s)) / (s * s * 0.012));
                let halo = exp(-dot(q, q) / (s * s * 7.0)) * 0.22;
                col += tint * (halo + strg + knot * 0.6) * bright * dim;
                if (a > 0.0) {
                    let nz = sqrt(max(1.0 - e * e, 0.0));
                    let lit = max(dot(vec3<f32>(e2, nz), ldir), 0.0);
                    let spec = pow(lit, 28.0);
                    let glowin = 0.35 * (1.0 - e);
                    let bal = tint * (0.3 + 0.7 * lit + glowin) + accent(c.h * 6.0 + 1.0) * spec * 0.7;
                    col = mix(col, bal * bright, a * dim * 0.92);
                }
            }
        }
    }
    return col;
}

// ---------------------------------------------------------------- C8 Ribbons
// Wide twisting satin ribbons streaming along the top and bottom edges.
fn c_ribbons(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    var col = u.c0.rgb;
    for (var i = 0; i < 4; i++) {
        let fi = f32(i);
        let side = select(1.0, -1.0, i % 2 == 1);
        let base = side * select(0.64, 0.86, i > 1);
        let sg = select(1.0, -1.0, i == 1 || i == 2);
        let x = p.x;
        let yc = base + 0.12 * sin(x * 0.85 + ang(1.0) * sg + fi * 1.7 + g_seed) + 0.05 * sin(x * 2.0 - ang(2.0) * sg + fi * 2.9);
        let tw = sin(x * (1.1 + 0.25 * fi) + ang(1.0) * sg + fi * 2.3 + g_seed * 0.7);
        let wmax = select(0.075, 0.05, i > 1);
        let w = wmax * (0.12 + 0.88 * abs(tw));
        let dy = p.y - yc;
        let m = 1.0 - smoothstep(w * 0.8, w + 0.006, abs(dy));
        let face = select(0.35, 0.0, tw > 0.0);
        let tone = accent(fi * 0.55 + face + 0.15 * sin(x * 0.5));
        let shimmer = 0.8 + 0.2 * sin(x * 4.0 - ang(3.0) * sg + fi);
        let shade = 0.35 + 0.65 * abs(tw);
        let sheen = pow(abs(tw), 6.0) * exp(-pow(dy / (w * 0.4 + 0.004), 2.0));
        let rib = tone * shade * shimmer + accent(fi * 0.55 + 1.0) * sheen * 0.6;
        let glow = exp(-abs(dy) / 0.11) * 0.08 * (0.4 + 0.6 * abs(tw));
        let depth = select(1.0, 0.7, i > 1);
        col += tone * glow * depth;
        col = mix(col, rib * depth, m * 0.9);
    }
    return mix(u.c0.rgb, col, 0.3 + 0.7 * smoothstep(0.1, 0.55, abs(g_scr.y)));
}

// ---------------------------------------------------------------- C9 String Lights
fn c_wirey(s: f32, sp: f32, y0: f32, sag: f32) -> f32 {
    return y0 - sag * 4.0 * s * (1.0 - s) * (1.0 + 0.05 * sin(ang(1.0) + sp * 1.7));
}
fn c_strand(p: vec2<f32>, y0: f32, sag: f32, span: f32, off: f32, nb: f32, rad: f32, soft: f32, salt: f32) -> vec3<f32> {
    let sx = (p.x + off) / span;
    let sp = floor(sx);
    let s = sx - sp;
    let wy = c_wirey(s, sp, y0, sag);
    var acc = accent(0.2) * exp(-pow((p.y - wy) / 0.003, 2.0)) * 0.12 * (1.0 - soft);
    let i0 = floor(s * nb);
    for (var jb = -1; jb <= 1; jb++) {
        let idx = i0 + f32(jb);
        let sb = (idx + 0.5) / nb;
        let spb = sp + floor(sb);
        let s2 = fract(sb);
        let bx = (spb + s2) * span - off;
        let by = c_wirey(s2, spb, y0, sag) - rad * 1.6;
        let gid = spb * nb + floor(s2 * nb) + salt;
        let d = p - vec2<f32>(bx, by);
        let dd = dot(d, d);
        let tw = 0.55 + 0.45 * sin(ang(2.0) - gid * 0.9);
        let tint = accent(fract(gid * 0.37) * 2.0 + salt);
        let rr = rad * (1.0 + 2.0 * soft);
        let core = mix(exp(-dd / (rr * rr)), 1.0 - smoothstep(rr * 0.75, rr, sqrt(dd)), soft) * (1.0 - 0.4 * soft);
        let halo = exp(-dd / (rr * rr * 6.0)) * 0.3 + exp(-sqrt(dd) / (rr * 2.5)) * 0.12;
        acc += tint * (core * 1.1 + halo) * tw;
    }
    return acc;
}
fn c_stringlights(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    var col = u.c0.rgb + accent(0.6) * 0.05 * smoothstep(0.0, 1.2, abs(p.y));
    var acc = c_strand(p, 0.78, 0.13, 0.95, 0.3, 6.0, 0.02, 1.0, 0.7) * 0.45;
    acc += c_strand(p, 0.9, 0.2, 1.25, 0.9, 7.0, 0.013, 0.45, 1.3) * 0.7;
    acc += c_strand(p, 1.02, 0.3, 1.7, 0.0, 8.0, 0.011, 0.0, 0.0);
    acc += c_strand(p, -0.66, 0.24, 1.5, 0.5, 7.0, 0.011, 0.15, 0.4) * 0.85;
    col += acc * (0.3 + 0.7 * edge());
    return col;
}

// ---------------------------------------------------------------- C11 Comets
fn c_comets(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let asp = u.res.x / u.res.y;
    let neb = fbmn(uv * 0.5 + orbit(1.0, 0.15, 0.0), 2);
    var col = u.c0.rgb + accent(neb * 2.0) * 0.06 * neb;
    var acc = vec3<f32>(0.0);
    for (var i = 0; i < 4; i++) {
        let fi = f32(i);
        let rx = asp * (0.6 + 0.09 * fi);
        let ry = 0.62 + 0.09 * fi;
        let q = rot((fi - 1.5) * 0.09) * p;
        let e = q / vec2<f32>(rx, ry);
        let r = max(length(e), 1e-3);
        let th = atan2(e.y, e.x);
        let dn = select(1.0, -1.0, i % 2 == 1);
        let hth = ang(1.0) * dn + fi * 1.9 + g_seed;
        let behind = fract((hth - th) * dn / TAU) * TAU;
        let ql = length(q);
        let dr = ql - ql / r;
        let wdt = 0.005 + 0.03 * behind;
        let tl = exp(-behind * 1.5);
        let tail = exp(-dr * dr / (wdt * wdt)) * tl * (0.35 + 0.65 * exp(-behind * 5.0));
        let hp = vec2<f32>(cos(hth) * rx, sin(hth) * ry);
        let dh = q - hp;
        let hd = dot(dh, dh);
        let head = exp(-hd / 0.0005) * 1.3 + exp(-hd / 0.008) * 0.3;
        let path = exp(-dr * dr / 0.00002) * 0.05;
        acc += accent(fi * 0.6 + behind * 0.25) * (tail * 0.85 + path) + accent(fi * 0.6 + 1.0) * head;
    }
    col += acc * (0.25 + 0.75 * edge());
    return col;
}

// ---------------------------------------------------------------- C12 Spark Fountains
fn c_spark(p: vec2<f32>, e: vec2<f32>, v: vec2<f32>, g: f32, tt: f32) -> f32 {
    let pos = e + v * tt + vec2<f32>(0.0, 0.5 * g * tt * tt);
    let t0 = max(tt - 0.05, 0.0);
    let prev = e + v * t0 + vec2<f32>(0.0, 0.5 * g * t0 * t0);
    let d = seg(p, prev, pos);
    return exp(-d * d / 0.000016) + exp(-d / 0.012) * 0.08;
}
fn c_fountains(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    var col = u.c0.rgb;
    var acc = vec3<f32>(0.0);
    for (var grp = 0; grp < 2; grp++) {
        let fg = f32(grp);
        let top = grp == 0;
        let w = 1.1;
        let sx = p.x / w + fg * 0.5;
        let ti0 = floor(sx);
        let nb = select(-1.0, 1.0, fract(sx) > 0.5);
        for (var tj = 0; tj < 2; tj++) {
            let ti = ti0 + select(0.0, nb, tj == 1);
            let e = vec2<f32>((ti + 0.5 - fg * 0.5) * w, select(-1.05, 1.05, top));
            let de = length(p - e);
            acc += accent(1.6 + fg * 0.5) * (exp(-de * 6.0) * 0.35 + exp(-de * 25.0) * 0.5);
            // Where this fountain's sparks can be, with their glow: outside it they add
            // less than one step of colour, and most pixels are outside most of them.
            let reach = select(0.44, 0.69, top);
            let low = select(-1.19, -0.08, top);
            let high = select(-0.37, 1.19, top);
            if (abs(p.x - e.x) > reach || p.y < low || p.y > high) { continue; }
            for (var n = 0; n < 12; n++) {
                let fn_ = f32(n);
                let hh = hash22(vec2<f32>(ti * 3.7 + fn_ * 0.61, fg * 9.0 + fn_));
                let k = 1.0 + floor(hash21(vec2<f32>(fn_, ti + fg * 5.0)) * 3.0);
                let t = lap(hh.x * 3.0 + hh.y, k);
                var v: vec2<f32>;
                var g: f32;
                if (top) {
                    v = vec2<f32>((hh.x - 0.5) * 1.3, -0.05 - 0.35 * hh.y);
                    g = -1.9;
                } else {
                    v = vec2<f32>((hh.x - 0.5) * 0.7, 1.35 + 0.45 * hh.y);
                    g = -3.0;
                }
                let tt = t * 0.85;
                let fade = pow(1.0 - t, 1.4) * smoothstep(0.0, 0.05, t);
                acc += accent(1.3 + hh.y * 1.2 + fg * 0.5) * c_spark(p, e, v, g, tt) * fade;
            }
        }
    }
    col += acc * (0.25 + 0.75 * edge()) * 1.8;
    return col;
}

// ---------------------------------------------------------------- C13 Sunburst
fn c_sunburst(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let o = vec2<f32>(0.0, -1.3);
    let d = p - o;
    let a = atan2(d.x, d.y);
    let r = length(d);
    let r1 = 0.5 + 0.5 * cos(a * 26.0 - ang(1.0));
    let r2 = 0.5 + 0.5 * cos(a * 15.0 + ang(1.0) + 1.3);
    let rays = smoothstep(0.35, 1.0, r1 * 0.65 + r2 * 0.45);
    let fall = exp(-r * 0.5);
    let ring = pow(0.5 + 0.5 * cos(r * 6.0 - ang(2.0)), 6.0);
    var col = u.c0.rgb + accent(1.8) * exp(-r * 1.3) * 0.55;
    let calm = 0.3 + 0.7 * edge();
    col += accent(0.6 + a * 0.4) * rays * fall * 0.35 * calm;
    col += accent(1.2 + a * 0.3) * ring * fall * 0.12 * calm;
    // sparkles streaming outward along the rays (radial rows wrap mod 6)
    let n = 52.0;
    let ca = a / TAU * n;
    let rr = r * 5.0 - lap(0.0, 1.0) * 6.0;
    var sp = vec3<f32>(0.0);
    for (var j = -1; j <= 1; j++) {
        let cid = floor(ca) + f32(j);
        let row = floor(rr);
        let rid = row - 6.0 * floor(row / 6.0);
        let h = hash22(vec2<f32>(cid, rid + 3.0));
        if (h.x < 0.55) { continue; }
        let pa = (cid + 0.5 + (h.y - 0.5) * 0.6) / n * TAU;
        let prr = row + 0.5 + (h.x - 0.5) * 0.6;
        let pr = (prr + lap(0.0, 1.0) * 6.0) / 5.0;
        let pp = o + pr * vec2<f32>(sin(pa), cos(pa));
        let dd = dot(p - pp, p - pp);
        let sz = 0.004 + 0.004 * pr;
        let tw = 0.6 + 0.4 * sin(ang(2.0) + h.y * 40.0);
        sp += accent(1.5 + h.y * 1.5) * (exp(-dd / (sz * sz)) + exp(-dd / (sz * sz * 10.0)) * 0.2) * tw;
    }
    col += sp * calm * 0.9;
    return col;
}

// ---------------------------------------------------------------- C14 Fireflies
fn c_fireflies(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let n = fbmn(vec2<f32>(uv.x * 1.2, uv.y * 0.6) + orbit(1.0, 0.2, 0.0), 2);
    var col = u.c0.rgb + accent(0.3) * 0.08 * smoothstep(-0.1, -1.3, p.y) * (0.5 + n);
    var acc = vec3<f32>(0.0);
    for (var layer = 0; layer < 2; layer++) {
        let fl = f32(layer);
        let cs = 0.3 * (1.0 + 0.8 * fl);
        let q0 = uv + vec2<f32>(fl * 3.9, fl * 1.3);
        let r = mix(0.006, 0.012, fl);
        for (var j = -1; j <= 1; j++) {
            for (var i = -1; i <= 1; i++) {
                let c = c_cell(q0, cs, 71.0 + fl * 9.0, i, j);
                if (c.h < 0.4) { continue; }
                let wander = orbit(1.0, 0.18 * cs, c.h * TAU) + orbit(-2.0, 0.09 * cs, c.g.x * TAU) + orbit(3.0, 0.04 * cs, c.g.y * TAU);
                let d = c.d - wander;
                let dd = dot(d, d);
                let m = 1.0 + floor(c.g.y * 3.0);
                let blink = 0.12 + 0.88 * smoothstep(0.35, 1.0, 0.5 + 0.5 * sin(ang(m) + c.h * TAU * 3.0));
                let k = exp(-dd / (r * r)) * 1.5 + exp(-dd / (r * r * 14.0)) * 0.45 + exp(-sqrt(dd) / (r * 7.0)) * 0.12;
                acc += mix(accent(1.3 + c.h * 0.8), accent(2.0), 0.3) * k * blink * (1.0 - 0.25 * fl);
            }
        }
    }
    col += acc * (0.2 + 0.8 * edge());
    return col;
}

fn pack_c(i: u32, uv: vec2<f32>) -> vec3<f32> {
    switch i {
        case 0u: { return c_confetti(uv); }
        case 1u: { return c_fireworks(uv); }
        case 2u: { return c_glitter(uv); }
        case 3u: { return c_lanterns(uv); }
        case 4u: { return c_bubbles(uv); }
        case 5u: { return c_petals(uv); }
        case 6u: { return c_balloons(uv); }
        case 7u: { return c_ribbons(uv); }
        case 8u: { return c_stringlights(uv); }
        case 9u: { return c_comets(uv); }
        case 10u: { return c_fountains(uv); }
        case 11u: { return c_sunburst(uv); }
        case 12u: { return c_fireflies(uv); }
        default: { return u.c0.rgb; }
    }
}
