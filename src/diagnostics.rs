use crate::{
    NAME,
    failure::Failure,
    storage::{Preferences, log_dir},
};
use chrono::Utc;
use std::{
    collections::{HashSet, VecDeque},
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    time::Instant,
};
use sysinfo::{MemoryRefreshKind, Pid, ProcessRefreshKind, ProcessesToUpdate, RefreshKind, System};

const MAX_FILES: usize = 5;
const MAX_EVENTS: usize = 200;
const MAX_ACTIVITIES: usize = 100;

const UNKNOWN: &str = "Unknown";

fn installation() -> &'static str {
    if cfg!(target_os = "linux") {
        if Path::new("/.flatpak-info").exists() || env::var_os("FLATPAK_ID").is_some() {
            return "Flatpak";
        }
        if env::var_os("APPIMAGE").is_some() {
            return "AppImage";
        }
        if env::var_os("SNAP").is_some() {
            return "Snap";
        }
    }
    if cfg!(target_os = "macos")
        && env::current_exe().is_ok_and(|path| path.to_string_lossy().contains(".app/Contents/"))
    {
        return "macOS app";
    }
    "Portable / unrecognized"
}

fn session_value(value: &str) -> &str {
    if (1..=64).contains(&value.len())
        && value
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b":._-".contains(&c))
    {
        value
    } else {
        UNKNOWN
    }
}

fn linux_session() -> String {
    if !cfg!(target_os = "linux") {
        return String::new();
    }
    let desktop = env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    let display = env::var("XDG_SESSION_TYPE").unwrap_or_default();
    format!(
        "Desktop Environment: {}\nDisplay Server: {}\n",
        session_value(&desktop),
        session_value(&display)
    )
}

fn memory_usage() -> (String, String) {
    let mut system = System::new();
    system.refresh_memory_specifics(MemoryRefreshKind::nothing().with_ram());
    let pid = Pid::from_u32(std::process::id());
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid]),
        false,
        ProcessRefreshKind::nothing().with_memory(),
    );
    let available = if system.total_memory() > 0 {
        system.available_memory().to_string()
    } else {
        UNKNOWN.into()
    };
    let resident = system
        .process(pid)
        .map_or_else(|| UNKNOWN.into(), |p| p.memory().to_string());
    (available, resident)
}

fn is_rust_rover(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    matches!(
        name.trim_end_matches(".exe"),
        "rustrover" | "rustrover64" | "rustrover.sh"
    )
}

fn launched_by_rust_rover() -> bool {
    let refresh = RefreshKind::nothing().with_processes(ProcessRefreshKind::nothing());
    let system = System::new_with_specifics(refresh);
    let mut pid = Pid::from_u32(std::process::id());
    let mut visited = HashSet::new();
    while visited.insert(pid) {
        let Some(process) = system.process(pid) else {
            break;
        };
        if is_rust_rover(&process.name().to_string_lossy()) {
            return true;
        }
        let Some(parent) = process.parent() else {
            break;
        };
        pid = parent;
    }
    false
}

#[cfg(windows)]
fn attach_console() {
    use windows_sys::Win32::System::Console::{
        ATTACH_PARENT_PROCESS, AllocConsole, AttachConsole, GetStdHandle, STD_OUTPUT_HANDLE,
    };
    // Preserve an existing IDE pipe. These Win32 calls take only constant IDs.
    unsafe {
        let output = GetStdHandle(STD_OUTPUT_HANDLE);
        let missing =
            output.is_null() || output == windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
        if missing && AttachConsole(ATTACH_PARENT_PROCESS) == 0 {
            AllocConsole();
        }
    }
}

pub(crate) enum ReportContext<'a> {
    FatalStartup,
    Desktop(&'a Preferences),
}

pub(crate) struct Diagnostics {
    start: Instant,
    ui_thread: std::thread::ThreadId,
    rust_rover: bool,
    events: VecDeque<String>,
    directory: Option<PathBuf>,
    current: Option<PathBuf>,
}

impl Diagnostics {
    pub fn new() -> Self {
        let rust_rover = launched_by_rust_rover();
        #[cfg(windows)]
        if rust_rover {
            attach_console();
        }
        Self {
            start: Instant::now(),
            ui_thread: std::thread::current().id(),
            rust_rover,
            events: VecDeque::new(),
            directory: log_dir(),
            current: None,
        }
    }

    #[cfg(test)]
    pub fn for_test() -> Self {
        Self {
            directory: None,
            rust_rover: false,
            ..Self::new()
        }
    }

    pub fn current_log(&self) -> Option<&Path> {
        self.current.as_deref()
    }

    pub fn under_rust_rover(&self) -> bool {
        self.rust_rover
    }

    pub fn record_generation(&mut self, settings: &Preferences) {
        self.write_event("Generate passwords", Some(settings));
    }

    pub fn record(&mut self, event: &'static str) {
        self.write_event(event, None);
    }

