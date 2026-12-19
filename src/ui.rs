use crate::settings::OcrLangs;
use crate::{Camera, Failure, State, camera::Viewport, load, name};
use rune::{
    Color, Cx, El, FileDialogOptions, Key, KeyEvent, Phase, ScrollSpec, Tx, col, el, row, text,
};

#[derive(Clone, Copy)]
enum Action {
    Open,
    Previous,
    Next,
    Fit,
    Actual,
    Theme,
    Full,
    Language,
    Ocr,
    OcrCopy,
    OcrClose,
    Settings,
    OcrLang(OcrLangs),
    UpdateCheck,
    UpdateAuto,
}

impl State {
    fn tr(&self, es: &'static str, en: &'static str) -> &'static str {
        if self.spanish { es } else { en }
    }
    fn act(&mut self, a: Action, tx: &mut Tx) {
        if matches!(a, Action::Open | Action::Previous | Action::Next) {
            self.settings_open = false;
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
            Action::Ocr => self.start_ocr(),
            Action::OcrClose => self.ocr = None,
            Action::OcrCopy => {
                if let Some(text) = self.ocr.as_ref().and_then(|p| p.text.clone()) {
                    if let Some(panel) = self.ocr.as_mut() {
                        panel.copied = false;
                        panel.copy_failed = false;
                    }
                    tx.copy_then(text, |s: &mut State, res, _tx| {
                        if let Some(panel) = s.ocr.as_mut() {
                            panel.copied = res.is_ok();
                            panel.copy_failed = res.is_err();
                        }
                    });
                }
            }
            Action::Full => tx.toggle_full_screen(),
            Action::Language => {
                self.spanish = !self.spanish;
                self.save_settings();
            }
            Action::Theme => {
                self.dark = match self.dark {
                    None => Some(true),
                    Some(true) => Some(false),
                    Some(false) => None,
                };
                self.save_settings();
            }
            Action::Settings => self.settings_open = !self.settings_open,
            Action::OcrLang(langs) => {
                if langs != self.ocr_langs {
                    self.ocr_langs = langs;
                    // Results and the reopen shortcut belong to the old
                    // language set; abandon anything still running.
                    self.ocr_last = None;
                    self.ocr = None;
                    self.ocr_in_flight = None;
                    self.save_settings();
                }
            }
            Action::UpdateCheck => {
                if rune_updater::status().is_some() {
                    rune_updater::request(rune_updater::Action::Check);
                }
            }
            Action::UpdateAuto => {
                if let Some(status) = rune_updater::status() {
                    rune_updater::request(rune_updater::Action::Automatic(!status.automatic));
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

pub fn key(s: &mut State, e: &KeyEvent, tx: &mut Tx) -> bool {
    if matches!(e.key, Key::Escape) && s.settings_open {
        s.settings_open = false;
        return true;
    }
    let action = match &e.key {
        Key::Command('o') => Action::Open,
        Key::Command('t') => Action::Ocr,
        Key::Command('q' | 'w') => {
            tx.quit();
            return true;
        }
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

fn palette(dark: bool) -> [Color; 5] {
    if dark {
        ["#161B26", "#232C3C", "#EFF5FF", "#91BBFF", "#334867"]
    } else {
        ["#E8EEF7", "#FFFFFF", "#162338", "#164D9D", "#D6E6FF"]
    }
    .map(|code| rune::color::hex(code).unwrap())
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
            .on_press_tx(|_: &mut State, tx| {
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
    let compact = w < 620.;
    let button = |id: &'static str, caption: &str, label: &str, action: Action| {
        let primary = matches!(action, Action::Open);
        let width = if compact {
            match action {
                Action::Open | Action::Ocr => 40.,
                Action::Actual => 36.,
                Action::Full => 28.,
                _ => 28.,
            }
        } else {
            match action {
                Action::Previous | Action::Next | Action::Language => 40.,
                Action::Ocr => 64.,
                _ => 72.,
            }
        };
        el().key(id)
            .size(width, 32.)
            .center()
            .radius(8.)
            .role("button")
            .label(label)
            .help(label)
            .focusable(true)
            .focus_ring(2., 2., accent)
            .fill(if primary { accent } else { surface })
            .hover_fill(if primary { ink } else { hover })
            .press_fill(if primary { ink } else { hover })
            .child(
                text(caption)
                    .font(rune::TextStyle::new(13., 500.))
                    .color(if primary { surface } else { ink }),
            )
            .on_press_tx(move |s: &mut State, tx| s.act(action, tx))
    };
    let panel_button =
        |id: &'static str, caption: &str, label: &str, action: Action, width: f32| {
            el().key(id)
                .size(width, 32.)
                .center()
                .radius(8.)
                .role("button")
                .label(label)
                .help(label)
                .focusable(true)
                .focus_ring(2., 2., accent)
                .fill(surface)
                .hover_fill(hover)
                .press_fill(hover)
                .child(
                    text(caption)
                        .font(rune::TextStyle::new(13., 500.))
                        .color(ink),
                )
                .on_press_tx(move |s: &mut State, tx| s.act(action, tx))
        };
    let open = s.tr("Abrir", "Open");
    let theme = match s.dark {
        None => s.tr("Sistema", "System"),
        Some(true) => s.tr("Oscuro", "Dark"),
        Some(false) => s.tr("Claro", "Light"),
    };
    let mut bar = row()
        .size(w, 52.)
        .center()
        .gap(if compact { 4. } else { 8. })
        .fill(surface)
        .child(button(
            "open",
            open,
            s.tr("Abrir · Ctrl+O", "Open · Ctrl+O"),
            Action::Open,
        ))
        .child(button(
            "prev",
            "←",
            s.tr("Anterior", "Previous"),
            Action::Previous,
        ))
        .child(button("next", "→", s.tr("Siguiente", "Next"), Action::Next))
        .child(button(
            "actual",
            "100%",
            s.tr("Tamaño real · 1", "Actual size · 1"),
            Action::Actual,
        ))
        .child(button(
            "fit",
            if compact {
                "↔"
            } else {
                s.tr("Ajustar", "Fit")
            },
            s.tr("Ajustar · 0", "Fit · 0"),
            Action::Fit,
        ))
        .child(button(
            "full",
            "F11",
            s.tr("Pantalla completa", "Full screen"),
            Action::Full,
        ))
        .child(button(
            "ocr",
            s.tr("Texto", "Text"),
            s.tr("Reconocer texto · Ctrl+T", "Recognize text · Ctrl+T"),
            Action::Ocr,
        ))
        .child(button(
            "theme",
            if compact { "◐" } else { theme },
            theme,
            Action::Theme,
        ))
        .child(button(
            "lang",
            s.tr("ES", "EN"),
            s.tr("Cambiar a inglés", "Switch to Spanish"),
            Action::Language,
        ));
    bar = bar.child(el().key("bar-spacer").grow(1.).min_w(0.));
    if let Some(pill) = update_pill(s, accent) {
        bar = bar.child(pill);
    }
    let gear = el()
        .key("settings")
        .size(28., 28.)
        .center()
        .radius(8.)
        .role("button")
        .label(s.tr("Ajustes", "Settings"))
        .help(s.tr("Ajustes", "Settings"))
        .focusable(true)
        .focus_ring(2., 2., accent)
        .fill(if s.settings_open {
            accent.alpha(0.25)
        } else {
            Color::TRANSPARENT
        })
        .hover_fill(hover)
        .press_fill(hover)
        .child(
            text("⚙")
                .font(rune::TextStyle::new(15., 500.))
                .color(if s.settings_open { accent } else { ink }),
        )
        .on_press_tx(|s: &mut State, tx| s.act(Action::Settings, tx));
    bar = bar.child(gear);
    let panel_h = if s.ocr.is_some() { 176. } else { 0. };
    let area = [w, (h - 86. - panel_h).max(1.)];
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
                if d.phase == Phase::Down {
                    d.set_data_xy(camera.offset)
                } else {
                    let [a, b] = d.data_xy();
                    s.camera.offset = [a + d.dx, b + d.dy];
                    vp.limit(&mut s.camera);
                }
            });
    } else {
        canvas = canvas
            .gap(12.)
            .child(
                text("Marco")
                    .font(rune::TextStyle::new(30., 500.))
                    .color(ink),
            )
            .child(
                text(s.tr("Arrastra una imagen aquí", "Drop an image here"))
                    .font(rune::TextStyle::new(16., 500.))
                    .color(accent),
            )
            .child(
                text("PNG · JPEG · WebP · GIF · BMP · TIFF · ICO · PNM")
                    .font(rune::TextStyle::new(13., 500.))
                    .color(ink),
            );
    }
    let status = s.status();
    let footer = row()
        .size(w, 34.)
        .center()
        .gap(12.)
        .fill(surface)
        .child(
            text(&status)
                .key("status")
                .font(rune::TextStyle::new(13., 500.))
                .color(if s.failure.is_some() { accent } else { ink })
                .w(w - if compact || info.is_empty() {
                    28.
                } else {
                    200.
                })
                .truncate()
                .help(status),
        )
        .child(
            text(if compact { String::new() } else { info })
                .font(rune::TextStyle::new(13., 500.))
                .color(ink),
        );
    let panel_el = s.ocr.as_ref().map(|panel| {
        let body = if panel.running {
            s.tr("Reconociendo el texto…", "Recognizing text…")
                .to_owned()
        } else if let Some(text) = &panel.text {
            text.clone()
        } else if panel.failure == Some(crate::ocr::OcrError::Data) {
            s.tr(
                "No se pudieron preparar los datos de OCR",
                "OCR data could not be prepared",
            )
            .to_owned()
        } else if panel.failure.is_some() {
            s.tr(
                "El motor de OCR no pudo leer la imagen",
                "The OCR engine could not read this image",
            )
            .to_owned()
        } else {
            s.tr(
                "No se encontró texto en la imagen",
                "No text found in this image",
            )
            .to_owned()
        };
        let note = if panel.copied {
            s.tr("Copiado", "Copied")
        } else if panel.copy_failed {
            s.tr("No se pudo copiar", "Could not copy")
        } else {
            ""
        };
        col()
            .key("ocr-panel")
            .size(w, panel_h)
            .fill(surface)
            .child(
                row()
                    .size(w, 40.)
                    .center()
                    .gap(8.)
                    .fill(surface)
                    .child(
                        text(s.tr("Texto reconocido", "Recognized text"))
                            .key("ocr-title")
                            .font(rune::TextStyle::new(13., 500.))
                            .color(ink)
                            .w(if compact { 110. } else { 180. })
                            .truncate()
                            .help(s.tr("Texto reconocido", "Recognized text")),
                    )
                    .child(
                        text(note)
                            .key("ocr-note")
                            .font(rune::TextStyle::new(13., 500.))
                            .color(ink),
                    )
                    .child(panel_button(
                        "ocr-copy",
                        s.tr("Copiar", "Copy"),
                        s.tr("Copiar el texto reconocido", "Copy the recognized text"),
                        Action::OcrCopy,
                        if compact { 64. } else { 80. },
                    ))
                    .child(panel_button(
                        "ocr-close",
                        "×",
                        s.tr("Cerrar", "Close"),
                        Action::OcrClose,
                        40.,
                    )),
            )
            .child(
                col()
                    .key("ocr-scroll")
                    .size(w, panel_h - 40.)
                    .fill(bg)
                    .scroll(ScrollSpec::default())
                    .child(
                        text(body)
                            .key("ocr-text")
                            .font(rune::TextStyle::new(13., 500.))
                            .color(ink)
                            .w((w - 16.).max(1.))
                            .selectable(true),
                    ),
            )
    });
    // Settings popover: Marco has only a few real options (OCR
    // languages and the update channel state), so instead of a full
    // sectioned panel like Cacharrito/Capturador it is a minimal
    // surface anchored under the gear, mirroring Cacharrito's
    // updates section rows (phase + version, check now, automatic).
    let popover = if s.settings_open {
        let pop_w = (w - 16.).min(308.);
        let pop_h = if rune_updater::status().is_some() {
            164.
        } else {
            150.
        };
        let seg_button =
            |id: &'static str, caption: &str, label: &str, langs: OcrLangs, width: f32| {
                let active = s.ocr_langs == langs;
                el().key(id)
                    .size(width, 28.)
                    .center()
                    .radius(8.)
                    .role("button")
                    .label(label)
                    .help(label)
                    .focusable(true)
                    .focus_ring(2., 2., accent)
                    .fill(if active { accent } else { hover })
                    .hover_fill(if active { ink } else { surface })
                    .press_fill(if active { ink } else { surface })
                    .child(
                        text(caption)
                            .font(rune::TextStyle::new(13., 500.))
                            .color(if active { surface } else { ink }),
                    )
                    .on_press_tx(move |s: &mut State, tx| s.act(Action::OcrLang(langs), tx))
            };
        let row_label = |caption: &str, width: f32| {
            text(caption)
                .font(rune::TextStyle::new(13., 500.))
                .color(ink)
                .w(width)
                .truncate()
                .help(caption.to_owned())
        };
        let mut pop = col()
            .key("settings-panel")
            .absolute((w - pop_w - 8.).max(8.), 56.)
            .size(pop_w, pop_h)
            .fill(surface)
            .radius(10.)
            .child(
                row()
                    .size(pop_w, 36.)
                    .center()
                    .gap(8.)
                    .child(
                        text(s.tr("Ajustes", "Settings"))
                            .key("settings-title")
                            .font(rune::TextStyle::new(13., 600.))
                            .color(ink)
                            .w(pop_w - 52.)
                            .truncate()
                            .help(s.tr("Ajustes", "Settings")),
                    )
                    .child(panel_button(
                        "settings-close",
                        "×",
                        s.tr("Cerrar", "Close"),
                        Action::Settings,
                        36.,
                    )),
            )
            .child(
                row()
                    .size(pop_w, 38.)
                    .center()
                    .gap(6.)
                    .child(row_label(s.tr("Idioma del OCR", "OCR language"), 112.))
                    .child(seg_button(
                        "ocr-lang-es",
                        "ES",
                        s.tr("Reconocer en español", "Recognize in Spanish"),
                        OcrLangs::Es,
                        44.,
                    ))
                    .child(seg_button(
                        "ocr-lang-en",
                        "EN",
                        s.tr("Reconocer en inglés", "Recognize in English"),
                        OcrLangs::En,
                        44.,
                    ))
                    .child(seg_button(
                        "ocr-lang-both",
                        s.tr("ES+EN", "ES+EN"),
                        s.tr("Español e inglés", "Spanish and English"),
                        OcrLangs::Both,
                        60.,
                    )),
            );
        match rune_updater::status() {
            Some(status) => {
                let phase = match status.phase {
                    rune_updater::Phase::Idle => s.tr("Actualizaciones", "Updates"),
                    rune_updater::Phase::Checking => "…",
                    rune_updater::Phase::Current => "✓",
                    rune_updater::Phase::Ready => "⬆",
                    rune_updater::Phase::Error => "!",
                };
                let version = rune_updater::ready()
                    .map(|v| v.to_string())
                    .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_owned());
                let phase_label = format!("{phase} · {version}");
                pop = pop
                    .child(
                        row()
                            .size(pop_w, 38.)
                            .center()
                            .gap(6.)
                            .child(
                                text(&phase_label)
                                    .key("update-phase")
                                    .font(rune::TextStyle::new(13., 500.))
                                    .color(ink)
                                    .w(150.)
                                    .truncate()
                                    .help(phase_label.clone()),
                            )
                            .child(panel_button(
                                "update-check",
                                s.tr("Buscar ahora", "Check now"),
                                s.tr("Buscar ahora", "Check now"),
                                Action::UpdateCheck,
                                104.,
                            )),
                    )
                    .child(
                        row()
                            .size(pop_w, 38.)
                            .center()
                            .gap(6.)
                            .child(row_label(
                                s.tr("Buscar automáticamente", "Check automatically"),
                                190.,
                            ))
                            .child(panel_button(
                                "update-auto",
                                if status.automatic {
                                    s.tr("Sí", "Yes")
                                } else {
                                    s.tr("No", "No")
                                },
                                s.tr("Buscar automáticamente", "Check automatically"),
                                Action::UpdateAuto,
                                56.,
                            )),
                    );
            }
            None => {
                pop = pop.child(
                    text(s.tr(
                        "Esta compilación no tiene canal de actualización: actualiza con «git pull» y recompila.",
                        "This build has no update channel: update with \"git pull\" and rebuild.",
                    ))
                    .key("settings-updates-hint")
                    .font(rune::TextStyle::new(13., 500.))
                    .color(ink)
                    .w(pop_w - 24.),
                );
            }
        }
        Some(pop)
    } else {
        None
    };
    let mut root = col().size(w, h).fill(bg).child(bar).child(canvas);
    if let Some(panel) = panel_el {
        root = root.child(panel);
    }
    root = root.child(footer);
    if let Some(pop) = popover {
        root = root.child(pop);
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
