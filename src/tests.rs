use super::*;
use rune::{Env, Key, KeyEvent, Pixels, Runtime, WheelEvent};
use std::fs;

fn runtime() -> Runtime<State> {
    let mut rt = Runtime::new(
        State::default(),
        ui::view,
        (360., 320.),
        Env::new(true, 1.25),
    );
    rt.frame(0.);
    rt
}

#[test]
fn fit_real_size_anchor_and_drag() {
    let vp = camera::Viewport {
        area: [360., 234.],
        dpi: 1.25,
        image: [300., 200.],
    };
    let mut camera = Camera::default();
    assert_eq!(vp.ratio(camera), 1.);
    let vp = camera::Viewport {
        image: [600., 400.],
        ..vp
    };
    assert_eq!(vp.ratio(camera), 0.73125);
    let point = [15., 20.];
    let before = vp.origin(camera);
    vp.magnify(&mut camera, point, 1.8);
    for (i, p) in point.iter().enumerate() {
        assert!(((p - before[i]) * 1.8 - (p - vp.origin(camera)[i])).abs() < 0.001)
    }
    let mut rt = runtime();
    rt.update(|s, tx| {
        s.finish(
            "demo.png".into(),
            Ok(load::Frame::mock(Pixels::from_rgba(
                600,
                400,
                vec![255; 960000],
            ))),
            tx,
        )
    });
    rt.frame(0.1);
    rt.wheel_event(WheelEvent::new(0., 120.).at(15., 72.));
    rt.frame(0.2);
    assert!(rt.state.camera.zoom.unwrap() > 1.);
    let offset = rt.state.camera.offset;
    rt.pointer_down(110., 110.);
    rt.pointer_move(130., 140.);
    rt.pointer_up(130., 140.);
    rt.frame(0.3);
    assert_eq!(rt.state.camera.offset, [offset[0] + 20., offset[1] + 30.]);
    for (n, zoom) in [("1", Some(1.)), ("0", None)] {
        rt.update(|s, tx| {
            assert!(ui::key(
                s,
                &KeyEvent {
                    key: Key::Text(n.into()),
                    mods: Default::default()
                },
                tx
            ))
        });
        assert_eq!(rt.state.camera.zoom, zoom);
    }
}

#[test]
fn dialog_focus_drop_and_last_request() {
    let mut rt = runtime();
    let press = |key| KeyEvent {
        key,
        mods: Default::default(),
    };
    rt.key(press(Key::Tab));
    rt.frame(0.1);
    assert_eq!(rt.presented_focus_key(), Some("open"));
    rt.key(press(Key::Text(" ".into())));
    rt.frame(0.2);
    assert!(rt.file_dialog().is_some());
    rt.resolve_file_dialog(None).unwrap();
    rt.frame(0.3);
    assert_eq!(rt.presented_focus_key(), Some("open"));
    rt.update(|s, tx| assert!(ui::key(s, &press(Key::Command('o')), tx)));
    rt.frame(0.4);
    rt.resolve_file_dialog(Some("/a.jpg".into())).unwrap();
    rt.frame(0.5);
    // open() absolutizes the path; on Windows "/a.jpg" gains the
    // current drive, so compare against the same absolutization.
    assert_eq!(
        rt.state.pending.as_ref().unwrap().path,
        std::path::absolute("/a.jpg").unwrap()
    );
    rt.state.busy = true;
    rt.drop_files(vec!["/b.png".into()], Some((100., 100.)));
    rt.frame(0.6);
    rt.update(|s, tx| s.finish("/a.jpg".into(), Ok(load::Frame::mock(Pixels::new())), tx));
    assert!(rt.state.picture.is_none());
    assert_eq!(
        rt.state.pending.as_ref().unwrap().path,
        std::path::absolute("/b.png").unwrap()
    );
}

#[test]
fn failures_preserve_picture_and_navigation() {
    let mut rt = runtime();
    rt.update(|s, tx| s.finish("good".into(), Ok(load::Frame::mock(Pixels::new())), tx));
    for why in [Failure::Damaged, Failure::Permission, Failure::Unsupported] {
        rt.update(|s, tx| s.finish("bad".into(), Err(why), tx));
        assert_eq!(rt.state.picture.as_ref().unwrap().0, Path::new("good"));
        assert!(rt.state.failure.is_some());
        rt.state.navigate(true);
        assert_eq!(rt.state.pending.take().unwrap().path, Path::new("bad"));
    }
    rt.update(|s, tx| s.finish("again".into(), Ok(load::Frame::mock(Pixels::new())), tx));
    assert_eq!(rt.state.picture.unwrap().0, Path::new("again"));
}

