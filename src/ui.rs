pub(crate) mod icons;
use crate::{Camera, Failure, State, camera::Viewport, load, name};
use icons::*;
use rune::{Color, Cx, El, FileDialogOptions, Key, KeyEvent, Phase, Tx, col, el, icon, row, text};
use rune_settings::{Look, Tone};

#[derive(Clone, Copy)]
enum Action {
    Open,
    Previous,
    Next,
    Fit,
    Actual,
    Full,
    Settings,
    Ocr,
    OcrCopy,
    CopyAll,
    Transcript,
    DismissMenu,
    OcrClose,
}

const TOOLBAR_HEIGHT: f32 = 52.;
/// 30 point buttons with 8 points of air above and below. The status line uses the same
/// height so the picture does not move when the text bar opens.
const FOOTER_HEIGHT: f32 = 46.;

impl State {
    fn tr(&self, es: &'static str, en: &'static str) -> &'static str {
        if self.spanish { es } else { en }
    }
    fn act(&mut self, a: Action, tx: &mut Tx) {
        if let Some(p) = &mut self.ocr
            && p.menu.take().is_some()
        {
            tx.instant();
        }
        match a {
            Action::Open => {
                let mut options = FileDialogOptions::new()
                    .filter(self.tr("Imágenes", "Images"), load::EXTENSIONS);
                options.title = self.tr("Abrir imagen", "Open image").into();
                let focus = tx.focused().map(str::to_owned);
                let ring = tx.focus_visible();
                tx.open_file(options, move |s: &mut State, result, tx| {
                    if let Some(key) = focus {
                        tx.focus(key, ring)
                    }
                    match result {
                        Ok(Some(path)) => s.open(path),
                        Ok(None) => (),
                        Err(_) => s.failure = Some(Failure::Dialog),
                    }
                });
            }
            Action::Previous => self.navigate(false),
            Action::Next => self.navigate(true),
            Action::Fit => self.camera = Camera::default(),
            Action::Actual => {
                self.camera = Camera {
                    zoom: Some(1.),
                    offset: [0.; 2],
                }
            }
            Action::Ocr if self.ocr.is_some() => self.ocr = None,
            Action::Ocr => self.start_ocr(),
            Action::OcrClose => self.ocr = None,
            Action::DismissMenu => (),
            Action::Transcript => {
                if let Some(p) = &mut self.ocr {
                    p.expanded = !p.expanded;
                    p.transcript_range = None;
                    p.clear_feedback();
                    tx.clear_text_selection();
                }
            }
            Action::OcrCopy | Action::CopyAll => {
                let Some(panel) = self.ocr.as_mut() else {
                    return;
                };
                let all = matches!(a, Action::CopyAll) || !panel.has_selection();
                let content = if all {
                    panel.text.as_ref().map(|doc| doc.text.as_str())
                } else {
                    panel.selected_text()
                };
                let Some(content) = content.map(str::to_owned) else {
                    return;
                };
                let selection = panel.selection;
                let range = panel.transcript_range.clone();
                if range.is_some() {
                    tx.focus("ocr-text", false);
                }
                let generation = self.generation;
                panel.clear_feedback();
                tx.copy_then(content, move |s: &mut State, res, tx| {
                    if generation == s.generation
                        && let Some(panel) = s.ocr.as_mut()
                        && panel.selection == selection
                        && panel.transcript_range == range
                        && panel.text.is_some()
                    {
                        panel.copied = res.is_ok();
                        panel.copied_all = all;
                        panel.copy_failed = res.is_err();
                        panel.reset_at = tx.clock() + 1.6;
                        tx.wake_at(panel.reset_at);
                    }
                });
            }
            Action::Full => tx.toggle_full_screen(),
            Action::Settings => {
                if let Some(handle) = &self.settings {
                    let (spanish, dark) = (self.spanish, self.dark);
                    handle.update(move |w, _| w.sync(spanish, dark));
                    handle.open();
                }
            }
        }
    }
    fn status(&self) -> String {
        let file = || self.cursor.as_deref().map(name).unwrap_or_default();
        if self.busy {
            return format!("{}  {}", self.tr("Cargando…", "Loading…"), file());
        }
        if let Some(error) = &self.failure {
            let reason = match error {
                Failure::Permission => self.tr("Sin permiso de lectura", "Permission denied"),
                Failure::Missing => self.tr("No se encuentra el archivo", "File not found"),
                Failure::Unsupported => self.tr("Formato no admitido", "Unsupported format"),
                Failure::Damaged => {
                    self.tr("Imagen dañada o incompleta", "Damaged or incomplete image")
                }
                Failure::Large => self.tr("Imagen demasiado grande", "Image too large"),
                Failure::Read => self.tr("Error de lectura", "Read error"),
                Failure::End => self.tr("No hay más imágenes", "No more images"),
                Failure::Dialog => {
                    return self
                        .tr("No se pudo abrir el diálogo", "Could not open dialog")
                        .into();
                }
            };
            return format!("{reason} · {}", file());
        }
        if let Some((path, _)) = &self.picture {
            return name(path);
        }
        self.tr("Ctrl+O para abrir una imagen", "Ctrl+O to open an image")
            .into()
    }
}

