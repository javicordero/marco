use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits};
use rune::Pixels;
use std::{
    cmp::Ordering,
    fs,
    io::{self, BufReader, Read, Seek, SeekFrom},
    path::{Path, PathBuf},
};

const MAX_BYTES: u64 = 256 << 20;
const MAX_SIDE: u32 = 8192;

pub const EXTENSIONS: &[&str] = &[
    "png", "jpg", "jpeg", "webp", "jfif", "jpe", "apng", "bmp", "gif", "ico", "tiff", "tif", "pbm",
    "pgm", "ppm", "pnm", "pam",
];

#[derive(Debug, PartialEq)]
pub enum Failure {
    Permission,
    Missing,
    Unsupported,
    Damaged,
    Large,
    Read,
    End,
    Dialog,
}

impl From<io::Error> for Failure {
    fn from(e: io::Error) -> Self {
        match e.kind() {
            io::ErrorKind::PermissionDenied => Self::Permission,
            io::ErrorKind::NotFound => Self::Missing,
            io::ErrorKind::UnexpectedEof => Self::Damaged,
            _ => Self::Read,
        }
    }
}
impl From<image::ImageError> for Failure {
    fn from(e: image::ImageError) -> Self {
        match e {
            image::ImageError::Limits(_) => Self::Large,
            image::ImageError::IoError(e) => e.into(),
            _ => Self::Damaged,
        }
    }
}

#[derive(PartialEq)]
struct Version {
    len: u64,
    modified: (i64, i64),
    // Device/inode/change-time have no portable Windows equivalent; on
    // Windows the frame-reuse check rests on length and modification time.
    #[cfg(unix)]
    identity: (u64, u64, (i64, i64)),
}

fn stamp(at: Option<std::time::SystemTime>) -> (i64, i64) {
    match at.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()) {
        Some(d) => (d.as_secs() as i64, d.subsec_nanos() as i64),
        None => (i64::MIN, 0),
    }
}

impl From<&fs::Metadata> for Version {
    fn from(m: &fs::Metadata) -> Self {
        Self {
            len: m.len(),
            modified: stamp(m.modified().ok()),
            #[cfg(unix)]
            identity: {
                use std::os::unix::fs::MetadataExt;
                (m.dev(), m.ino(), (m.ctime(), m.ctime_nsec()))
            },
        }
    }
}

pub struct Frame {
    pub pixels: Pixels,
    version: Option<Version>,
}

impl Frame {
    pub fn reusable(&self) -> bool {
        self.version.is_some()
    }

    #[cfg(test)]
    pub fn mock(pixels: Pixels) -> Self {
        Self {
            pixels,
            version: None,
        }
    }
}

#[cfg(test)]
pub fn decode(path: &Path) -> Result<Pixels, Failure> {
    read(path, None).map(|frame| frame.pixels)
}

pub fn read(path: &Path, previous: Option<Frame>) -> Result<Frame, Failure> {
    // Reject special files before opening (a FIFO can block). Check permissions
    // and identity on the actual descriptor even when the path looks unchanged.
    if !fs::metadata(path)?.is_file() {
        return Err(Failure::Unsupported);
    }
    let file = fs::File::open(path)?;
    let meta = file.metadata()?;
    if !meta.is_file() {
        return Err(Failure::Unsupported);
    }
    if meta.len() > MAX_BYTES {
        return Err(Failure::Large);
    }
    let stamp = Version::from(&meta);
    if let Some(frame) = previous
        && frame.version.as_ref() == Some(&stamp)
    {
        return Ok(frame);
    }
    // A miss releases the old frame before allocating the next image.
    let pixels = decode_file(&file, meta.len())?;
    let (w, h) = pixels.size();
    let version = (u64::from(w) * u64::from(h) * 4 <= 32 << 20
        && file
            .metadata()
            .is_ok_and(|after| Version::from(&after) == stamp))
    .then_some(stamp);
    Ok(Frame { pixels, version })
}

