//! How one picture meets a frame, how its thumbnail is sized, and which files are selected.
//!
//! The operator word is encaixe. The stored values are [`Encaixe::as_str`].

/// How a picture meets the output frame. A media file has one for its uses alone and as a
/// background; an image of a deck has its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Encaixe {
    /// Crop until the picture covers the frame.
    Fill,
    /// The whole picture, in its own shape, with black in the spare space.
    #[default]
    Fit,
    /// Stretch the picture to the frame.
    Stretch,
    /// One picture pixel on one output pixel, centred.
    Original,
}

impl Encaixe {
    /// The value stored on the media row.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Fill => "fill",
            Self::Fit => "fit",
            Self::Stretch => "stretch",
            Self::Original => "original",
        }
    }

    /// One of the four stored values. Anything else is rejected.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "fill" => Some(Self::Fill),
            "fit" => Some(Self::Fit),
            "stretch" => Some(Self::Stretch),
            "original" => Some(Self::Original),
            _ => None,
        }
    }

    /// A missing or unknown stored value is [`Encaixe::Fit`].
    pub fn from_stored(value: &str) -> Self {
        Self::parse(value).unwrap_or(Self::Fit)
    }
}

/// A rectangle in the frame's pixel space. The origin is the frame's top left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PxRect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// The part of the texture that is drawn, in 0..1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UvRect {
    pub min_x: f32,
    pub min_y: f32,
    pub max_x: f32,
    pub max_y: f32,
}

impl UvRect {
    pub const FULL: Self = Self {
        min_x: 0.0,
        min_y: 0.0,
        max_x: 1.0,
        max_y: 1.0,
    };
}

/// Where the picture is drawn, and which part of its texture that is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    pub destination: PxRect,
    pub uv: UvRect,
}

/// Place `image_px` in a frame of `frame_px` (width, height) by `mode`.
///
/// The destination is in output pixels, origin at the frame's top left. A zero width or
/// height, of the picture or the frame, paints nothing.
pub fn place(image_px: [u32; 2], frame_px: [u32; 2], mode: Encaixe) -> Option<Placement> {
    let image_w = image_px[0] as f32;
    let image_h = image_px[1] as f32;
    let frame_w = frame_px[0] as f32;
    let frame_h = frame_px[1] as f32;
    if image_w <= 0.0 || image_h <= 0.0 || frame_w <= 0.0 || frame_h <= 0.0 {
        return None;
    }
    let frame = PxRect {
        x: 0.0,
        y: 0.0,
        w: frame_w,
        h: frame_h,
    };
    Some(match mode {
        Encaixe::Fill => Placement {
            destination: frame,
            uv: cover_uv(image_w, image_h, frame_w, frame_h),
        },
        Encaixe::Fit => Placement {
            destination: fit_dest(image_w, image_h, frame_w, frame_h),
            uv: UvRect::FULL,
        },
        Encaixe::Stretch => Placement {
            destination: frame,
            uv: UvRect::FULL,
        },
        Encaixe::Original => original(image_w, image_h, frame_w, frame_h)?,
    })
}

fn cover_uv(image_w: f32, image_h: f32, frame_w: f32, frame_h: f32) -> UvRect {
    let image_aspect = image_w / image_h;
    let frame_aspect = frame_w / frame_h;
    if image_aspect > frame_aspect {
        let visible = frame_aspect / image_aspect;
        let margin = (1.0 - visible) * 0.5;
        UvRect {
            min_x: margin,
            min_y: 0.0,
            max_x: 1.0 - margin,
            max_y: 1.0,
        }
    } else {
        let visible = image_aspect / frame_aspect;
        let margin = (1.0 - visible) * 0.5;
        UvRect {
            min_x: 0.0,
            min_y: margin,
            max_x: 1.0,
            max_y: 1.0 - margin,
        }
    }
}

fn fit_dest(image_w: f32, image_h: f32, frame_w: f32, frame_h: f32) -> PxRect {
    let scale = (frame_w / image_w).min(frame_h / image_h);
    let w = image_w * scale;
    let h = image_h * scale;
    PxRect {
        x: (frame_w - w) * 0.5,
        y: (frame_h - h) * 0.5,
        w,
        h,
    }
}

