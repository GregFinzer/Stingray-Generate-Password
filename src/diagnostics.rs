use crate::{NAME, storage::log_dir};
use chrono::Utc;
use std::{
    collections::{HashSet, VecDeque},
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    time::Instant,
};
use sysinfo::{Pid, ProcessRefreshKind, RefreshKind, System};

const MAX_FILES: usize = 5;
const MAX_EVENTS: usize = 200;
const MAX_ACTIVITIES: usize = 100;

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

pub(crate) struct Diagnostics {
    start: Instant,
    console: bool,
    events: VecDeque<String>,
    current: Option<PathBuf>,
}

impl Diagnostics {
    pub fn new() -> Self {
        let console = launched_by_rust_rover();
        #[cfg(windows)]
        if console {
            attach_console();
        }
        Self {
            start: Instant::now(),
            console,
            events: VecDeque::new(),
            current: None,
        }
    }

    pub fn current_log(&self) -> Option<&Path> {
        self.current.as_deref()
    }

    // Only application-defined event names may enter the log.
    pub fn record(&mut self, event: &'static str) {
        let now = Utc::now();
        let line = format!("{} {event}", now.to_rfc3339());
        if self.console {
            // Closing an IDE pipe must not interrupt the desktop session.
            let _ = writeln!(io::stdout(), "{line}");
        }
        if self.events.len() == MAX_EVENTS {
            self.events.pop_front();
        }
        let filename = format!("password-{}.log", now.format("%Y%m%d"));
        if self.append(&filename, &line).is_err() && self.console {
            eprintln!("Could not write the application log.");
        }
        self.events.push_back(line);
    }

    fn append(&mut self, name: &str, line: &str) -> io::Result<()> {
        let directory = log_dir().ok_or(io::ErrorKind::NotFound)?;
        let path = directory.join(name);
        let changed = self.current.as_ref() != Some(&path);
        if changed {
            fs::create_dir_all(&directory)?;
        }
        let mut file = fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(&path)?;
        writeln!(file, "{line}")?;
        if changed {
            prune(&directory)?;
            self.current = Some(path);
        }
        Ok(())
    }

    pub fn report(&mut self, operation: &'static str, kind: &str) -> String {
        self.record(operation);
        let version = env!("CARGO_PKG_VERSION");
        let os = System::long_os_version().unwrap_or_else(|| env::consts::OS.into());
        let arch = env::consts::ARCH;
        let backend = wry::webview_version().unwrap_or_default();
        let uptime = self.start.elapsed();
        let thread = std::thread::current().id();
        let time = Utc::now();
        let id = rand::random::<u64>();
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
Build Configuration: {build}
Application Uptime: {uptime:?}
~~~

## Environment
~~~text
Operating system: {os}
Architecture: {arch}
Windowing Backend: Tao / Wry
WebView: {backend}
~~~

## Execution Context
~~~text
Timestamp UTC: {time}
Correlation ID: {id:016x}
Current Operation: {operation}
Thread: {thread:?}
Failure: {kind}
~~~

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
