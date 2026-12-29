#![allow(non_snake_case)]

use super::*;

/// Checks the test dialog against the actual panic location and captured stack.
#[test]
fn Should_Report_The_Panic_Site_And_Stack() {
    // Arrange
    let mut log = Diagnostics::for_test();

    // Act
    let error = test_error();
    let source = include_str!("../desktop.rs")
        .lines()
        .nth(error.line as usize - 1)
        .unwrap();
    let report = log.report(
        "Test Error Dialog",
        &error,
        ReportContext::Desktop(&Preferences::default()),
    );

    // Assert
    assert!(source[error.column as usize - 1..].starts_with("panic!("));
    assert!(error.file.ends_with("desktop.rs"));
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

/// Loads saved preferences, changes theme and verifies that reset persists only the theme choice.
#[test]
fn Should_Keep_The_Selected_Theme_When_Resetting_Settings() -> io::Result<()> {
    // Arrange
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("settings.json");
    let mut saved = Preferences::default();
    saved.options.count = 5;
    saved.save(&path)?;
    let mut app = desktop(Some(path.clone()));

    // Act
    let ready_exit = app.handle(Message::Ready);
    let initial_theme = app.platform.theme;
    app.handle(Message::Theme(crate::storage::Theme::Dark));
    app.handle(Message::Reset);
    let exit = app.handle(Message::Exit);

    // Assert
    assert_eq!(app.platform.updates[0]["preferences"], json!(saved));
    assert!(!ready_exit);
    assert_eq!(initial_theme, Some(WindowTheme::Light));
    assert_eq!(app.platform.theme, Some(WindowTheme::Dark));
    let expected = Preferences {
        theme: crate::storage::Theme::Dark,
        ..Default::default()
    };
    assert_eq!(app.platform.updates[1]["preferences"], json!(expected));
    assert!(exit);
    assert_eq!(Preferences::load(&path, &app.dictionary)?, expected);
    Ok(())
}

/// Opens preferences rewritten by an older standalone executable.
#[test]
fn Should_Start_Without_An_Error_After_A_Legacy_Save() -> io::Result<()> {
    // Arrange
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("settings.json");
    let mut legacy = json!(Preferences::default());
    legacy["options"]["lowercase"] = 3.into();
    std::fs::write(&path, serde_json::to_vec(&legacy)?)?;
    let mut app = desktop(Some(path));

    // Act
    app.handle(Message::Ready);

    // Assert
    assert_eq!(app.platform.updates.len(), 1);
    assert_eq!(
        app.platform.updates[0]["preferences"]["options"]["lowercase"],
        json!([3, 1024])
    );
    Ok(())
}

/// Verifies fallback to defaults and the close sequence after a save error.
#[test]
fn Should_Wait_For_Dismissal_After_A_Failed_Save() {
    // Arrange
    let dir = tempfile::tempdir().unwrap();
    let mut app = desktop(Some(dir.path().to_owned()));

    // Act
    app.handle(Message::Ready);
    let dismiss_load = app.handle(Message::Dismiss);
    let close = app.close();
    let dismiss_save = app.handle(Message::Dismiss);
    let retry = app.close();

    // Assert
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
    assert!(!dismiss_load);
    assert!(!close);
    assert_eq!(app.platform.updates[3]["operation"], "Saving preferences");
    assert!(dismiss_save);
    assert!(retry);
}

/// Checks duplicate generation requests, candidate verification and clearing after copying.
#[test]
fn Should_Use_One_Worker_And_Preserve_Copied_Output() {
    // Arrange
    let dir = tempfile::tempdir().unwrap();
    let mut app = desktop(Some(dir.path().join("settings.json")));
    let options = Options {
        count: 3,
        ..Default::default()
    };
    app.handle(Message::Edit(options));

    // Act
    app.handle(Message::Generate);
    app.handle(Message::Generate);
    let started = app.busy;
    let result = app
        .platform
        .worker
        .take()
        .unwrap()
        .recv_timeout(Duration::from_secs(10))
        .unwrap();
    app.handle(result);
    let finished = !app.busy;
    let output = app.output.clone();
    app.handle(Message::Check(output.lines().next().unwrap().into()));
    app.platform.clipboard = Some(String::new());
    app.handle(Message::Copy);
    app.handle(Message::Clear);

    // Assert
    assert!(started && finished);
    assert_eq!(app.preferences.options.count, 3);
    assert_eq!(output.lines().count(), 3);
    assert_eq!(app.platform.updates[0], json!({"output":output,"count":3}));
    assert_eq!(
        app.platform.updates[1]["status"],
        "Password matches the current settings."
    );
    assert_eq!(app.platform.clipboard.as_ref().unwrap(), &output);
    assert!(app.output.is_empty());
    assert_eq!(app.platform.updates.last().unwrap()["clear"], true);
}

/// Rejects generation and checking with invalid settings and saves the previous valid count.
#[test]
fn Should_Keep_Last_Valid_Settings_After_Invalid_Edits() {
    // Arrange
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let mut app = desktop(Some(path.clone()));
    app.preferences.options.count = 3;
    app.output = "previous".into();
    let options = Options {
        count: 0,
        ..Default::default()
    };
    app.handle(Message::Edit(options));

    // Act
    app.handle(Message::Generate);
    app.handle(Message::Check("candidate".into()));
    let closed = app.close();
    let saved = Preferences::load(&path, &app.dictionary).unwrap();

    // Assert
    let error = json!({"invalid":"Passwords to generate must be between 1 and 10000."});
    assert_eq!(app.platform.updates, [error.clone(), error]);
    assert!(app.output.is_empty());
    assert!(!app.busy && app.platform.worker.is_none());
    assert!(closed);
    assert_eq!(saved.options.count, 3);
}

/// Checks that empty, whitespace and short candidates identify the candidate field.
#[test]
fn Should_Mark_Blank_And_Invalid_Candidates() {
    // Arrange
    let mut app = desktop(None);

    // Act
    for candidate in ["", "  \t", "short"] {
        app.handle(Message::Check(candidate.into()));
    }

    // Assert
    let required = json!({"invalid":"Check a password is required.", "fields":["candidate"]});
    assert_eq!(
        app.platform.updates,
        [
            required.clone(),
            required,
            json!({"invalid":"Password length is outside the selected range.", "fields":["candidate"]})
        ]
    );
}

/// Checks that a failed worker clears output and omits it from the error report.
#[test]
fn Should_Clear_Private_Output_After_Worker_Failure() {
    // Arrange
    let mut app = desktop(None);
    app.output = "Old!Password42-Private".into();
    app.busy = true;

    // Act
    app.handle(Message::Generated(Err(Failure::new("worker failed"))));

    // Assert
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

/// Checks password and report clipboard failures followed by a successful report copy.
#[test]
fn Should_Distinguish_Password_And_Report_Copy_Results() {
    // Arrange
    let mut app = desktop(None);

    // Act
    app.handle(Message::Copy);
    app.handle(Message::CopyReport("details".into()));
    app.platform.clipboard = Some(String::new());
    app.handle(Message::CopyReport("details".into()));

    // Assert
    assert_eq!(app.platform.updates[1]["operation"], "Copying passwords");
    assert_eq!(
        app.platform.updates[2]["notice"],
        "Copy Error Report failed."
    );
    assert_eq!(app.platform.clipboard.as_deref(), Some("details"));
    assert_eq!(app.platform.updates[3]["notice"], "Report copied.");
}

/// Checks silent cancellation, write failure feedback and saved content.
#[test]
fn Should_Handle_Cancelled_Failed_And_Successful_Report_Saves() {
    // Arrange
    let mut app = desktop(None);
    let dir = tempfile::tempdir().unwrap();

    // Act
    app.handle(Message::SaveReport("cancel".into()));
    let silent = app.platform.updates.is_empty();
    app.platform.report_path = Some(dir.path().into());
    app.handle(Message::SaveReport("fail".into()));
    let path = dir.path().join("report.md");
    app.platform.report_path = Some(path.clone());
    app.handle(Message::SaveReport("details".into()));

    // Assert
    assert_eq!(
        app.platform.updates[0]["notice"],
        "Save Error Report failed."
    );
    assert!(silent);
    assert_eq!(fs::read_to_string(path).unwrap(), "details");
    assert_eq!(app.platform.updates[1]["notice"], "Report saved.");
}

/// Verifies external destinations and the error when no latest log exists.
#[test]
fn Should_Open_Known_Links_And_Report_A_Missing_Log() {
    // Arrange
    let mut app = desktop(None);

    // Act
    app.handle(Message::About);
    app.handle(Message::TestErrorDialog);
    let silent = app.platform.updates.is_empty();
    for target in [
        Target::Website,
        Target::License,
        Target::Help,
        Target::Issues,
        Target::Latest,
        Target::Logs,
    ] {
        app.handle(Message::Open(target));
    }

    // Assert
    assert!(silent);
    assert_eq!(
        app.platform.updates[0]["operation"],
        "Opening external link or logs"
    );
    let mut expected = vec![
        PathBuf::from(REPOSITORY),
        PathBuf::from(format!("{REPOSITORY}/blob/main/LICENSE")),
        PathBuf::from("https://gregfinzer.github.io/Stingray-Generate-Password/"),
        PathBuf::from(format!("{REPOSITORY}/issues/new/choose")),
    ];
    expected.extend(storage::log_dir());
    assert_eq!(app.platform.opened, expected);
}
