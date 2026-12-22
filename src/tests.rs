use crate::{
    dictionary::Dictionary,
    generator::Generator,
    options::{Limits, Options, Position, Style},
    storage::Preferences,
};
use std::{fs, io, sync::LazyLock};

static DICTIONARY: LazyLock<Dictionary> =
    LazyLock::new(|| Dictionary::load().expect("embedded dictionaries must load"));

fn assert_batch(options: &Options) {
    let generator = Generator::new(options, &DICTIONARY).unwrap();
    let output = generator.generate();
    assert_eq!(output.lines().count(), options.count);
    for password in output.lines() {
        generator.check(password).unwrap();
    }
}

#[test]
fn all_styles_and_placements_round_trip() {
    use Position::*;
    let positions = [Left, Center, Right, Random];
    for style in [
        Style::PopularWords,
        Style::AllWords,
        Style::ReadableNonsense,
        Style::Unreadable,
    ] {
        for number_position in positions {
            for special_position in positions {
                assert_batch(&Options {
                    style,
                    number_position,
                    special_position,
                    numbers: Limits(1, 4),
                    specials: Limits(1, 3),
                    uppercase: Limits(2, 3),
                    symbols: "#!£".into(),
                    ..Options::default()
                });
            }
        }
    }
}

#[test]
fn checks_dictionary_case_counts_and_positions() {
    let options = Options {
        style: Style::PopularWords,
        length: Limits(10, 20),
        number_position: Position::Left,
        special_position: Position::Right,
        symbols: "!".into(),
        ..Options::default()
    };
    let generator = Generator::new(&options, &DICTIONARY).unwrap();
    assert!(generator.check("12AppleTiger!").is_ok());
    for password in [
        "12AppleTiger@",
        "Apple12Tiger!",
        "12Apple!Tiger",
        "12appleTiger!",
        "12AppleQqqqq!",
        "12AppleTiger",
        "12AppleTiger!!",
        "1AppleTiger!",
        "",
    ] {
        assert!(generator.check(password).is_err());
    }
}

fn single_word(length: usize) -> Options {
    Options {
        length: Limits(length, length),
        style: Style::AllWords,
        words: Limits(1, 1),
        lowercase: Limits(0, 1024),
        numbers: Limits(0, 0),
        specials: Limits(0, 0),
        symbols: String::new(),
        ..Options::default()
    }
}

#[test]
fn sparse_dictionary_lengths() {
    for n in [1, 2, 5, 10, 27, 31] {
        assert_batch(&single_word(n));
    }
    for n in [26, 30, 32] {
        assert!(Generator::new(&single_word(n), &DICTIONARY).is_err());
    }
}

#[test]
fn shortest_nonsense_is_never_a_word() {
    assert_batch(&Options {
        style: Style::ReadableNonsense,
        ..single_word(3)
    });
}

#[test]
fn invalid_settings_never_reach_generation() {
    let defaults = Options::default();
    for invalid in [
        Options {
            count: 0,
            ..defaults.clone()
        },
        Options {
            count: 10001,
            ..defaults.clone()
        },
        Options {
            numbers: Limits(3, 2),
            ..defaults.clone()
        },
        Options {
            length: Limits(0, 5),
            ..defaults.clone()
        },
        Options {
            length: Limits(500, 600),
            ..defaults.clone()
        },
        Options {
            lowercase: Limits(1025, 1024),
            ..defaults.clone()
        },
        Options {
            uppercase: Limits(1, 1),
            ..defaults.clone()
        },
        Options {
            specials: Limits(30, 50),
            ..defaults.clone()
        },
        Options {
            words: Limits(0, 1),
            ..defaults.clone()
        },
    ] {
        assert!(Generator::new(&invalid, &DICTIONARY).is_err());
    }
    for symbols in ["", " ", "4", "A", "!a", "\n", "😀"] {
        let invalid = Options {
            symbols: symbols.into(),
            ..defaults.clone()
        };
        assert!(Generator::new(&invalid, &DICTIONARY).is_err());
    }
}

#[test]
fn optional_symbols_and_letterless_passwords() {
    assert_batch(&Options {
        specials: Limits(0, 3),
        symbols: String::new(),
        ..Options::default()
    });
    assert_batch(&Options {
        style: Style::Unreadable,
        uppercase: Limits(0, 0),
        lowercase: Limits(0, 1024),
        length: Limits(3, 3),
        ..Options::default()
    });
}

#[test]
fn centered_groups_share_one_gap() {
    let options = Options {
        style: Style::Unreadable,
        length: Limits(9, 9),
        uppercase: Limits(2, 2),
        lowercase: Limits(4, 1024),
        number_position: Position::Center,
        special_position: Position::Center,
        symbols: "!".into(),
        ..Options::default()
    };
    let generator = Generator::new(&options, &DICTIONARY).unwrap();
    for password in generator.generate().lines() {
        assert!(password[3..5].bytes().all(|c| c.is_ascii_digit()));
        assert_eq!(&password[5..6], "!");
        generator.check(password).unwrap();
    }
}

#[test]
fn settings_round_trip_and_reject_bad_files() -> io::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("prefs/settings.json");
    let mut prefs = Preferences::load(&path, &DICTIONARY)?;
    assert_eq!(prefs, Preferences::default());
    prefs.save(&path)?;
    prefs.dark = true;
    prefs.options.count = 10;
    prefs.save(&path)?;
    assert_eq!(Preferences::load(&path, &DICTIONARY)?, prefs);
    prefs.options.count = 0;
    prefs.save(&path)?;
    assert!(Preferences::load(&path, &DICTIONARY).is_err());
    fs::write(&path, "{")?;
    assert!(Preferences::load(&path, &DICTIONARY).is_err());
    Ok(())
}

