use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits};
use rune::Pixels;
use std::{
    cmp::Ordering,
    fs,
    io::{self, BufReader, Read, Seek, SeekFrom},
    path::{Path, PathBuf},
};

pub const EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "webp"];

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
    if meta.len() > 256 << 20 {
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
    } else if format == ImageFormat::Jpeg {
        // Some decoders return a partial image when the final scan is missing.
        let mut tail = [0u8; 4096];
        let count = meta.len().min(tail.len() as u64) as usize;
        source.seek(SeekFrom::End(-(count as i64)))?;
        source.read_exact(&mut tail[..count])?;
        if !tail[..count].windows(2).any(|w| w == [0xff, 0xd9]) {
            return Err(Failure::Damaged);
        }
    } else if format != ImageFormat::WebP {
        return Err(Failure::Unsupported);
    }
    source.rewind()?;
    let mut reader = ImageReader::with_format(source, format);
    let mut limits = Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(256 << 20);
    reader.limits(limits);
    let mut decoder = reader.into_decoder()?;
    if decoder.total_bytes() > 256 << 20 {
        return Err(Failure::Large);
    }
    let orientation = decoder.orientation()?;
    let mut image = DynamicImage::from_decoder(decoder)?;
    image.apply_orientation(orientation);
    let rgba = image.into_rgba8();
    Ok(Pixels::from_rgba(
        rgba.width(),
        rgba.height(),
        rgba.into_raw(),
    ))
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