pub fn poll(s: &mut State, now: f64, _: &mut Tx) -> bool {
    if let Some(p) = s.ocr.as_mut()
        && (p.copied || p.copy_failed)
        && now >= p.reset_at
    {
        p.copied = false;
        p.copy_failed = false;
        return true;
    }
    false
}

pub fn key(s: &mut State, e: &KeyEvent, tx: &mut Tx) -> bool {
    let action = match &e.key {
        Key::Command('o') => Action::Open,
        Key::Command('t') => Action::Ocr,
        Key::Command('q' | 'w') => {
            tx.quit();
            return true;
        }
        Key::Command('c') if s.ocr.is_some() => Action::OcrCopy,
        Key::Escape if s.ocr.as_ref().is_some_and(|p| p.menu.is_some()) => Action::DismissMenu,
        Key::Escape if s.ocr.as_ref().is_some_and(|p| p.expanded) => Action::Transcript,
        Key::Escape if s.ocr.is_some() => Action::OcrClose,
        Key::Left => Action::Previous,
        Key::Right => Action::Next,
        Key::Text(t) if t == "1" => Action::Actual,
        Key::Text(t) if t == "0" => Action::Fit,
        Key::Function(11) => Action::Full,
        Key::Escape => {
            tx.set_full_screen(false);
            return true;
        }
        _ => return false,
    };
    s.act(action, tx);
    true
}

pub(crate) fn palette(dark: bool) -> [Color; 5] {
    if dark {
        ["#161B26", "#232C3C", "#EFF5FF", "#91BBFF", "#334867"]
    } else {
        ["#E8EEF7", "#FFFFFF", "#162338", "#164D9D", "#D6E6FF"]
    }
    .map(|code| rune::color::hex(code).unwrap())
}

/// The shared settings colours of one theme. Button tones take their paint from here.
pub(crate) fn look(dark: bool) -> Look {
    let [background, surface, ink, accent, _] = palette(dark);
    Look {
        family: rune::Family::Sans,
        background,
        surface,
        text: ink,
        accent,
        muted: ink.alpha(0.68),
        border: ink.alpha(0.12),
        on_accent: if dark { surface } else { Color::WHITE },
        danger: rune::color::hex("#B3261E").unwrap(),
    }
}

/// Whether the top-bar update pill shows: only with a verified new
/// version staged (rune_updater::ready()); source builds never show it,
/// exactly like Cacharrito's tab-bar pill.
fn update_pill_visible(has_ready_version: bool) -> bool {
    has_ready_version
}

fn update_pill_title(spanish: bool) -> &'static str {
    if spanish { "Actualizar" } else { "Update" }
}

fn update_pill_label(title: &str, version: &str) -> String {
    format!("{title} · {version}")
}