#[test]
fn test_error_menu_only_appears_under_rust_rover() {
    let item = r#"data-action="TestErrorDialog""#;
    assert!(crate::application_html(true).contains(item));
    assert!(!crate::application_html(false).contains(item));
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires a Wayland display"]
fn wayland_titlebar_accepts_button_clicks() {
    use gtk::prelude::*;
    use tao::platform::unix::{
        EventLoopBuilderExtUnix, EventLoopWindowTargetExtUnix, WindowExtUnix,
    };

    let events = tao::event_loop::EventLoopBuilder::with_user_event()
        .with_any_thread(true)
        .build();
    assert!(events.is_wayland());
    let window = crate::window(&events).unwrap();
    let titlebar = window.gtk_window().titlebar().expect("Wayland title bar");
    if let Some(wrapper) = titlebar.downcast_ref::<gtk::EventBox>() {
        assert!(
            !wrapper.is_above_child(),
            "Title bar intercepts button clicks"
        );
    }
}

#[test]
fn checker_distinguishes_case_word_and_syllable_errors() {
    let options = Options {
        length: Limits(10, 20),
        ..Default::default()
    };
    let generator = Generator::new(&options, &DICTIONARY).unwrap();
    for (candidate, error) in [
        (
            "12appletiger!",
            "Uppercase count is outside the selected range.",
        ),
        ("12APPLETIGER!", "Too few lowercase letters."),
        ("12Appletiger!", "Word count is outside the selected range."),
        (
            "12QqqqqBaba!",
            "A word does not match the selected word style.",
        ),
    ] {
        assert_eq!(generator.check(candidate), Err(error));
    }
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires a private Xvfb display and clipboard"]
fn native_window_and_webview() {
    use crate::{
        desktop::{Message, Platform},
        diagnostics::Diagnostics,
        dispatch,
    };
    use tao::{event::Event, event_loop::ControlFlow, platform::unix::EventLoopBuilderExtUnix};
    assert_eq!(
        std::env::var("STINGRAY_PRIVATE_DISPLAY").as_deref(),
        Ok("1"),
        "Use the coverage script to isolate the clipboard and settings"
    );
    use tao::platform::run_return::EventLoopExtRunReturn;
    let mut events = tao::event_loop::EventLoopBuilder::with_user_event()
        .with_any_thread(true)
        .build();
    let mut app = crate::create_desktop(&events, Diagnostics::for_test()).unwrap();
    let mut ready = false;
    let mut exited = false;
    events.run_return(|event, _, flow| {
        let opening = matches!(event, Event::UserEvent(Message::Ready));
        let closing = matches!(event, Event::UserEvent(Message::Exit));
        dispatch(&mut app, event, flow);
        if opening {
            ready = true;
            assert_eq!(*flow, ControlFlow::Wait);
            assert!(app.platform.window.is_visible());
            assert!(app.platform.copy("clipboard sample"));
            assert_eq!(
                app.platform.clipboard.as_mut().unwrap().get_text().unwrap(),
                "clipboard sample"
            );
            app.platform.post_message()(Message::Exit);
        }
        if closing {
            exited = *flow == ControlFlow::Exit;
        }
    });
    assert!(ready && exited);
    assert!(crate::storage::settings_path().unwrap().is_file());
}

#[test]
fn startup_dialog_explains_shutdown_before_the_diagnostic_report() {
    let mut log = crate::diagnostics::Diagnostics::for_test();
    let report = crate::startup_report(&mut log, crate::Failure::new("Window unavailable"));
    assert!(report.starts_with(
        "Window unavailable\nThe application needs to close.\n\n## Application Information"
    ));
    assert!(report.contains("Current Operation: Starting application"));
    assert!(report.contains("Fatal Error: true"));
}

#[test]
fn lowercase_maximum_applies_to_all_styles() {
    for style in [
        Style::Unreadable,
        Style::PopularWords,
        Style::AllWords,
        Style::ReadableNonsense,
    ] {
        let options = Options {
            style,
            length: Limits(10, 20),
            lowercase: Limits(8, 8),
            words: Limits(2, 2),
            ..Options::default()
        };
        assert_batch(&options);
        let generator = Generator::new(&options, &DICTIONARY).unwrap();
        assert_eq!(
            generator.check("12AppleTigers!"),
            Err("Too many lowercase letters.")
        );
        let impossible = Options {
            uppercase: Limits(2, 2),
            length: Limits(14, 14),
            ..options
        };
        assert!(Generator::new(&impossible, &DICTIONARY).is_err());
    }
}

#[test]
fn legacy_lowercase_setting_and_validation_boundaries() {
    let mut saved = serde_json::to_value(Options::default()).unwrap();
    saved["lowercase"] = 3.into();
    let mut options: Options = serde_json::from_value(saved).unwrap();
    assert_eq!(options.lowercase, Limits(3, 1024));
    options.symbols = "!".repeat(256);
    options.count = 10000;
    options.validate().unwrap();
    options.symbols.push('!');
    assert!(options.validate().is_err());
    options.symbols.pop();
    options.lowercase = Limits(0, 1025);
    assert_eq!(
        options.validate().unwrap_err(),
        "Maximum Lowercase Letters must be between 0 and 1024."
    );
    options.lowercase = Limits(1, 0);
    assert_eq!(
        options.validate().unwrap_err(),
        "Minimum Lowercase Letters must be less than or equal to the Maximum Lowercase Letters."
    );
}
