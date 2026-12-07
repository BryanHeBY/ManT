//! Bounded Unix PTY test harness in pure Rust (zero Python subprocesses).
//!
//! Keeps disposable session leaders alive through all post-child checks via a
//! single-threaded re-exec supervisor so macOS XNU never revokes the
//! controlling terminal before `tcgetattr` verifies terminal restoration.

#![allow(dead_code)]

use std::{
    collections::BTreeMap,
    env,
    ffi::OsString,
    fs::{self, File},
    io::{self, Read as _, Seek as _, SeekFrom, Write as _},
    os::{
        fd::{AsFd as _, OwnedFd},
        unix::process::ExitStatusExt as _,
    },
    path::PathBuf,
    process::{Child, Command, ExitStatus, Stdio},
    sync::atomic::{AtomicU64, Ordering},
    thread,
    time::{Duration, Instant},
};

use rustix::{
    event::{PollFd, PollFlags, Timespec, poll},
    fs::{Mode, OFlags, fcntl_getfl, fcntl_setfl, open},
    io::{Errno, FdFlags, fcntl_setfd, read as rustix_read, write as rustix_write},
    process::{Pid, Signal, ioctl_tiocsctty, kill_process, kill_process_group, setsid},
    pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt},
    termios::{
        ControlModes, InputModes, LocalModes, OutputModes, Termios, Winsize, tcgetattr,
        tcsetwinsize,
    },
};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Comparable snapshot of terminal attributes independent of OS `Termios` layout.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct TerminalModeSnapshot {
    pub(crate) input_modes: InputModes,
    pub(crate) output_modes: OutputModes,
    pub(crate) control_modes: ControlModes,
    pub(crate) local_modes: LocalModes,
    pub(crate) input_speed: u32,
    pub(crate) output_speed: u32,
    pub(crate) special_codes: String,
}

impl TerminalModeSnapshot {
    pub(crate) fn from_termios(termios: &Termios) -> Self {
        Self {
            input_modes: termios.input_modes,
            output_modes: termios.output_modes,
            control_modes: termios.control_modes,
            local_modes: termios.local_modes,
            input_speed: termios.input_speed(),
            output_speed: termios.output_speed(),
            special_codes: format!("{:?}", termios.special_codes),
        }
    }

    /// Compare configuration, excluding only Darwin's pending-input state.
    ///
    /// XNU `ttioctl` sets `PENDIN` when `ICANON` is restored with `TCSANOW`,
    /// then ORs it into the requested flags. It is not an un-restored user mode.
    pub(crate) fn normalized(&self, darwin: bool) -> Self {
        let mut copy = self.clone();
        if darwin {
            copy.local_modes &= !LocalModes::PENDIN;
        }
        copy
    }

    pub(crate) fn normalized_host(&self) -> Self {
        self.normalized(cfg!(target_os = "macos"))
    }
}

/// Non-blocking PTY read outcome distinguishing EOF/EIO closure from EAGAIN.
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum ChunkRead {
    Data(Vec<u8>),
    Closed,
    WouldBlock,
}

/// Read one non-blocking chunk from a PTY master fd.
pub(crate) fn read_chunk(fd: impl rustix::fd::AsFd) -> Result<ChunkRead, Errno> {
    let mut buffer = vec![0u8; 65_536];
    match rustix_read(fd, &mut buffer) {
        Ok(0) | Err(Errno::IO) => Ok(ChunkRead::Closed),
        Ok(count) => {
            buffer.truncate(count);
            Ok(ChunkRead::Data(buffer))
        }
        Err(Errno::AGAIN) => Ok(ChunkRead::WouldBlock),
        Err(error) => Err(error),
    }
}

/// Drain queued PTY bytes after process exit without spinning or outliving `deadline`.
pub(crate) fn drain_with<F, N>(
    mut read_next: F,
    mut now: N,
    output: &mut Vec<u8>,
    deadline: Instant,
) -> Result<(), &'static str>
where
    F: FnMut() -> Result<ChunkRead, Errno>,
    N: FnMut() -> Instant,
{
    loop {
        if now() >= deadline {
            return Err("PTY drain timed out");
        }
        match read_next() {
            Ok(ChunkRead::Data(chunk)) if !chunk.is_empty() => output.extend_from_slice(&chunk),
            Ok(ChunkRead::Data(_) | ChunkRead::Closed | ChunkRead::WouldBlock) => return Ok(()),
            Err(error) => panic!("unexpected PTY drain read error: {error}"),
        }
    }
}

