use crate::{
    REPOSITORY,
    diagnostics::{Diagnostics, ReportContext},
    dictionary::Dictionary,
    failure::{Failure, catch_failure},
    generator::Generator,
    options::Options,
    storage::{self, Preferences},
};
use arboard::Clipboard;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{fs, io, path::PathBuf, sync::Arc, thread};
use tao::{
    event_loop::EventLoopProxy,
    window::{Theme as WindowTheme, Window},
};
use wry::WebView;

#[derive(Deserialize)]
#[serde(tag = "action", content = "data")]
pub(crate) enum Message {
    Ready,
    Edit(Options),
    Theme(bool),
    Reset,
    Generate,
    Check(String),
    Clear,
    Copy,
    About,
    TestErrorDialog,
    Open(Target),
    SaveReport(String),
    CopyReport(String),
    Exit,
    Dismiss,
    #[serde(skip)]
    Generated(Result<String, Failure>),
}

#[derive(Deserialize)]
pub(crate) enum Target {
    Website,
    License,
    Help,
    Issues,
    Logs,
    Latest,
}

pub(crate) struct Desktop {
    dictionary: Arc<Dictionary>,
    view: WebView,
    proxy: EventLoopProxy<Message>,
    log: Diagnostics,
    preferences: Preferences,
    current: Options,
    output: String,
    clipboard: Option<Clipboard>,
    closing: bool,
    busy: bool,
}

impl Desktop {
    pub fn new(
        dictionary: Dictionary,
        view: WebView,
        proxy: EventLoopProxy<Message>,
        log: Diagnostics,
    ) -> Self {
        Self {
            dictionary: Arc::new(dictionary),
            view,
            proxy,
            log,
            preferences: Preferences::default(),
            current: Options::default(),
            output: String::new(),
            clipboard: None,
            closing: false,
            busy: false,
        }
    }

    fn send(&mut self, data: Value) {
        if self
            .view
            .evaluate_script(&format!("receive({data})"))
            .is_err()
        {
            self.log.record("Updating window failed");
        }
    }

    fn failure(&mut self, operation: &'static str, error: Failure) {
        let settings = Preferences {
            options: self.current.clone(),
            dark: self.preferences.dark,
        };
        let report = self
            .log
            .report(operation, &error, ReportContext::Desktop(&settings));
        self.send(json!({"report":report,"operation":operation}));
    }

    fn path() -> io::Result<PathBuf> {
        storage::settings_path().ok_or(io::ErrorKind::NotFound.into())
    }

    fn ready(&mut self) {
        self.log.record("Loading preferences");
        let result = Self::path().and_then(|path| Preferences::load(&path, &self.dictionary));
        let error = result
            .as_ref()
            .err()
            .map(|e| Failure::new(e.kind().to_string()));
        self.preferences = result.unwrap_or_default();
        self.current = self.preferences.options.clone();
        self.send(json!({"preferences":self.preferences,"version":env!("CARGO_PKG_VERSION")}));
        if let Some(error) = error {
            self.send(json!({"status":"Could not load saved settings. Using defaults."}));
            self.failure("Loading preferences", error);
        }
        self.log.record("Main window opened");
    }

    pub fn close(&mut self) -> bool {
        if self.closing {
            return true;
        }
        self.log.record("Saving preferences");
        if Generator::new(&self.current, &self.dictionary).is_ok() {
            self.preferences.options = self.current.clone();
        }
        if let Err(error) = Self::path().and_then(|path| self.preferences.save(&path)) {
            self.closing = true;
            self.failure("Saving preferences", Failure::new(error.kind().to_string()));
            return false;
        }
        self.log.record("Main window closed");
        true
    }

    pub fn handle(&mut self, message: Message, window: &Window) -> bool {
        use Message::*;
        let update_theme = matches!(message, Ready | Theme(_));
        match message {
            Ready => self.ready(),
            Exit => return self.close(),
            Dismiss => return self.closing,
            Theme(dark) => {
                self.log.record("Theme changed");
                self.preferences.dark = dark;
            }
            Edit(options) => {
                self.log.record("Settings edited");
                self.current = options;
            }
            Reset => {
                self.log.record("Reset settings");
                self.current = Options::default();
                self.preferences.options = self.current.clone();
                self.send(
                    json!({"preferences":self.preferences,"status":"Default settings restored."}),
                );
            }
            Generate => self.generate(),
            Generated(result) => self.finish(result),
            Check(candidate) => self.check(&candidate),
            Clear => {
                self.log.record("Clear");
                self.output.clear();
                self.send(json!({"clear":true}));
            }
            Copy => self.copy(None),
            CopyReport(report) => self.copy(Some(report)),
            SaveReport(report) => self.save_report(&report),
            About => self.log.record("Opening About dialog"),
            TestErrorDialog => {
                if self.log.under_rust_rover() {
                    let error = test_error();
                    self.failure("Test Error Dialog", error);
                }
            }
            Open(target) => self.open(target),
        }
        if update_theme {
            let theme = if self.preferences.dark {
                WindowTheme::Dark
            } else {
                WindowTheme::Light
            };
            window.set_theme(Some(theme));
        }
        false
    }

