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

pub fn decode(path: &Path) -> Result<Pixels, Failure> {
    let meta = fs::metadata(path)?;
    if !meta.is_file() {
        return Err(Failure::Unsupported);
    }
    if meta.len() > MAX_BYTES {
        return Err(Failure::Large);
    }
    let mut source = BufReader::new(fs::File::open(path)?);
    let mut header = [0; 12];
    let len = source.read(&mut header)?;
    let format = image::guess_format(&header[..len]).map_err(|_| Failure::Unsupported)?;
    // The pixel decoder may stop before IEND. Reject incomplete captures too.
    if format == ImageFormat::Png {
        if meta.len() < 45 {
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
        let mut bytes = Vec::with_capacity(meta.len() as usize);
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
fn rgb_png(source: &mut BufReader<fs::File>) -> Result<Option<Pixels>, Failure> {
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
    let compare = |a: &Path, b: &Path| {
        fn name(p: &Path) -> &[u8] {
            p.file_name().unwrap_or_default().as_encoded_bytes()
        }
        let order = natural(name(a), name(b)).then(a.file_name().cmp(&b.file_name()));
        if forward { order } else { order.reverse() }
    };
    let mut best: Option<PathBuf> = None;
    for entry in fs::read_dir(path.parent().ok_or(Failure::Missing)?)? {
        let file = entry?.path();
        if file
            .extension()
            .is_some_and(|ext| EXTENSIONS.iter().any(|e| ext.eq_ignore_ascii_case(e)))
            && compare(path, &file).is_lt()
            && best.as_ref().is_none_or(|b| compare(&file, b).is_lt())
            && file.is_file()
        {
            best = Some(file);
        }
    }
    best.ok_or(Failure::End)
}
