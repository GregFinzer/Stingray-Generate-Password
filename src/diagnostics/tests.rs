#![allow(non_snake_case)]

use super::*;

impl Diagnostics {
    pub(crate) fn for_test() -> Self {
        Self {
            directory: None,
            rust_rover: false,
            ..Self::new()
        }
    }
}

/// Matches supported RustRover launcher names and rejects similar executables.
#[test]
fn Should_Recognize_Only_RustRover_Launchers() {
    // Arrange
    let launchers = ["rustrover64.exe", "RustRover", "rustrover.sh"];
    let others = ["cargo", "other.exe", "rustrover-helper"];

    // Act
    let matches = launchers.map(is_rust_rover);
    let rejected = others.map(is_rust_rover);

    // Assert
    assert_eq!(matches, [true; 3]);
    assert_eq!(rejected, [false; 3]);
}

/// Checks that a later edit changes the report while preserving the generation log.
#[test]
fn Should_Keep_Separate_Settings_For_Generation_And_Reports() -> io::Result<()> {
    // Arrange
    let dir = tempfile::tempdir()?;
    let mut log = Diagnostics {
        directory: Some(dir.path().to_owned()),
        rust_rover: false,
        ..Diagnostics::new()
    };
    let mut settings = Preferences {
        theme: crate::storage::Theme::Dark,
        ..Preferences::default()
    };
    settings.options.count = 37;
    settings.options.symbols = r#"!\@"#.into();
    let original = Preferences {
        options: settings.options.clone(),
        theme: settings.theme,
    };

    // Act
    log.record_generation(&settings);
    let recorded = log.events.back().unwrap().clone();

    let line = fs::read_to_string(log.current_log().unwrap())?;
    let (event, json) = line.trim_end().split_once(" passwords ").unwrap();
    settings.options.count = 42;
    settings.options.symbols = "~~~!".into();
    let report = log.report(
        "Test Error Dialog",
        &Failure::new("This is a test"),
        ReportContext::Desktop(&settings),
    );

    // Assert
    assert_eq!(serde_json::from_str::<Preferences>(json)?, original);
    assert_eq!(recorded, format!("{event} passwords"));

    assert!(report.contains("Theme: Dark"));
    assert!(report.contains("Fatal Error: false"));
    assert!(report.contains("Is UI Thread: true"));
    let (_, section) = report.split_once("## Current Settings\n~~~json\n").unwrap();
    let (json, _) = section.split_once("\n~~~").unwrap();
    assert_eq!(serde_json::from_str::<Preferences>(json)?, settings);
    assert!(!report.contains(r#""count":37"#));
    Ok(())
}

/// Accepts desktop identifiers up to 64 bytes and hides free text and paths.
#[test]
fn Should_Filter_Invalid_Session_Values() {
    // Arrange
    let longest = "x".repeat(64);
    let valid = [
        "GNOME",
        "ubuntu:GNOME",
        "wayland",
        "X-Cinnamon",
        "a",
        "X_1.2",
        &longest,
    ];
    let invalid = [
        "",
        "/home/example",
        "user@example.com",
        "x11\n~~~",
        &"x".repeat(65),
    ];

    // Act
    let accepted = valid.map(session_value);
    let filtered = invalid.map(session_value);

    // Assert
    assert_eq!(accepted, valid);
    assert_eq!(filtered, [UNKNOWN; 5]);
}

/// Checks startup diagnostics before preferences have loaded.
#[test]
fn Should_Include_Activity_And_System_Context_In_Startup_Reports() {
    // Arrange
    let mut log = Diagnostics::for_test();
    let dir = tempfile::tempdir().unwrap();
    log.directory = Some(dir.path().to_owned());
    log.record_startup();
    let startup = fs::read_to_string(log.current_log().unwrap()).unwrap();
    let line = line!() + 1;
    let failure = Failure::new("Window unavailable");

    // Act
    let report = log.report("Creating window", &failure, ReportContext::FatalStartup);

    // Assert
    let expected = format!("Starting application {NAME} v{}", env!("CARGO_PKG_VERSION"));
    assert!(startup.trim_end().ends_with(&expected));
    assert!(report.contains(&expected));
    assert_eq!(failure.line, line);
    for expected in [
        "Current Operation: Creating window",
        concat!("Source File: ", file!()),
        "## Stack Trace",
        "Fatal Error: true",
        "Settings have not been loaded yet.",
        concat!("Build Target: ", env!("BUILD_TARGET")),
        "Process Architecture: ",
        "Available System Memory (bytes): ",
        "Process Working Set (bytes): ",
    ] {
        assert!(report.contains(expected), "Missing {expected}");
    }
    assert!(!report.contains("~~~json"));
}

/// Checks that a background panic identifies the worker without exposing the candidate.
#[test]
fn Should_Omit_Private_Panic_Data_From_Worker_Reports() {
    // Arrange
    let mut log = Diagnostics::for_test();
    let failure = std::thread::spawn(|| {
        crate::failure::catch_failure("Worker failed", || panic!("private candidate")).unwrap_err()
    })
    .join()
    .unwrap();

    // Act
    let report = log.report(
        "Generating passwords",
        &failure,
        ReportContext::Desktop(&Preferences::default()),
    );

    // Assert
    assert!(report.contains("Is UI Thread: false"));
    assert!(report.contains("Failure: Worker failed"));
    assert!(!report.contains("private candidate"));
}

/// Prunes old daily logs while keeping the newest log and unrelated files.
#[test]
fn Should_Preserve_Unrelated_Files_During_Log_Rotation() -> io::Result<()> {
    // Arrange
    let dir = tempfile::tempdir()?;
    for day in 1..=8 {
        fs::write(dir.path().join(format!("password-2026120{day}.log")), "")?;
    }
    fs::write(dir.path().join("password-other.log"), "")?;

    // Act
    prune(dir.path())?;

    // Assert
    assert!(dir.path().join("password-other.log").exists());
    assert_eq!(fs::read_dir(dir.path())?.count(), 6);
    assert!(dir.path().join("password-20261208.log").exists());
    Ok(())
}

/// Verifies both history limits and inclusion of the current operation.
#[test]
fn Should_Limit_Activity_And_Log_History() {
    // Arrange
    let mut log = Diagnostics::for_test();
    log.record("Expired event");
    for _ in 1..MAX_EVENTS {
        log.record("Retained event");
    }

    // Act
    let report = log.report(
        "Last event",
        &Failure::new("error"),
        ReportContext::FatalStartup,
    );

    // Assert
    let (_, history) = report.split_once("## Recent Application Activity").unwrap();
    let (activity, logs) = history.split_once("## Recent Application Logs").unwrap();
    assert!(!history.contains("Expired event"));
    assert_eq!(
        activity.matches("Retained event").count(),
        MAX_ACTIVITIES - 1
    );
    assert_eq!(logs.matches("Retained event").count(), MAX_EVENTS - 1);
    assert!(activity.contains("Last event") && logs.contains("Last event"));
}
