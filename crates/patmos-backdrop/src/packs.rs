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

/// The function of each base scene in scenes.wgsl, in the order of [`BASE_SCENES`].
const BASE_FNS: [&str; 20] = [
    "aurora",
    "clouds",
    "bokeh",
    "waves",
    "rays",
    "starfield",
    "horizon",
    "embers",
    "snowfall",
    "silk",
    "lava",
    "mesh",
    "caustics",
    "mandala",
    "leaks",
    "nebula",
    "contours",
    "constellation",
    "glass",
    "ripples",
];

/// A WGSL module that draws `scenes` and no other.
///
/// All the scenes in one shader take Mesa's Intel compiler most of a minute, because it inlines
/// every scene at both calls. The two or three scenes of one look take a fraction of a second.
pub fn shader_source(scenes: &[u32]) -> String {
    let mut src = String::from(include_str!("scenes.wgsl"));
    let mut cases = String::new();
    let mut first = BASE_SCENES.len();
    for scene in scenes {
        if let Some(name) = BASE_FNS.get(*scene as usize) {
            cases.push_str(&format!("        case {scene}u: {{ c = {name}(uv); }}\n"));
        }
    }
    for (wgsl, txt, name) in PACKS {
        let pack = first..first + pack_names(txt).count();
        first = pack.end;
        let mut used = false;
        for scene in scenes
            .iter()
            .filter(|scene| pack.contains(&(**scene as usize)))
        {
            let local = *scene as usize - pack.start;
            cases.push_str(&format!(
                "        case {scene}u: {{ c = {name}({local}u, uv); }}\n"
            ));
            used = true;
        }
        if used {
            src.push('\n');
            src.push_str(wgsl);
        }
    }
    src.push_str(&format!(
        "\nfn scene_color(sc: u32, uv: vec2<f32>) -> vec3<f32> {{\n    var c = vec3<f32>(0.0);\n    switch sc {{\n{cases}        default: {{ c = aurora(uv); }}\n    }}\n    return c;\n}}\n"
    ));
    src
}
