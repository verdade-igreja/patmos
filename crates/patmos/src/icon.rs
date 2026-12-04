//! The window icon. The same mark is embedded in the Windows executable and used by the installer.

use eframe::egui::IconData;

/// 128×128 RGBA from `assets/icon/patmos-128.png`, built by `scripts/make-icon.sh`.
///
/// 256² plus the X11 width and height words does not fit in one `ChangeProperty` request
/// (the 16-bit length, 262140 bytes). 128² does, and Windows still scales it for the title bar.
/// The `.ico` keeps 256 for Explorer.
pub(crate) fn window_icon() -> IconData {
    let image = image::load_from_memory(include_bytes!("../assets/icon/patmos-128.png"))
        .expect("assets/icon/patmos-128.png is a PNG")
        .into_rgba8();
    let (width, height) = image.dimensions();
    IconData {
        rgba: image.into_raw(),
        width,
        height,
    }
}

#[cfg(test)]
mod tests {
    use super::window_icon;

    #[test]
    fn window_icon_is_the_patmos_mark() {
        let icon = window_icon();
        assert_eq!((icon.width, icon.height), (128, 128));
        assert_eq!(icon.rgba.len(), 128 * 128 * 4);
        let ground = icon.rgba.chunks(4).any(|px| px[..3] == [0x0E, 0x10, 0x14]);
        let sun = icon.rgba.chunks(4).any(|px| px[..3] == [255, 255, 255]);
        let horizon = icon.rgba.chunks(4).any(|px| px[..3] == [0x4F, 0x8C, 0xFF]);
        assert!(ground, "operator background #0E1014");
        assert!(sun, "white half-sun");
        assert!(horizon, "accent horizon #4F8CFF");
    }
}
