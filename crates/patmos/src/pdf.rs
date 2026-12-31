//! A PDF as pictures, one per page, so it can be shown as a deck.
//!
//! Drawn with `hayro`, which is all Rust: nothing to install on any system. Runs on the import
//! thread.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};

use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::page::Page;
use hayro::hayro_syntax::{LoadPdfError, Pdf};
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::{PixmapSettings, RenderCache, RenderSettings, render};

/// A page fits inside this box, in pixels: a Full HD screen.
const PAGE_BOX: (f32, f32) = (1920.0, 1080.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PdfError {
    /// It opens only with a password.
    Password,
    /// Not a PDF that can be read, or a page that cannot be drawn.
    Broken,
    /// The pictures could not be written.
    Disk,
}

fn has_extension(path: &Path, extensions: &[&str]) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            extensions
                .iter()
                .any(|known| ext.eq_ignore_ascii_case(known))
        })
}

pub(crate) fn is_pdf(path: &Path) -> bool {
    has_extension(path, &["pdf"])
}

/// A presentation Patmos does not read: the operator exports it as a PDF.
pub(crate) fn is_presentation(path: &Path) -> bool {
    has_extension(path, &["ppt", "pptx", "pps", "ppsx", "odp", "key"])
}

/// Draws every page of `path` into `dir` as `<name> <number>.png`, in order. `before` hears each
/// page's number (from 1) and the count, and `false` stops there. `after` gets each picture.
pub(crate) fn draw(
    path: &Path,
    dir: &Path,
    mut before: impl FnMut(usize, usize) -> bool,
    mut after: impl FnMut(PathBuf),
) -> Result<(), PdfError> {
    let bytes = std::fs::read(path).map_err(|err| {
        log::warn!("pdf {}: {err}", path.display());
        PdfError::Broken
    })?;
    let pdf = catch_unwind(move || Pdf::new(bytes))
        .map_err(|_| PdfError::Broken)?
        .map_err(|err| {
            log::warn!("pdf {}: {err:?}", path.display());
            match err {
                LoadPdfError::Decryption(_) => PdfError::Password,
                LoadPdfError::Invalid => PdfError::Broken,
            }
        })?;
    let pages = pdf.pages();
    if pages.is_empty() {
        return Err(PdfError::Broken);
    }
    let name = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("PDF");
    let cache = RenderCache::new();
    for (index, page) in pages.iter().enumerate() {
        if !before(index + 1, pages.len()) {
            break;
        }
        let dest = dir.join(format!("{name} {:03}.png", index + 1));
        catch_unwind(AssertUnwindSafe(|| draw_page(page, &cache, &dest)))
            .map_err(|_| PdfError::Broken)??;
        after(dest);
    }
    Ok(())
}

fn draw_page<'a>(page: &'a Page<'a>, cache: &RenderCache<'a>, dest: &Path) -> Result<(), PdfError> {
    let (width, height) = page.render_dimensions();
    if !(width >= 1.0 && height >= 1.0) {
        return Err(PdfError::Broken);
    }
    let scale = (PAGE_BOX.0 / width).min(PAGE_BOX.1 / height);
    let pixels = render(
        page,
        cache,
        &InterpreterSettings::default(),
        &RenderSettings::default(),
        &PixmapSettings {
            x_scale: scale,
            y_scale: scale,
            bg_color: WHITE,
        },
    );
    image::save_buffer(
        dest,
        pixels.data_as_u8_slice(),
        u32::from(pixels.width()),
        u32::from(pixels.height()),
        image::ExtendedColorType::Rgba8,
    )
    .map_err(|err| {
        log::warn!("pdf page {}: {err}", dest.display());
        PdfError::Disk
    })
}

/// A PDF with one blank page of each size, in points, each with a mark of its own so that no two
/// pages are the same picture.
#[cfg(test)]
pub(crate) fn sample(pages: &[(u32, u32)]) -> Vec<u8> {
    write_sample(pages, false)
}

/// A PDF that opens only with a password.
#[cfg(test)]
pub(crate) fn sample_locked() -> Vec<u8> {
    write_sample(&[(100, 100)], true)
}

#[cfg(test)]
fn write_sample(pages: &[(u32, u32)], locked: bool) -> Vec<u8> {
    let kids: String = (0..pages.len())
        .map(|at| format!("{} 0 R ", 3 + at * 2))
        .collect();
    let mut objects = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        format!("<< /Type /Pages /Count {} /Kids [{kids}] >>", pages.len()),
    ];
    for (at, (width, height)) in pages.iter().enumerate() {
        objects.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {width} {height}] /Contents {} 0 R >>",
            4 + at * 2
        ));
        let mark = format!("0 0 0 rg 0 0 {} 10 re f", at + 1);
        objects.push(format!(
            "<< /Length {} >>\nstream\n{mark}\nendstream",
            mark.len()
        ));
    }
    let mut trailer = String::new();
    if locked {
        let zeros = "00".repeat(32);
        objects.push(format!(
            "<< /Filter /Standard /V 1 /R 2 /O <{zeros}> /U <{zeros}> /P -4 >>"
        ));
        trailer = format!("/Encrypt {} 0 R /ID [<{zeros}> <{zeros}>]", objects.len());
    }
    let mut out = b"%PDF-1.4\n".to_vec();
    let mut offsets = Vec::new();
    for (at, object) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend(format!("{} 0 obj\n{object}\nendobj\n", at + 1).bytes());
    }
    let table = out.len();
    out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).bytes());
    for offset in offsets {
        out.extend(format!("{offset:010} 00000 n \n").bytes());
    }
    out.extend(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R {trailer} >>\nstartxref\n{table}\n%%EOF",
            objects.len() + 1
        )
        .bytes(),
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sizes(bytes: Vec<u8>) -> Result<Vec<(u32, u32)>, PdfError> {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.pdf");
        std::fs::write(&path, bytes).unwrap();
        let mut made = Vec::new();
        draw(
            &path,
            dir.path(),
            |_, _| true,
            |page| {
                made.push(image::image_dimensions(page).unwrap());
            },
        )?;
        Ok(made)
    }

    #[test]
    fn each_page_fits_the_screen_in_its_own_shape() {
        assert_eq!(
            sizes(sample(&[(640, 480), (1280, 720), (500, 1000)])),
            Ok(vec![(1440, 1080), (1920, 1080), (540, 1080)])
        );
    }

    #[test]
    fn a_hundred_pages_are_a_hundred_pictures_and_cancel_stops_early() {
        let bytes = sample(&[(160, 90); 100]);
        assert_eq!(sizes(bytes.clone()).map(|made| made.len()), Ok(100));
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.pdf");
        std::fs::write(&path, bytes).unwrap();
        let mut made = 0;
        draw(
            &path,
            dir.path(),
            |at, total| at <= 3 && total == 100,
            |_| made += 1,
        )
        .unwrap();
        assert_eq!(made, 3);
    }

    #[test]
    fn a_password_and_a_broken_file_are_told_apart() {
        assert_eq!(sizes(sample_locked()), Err(PdfError::Password));
        assert_eq!(sizes(b"junk".to_vec()), Err(PdfError::Broken));
        assert!(is_presentation(Path::new("Culto.PPTX")));
        assert!(!is_presentation(Path::new("a.pdf")));
    }
}
