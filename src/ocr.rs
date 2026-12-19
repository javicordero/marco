//! Embedded OCR: Tesseract statically linked into the binary, Spanish and
//! English `tessdata_fast` data embedded (gzip-compressed) and extracted to
//! the user cache on first use. Nothing is installed on the system and
//! nothing is downloaded at runtime.

use crate::settings::OcrLangs;
use sha2::{Digest, Sha256};
use std::{
    collections::VecDeque,
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
};

const SPA_TRAINEDDATA_GZ: &[u8] = include_bytes!("../assets/tessdata/spa.traineddata.gz");
const ENG_TRAINEDDATA_GZ: &[u8] = include_bytes!("../assets/tessdata/eng.traineddata.gz");
// SHA-256 of the decompressed embedded files (tessdata_fast). Verified
// against the extracted data before use.
const SPA_SHA256: &str = "6f2e04d02774a18f01bed44b1111f2cd7f3ba7ac9dc4373cd3f898a40ea6b464";
const ENG_SHA256: &str = "7d4322bd2a7749724879683fc3912cb542f19906c83bcc1a52132556427170b2";
/// Tag identifying the recognition configuration in result-cache keys:
/// engine/language version plus the grayscale conversion. Bump it whenever
/// the configuration changes so stale in-memory results are never reused.
/// The selected languages are part of the tag, so switching them can never
/// serve a result produced with a different language set.
fn config_tag(langs: OcrLangs) -> Vec<u8> {
    format!(
        "marco-ocr-v1|{}|oem=default|psm=auto|gray=luma601",
        langs.code()
    )
    .into_bytes()
}
const CACHE_MAX_ENTRIES: usize = 4;
const CACHE_MAX_BYTES: usize = 1 << 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OcrError {
    /// Embedded data could not be extracted to the user cache, or its hash
    /// does not match the pinned value.
    Data,
    /// The OCR engine could not read the image (or was unavailable).
    Engine,
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn file_matches(path: &Path, expected: &str) -> bool {
    fs::read(path).is_ok_and(|bytes| sha256_hex(&bytes) == expected)
}

fn gunzip(bytes: &[u8]) -> Result<Vec<u8>, OcrError> {
    let mut out = Vec::new();
    flate2::read::GzDecoder::new(bytes)
        .read_to_end(&mut out)
        .map_err(|_| OcrError::Data)?;
    Ok(out)
}

/// Directory for extracted traineddata.
///
/// Windows: `%LOCALAPPDATA%\marco\tessdata`, falling back to
/// `%USERPROFILE%\AppData\Local\marco\tessdata`.
#[cfg(windows)]
pub fn cache_dir() -> Option<PathBuf> {
    if let Some(local) = std::env::var_os("LOCALAPPDATA")
        && !local.is_empty()
    {
        return Some(PathBuf::from(local).join("marco").join("tessdata"));
    }
    let profile = PathBuf::from(std::env::var_os("USERPROFILE")?);
    Some(
        profile
            .join("AppData")
            .join("Local")
            .join("marco")
            .join("tessdata"),
    )
}

/// Directory for extracted traineddata: `$XDG_CACHE_HOME/marco/tessdata`
/// or `~/.cache/marco/tessdata`.
#[cfg(not(windows))]
pub fn cache_dir() -> Option<PathBuf> {
    if let Some(cache) = std::env::var_os("XDG_CACHE_HOME")
        && !cache.is_empty()
    {
        let path = PathBuf::from(cache);
        if path.is_absolute() {
            return Some(path.join("marco").join("tessdata"));
        }
    }
    let home = PathBuf::from(std::env::var_os("HOME")?);
    Some(home.join(".cache").join("marco").join("tessdata"))
}

/// Write the embedded traineddata files into `dir` (creating it), replacing
/// any file whose hash differs from the pinned one. Returns `dir`.
/// Writes go to a temporary file in the same directory and are renamed into
/// place, so a partially written extract is never used. When the cached
/// files already match the pinned hashes the embedded copy is not even
/// decompressed.
pub fn ensure_tessdata(dir: &Path) -> Result<PathBuf, OcrError> {
    fs::create_dir_all(dir).map_err(|_| OcrError::Data)?;
    for (name, gz_bytes, expected) in [
        ("spa.traineddata", SPA_TRAINEDDATA_GZ, SPA_SHA256),
        ("eng.traineddata", ENG_TRAINEDDATA_GZ, ENG_SHA256),
    ] {
        let target = dir.join(name);
        if file_matches(&target, expected) {
            continue;
        }
        let bytes = gunzip(gz_bytes)?;
        if sha256_hex(&bytes) != expected {
            return Err(OcrError::Data);
        }
        let tmp = dir.join(format!(".{name}.tmp-{}", std::process::id()));
        let write = (|| -> std::io::Result<()> {
            let mut file = fs::File::create(&tmp)?;
            file.write_all(&bytes)?;
            file.sync_all()?;
            drop(file);
            if !file_matches(&tmp, expected) {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "tessdata hash mismatch",
                ));
            }
            // Windows may refuse to replace an existing (corrupt) extract.
            match fs::rename(&tmp, &target) {
                Ok(()) => Ok(()),
                Err(error) => {
                    let _ = fs::remove_file(&target);
                    fs::rename(&tmp, &target).map_err(|_| error)
                }
            }
        })();
        if write.is_err() {
            let _ = fs::remove_file(&tmp);
            return Err(OcrError::Data);
        }
    }
    Ok(dir.to_path_buf())
}

