#![allow(non_snake_case)]

use crate::{
    dictionary::Dictionary,
    generator::Generator,
    options::{Limits, Options, Position, Style},
    storage::Preferences,
};
use std::{fs, io, sync::LazyLock};

static DICTIONARY: LazyLock<Dictionary> =
    LazyLock::new(|| Dictionary::load().expect("embedded dictionaries must load"));

fn assert_batch(generator: &Generator, output: &str, count: usize) {
    assert_eq!(output.lines().count(), count);
    for password in output.lines() {
        generator.check(password).unwrap();
    }
}

fn assert_generation_performance(style: Style) {
    // Arrange
    let options = Options {
        count: 10_000,
        style,
        ..Options::default()
    };
    let dictionary = LazyLock::force(&DICTIONARY);

    // Act
    let start = std::time::Instant::now();
    let generator = Generator::new(&options, dictionary).unwrap();
    let output = generator.generate();
    let elapsed = start.elapsed();

    // Assert
    println!(
        "{style:?} generated {} passwords in {elapsed:?}",
        options.count
    );
    assert_batch(&generator, &output, options.count);
    assert!(
        elapsed < std::time::Duration::from_secs(1),
        "{style:?} took {elapsed:?} to generate 10,000 passwords"
    );
}

#[test]
fn Should_Generate_10000_AllWords_Passwords_In_Under_One_Second() {
    assert_generation_performance(Style::AllWords);
}

#[test]
fn Should_Generate_10000_PopularWords_Passwords_In_Under_One_Second() {
    assert_generation_performance(Style::PopularWords);
}

#[test]
fn Should_Generate_10000_ReadableNonsense_Passwords_In_Under_One_Second() {
    assert_generation_performance(Style::ReadableNonsense);
}

#[test]
fn Should_Generate_10000_Unreadable_Passwords_In_Under_One_Second() {
    assert_generation_performance(Style::Unreadable);
}

/// Checks each combination of style, digit placement and symbol placement.
#[test]
fn Should_Generate_Valid_Passwords_For_All_Styles_And_Positions() {
    // Arrange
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
                let options = Options {
                    style,
                    number_position,
                    special_position,
                    numbers: Limits(1, 4),
                    specials: Limits(1, 3),
                    uppercase: Limits(2, 3),
                    symbols: "#!£".into(),
                    ..Options::default()
                };
                let generator = Generator::new(&options, &DICTIONARY).unwrap();

                // Act
                let output = generator.generate();

                // Assert
                assert_batch(&generator, &output, options.count);
            }
        }
    }
}

