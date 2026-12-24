//! Source guards for the screens. The kit side lives in `patmos-kit`: the crate boundary keeps the
//! kit from naming the app, and its own tests keep colours inside `Theme::patmos`.

use std::path::Path;

fn collect_rust(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let entries = std::fs::read_dir(dir).expect("read dir");
    for entry in entries {
        let path = entry.expect("dir entry").path();
        if path.is_dir() {
            collect_rust(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

/// A view is a screen built from the kit; it does not reach back into the application type.
#[test]
fn views_do_not_name_the_app() {
    let view = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("app")
        .join("view");
    let app_type = concat!("Patmos", "App");
    let app_mod = concat!("crate", "::app");
    let mut files = Vec::new();
    collect_rust(&view, &mut files);
    assert!(
        files.len() >= 8,
        "expected the view sources, found {files:?}"
    );
    for path in files {
        let text = std::fs::read_to_string(&path).expect("read source");
        assert!(
            !text.contains(app_type) && !text.contains(app_mod),
            "{} names the app",
            path.display()
        );
    }
}

/// D10 guard rail: screens are built from `patmos-kit`, never from stock egui widgets or loose numbers.
/// `app/` outside the tests must not draw a stock button, modal, combo box or selectable label,
/// and a view must not pass a number literal to `px(..)`; name the size instead.
#[test]
fn app_sources_use_the_kit_not_stock_widgets() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("app");
    let mut files = Vec::new();
    collect_rust(&root, &mut files);
    assert!(
        files.len() >= 20,
        "expected the app sources, found {files:?}"
    );
    let banned = [
        concat!("egui::", "Button"),
        concat!("ui.", "button("),
        concat!("selectable", "_label"),
        concat!("Combo", "Box"),
        concat!("egui::", "Modal"),
        concat!("TextEdit", "::"),
        concat!("on_hover", "_text"),
    ];
    let mut found = Vec::new();
    for path in files {
        if path
            .file_name()
            .is_some_and(|name| name == "tests.rs" || name == "guards.rs")
        {
            continue;
        }
        // A Windows checkout has CRLF line ends.
        let source = std::fs::read_to_string(&path)
            .expect("read source")
            .replace("\r\n", "\n");
        // Test modules at the end of a file are not screens.
        let code = source
            .split("#[cfg(test)]\nmod tests")
            .next()
            .unwrap_or(&source);
        let in_view = path.components().any(|part| part.as_os_str() == "view");
        for (number, line) in code.lines().enumerate() {
            let text = line.trim_start();
            if text.starts_with("//") {
                continue;
            }
            for word in banned {
                if line.contains(word) {
                    found.push(format!("{}:{}: {word}", path.display(), number + 1));
                }
            }
            if in_view {
                let literal = line.match_indices("px(").any(|(at, _)| {
                    let before = line[..at].chars().next_back();
                    before.is_none_or(|c| !c.is_alphanumeric() && c != '_')
                        && line[at + 3..].starts_with(|c: char| c.is_ascii_digit())
                });
                if literal {
                    found.push(format!("{}:{}: px(<number>)", path.display(), number + 1));
                }
            }
        }
    }
    assert!(
        found.is_empty(),
        "stock widgets or loose numbers:\n{}",
        found.join("\n")
    );
}

/// Ticket 17 guard: a colour is written in `Theme::patmos` (patmos-kit) and nowhere else. App code
/// reads a slot (`ui.theme().surface.card`); the old colour consts and hex literals must not return.
#[test]
fn colours_are_read_from_the_theme_not_from_consts_or_literals() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    collect_rust(&src.join("app"), &mut files);
    assert!(files.len() >= 20, "expected the sources, found {files:?}");
    // The module paths and const names the palette used to be read from.
    let banned = [
        concat!("surface", "::"),
        concat!("tokens::", "text::"),
        concat!("kit::", "text::"),
        concat!("tokens::", "border::"),
        concat!("kit::", "border::"),
        concat!("kit::", "ACCENT"),
        concat!("tokens::", "ACCENT"),
        concat!("_", "FILL"),
        concat!("CHOICE", "_"),
        concat!("SAVE", "_"),
        concat!("DANGER", "_"),
        concat!("CLOSE", "_FILL"),
        concat!("CLOSE", "_TEXT"),
        concat!("BLACK", "_TEXT"),
        concat!("WARM", "_FILL"),
        concat!("DROP", "_TINT"),
        concat!("CHECK", "_EMPTY"),
        concat!("Color32::from_", ""),
    ];
    let mut found = Vec::new();
    for path in files {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        // Test modules may build a colour. The kit guards its own sources.
        if name == "tests.rs" || name == "guards.rs" {
            continue;
        }
        // A Windows checkout has CRLF line ends.
        let source = std::fs::read_to_string(&path)
            .expect("read source")
            .replace("\r\n", "\n");
        let code = source
            .split("#[cfg(test)]\nmod tests")
            .next()
            .unwrap_or(&source);
        for (number, line) in code.lines().enumerate() {
            if line.trim_start().starts_with("//") {
                continue;
            }
            for word in banned {
                if line.contains(word) {
                    found.push(format!("{}:{}: {word}", path.display(), number + 1));
                }
            }
        }
    }
    assert!(
        found.is_empty(),
        "colours written in app code:\n{}",
        found.join("\n")
    );
}

/// The design harness is a cargo feature. A normal build must not compile `app/design/`.
#[test]
fn design_sources_compile_only_with_the_feature() {
    let module = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("app")
        .join("mod.rs");
    let text = std::fs::read_to_string(module)
        .expect("read app/mod.rs")
        .replace("\r\n", "\n");
    assert!(
        text.contains("#[cfg(feature = \"design\")]\npub(crate) mod design;"),
        "app/design must be compiled only with the design feature"
    );
}

/// The projector's renderer finds a texture only when `video_texture::point_at` recorded it. One
/// given to egui's renderer directly shows in the operator window and is black on the projector.
#[test]
fn gpu_pictures_reach_egui_only_through_point_at() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    collect_rust(&src, &mut files);
    let users: Vec<_> = files
        .iter()
        .filter(|path| !path.ends_with("guards.rs"))
        .filter(|path| {
            std::fs::read_to_string(path)
                .expect("read source")
                .contains("update_egui_texture_from_wgpu_texture")
        })
        .filter_map(|path| path.file_name())
        .collect();
    assert_eq!(users, ["video_texture.rs"], "use video_texture::point_at");
}

/// Ticket 08: picture colours are classified on the thumbnail worker, from the pixels it
/// already decoded. The window thread only stores what `ThumbDone` brings.
#[test]
fn the_colour_classifier_runs_on_the_thumbnail_worker() {
    let media = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("media.rs");
    let worker = std::fs::read_to_string(&media).expect("read media.rs");
    let worker = worker
        .split("fn thumb_worker")
        .nth(1)
        .expect("thumb_worker")
        .split("#[cfg(test)]")
        .next()
        .expect("worker body");
    assert!(
        worker.contains("colours_of_rgba"),
        "thumb_worker classifies the decoded pixels"
    );
    let pump = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("app")
        .join("sidebar")
        .join("media.rs");
    let pump = std::fs::read_to_string(pump).expect("read sidebar/media.rs");
    let pump = pump
        .split("fn pump_thumbs")
        .nth(1)
        .expect("pump_thumbs")
        .split("pub(in crate::app) fn swatch_for")
        .next()
        .expect("pump body");
    assert!(
        !pump.contains("colours_of_rgba"),
        "pump_thumbs must not classify pixels on the window thread"
    );
    assert!(
        pump.contains("done.colours"),
        "pump_thumbs keeps the colours the worker sent"
    );
}
