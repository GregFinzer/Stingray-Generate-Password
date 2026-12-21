use super::*;

#[test]
fn test_dialog_reports_the_panic_site_and_stack() {
    let error = test_error();
    let source = include_str!("../desktop.rs")
        .lines()
        .nth(error.line as usize - 1)
        .unwrap();
    assert!(source[error.column as usize - 1..].starts_with("panic!("));
    assert!(error.file.ends_with("desktop.rs"));
    let report = Diagnostics::for_test().report(
        "Test Error Dialog",
        &error,
        ReportContext::Desktop(&Preferences::default()),
    );
    assert!(report.contains("Failure: This is a test"));
    assert!(report.contains(&format!(
        "Source File: {}\nLine Number: {}\nColumn Number: {}",
        error.file, error.line, error.column
    )));
    let stack = report
        .split_once("## Stack Trace\n~~~text\n")
        .unwrap()
        .1
        .split_once("~~~")
        .unwrap()
        .0;
    assert!(stack.contains("0:"), "{stack}");
    #[cfg(all(target_os = "linux", not(debug_assertions)))]
    assert!(stack.contains("desktop.rs:"), "{stack}");
}

use std::{
    path::Path,
    sync::{LazyLock, mpsc},
    time::Duration,
};

#[derive(Default)]
struct FakePlatform {
    updates: Vec<Value>,
    theme: Option<WindowTheme>,
    clipboard: Option<String>,
    report_path: Option<PathBuf>,
    opened: Vec<PathBuf>,
    worker: Option<mpsc::Receiver<Message>>,
}

impl Platform for FakePlatform {
    fn send(&mut self, data: Value) -> bool {
        self.updates.push(data);
        true
    }

    fn set_theme(&mut self, theme: WindowTheme) {
        self.theme = Some(theme);
    }

    fn copy(&mut self, text: &str) -> bool {
        if let Some(clipboard) = &mut self.clipboard {
            *clipboard = text.to_owned();
            return true;
        }
        false
    }

    fn report_path(&self) -> Option<PathBuf> {
        self.report_path.clone()
    }

    fn open(&mut self, path: &Path) -> io::Result<()> {
        self.opened.push(path.to_owned());
        Ok(())
    }

    fn post_message(&mut self) -> impl FnOnce(Message) + Send + 'static {
        let (tx, rx) = mpsc::channel();
        assert!(self.worker.replace(rx).is_none(), "duplicate worker");
        move |message| tx.send(message).unwrap()
    }
}

fn desktop(path: Option<PathBuf>) -> Desktop<FakePlatform> {
    static WORDS: LazyLock<Arc<Dictionary>> = LazyLock::new(|| Dictionary::load().unwrap().into());
    Desktop::new(
        WORDS.clone(),
        FakePlatform::default(),
        path,
        Diagnostics::for_test(),
    )
}

#[test]
fn ready_restores_preferences_and_reset_keeps_theme_choice() -> io::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("settings.json");
    let mut saved = Preferences::default();
    saved.options.count = 5;
    saved.save(&path)?;
    let mut app = desktop(Some(path.clone()));
    assert!(!app.handle(Message::Ready));
    assert_eq!(app.platform.updates[0]["preferences"], json!(saved));
    assert_eq!(app.platform.theme, Some(WindowTheme::Light));
    app.handle(Message::Theme(true));
    assert_eq!(app.platform.theme, Some(WindowTheme::Dark));
    app.handle(Message::Reset);
    let expected = Preferences {
        dark: true,
        ..Default::default()
    };
    assert_eq!(app.platform.updates[1]["preferences"], json!(expected));
    assert!(app.handle(Message::Exit));
    assert_eq!(Preferences::load(&path, &app.dictionary)?, expected);
    Ok(())
}

#[test]
fn broken_settings_fall_back_and_failed_save_waits_for_dismissal() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = desktop(Some(dir.path().to_owned()));
    app.handle(Message::Ready);
    assert_eq!(
        app.platform.updates[0]["preferences"],
        json!(Preferences::default())
    );
    assert!(
        app.platform.updates[1]["status"]
            .as_str()
            .unwrap()
            .contains("defaults")
    );
    assert_eq!(app.platform.updates[2]["operation"], "Loading preferences");
    assert!(!app.handle(Message::Dismiss));
    assert!(!app.close());
    assert_eq!(app.platform.updates[3]["operation"], "Saving preferences");
    assert!(app.handle(Message::Dismiss));
    assert!(app.close());
}