fn original(image_w: f32, image_h: f32, frame_w: f32, frame_h: f32) -> Option<Placement> {
    let x = (frame_w - image_w) * 0.5;
    let y = (frame_h - image_h) * 0.5;
    let left = x.max(0.0);
    let top = y.max(0.0);
    let right = (x + image_w).min(frame_w);
    let bottom = (y + image_h).min(frame_h);
    let w = right - left;
    let h = bottom - top;
    if w <= 0.0 || h <= 0.0 {
        return None;
    }
    Some(Placement {
        destination: PxRect {
            x: left,
            y: top,
            w,
            h,
        },
        uv: UvRect {
            min_x: (left - x) / image_w,
            min_y: (top - y) / image_h,
            max_x: (right - x) / image_w,
            max_y: (bottom - y) / image_h,
        },
    })
}

/// Thumbnail size at a shared `row_height`. Width is `row_height × aspect`, until it would
/// pass `max_width`: then the width is `max_width` and the height is `max_width ÷ aspect`.
/// A picture with no stored size uses 16:9.
pub fn thumbnail_size(row_height: f32, image_px: Option<[u32; 2]>, max_width: f32) -> (f32, f32) {
    let aspect = match image_px {
        Some([width, height]) if width > 0 && height > 0 => width as f32 / height as f32,
        _ => 16.0 / 9.0,
    };
    if row_height <= 0.0 || max_width <= 0.0 || !aspect.is_finite() || aspect <= 0.0 {
        return (0.0, 0.0);
    }
    let width = row_height * aspect;
    if width <= max_width {
        (width, row_height)
    } else {
        (max_width, max_width / aspect)
    }
}

/// The files selected in one list, and the last clicked file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pick<T> {
    pub ids: Vec<T>,
    pub anchor: Option<T>,
}

impl<T> Default for Pick<T> {
    fn default() -> Self {
        Self {
            ids: Vec::new(),
            anchor: None,
        }
    }
}

/// One gesture on a file in list order. [`Gesture::All`] is Ctrl+A.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture<T> {
    Click(T),
    /// Ctrl or Cmd+click.
    Toggle(T),
    /// Shift+click, from the anchor through this file.
    Range(T),
    All,
    /// Right-click.
    Right(T),
}

/// The selection after `gesture` on `list`. Ids stay in list order.
pub fn pick<T: Copy + Eq>(list: &[T], current: &Pick<T>, gesture: Gesture<T>) -> Pick<T> {
    match gesture {
        Gesture::Click(id) => replace(list, current, id),
        Gesture::Toggle(id) => toggle(list, current, id),
        Gesture::Range(id) => range(list, current, id),
        Gesture::All => Pick {
            ids: list.to_vec(),
            anchor: current.anchor,
        },
        Gesture::Right(id) => {
            if current.ids.contains(&id) {
                current.clone()
            } else {
                replace(list, current, id)
            }
        }
    }
}

fn replace<T: Copy + Eq>(list: &[T], current: &Pick<T>, id: T) -> Pick<T> {
    if !list.contains(&id) {
        return current.clone();
    }
    Pick {
        ids: vec![id],
        anchor: Some(id),
    }
}

fn toggle<T: Copy + Eq>(list: &[T], current: &Pick<T>, id: T) -> Pick<T> {
    if !list.contains(&id) {
        return current.clone();
    }
    let mut ids: Vec<T> = list
        .iter()
        .copied()
        .filter(|candidate| current.ids.contains(candidate) && *candidate != id)
        .collect();
    if !current.ids.contains(&id) {
        ids = list
            .iter()
            .copied()
            .filter(|candidate| current.ids.contains(candidate) || *candidate == id)
            .collect();
    }
    Pick {
        ids,
        anchor: Some(id),
    }
}

fn range<T: Copy + Eq>(list: &[T], current: &Pick<T>, id: T) -> Pick<T> {
    let Some(anchor) = current.anchor else {
        return replace(list, current, id);
    };
    let Some(from) = list.iter().position(|candidate| *candidate == anchor) else {
        return replace(list, current, id);
    };
    let Some(to) = list.iter().position(|candidate| *candidate == id) else {
        return current.clone();
    };
    let (lo, hi) = if from <= to { (from, to) } else { (to, from) };
    Pick {
        ids: list[lo..=hi].to_vec(),
        anchor: Some(anchor),
    }
}

