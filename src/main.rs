#![forbid(unsafe_code)]
mod camera;
mod load;
mod ocr;
mod settings;
#[cfg(test)]
mod tests;
mod ui;
use camera::Camera;
use load::Failure;
use rune::{App, AppHandle, AppSpec, Tx};
use settings::{OcrLangs, Settings, ThemeChoice};
use std::{
    path::{Path, PathBuf},
    sync::mpsc::{Receiver, Sender, channel},
    time::Instant,
};

#[derive(Default)]
struct State {
    handle: Option<AppHandle<Self>>,
    picture: Option<(PathBuf, load::Frame)>,
    previous: Option<load::Frame>,
    cursor: Option<PathBuf>,
    camera: Camera,
    busy: bool,
    pending: Option<Request>,
    failure: Option<Failure>,
    dark: Option<bool>,
    spanish: bool,
    trace: Option<Instant>,
    generation: u64,
    ocr: Option<OcrPanel>,
    /// Languages of the job currently outstanding on the worker.
    /// Replies that do not match are stale (the selection changed, or
    /// the job was abandoned) and are discarded without effects.
    ocr_in_flight: Option<OcrLangs>,
    ocr_langs: OcrLangs,
    settings_open: bool,
    ocr_tx: Option<Sender<OcrJob>>,
    ocr_last: Option<(u64, String)>,
}

struct OcrJob {
    rgba: Vec<u8>,
    width: u32,
    height: u32,
    generation: u64,
    langs: OcrLangs,
    handle: AppHandle<State>,
}

/// Persistent OCR worker: owns one Tesseract instance and a bounded
/// result cache for its whole lifetime. Exits when the sender in `State`
/// is dropped (application shutdown).
fn ocr_worker(rx: Receiver<OcrJob>) {
    let mut recognizer: Option<ocr::Recognizer> = None;
    let mut current: Option<OcrLangs> = None;
    let mut cache = ocr::ResultCache::new();
    while let Ok(job) = rx.recv() {
        let OcrJob {
            rgba,
            width,
            height,
            generation,
            langs,
            handle,
        } = job;
        let mut poisoned = false;
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let expected = (width as usize)
                .checked_mul(height as usize)
                .and_then(|n| n.checked_mul(4));
            match expected {
                Some(expected) if width > 0 && height > 0 && rgba.len() >= expected => {}
                _ => return Err(ocr::OcrError::Engine),
            }
            let key = ocr::cache_key(&rgba, width, height, langs);
            if let Some(text) = cache.get(&key) {
                return Ok(text);
            }
            if recognizer.is_none() || current != Some(langs) {
                let dir = ocr::cache_dir().ok_or(ocr::OcrError::Data)?;
                recognizer = Some(ocr::Recognizer::new_with(&dir, langs)?);
                current = Some(langs);
            }
            let gray = ocr::to_gray(&rgba);
            let text = recognizer
                .as_ref()
                .expect("recognizer just initialized")
                .recognize_gray(&gray, width, height)?;
            cache.insert(key, text.clone());
            Ok(text)
        }))
        .unwrap_or_else(|_| {
            poisoned = true;
            Err(ocr::OcrError::Engine)
        });
        if poisoned {
            // Drop a possibly inconsistent engine; the next job recreates it.
            recognizer = None;
            current = None;
        }
        handle.update(move |s, _tx| s.finish_ocr(generation, langs, result));
    }
}

#[derive(Default)]
struct OcrPanel {
    text: Option<String>,
    running: bool,
    failure: Option<ocr::OcrError>,
    copied: bool,
    copy_failed: bool,
}

struct Request {
    path: PathBuf,
    step: Option<bool>,
}

fn name(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .replace(char::is_control, " ")
}