#[test]
fn generation_uses_one_worker_and_preserves_last_valid_settings() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let mut app = desktop(Some(path.clone()));
    let mut options = Options {
        count: 3,
        ..Default::default()
    };
    app.handle(Message::Edit(options.clone()));
    app.handle(Message::Generate);
    app.handle(Message::Generate);
    assert!(app.busy);
    let result = app
        .platform
        .worker
        .take()
        .unwrap()
        .recv_timeout(Duration::from_secs(10))
        .unwrap();
    app.handle(result);
    assert!(!app.busy);
    assert_eq!(app.output.lines().count(), 3);
    assert_eq!(
        app.platform.updates[0],
        json!({"output":app.output,"count":3})
    );
    app.handle(Message::Check(app.output.lines().next().unwrap().into()));
    assert_eq!(
        app.platform.updates[1]["status"],
        "Password matches the current settings."
    );
    app.handle(Message::Check(String::new()));
    assert_eq!(
        app.platform.updates[2]["status"],
        "Password length is outside the selected range."
    );
    app.platform.clipboard = Some(String::new());
    app.handle(Message::Copy);
    assert_eq!(app.platform.clipboard.as_ref().unwrap(), &app.output);
    app.handle(Message::Clear);
    assert!(app.output.is_empty());
    assert_eq!(app.platform.updates.last().unwrap()["clear"], true);
    assert_eq!(app.platform.clipboard.as_ref().unwrap().lines().count(), 3);
    options.count = 0;
    app.handle(Message::Edit(options));
    app.handle(Message::Generate);
    assert!(app.platform.updates.last().unwrap()["invalid"].is_string());
    assert!(!app.busy);
    assert!(app.close());
    assert_eq!(
        Preferences::load(&path, &app.dictionary)
            .unwrap()
            .options
            .count,
        3
    );
}

#[test]
fn worker_failure_clears_previous_output_and_reports_operation() {
    let mut app = desktop(None);
    app.output = "Old!Password42-Private".into();
    app.busy = true;
    app.handle(Message::Generated(Err(Failure::new("worker failed"))));
    assert!(!app.busy);
    assert!(app.output.is_empty());
    assert_eq!(app.platform.updates[0]["clear"], true);
    assert_eq!(app.platform.updates[1]["operation"], "Generating passwords");
    assert!(
        !app.platform.updates[1]["report"]
            .as_str()
            .unwrap()
            .contains("Old!Password42-Private")
    );
}

#[test]
fn clipboard_errors_and_report_copy_have_distinct_responses() {
    let mut app = desktop(None);
    app.handle(Message::Copy);
    assert_eq!(app.platform.updates[1]["operation"], "Copying passwords");
    app.handle(Message::CopyReport("details".into()));
    assert_eq!(
        app.platform.updates[2]["notice"],
        "Copy Error Report failed."
    );
    app.platform.clipboard = Some(String::new());
    app.handle(Message::CopyReport("details".into()));
    assert_eq!(app.platform.clipboard.as_deref(), Some("details"));
    assert_eq!(app.platform.updates[3]["notice"], "Report copied.");
}

#[test]
fn save_report_handles_cancel_write_error_and_success() {
    let mut app = desktop(None);
    let dir = tempfile::tempdir().unwrap();
    app.handle(Message::SaveReport("cancel".into()));
    assert!(app.platform.updates.is_empty());
    app.platform.report_path = Some(dir.path().into());
    app.handle(Message::SaveReport("fail".into()));
    assert_eq!(
        app.platform.updates[0]["notice"],
        "Save Error Report failed."
    );
    let path = dir.path().join("report.md");
    app.platform.report_path = Some(path.clone());
    app.handle(Message::SaveReport("details".into()));
    assert_eq!(fs::read_to_string(path).unwrap(), "details");
    assert_eq!(app.platform.updates[1]["notice"], "Report saved.");
}

#[test]
fn links_use_known_destinations_and_missing_log_reports_failure() {
    let mut app = desktop(None);
    app.handle(Message::About);
    app.handle(Message::TestErrorDialog);
    assert!(app.platform.updates.is_empty());
    for (target, suffix) in [
        (Target::Website, ""),
        (Target::License, "/blob/main/LICENSE"),
        (Target::Help, "#stingray-generate-password"),
        (Target::Issues, "/issues/new/choose"),
    ] {
        app.handle(Message::Open(target));
        assert_eq!(
            app.platform.opened.pop().unwrap().to_str().unwrap(),
            format!("{REPOSITORY}{suffix}")
        );
    }
    app.handle(Message::Open(Target::Latest));
    assert_eq!(
        app.platform.updates[0]["operation"],
        "Opening external link or logs"
    );
    assert!(app.platform.opened.is_empty());
    app.handle(Message::Open(Target::Logs));
    assert_eq!(app.platform.opened.pop(), storage::log_dir());
}
