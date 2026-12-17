// Pack A: nature, light and sky. Warm, uplifting scenes.
// Same rules as scenes.wgsl: animate only through ang/orbit/lap with whole numbers, colors only
// from u.c0 and accent(), keep the center calm with edge(). Every name here starts with `a_`.

fn pack_a(i: u32, uv: vec2<f32>) -> vec3<f32> {
    var c = vec3<f32>(0.0);
    switch i {
        case 0u: { c = a_sunbeams(uv); }
        case 1u: { c = a_glitter(uv); }
        case 2u: { c = a_meadow(uv); }
        case 3u: { c = a_hills(uv); }
        case 4u: { c = a_lightrain(uv); }
        case 5u: { c = a_lining(uv); }
        case 6u: { c = a_fireflies(uv); }
        case 7u: { c = a_river(uv); }
        case 8u: { c = a_swells(uv); }
        case 9u: { c = a_rainbow(uv); }
        case 10u: { c = a_dandelions(uv); }
        case 11u: { c = a_pool(uv); }
        case 12u: { c = a_sunburst(uv); }
        default: { c = a_halo(uv); }
    }
    return c;
}

// Salt for noise lookups: the seed varies the texture, never the layout.
fn a_salt(k: f32) -> vec2<f32> { return vec2<f32>(g_seed * 2.7 * k, g_seed * 1.3 + k * 5.1); }

// ---------------------------------------------------------------- 0 Sunbeams (through a canopy)
fn a_sunbeams(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let s = a_salt(1.0);
    let sun = vec2<f32>(-0.45, 1.35);
    let sr = length(p - sun);
    var col = u.c0.rgb + accent(0.4) * 0.10 * smoothstep(-1.2, 1.0, p.y) + accent(1.6) * exp(-sr * 1.2) * 0.22;
    // Shafts fanning down from gaps in the leaves.
    let d = p - sun;
    let a = atan2(d.x, -d.y);
    let b1 = smoothstep(0.5, 0.9, noise(vec2<f32>(a * 11.0, 0.5) + s + orbit(1.0, 0.3, 0.0)));
    let b2 = smoothstep(0.55, 0.95, noise(vec2<f32>(a * 27.0, 3.5) + s + orbit(1.0, 0.45, 2.0)));
    let beams = (b1 * 0.7 + b2 * 0.45) * exp(-sr * 0.35) * smoothstep(-1.4, 0.6, p.y);
    col += accent(1.4 + 0.3 * a) * beams * (0.35 + 0.45 * edge());
    // Canopy: dense across the top and down the sides, swaying a touch.
    let lf = fbmn(p * vec2<f32>(2.4, 3.0) + s + orbit(1.0, 0.035, 1.0), 4);
    let leaf = noise(p * 14.0 + s + orbit(1.0, 0.04, 3.0));
    let top = smoothstep(0.3, 1.05, p.y);
    let side = smoothstep(1.3, 2.3, abs(p.x)) * smoothstep(-0.6, 0.9, p.y);
    let m = (lf * 0.7 + leaf * 0.3) * 0.6 + 0.62 * max(top, side);
    let cover = smoothstep(0.74, 0.79, m);
    let rim = smoothstep(0.66, 0.75, m) * (1.0 - cover);
    // Sky glimpsed through the gaps glows; leaf edges catch the light.
    let gap = smoothstep(0.5, 0.74, m) * (1.0 - cover);
    col += accent(1.9) * gap * (0.25 + 0.6 * exp(-sr * 0.8)) * smoothstep(0.0, 0.8, max(top, side));
    col += accent(1.7) * rim * 0.35 * exp(-sr * 0.5);
    col = mix(col, u.c0.rgb * 0.55 + accent(0.1) * 0.05, cover);
    // Dust motes drifting down, lit where they cross a shaft.
    var motes = vec3<f32>(0.0);
    for (var l = 0; l < 2; l++) {
        motes += drift_layer(uv, f32(l) + 3.0, -1.0, 0.11 + 0.06 * f32(l), 0.006 + 0.004 * f32(l), 0.35, 0.3);
    }
    col += motes * (beams * 1.6 + 0.12) * (1.0 - cover) * (0.4 + 0.6 * edge());
    return col;
}