/// Checks a valid password and the exact reason each modified candidate fails.
#[test]
fn Should_Identify_The_Failed_Dictionary_Password_Rule() {
    // Arrange
    let options = Options {
        style: Style::PopularWords,
        length: Limits(10, 20),
        number_position: Position::Left,
        special_position: Position::Right,
        symbols: "!".into(),
        ..Options::default()
    };
    let generator = Generator::new(&options, &DICTIONARY).unwrap();
    let length = Err("Password length is outside the selected range.");
    let numbers = Err("Number count is outside the selected range.");
    let symbols = Err("Special character count is outside the selected range.");
    let cases = [
        ("12AppleTiger!", Ok(())),
        (
            "12AppleTiger@",
            Err("The password contains a character outside the allowed set."),
        ),
        ("Apple12Tiger!", Err("Check the number position.")),
        (
            "12Apple!Tiger",
            Err("Check the special character position."),
        ),
        (
            "12appleTiger!",
            Err("Each word must start with a capital letter."),
        ),
        (
            "12AppleQqqqq!",
            Err("A word does not match the selected word style."),
        ),
        ("12AppleTiger", symbols),
        ("12AppleTiger!!", symbols),
        ("1AppleTiger!", numbers),
        ("123AppleTiger!", numbers),
        ("", length),
        ("12AppleTigerAppleTiger!", length),
        (
            "12AppleTigerCatDog!",
            Err("Word count is outside the selected range."),
        ),
    ];

    // Act
    let results = cases.map(|(candidate, _)| generator.check(candidate));

    // Assert
    for ((candidate, expected), actual) in cases.into_iter().zip(results) {
        assert_eq!(actual, expected, "{candidate}");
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

/// Checks generation at available lengths and rejection of missing lengths.
#[test]
fn Should_Respect_Gaps_In_Dictionary_Word_Lengths() {
    // Arrange
    let available = [1, 2, 5, 10, 27, 31].map(single_word);
    let absent = [26, 30, 32].map(single_word);

    // Act
    let rejected = absent
        .each_ref()
        .map(|o| Generator::new(o, &DICTIONARY).is_err());
    for options in &available {
        let generator = Generator::new(options, &DICTIONARY).unwrap();
        let output = generator.generate();

        // Assert
        assert_batch(&generator, &output, options.count);
    }
    assert_eq!(rejected, [true; 3]);
}

/// Checks that the shortest generated nonsense passes the nonword rule.
#[test]
fn Should_Exclude_Dictionary_Words_From_Three_Letter_Nonsense() {
    // Arrange
    let options = Options {
        style: Style::ReadableNonsense,
        ..single_word(3)
    };
    let generator = Generator::new(&options, &DICTIONARY).unwrap();

    // Act
    let output = generator.generate();

    // Assert
    assert_batch(&generator, &output, options.count);
}

/// Generates valid batches with no available symbols or no room for letters.
#[test]
fn Should_Support_Empty_Optional_Symbols_And_Letterless_Passwords() {
    // Arrange
    for options in [
        Options {
            specials: Limits(0, 3),
            symbols: String::new(),
            ..Options::default()
        },
        Options {
            style: Style::Unreadable,
            uppercase: Limits(0, 0),
            lowercase: Limits(0, 1024),
            length: Limits(3, 3),
            ..Options::default()
        },
    ] {
        let generator = Generator::new(&options, &DICTIONARY).unwrap();

        // Act
        let output = generator.generate();

        // Assert
        assert_batch(&generator, &output, options.count);
    }
}

/// Checks that centered digits immediately precede the centered symbol.
#[test]
fn Should_Place_Centered_Digits_And_Symbols_In_One_Gap() {
    // Arrange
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

    // Act
    let output = generator.generate();

    // Assert
    for password in output.lines() {
        assert!(password[3..5].bytes().all(|c| c.is_ascii_digit()));
        assert_eq!(&password[5..6], "!");
        generator.check(password).unwrap();
    }
}

/// Checks missing, replaced, invalid and malformed settings in a private directory.
#[test]
fn Should_Restore_Valid_Preferences_And_Reject_Bad_Files() -> io::Result<()> {
    // Arrange
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("prefs/settings.json");

    // Act
    let initial = Preferences::load(&path, &DICTIONARY)?;
    let mut prefs = Preferences::default();
    prefs.save(&path)?;
    prefs.theme = crate::storage::Theme::Dark;
    prefs.options.count = 10;
    prefs.save(&path)?;
    let restored = Preferences::load(&path, &DICTIONARY)?;
    let expected = Preferences {
        options: prefs.options.clone(),
        theme: prefs.theme,
    };
    prefs.options.count = 0;
    prefs.save(&path)?;
    let invalid = Preferences::load(&path, &DICTIONARY);
    fs::write(&path, "{")?;
    let malformed = Preferences::load(&path, &DICTIONARY);

    // Assert
    assert_eq!(initial, Preferences::default());
    assert_eq!(restored, expected);
    assert_eq!(invalid.unwrap_err().kind(), io::ErrorKind::InvalidData);
    assert!(malformed.is_err());
    Ok(())
}

/// Exercises the shared file across range-based and minimum-only builds.
#[test]
fn Should_Share_Lowercase_Settings_With_Older_Releases() -> io::Result<()> {
    #[derive(serde::Deserialize)]
    struct LegacyOptions {
        lowercase: usize,
    }

    // Arrange
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("settings.json");
    let mut prefs = Preferences::default();
    prefs.options.lowercase = Limits(3, 12);
    prefs.theme = crate::storage::Theme::Dark;
    fs::write(&path, serde_json::to_vec(&prefs)?)?;

    // Act
    let migrated = Preferences::load(&path, &DICTIONARY)?;
    migrated.save(&path)?;
    let saved: serde_json::Value = serde_json::from_slice(&fs::read(&path)?)?;
    let legacy: LegacyOptions = serde_json::from_value(saved["options"].clone())?;
    let restored = Preferences::load(&path, &DICTIONARY)?;

    // Assert
    assert_eq!(migrated, prefs);
    assert_eq!(legacy.lowercase, 3);
    assert_eq!(restored, prefs);
    Ok(())
}

/// Checks the menu markup for both launch contexts.
#[test]
fn Should_Show_The_Test_Error_Menu_Only_In_RustRover() {
    // Arrange
    let item = r#"data-action="TestErrorDialog""#;

    // Act
    let enabled = crate::application_html(true);
    let disabled = crate::application_html(false);

    // Assert
    assert!(enabled.contains(item));
    assert!(!disabled.contains(item));
}

#[cfg(target_os = "linux")]
/// Checks that the title bar wrapper leaves button events to its children.
#[test]
#[ignore = "requires a Wayland display"]
fn Should_Allow_Wayland_Titlebar_Button_Clicks() {
    // Arrange
    use gtk::prelude::*;
    use tao::platform::unix::{
        EventLoopBuilderExtUnix, EventLoopWindowTargetExtUnix, WindowExtUnix,
    };

    let events = tao::event_loop::EventLoopBuilder::with_user_event()
        .with_any_thread(true)
        .with_app_id(crate::linux_identity::NATIVE_ID)
        .build();

    // Act
    let window = crate::window(&events).unwrap();
    // GTK creates its default client-side title bar when the window is shown.
    let native = window.gtk_window();
    native.show();
    let mut header = None;
    native.forall(|child| {
        if let Some(bar) = child.downcast_ref::<gtk::HeaderBar>() {
            header = Some(bar.clone());
        }
    });

    // Assert
    assert!(events.is_wayland());
    assert_eq!(
        native.application().unwrap().application_id().as_deref(),
        Some(crate::linux_identity::NATIVE_ID)
    );
    assert!(native.icon().is_some());
    let header = header.expect("Wayland title bar");
    assert!(header.is_visible() && header.is_sensitive());
    assert!(header.shows_close_button());
}

/// Checks specific validation messages for readable nonsense candidates.
#[test]
fn Should_Distinguish_Case_Word_And_Syllable_Errors() {
    // Arrange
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
        // Act
        let result = generator.check(candidate);

        // Assert
        assert_eq!(result, Err(error));
    }
}

#[cfg(target_os = "linux")]
/// Exercises native startup, clipboard access and settings persistence on a private display.
#[test]
#[ignore = "requires a private Xvfb display and clipboard"]
fn Should_Open_The_Native_Window_And_Exit_After_Ready() {
    // Arrange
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
    let mut ready = None;
    let mut exited = false;

    // Act
    events.run_return(|event, _, flow| {
        let opening = matches!(event, Event::UserEvent(Message::Ready));
        let closing = matches!(event, Event::UserEvent(Message::Exit));
        dispatch(&mut app, event, flow);
        if opening {
            let waiting = *flow == ControlFlow::Wait;
            let visible = app.platform.window.is_visible();
            let copied = app.platform.copy("clipboard sample");
            let text = gtk::gdk::Display::default()
                .and_then(|display| gtk::Clipboard::default(&display))
                .and_then(|clipboard| clipboard.wait_for_text())
                .map(|text| text.to_string());
            ready = Some((waiting, visible, copied, text));
            app.platform.post_message()(Message::Exit);
        }
        if closing {
            exited = *flow == ControlFlow::Exit;
        }
    });

    // Assert
    let (waiting, visible, copied, text) = ready.expect("window became ready");
    assert!(waiting && visible && copied && exited);
    assert_eq!(text.as_deref(), Some("clipboard sample"));
    assert!(crate::storage::settings_path().unwrap().is_file());
}

/// Checks that startup errors explain shutdown and identify the fatal operation.
#[test]
fn Should_Explain_Shutdown_Before_Startup_Diagnostics() {
    // Arrange
    let mut log = crate::diagnostics::Diagnostics::for_test();

    // Act
    let report = crate::startup_report(&mut log, crate::Failure::new("Window unavailable"));

    // Assert
    assert!(report.starts_with(
        "Window unavailable\nThe application needs to close.\n\n## Application Information"
    ));
    assert!(report.contains("Current Operation: Starting application"));
    assert!(report.contains("Fatal Error: true"));
}

/// Checks generation, candidate rejection and infeasible lengths at a fixed lowercase count.
#[test]
fn Should_Enforce_The_Lowercase_Maximum_For_All_Styles() {
    // Arrange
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
        let generator = Generator::new(&options, &DICTIONARY).unwrap();
        let impossible = Options {
            uppercase: Limits(2, 2),
            length: Limits(14, 14),
            ..options.clone()
        };

        // Act
        let output = generator.generate();
        let result = generator.check("12AppleTigers!");
        let rejected = Generator::new(&impossible, &DICTIONARY).is_err();

        // Assert
        assert_batch(&generator, &output, options.count);
        assert_eq!(result, Err("Too many lowercase letters."));
        assert!(rejected);
    }
}

