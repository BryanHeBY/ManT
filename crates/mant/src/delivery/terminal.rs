//! Terminal lifecycle boundary that always restores the host terminal.

use std::io;
#[cfg(not(target_os = "wasi"))]
use std::{
    panic,
    time::{Duration, Instant},
};

#[cfg(not(target_os = "wasi"))]
use crossterm::event;
#[cfg(not(target_os = "wasi"))]
use ratatui::Terminal;

#[cfg(any(not(target_os = "wasi"), feature = "roff"))]
use mant_ui::App;
use mant_ui::{ReaderOptions, ReaderServices};

#[cfg(unix)]
use super::signals::TerminationSignals;

#[cfg(not(target_os = "wasi"))]
mod backend;
#[cfg(not(target_os = "wasi"))]
mod session;
#[cfg(any(target_os = "wasi", test))]
mod wasi;

#[cfg(not(target_os = "wasi"))]
const TERMINATION_POLL_INTERVAL: Duration = Duration::from_millis(50);

#[cfg(all(not(unix), not(target_os = "wasi")))]
struct TerminationSignals;

// Keep the event-loop boundary identical to the Unix signal adapter. Windows
// has no POSIX termination registrations or deferred signal to consume, so
// these deliberately fallible, receiver-based operations are no-ops there.
#[cfg(all(not(unix), not(target_os = "wasi")))]
#[allow(clippy::unnecessary_wraps, clippy::unused_self)]
impl TerminationSignals {
    fn install() -> io::Result<Self> {
        Ok(Self)
    }

    const fn take(&self) -> Option<i32> {
        None
    }

    fn terminate(self, _signal: i32) -> io::Result<()> {
        Ok(())
    }
}

/// Run a process-owned terminal around the caller's existing snapshots.
pub(crate) fn run_reader(
    options: ReaderOptions,
    services: &mut ReaderServices<'_>,
) -> io::Result<()> {
    #[cfg(not(target_os = "wasi"))]
    {
        session::run(options, services)
    }
    #[cfg(target_os = "wasi")]
    {
        wasi::run(options, services)
    }
}

#[cfg(feature = "roff")]
pub(crate) fn run_native_reader(
    app: App,
    services: &mut ReaderServices<'_>,
    mut open: impl FnMut(
        &mant_protocol::DocumentOpenTarget,
    ) -> Result<mant_loader::ResolvedWithLinkLayout, String>,
) -> io::Result<()> {
    #[cfg(not(target_os = "wasi"))]
    {
        session::run_app(app, services, |app, services| {
            app.service_pending_with_native_links(services, &mut open)
        })
    }
    #[cfg(target_os = "wasi")]
    {
        wasi::run_app(app, services, |app, services| {
            app.service_pending_with_native_links(services, &mut open)
        })
    }
}

#[cfg(all(test, unix))]
mod tests;