// ---------------------------------------------------------------- 1 Sun Glitter (water close-up)
fn a_glitter(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let s = a_salt(2.0);
    let w = p * vec2<f32>(1.0, 2.4);
    let sw = noise(w * 1.2 + s + orbit(1.0, 0.6, 0.0)) * 0.6 + noise(w * 2.7 + s + 5.0 + orbit(2.0, 0.5, 2.0)) * 0.4;
    // A broad path of sunlight coming toward us from the upper right.
    let bx = (p.x - 1.25 + 0.35 * p.y) / (0.75 + 0.35 * (1.0 - p.y));
    let path = exp(-bx * bx) * smoothstep(-1.6, 1.0, p.y);
    var col = mix(u.c0.rgb, u.c0.rgb * 1.35 + accent(0.3) * 0.14, smoothstep(0.25, 0.8, sw));
    col += accent(1.2) * (path * 0.25 + 0.05) * (0.4 + sw);
    col += accent(1.6) * exp(-length((p - vec2<f32>(1.6, 1.25)) * vec2<f32>(0.6, 1.0)) * 1.6) * 0.3;
    // Glints: tiny flashes on the wave facets, each flashing whole times per loop.
    var gl = vec3<f32>(0.0);
    for (var l = 0; l < 2; l++) {
        let fl = f32(l);
        let q = p * vec2<f32>(11.0, 24.0) * (1.0 + 0.7 * fl) + vec2<f32>(7.3, 3.1) * fl;
        let id = floor(q);
        let f = fract(q) - 0.5;
        let h = hash21(id + fl * 17.0 + 0.5);
        let pos = (hash22(id + 3.0) - 0.5) * 0.6;
        let dd = f - pos;
        let k = 1.0 + floor(h * 3.0);
        let flash = pow(max(sin(ang(k) + h * TAU * 3.0), 0.0), 10.0);
        let core = exp(-dot(dd, dd) * 90.0);
        let star = exp(-abs(dd.x) * 9.0 - abs(dd.y) * 70.0) + exp(-abs(dd.x) * 70.0 - abs(dd.y) * 14.0) * 0.5;
        let zone = path * 1.3 + 0.15 + 0.35 * edge();
        gl += accent(1.7 + h * 0.6) * (core * 1.4 + star * 0.5) * flash * zone * smoothstep(0.35, 0.7, sw) * (1.0 - 0.3 * fl);
    }
    col += gl * 1.3;
    return mix(u.c0.rgb + accent(0.3) * 0.06, col, 0.55 + 0.45 * edge());
}