#[cfg(test)]
mod tests {
    use super::{Encaixe, Gesture, Pick, pick, place, thumbnail_size};

    fn near(got: f32, want: f32) {
        assert!((got - want).abs() < 0.01, "{got} != {want}");
    }

    const FRAME: [u32; 2] = [1600, 900];
    const WIDE: [u32; 2] = [3200, 900];
    const TALL: [u32; 2] = [900, 3200];

    #[test]
    fn a_wide_picture_and_a_tall_picture_meet_a_16_9_frame_in_each_mode() {
        let wide_fill = place(WIDE, FRAME, Encaixe::Fill).unwrap();
        near(wide_fill.destination.w, 1600.0);
        near(wide_fill.destination.h, 900.0);
        near(wide_fill.uv.min_x, 0.25);
        near(wide_fill.uv.max_x, 0.75);
        near(wide_fill.uv.min_y, 0.0);
        near(wide_fill.uv.max_y, 1.0);

        let wide_fit = place(WIDE, FRAME, Encaixe::Fit).unwrap();
        near(wide_fit.destination.w, 1600.0);
        near(wide_fit.destination.h, 450.0);
        near(wide_fit.destination.x, 0.0);
        near(wide_fit.destination.y, 225.0);
        near(wide_fit.uv.min_x, 0.0);
        near(wide_fit.uv.max_x, 1.0);
        near(wide_fit.uv.min_y, 0.0);
        near(wide_fit.uv.max_y, 1.0);

        let wide_stretch = place(WIDE, FRAME, Encaixe::Stretch).unwrap();
        near(wide_stretch.destination.w, 1600.0);
        near(wide_stretch.destination.h, 900.0);
        near(wide_stretch.uv.min_x, 0.0);
        near(wide_stretch.uv.max_y, 1.0);

        let tall_fill = place(TALL, FRAME, Encaixe::Fill).unwrap();
        near(tall_fill.destination.w, 1600.0);
        near(tall_fill.destination.h, 900.0);
        // (9/32) / (16/9) = 81/512 of the texture is visible, centred.
        near(tall_fill.uv.min_x, 0.0);
        near(tall_fill.uv.max_x, 1.0);
        near(tall_fill.uv.min_y, (1.0 - 81.0 / 512.0) * 0.5);
        near(tall_fill.uv.max_y, 1.0 - (1.0 - 81.0 / 512.0) * 0.5);

        let tall_fit = place(TALL, FRAME, Encaixe::Fit).unwrap();
        near(tall_fit.destination.w, 253.125);
        near(tall_fit.destination.h, 900.0);
        near(tall_fit.destination.x, 673.4375);
        near(tall_fit.destination.y, 0.0);
        near(tall_fit.uv.min_x, 0.0);
        near(tall_fit.uv.max_x, 1.0);

        let tall_stretch = place(TALL, FRAME, Encaixe::Stretch).unwrap();
        near(tall_stretch.destination.w, 1600.0);
        near(tall_stretch.destination.h, 900.0);
        near(tall_stretch.uv.min_x, 0.0);
        near(tall_stretch.uv.max_y, 1.0);

        let wide_original = place(WIDE, FRAME, Encaixe::Original).unwrap();
        near(wide_original.destination.x, 0.0);
        near(wide_original.destination.y, 0.0);
        near(wide_original.destination.w, 1600.0);
        near(wide_original.destination.h, 900.0);
        near(wide_original.uv.min_x, 0.25);
        near(wide_original.uv.max_x, 0.75);

        let tall_original = place(TALL, FRAME, Encaixe::Original).unwrap();
        near(tall_original.destination.x, 350.0);
        near(tall_original.destination.y, 0.0);
        near(tall_original.destination.w, 900.0);
        near(tall_original.destination.h, 900.0);
        near(tall_original.uv.min_x, 0.0);
        near(tall_original.uv.max_x, 1.0);
        near(tall_original.uv.min_y, 1150.0 / 3200.0);
        near(tall_original.uv.max_y, 2050.0 / 3200.0);
    }