impl State {
    fn snapshot_settings(&self) -> Settings {
        Settings {
            spanish: Some(self.spanish),
            theme: Some(ThemeChoice::from_dark(self.dark)),
            ocr_langs: self.ocr_langs,
        }
    }
    fn save_settings(&self) {
        settings::save(&self.snapshot_settings());
    }
    fn open(&mut self, path: PathBuf) {
        let path = std::path::absolute(&path).unwrap_or(path);
        self.cursor = Some(path.clone());
        self.request(Request { path, step: None });
    }
    fn navigate(&mut self, forward: bool) {
        if let Some(path) = self.cursor.clone() {
            self.request(Request {
                path,
                step: Some(forward),
            })
        }
    }
    fn request(&mut self, request: Request) {
        self.failure = None;
        if self.busy || self.handle.is_none() {
            self.pending = Some(request);
            return;
        }
        self.busy = true;
        let handle = self.handle.clone().unwrap();
        let previous = self.previous.take().filter(|_| request.step.is_some());
        let launch = std::thread::Builder::new()
            .name("marco-loader".into())
            .spawn(move || {
                let mut path = request.path;
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    if let Some(forward) = request.step {
                        path = load::neighbor(&path, forward)?
                    }
                    load::read(&path, previous)
                }))
                .unwrap_or(Err(Failure::Damaged));
                handle.update(move |s, tx| s.finish(path, result, tx));
            });
        if launch.is_err() {
            self.busy = false;
            self.failure = Some(Failure::Read)
        }
    }
    fn finish(&mut self, path: PathBuf, result: Result<load::Frame, Failure>, tx: &mut Tx) {
        self.busy = false;
        // Only one decoder at a time. Never commit a superseded result, even an error.
        if let Some(next) = self.pending.take() {
            drop(result);
            self.request(next);
            return;
        }
        self.failure = None;
        self.cursor = Some(path.clone());
        match result {
            Ok(frame) => {
                self.generation = self.generation.wrapping_add(1);
                self.ocr = None;
                tx.set_title(format!("{} — Marco", name(&path)));
                self.previous = self
                    .picture
                    .replace((path, frame))
                    .map(|(_, old)| old)
                    .filter(load::Frame::reusable);
                self.camera = Camera::default();
                if let Some(start) = self.trace {
                    eprintln!("ready_us={}", start.elapsed().as_micros());
                    tx.after_presented(move |_: &mut State, outcome, _| {
                        if let Some(at) = outcome.presented_at() {
                            eprintln!("image_us={}", at.duration_since(start).as_micros())
                        }
                    });
                }
            }
            Err(error) => {
                if self.picture.is_none() {
                    tx.set_title(format!("{} — Marco", name(&path)))
                }
                if self.trace.is_some() {
                    eprintln!("error={error:?}")
                }
                self.failure = Some(error);
            }
        }
    }
    fn start_ocr(&mut self) {
        if self.ocr_in_flight.is_some() {
            return;
        }
        let Some(frame) = self.picture.as_ref().map(|(_, f)| f) else {
            return;
        };
        let (width, height) = frame.pixels.size();
        if width == 0 || height == 0 {
            self.ocr = Some(OcrPanel {
                failure: Some(ocr::OcrError::Engine),
                ..Default::default()
            });
            return;
        }
        // Same picture as the last completed run: reopen its result
        // instantly, without cloning pixels or waking the worker.
        if let Some((_generation, text)) =
            self.ocr_last.clone().filter(|(g, _)| *g == self.generation)
        {
            self.ocr = Some(OcrPanel {
                text: if text.is_empty() { None } else { Some(text) },
                ..Default::default()
            });
            return;
        }
        let Some(handle) = self.handle.clone() else {
            self.ocr = Some(OcrPanel {
                failure: Some(ocr::OcrError::Engine),
                ..Default::default()
            });
            return;
        };
        let rgba = frame.pixels.rgba();
        let langs = self.ocr_langs;
        self.ocr_in_flight = Some(langs);
        self.ocr = Some(OcrPanel {
            running: true,
            ..Default::default()
        });
        let generation = self.generation;
        if self.ocr_tx.is_none() {
            let (tx, rx) = channel();
            let spawned = std::thread::Builder::new()
                .name("marco-ocr".into())
                .spawn(move || ocr_worker(rx));
            if spawned.is_err() {
                self.ocr_in_flight = None;
                self.ocr = Some(OcrPanel {
                    failure: Some(ocr::OcrError::Engine),
                    ..Default::default()
                });
                return;
            }
            self.ocr_tx = Some(tx);
        }
        let job = OcrJob {
            rgba,
            width,
            height,
            generation,
            langs,
            handle,
        };
        if self.ocr_tx.as_ref().unwrap().send(job).is_err() {
            self.ocr_tx = None;
            self.ocr_in_flight = None;
            self.ocr = Some(OcrPanel {
                failure: Some(ocr::OcrError::Engine),
                ..Default::default()
            });
        }
    }
    fn finish_ocr(
        &mut self,
        generation: u64,
        langs: OcrLangs,
        result: Result<String, ocr::OcrError>,
    ) {
        // Only the reply to the job currently outstanding applies; a
        // reply for languages abandoned while running is dropped whole.
        if self.ocr_in_flight != Some(langs) {
            return;
        }
        self.ocr_in_flight = None;
        // Discard results for a picture that is no longer shown, for a
        // language selection changed meanwhile, and results whose
        // panel was closed while the worker ran.
        if generation != self.generation || langs != self.ocr_langs {
            return;
        }
        // Cache by generation even if the panel was closed meanwhile;
        // reopening it for this same picture is then instant.
        if let Ok(text) = &result {
            self.ocr_last = Some((generation, text.clone()));
        }
        let Some(panel) = self.ocr.as_mut().filter(|p| p.running) else {
            return;
        };
        panel.running = false;
        match result {
            Ok(text) if !text.is_empty() => panel.text = Some(text),
            Ok(_) => panel.text = None,
            Err(error) => panel.failure = Some(error),
        }
    }
}

