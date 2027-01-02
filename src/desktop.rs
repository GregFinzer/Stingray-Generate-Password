use crate::{
    REPOSITORY,
    diagnostics::{Diagnostics, ReportContext},
    dictionary::Dictionary,
    failure::{Failure, catch_failure},
    generator::Generator,
    options::Options,
    storage::{self, Preferences, Theme as AppTheme},
};
#[cfg(not(target_os = "linux"))]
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
    Theme(AppTheme),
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

pub(crate) trait Platform {
    fn send(&mut self, data: Value) -> bool;
    fn set_theme(&mut self, theme: WindowTheme);
    fn copy(&mut self, text: &str) -> bool;
    fn report_path(&self) -> Option<PathBuf>;
    fn open(&mut self, path: &std::path::Path) -> io::Result<()>;
    fn post_message(&mut self) -> impl FnOnce(Message) + Send + 'static;
}

pub(crate) struct Native {
    pub view: WebView,
    pub window: Window,
    pub proxy: EventLoopProxy<Message>,
    #[cfg(not(target_os = "linux"))]
    pub clipboard: Option<Clipboard>,
}

impl Platform for Native {
    fn send(&mut self, data: Value) -> bool {
        self.view
            .evaluate_script(&format!("receive({data})"))
            .is_ok()
    }

    fn set_theme(&mut self, theme: WindowTheme) {
        #[cfg(target_os = "linux")]
        {
            use gtk::prelude::*;
            use tao::platform::unix::WindowExtUnix;

            let context = self.window.gtk_window().style_context();
            if theme == WindowTheme::Dark {
                context.add_class("stingray-dark");
            } else {
                context.remove_class("stingray-dark");
            }
        }
        self.window.set_theme(Some(theme));
    }

    fn copy(&mut self, text: &str) -> bool {
        #[cfg(target_os = "linux")]
        {
            gtk::gdk::Display::default()
                .and_then(|display| gtk::Clipboard::default(&display))
                .is_some_and(|clipboard| {
                    clipboard.set_text(text);
                    true
                })
        }
        #[cfg(not(target_os = "linux"))]
        {
            if self.clipboard.is_none() {
                self.clipboard = Clipboard::new().ok();
            }
            self.clipboard
                .as_mut()
                .is_some_and(|clipboard| clipboard.set_text(text).is_ok())
        }
    }

    fn report_path(&self) -> Option<PathBuf> {
        rfd::FileDialog::new()
            .set_title("Save Error Report")
            .set_file_name("Stingray-Error.md")
            .add_filter("Markdown", &["md"])
            .save_file()
    }

    fn open(&mut self, path: &std::path::Path) -> io::Result<()> {
        open::that(path)
    }

    fn post_message(&mut self) -> impl FnOnce(Message) + Send + 'static {
        let proxy = self.proxy.clone();
        move |message| {
            // The window may have closed during generation.
            let _ = proxy.send_event(message);
        }
    }
}

pub(crate) struct Desktop<P> {
    dictionary: Arc<Dictionary>,
    pub platform: P,
    settings_path: Option<PathBuf>,
    log: Diagnostics,
    preferences: Preferences,
    current: Options,
    output: String,
    closing: bool,
    busy: bool,
}

impl<P: Platform> Desktop<P> {
    pub fn new(
        dictionary: Arc<Dictionary>,
        platform: P,
        settings_path: Option<PathBuf>,
        log: Diagnostics,
    ) -> Self {
        Self {
            dictionary,
            platform,
            settings_path,
            log,
            preferences: Preferences::default(),
            current: Options::default(),
            output: String::new(),
            closing: false,
            busy: false,
        }
    }

    fn send(&mut self, data: Value) {
        if !self.platform.send(data) {
            self.log.record("Updating window failed");
        }
    }

    fn failure(&mut self, operation: &'static str, error: Failure) {
        let settings = Preferences {
            options: self.current.clone(),
            theme: self.preferences.theme,
        };
        let report = self
            .log
            .report(operation, &error, ReportContext::Desktop(&settings));
        self.send(json!({"report":report,"operation":operation}));
    }

    fn path(&self) -> io::Result<&std::path::Path> {
        self.settings_path
            .as_deref()
            .ok_or(io::ErrorKind::NotFound.into())
    }

    fn ready(&mut self) {
        self.log.record("Loading preferences");
        let result = self
            .path()
            .and_then(|path| Preferences::load(path, &self.dictionary));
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
        if let Err(error) = self.path().and_then(|path| self.preferences.save(path)) {
            self.closing = true;
            self.failure("Saving preferences", Failure::new(error.kind().to_string()));
            return false;
        }
        self.log.record("Main window closed");
        true
    }

    pub fn handle(&mut self, message: Message) -> bool {
        use Message::*;
        let update_theme = matches!(message, Ready | Theme(_));
        match message {
            Ready => self.ready(),
            Exit => return self.close(),
            Dismiss => return self.closing,
            Theme(theme) => {
                self.log.record("Theme changed");
                self.preferences.theme = theme;
            }
            Edit(options) => {
                self.log.record("Settings edited");
                self.current = options;
            }
            Reset => self.reset(),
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
            let theme = if self.preferences.theme == AppTheme::Dark {
                WindowTheme::Dark
            } else {
                WindowTheme::Light
            };
            self.platform.set_theme(theme);
        }
        false
    }

    fn reset(&mut self) {
        self.log.record("Reset settings");
        self.current = Options::default();
        self.preferences.options = self.current.clone();
        self.send(json!({"preferences":self.preferences,"status":"Default settings restored."}));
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
        let post = self.platform.post_message();
        let worker = thread::Builder::new().spawn(move || {
            let output = catch_failure("Password generation panicked", || {
                Generator::new(&options, &dictionary)
                    .map_err(|_| Failure::new("Worker rejected settings"))
                    .map(|generator| generator.generate())
            })
            .flatten();
            post(Message::Generated(output));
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
        if candidate.trim().is_empty() {
            self.send(json!({"invalid":"Check a password is required.", "fields":["candidate"]}));
            return;
        }
        match Generator::new(&self.current, &self.dictionary) {
            Err(error) => self.send(json!({"invalid":error})),
            Ok(generator) => match generator.check(candidate) {
                Err(error) => self.send(json!({"invalid":error, "fields":["candidate"]})),
                Ok(()) => self.send(json!({"status":"Password matches the current settings."})),
            },
        }
    }

    fn copy(&mut self, report: Option<String>) {
        self.log.record("Copy to clipboard");
        let text = report.as_deref().unwrap_or(&self.output);
        let copied = self.platform.copy(text);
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
        if let Some(path) = self.platform.report_path() {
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
        let path = match target {
            Target::Website => Some(PathBuf::from(REPOSITORY)),
            Target::Help => Some(PathBuf::from(env!("CARGO_PKG_HOMEPAGE"))),
            Target::License => Some(format!("{REPOSITORY}/blob/main/LICENSE").into()),
            Target::Issues => Some(format!("{REPOSITORY}/issues/new/choose").into()),
            Target::Logs => storage::log_dir(),
            Target::Latest => self.log.current_log().map(PathBuf::from),
        };
        let result = path
            .ok_or(io::ErrorKind::NotFound.into())
            .and_then(|path| self.platform.open(&path));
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

#[cfg(test)]
mod tests;
