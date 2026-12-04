use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=MPV_DIR");

    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if os == "windows" {
        link_windows();
    } else {
        link_pkg_config();
    }
}

fn link_pkg_config() {
    if let Err(err) = pkg_config::probe_library("mpv") {
        fail(&format!("pkg-config could not find package `mpv`: {err}."));
    }
}

fn link_windows() {
    let Ok(dir) = std::env::var("MPV_DIR") else {
        fail("MPV_DIR is not set.");
    };
    let dir = PathBuf::from(&dir);
    let lib = dir.join("mpv.lib");
    let dll = dir.join("libmpv-2.dll");
    if !lib.is_file() || !dll.is_file() {
        fail(&format!(
            "MPV_DIR ({}) must contain mpv.lib and libmpv-2.dll.",
            dir.display()
        ));
    }
    println!("cargo:rustc-link-search=native={}", dir.display());
    println!("cargo:rustc-link-lib=mpv");
    println!("cargo:rerun-if-changed={}", lib.display());
    println!("cargo:rerun-if-changed={}", dll.display());
}

fn fail(detail: &str) -> ! {
    panic!(
        "libmpv is required to build patmos-video.\n\
         Linux: install libmpv-dev (pkg-config package `mpv`).\n\
         Windows: from a Visual Studio developer prompt, run scripts/fetch-mpv-windows.ps1 and set MPV_DIR to the folder it prints.\n\
         {detail}"
    );
}