pub(crate) fn open_pty() -> io::Result<(OwnedFd, OwnedFd)> {
    let master = openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY).map_err(io::Error::from)?;
    fcntl_setfd(&master, FdFlags::CLOEXEC).map_err(io::Error::from)?;
    grantpt(&master).map_err(io::Error::from)?;
    unlockpt(&master).map_err(io::Error::from)?;
    let slave_name = ptsname(&master, Vec::new()).map_err(io::Error::from)?;
    let slave = open(
        slave_name.as_c_str(),
        OFlags::RDWR | OFlags::NOCTTY | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .map_err(io::Error::from)?;
    Ok((master, slave))
}

pub(crate) fn set_nonblocking(fd: &OwnedFd) -> io::Result<()> {
    let flags = fcntl_getfl(fd).map_err(io::Error::from)?;
    fcntl_setfl(fd, flags | OFlags::NONBLOCK).map_err(io::Error::from)
}

pub(crate) fn set_winsize(slave: &OwnedFd, rows: u16, cols: u16) -> io::Result<()> {
    tcsetwinsize(
        slave,
        Winsize {
            ws_row: rows,
            ws_col: cols,
            ws_xpixel: 0,
            ws_ypixel: 0,
        },
    )
    .map_err(io::Error::from)
}

pub(crate) fn write_all_fd(fd: &OwnedFd, mut bytes: &[u8]) -> io::Result<()> {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !bytes.is_empty() {
        match rustix_write(fd, bytes) {
            Ok(written) => bytes = &bytes[written..],
            Err(Errno::AGAIN) => {
                if Instant::now() >= deadline {
                    return Err(io::Error::new(
                        io::ErrorKind::TimedOut,
                        "PTY write timed out",
                    ));
                }
                thread::sleep(Duration::from_millis(5));
            }
            Err(error) => return Err(io::Error::from(error)),
        }
    }
    Ok(())
}

pub(crate) fn poll_readable(fd: &OwnedFd, timeout: Duration) -> io::Result<bool> {
    let mut fds = [PollFd::new(fd, PollFlags::IN | PollFlags::HUP)];
    let ts = Timespec::try_from(timeout).unwrap_or(Timespec {
        tv_sec: i64::MAX,
        tv_nsec: 0,
    });
    let ready = poll(&mut fds, Some(&ts)).map_err(io::Error::from)?;
    Ok(ready > 0)
}

pub(crate) fn send_signal(child: &Child, signal: Signal) -> io::Result<()> {
    let pid = Pid::from_raw(i32::try_from(child.id()).expect("valid child pid"))
        .expect("nonzero child pid");
    kill_process(pid, signal).map_err(io::Error::from)
}

#[allow(unsafe_code)] // Test-only SIGHUP ignore after child exits inside disposable session leader.
pub(crate) fn ignore_sighup() {
    unsafe {
        libc::signal(libc::SIGHUP, libc::SIG_IGN);
    }
}

/// Become a fresh session leader inside a disposable single-threaded test child.
pub(crate) fn enter_session() {
    setsid().expect("enter disposable PTY session");
}

/// Spawn the current test executable running one exact child test inside a
/// disposable session with a strict 25-second watchdog.
pub(crate) fn run_in_session_child(test_name: &str, extra_env: &[(&str, &str)]) {
    let exe = env::current_exe().expect("current test executable");
    let mut command = Command::new(exe);
    command
        .args(["--exact", test_name, "--nocapture"])
        .stdin(Stdio::null());
    for (key, value) in extra_env {
        command.env(key, value);
    }
    let mut child = command.spawn().expect("spawn PTY session supervisor");
    let deadline = Instant::now() + Duration::from_secs(25);
    loop {
        if let Some(status) = child.try_wait().expect("poll session supervisor") {
            assert!(
                status.success(),
                "PTY session supervisor `{test_name}` failed: {status:?}"
            );
            return;
        }
        if Instant::now() >= deadline {
            if let Some(pid) = i32::try_from(child.id()).ok().and_then(Pid::from_raw) {
                let _ = kill_process_group(pid, Signal::KILL);
            }
            let _ = child.kill();
            let _ = child.wait();
            panic!("PTY session supervisor `{test_name}` timed out");
        }
        thread::sleep(Duration::from_millis(20));
    }
}

pub(crate) fn contains_bytes(haystack: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty() && haystack.windows(needle.len()).any(|w| w == needle)
}