// ---------------------------------------------------------------- 2 Meadow (petals on the breeze)
// One petal per row, carried across by the wind (pattern repeats every `per` in x, so a lap wraps seamlessly).
fn a_petals(p: vec2<f32>, fl: f32) -> vec3<f32> {
    let rh = 0.2 + 0.08 * fl;
    let per = 3.0 + fl * 0.7;
    let y = p.y / rh + fl * 0.37;
    let row = floor(y);
    var acc = vec3<f32>(0.0);
    for (var j = -1; j <= 1; j++) {
        let r = row + f32(j);
        let h = hash21(vec2<f32>(r, fl * 13.7 + 4.0));
        let h2 = hash21(vec2<f32>(r * 1.7 + 3.1, fl * 5.3 + 9.0));
        let k = 1.0 + floor(h2 * 2.0);
        let t = lap(h, k);
        let px = (t + h2) * per;
        let dx = (fract((p.x - px) / per + 0.5) - 0.5) * per;
        let py = r + 0.5 + (h2 - 0.5) * 0.4 + 0.45 * sin(TAU * (t + h)) + 0.2 * sin(TAU * 3.0 * t + h * 5.0);
        let d = vec2<f32>(dx, (y - py) * rh);
        let spin = TAU * (2.0 * t + h);
        let e = rot(spin) * d;
        let sz = (0.032 + 0.022 * hash21(vec2<f32>(r, fl + 40.0))) * (1.0 + 0.5 * fl);
        let flip = 0.3 + 0.7 * abs(cos(TAU * 3.0 * t + h * 7.0));
        let q = e / vec2<f32>(sz * flip, sz * 0.55);
        let shape = exp(-dot(q, q) * 1.5);
        acc += accent(1.4 + h * 1.2) * shape * (1.0 - 0.2 * fl);
    }
    return acc;
}
fn a_meadow(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let s = a_salt(3.0);
    let sun = vec2<f32>(1.3, 0.9);
    let sr = length(p - sun);
    var col = mix(u.c0.rgb, u.c0.rgb + accent(0.6) * 0.3, smoothstep(0.9, -0.9, p.y));
    col += accent(1.8) * (exp(-sr * 1.3) * 0.4 + exp(-sr * 5.0) * 0.25);
    let haze = fbmn(p * vec2<f32>(0.8, 1.6) + s + orbit(1.0, 0.25, 0.0), 2);
    col += accent(1.2) * smoothstep(0.4, 0.8, haze) * 0.08;
    // Grass along the bottom: spiky blades whose tips lean with the breeze.
    let gy = -0.74 + 0.08 * noise(vec2<f32>(p.x * 1.1, 0.0) + s);
    var tip = gy;
    for (var b = 0; b < 3; b++) {
        let fb = f32(b);
        let bx = p.x * (9.0 + 6.0 * fb) + fb * 0.37 + (0.25 - 0.06 * fb) * sin(ang(1.0) + p.x * 0.7 + fb);
        let cb = floor(bx);
        let hb = hash21(vec2<f32>(cb, fb + 2.0));
        let lean = (hash21(vec2<f32>(cb, fb + 8.0)) - 0.5) * 0.5;
        let tri = clamp(1.0 - abs(fract(bx) - 0.5 - lean * 0.5) * 2.2, 0.0, 1.0);
        tip = max(tip, gy + (0.04 + 0.16 * hb) * (1.0 - 0.25 * fb) * pow(tri, 1.8) * step(0.25, hb));
    }
    let grass = smoothstep(tip + 0.004, tip - 0.004, p.y);
    let rim = exp(-max(tip - p.y, 0.0) * 30.0) * grass;
    col = mix(col, u.c0.rgb * 0.6 + accent(0.9) * 0.08, grass);
    col += accent(1.6) * rim * 0.3 * (0.5 + exp(-abs(p.x - sun.x) * 0.6));
    var pet = vec3<f32>(0.0);
    for (var l = 0; l < 3; l++) { pet += a_petals(p + vec2<f32>(0.0, 0.3 * f32(l)), f32(l)); }
    col += pet * (0.3 + 0.7 * edge()) * 0.9;
    // a little pollen floating up
    col += drift_layer(uv, 7.0, 1.0, 0.16, 0.006, 0.5, 0.5) * (0.3 + 0.7 * edge()) * 0.7;
    return col;
}

// ---------------------------------------------------------------- 3 Golden Hills
fn a_hills(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let s = a_salt(4.0);
    let sun = vec2<f32>(0.95, -0.12 + 0.025 * sin(ang(1.0)));
    let g = exp(-max(p.y + 0.35, 0.0) * 1.1);
    var col = mix(u.c0.rgb, accent(0.3 + 1.5 * g), g * 0.85);
    let sd = length((p - sun) * vec2<f32>(0.75, 1.0));
    col += accent(2.0) * (exp(-sd * 2.4) * 0.45 + exp(-sd * 11.0) * 0.45);
    for (var i = 0; i < 4; i++) {
        let fi = f32(i);
        let x = p.x + cos(ang(1.0)) * 0.035 * (fi + 1.0) + fi * 3.7;
        let hy = -0.22 - 0.17 * fi + 0.26 * (fbmn(vec2<f32>(x * (0.5 + 0.22 * fi), fi * 2.0) + s, 2) - 0.5) * (1.0 + 0.3 * fi);
        let m = smoothstep(hy + 0.004, hy - 0.004, p.y);
        let k = fi / 3.0;
        let light = exp(-abs(p.x - sun.x) * 0.7);
        let below = max(hy - p.y, 0.0);
        // Far hills fade into the golden air; near hills are deep and warm.
        let far = mix(accent(1.3 + 0.2 * fi) * 0.75 + u.c0.rgb * 0.3, accent(0.5) * 0.35 + u.c0.rgb * 0.6, k);
        let tone = mix(far, u.c0.rgb * (0.9 - 0.3 * k), smoothstep(0.0, 0.5, below) * (0.4 + 0.4 * k));
        let rim = exp(-below * (70.0 - 30.0 * k)) * (0.35 + 0.6 * light);
        col = mix(col, tone + accent(1.9) * rim * 0.45, m);
        // soft mist resting in the valley above each ridge
        col += accent(1.5) * exp(-max(p.y - hy, 0.0) * 7.0) * (1.0 - m) * 0.06 * (1.0 + light);
    }
    return col;
}