/// The suite update pill in Marco's top bar, mirroring Cacharrito's
/// tab-bar button geometry: accent-tinted (alpha 0.12, hover 0.22),
/// short localized label plus a trailing down-arrow, and the version
/// only in the label/help text. Clicking installs the signed update
/// and restarts; the viewer has no running work to protect.
fn update_pill(s: &State, accent: Color) -> Option<El> {
    if !update_pill_visible(rune_updater::ready().is_some()) {
        return None;
    }
    let version = rune_updater::ready()?;
    let title = update_pill_title(s.spanish);
    let label = update_pill_label(title, &version.to_string());
    Some(
        el().key("rune-update")
            .h(23.)
            .px(8.)
            .center()
            .radius(10.)
            .fill(accent.alpha(0.12))
            .hover_fill(accent.alpha(0.22))
            .press_fill(accent.alpha(0.22))
            .role("button")
            .label(label.clone())
            .help(label)
            .focusable(true)
            .focus_ring(2., 2., accent)
            .child(
                row()
                    .gap(4.)
                    .items_center()
                    .child(
                        text(title)
                            .font(rune::TextStyle::new(12., 600.))
                            .color(accent),
                    )
                    .child(
                        text("↓")
                            .font(rune::TextStyle::new(14., 600.))
                            .color(accent),
                    ),
            )
            .on_press(|_: &mut State, tx: &mut Tx| {
                if rune_updater::restart() {
                    tx.quit();
                }
            }),
    )
}

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let (w, h) = cx.window_size();
    let dpi = cx.env().scale;
    let [bg, surface, ink, accent, hover] = palette(s.dark.unwrap_or(cx.system_dark()));
    cx.caption_color(ink);
    let chrome = cx.chrome_insets();
    let tones = look(s.dark.unwrap_or(cx.system_dark()));
    let pill = update_pill(s, accent);
    let controls = rune_settings::show_controls(chrome, cx.is_full_screen());
    let bar_w = (w
        - chrome.leading
        - chrome.trailing
        - if controls {
            rune_settings::CONTROLS_WIDTH + 6.
        } else {
            0.
        })
    .max(0.);
    let compact = bar_w < if pill.is_some() { 684. } else { 584. };
    let button = |id: &'static str,
                  glyph: Option<&'static rune::Icon>,
                  caption: &str,
                  label: &str,
                  action: Action,
                  width: f32,
                  active: bool,
                  tone: Option<Tone>| {
        // Text buttons carry a tone; toolbar tools show only whether they are on.
        let paint = tone.map(|tone| tones.tone(tone));
        let (fill, hover_fill, press_fill, color, weight) = match paint {
            Some(p) => (p.fill, p.hover, p.press, p.ink, p.weight),
            None if active => (accent, ink, ink, surface, 600.),
            None => (surface, hover, hover, ink, 600.),
        };
        let mut content = row().items_center().gap(6.);
        if let Some(i) = glyph {
            content = content.child(icon(i, 18.).color(color));
        }
        if !caption.is_empty() {
            content = content.child(
                text(caption)
                    .font(rune::TextStyle::new(13., weight))
                    .color(color),
            );
        }
        el().key(id)
            .size(width, 30.)
            .center()
            .radius(8.)
            .role("button")
            .label(label)
            .help(label)
            .focusable(true)
            .focus_ring(2., 1., accent)
            .cursor(rune::Cursor::Pointer)
            .fill(fill)
            .hover_fill(hover_fill)
            .press_fill(press_fill)
            .child(content)
            .on_press(move |s: &mut State, tx: &mut Tx| s.act(action, tx))
    };
    let unit = if pill.is_some() && w < 430. {
        25.
    } else if compact {
        30.
    } else {
        36.
    };
    let spacer = || el().grow(1.).min_w(0.);
    let divider = || el().size(1., 18.).fill(ink.alpha(0.16));
    let pad = if compact { 6. } else { 14. };
    let mut bar = row()
        .key("toolbar")
        .size(w, TOOLBAR_HEIGHT)
        .pl(chrome.leading + pad)
        .pr(chrome.trailing + pad)
        .items_center()
        .gap(if compact { 2. } else { 6. })
        .fill(surface)
        .window_drag()
        .child(rune_settings::titlebar_icon(include_bytes!(
            "../assets/icon.png"
        )))
        .child(button(
            "open",
            Some(&OPEN),
            if compact { "" } else { s.tr("Abrir", "Open") },
            s.tr("Abrir · Ctrl+O", "Open · Ctrl+O"),
            Action::Open,
            if compact { unit } else { 82. },
            false,
            None,
        ))
        .child(divider())
        .child(button(
            "prev",
            Some(&LEFT),
            "",
            s.tr("Anterior", "Previous"),
            Action::Previous,
            unit,
            false,
            None,
        ))
        .child(button(
            "next",
            Some(&RIGHT),
            "",
            s.tr("Siguiente", "Next"),
            Action::Next,
            unit,
            false,
            None,
        ))
        .child(spacer())
        .child(button(
            "actual",
            None,
            "100%",
            s.tr("Tamaño real · 1", "Actual size · 1"),
            Action::Actual,
            48.,
            false,
            None,
        ))
        .child(button(
            "fit",
            Some(&FIT),
            "",
            s.tr("Ajustar · 0", "Fit · 0"),
            Action::Fit,
            unit,
            false,
            None,
        ))
        .child(button(
            "full",
            Some(&FULL),
            "",
            s.tr("Pantalla completa · F11", "Full screen · F11"),
            Action::Full,
            unit,
            false,
            None,
        ))
        .child(divider())
        .child(button(
            "ocr",
            Some(&TEXT),
            if compact { "" } else { s.tr("Texto", "Text") },
            s.tr("Seleccionar texto · Ctrl+T", "Select text · Ctrl+T"),
            Action::Ocr,
            if compact { unit } else { 84. },
            s.ocr.is_some(),
            None,
        ))
        .child(spacer());
    if let Some(pill) = pill {
        bar = bar.child(pill);
    }
    bar = bar.child(button(
        "settings",
        Some(&SETTINGS),
        "",
        s.tr("Ajustes", "Settings"),
        Action::Settings,
        unit,
        false,
        None,
    ));
    if controls {
        bar = bar.child(rune_settings::window_controls::<State>(
            ink,
            cx.is_maximized(),
        ));
    }
    let transcript = s
        .ocr
        .as_ref()
        .filter(|p| p.expanded)
        .and_then(|p| p.text.as_ref());
    let panel_h = if transcript.is_some() {
        (h * 0.33).clamp(78., 300.)
    } else {
        0.
    };
    let area = [w, (h - TOOLBAR_HEIGHT - FOOTER_HEIGHT - panel_h).max(1.)];
    let mut canvas = col()
        .key("canvas")
        .size(w, area[1])
        .center()
        .clip_rounded(0.)
        .fill(bg);
    let mut info = String::new();
    if let Some((_, frame)) = &s.picture {
        let pixels = &frame.pixels;
        let (x, y) = pixels.size();
        let vp = Viewport {
            area,
            dpi,
            image: [x as f32, y as f32],
        };
        let mut camera = s.camera;
        vp.limit(&mut camera);
        let scale = vp.ratio(camera);
        let [left, top] = vp.origin(camera);
        let width = x as f32 * scale / dpi;
        let height = y as f32 * scale / dpi;
        info = format!("{x} × {y}   ·   {:.0}%", scale * 100.);
        canvas = canvas
            .child(
                el().key("image")
                    .absolute(left, top)
                    .size(width, height)
                    .fill(rune::color::hex("#8A919B").unwrap())
                    .pixels(pixels),
            )
            .on_wheel(move |s: &mut State, e, _| {
                vp.limit(&mut s.camera);
                vp.magnify(
                    &mut s.camera,
                    [e.x, e.y],
                    (e.dy * 0.005).clamp(-1., 1.).exp(),
                );
                true
            })
            .on_drag(move |s: &mut State, d, _| {
                let factor = scale / dpi;
                if let Some(p) = s.ocr.as_mut()
                    && let Some(doc) = &p.text
                {
                    let nearest = doc.nearest((d.x - left) / factor, (d.y - top) / factor);
                    if d.phase == Phase::Down {
                        p.clear_feedback();
                        p.transcript_range = None;
                        p.selection = nearest
                            .filter(|(_, dist)| *dist * factor * factor <= 25.)
                            .map(|(i, _)| (i, i));
                        d.data = if p.selection.is_some() { 1. } else { 0. };
                    }
                    if d.data == 1. {
                        if let (Some((a, _)), Some((b, _))) = (p.selection, nearest) {
                            p.selection = Some((a, b));
                        }
                        return;
                    }
                }
                if d.phase == Phase::Down {
                    d.set_data_xy(camera.offset)
                } else {
                    let [a, b] = d.data_xy();
                    s.camera.offset = [a + d.dx, b + d.dy];
                    vp.limit(&mut s.camera);
                }
            });
        if let Some(p) = &s.ocr
            && let Some(doc) = &p.text
        {
            let factor = scale / dpi;
            canvas = canvas.on_secondary_press_local(move |s: &mut State, event, tx| {
                let Some(p) = s.ocr.as_mut() else { return };
                let Some(doc) = &p.text else { return };
                let hit = doc
                    .nearest((event.x - left) / factor, (event.y - top) / factor)
                    .filter(|(_, dist)| *dist * factor * factor <= 25.);
                if let Some((i, _)) = hit
                    && !p
                        .selection
                        .is_some_and(|(a, b)| (a.min(b)..=a.max(b)).contains(&i))
                {
                    tx.clear_text_selection();
                    p.transcript_range = None;
                    p.selection = Some((i, i));
                    p.clear_feedback();
                }
                p.menu = Some(event.window());
            });
            let blue = rune::color::hex("#448AFF").unwrap();
            for (i, word) in doc.words.iter().enumerate() {
                let [x, y, ww, hh] = word.bounds;
                let (x, y, ww, hh) = (
                    left + x * factor,
                    top + y * factor,
                    ww * factor,
                    hh * factor,
                );
                if x + ww < 0. || y + hh < 0. || x > w || y > area[1] {
                    continue;
                }
                let selected = p
                    .selection
                    .is_some_and(|(a, b)| (a.min(b)..=a.max(b)).contains(&i));

                canvas = canvas.child(
                    el().absolute(x - 1., y - 2.)
                        .size(ww + 2., hh + 4.)
                        .radius(3.)
                        .fill(blue.alpha(if selected { 0.44 } else { 0.09 }))
                        .hover_fill(blue.alpha(if selected { 0.48 } else { 0.24 }))
                        .cursor(rune::Cursor::Text),
                );
            }
        }
    } else {
        canvas = canvas
            .gap(14.)
            .child(
                el().size(74., 74.)
                    .radius(22.)
                    .center()
                    .fill(hover)
                    .child(icon(&IMAGE, 38.).color(accent)),
            )
            .child(
                text(s.tr("Arrastra una imagen aquí", "Drop an image here"))
                    .font(rune::TextStyle::new(21., 600.))
                    .color(ink),
            )
            .child(button(
                "empty-open",
                Some(&OPEN),
                s.tr("Abrir imagen", "Open image"),
                s.tr("Abrir · Ctrl+O", "Open · Ctrl+O"),
                Action::Open,
                152.,
                false,
                Some(Tone::Primary),
            ));
    }
    let footer = row()
        .size(w, FOOTER_HEIGHT)
        .px(10.)
        .items_center()
        .gap(6.)
        .fill(surface);
    let footer = if let Some(p) = &s.ocr {
        let message = if s.failure.is_some() || s.busy {
            &s.status()
        } else if p.running {
            s.tr("Reconociendo texto…", "Recognizing text…")
        } else if p.copy_failed {
            s.tr("No se pudo copiar", "Could not copy")
        } else if p.text.is_some() {
            if let Some(value) = p.selected_text() {
                value
            } else if p.expanded {
                s.tr("Texto reconocido", "Recognized text")
            } else if compact {
                s.tr("Selecciona texto", "Select text")
            } else {
                s.tr(
                    "Haz clic en una palabra o arrastra para seleccionar",
                    "Click a word or drag to select",
                )
            }
        } else if p.failure == Some(crate::ocr::OcrError::Data) {
            s.tr(
                "No se pudieron preparar los datos de OCR",
                "Could not prepare OCR data",
            )
        } else if p.failure.is_some() {
            s.tr("No se pudo reconocer el texto", "Could not recognize text")
        } else {
            s.tr("No se encontró texto", "No text found")
        };
        let selected = p.has_selection();
        let mut footer = footer
            .key("ocr-panel")
            .keeps_text_selection()
            .instant_changes();
        if p.text.is_some() {
            let toggle = if p.expanded {
                s.tr("Ocultar", "Hide text")
            } else {
                s.tr("Ver texto", "View text")
            };
            footer = footer.child(button(
                "ocr-toggle",
                Some(if p.expanded { &COLLAPSE } else { &PANEL }),
                if compact { "" } else { toggle },
                toggle,
                Action::Transcript,
                if compact { 32. } else { 110. },
                false,
                Some(Tone::Soft),
            ));
        }
        footer = footer.child(
            text(
                message
                    .chars()
                    .take(180)
                    .collect::<String>()
                    .replace('\n', "  "),
            )
            .key("ocr-title")
            .w(w - 56.
                - if p.text.is_some() {
                    128. + if compact { 38. } else { 116. }
                } else {
                    0.
                }
                - if selected { 96. } else { 0. })
            .min_w(0.)
            .truncate()
            .font(rune::TextStyle::new(13., 500.))
            .color(ink),
        );
        if p.text.is_some() {
            let copied = s.tr("Copiado", "Copied");
            let all = s.tr("Copiar todo", "Copy all");
            let done = p.copied && p.copied_all;
            footer = footer.child(button(
                "ocr-copy-all",
                Some(if done { &CHECK } else { &ALL }),
                all,
                if done { copied } else { all },
                Action::CopyAll,
                122.,
                false,
                Some(if selected { Tone::Soft } else { Tone::Primary }),
            ));
            if selected {
                let done = p.copied && !p.copied_all;
                footer = footer.child(button(
                    "ocr-copy",
                    Some(if done { &CHECK } else { &COPY }),
                    s.tr("Copiar", "Copy"),
                    if done {
                        copied
                    } else {
                        s.tr("Copiar selección · Ctrl+C", "Copy selection · Ctrl+C")
                    },
                    Action::OcrCopy,
                    90.,
                    false,
                    Some(Tone::Primary),
                ));
            }
        }
        footer.child(button(
            "ocr-close",
            Some(&CLOSE),
            "",
            s.tr("Cerrar · Esc", "Close · Esc"),
            Action::OcrClose,
            30.,
            false,
            None,
        ))
    } else {
        let status = s.status();
        footer
            .key("status-bar")
            .child(
                text(&status)
                    .key("status")
                    .font(rune::TextStyle::new(12., 500.))
                    .color(if s.failure.is_some() { accent } else { ink })
                    .grow(1.)
                    .min_w(0.)
                    .truncate()
                    .help(status),
            )
            .child(
                text(if compact { String::new() } else { info })
                    .font(rune::TextStyle::new(12., 500.))
                    .color(ink),
            )
    };
    let mut root = col()
        .size(w, h)
        .fill(bg)
        .child(bar)
        .child(canvas)
        .on_key_preview(|s: &mut State, e, tx| {
            // A selectable text otherwise handles Ctrl+C before the application can confirm the copy.
            matches!(e.key, Key::Command('c')) && s.ocr.is_some() && key(s, e, tx)
        });
    if let Some(doc) = transcript {
        root = root.child(
            col()
                .key("ocr-scroll")
                .size(w, panel_h)
                .fill(surface)
                .padding(14.)
                .scroll(rune::ScrollSpec::default())
                .child(
                    text(&doc.text)
                        .key("ocr-text")
                        .focusable(true)
                        .w(w - 36.)
                        .wrap_anywhere()
                        .font(rune::TextStyle::new(15., 400.))
                        .color(ink)
                        .selectable(true)
                        .selection_color(accent.alpha(0.28))
                        .on_selection_change(|s: &mut State, change, tx| {
                            if change.started() {
                                tx.focus("ocr-text", false);
                            }
                            if let Some(p) = s.ocr.as_mut().filter(|p| p.expanded) {
                                p.transcript_range = change.selection().and_then(|sel| {
                                    sel.texts()
                                        .iter()
                                        .find(|t| t.key() == Some("ocr-text") && t.is_selected())
                                        .map(|t| t.range())
                                });
                                if p.transcript_range.is_some() {
                                    p.selection = None;
                                }
                                p.clear_feedback();
                            }
                        })
                        .on_secondary_press(|s: &mut State, at, _| {
                            if let Some(p) = &mut s.ocr {
                                p.menu = Some(at);
                            }
                        }),
                ),
        );
    }
    root = root.child(footer);
    if let Some(p) = &s.ocr
        && let Some(at) = p.menu
    {
        let selected = p.has_selection();
        let height = if selected { 102. } else { 72. };
        let mut menu = col()
            .key("ocr-menu")
            .instant_entrances()
            .absolute(
                at.x.clamp(4., (w - 204.).max(4.)),
                at.y.clamp(4., (h - height - 4.).max(4.)),
            )
            .size(200., height)
            .padding(6.)
            .radius(12.)
            .fill(surface)
            .border(1., ink.alpha(0.15))
            .shadow(5., 18., rune::Color::BLACK.alpha(0.22))
            .keeps_text_selection()
            .on_any_press(|s: &mut State, _, e, _| {
                if (e.x < 0. || e.y < 0. || e.x > e.w || e.y > e.h)
                    && let Some(p) = &mut s.ocr
                {
                    p.menu = None;
                }
            })
            .on_window_focus(|s: &mut State, focused, _| {
                if !focused && let Some(p) = &mut s.ocr {
                    p.menu = None;
                }
            });
        let item = |id: &'static str,
                    glyph: &'static rune::Icon,
                    caption: &str,
                    shortcut: &str,
                    action: Action| {
            row()
                .key(id)
                .size(188., 30.)
                .items_center()
                .px(9.)
                .gap(8.)
                .radius(6.)
                .hover_fill(hover)
                .press_fill(hover)
                .role("menuitem")
                .label(caption)
                .focusable(true)
                .focus_ring(2., 0., accent)
                .cursor(rune::Cursor::Pointer)
                .child(icon(glyph, 16.).color(ink))
                .child(
                    text(caption)
                        .font(rune::TextStyle::new(13., 500.))
                        .color(ink),
                )
                .child(spacer())
                .child(
                    text(shortcut)
                        .font(rune::TextStyle::new(12., 400.))
                        .color(accent),
                )
                .on_press(move |s: &mut State, tx: &mut Tx| s.act(action, tx))
        };
        if selected {
            menu = menu.child(item(
                "menu-copy",
                &COPY,
                s.tr("Copiar", "Copy"),
                "Ctrl+C",
                Action::OcrCopy,
            ));
        }
        menu = menu
            .child(item(
                "menu-all",
                &ALL,
                s.tr("Copiar todo", "Copy all"),
                if selected { "" } else { "Ctrl+C" },
                Action::CopyAll,
            ))
            .child(item(
                "menu-transcript",
                &PANEL,
                if p.expanded {
                    s.tr("Ocultar texto", "Hide text")
                } else {
                    s.tr("Ver texto", "View text")
                },
                "",
                Action::Transcript,
            ));
        root = root.child(menu);
    }
    root.on_drop_files(|s: &mut State, files, _| {
        if let Some(file) = files.first() {
            s.open(file.clone())
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn contrast() {
        fn ratio(a: Color, b: Color) -> f32 {
            let (a, b) = (a.luminance(), b.luminance());
            (a.max(b) + 0.05) / (a.min(b) + 0.05)
        }
        for dark in [true, false] {
            let [bg, surface, ink, accent, hover] = palette(dark);
            for (fg, bg) in [
                (ink, bg),
                (ink, surface),
                (ink, hover),
                (accent, bg),
                (accent, surface),
            ] {
                assert!(ratio(fg, bg) >= 4.5)
            }
            assert!(ratio(accent, hover) >= 3.);
        }
    }

    #[test]
    fn every_tone_keeps_its_label_legible() {
        // Rune blends in encoded sRGB by default, not in linear light.
        let encode = |c: f32| {
            if c <= 0.0031308 {
                12.92 * c
            } else {
                1.055 * c.powf(1. / 2.4) - 0.055
            }
        };
        let decode = |c: f32| {
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        let over = |top: Color, back: Color| {
            let mix = |t: f32, b: f32| decode(encode(t) * top.a + encode(b) * (1. - top.a));
            Color {
                r: mix(top.r, back.r),
                g: mix(top.g, back.g),
                b: mix(top.b, back.b),
                a: 1.,
            }
        };
        let ratio = |a: Color, b: Color| {
            let (a, b) = (a.luminance(), b.luminance());
            (a.max(b) + 0.05) / (a.min(b) + 0.05)
        };
        for dark in [false, true] {
            let tones = look(dark);
            for tone in [Tone::Primary, Tone::Soft, Tone::Quiet, Tone::Destroy] {
                let paint = tones.tone(tone);
                for fill in [paint.fill, paint.hover, paint.press] {
                    for back in [tones.background, tones.surface] {
                        let back = over(fill, back);
                        let got = ratio(over(paint.ink, back), back);
                        assert!(got >= 4.5, "{tone:?} dark={dark}: {got:.2}");
                    }
                }
            }
        }
    }

    #[test]
    fn update_pill_title_is_localized() {
        assert_eq!(update_pill_title(false), "Update");
        assert_eq!(update_pill_title(true), "Actualizar");
        // The version only reaches the pill through its label/help text.
        assert_eq!(
            update_pill_label(update_pill_title(true), "0.2.0"),
            "Actualizar · 0.2.0"
        );
        assert_eq!(
            update_pill_label(update_pill_title(false), "0.2.0"),
            "Update · 0.2.0"
        );
    }

    #[test]
    fn update_pill_shows_only_with_a_ready_version() {
        assert!(update_pill_visible(true));
        assert!(!update_pill_visible(false));
    }
}
