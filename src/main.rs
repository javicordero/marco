#![forbid(unsafe_code)]
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod camera;
mod load;
mod ocr;
mod settings;
mod settings_ui;
#[cfg(test)]
mod tests;
mod ui;
use camera::Camera;
use load::Failure;
use rune::{App, AppHandle, AppSpec, Tx};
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
    settings: Option<AppHandle<settings_ui::SettingsWindow>>,
    trace: Option<Instant>,
    generation: u64,
    ocr: Option<OcrPanel>,
    /// Whether an OCR job is currently outstanding on the worker.
    /// A reply with no job outstanding is stale and discarded.
    ocr_in_flight: bool,
    ocr_tx: Option<Sender<OcrJob>>,
    ocr_last: Option<(u64, ocr::Recognition)>,
}

struct OcrJob {
    rgba: Vec<u8>,
    width: u32,
    height: u32,
    generation: u64,
    handle: AppHandle<State>,
}

/// Persistent OCR worker: owns one Tesseract instance and a bounded
/// result cache for its whole lifetime. Exits when the sender in `State`
/// is dropped (application shutdown).
fn ocr_worker(rx: Receiver<OcrJob>) {
    let mut recognizer: Option<ocr::Recognizer> = None;
    let mut cache = ocr::ResultCache::new();
    while let Ok(job) = rx.recv() {
        let OcrJob {
            rgba,
            width,
            height,
            generation,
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
            let key = ocr::cache_key(&rgba, width, height);
            if let Some(text) = cache.get(&key) {
                return Ok(text);
            }
            if recognizer.is_none() {
                let dir = ocr::cache_dir().ok_or(ocr::OcrError::Data)?;
                recognizer = Some(ocr::Recognizer::new(&dir)?);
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
        }
        handle.update(move |s, _tx| s.finish_ocr(generation, result));
    }
}

#[derive(Default)]
struct OcrPanel {
    text: Option<ocr::Recognition>,
    selection: Option<(usize, usize)>,
    expanded: bool,
    transcript_range: Option<std::ops::Range<usize>>,
    menu: Option<rune::PointerPress>,
    copied_all: bool,
    reset_at: f64,
    running: bool,
    failure: Option<ocr::OcrError>,
    copied: bool,
    copy_failed: bool,
}

impl OcrPanel {
    fn has_selection(&self) -> bool {
        self.selection.is_some() || self.transcript_range.is_some()
    }

    fn selected_text(&self) -> Option<&str> {
        let doc = self.text.as_ref()?;
        if let Some(range) = &self.transcript_range {
            doc.text.get(range.clone())
        } else {
            self.selection.map(|pair| doc.selected(Some(pair)))
        }
    }

    fn clear_feedback(&mut self) {
        self.copied = false;
        self.copy_failed = false;
    }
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
                self.ocr_last = None;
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
        if self.ocr_in_flight {
            self.ocr = Some(OcrPanel {
                running: true,
                ..Default::default()
            });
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
                text: if text.text.is_empty() {
                    None
                } else {
                    Some(text)
                },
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
        self.ocr_in_flight = true;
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
                self.ocr_in_flight = false;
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
            handle,
        };
        if self.ocr_tx.as_ref().unwrap().send(job).is_err() {
            self.ocr_tx = None;
            self.ocr_in_flight = false;
            self.ocr = Some(OcrPanel {
                failure: Some(ocr::OcrError::Engine),
                ..Default::default()
            });
        }
    }
    fn finish_ocr(&mut self, generation: u64, result: Result<ocr::Recognition, ocr::OcrError>) {
        // Only the reply to the job currently outstanding applies.
        if !self.ocr_in_flight {
            return;
        }
        self.ocr_in_flight = false;
        // Discard results for a picture that is no longer shown, and
        // results whose panel was closed while the worker ran.
        if generation != self.generation {
            // The user requested text on the new image while the old job was finishing.
            if self.ocr.as_ref().is_some_and(|p| p.running) {
                self.start_ocr();
            }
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
            Ok(text) if !text.text.is_empty() => panel.text = Some(text),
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
    let spanish = settings::resolve_spanish(persisted.spanish, lang.starts_with("es"));
    let dark = settings::resolve_theme(persisted.theme, env_dark);
    let settings_title = if spanish {
        "Ajustes de Marco"
    } else {
        "Marco Settings"
    };
    let spec = AppSpec {
        min_size: Some((360., 240.)),
        on_key: Some(ui::key),
        poll: Some(ui::poll),
        ..AppSpec::new("Marco", (960., 640.), State::default, ui::view)
    };
    let _ = rune::set_app_icon(include_bytes!("../assets/icon.png").as_slice());
    let panel = App::new(spec)
        .args([])
        .app_id("io.github.javicordero.marco")
        .titlebar(rune_settings::integrated_titlebar(52.));
    let handle = panel.handle();
    let settings_spec = AppSpec::new(
        settings_title,
        rune_settings::WINDOW_SIZE,
        settings_ui::SettingsWindow::default,
        settings_ui::view,
    );
    if std::env::args_os()
        .nth(1)
        .is_some_and(|a| a == "--settings-snap")
    {
        App::new(settings_spec)
            .args(std::env::args().skip(2))
            .init(move || settings_ui::SettingsWindow::new(None, None, spanish, dark))
            .run();
        return;
    }
    let settings_app = App::new(settings_spec)
        .titlebar(rune_settings::integrated_titlebar(
            rune_settings::TITLEBAR_HEIGHT,
        ))
        .windowless();
    let settings_handle = settings_app.handle();
    let settings_main = handle.clone();
    let settings_dir = settings::config_dir();
    let settings_app = settings_app.init(move || {
        settings_ui::SettingsWindow::new(Some(settings_main), settings_dir, spanish, dark)
    });
    let panel_settings = settings_handle.clone();
    let mut panel = rune_updater::attach!(panel)
        .on_close(|_, tx| tx.quit())
        .init(move || {
            let mut state = State {
                handle: Some(handle),
                settings: Some(panel_settings),
                spanish,
                dark,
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
        panel = panel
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
    rune::run_windows_with(rune::RunOptions::default(), |_| {
        vec![
            rune::WindowSpec::from_app("main", panel).boxed(),
            rune::WindowSpec::from_app("settings", settings_app)
                .options(
                    rune::WindowOptions::default()
                        .visible(false)
                        .min_size((640., 480.)),
                )
                .boxed(),
        ]
    });
}