// ---------------------------------------------------------------- 4 Rain of Light
fn a_lightrain(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    var col = u.c0.rgb + accent(1.6) * exp(-max(1.2 - p.y, 0.0) * 1.8) * 0.18;
    col += accent(1.2) * exp(-max(p.y + 1.05, 0.0) * 3.5) * 0.2;
    var rain = vec3<f32>(0.0);
    for (var l = 0; l < 4; l++) {
        let fl = f32(l);
        let cw = 0.06 + 0.035 * fl;
        let x = (p.x + p.y * 0.1) / cw + fl * 0.31;
        let c = floor(x);
        let h = hash21(vec2<f32>(c, fl * 7.7 + 1.0));
        if (h < 0.4) { continue; }
        let h2 = hash21(vec2<f32>(c * 1.3 + 2.1, fl * 3.1 + 5.0));
        let per = 2.6 + 0.5 * h2;
        let k = 1.0 + floor(h2 * 2.0) + floor(fl * 0.5);
        let py = (lap(h, -k) + h2) * per;
        let dy = (fract((p.y - py) / per + 0.5) - 0.5) * per;
        let fx = (fract(x) - 0.5 - (h2 - 0.5) * 0.5) * cw;
        let wd = 0.0022 + 0.0018 * fl;
        let len = 0.25 + 0.45 * h;
        let tail = select(exp(dy * 90.0), exp(-dy / len * 2.5), dy > 0.0);
        let streak = (exp(-fx * fx / (wd * wd)) + 0.3 * exp(-fx * fx / (wd * wd * 20.0))) * tail;
        let head = exp(-(fx * fx + dy * dy) / (wd * wd * 10.0));
        rain += accent(1.3 + h2 * 1.2) * (streak * 0.7 + head * 0.9) * (0.5 + 0.25 * fl);
    }
    col += rain * (0.25 + 0.75 * edge());
    return col;
}

// ---------------------------------------------------------------- 5 Silver Lining (clouds lit from behind)
fn a_lining(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let s = a_salt(5.0);
    let sun = vec2<f32>(0.75, 0.8);
    let sr = length((p - sun) * vec2<f32>(0.8, 1.0));
    var col = mix(u.c0.rgb, u.c0.rgb + accent(0.6) * 0.22, smoothstep(-1.0, 1.0, p.y));
    col += accent(1.8) * (exp(-sr * 1.1) * 0.45 + exp(-sr * 5.0) * 0.5);
    let q = p * vec2<f32>(0.8, 1.25) + s;
    let wq = vec2<f32>(fbmn(q * 0.7 + orbit(1.0, 0.25, 0.0), 2), fbmn(q * 0.7 + vec2<f32>(4.1, 2.3) + orbit(1.0, 0.25, 2.0), 2));
    let f = fbmn(q + wq * 1.3 + orbit(1.0, 0.12, 3.0), 5);
    let dens = f - 0.2 * (1.0 - edge()) + 0.06;
    let body = smoothstep(0.5, 0.6, dens);
    let thick = smoothstep(0.55, 0.78, dens);
    let thin = smoothstep(0.42, 0.52, dens) * (1.0 - smoothstep(0.52, 0.66, dens));
    let lit = exp(-sr * 0.85);
    // Backlit: thick cores stay deep, thin edges blaze.
    let cloud = mix(u.c0.rgb * 1.2 + accent(0.4) * 0.2, u.c0.rgb * 0.85 + accent(0.2) * 0.07, thick);
    col = mix(col, cloud + accent(1.6) * lit * 0.3 * (1.0 - thick), body * 0.93);
    col += accent(1.9) * thin * (0.15 + 1.0 * lit);
    // light streaming between the clouds near the sun
    let d = p - sun;
    let ray = smoothstep(0.5, 0.95, noise(vec2<f32>(atan2(d.y, d.x) * 6.0, 1.0) + s + orbit(1.0, 0.3, 1.0)));
    col += accent(1.7) * ray * (1.0 - body) * exp(-sr * 0.7) * 0.15;
    return col;
}

