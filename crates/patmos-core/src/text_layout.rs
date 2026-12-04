//! Where a slide's text sits on an output of any resolution.
//!
//! [`text_layout`] is step 1's fixed look. A template uses [`text_box`], [`base_font_size`],
//! [`wrap_width`] and [`fit_font_size`]. [`Template::standard`] matches [`text_layout`] at the
//! checked resolutions whenever the text fits.

use crate::Template;

/// Font size, wrap width and centre for one output, in the same units as the size passed in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextLayout {
    pub font_size: f32,
    pub wrap_width: f32,
    pub centre: [f32; 2],
}

/// The text box on an output, in pixels from the top-left. `min` is the top-left corner and
/// `max` is the bottom-right, after the template's margins.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextBox {
    pub min: [f32; 2],
    pub max: [f32; 2],
}

/// The output minus the template's margins.
///
/// Each edge is `margin ×` that side of the output. The right and bottom edges are
/// `size − size × margin`, so equal opposite margins cancel and the box centre is the output
/// centre in `f32`.
pub fn text_box(output: [u32; 2], template: &Template) -> TextBox {
    let width = output[0] as f32;
    let height = output[1] as f32;
    let [left, top, right, bottom] = template.margins;
    TextBox {
        min: [width * left, height * top],
        max: [width - width * right, height - height * bottom],
    }
}

/// Font size before fitting: `size × min(height, width / 2)`.
///
/// Computed as `min(height, width / 2) ÷ (1 / size)`. For the built-in size `1/12` that is
/// `min(height / 12, width / 24)`, the same `f32` as [`text_layout`]. Multiplying by `size`
/// is one ulp off at 1280×720.
pub fn base_font_size(template: &Template, output: [u32; 2]) -> f32 {
    let width = output[0] as f32;
    let height = output[1] as f32;
    if !template.size.is_finite() || template.size <= 0.0 {
        return 0.0;
    }
    let scale = 1.0 / template.size;
    (height / scale).min(width / (scale * 2.0))
}

/// Where lines wrap, in pixels: `min(text box width, font_size × wrap_chars)`.
pub fn wrap_width(template: &Template, output: [u32; 2], font_size: f32) -> f32 {
    let bounds = text_box(output, template);
    let box_width = bounds.max[0] - bounds.min[0];
    box_width.min(font_size * template.wrap_chars)
}

/// Largest font size that fits `measure` into the text box, never above [`base_font_size`] and
/// never below 40% of it.
///
/// `measure(size)` is the laid-out block's `[width, height]` when the text is wrapped for that
/// font size. Short text that already fits keeps [`base_font_size`] exactly. Otherwise a binary
/// search of 12 iterations picks the largest size that fits. Text that still does not fit at
/// 40% is painted at that floor and overflows.
pub fn fit_font_size(
    template: &Template,
    output: [u32; 2],
    mut measure: impl FnMut(f32) -> [f32; 2],
) -> f32 {
    let base = base_font_size(template, output);
    if !base.is_finite() || base <= 0.0 {
        return 0.0;
    }
    let bounds = text_box(output, template);
    if fits(measure(base), bounds) {
        return base;
    }
    let mut low = base * 0.4;
    let mut high = base;
    for _ in 0..12 {
        let mid = (low + high) * 0.5;
        if fits(measure(mid), bounds) {
            low = mid;
        } else {
            high = mid;
        }
    }
    low
}

fn fits(measured: [f32; 2], bounds: TextBox) -> bool {
    let width = bounds.max[0] - bounds.min[0];
    let height = bounds.max[1] - bounds.min[1];
    measured[0].is_finite()
        && measured[1].is_finite()
        && measured[0] <= width
        && measured[1] <= height
}

/// Layout for an output of size `[width, height]`.
///
/// The font size is the smaller of height ÷ 12 and width ÷ 24. Lines wrap at the smaller of
/// 90% of the width and font size × 28. The text block is centred on `centre`.
pub fn text_layout(output: [u32; 2]) -> TextLayout {
    let width = output[0] as f32;
    let height = output[1] as f32;
    let font_size = (height / 12.0).min(width / 24.0);
    // 90% as width × 9 / 10, so the checked resolutions stay on exact floats.
    let wrap_width = (width * 9.0 / 10.0).min(font_size * 28.0);
    TextLayout {
        font_size,
        wrap_width,
        centre: [width / 2.0, height / 2.0],
    }
}

#[cfg(test)]
mod tests {
    use super::{Template, base_font_size, fit_font_size, text_box, text_layout, wrap_width};

    #[test]
    fn text_layout_of_1920x1080() {
        let layout = text_layout([1920, 1080]);
        assert_eq!(layout.font_size, 80.0);
        assert!(layout.font_size < 1080.0 / 12.0);
        assert_eq!(layout.wrap_width, 1_728.0);
        assert!(layout.wrap_width < layout.font_size * 28.0);
        assert_eq!(layout.centre, [960.0, 540.0]);
    }

