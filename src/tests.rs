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
            "open", "prev", "next", "fit", "actual", "full", "ocr", "theme", "lang", "settings",
        ] {
            let ([x, y, w, h], _) = rt.presented(key).unwrap();
            assert!(
                x >= 0. && x + w <= 360. && y >= 0. && y + h <= 52.,
                "{key} {x} {y} {w} {h}"
            );
        }
        let old = rt.state.spanish;
        rt.click("lang");
        rt.frame(1.1);
        assert_ne!(old, rt.state.spanish);
    }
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
        assert!(text.contains(expected), "missing {expected:?} in {text:?}");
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
    rt.state.ocr_in_flight = Some(OcrLangs::Both);
    rt.state
        .finish_ocr(generation, OcrLangs::Both, Ok("Hola niño".into()));
    assert_eq!(
        rt.state.ocr.as_ref().unwrap().text.as_deref(),
        Some("Hola niño")
    );
    rt.frame(0.3);
    rt.click("ocr-copy");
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
    rt.state
        .finish_ocr(generation, OcrLangs::Both, Ok("viejo".into()));
    assert!(rt.state.ocr.is_none());
    assert_eq!(rt.state.ocr_in_flight, None);
}

#[test]
fn settings_popover_and_ocr_language_switch() {
    let mut rt = runtime();
    rt.update(|s, tx| {
        s.finish(
            "texto.png".into(),
            Ok(load::Frame::mock(Pixels::from_rgba(4, 2, vec![255; 32]))),
            tx,
        )
    });
    rt.frame(0.1);
    assert!(rt.presented("settings-panel").is_none());
    rt.click("settings");
    rt.frame(0.2);
    assert!(rt.presented("settings-panel").is_some());
    // A source build has no updater configured: the hint replaces the
    // check/automatic controls (same gate as Cacharrito).
    assert!(rt.presented("settings-updates-hint").is_some());
    // Switching the OCR language set applies immediately in state.
    rt.click("ocr-lang-en");
    rt.frame(0.3);
    assert_eq!(rt.state.ocr_langs, OcrLangs::En);
    // A reply for the abandoned Both set is dropped whole, and a reply
    // for the current selection fills the panel.
    rt.state.ocr = Some(OcrPanel {
        running: true,
        ..Default::default()
    });
    rt.state.ocr_in_flight = Some(OcrLangs::Both);
    let generation = rt.state.generation;
    rt.state
        .finish_ocr(generation, OcrLangs::Both, Ok("stale".into()));
    assert_eq!(rt.state.ocr.as_ref().unwrap().text, None);
    assert_eq!(rt.state.ocr_in_flight, None);
    rt.state.ocr_in_flight = Some(OcrLangs::En);
    rt.state
        .finish_ocr(generation, OcrLangs::En, Ok("Hello".into()));
    assert_eq!(
        rt.state.ocr.as_ref().unwrap().text.as_deref(),
        Some("Hello")
    );
    assert_eq!(rt.state.ocr_in_flight, None);
    // Escape closes the popover instead of touching full screen.
    rt.update(|s, tx| {
        assert!(ui::key(
            s,
            &KeyEvent {
                key: Key::Escape,
                mods: Default::default()
            },
            tx
        ))
    });
    assert!(!rt.state.settings_open);
}