    fn write_event(&mut self, event: &'static str, settings: Option<&Preferences>) {
        let now = Utc::now();
        let mut line = format!("{} {event}", now.to_rfc3339());
        // Keep settings out of the activity and log excerpts in shared reports.
        let event_end = line.len();
        if let Some(settings) = settings {
            line.push(' ');
            line.push_str(&serde_json::json!(settings).to_string());
        }
        if self.rust_rover {
            // Closing an IDE pipe must not interrupt the desktop session.
            let _ = writeln!(io::stdout(), "{line}");
        }
        if self.events.len() == MAX_EVENTS {
            self.events.pop_front();
        }
        let filename = format!("password-{}.log", now.format("%Y%m%d"));
        if self.append(&filename, &line).is_err() && self.rust_rover {
            eprintln!("Could not write the application log.");
        }
        line.truncate(event_end);
        self.events.push_back(line);
    }

    fn append(&mut self, name: &str, line: &str) -> io::Result<()> {
        let directory = self.directory.as_deref().ok_or(io::ErrorKind::NotFound)?;
        let path = directory.join(name);
        let changed = self.current.as_ref() != Some(&path);
        if changed {
            fs::create_dir_all(directory)?;
        }
        let mut file = fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(&path)?;
        writeln!(file, "{line}")?;
        if changed {
            prune(directory)?;
            self.current = Some(path);
        }
        Ok(())
    }

    pub fn report(
        &mut self,
        operation: &'static str,
        failure: &Failure,
        context: ReportContext<'_>,
    ) -> String {
        let (fatal, theme, settings) = match context {
            ReportContext::FatalStartup => {
                (true, UNKNOWN, "Settings have not been loaded yet.".into())
            }
            ReportContext::Desktop(settings) => (
                false,
                if settings.dark { "Dark" } else { "Light" },
                format!("~~~json\n{:#}\n~~~", serde_json::json!(settings)),
            ),
        };
        let uptime = self.start.elapsed();
        let thread = failure.thread;
        let Failure {
            message,
            file,
            line,
            column,
            stack,
            ..
        } = failure;
        let time = Utc::now();
        let id = rand::random::<u64>();
        let is_ui = thread == self.ui_thread;
        self.record(operation);
        let version = env!("CARGO_PKG_VERSION");
        let os = System::long_os_version().unwrap_or_else(|| env::consts::OS.into());
        let arch = env::consts::ARCH;
        let backend = wry::webview_version().unwrap_or_else(|_| UNKNOWN.into());
        let commit = option_env!("GIT_SHA").unwrap_or(UNKNOWN);
        let compiler = option_env!("RUST_VERSION").unwrap_or(UNKNOWN);
        let target = env!("BUILD_TARGET");
        let installation = installation();
        let kernel = System::kernel_version().unwrap_or_else(|| UNKNOWN.into());
        let session = linux_session();
        let os_arch = System::cpu_arch();
        let processors =
            std::thread::available_parallelism().map_or_else(|_| UNKNOWN.into(), |n| n.to_string());
        let (available, resident) = memory_usage();
        let build = if cfg!(debug_assertions) {
            "Debug"
        } else {
            "Release"
        };
        let activity = self
            .events
            .iter()
            .skip(self.events.len().saturating_sub(MAX_ACTIVITIES));
        let activity = activity.cloned().collect::<Vec<_>>().join("\n");
        let logs = self.events.make_contiguous().join("\n");
        format!(
            "## Application Information
~~~text
Application Name: {NAME}
Application Version: {version}
Git Commit SHA: {commit}
Build Configuration: {build}
Build Target: {target}
Rust Compiler: {compiler}
Installation Type: {installation}
Application Uptime: {uptime:?}
~~~

## Environment
~~~text
Operating system: {os}
Kernel Version: {kernel}
{session}OS Architecture: {os_arch}
Process Architecture: {arch}
Available Logical Processors: {processors}
Available System Memory (bytes): {available}
Process Working Set (bytes): {resident}
Theme: {theme}
Windowing Backend: Tao / Wry
WebView: {backend}
~~~

## Execution Context
~~~text
Timestamp UTC: {time}
Correlation ID: {id:016x}
Current Operation: {operation}
Thread: {thread:?}
Is UI Thread: {is_ui}
Fatal Error: {fatal}
Failure: {message}
Source File: {file}
Line Number: {line}
Column Number: {column}
~~~

## Stack Trace
~~~text
{stack}
~~~

## Current Settings
{settings}

## Recent Application Activity (UTC)
~~~text
{activity}
~~~

## Recent Application Logs (UTC)
~~~text
{logs}
~~~"
        )
    }
}

fn prune(directory: &Path) -> io::Result<()> {
    let mut files = Vec::new();
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let date = name
            .strip_prefix("password-")
            .and_then(|s| s.strip_suffix(".log"));
        if date.is_some_and(|s| s.len() == 8 && s.bytes().all(|b| b.is_ascii_digit())) {
            files.push(entry.path());
        }
    }
    files.sort_unstable();
    for path in files.iter().rev().skip(MAX_FILES) {
        fs::remove_file(path)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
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
            crate::failure::catch_failure("Worker failed", || panic!("private candidate"))
                .unwrap_err()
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
}