/// Expands a saved scalar minimum into a range with the supported maximum.
#[test]
fn Should_Read_A_Legacy_Lowercase_Minimum() {
    // Arrange
    let mut saved = serde_json::to_value(Options::default()).unwrap();
    saved["lowercase"] = 3.into();

    // Act
    let options: Options = serde_json::from_value(saved).unwrap();

    // Assert
    assert_eq!(options.lowercase, Limits(3, 1024));
}

/// Checks both endpoints and the first invalid batch sizes before generation.
#[test]
fn Should_Enforce_The_Password_Batch_Limits() {
    for count in [0, 1, 10_000, 10_001] {
        // Arrange
        let options = Options {
            count,
            ..Default::default()
        };
        let expected = match count {
            1 | 10_000 => Ok(()),
            _ => Err("Passwords to generate must be between 1 and 10000.".to_owned()),
        };

        // Act
        let result = Generator::new(&options, &DICTIONARY).map(|_| ());

        // Assert
        assert_eq!(result, expected, "count {count}");
    }
}

/// Verifies each range's inclusive bounds, side-specific errors and ordering rule.
#[test]
fn Should_Validate_Both_Endpoints_Of_Every_Range() {
    // Arrange
    type Field = fn(&mut Options) -> &mut Limits;
    let fields: [(&str, usize, Field); 6] = [
        ("Length", 1, |o| &mut o.length),
        ("Numbers", 0, |o| &mut o.numbers),
        ("Special Characters", 0, |o| &mut o.specials),
        ("Uppercase Letters", 0, |o| &mut o.uppercase),
        ("Lowercase Letters", 0, |o| &mut o.lowercase),
        ("Words", 1, |o| &mut o.words),
    ];
    for (label, lower, field) in fields {
        let minimum = format!("Minimum {label} must be between {lower} and 1024.");
        let maximum = format!("Maximum {label} must be between {lower} and 1024.");
        let mut cases = vec![
            (Limits(lower, lower), Ok(())),
            (Limits(lower, 1024), Ok(())),
            (Limits(1024, 1024), Ok(())),
            (Limits(1025, 1024), Err(minimum.clone())),
            (Limits(lower, 1025), Err(maximum.clone())),
            (
                Limits(lower + 1, lower),
                Err(format!(
                    "Minimum {label} must be less than or equal to the Maximum {label}."
                )),
            ),
        ];
        if lower == 1 {
            cases.extend([(Limits(0, 1), Err(minimum)), (Limits(1, 0), Err(maximum))]);
        }
        for (limits, expected) in cases {
            let mut options = Options::default();
            *field(&mut options) = limits;

            // Act
            let result = options.validate();

            // Assert
            assert_eq!(result, expected, "{label} {limits:?}");
        }
    }
}

