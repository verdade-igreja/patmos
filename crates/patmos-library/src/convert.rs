//! Photos and videos as people send them, made into what Patmos shows.
//!
//! An iPhone's HEIC becomes a JPEG, a BMP or a still GIF becomes a PNG, and a JPEG that is stored
//! sideways is turned upright. A moving GIF is a video. A converted file is a new one in the media
//! folder; the file it came from stays where it was.

use std::io::{BufReader, Cursor};
use std::path::{Path, PathBuf};

use image::{AnimationDecoder, DynamicImage, ImageDecoder};

use crate::LibraryError;

/// JPEG quality of a converted photo: no visible loss on a projector.
const JPEG_QUALITY: u8 = 92;

/// What the library stores for a file.
pub(crate) struct Incoming {
    /// The file to hash and store.
    pub path: PathBuf,
    /// The name it is stored and shown under.
    pub name: String,
    pub video: bool,
    /// Holds a converted file until it is stored; dropping removes what is left of it.
    _made: Option<tempfile::TempPath>,
}

impl Incoming {
    fn as_it_is(source: &Path, name: String, video: bool) -> Self {
        Self {
            path: source.to_path_buf(),
            name,
            video,
            _made: None,
        }
    }
}

/// Reads `source`, named `name`, and converts it when its type asks for that. `dir` is the media
/// folder. Decodes whole pictures, so this belongs on a worker.
pub(crate) fn prepare(source: &Path, name: String, dir: &Path) -> Result<Incoming, LibraryError> {
    let ext = Path::new(&name)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    match ext.as_str() {
        "png" | "webp" => Ok(Incoming::as_it_is(source, name, false)),
        "jpg" | "jpeg" => upright(source, name, dir),
        "mp4" | "mov" | "mkv" | "webm" | "m4v" | "avi" => {
            Ok(Incoming::as_it_is(source, name, true))
        }
        "heic" | "heif" => {
            let picture = decode_heic(source)?;
            made(picture, &name, "jpg", dir)
        }
        "bmp" => made(decode(source)?, &name, "png", dir),
        "gif" => {
            if moves(source)? {
                Ok(Incoming::as_it_is(source, name, true))
            } else {
                made(decode(source)?, &name, "png", dir)
            }
        }
        _ => Err(LibraryError::UnsupportedMedia),
    }
}

fn broken(err: impl std::error::Error + Send + Sync + 'static) -> LibraryError {
    LibraryError::Io(std::io::Error::new(std::io::ErrorKind::InvalidData, err))
}

fn reader(source: &Path) -> Result<image::ImageReader<BufReader<std::fs::File>>, LibraryError> {
    image::ImageReader::open(source)
        .map_err(LibraryError::Io)?
        .with_guessed_format()
        .map_err(LibraryError::Io)
}

fn decode(source: &Path) -> Result<DynamicImage, LibraryError> {
    reader(source)?.decode().map_err(broken)
}

/// The decoder is young and reads files from outside: a panic in it is a damaged file, not the
/// end of the import.
fn decode_heic(source: &Path) -> Result<DynamicImage, LibraryError> {
    let bytes = std::fs::read(source).map_err(LibraryError::Io)?;
    let damaged = || {
        LibraryError::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "the HEIC file could not be decoded",
        ))
    };
    let decoded = std::panic::catch_unwind(|| heif_oxide::decode_bytes(&bytes))
        .map_err(|_| damaged())?
        .map_err(broken)?;
    let rgba = decoded.to_rgba8();
    image::RgbaImage::from_raw(decoded.width, decoded.height, rgba)
        .map(DynamicImage::ImageRgba8)
        .ok_or_else(damaged)
}

/// A JPEG whose camera wrote "show me turned" is rewritten turned; any other stays as it is.
fn upright(source: &Path, name: String, dir: &Path) -> Result<Incoming, LibraryError> {
    // A file that is not really a JPEG is left to the step that reads its size.
    let Ok(mut decoder) = reader(source)?.into_decoder() else {
        return Ok(Incoming::as_it_is(source, name, false));
    };
    let turn = decoder
        .orientation()
        .unwrap_or(image::metadata::Orientation::NoTransforms);
    if turn == image::metadata::Orientation::NoTransforms {
        return Ok(Incoming::as_it_is(source, name, false));
    }
    let mut picture = DynamicImage::from_decoder(decoder).map_err(broken)?;
    picture.apply_orientation(turn);
    made(picture, &name, "jpg", dir)
}

/// Whether a GIF has a second frame.
fn moves(source: &Path) -> Result<bool, LibraryError> {
    let file = BufReader::new(std::fs::File::open(source).map_err(LibraryError::Io)?);
    let gif = image::codecs::gif::GifDecoder::new(file).map_err(broken)?;
    Ok(gif.into_frames().take(2).count() > 1)
}

/// Writes `picture` as `<stem>.<ext>`, to be stored under that name.
fn made(
    picture: DynamicImage,
    name: &str,
    ext: &str,
    dir: &Path,
) -> Result<Incoming, LibraryError> {
    let mut bytes = Cursor::new(Vec::new());
    if ext == "jpg" {
        let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, JPEG_QUALITY);
        DynamicImage::ImageRgb8(picture.to_rgb8())
            .write_with_encoder(encoder)
            .map_err(broken)?;
    } else {
        picture
            .write_to(&mut bytes, image::ImageFormat::Png)
            .map_err(broken)?;
    }
    std::fs::create_dir_all(dir).map_err(LibraryError::Io)?;
    let file = tempfile::Builder::new()
        .suffix(&format!(".{ext}"))
        .tempfile_in(dir)
        .map_err(LibraryError::Io)?;
    std::fs::write(file.path(), bytes.get_ref()).map_err(LibraryError::Io)?;
    let stem = Path::new(name)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("foto");
    let made = file.into_temp_path();
    Ok(Incoming {
        path: made.to_path_buf(),
        name: format!("{stem}.{ext}"),
        video: false,
        _made: Some(made),
    })
}
