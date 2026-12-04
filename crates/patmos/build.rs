//! Embeds the Patmos icon and version info into the Windows executable.
//!
//! `winresource` is a Windows build-dependency, so this runs only when the host is Windows.
//! Version numbers come from the package (`CARGO_PKG_VERSION`).

fn main() {
    println!("cargo:rerun-if-changed=assets/icon/patmos.ico");
    #[cfg(windows)]
    embed_icon();
}

#[cfg(windows)]
fn embed_icon() {
    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/icon/patmos.ico")
        .set("ProductName", "Patmos")
        .set("FileDescription", "Patmos")
        .set("OriginalFilename", "patmos.exe");
    if let Err(err) = res.compile() {
        panic!("failed to embed the Windows icon and version info: {err}");
    }
}