/// Checks required symbols, Unicode categories and the UTF-16 length boundary.
#[test]
fn Should_Validate_Special_Character_Lists() {
    // Arrange
    let invalid = "Special characters must be punctuation or symbols without spaces.";
    let longest = "£".repeat(256);
    let too_long = format!("{longest}!");
    for (symbols, expected) in [
        (
            "",
            Err("Enter valid special characters or set their minimum to zero."),
        ),
        ("!£—", Ok(())),
        (longest.as_str(), Ok(())),
        (
            too_long.as_str(),
            Err("Valid special characters must be 256 characters or fewer."),
        ),
        (" ", Err(invalid)),
        ("4", Err(invalid)),
        ("A", Err(invalid)),
        ("!a", Err(invalid)),
        ("\n", Err(invalid)),
        ("😀", Err(invalid)),
    ] {
        let options = Options {
            symbols: symbols.into(),
            ..Default::default()
        };

        // Act
        let result = options.validate();

        // Assert
        assert_eq!(result, expected.map_err(str::to_owned), "{symbols:?}");
    }
}

/// Checks that individually valid settings cannot produce an impossible batch.
#[test]
fn Should_Reject_Incompatible_Length_Word_And_Character_Counts() {
    // Arrange
    let cases = [
        Options {
            length: Limits(500, 600),
            ..Default::default()
        },
        Options {
            uppercase: Limits(1, 1),
            ..Default::default()
        },
        Options {
            specials: Limits(30, 50),
            ..Default::default()
        },
        Options {
            numbers: Limits(20, 20),
            ..Default::default()
        },
        Options {
            style: Style::Unreadable,
            lowercase: Limits(18, 18),
            ..Default::default()
        },
        Options {
            style: Style::PopularWords,
            ..single_word(2)
        },
        Options {
            style: Style::PopularWords,
            ..single_word(10)
        },
        Options {
            style: Style::ReadableNonsense,
            ..single_word(2)
        },
        Options {
            style: Style::ReadableNonsense,
            ..single_word(17)
        },
    ];
    for options in cases {
        // Act
        let result = Generator::new(&options, &DICTIONARY).err();

        // Assert
        assert_eq!(
            result.as_deref(),
            Some(
                "The counts cannot fit this length. Check word lengths, case and character counts."
            ),
            "{options:?}"
        );
    }
}