    fn generate(&mut self) {
        if self.busy {
            return;
        }
        if let Err(error) = Generator::new(&self.current, &self.dictionary) {
            self.log.record("Invalid settings");
            self.output.clear();
            self.send(json!({"invalid":error}));
            return;
        }
        self.preferences.options = self.current.clone();
        self.log.record_generation(&self.preferences);
        self.busy = true;
        let options = self.current.clone();
        let dictionary = Arc::clone(&self.dictionary);
        let proxy = self.proxy.clone();
        let worker = thread::Builder::new().spawn(move || {
            let output = catch_failure("Password generation panicked", || {
                Generator::new(&options, &dictionary)
                    .map_err(|_| Failure::new("Worker rejected settings"))
                    .map(|generator| generator.generate())
            })
            .flatten();
            // The window may have closed during generation.
            let _ = proxy.send_event(Message::Generated(output));
        });
        if let Err(error) = worker {
            self.finish(Err(Failure::new(format!(
                "Could not start worker ({})",
                error.kind()
            ))));
        }
    }

    fn finish(&mut self, result: Result<String, Failure>) {
        self.busy = false;
        match result {
            Ok(output) => {
                self.output = output;
                self.send(json!({"output":self.output,"count":self.preferences.options.count}));
            }
            Err(error) => {
                self.output.clear();
                self.send(json!({"clear":true,"status":"Could not generate passwords. Please check the settings."}));
                self.failure("Generating passwords", error);
            }
        }
    }

    fn check(&mut self, candidate: &str) {
        self.log.record("Check password");
        let result = Generator::new(&self.current, &self.dictionary)
            .and_then(|generator| generator.check(candidate).map_err(String::from));
        let status = result
            .err()
            .unwrap_or_else(|| "Password matches the current settings.".into());
        self.send(json!({"status":status}));
    }

    fn copy(&mut self, report: Option<String>) {
        self.log.record("Copy to clipboard");
        let text = report.as_deref().unwrap_or(&self.output);
        if self.clipboard.is_none() {
            self.clipboard = Clipboard::new().ok();
        }
        let copied = self
            .clipboard
            .as_mut()
            .is_some_and(|clipboard| clipboard.set_text(text).is_ok());
        match (report.is_some(), copied) {
            (true, true) => self.send(json!({"notice":"Report copied."})),
            (true, false) => self.send(json!({"notice":"Copy Error Report failed."})),
            (false, true) => self.send(json!({"status":"Copied all passwords to the clipboard."})),
            (false, false) => {
                self.send(json!({"status":"Cannot access the clipboard. Select the text and copy manually."}));
                self.failure("Copying passwords", Failure::new("Clipboard unavailable"));
            }
        }
    }

    fn save_report(&mut self, report: &str) {
        let dialog = rfd::FileDialog::new()
            .set_title("Save Error Report")
            .set_file_name("Stingray-Error.md")
            .add_filter("Markdown", &["md"]);
        if let Some(path) = dialog.save_file() {
            if fs::write(path, report).is_ok() {
                self.send(json!({"notice":"Report saved."}));
            } else {
                self.log.record("Saving error report failed");
                self.send(json!({"notice":"Save Error Report failed."}));
            }
        }
    }

    fn open(&mut self, target: Target) {
        self.log.record("Opening external link or logs");
        let result = match target {
            Target::Website => open::that(REPOSITORY),
            Target::Help => open::that(format!("{REPOSITORY}#stingray-generate-password")),
            Target::License => open::that(format!("{REPOSITORY}/blob/main/LICENSE")),
            Target::Issues => open::that(format!("{REPOSITORY}/issues/new/choose")),
            Target::Logs => storage::log_dir()
                .ok_or(io::ErrorKind::NotFound.into())
                .and_then(open::that),
            Target::Latest => self
                .log
                .current_log()
                .ok_or(io::ErrorKind::NotFound.into())
                .and_then(open::that),
        };
        if let Err(error) = result {
            self.failure(
                "Opening external link or logs",
                Failure::new(error.kind().to_string()),
            );
        }
    }
}

#[inline(never)]
fn test_error() -> Failure {
    catch_failure("This is a test", || panic!("This is a test")).unwrap_err()
}

#[test]
fn test_dialog_reports_the_panic_site_and_stack() {
    let error = test_error();
    let source = include_str!("desktop.rs")
        .lines()
        .nth(error.line as usize - 1)
        .unwrap();
    assert!(source[error.column as usize - 1..].starts_with("panic!("));
    assert_eq!(error.file, file!());
    let report = Diagnostics::for_test().report(
        "Test Error Dialog",
        &error,
        ReportContext::Desktop(&Preferences::default()),
    );
    assert!(report.contains("Failure: This is a test"));
    assert!(report.contains(&format!(
        "Source File: {}\nLine Number: {}\nColumn Number: {}",
        file!(),
        error.line,
        error.column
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
