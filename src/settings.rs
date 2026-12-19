//! Minimal persisted preferences for Marco.
//!
//! The suite keeps per-user configuration in the XDG config home
//! ($XDG_CONFIG_HOME/marco, ~/.config/marco; Windows %APPDATA%\marco),
//! like Cacharrito's config.toml and Capturador's settings. Marco only
//! has a few real options, so the file is a flat key = "value" subset
//! written without extra dependencies: unknown lines are ignored and a
//! missing or unreadable file yields defaults, which preserve the
//! historical behaviour (detected UI language, system theme,
//! Spanish+English OCR).

use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

/// Languages handed to the embedded Tesseract engine.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OcrLangs {
    Es,
    En,
    #[default]
    Both,
}

impl OcrLangs {
    /// Tesseract language string (spa, eng or spa+eng).
    pub fn code(self) -> &'static str {
        match self {
            Self::Es => "spa",
            Self::En => "eng",
            Self::Both => "spa+eng",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value {
            "es" => Some(Self::Es),
            "en" => Some(Self::En),
            "both" => Some(Self::Both),
            _ => None,
        }
    }

    fn word(self) -> &'static str {
        match self {
            Self::Es => "es",
            Self::En => "en",
            Self::Both => "both",
        }
    }
}

/// Theme choice persisted from the bar button: system, dark or light.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeChoice {
    System,
    Dark,
    Light,
}

impl ThemeChoice {
    pub fn from_dark(dark: Option<bool>) -> Self {
        match dark {
            None => Self::System,
            Some(true) => Self::Dark,
            Some(false) => Self::Light,
        }
    }

    pub fn to_dark(self) -> Option<bool> {
        match self {
            Self::System => None,
            Self::Dark => Some(true),
            Self::Light => Some(false),
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value {
            "system" => Some(Self::System),
            "dark" => Some(Self::Dark),
            "light" => Some(Self::Light),
            _ => None,
        }
    }

    fn word(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }
}

/// Persisted preferences, None = not set on disk (fall back to env/system).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settings {
    pub spanish: Option<bool>,
    pub theme: Option<ThemeChoice>,
    pub ocr_langs: OcrLangs,
}

/// UI language: persisted choice wins over environment detection.
pub fn resolve_spanish(file: Option<bool>, env_spanish: bool) -> bool {
    file.unwrap_or(env_spanish)
}

/// Theme: persisted choice wins over MARCO_THEME.
pub fn resolve_theme(file: Option<ThemeChoice>, env_dark: Option<bool>) -> Option<bool> {
    file.map_or(env_dark, ThemeChoice::to_dark)
}

fn unquote(value: &str) -> &str {
    let value = value.trim();
    value
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .unwrap_or(value)
}

/// Parse flat key = "value" lines; unknown/malformed input is ignored.
pub fn parse(text: &str) -> Settings {
    let mut settings = Settings::default();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = unquote(value);
        match key.trim() {
            "lang" => {
                settings.spanish = match value {
                    "es" => Some(true),
                    "en" => Some(false),
                    _ => settings.spanish,
                }
            }
            "theme" => {
                if let Some(theme) = ThemeChoice::parse(value) {
                    settings.theme = Some(theme);
                }
            }
            "ocr_langs" => {
                if let Some(langs) = OcrLangs::parse(value) {
                    settings.ocr_langs = langs;
                }
            }
            _ => {}
        }
    }
    settings
}

/// Serialize deterministically: explicit choices plus the OCR languages.
pub fn serialize(settings: &Settings) -> String {
    let mut out = String::from("# Marco settings\n");
    if let Some(spanish) = settings.spanish {
        out += &format!("lang = \"{}\"\n", if spanish { "es" } else { "en" });
    }
    if let Some(theme) = settings.theme {
        out += &format!("theme = \"{}\"\n", theme.word());
    }
    out += &format!("ocr_langs = \"{}\"\n", settings.ocr_langs.word());
    out
}

/// Configuration directory: $XDG_CONFIG_HOME/marco or ~/.config/marco;
/// Windows %APPDATA%\marco with a %USERPROFILE% fallback.
#[cfg(windows)]
pub fn config_dir() -> Option<PathBuf> {
    if let Some(appdata) = std::env::var_os("APPDATA")
        && !appdata.is_empty()
    {
        return Some(PathBuf::from(appdata).join("marco"));
    }
    let profile = PathBuf::from(std::env::var_os("USERPROFILE")?);
    Some(profile.join("AppData").join("Roaming").join("marco"))
}