// ---------------------------------------------------------------- 6 Fireflies (dusk)
fn a_fireflies(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let s = a_salt(6.0);
    let dusk = smoothstep(1.0, -0.8, p.y);
    var col = mix(u.c0.rgb, u.c0.rgb + accent(0.3) * 0.3, dusk * dusk);
    col += accent(1.0) * exp(-abs(p.y + 0.45) * 3.0) * 0.12;
    // Distant tree line, then the dark meadow.
    let ty = -0.42 + 0.22 * (fbmn(vec2<f32>(p.x * 1.3, 0.0) + s, 3) - 0.3) + 0.04 * noise(vec2<f32>(p.x * 8.0, 2.0) + s);
    let tm = smoothstep(ty + 0.004, ty - 0.004, p.y);
    col = mix(col, u.c0.rgb * 0.5 + accent(0.2) * 0.03, tm);
    var ff = vec3<f32>(0.0);
    for (var l = 0; l < 2; l++) {
        let fl = f32(l);
        let sc = 2.6 + 1.8 * fl;
        let q = p * sc + vec2<f32>(5.1, 2.7) * fl;
        let id = floor(q);
        for (var j = -1; j <= 1; j++) {
            for (var i = -1; i <= 1; i++) {
                let cid = id + vec2<f32>(f32(i), f32(j));
                let h = hash22(cid + fl * 9.0 + 0.3);
                if (h.x < 0.35) { continue; }
                let m1 = 1.0 + floor(h.y * 2.0);
                let wan = vec2<f32>(sin(ang(m1) + h.y * TAU) + 0.35 * sin(ang(2.0) + h.x * 9.0), cos(ang(1.0) + h.x * TAU) * 0.7 + 0.3 * sin(ang(3.0) + h.y * 5.0));
                let pos = cid + 0.5 + (h - 0.5) * 0.4 + wan * 0.28;
                let d = length(q - pos) / sc;
                let blink = pow(0.5 + 0.5 * sin(ang(1.0 + floor(h.x * 3.0)) + h.y * 40.0), 3.0);
                let r = 0.006 + 0.004 * h.y * (1.0 + fl);
                let glow = exp(-d * d / (r * r)) + 0.4 * exp(-d * d / (r * r * 30.0));
                ff += accent(1.5 + 0.6 * h.x) * glow * blink * (1.0 - 0.3 * fl);
            }
        }
    }
    let dense = 0.35 + 0.65 * smoothstep(0.8, -0.6, p.y);
    col += ff * dense * (0.3 + 0.7 * edge()) * 1.2;
    return col;
}

// ---------------------------------------------------------------- 7 River of Light
fn a_stream(p: vec2<f32>, yc: f32, wd: f32, dir: f32, salt: f32) -> vec3<f32> {
    let c = yc + 0.18 * sin(p.x * 0.8 + salt) + 0.08 * sin(p.x * 1.9 + salt * 2.3) + 0.03 * sin(ang(1.0) + p.x * 1.3);
    let n = (p.y - c) / (wd * (1.0 + 0.25 * sin(p.x * 0.6 + salt)));
    let body = exp(-n * n * 1.2);
    let wv = noise(vec2<f32>(p.x * 0.7, n * 1.3) + vec2<f32>(salt * 3.0, g_seed));
    let s1 = pow(0.5 + 0.5 * sin(p.x * 4.0 + n * 2.0 + wv * 6.0 - dir * ang(2.0)), 4.0);
    let s2 = pow(0.5 + 0.5 * sin(p.x * 9.0 - n * 3.0 + wv * 9.0 - dir * ang(3.0) + 1.3), 6.0);
    let flow = (s1 * 0.6 + s2 * 0.5) * exp(-n * n * 2.2);
    var col = accent(0.9 + n * 0.4) * body * 0.3 + accent(1.8 + 0.3 * n) * flow * 0.75;
    col += accent(0.5) * exp(-abs(n) * 0.7) * 0.06;
    // Sparkles carried downstream: 40 cells per lap, ids taken mod 40 so the lap wraps exactly.
    let q = vec2<f32>(p.x * 6.0 - dir * lap(0.0, 2.0) * 40.0, n * 1.5 + 0.5);
    let id = floor(q);
    let idm = vec2<f32>(id.x - 40.0 * floor(id.x / 40.0), id.y);
    let h = hash21(idm + salt);
    let pos = (hash22(idm + salt + 4.0) - 0.5) * 0.6;
    let dd = (fract(q) - 0.5 - pos) * vec2<f32>(1.0, 1.4);
    let sp = exp(-dot(dd, dd) * 60.0) * step(0.55, h) * exp(-n * n * 0.6);
    col += accent(2.0) * sp * 0.7;
    return col;
}
fn a_river(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    var col = u.c0.rgb + accent(0.4) * 0.05 * (1.0 + p.y * 0.3);
    let lo = a_stream(p, -0.68, 0.17, 1.0, 1.0 + g_seed);
    let hi = a_stream(p * vec2<f32>(-1.0, 1.0), 0.8, 0.11, 1.0, 4.0 + g_seed);
    col += (lo + hi * 0.75) * (0.55 + 0.45 * edge());
    return col;
}