/// Distinguishes too many capitals from an incorrect word count.
#[test]
fn Should_Reject_Excess_Uppercase_Letters() {
    // Arrange
    let options = Options {
        uppercase: Limits(2, 2),
        length: Limits(10, 20),
        ..Default::default()
    };
    let generator = Generator::new(&options, &DICTIONARY).unwrap();

    // Act
    let result = generator.check("12AppleTigerCat!");

    // Assert
    assert_eq!(
        result,
        Err("Uppercase count is outside the selected range.")
    );
}

/// Rejects dictionary words, invalid syllables and lengths outside the nonsense range.
#[test]
fn Should_Reject_Invalid_Readable_Nonsense_Words() {
    // Arrange
    let options = Options {
        style: Style::ReadableNonsense,
        length: Limits(1, 20),
        ..single_word(3)
    };
    let generator = Generator::new(&options, &DICTIONARY).unwrap();
    let candidates = ["Cat", "Qqq", "Baq", "Ba", "Babababababababab"];

    // Act
    let results = candidates.map(|word| generator.check(word));

    // Assert
    assert_eq!(
        results,
        [Err("A word does not match the selected word style."); 5]
    );
}

/// Checks that saving without a file location fails before creating any directories.
#[test]
fn Should_Reject_An_Empty_Preferences_Path() {
    // Arrange
    let preferences = Preferences::default();
    let path = std::path::Path::new("");

    // Act
    let result = preferences.save(path);

    // Assert
    assert_eq!(result.unwrap_err().kind(), io::ErrorKind::InvalidInput);
}

/// Checks the exact digit and symbol gap inside a single centered word.
#[test]
fn Should_Enforce_Centered_Groups_Inside_A_Single_Word() {
    // Arrange
    let options = Options {
        style: Style::PopularWords,
        length: Limits(8, 8),
        words: Limits(1, 1),
        number_position: Position::Center,
        special_position: Position::Center,
        ..Default::default()
    };
    let generator = Generator::new(&options, &DICTIONARY).unwrap();

    // Act
    let valid = generator.check("Ap12!ple");
    let numbers = generator.check("12Ap!ple");
    let specials = generator.check("Ap12ple!");

    // Assert
    assert_eq!(valid, Ok(()));
    assert_eq!(numbers, Err("Check the number position."));
    assert_eq!(specials, Err("Check the special character position."));
}

/// Migrates old boolean preferences and round-trips all three theme choices.
#[test]
fn Should_Migrate_Legacy_Theme_And_Persist_All_Themes() -> io::Result<()> {
    use crate::storage::Theme;

    // Arrange
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("settings.json");
    let mut legacy = serde_json::json!(Preferences::default());
    legacy.as_object_mut().unwrap().remove("theme");

    // Act and assert
    for (dark, expected) in [(false, Theme::Blue), (true, Theme::Dark)] {
        legacy["dark"] = dark.into();
        fs::write(&path, serde_json::to_vec(&legacy)?)?;
        assert_eq!(Preferences::load(&path, &DICTIONARY)?.theme, expected);
    }
    for theme in [Theme::Blue, Theme::Dark, Theme::Silver] {
        let prefs = Preferences {
            theme,
            ..Default::default()
        };
        prefs.save(&path)?;
        assert_eq!(Preferences::load(&path, &DICTIONARY)?, prefs);
        let stored: serde_json::Value = serde_json::from_slice(&fs::read(&path)?)?;
        assert_eq!(stored["dark"], theme == Theme::Dark);
        assert_eq!(stored["theme"], theme.name());
    }
    Ok(())
}
