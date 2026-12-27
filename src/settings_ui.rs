//! Settings window: a separate window like Capturador's Ajustes, with
//! theme and language as select dropdowns. It owns no other state:
//! picking a value persists it and applies it to the main window.

use crate::{
    State,
    settings::{self, Settings, ThemeChoice},
    ui::palette,
};
use rune::{AppHandle, Cx, El, text};
use rune_settings::{Choice, Form, Look};
use std::path::PathBuf;
#[derive(Default)]
pub struct SettingsWindow {
    pub(crate) spanish: bool,
    pub(crate) dark: Option<bool>,
    choice: Choice,
    main: Option<AppHandle<State>>,
    dir: Option<PathBuf>,
}

impl SettingsWindow {
    pub fn new(
        main: Option<AppHandle<State>>,
        dir: Option<PathBuf>,
        spanish: bool,
        dark: Option<bool>,
    ) -> Self {
        Self {
            spanish,
            dark,
            choice: Choice::default(),
            main,
            dir,
        }
    }

    fn tr(&self, es: &'static str, en: &'static str) -> &'static str {
        if self.spanish { es } else { en }
    }

    pub fn sync(&mut self, spanish: bool, dark: Option<bool>) {
        self.spanish = spanish;
        self.dark = dark;
        self.choice.close();
    }

    fn persist(&self) {
        if let Some(dir) = &self.dir {
            let _ = settings::save_to(
                dir,
                &Settings {
                    spanish: Some(self.spanish),
                    theme: Some(ThemeChoice::from_dark(self.dark)),
                },
            );
        }
        if let Some(main) = &self.main {
            let (spanish, dark) = (self.spanish, self.dark);
            main.update(move |s, _| {
                s.spanish = spanish;
                s.dark = dark;
            });
        }
    }

    fn pick_language(&mut self, spanish: bool) {
        self.spanish = spanish;
        self.choice.close();
        self.persist();
    }

    fn pick_theme(&mut self, dark: Option<bool>) {
        self.dark = dark;
        self.choice.close();
        self.persist();
    }
}
pub fn view(s: &SettingsWindow, cx: &mut Cx<SettingsWindow>) -> El {
    let [background, surface, text_color, accent, _] = palette(s.dark.unwrap_or(cx.system_dark()));
    let look = Look {
        family: rune::Family::Sans,
        background,
        surface,
        text: text_color,
        accent,
        muted: text_color.alpha(0.65),
        border: text_color.alpha(0.12),
    };
    let mut form = Form::new(look, s.choice, |s: &mut SettingsWindow| &mut s.choice);
    let group = form.application(
        s.spanish,
        s.dark,
        SettingsWindow::pick_language,
        SettingsWindow::pick_theme,
    );
    let footer = rune_settings::version(s.spanish, env!("CARGO_PKG_VERSION"), look.muted).child(
        text(s.tr("Local · sin telemetría", "Local · no telemetry"))
            .font(rune_settings::CAPTION)
            .color(look.muted),
    );
    cx.caption_color(look.text);
    let chrome = cx.chrome_insets();
    let body = form.finish(
        look.general(
            s.tr("Ajustes", "Settings"),
            "General",
            footer,
            look.immediate::<SettingsWindow>(group, s.spanish),
        )
        .key("settings-root"),
    );
    rune_settings::wrap_titlebar::<SettingsWindow>(
        look,
        chrome,
        rune_settings::show_controls(chrome, cx.is_full_screen()).then(|| cx.is_maximized()),
        s.tr("Ajustes de Marco", "Marco Settings"),
        include_bytes!("../assets/icon.png"),
        body,
    )
}
