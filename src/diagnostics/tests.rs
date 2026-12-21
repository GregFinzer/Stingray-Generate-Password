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

#[test]
fn only_rust_rover_launchers_match() {
    for name in ["rustrover64.exe", "RustRover", "rustrover.sh"] {
        assert!(is_rust_rover(name));
    }
    for name in ["cargo", "other.exe", "rustrover-helper"] {
        assert!(!is_rust_rover(name));
    }
}

#[test]
fn generation_log_and_report_use_their_own_settings_snapshots() -> io::Result<()> {
    let dir = tempfile::tempdir()?;
    let mut log = Diagnostics {
        directory: Some(dir.path().to_owned()),
        rust_rover: false,
        ..Diagnostics::new()
    };
    let mut settings = Preferences {
        dark: true,
        ..Preferences::default()
    };
    settings.options.count = 37;
    settings.options.symbols = r#"!\@"#.into();
    log.record_generation(&settings);

    let line = fs::read_to_string(log.current_log().unwrap())?;
    let (event, json) = line.trim_end().split_once(" passwords ").unwrap();
    assert_eq!(serde_json::from_str::<Preferences>(json)?, settings);
    assert_eq!(log.events.back().unwrap(), &format!("{event} passwords"));

    settings.options.count = 42;
    settings.options.symbols = "~~~!".into();
    let report = log.report(
        "Test Error Dialog",
        &Failure::new("This is a test"),
        ReportContext::Desktop(&settings),
    );
    assert!(report.contains("Theme: Dark"));
    assert!(report.contains("Fatal Error: false"));
    assert!(report.contains("Is UI Thread: true"));
    let (_, section) = report.split_once("## Current Settings\n~~~json\n").unwrap();
    let (json, _) = section.split_once("\n~~~").unwrap();
    assert_eq!(serde_json::from_str::<Preferences>(json)?, settings);
    assert!(!report.contains(r#""count":37"#));
    Ok(())
}

#[test]
fn session_values_allow_desktop_names_and_reject_free_text() {
    for value in ["GNOME", "ubuntu:GNOME", "wayland", "X-Cinnamon"] {
        assert_eq!(session_value(value), value);
    }
    for value in [
        "",
        "/home/example",
        "user@example.com",
        "x11\n~~~",
        &"x".repeat(65),
    ] {
        assert_eq!(session_value(value), UNKNOWN);
    }
}

#[test]
fn startup_report_includes_prior_activity_and_system_context() {
    let mut log = Diagnostics::for_test();
    log.record("Starting application");
    let line = line!() + 1;
    let failure = Failure::new("Window unavailable");
    assert_eq!(failure.line, line);
    let report = log.report("Creating window", &failure, ReportContext::FatalStartup);
    for expected in [
        "Starting application",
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

#[test]
fn worker_report_keeps_the_failing_thread_and_omits_the_payload() {
    let mut log = Diagnostics::for_test();
    let failure = std::thread::spawn(|| {
        crate::failure::catch_failure("Worker failed", || panic!("private candidate")).unwrap_err()
    })
    .join()
    .unwrap();
    let report = log.report(
        "Generating passwords",
        &failure,
        ReportContext::Desktop(&Preferences::default()),
    );
    assert!(report.contains("Is UI Thread: false"));
    assert!(report.contains("Failure: Worker failed"));
    assert!(!report.contains("private candidate"));
}

#[test]
fn rotation_preserves_unrelated_files() -> io::Result<()> {
    let dir = tempfile::tempdir()?;
    for day in 1..=8 {
        fs::write(dir.path().join(format!("password-2026120{day}.log")), "")?;
    }
    fs::write(dir.path().join("password-other.log"), "")?;
    prune(dir.path())?;
    assert_eq!(fs::read_dir(dir.path())?.count(), 6);
    assert!(dir.path().join("password-20261208.log").exists());
    Ok(())
}

#[test]
fn activity_and_log_history_keep_only_the_most_recent_events() {
    let mut log = Diagnostics::for_test();
    log.record("Expired event");
    for _ in 1..MAX_EVENTS {
        log.record("Retained event");
    }
    let report = log.report(
        "Last event",
        &Failure::new("error"),
        ReportContext::FatalStartup,
    );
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