#[cfg(not(windows))]
pub fn config_dir() -> Option<PathBuf> {
    if let Some(config) = std::env::var_os("XDG_CONFIG_HOME")
        && !config.is_empty()
    {
        let path = PathBuf::from(config);
        if path.is_absolute() {
            return Some(path.join("marco"));
        }
    }
    let home = PathBuf::from(std::env::var_os("HOME")?);
    Some(home.join(".config").join("marco"))
}

pub fn settings_path(dir: &Path) -> PathBuf {
    dir.join("settings.toml")
}

/// Load persisted settings from dir; any failure yields the defaults.
pub fn load_from(dir: &Path) -> Settings {
    fs::read_to_string(settings_path(dir)).map_or_else(|_| Settings::default(), |text| parse(&text))
}

/// Load persisted settings from the user configuration directory.
pub fn load() -> Settings {
    config_dir().map_or_else(Settings::default, |dir| load_from(&dir))
}

/// Save settings into dir atomically (temp file + rename, with the
/// Windows replace-refusal fallback used for the tessdata extract).
pub fn save_to(dir: &Path, settings: &Settings) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    let target = settings_path(dir);
    let tmp = dir.join(format!(".settings.toml.tmp-{}", std::process::id()));
    let write = (|| -> std::io::Result<()> {
        let mut file = fs::File::create(&tmp)?;
        file.write_all(serialize(settings).as_bytes())?;
        file.sync_all()?;
        drop(file);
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
    }
    write
}

/// Save settings to the user configuration directory (best effort).
pub fn save(settings: &Settings) {
    if let Some(dir) = config_dir() {
        let _ = save_to(&dir, settings);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_preserve_historical_behaviour() {
        let settings = Settings::default();
        assert_eq!(settings.spanish, None);
        assert_eq!(settings.theme, None);
        assert_eq!(settings.ocr_langs, OcrLangs::Both);
        assert_eq!(settings.ocr_langs.code(), "spa+eng");
        assert!(!resolve_spanish(None, false));
        assert!(resolve_spanish(None, true));
        assert_eq!(resolve_theme(None, None), None);
        assert_eq!(resolve_theme(None, Some(true)), Some(true));
    }

    #[test]
    fn file_wins_over_environment() {
        assert!(resolve_spanish(Some(true), false));
        assert!(!resolve_spanish(Some(false), true));
        assert_eq!(
            resolve_theme(Some(ThemeChoice::Dark), Some(false)),
            Some(true)
        );
        assert_eq!(resolve_theme(Some(ThemeChoice::System), Some(true)), None);
        assert_eq!(resolve_theme(Some(ThemeChoice::Light), None), Some(false));
    }

    #[test]
    fn roundtrip_and_unknown_lines() {
        let settings = Settings {
            spanish: Some(true),
            theme: Some(ThemeChoice::Dark),
            ocr_langs: OcrLangs::Es,
        };
        let text = serialize(&settings);
        assert!(text.contains("lang = \"es\""));
        assert!(text.contains("theme = \"dark\""));
        assert!(text.contains("ocr_langs = \"es\""));
        assert_eq!(parse(&text), settings);
        let messy = "future_key = \"x\"\nno equals here\nlang = \"xx\"\nocr_langs = en\n";
        let parsed = parse(messy);
        assert_eq!(parsed.spanish, None);
        assert_eq!(parsed.ocr_langs, OcrLangs::En);
        assert_eq!(parse("theme = light\n").theme, Some(ThemeChoice::Light));
        assert_eq!(parse("").ocr_langs, OcrLangs::Both);
    }

    #[test]
    fn ocr_lang_codes() {
        assert_eq!(OcrLangs::Es.code(), "spa");
        assert_eq!(OcrLangs::En.code(), "eng");
        assert_eq!(OcrLangs::Both.code(), "spa+eng");
    }

    #[test]
    fn save_and_load_roundtrip_in_temp_dir() {
        let dir = std::env::temp_dir().join(format!("marco-settings-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        assert_eq!(load_from(&dir), Settings::default());
        let settings = Settings {
            spanish: Some(false),
            theme: Some(ThemeChoice::Light),
            ocr_langs: OcrLangs::En,
        };
        save_to(&dir, &settings).unwrap();
        assert_eq!(load_from(&dir), settings);
        fs::remove_dir_all(dir).unwrap();
    }
}