fn main() {
    if rune_updater::entry("marco", env!("CARGO_PKG_VERSION")) {
        return;
    }
    let start = Instant::now();
    let mut args = std::env::args_os().skip(1);
    let path = match args.next() {
        Some(a) if a == "--" => args.next(),
        Some(a) if a == "--version" => {
            println!("Marco {}", env!("CARGO_PKG_VERSION"));
            return;
        }
        a => a,
    };
    let trace = std::env::var_os("MARCO_TRACE").map(|_| start);
    let spec = AppSpec {
        min_size: Some((360., 240.)),
        on_key: Some(ui::key),
        ..AppSpec::new("Marco", (960., 640.), State::default, ui::view)
    };
    let app = App::new(spec)
        .args([])
        .app_id("io.github.javicordero.marco");
    let handle = app.handle();
    let mut app = app.init(move || {
        let lang = ["MARCO_LANG", "LC_ALL", "LC_MESSAGES", "LANG"]
            .into_iter()
            .find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty()))
            .unwrap_or_default();
        let env_dark = match std::env::var("MARCO_THEME").as_deref() {
            Ok("dark") => Some(true),
            Ok("light") => Some(false),
            _ => None,
        };
        let persisted = settings::load();
        let mut state = State {
            handle: Some(handle),
            spanish: settings::resolve_spanish(persisted.spanish, lang.starts_with("es")),
            dark: settings::resolve_theme(persisted.theme, env_dark),
            ocr_langs: persisted.ocr_langs,
            trace,
            ..Default::default()
        };
        if let Some(path) = path {
            state.open(path.into())
        }
        state
    });
    if trace.is_some() {
        let mut first = true;
        app = app
            .on_frame_presented(move |f| {
                if first && let Some(at) = f.presented_at() {
                    eprintln!("first_us={}", at.duration_since(start).as_micros());
                    first = false;
                }
            })
            .on_frame_drawn(move |rt| {
                eprintln!(
                    "draw_us={} image={:?}",
                    start.elapsed().as_micros(),
                    rt.state.picture.as_ref().map(|(_, p)| p.pixels.size())
                )
            });
    }
    rune_updater::attach!(app).run();
}
