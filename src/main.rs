#![forbid(unsafe_code)]
mod camera;
mod load;
#[cfg(test)]
mod tests;
mod ui;
use camera::Camera;
use load::Failure;
use rune::{App, AppHandle, AppSpec, Tx};
use std::{
    path::{Path, PathBuf},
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
        let dark = match std::env::var("MARCO_THEME").as_deref() {
            Ok("dark") => Some(true),
            Ok("light") => Some(false),
            _ => None,
        };
        let mut state = State {
            handle: Some(handle),
            spanish: lang.starts_with("es"),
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
