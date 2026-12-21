use std::{
    backtrace::Backtrace,
    cell::Cell,
    panic::{self, Location, UnwindSafe},
    sync::Once,
    thread::{self, ThreadId},
};

#[derive(Debug)]
pub(crate) struct Failure {
    pub message: String,
    pub file: String,
    pub line: u32,
    pub column: u32,
    pub thread: ThreadId,
    pub stack: Backtrace,
}

impl Failure {
    #[track_caller]
    pub fn new(message: impl Into<String>) -> Self {
        Self::capture(message.into(), Location::caller())
    }

    fn capture(message: String, location: &Location<'_>) -> Self {
        Self {
            message,
            file: location.file().to_owned(),
            line: location.line(),
            column: location.column(),
            thread: thread::current().id(),
            stack: Backtrace::force_capture(),
        }
    }
}

// A panic's original stack is gone by the time catch_unwind returns.
// Keep the capture local to the thread and scope that will handle it.
thread_local! {
    static LABEL: Cell<Option<&'static str>> = const { Cell::new(None) };
    static CAPTURE: Cell<Option<Failure>> = const { Cell::new(None) };
}

pub(crate) fn catch_failure<T>(
    label: &'static str,
    action: impl FnOnce() -> T + UnwindSafe,
) -> Result<T, Failure> {
    static INSTALL: Once = Once::new();
    INSTALL.call_once(|| {
        let previous = panic::take_hook();
        panic::set_hook(Box::new(move |info| {
            if let Some(label) = LABEL.get() {
                // Never include an arbitrary panic payload in a shareable report.
                if let Some(location) = info.location() {
                    CAPTURE.set(Some(Failure::capture(label.into(), location)));
                }
            } else {
                previous(info);
            }
        }));
    });
    let outer = LABEL.replace(Some(label));
    let result = panic::catch_unwind(action);
    LABEL.set(outer);
    let captured = CAPTURE.take();
    result.map_err(|_| captured.unwrap_or_else(|| Failure::new(label)))
}