// ---------------------------------------------------------------- 8 Ocean Swells
fn a_swells(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let s = a_salt(8.0);
    let hz = 0.42;
    let above = p.y - hz;
    let sun = vec2<f32>(-1.05, hz + 0.2);
    let g = exp(-max(above, 0.0) * 2.2);
    let sd = length((p - sun) * vec2<f32>(0.8, 1.0));
    var sky = mix(u.c0.rgb, accent(0.5 + 1.3 * g), g * 0.8);
    sky += accent(2.0) * (exp(-sd * 3.0) * 0.4 + exp(-sd * 14.0) * 0.4);
    // Water in perspective: w is the ground plane, z grows toward the horizon.
    let dz = max(hz - p.y, 1e-3);
    let z = 1.0 / dz;
    let w = vec2<f32>(p.x * z, z) + s;
    let fade = smoothstep(0.0, 0.45, dz);
    let a1 = w.y * 1.5 + w.x * 0.25 - ang(1.0);
    let a2 = w.y * 2.6 - w.x * 0.55 - ang(2.0) + 1.0;
    let a3 = w.y * 4.1 + w.x * 1.0 - ang(3.0) + 2.0;
    let chop = noise(w * vec2<f32>(1.3, 2.2) + orbit(1.0, 0.7, 0.0)) - 0.5;
    let slope = (1.5 * cos(a1) + 1.3 * cos(a2) + 1.0 * cos(a3) + 2.0 * chop) * fade;
    let crest = (sin(a1) + 0.5 * sin(a2) + 0.25 * sin(a3)) * fade;
    let near = smoothstep(0.0, 1.2, dz);
    var sea = mix(accent(0.6 + g) * 0.55 + u.c0.rgb * 0.5, u.c0.rgb * 1.1 + accent(0.3) * 0.08, near);
    sea *= 0.8 + 0.12 * slope;
    sea += accent(1.3) * smoothstep(0.6, 1.6, crest) * 0.12 * (1.0 - near * 0.5);
    let gx_ = abs(p.x - sun.x) / (0.06 + 0.55 * dz);
    let glare = exp(-gx_ * gx_) * exp(-dz * 1.1) * (0.4 + 0.6 * smoothstep(-1.0, 2.5, slope));
    sea += accent(2.0) * glare * 0.7;
    let col = mix(sea, sky, smoothstep(-0.003, 0.003, above));
    return mix(u.c0.rgb + accent(0.4) * 0.08, col, 0.65 + 0.35 * edge());
}

// ---------------------------------------------------------------- 9 Rainbow (after the rain)
fn a_rainbow(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let s = a_salt(9.0);
    let c = vec2<f32>(0.0, -2.45);
    let rr = length(p - c);
    let R = 3.25 + 0.03 * sin(ang(1.0));
    var col = mix(u.c0.rgb + accent(0.4) * 0.2, u.c0.rgb, smoothstep(-1.0, 1.1, p.y));
    let mist = fbmn(p * vec2<f32>(0.6, 1.1) + s + orbit(1.0, 0.25, 0.0), 3);
    // the sky inside the bow is a little brighter
    col += accent(1.5) * smoothstep(R - 0.1, R - 1.6, rr) * 0.07 * (0.6 + mist);
    let t = (rr - R) / 0.34;
    let band = exp(-t * t * 1.6);
    let reach = smoothstep(-1.1, -0.1, p.y) * (0.45 + 0.75 * mist);
    col += accent(1.0 + t * 0.95 + 0.15 * sin(ang(1.0))) * band * reach * (0.35 + 0.4 * edge()) * 0.6;
    let t2 = (rr - R - 0.72) / 0.4;
    let band2 = exp(-t2 * t2 * 1.6);
    col += accent(1.0 - t2 * 0.95) * band2 * reach * 0.12;
    // drifting low cloud along the bottom
    let cl = fbmn(vec2<f32>(p.x * 0.7, p.y * 2.0) + s + 3.0 + orbit(1.0, 0.35, 2.0), 3);
    let low = smoothstep(0.45, 0.75, cl) * smoothstep(-0.2, -0.95, p.y);
    col = mix(col, u.c0.rgb * 1.2 + accent(1.6) * 0.3, low * 0.6);
    return col;
}