pub(crate) fn exit_code_compat(status: ExitStatus) -> i32 {
    status
        .code()
        .unwrap_or_else(|| status.signal().map_or(-1, |sig| -sig))
}

pub(crate) fn create_temp_file(label: &str) -> (PathBuf, File) {
    let id = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let path = env::temp_dir().join(format!("mant-pty-{label}-{}-{id}", std::process::id()));
    let file = fs::OpenOptions::new()
        .create(true)
        .truncate(true)
        .read(true)
        .write(true)
        .open(&path)
        .expect("create temp diagnostics file");
    (path, file)
}

pub(crate) struct SessionCheck<'a> {
    pub(crate) program: &'a str,
    pub(crate) args: &'a [&'a str],
    pub(crate) expected_interactive: bool,
    pub(crate) env: &'a BTreeMap<OsString, OsString>,
    pub(crate) stdin_bytes: Option<&'a [u8]>,
    pub(crate) returncodes: &'a [i32],
    pub(crate) diagnostic: Option<&'a [u8]>,
    pub(crate) wait_for_raw: bool,
}

/// Run one command attached to a freshly acquired controlling PTY and verify
/// output, interactivity, exit status, and exact `termios` restoration.
pub(crate) fn check_in_session<F>(spec: &SessionCheck<'_>, mut action: Option<F>) -> Vec<u8>
where
    F: FnMut(&Child, &OwnedFd),
{
    let (master, slave) = open_pty().expect("openpty");
    ioctl_tiocsctty(&slave).expect("TIOCSCTTY");
    set_winsize(&slave, 16, 70).expect("TIOCSWINSZ");
    let original = TerminalModeSnapshot::from_termios(&tcgetattr(&slave).expect("tcgetattr"));
    set_nonblocking(&master).expect("set master nonblocking");

    let (diag_path, mut diag_file) = create_temp_file("diag");
    let diag_stderr = diag_file.try_clone().expect("clone diagnostics file");
    let stdout_fd = slave.as_fd().try_clone_to_owned().expect("clone slave fd");
    let stdin_cfg = if spec.stdin_bytes.is_some() {
        Stdio::piped()
    } else {
        Stdio::from(slave.as_fd().try_clone_to_owned().expect("clone slave fd"))
    };

    let mut command = Command::new(spec.program);
    command
        .args(spec.args)
        .stdin(stdin_cfg)
        .stdout(Stdio::from(stdout_fd))
        .stderr(Stdio::from(diag_stderr))
        .env_clear()
        .envs(spec.env);

    let mut child = command.spawn().expect("spawn child in PTY");
    let result = run_pty_loop(&mut child, &master, &slave, spec, &mut action);

    let _ = diag_file.seek(SeekFrom::Start(0));
    let mut diagnostics = Vec::new();
    let _ = diag_file.read_to_end(&mut diagnostics);
    drop(diag_file);
    let _ = fs::remove_file(&diag_path);

    let actual_termios = tcgetattr(&slave).expect("post-child tcgetattr");
    let actual = TerminalModeSnapshot::from_termios(&actual_termios);
    ignore_sighup();
    drop(master);
    drop(slave);

    let (status, output) = match result {
        Ok(pair) => pair,
        Err(message) => {
            let _ = child.kill();
            let _ = child.wait();
            panic!(
                "{message}\ndiagnostics: {}",
                String::from_utf8_lossy(&diagnostics)
            );
        }
    };

    let code = exit_code_compat(status);
    assert!(
        spec.returncodes.contains(&code),
        "unexpected exit code {code} (expected {:?}) for {:?}\ndiagnostics: {}",
        spec.returncodes,
        spec.args,
        String::from_utf8_lossy(&diagnostics)
    );
    if let Some(expected_diag) = spec.diagnostic {
        assert!(
            contains_bytes(&diagnostics, expected_diag),
            "expected diagnostic {:?}, got {:?}",
            String::from_utf8_lossy(expected_diag),
            String::from_utf8_lossy(&diagnostics)
        );
    } else {
        assert_eq!(
            diagnostics,
            Vec::<u8>::new(),
            "unexpected stderr for {:?}: {}",
            spec.args,
            String::from_utf8_lossy(&diagnostics)
        );
    }
    let interactive = contains_bytes(&output, b"\x1b[?1049h");
    assert_eq!(
        interactive,
        spec.expected_interactive,
        "unexpected interactive state for {:?}: {:?}",
        spec.args,
        String::from_utf8_lossy(&output[..output.len().min(500)])
    );
    assert_eq!(
        actual.normalized_host(),
        original.normalized_host(),
        "terminal mode leaked for {:?}",
        spec.args
    );
    if interactive {
        assert!(
            contains_bytes(&output, b"\x1b[?1049l"),
            "alternate screen not restored for {:?}",
            spec.args
        );
    }
    output
}

fn run_pty_loop<F>(
    child: &mut Child,
    master: &OwnedFd,
    slave: &OwnedFd,
    spec: &SessionCheck<'_>,
    action: &mut Option<F>,
) -> Result<(ExitStatus, Vec<u8>), String>
where
    F: FnMut(&Child, &OwnedFd),
{
    if let Some(stdin_bytes) = spec.stdin_bytes
        && let Some(mut pipe) = child.stdin.take()
    {
        pipe.write_all(stdin_bytes)
            .map_err(|error| format!("write child stdin: {error}"))?;
    }
    let mut output = Vec::new();
    let mut action_sent = false;
    let mut eof = false;
    let deadline = Instant::now() + Duration::from_secs(15);

    while Instant::now() < deadline {
        if !eof && poll_readable(master, Duration::from_millis(50)).unwrap_or(false) {
            match read_chunk(master) {
                Ok(ChunkRead::Data(chunk)) => output.extend_from_slice(&chunk),
                Ok(ChunkRead::Closed) => eof = true,
                Ok(ChunkRead::WouldBlock) => {}
                Err(error) => return Err(format!("PTY read error: {error}")),
            }
        } else {
            thread::sleep(Duration::from_millis(10));
        }

        let raw = tcgetattr(slave).is_ok_and(|t| !t.local_modes.contains(LocalModes::ICANON));
        if contains_bytes(&output, b"\x1b[?1049h") && !action_sent && (!spec.wait_for_raw || raw) {
            if let Some(callback) = action.as_mut() {
                callback(child, master);
            } else {
                write_all_fd(master, b"q").map_err(|error| format!("write quit key: {error}"))?;
            }
            action_sent = true;
        }
        if let Some(status) = child
            .try_wait()
            .map_err(|error| format!("poll child: {error}"))?
        {
            drain_with(|| read_chunk(master), Instant::now, &mut output, deadline)
                .map_err(str::to_owned)?;
            return Ok((status, output));
        }
    }
    let tail = &output[output.len().saturating_sub(500)..];
    Err(format!(
        "display timed out: {:?}: {:?}",
        spec.args,
        String::from_utf8_lossy(tail)
    ))
}

/// Clean base environment with `TERM=xterm-256color`, `NO_COLOR=1`, no `CLICOLOR_FORCE`.
pub(crate) fn base_environment() -> BTreeMap<OsString, OsString> {
    let mut map: BTreeMap<OsString, OsString> = env::vars_os().collect();
    map.insert(OsString::from("TERM"), OsString::from("xterm-256color"));
    map.insert(OsString::from("NO_COLOR"), OsString::from("1"));
    map.remove(&OsString::from("CLICOLOR_FORCE"));
    map
}

/// Parse CSI SGR foreground colors and assert every `'z'` continuation glyph has fg `92`.
pub(crate) fn assert_green_z_glyphs(text: &str, width: u16) -> usize {
    let mut foreground: Option<u16> = None;
    let mut glyphs = 0usize;
    let bytes = text.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == 0x1b && i + 1 < bytes.len() && bytes[i + 1] == b'[' {
            let mut j = i + 2;
            while j < bytes.len() && !(0x40..=0x7e).contains(&bytes[j]) {
                j += 1;
            }
            if j < bytes.len() {
                if bytes[j] == b'm' {
                    let params = &text[i + 2..j];
                    for part in params.split(';') {
                        let code: u16 = if part.is_empty() {
                            0
                        } else {
                            part.parse().unwrap_or(0)
                        };
                        if matches!(code, 0 | 39) {
                            foreground = None;
                        } else if matches!(code, 30..=37 | 90..=97) {
                            foreground = Some(code);
                        }
                    }
                }
                i = j + 1;
                continue;
            }
        }
        let ch = text[i..].chars().next().expect("valid utf8");
        if ch == 'z' {
            assert_eq!(
                foreground,
                Some(92),
                "width={width}: expected green (92) on continuation glyph 'z', got {foreground:?} in {text:?}"
            );
            glyphs += 1;
        }
        i += ch.len_utf8();
    }
    glyphs
}
