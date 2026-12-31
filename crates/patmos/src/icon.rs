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
        // Painted with gradients, so the parts are told apart by their hue, not exact colours.
        let any = |test: fn(i16, i16, i16) -> bool| {
            icon.rgba
                .chunks(4)
                .any(|px| px[3] == 255 && test(px[0].into(), px[1].into(), px[2].into()))
        };
        assert!(any(|r, g, b| b > r + 80 && b > g), "blue sea");
        assert!(any(|r, g, b| g > r + 15 && g > b + 15), "green island");
        assert!(any(|r, g, b| r > 250 && g > 250 && b > 245), "white glare");
        assert_eq!(icon.rgba[3], 0, "rounded corner is transparent");
    }
}