// ---------------------------------------------------------------- 10 Dandelion Seeds
fn a_seed(q0: vec2<f32>, r: f32, tilt: f32) -> f32 {
    let q = rot(tilt) * q0;
    let rr = length(q);
    let a = atan2(q.x, q.y);
    let fan = smoothstep(2.4, 1.6, abs(a));
    let nfil = 30.0;
    let da = abs(fract(a * nfil / TAU + 0.5) - 0.5) * TAU / nfil * rr;
    let lw = r * 0.022;
    let spokes = exp(-da * da / (lw * lw)) * smoothstep(r * 1.02, r * 0.8, rr) * fan;
    let tips = exp(-(rr - r * 0.9) * (rr - r * 0.9) / (r * r * 0.012)) * fan * 0.45;
    let stem = exp(-q.x * q.x / (lw * lw)) * smoothstep(-1.15 * r, -1.0 * r, q.y) * smoothstep(0.05 * r, -0.1 * r, q.y);
    let pd = (q - vec2<f32>(0.0, -1.25 * r)) / vec2<f32>(r * 0.07, r * 0.2);
    let pod = exp(-dot(pd, pd));
    let soft = exp(-rr * rr / (r * r * 0.6)) * 0.22 * fan;
    return spokes * 0.75 + tips + stem * 0.7 + pod * 0.9 + soft;
}
fn a_dandelions(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let s = a_salt(10.0);
    let sun = vec2<f32>(-1.2, 1.1);
    let sr = length(p - sun);
    var col = mix(u.c0.rgb, u.c0.rgb + accent(0.5) * 0.28, smoothstep(-1.0, 1.2, p.y));
    col += accent(1.8) * (exp(-sr * 1.0) * 0.35 + exp(-sr * 4.0) * 0.3);
    col += accent(1.0) * smoothstep(0.45, 0.85, fbmn(p * 0.9 + s + orbit(1.0, 0.2, 0.0), 2)) * 0.06;
    var seeds = vec3<f32>(0.0);
    for (var l = 0; l < 3; l++) {
        let fl = f32(l);
        let cw = 0.42 + 0.22 * fl;
        let per = 2.9 + 0.4 * fl;
        let x = p.x / cw + fl * 0.41;
        let colm = floor(x);
        for (var j = -1; j <= 1; j++) {
            let cc = colm + f32(j);
            let h = hash21(vec2<f32>(cc, fl * 11.3 + 2.0));
            if (h < 0.25) { continue; }
            let h2 = hash21(vec2<f32>(cc * 1.9 + 0.7, fl * 4.1 + 6.0));
            let t = lap(h, 1.0);
            let py = (t + h2) * per;
            let dy = (fract((p.y - py) / per + 0.5) - 0.5) * per;
            let sway = 0.3 * sin(TAU * (t + h)) + 0.12 * sin(TAU * 2.0 * t + h * 9.0);
            let dx = (x - (cc + 0.5 + (h2 - 0.5) * 0.3 + sway)) * cw;
            let r = (0.045 + 0.03 * hash21(vec2<f32>(cc, fl + 30.0))) * (1.0 + 0.7 * fl);
            let tilt = 0.5 * cos(TAU * (t + h)) * 0.6 + (h2 - 0.5) * 0.5;
            let v = a_seed(vec2<f32>(dx, dy), r, tilt);
            seeds += accent(1.7 + 0.4 * h2) * v * (1.0 - 0.25 * fl);
        }
    }
    col += seeds * (0.35 + 0.65 * edge()) * 1.1;
    return col;
}