    #[test]
    fn text_layout_of_5760x1200() {
        let layout = text_layout([5760, 1200]);
        assert_eq!(layout.font_size, 100.0);
        assert!(layout.font_size < 5760.0 / 24.0);
        assert_eq!(layout.wrap_width, 2_800.0);
        assert!(layout.wrap_width < 5760.0 * 9.0 / 10.0);
        assert_eq!(layout.centre, [2_880.0, 600.0]);
    }

    #[test]
    fn text_layout_of_1280x720() {
        let layout = text_layout([1280, 720]);
        assert_eq!(layout.font_size, 1280.0 / 24.0);
        assert!(layout.font_size < 720.0 / 12.0);
        assert_eq!(layout.wrap_width, 1_152.0);
        assert!(layout.wrap_width < layout.font_size * 28.0);
        assert_eq!(layout.centre, [640.0, 360.0]);
    }

    #[test]
    fn text_layout_of_a_portrait_1080x1920() {
        let layout = text_layout([1080, 1920]);
        assert_eq!(layout.font_size, 45.0);
        assert!(layout.font_size < 1920.0 / 12.0);
        assert_eq!(layout.wrap_width, 972.0);
        assert!(layout.wrap_width < layout.font_size * 28.0);
        assert_eq!(layout.centre, [540.0, 960.0]);
    }

    #[test]
    fn standard_matches_step_1_when_the_text_fits() {
        for output in [[1920, 1080], [5760, 1200], [1280, 720], [1080, 1920]] {
            let template = Template::standard();
            let old = text_layout(output);
            let mut calls = 0;
            let size = fit_font_size(&template, output, |_| {
                calls += 1;
                [0.0, 0.0]
            });
            assert_eq!(
                calls, 1,
                "{output:?} already fits, so the search does not run"
            );
            assert_eq!(size, old.font_size, "{output:?} font size");
            assert_eq!(
                wrap_width(&template, output, size),
                old.wrap_width,
                "{output:?} wrap width"
            );
            let bounds = text_box(output, &template);
            let centre = [
                (bounds.min[0] + bounds.max[0]) / 2.0,
                (bounds.min[1] + bounds.max[1]) / 2.0,
            ];
            assert_eq!(centre, old.centre, "{output:?} centre");
        }
    }

    #[test]
    fn short_text_keeps_the_base_size() {
        let template = Template::standard();
        let output = [1920, 1080];
        let mut seen = None;
        let size = fit_font_size(&template, output, |font_size| {
            seen = Some(font_size);
            let bounds = text_box(output, &template);
            [
                (bounds.max[0] - bounds.min[0]) * 0.5,
                (bounds.max[1] - bounds.min[1]) * 0.5,
            ]
        });
        let base = base_font_size(&template, output);
        assert_eq!(seen, Some(base));
        assert_eq!(size, base);
    }

    #[test]
    fn long_text_shrinks_above_the_floor() {
        let template = Template::standard();
        let output = [1920, 1080];
        let base = base_font_size(&template, output);
        let floor = base * 0.4;
        // Fits only at or below half the base size.
        let limit = base * 0.5;
        let mut calls = 0;
        let size = fit_font_size(&template, output, |font_size| {
            calls += 1;
            if font_size <= limit {
                [1.0, 1.0]
            } else {
                [1.0e6, 1.0e6]
            }
        });
        assert_eq!(
            calls, 13,
            "one probe of the base size, then 12 search steps"
        );
        assert!(size < base);
        assert!(size <= limit);
        assert!(size >= floor);
        assert!(limit - size < (base - floor) / 2048.0);
    }

    #[test]
    fn text_that_never_fits_stays_at_forty_percent() {
        for output in [[1920, 1080], [1280, 720]] {
            let template = Template::standard();
            let base = base_font_size(&template, output);
            let size = fit_font_size(&template, output, |_| [1.0e9, 1.0e9]);
            assert_eq!(size, base * 0.4, "{output:?}");
        }
    }

    #[test]
    fn text_box_is_the_output_minus_the_margins() {
        let mut template = Template::standard();
        template.margins = [0.0, 0.0, 0.0, 0.0];
        let full = text_box([1000, 500], &template);
        assert_eq!(full.min, [0.0, 0.0]);
        assert_eq!(full.max, [1000.0, 500.0]);

        template.margins = [0.1, 0.2, 0.25, 0.4];
        let bounds = text_box([1000, 800], &template);
        assert_eq!(bounds.min, [100.0, 160.0]);
        assert_eq!(bounds.max, [750.0, 480.0]);

        let standard = text_box([1920, 1080], &Template::standard());
        assert_eq!(standard.min, [96.0, 54.0]);
        assert_eq!(standard.max, [1_824.0, 1_026.0]);
    }

    #[test]
    fn base_font_size_scales_with_the_shorter_side() {
        let mut template = Template::standard();
        template.size = 0.25;
        // min(height, width / 2) = min(600, 400) = 400, divided by 1/0.25 = 4.
        assert_eq!(base_font_size(&template, [800, 600]), 100.0);
        template.size = 0.0;
        assert_eq!(base_font_size(&template, [800, 600]), 0.0);
    }
}