#[test]
fn folder_and_decoding() {
    let dir = std::env::temp_dir().join(format!("marco-test-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let a = dir.join("a2.png");
    let b = dir.join("A10.JPG");
    let c = dir.join("a100.webp");
    let image = image::RgbaImage::from_pixel(3, 2, image::Rgba([1, 2, 3, 100]));
    image.save(&a).unwrap();
    image.save(&c).unwrap();
    image::DynamicImage::ImageRgba8(image)
        .to_rgb8()
        .save(&b)
        .unwrap();
    // JPEG APP1 Exif: little-endian IFD0, orientation = 6.
    let mut jpg = fs::read(&b).unwrap();
    jpg.splice(2..2,*b"\xff\xe1\x00\x22Exif\0\0II\x2a\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x06\0\0\0\0\0\0\0");
    fs::write(&b, jpg).unwrap();
    fs::write(dir.join("a4.txt"), "text").unwrap();
    assert_eq!(load::neighbor(&a, true), Ok(b.clone()));
    assert_eq!(load::neighbor(&c, false), Ok(b.clone()));
    assert_eq!(load::neighbor(&a, false), Err(Failure::End));
    assert_eq!(load::neighbor(&c, true), Err(Failure::End));
    assert_eq!(load::decode(&a).unwrap().rgba()[3], 100);
    assert_eq!(load::decode(&c).unwrap().size(), (3, 2));
    assert_eq!(load::decode(&b).unwrap().size(), (2, 3));
    let bytes = fs::read(&b).unwrap();
    fs::write(&b, &bytes[..bytes.len() - 2]).unwrap();
    assert!(matches!(load::decode(&b), Err(Failure::Damaged)));
    fs::remove_file(&b).unwrap();
    assert_eq!(load::neighbor(&a, true), Ok(c));
    fs::write(&a, &fs::read(&a).unwrap()[..45]).unwrap();
    assert!(matches!(load::decode(&a), Err(Failure::Damaged)));
    fs::write(&a, "text").unwrap();
    assert!(matches!(load::decode(&a), Err(Failure::Unsupported)));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn narrow_toolbar_and_languages() {
    let mut rt = runtime();
    for scale in [1., 1.25, 2.] {
        rt.set_viewport((360., 320.), scale);
        rt.frame(1.);
        for key in [
            "open", "prev", "next", "fit", "actual", "full", "ocr", "settings",
        ] {
            let ([x, y, w, h], _) = rt.presented(key).unwrap();
            assert!(
                x >= 0. && x + w <= 360. && y >= 0. && y + h <= 52.,
                "{key} {x} {y} {w} {h}"
            );
        }
        assert!(rt.presented("settings-panel").is_none());
    }
    // Theme and language moved into the settings panel (gear):
    // the bar carries only the gear, while the OCR ("Texto")
    // button remains.
    assert!(rt.presented("settings").is_some());
    assert!(rt.presented("ocr").is_some());
}

#[test]
fn jpeg_pixels_match_reference_including_gray_and_odd_sizes() {
    for (width, height) in [(1, 1), (15, 17), (33, 29), (192, 101)] {
        let color = image::RgbImage::from_fn(width, height, |x, y| {
            image::Rgb([(x * 21) as u8, (y * 37) as u8, (x ^ y) as u8])
        });
        let color = image::DynamicImage::ImageRgb8(color);
        for picture in [color.grayscale(), color] {
            let mut output = std::io::Cursor::new(Vec::new());
            picture
                .write_to(&mut output, image::ImageFormat::Jpeg)
                .unwrap();
            let bytes = output.into_inner();
            let expected = image::load_from_memory(&bytes).unwrap().into_rgba8();
            let pixels = load::jpeg(&bytes).unwrap();
            assert_eq!(pixels.size(), (width, height));
            let actual = pixels.rgba();
            assert_eq!(actual.len(), expected.len());
            assert!(
                actual == expected.into_raw(),
                "JPEG mismatch {width}x{height}: {:?}",
                picture.color()
            );
        }
    }
}

#[test]
fn more_formats_and_rgb_png() {
    let dir = std::env::temp_dir().join(format!("marco-formats-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let rgb = image::RgbImage::from_fn(17, 7, |x, y| image::Rgb([x as u8, y as u8, 201]));
    let expected = image::DynamicImage::ImageRgb8(rgb.clone()).into_rgba8();
    let mut previous = dir.join("0.jpg");
    for (i, ext) in ["png", "bmp", "gif", "ico", "tiff", "ppm"]
        .iter()
        .enumerate()
    {
        let path = dir.join(format!("{}.{ext}", i + 1));
        if *ext == "ico" {
            // The ICO decoder expects embedded PNG icons with an alpha channel.
            expected.save(&path).unwrap();
        } else {
            rgb.save(&path).unwrap();
        }
        assert_eq!(load::neighbor(&previous, true), Ok(path.clone()));
        let pixels = load::decode(&path).unwrap_or_else(|e| panic!("{ext}: {e:?}"));
        assert_eq!(pixels.size(), (17, 7));
        assert_eq!(pixels.rgba(), expected.as_raw().as_slice(), "{ext}");
        previous = path;
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn previous_frame_revalidates_the_open_file() {
    let dir = std::env::temp_dir().join(format!("marco-cache-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("1.png");
    let other = dir.join("2.png");
    let save = |path: &Path, red| {
        image::RgbaImage::from_pixel(3, 2, image::Rgba([red, 0, 0, 255]))
            .save(path)
            .unwrap()
    };
    save(&path, 1);
    let first = load::read(&path, None).unwrap();
    let signature = first.pixels.signature();
    let hit = load::read(&path, Some(first)).unwrap();
    assert_eq!(hit.pixels.signature(), signature);

    save(&other, 2);
    fs::rename(&other, &path).unwrap();
    // On Windows the reuse check rests on length + modification time, and
    // two quick saves can share one timestamp tick; stamp the replacement
    // with a clearly later time, as an editor saving the file would.
    let file = fs::OpenOptions::new().write(true).open(&path).unwrap();
    file.set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(2))
        .unwrap();
    let replacement = load::read(&path, Some(hit)).unwrap();
    assert_eq!(replacement.pixels.rgba()[0], 2);
    fs::write(&path, "broken").unwrap();
    assert!(matches!(
        load::read(&path, Some(replacement)),
        Err(Failure::Unsupported)
    ));
    save(&path, 3);
    let restored = load::read(&path, None).unwrap();
    fs::remove_file(&path).unwrap();
    assert!(matches!(
        load::read(&path, Some(restored)),
        Err(Failure::Missing)
    ));
    fs::remove_dir(dir).unwrap();
}

#[test]
fn ocr_extracts_spanish_text_and_repairs_extract() {
    let dir = std::env::temp_dir().join(format!("marco-ocr-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let data = ocr::ensure_tessdata(&dir).unwrap();
    for name in ["spa.traineddata", "eng.traineddata"] {
        assert!(data.join(name).is_file(), "{name}");
    }
    // A corrupt extract is detected by hash and replaced on the next use.
    fs::write(data.join("spa.traineddata"), "broken").unwrap();
    ocr::ensure_tessdata(&dir).unwrap();
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ocr-es.png");
    let pixels = load::decode(&fixture).unwrap();
    let (width, height) = pixels.size();
    let text = ocr::recognize_in(&pixels.rgba(), width, height, &dir).unwrap();
    for expected in ["Hola", "niño", "España", "café"] {
        assert!(
            text.text.contains(expected),
            "missing {expected:?} in {text:?}"
        );
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn ocr_panel_copy_and_stale_result() {
    let mut rt = runtime();
    let board = rune::clipboard::memory();
    rt.use_clipboard(&board);
    rt.update(|s, tx| {
        s.finish(
            "texto.png".into(),
            Ok(load::Frame::mock(Pixels::from_rgba(4, 2, vec![255; 32]))),
            tx,
        )
    });
    rt.frame(0.1);
    // Without an app handle the worker cannot start; the panel reports it.
    rt.click("ocr");
    rt.frame(0.2);
    assert!(rt.presented("ocr-panel").is_some());
    assert_eq!(
        rt.state.ocr.as_ref().unwrap().failure,
        Some(ocr::OcrError::Engine)
    );
    // A result for the current picture fills the panel.
    let generation = rt.state.generation;
    rt.state.ocr = Some(OcrPanel {
        running: true,
        ..Default::default()
    });
    rt.state.ocr_in_flight = true;
    rt.state.finish_ocr(
        generation,
        Ok(ocr::Document::from_tsv(
            "5\t1\t1\t1\t1\t1\t0\t0\t2\t2\t90\tHola\n5\t1\t1\t1\t1\t2\t2\t0\t2\t2\t95\tniño",
        )
        .into()),
    );
    assert_eq!(
        rt.state
            .ocr
            .as_ref()
            .unwrap()
            .text
            .as_deref()
            .map(|d| d.text.as_str()),
        Some("Hola niño")
    );
    rt.frame(0.3);
    rt.click("ocr-copy-all");
    rt.frame(0.4);
    assert_eq!(
        board.text().as_deref().map(String::as_str),
        Some("Hola niño")
    );
    assert!(rt.state.ocr.as_ref().unwrap().copied);
    // Changing picture bumps the generation and clears the panel; a late
    // result for the old picture is discarded.
    rt.update(|s, tx| {
        s.finish(
            "otra.png".into(),
            Ok(load::Frame::mock(Pixels::from_rgba(4, 2, vec![255; 32]))),
            tx,
        )
    });
    assert!(rt.state.ocr.is_none());
    rt.state.finish_ocr(generation, Ok(Default::default()));
    assert!(rt.state.ocr.is_none());
    assert!(!rt.state.ocr_in_flight);
}

#[test]
fn settings_opens_separate_window_not_bar_panel() {
    let mut rt = runtime();
    rt.update(|s, tx| {
        s.finish(
            "texto.png".into(),
            Ok(load::Frame::mock(Pixels::from_rgba(4, 2, vec![255; 32]))),
            tx,
        )
    });
    rt.frame(0.1);
    // No theme/language controls or panel in the main window: only
    // the gear. Without a settings handle (tests) clicking it is a
    // no-op here; the window itself is covered below.
    for key in [
        "theme",
        "lang",
        "settings-panel",
        "settings-lang",
        "settings-theme",
        "ocr-lang-es",
        "ocr-lang-en",
        "ocr-lang-both",
        "update-check",
        "update-auto",
        "settings-updates-hint",
        "update-phase",
    ] {
        assert!(rt.presented(key).is_none(), "{key} must not exist");
    }
    assert!(rt.presented("settings").is_some());
    assert!(rt.presented("ocr").is_some());
    rt.click("settings");
    rt.frame(0.2);
    assert!(rt.presented("settings-panel").is_none());
}

#[test]
fn settings_window_selects_theme_and_language() {
    let mut rt = Runtime::new(
        settings_ui::SettingsWindow::new(None, None, true, None),
        settings_ui::view,
        (720., 520.),
        Env::new(true, 1.),
    );

    rt.frame(0.);
    assert!(rt.presented("settings-lang-value").is_some());
    assert!(rt.presented("settings-theme-value").is_some());
    rt.click("settings-theme-value");
    rt.frame(0.1);
    assert!(rt.presented("settings-theme-popup").is_some());
    assert!(rt.presented("settings-theme-option-2").is_some());
    rt.click("settings-theme-option-2");
    rt.frame(0.2);
    assert_eq!(rt.state.dark, Some(false));
    rt.frame(0.2);
    rt.frame(0.2);
    assert!(rt.presented("settings-theme-popup").is_none());
    rt.click("settings-lang-value");
    rt.frame(0.3);
    assert!(rt.presented("settings-lang-popup").is_some());
    rt.click("settings-lang-option-1");
    rt.frame(0.4);
    assert!(!rt.state.spanish);
    rt.frame(0.2);
    rt.frame(0.2);
    assert!(rt.presented("settings-lang-popup").is_none());
    rt.click("settings-theme-value");
    rt.frame(0.5);
    assert!(rt.presented("settings-theme-popup").is_some());
    rt.key(KeyEvent {
        key: Key::Escape,
        mods: Default::default(),
    });
    rt.frame(0.6);
    rt.frame(0.2);
    rt.frame(0.2);
    assert!(rt.presented("settings-theme-popup").is_none());
    assert_eq!(rt.state.dark, Some(false));
}

#[test]
fn select_words_on_image_and_copy_in_place() {
    let mut rt = runtime();
    let board = rune::clipboard::memory();
    rt.use_clipboard(&board);
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ocr-es.png");
    let pixels = load::decode(&path).unwrap();
    let (width, height) = pixels.size();
    let dir = std::env::temp_dir().join(format!("marco-select-{}", std::process::id()));
    let doc = ocr::recognize_in(&pixels.rgba(), width, height, &dir).unwrap();
    fs::remove_dir_all(dir).unwrap();
    rt.update(|s, tx| s.finish(path, Ok(load::Frame::mock(pixels)), tx));
    rt.frame(0.1);
    let image = rt.presented("image").unwrap().0;
    rt.state.ocr = Some(OcrPanel {
        text: Some(doc.clone()),
        ..Default::default()
    });
    rt.frame(0.2);
    assert_eq!(image, rt.presented("image").unwrap().0);
    for (n, scale) in [1.25, 1., 2.].into_iter().enumerate() {
        rt.set_viewport((360., 320.), scale);
        let now = 1. + n as f64;
        rt.frame(now);
        rt.wheel_event(WheelEvent::new(0., 30.).at(180., 169.));
        rt.frame(now + 0.1);
        let [left, top, w, h] = rt.presented("image").unwrap().0;
        let center = |i: usize| {
            let [x, y, a, b] = doc.words[i].bounds;
            (
                left + (x + a / 2.) * w / width as f32,
                top + (y + b / 2.) * h / height as f32,
            )
        };
        let (x, y) = center(1);
        let (a, b) = center(0);
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(now + 0.2);
        assert_eq!(rt.state.ocr.as_ref().unwrap().selection, Some((1, 1)));
        rt.pointer_down(x, y);
        rt.pointer_move(a, b);
        rt.pointer_up(a, b);
        rt.frame(now + 0.3);
        assert_eq!(rt.state.ocr.as_ref().unwrap().selection, Some((1, 0)));
        let before = rt.presented("ocr-copy").unwrap().0;
        rt.click("ocr-copy");
        rt.frame(now + 0.4);
        assert_eq!(
            board.text().as_deref().map(String::as_str),
            Some(doc.selected(Some((0, 1))))
        );
        assert_eq!(before, rt.presented("ocr-copy").unwrap().0);
        assert!(rt.state.ocr.as_ref().unwrap().copied);
        rt.state.camera = Camera::default();
    }
    rt.update(|s, tx| {
        let deadline = s.ocr.as_ref().unwrap().reset_at;
        assert!(!ui::poll(s, deadline - 0.1, tx));
        assert!(ui::poll(s, deadline, tx));
    });
    assert!(!rt.state.ocr.as_ref().unwrap().copied);
}

#[test]
fn ocr_context_shortcut_and_transcript() {
    let mut rt = runtime();
    rt.on_key = Some(ui::key);
    let board = rune::clipboard::memory();
    rt.use_clipboard(&board);
    let doc = ocr::Document::from_tsv(
        "5\t1\t1\t1\t1\t1\t50\t30\t60\t25\t90\tHola\n5\t1\t1\t1\t1\t2\t120\t30\t60\t25\t95\tniño\n5\t1\t1\t1\t2\t1\t50\t80\t100\t25\t95\tEspaña",
    );
    rt.update(|s, tx| {
        s.finish(
            "demo.png".into(),
            Ok(load::Frame::mock(Pixels::from_rgba(
                300,
                150,
                vec![255; 180000],
            ))),
            tx,
        )
    });
    rt.state.ocr = Some(OcrPanel {
        text: Some(doc.into()),
        ..Default::default()
    });
    rt.frame(0.1);
    let cmd = || KeyEvent {
        key: Key::Command('c'),
        mods: rune::Mods {
            cmd: true,
            ..Default::default()
        },
    };
    let esc = || KeyEvent {
        key: Key::Escape,
        mods: Default::default(),
    };
    let [left, top, _, _] = rt.presented("image").unwrap().0;
    let (x, y) = (left + 60., top + 32.);
    rt.pointer_down(x, y);
    rt.pointer_move(x + 60., y);
    rt.pointer_up(x + 60., y);
    rt.frame(0.1);
    rt.secondary_down(x, y);
    rt.secondary_up(x, y);
    rt.frame(0.1);
    assert!(rt.presented("menu-copy").is_some());
    rt.click("menu-copy");
    rt.frame(0.1);
    assert!(rt.state.ocr.as_ref().unwrap().menu.is_none());
    assert_eq!(
        board.text().as_deref().map(String::as_str),
        Some("Hola niño")
    );
    rt.click("ocr-copy-all");
    rt.frame(0.1);
    assert_eq!(
        board.text().as_deref().map(String::as_str),
        Some("Hola niño\nEspaña")
    );
    assert!(rt.state.ocr.as_ref().unwrap().copied_all);
    rt.key(cmd());
    rt.frame(0.1);
    rt.frame(0.1); // Commit the clipboard acknowledgement.
    assert_eq!(
        board.text().as_deref().map(String::as_str),
        Some("Hola niño")
    );
    rt.secondary_down(352., 266.);
    rt.secondary_up(352., 266.);
    rt.frame(0.1);
    let [x, y, w, h] = rt.presented("ocr-menu").unwrap().0;
    assert!(x + w <= 360. && y + h <= 320.);
    rt.key(esc());
    rt.frame(0.1);
    assert!(rt.state.ocr.as_ref().unwrap().menu.is_none());
    rt.click("ocr-toggle");
    rt.frame(0.1);
    let [x, y, _, _] = rt.presented("ocr-text").unwrap().0;
    rt.pointer_down(x + 1., y + 8.);
    rt.pointer_move(x + 31., y + 8.);
    rt.pointer_up(x + 31., y + 8.);
    rt.frame(0.1);
    let selection = rt
        .state
        .ocr
        .as_ref()
        .unwrap()
        .selected_text()
        .unwrap()
        .to_owned();
    assert!(
        selection.starts_with("Hol") && !selection.contains("niño"),
        "{selection}"
    );
    rt.secondary_down(x + 8., y + 8.);
    rt.secondary_up(x + 8., y + 8.);
    rt.frame(0.1);
    assert!(rt.state.ocr.as_ref().unwrap().menu.is_some());
    rt.click("menu-copy");
    rt.frame(0.1);
    assert_eq!(
        board.text().as_deref().map(String::as_str),
        Some(selection.as_str())
    );
    rt.click("ocr-copy");
    rt.frame(0.1);
    assert_eq!(
        board.text().as_deref().map(String::as_str),
        Some(selection.as_str())
    );
    rt.click("ocr-copy-all");
    rt.frame(0.1);
    assert_eq!(
        board.text().as_deref().map(String::as_str),
        Some("Hola niño\nEspaña")
    );
    rt.key(cmd());
    rt.frame(0.1);
    rt.frame(0.1); // Commit the clipboard acknowledgement.
    assert_eq!(
        board.text().as_deref().map(String::as_str),
        Some(selection.as_str())
    );
    assert!(!rt.state.ocr.as_ref().unwrap().copied_all);
    rt.key(esc());
    rt.frame(0.1);
    assert!(!rt.state.ocr.as_ref().unwrap().expanded);
    assert!(rt.state.ocr.is_some());
}
#[test]
fn transcript_scrolls_without_zooming() {
    let mut rt = runtime();
    let tsv = (1..=64)
        .map(|i| format!("5\t1\t1\t1\t{i}\t1\t2\t2\t4\t4\t90\tTexto {i}"))
        .collect::<Vec<_>>()
        .join("\n");
    rt.update(|s, tx| {
        s.finish(
            "demo.png".into(),
            Ok(load::Frame::mock(Pixels::from_rgba(4, 2, vec![255; 32]))),
            tx,
        );
        s.ocr = Some(OcrPanel {
            expanded: true,
            text: Some(ocr::Document::from_tsv(&tsv).into()),
            ..Default::default()
        });
    });
    rt.frame(0.1);
    let [x, y, _, _] = rt.presented("ocr-text").unwrap().0;
    rt.wheel_event(WheelEvent::new(0., -140.).at(x + 20., y + 18.));
    rt.frame(0.2);
    rt.frame(0.3);
    assert!(rt.presented("ocr-text").unwrap().0[1] < y);
    assert!(rt.state.camera.zoom.is_none());
}

#[test]
fn text_bar_buttons_keep_their_margin() {
    let mut rt = runtime();
    rt.update(|s, _| {
        s.ocr = Some(OcrPanel {
            text: Some(ocr::Recognition::default()),
            ..Default::default()
        })
    });
    rt.frame(0.1);
    for key in ["ocr-toggle", "ocr-copy-all", "ocr-close"] {
        let [_, y, _, h] = rt.presented(key).unwrap().0;
        // The window is 320 points tall: at least 8 points stay under and over the button.
        assert!(y + h <= 312. && y >= 320. - 46. + 8., "{key}: {y} {h}");
    }
}
