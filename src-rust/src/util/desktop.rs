//! Handing a file, a folder or a URL to the desktop, which decides what opens it.
//!
//! **Responsible for the handoff and nothing past it.** The default handler is
//! the desktop's choice, and a handler that fails *after* taking the target —
//! no file manager registered for directories, say — is invisible here, because
//! waiting for it would make a click block on another application's lifetime.
//! Only a failure to launch `xdg-open` at all is reported.
//!
//! **Not a way to run a program.** The target is data handed to one fixed
//! program; callers choose what to open, never what opens it.
//!
//! Linux only, like the browser launch it was extracted from.

use std::ffi::OsStr;
use std::io;
use std::process::Stdio;

/// Hand `target` to the desktop's default handler and return without waiting.
///
/// `tokio::process` so the handoff leaves nothing behind: `xdg-open` exits the
/// moment it has handed off, and a `std::process::Child` dropped without a
/// `wait` would sit in the process table as a zombie for as long as this process
/// lives — one per click, in a server. Tokio keeps an orphan queue and reaps on
/// `SIGCHLD`. `async` because the spawn needs the reactor, and a caller that
/// reached this from `spawn_blocking` would panic rather than misbehave quietly.
///
/// The error is the launch failing, usually `NotFound` because `xdg-open` is not
/// installed; it does not name the program, so a caller reporting it to a person
/// should.
pub async fn open(target: impl AsRef<OsStr>) -> io::Result<()> {
    tokio::process::Command::new("xdg-open")
        .arg(target)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
}