fn decode_file(file: &fs::File, len_bytes: u64) -> Result<Pixels, Failure> {
    let mut source = BufReader::new(file);
    let mut header = [0; 12];
    let len = source.read(&mut header)?;
    let format = image::guess_format(&header[..len]).map_err(|_| Failure::Unsupported)?;
    // The pixel decoder may stop before IEND. Reject incomplete captures too.
    if format == ImageFormat::Png {
        if len_bytes < 45 {
            return Err(Failure::Damaged);
        }
        source.seek(SeekFrom::End(-12))?;
        source.read_exact(&mut header)?;
        if header != *b"\0\0\0\0IEND\xaeB`\x82" {
            return Err(Failure::Damaged);
        }
        if let Some(pixels) = rgb_png(&mut source)? {
            return Ok(pixels);
        }
    } else if format == ImageFormat::Jpeg {
        source.rewind()?;
        let mut bytes = Vec::with_capacity(len_bytes as usize);
        source.take(MAX_BYTES + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_BYTES {
            return Err(Failure::Large);
        }
        return jpeg(&bytes);
    } else if !matches!(
        format,
        ImageFormat::WebP
            | ImageFormat::Gif
            | ImageFormat::Bmp
            | ImageFormat::Tiff
            | ImageFormat::Ico
            | ImageFormat::Pnm
    ) {
        return Err(Failure::Unsupported);
    }
    source.rewind()?;
    decode_image(source, format)
}

// Expand RGB a row at a time instead of retaining a second full-size image.
fn rgb_png(source: &mut BufReader<&fs::File>) -> Result<Option<Pixels>, Failure> {
    source.rewind()?;
    let mut header = [0; 29];
    source.read_exact(&mut header)?;
    // IHDR: 8-bit RGB, non-interlaced. Leave other layouts to image.
    if header[24..] != [8, 2, 0, 0, 0] {
        return Ok(None);
    }
    source.rewind()?;
    let mut decoder = png::Decoder::new_with_limits(
        source,
        png::Limits {
            bytes: MAX_BYTES as usize,
        },
    );
    let info = decoder.read_header_info().map_err(|_| Failure::Damaged)?;
    if info.width > MAX_SIDE || info.height > MAX_SIDE {
        return Err(Failure::Large);
    }
    let mut reader = decoder.read_info().map_err(|_| Failure::Damaged)?;
    let info = reader.info();
    if info.trns.is_some() || info.exif_metadata.is_some() || info.animation_control.is_some() {
        return Ok(None);
    }
    let (width, height) = (info.width, info.height);
    let mut rgba = vec![0; width as usize * height as usize * 4];
    for line in rgba.chunks_exact_mut(width as usize * 4) {
        let row = reader
            .next_row()
            .map_err(|_| Failure::Damaged)?
            .ok_or(Failure::Damaged)?;
        for (pixel, rgb) in line
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(row.data().as_chunks::<3>().0)
        {
            *pixel = [rgb[0], rgb[1], rgb[2], 255];
        }
    }
    reader.finish().map_err(|_| Failure::Damaged)?;
    Ok(Some(Pixels::from_rgba(width, height, rgba)))
}

// Ask image's JPEG backend for the final texture format directly. This avoids
// keeping an RGB frame alive alongside the RGBA frame (144 MB for 48 MP).
pub(super) fn jpeg(bytes: &[u8]) -> Result<Pixels, Failure> {
    use image::metadata::Orientation;
    use zune_jpeg::{
        JpegDecoder,
        zune_core::{bytestream::ZCursor, colorspace::ColorSpace, options::DecoderOptions},
    };

    // Some decoders accept an incomplete final scan.
    if !bytes[bytes.len().saturating_sub(4096)..]
        .windows(2)
        .any(|w| w == [0xff, 0xd9])
    {
        return Err(Failure::Damaged);
    }
    let options = DecoderOptions::default()
        .set_strict_mode(false)
        .set_max_width(MAX_SIDE as usize)
        .set_max_height(MAX_SIDE as usize)
        .jpeg_set_out_colorspace(ColorSpace::RGBA);
    let mut decoder = JpegDecoder::new_with_options(ZCursor::new(bytes), options);
    // Keep image's handling of unusual color spaces and dimension-limit errors.
    if decoder.decode_headers().is_err()
        || !matches!(
            decoder.input_colorspace(),
            Some(ColorSpace::YCbCr | ColorSpace::Luma)
        )
    {
        return decode_image(io::Cursor::new(bytes), ImageFormat::Jpeg);
    }
    let (width, height) = decoder.dimensions().ok_or(Failure::Damaged)?;
    let orientation = decoder
        .exif()
        .and_then(|exif| Orientation::from_exif_chunk(exif))
        .unwrap_or(Orientation::NoTransforms);
    let data = decoder.decode().map_err(|_| Failure::Damaged)?;
    let rgba =
        image::RgbaImage::from_raw(width as u32, height as u32, data).ok_or(Failure::Damaged)?;
    Ok(oriented_pixels(DynamicImage::ImageRgba8(rgba), orientation))
}

fn decode_image(source: impl io::BufRead + Seek, format: ImageFormat) -> Result<Pixels, Failure> {
    let mut reader = ImageReader::with_format(source, format);
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    limits.max_alloc = Some(MAX_BYTES);
    reader.limits(limits);
    let mut decoder = reader.into_decoder()?;
    if decoder.total_bytes() > MAX_BYTES {
        return Err(Failure::Large);
    }
    let orientation = decoder.orientation()?;
    Ok(oriented_pixels(
        DynamicImage::from_decoder(decoder)?,
        orientation,
    ))
}

fn oriented_pixels(mut image: DynamicImage, orientation: image::metadata::Orientation) -> Pixels {
    image.apply_orientation(orientation);
    let rgba = image.into_rgba8();
    Pixels::from_rgba(rgba.width(), rgba.height(), rgba.into_raw())
}

// Compare digit runs without parsing an unbounded number into an integer.
fn natural(mut a: &[u8], mut b: &[u8]) -> Ordering {
    while let (Some(x), Some(y)) = (a.first(), b.first()) {
        if x.is_ascii_digit() && y.is_ascii_digit() {
            let run = |s: &[u8]| s.iter().take_while(|c| c.is_ascii_digit()).count();
            let (left, right) = (run(a), run(b));
            let (x, y) = (&a[..left], &b[..right]);
            let (x, y) = (
                &x[x.iter().take_while(|&&n| n == b'0').count()..],
                &y[y.iter().take_while(|&&n| n == b'0').count()..],
            );
            let order = x.len().cmp(&y.len()).then(x.cmp(y));
            if order != Ordering::Equal {
                return order;
            }
            a = &a[left..];
            b = &b[right..];
        } else {
            let order = x.to_ascii_lowercase().cmp(&y.to_ascii_lowercase());
            if order != Ordering::Equal {
                return order;
            }
            a = &a[1..];
            b = &b[1..];
        }
    }
    a.len().cmp(&b.len())
}

pub fn neighbor(path: &Path, forward: bool) -> Result<PathBuf, Failure> {
    let parent = path.parent().ok_or(Failure::Missing)?;
    let current = path.file_name().ok_or(Failure::Missing)?.as_encoded_bytes();
    let compare = |a: &[u8], b: &[u8]| {
        let order = natural(a, b).then_with(|| a.cmp(b));
        if forward { order } else { order.reverse() }
    };
    let mut best: Option<std::ffi::OsString> = None;
    for entry in fs::read_dir(parent)? {
        let entry = entry?;
        let name = entry.file_name();
        let bytes = name.as_encoded_bytes();
        // Reject out-of-range names before parsing extensions or building paths.
        if compare(current, bytes).is_lt()
            && best
                .as_ref()
                .is_none_or(|b| compare(bytes, b.as_encoded_bytes()).is_lt())
            && Path::new(&name)
                .extension()
                .is_some_and(|ext| EXTENSIONS.iter().any(|e| ext.eq_ignore_ascii_case(e)))
            && entry.path().is_file()
        {
            best = Some(name);
        }
    }
    best.map(|name| parent.join(name)).ok_or(Failure::End)
}
