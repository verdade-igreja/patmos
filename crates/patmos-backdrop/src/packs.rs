//! Scene packs: extra scenes written as separate files so they can be authored in parallel.
//! Pack N has `packs/pack_N.wgsl` (defines `fn pack_N(i: u32, uv: vec2<f32>) -> vec3<f32>` with a
//! switch on the pack-local index `i`) and `packs/pack_N.txt` (one scene name per line, in order).
//! Scene indices: 0..BASE are the core scenes, then pack a, pack b, ... in order.

use crate::recipe::BASE_SCENES;

const PACKS: &[(&str, &str, &str)] = &[
    (
        include_str!("packs/pack_a.wgsl"),
        include_str!("packs/pack_a.txt"),
        "pack_a",
    ),
    (
        include_str!("packs/pack_b.wgsl"),
        include_str!("packs/pack_b.txt"),
        "pack_b",
    ),
    (
        include_str!("packs/pack_c.wgsl"),
        include_str!("packs/pack_c.txt"),
        "pack_c",
    ),
    (
        include_str!("packs/pack_d.wgsl"),
        include_str!("packs/pack_d.txt"),
        "pack_d",
    ),
    (
        include_str!("packs/pack_e.wgsl"),
        include_str!("packs/pack_e.txt"),
        "pack_e",
    ),
];

fn pack_names(txt: &'static str) -> impl Iterator<Item = &'static str> {
    txt.lines().map(str::trim).filter(|l| !l.is_empty())
}

pub fn names() -> Vec<&'static str> {
    PACKS.iter().flat_map(|(_, t, _)| pack_names(t)).collect()
}

/// Full WGSL module: core scenes + all packs + the generated dispatcher.
pub fn shader_source() -> String {
    let mut src = String::from(include_str!("scenes.wgsl"));
    let mut dispatch = String::from("\nfn dispatch_packs(s: u32, uv: vec2<f32>) -> vec3<f32> {\n");
    let mut off = BASE_SCENES.len();
    for (wgsl, txt, f) in PACKS {
        src.push('\n');
        src.push_str(wgsl);
        let n = pack_names(txt).count();
        if n > 0 {
            dispatch.push_str(&format!(
                "    if (s >= {off}u && s < {}u) {{ return {f}(s - {off}u, uv); }}\n",
                off + n
            ));
        }
        off += n;
    }
    dispatch.push_str("    return aurora(uv);\n}\n");
    src.push_str(&dispatch);
    src
}