/// Convert packed RGBA8 to single-channel luma (BT.601). Alpha is ignored,
/// as it was when Tesseract converted the 32 bpp input internally.
pub fn to_gray(rgba: &[u8]) -> Vec<u8> {
    let mut gray = Vec::with_capacity(rgba.len() / 4);
    for px in rgba.as_chunks::<4>().0 {
        gray.push(((px[0] as u32 * 299 + px[1] as u32 * 587 + px[2] as u32 * 114) / 1000) as u8);
    }
    gray
}

/// Key for the in-memory result cache: SHA-256 over the configuration tag,
/// the dimensions and the full RGBA content. Orientation is already applied
/// to the pixels before this point, so it is covered by the content hash.
pub fn cache_key(rgba: &[u8], width: u32, height: u32, langs: OcrLangs) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(config_tag(langs));
    hasher.update(width.to_le_bytes());
    hasher.update(height.to_le_bytes());
    hasher.update(rgba);
    hasher.finalize().into()
}

/// Bounded in-memory cache of OCR results (LRU): at most a few entries and
/// at most 1 MiB of text, never whole images, never on disk.
pub struct ResultCache {
    entries: VecDeque<([u8; 32], String)>,
    bytes: usize,
}

impl ResultCache {
    pub fn new() -> Self {
        Self {
            entries: VecDeque::new(),
            bytes: 0,
        }
    }

    pub fn get(&mut self, key: &[u8; 32]) -> Option<String> {
        let pos = self.entries.iter().position(|(k, _)| k == key)?;
        let hit = self.entries.remove(pos)?;
        self.entries.push_back(hit.clone());
        Some(hit.1)
    }

    pub fn insert(&mut self, key: [u8; 32], text: String) {
        if text.len() > CACHE_MAX_BYTES {
            return;
        }
        if let Some(pos) = self.entries.iter().position(|(k, _)| *k == key)
            && let Some(old) = self.entries.remove(pos)
        {
            self.bytes -= old.1.len();
        }
        self.bytes += text.len();
        self.entries.push_back((key, text));
        while self.entries.len() > CACHE_MAX_ENTRIES || self.bytes > CACHE_MAX_BYTES {
            let Some(front) = self.entries.pop_front() else {
                break;
            };
            self.bytes -= front.1.len();
        }
    }
}

/// A Tesseract instance initialized once and reused across images. Creating
/// and initializing it (loading both languages) costs tens of milliseconds,
/// so per-call setup dominated small images; reuse keeps that cost one-off
/// per worker lifetime. The instance stays on its worker thread.
pub struct Recognizer {
    api: kreuzberg_tesseract::TesseractAPI,
}

impl Recognizer {
    /// Extract/verify the embedded data under `dir` and initialize the
    /// engine for `langs` (both embedded files are extracted either way,
    /// so switching the selection needs no further data preparation).
    pub fn new_with(dir: &Path, langs: OcrLangs) -> Result<Self, OcrError> {
        let datapath = ensure_tessdata(dir)?;
        let api = kreuzberg_tesseract::TesseractAPI::new();
        api.init(&datapath, langs.code())
            .map_err(|_| OcrError::Engine)?;
        Ok(Self { api })
    }

    /// Initialize for Spanish+English (the historical default).
    /// Test-only shortcut; the UI worker calls new_with with the
    /// persisted selection.
    #[cfg(test)]
    pub fn new(dir: &Path) -> Result<Self, OcrError> {
        Self::new_with(dir, OcrLangs::Both)
    }

    /// Recognize text in a single-channel luma image. Returns the
    /// recognized text (possibly empty).
    pub fn recognize_gray(&self, gray: &[u8], width: u32, height: u32) -> Result<String, OcrError> {
        let expected = (width as usize)
            .checked_mul(height as usize)
            .ok_or(OcrError::Engine)?;
        if width == 0 || height == 0 || gray.len() < expected {
            return Err(OcrError::Engine);
        }
        self.api
            .set_image(gray, width as i32, height as i32, 1, width as i32)
            .map_err(|_| OcrError::Engine)?;
        let text = self.api.get_utf8_text().map_err(|_| OcrError::Engine)?;
        Ok(text.trim_end().to_owned())
    }
}

#[cfg(test)]
#[test]
fn cache_key_depends_on_languages() {
    let rgba = vec![0u8; 4];
    assert_ne!(
        cache_key(&rgba, 1, 1, OcrLangs::Es),
        cache_key(&rgba, 1, 1, OcrLangs::En)
    );
    assert_ne!(
        cache_key(&rgba, 1, 1, OcrLangs::Both),
        cache_key(&rgba, 1, 1, OcrLangs::Es)
    );
    assert_eq!(
        cache_key(&rgba, 1, 1, OcrLangs::Es),
        cache_key(&rgba, 1, 1, OcrLangs::Es)
    );
}

#[cfg(test)]
fn rgba_len(width: u32, height: u32) -> Result<usize, OcrError> {
    (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(4))
        .ok_or(OcrError::Engine)
}

/// One-shot recognition (creates an engine per call). Used by tests; the
/// UI worker reuses a [`Recognizer`] instead.
#[cfg(test)]
pub fn recognize_in(rgba: &[u8], width: u32, height: u32, dir: &Path) -> Result<String, OcrError> {
    let expected = rgba_len(width, height)?;
    if width == 0 || height == 0 || rgba.len() < expected {
        return Err(OcrError::Engine);
    }
    let recognizer = Recognizer::new(dir)?;
    recognizer.recognize_gray(&to_gray(&rgba[..expected]), width, height)
}