// ---------------------------------------------------------------- 11 Pool Light (sun on a pool floor)
fn a_pool(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let pp = (p + vec2<f32>(g_seed * 0.37, g_seed * 0.21)) * 2.6 - vec2<f32>(250.0);
    var ii = pp;
    var c = 1.0;
    let inten = 0.005;
    for (var n = 0; n < 5; n++) {
        let t = ang(f32(1 + n % 3)) * select(1.0, -1.0, n % 2 == 1);
        ii = pp + vec2<f32>(cos(t - ii.x) + sin(t + ii.y), sin(t - ii.y) + cos(t + ii.x));
        c += 1.0 / length(vec2<f32>(pp.x / (sin(ii.x + t) / inten), pp.y / (cos(ii.y + t) / inten)));
    }
    c = c / 5.0;
    c = 1.17 - pow(c, 1.4);
    let light = min(pow(abs(c), 8.0), 2.0);
    // Floor tiles, wobbling with the same light.
    let tp = (p + 0.015 * vec2<f32>(light, -light)) * 3.2;
    let fw = max(fwidth(tp.x), 1e-4);
    let gx = min(fract(tp.x), 1.0 - fract(tp.x));
    let gy = min(fract(tp.y), 1.0 - fract(tp.y));
    let grout = 1.0 - smoothstep(fw * 0.5, fw * 2.0 + 0.012, min(gx, gy));
    let depth = clamp(0.5 + 0.3 * p.y, 0.0, 1.0);
    var col = mix(u.c0.rgb * 1.1 + accent(0.2) * 0.14, u.c0.rgb + accent(0.6) * 0.22, depth);
    col *= 1.0 - grout * 0.12;
    col += accent(1.4 + 0.3 * depth) * light * (0.3 + 0.45 * edge());
    return col;
}

// ---------------------------------------------------------------- 12 Sunburst
fn a_sunburst(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let src = vec2<f32>(0.0, -1.35);
    let d = p - src;
    let r = length(d);
    let a = atan2(d.x, d.y);
    // Two ray sets turning opposite ways, each by one ray spacing per loop.
    let r1 = 0.5 + 0.5 * cos(a * 14.0 - ang(1.0));
    let r2 = 0.5 + 0.5 * cos(a * 9.0 + ang(1.0) + g_seed);
    let rays = smoothstep(0.35, 1.0, r1) * 0.6 + smoothstep(0.45, 1.0, r2) * 0.45;
    let fall = exp(-r * 0.5);
    var col = u.c0.rgb + accent(0.4) * 0.12 * exp(-r * 0.6);
    col += accent(0.7 + r * 0.35) * rays * fall * 0.45 * (0.35 + 0.65 * edge());
    let rings = 0.5 + 0.5 * sin(r * 5.0 - ang(2.0));
    col += accent(1.2) * rings * fall * 0.05;
    col += accent(2.0) * (exp(-r * 2.0) * 0.6 + exp(-r * 6.0) * 0.5);
    return col;
}

// ---------------------------------------------------------------- 13 Sun Halo (ice halo in cirrus)
fn a_halo(uv: vec2<f32>) -> vec3<f32> {
    let p = uv - seed_off();
    let s = a_salt(14.0);
    let sun = vec2<f32>(-1.0, 0.62);
    let r = length(p - sun);
    var col = mix(u.c0.rgb + accent(0.3) * 0.25, u.c0.rgb + accent(0.6) * 0.05, smoothstep(-1.0, 1.2, p.y));
    col += accent(1.8) * (exp(-r * 2.2) * 0.45 + exp(-r * 10.0) * 0.55);
    let cn = fbmn(vec2<f32>(p.x * 0.45, p.y * 2.4) + vec2<f32>(p.y * 0.6, 0.0) + s + orbit(1.0, 0.4, 0.0), 4);
    let wisps = smoothstep(0.45, 0.8, cn);
    col += accent(1.4) * wisps * 0.14 * (0.5 + exp(-r * 0.8));
    let R = 0.78 + 0.01 * sin(ang(1.0));
    let t = (r - R) / 0.06;
    let ring = smoothstep(-1.5, 0.0, t) * exp(-max(t, 0.0) * 0.7);
    let rt = clamp(t * 0.25 + 0.3, 0.0, 1.0);
    let breathe = 0.85 + 0.15 * sin(ang(1.0) + 1.0);
    col += accent(0.2 + rt * 1.6) * ring * (0.25 + 0.5 * cn) * breathe * 0.7;
    // sundogs on either side, a faint parhelic line through the sun
    for (var k = 0; k < 2; k++) {
        let sx = sun.x + select(-1.0, 1.0, k == 1) * (R + 0.03);
        let q = vec2<f32>((p.x - sx) * 7.0, (p.y - sun.y) * 16.0);
        col += accent(1.8) * exp(-dot(q, q)) * 0.4 * breathe;
    }
    col += accent(1.6) * exp(-(p.y - sun.y) * (p.y - sun.y) * 700.0) * exp(-abs(p.x - sun.x) * 0.8) * 0.12;
    return col;
}