    #[test]
    fn original_on_a_known_pixel_frame_keeps_one_pixel_and_the_preview_fraction() {
        let placed = place([100, 40], [1920, 1080], Encaixe::Original).unwrap();
        near(placed.destination.w, 100.0);
        near(placed.destination.h, 40.0);
        near(placed.destination.x, 910.0);
        near(placed.destination.y, 520.0);
        near(placed.uv.min_x, 0.0);
        near(placed.uv.max_x, 1.0);
        near(placed.uv.min_y, 0.0);
        near(placed.uv.max_y, 1.0);
        // The preview maps this destination onto its frame, so the width fraction is the same.
        near(placed.destination.w / 1920.0, 100.0 / 1920.0);
    }

    #[test]
    fn a_zero_side_paints_nothing() {
        assert!(place([0, 10], FRAME, Encaixe::Fit).is_none());
        assert!(place([10, 0], FRAME, Encaixe::Fill).is_none());
        assert!(place(WIDE, [0, 900], Encaixe::Stretch).is_none());
        assert!(place(WIDE, [1600, 0], Encaixe::Original).is_none());
    }

    #[test]
    fn an_unknown_encaixe_is_fit_and_cannot_be_parsed() {
        assert_eq!(Encaixe::from_stored("fit"), Encaixe::Fit);
        assert_eq!(Encaixe::from_stored(""), Encaixe::Fit);
        assert_eq!(Encaixe::from_stored("cover"), Encaixe::Fit);
        assert_eq!(Encaixe::parse("stretch"), Some(Encaixe::Stretch));
        assert_eq!(Encaixe::parse("cover"), None);
        assert_eq!(Encaixe::Fill.as_str(), "fill");
        assert_eq!(Encaixe::Original.as_str(), "original");
    }

    #[test]
    fn thumbnail_size_follows_the_picture_at_a_shared_row_height() {
        let row = 36.0;
        let max = row * 2.0;
        let (portrait_w, portrait_h) = thumbnail_size(row, Some([9, 16]), max);
        let (slide_w, slide_h) = thumbnail_size(row, Some([1920, 1080]), max);
        near(portrait_h, row);
        assert!(portrait_w < slide_w);
        near(slide_w, 64.0);
        near(slide_h, row);
        let (wide_w, wide_h) = thumbnail_size(row, Some([300, 100]), max);
        near(wide_w, max);
        near(wide_h, 24.0);
        assert!(wide_h < row);
        let (missing_w, missing_h) = thumbnail_size(row, None, max);
        near(missing_w, 64.0);
        near(missing_h, row);
    }

    #[test]
    fn selection_follows_click_toggle_range_all_and_right_click() {
        let list = [1, 2, 3, 4, 5];
        let none = Pick::default();
        let clicked = pick(&list, &none, Gesture::Click(2));
        assert_eq!(clicked.ids, vec![2]);
        assert_eq!(clicked.anchor, Some(2));

        let added = pick(&list, &clicked, Gesture::Toggle(4));
        assert_eq!(added.ids, vec![2, 4]);
        assert_eq!(added.anchor, Some(4));
        let removed = pick(&list, &added, Gesture::Toggle(2));
        assert_eq!(removed.ids, vec![4]);
        assert_eq!(removed.anchor, Some(2));

        let ranged = pick(&list, &clicked, Gesture::Range(5));
        assert_eq!(ranged.ids, vec![2, 3, 4, 5]);
        assert_eq!(ranged.anchor, Some(2));
        let backward = pick(&list, &ranged, Gesture::Range(1));
        assert_eq!(backward.ids, vec![1, 2]);

        let all = pick(&list, &clicked, Gesture::All);
        assert_eq!(all.ids, vec![1, 2, 3, 4, 5]);

        let inside = pick(&list, &added, Gesture::Right(4));
        assert_eq!(inside, added);
        let outside = pick(&list, &added, Gesture::Right(1));
        assert_eq!(outside.ids, vec![1]);
        assert_eq!(outside.anchor, Some(1));
    }
}
