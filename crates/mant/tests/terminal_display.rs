//! Real Unix PTY checks in pure Rust complementing the platform-neutral output policy matrix.

#![cfg(all(unix, feature = "tui", feature = "pager", feature = "markdown"))]

#[path = "support/display_pty.rs"]
mod display_pty;

use std::{
    env, fs,
    io::Write as _,
    os::fd::{AsFd as _, OwnedFd},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

use display_pty::{
    ChunkRead, SessionCheck, TerminalModeSnapshot, assert_green_z_glyphs, base_environment,
    check_in_session, contains_bytes, drain_with, enter_session, ignore_sighup, open_pty,
    poll_readable, read_chunk, run_in_session_child, send_signal, set_nonblocking, set_winsize,
    write_all_fd,
};
use rustix::{
    io::Errno,
    process::{Signal, getpgrp, getpid, getsid, ioctl_tiocsctty},
    termios::{
        ControlModes, InputModes, LocalModes, OptionalActions, OutputModes, tcgetattr, tcgetpgrp,
        tcsetattr,
    },
};

const MANT_BIN: &str = env!("CARGO_BIN_EXE_mant");

#[test]
fn terminal_mode_comparison_masks_only_darwin_pendin() {
    let original = TerminalModeSnapshot {
        input_modes: InputModes::empty(),
        output_modes: OutputModes::empty(),
        control_modes: ControlModes::empty(),
        local_modes: LocalModes::ICANON | LocalModes::ECHO,
        input_speed: 9600,
        output_speed: 9600,
        special_codes: "c_cc=[3]".to_owned(),
    };
    let mut pending = original.clone();
    pending.local_modes |= LocalModes::PENDIN;

    assert_eq!(original.normalized(true), pending.normalized(true));
    assert_ne!(original.normalized(false), pending.normalized(false));
    assert!(pending.local_modes.contains(LocalModes::PENDIN));

    let mut diff_in = pending.clone();
    diff_in.input_modes ^= InputModes::ICRNL;
    assert_ne!(diff_in.normalized(true), original.normalized(true));

    let mut diff_out = pending.clone();
    diff_out.output_modes ^= OutputModes::OPOST;
    assert_ne!(diff_out.normalized(true), original.normalized(true));

    let mut diff_ctrl = pending.clone();
    diff_ctrl.control_modes ^= ControlModes::CLOCAL;
    assert_ne!(diff_ctrl.normalized(true), original.normalized(true));

    for flag in [
        LocalModes::ICANON,
        LocalModes::ECHO,
        LocalModes::ISIG,
        LocalModes::IEXTEN,
    ] {
        let mut diff_local = pending.clone();
        diff_local.local_modes ^= flag;
        assert_ne!(diff_local.normalized(true), original.normalized(true));
    }

    let mut diff_input_speed = pending.clone();
    diff_input_speed.input_speed ^= 1;
    assert_ne!(diff_input_speed.normalized(true), original.normalized(true));

    let mut diff_output_speed = pending.clone();
    diff_output_speed.output_speed ^= 1;
    assert_ne!(
        diff_output_speed.normalized(true),
        original.normalized(true)
    );

    let mut diff_cc = pending;
    diff_cc.special_codes = "c_cc=[4]".to_owned();
    assert_ne!(diff_cc.normalized(true), original.normalized(true));
}

#[test]
fn drain_boundaries_handle_eof_eio_wouldblock_and_deadline() {
    for ending in [ChunkRead::Closed, ChunkRead::WouldBlock] {
        let mut step = 0usize;
        let mut output = Vec::new();
        let deadline = Instant::now() + Duration::from_secs(5);
        drain_with(
            || {
                step += 1;
                if step == 1 {
                    Ok(ChunkRead::Data(b"last output".to_vec()))
                } else {
                    Ok(match &ending {
                        ChunkRead::Closed => ChunkRead::Closed,
                        ChunkRead::WouldBlock => ChunkRead::WouldBlock,
                        ChunkRead::Data(_) => unreachable!(),
                    })
                }
            },
            Instant::now,
            &mut output,
            deadline,
        )
        .expect("drain succeeds");
        assert_eq!(output, b"last output");
        assert_eq!(step, 2);
    }

    let base = Instant::now();
    let deadline = base + Duration::from_secs(2);
    let mut ticks = [
        base,
        base + Duration::from_secs(1),
        base + Duration::from_secs(2),
    ]
    .into_iter();
    let err = drain_with(
        || Ok(ChunkRead::Data(b"still readable".to_vec())),
        || ticks.next().unwrap_or(deadline),
        &mut Vec::new(),
        deadline,
    )
    .expect_err("continuously readable output must time out");
    assert_eq!(err, "PTY drain timed out");

    // Verify unexpected read errors (such as EBADF) are never swallowed by drain_with.
    let err_outcome = std::panic::catch_unwind(|| {
        let _ = drain_with(
            || Err(Errno::BADF),
            Instant::now,
            &mut Vec::new(),
            Instant::now() + Duration::from_secs(5),
        );
    });
    assert!(err_outcome.is_err(), "unexpected read error was swallowed");
}

#[test]
fn pty_session_lifecycle_child() {
    let Ok(case) = env::var("MANT_PTY_LIFECYCLE_CASE") else {
        return;
    };
    match case.as_str() {
        "final-output-worker" | "leaked-mode-worker" | "raw-roundtrip-worker" => {
            run_lifecycle_worker(&case);
        }
        "final-output" | "leaked-mode" | "raw-roundtrip" => {
            run_lifecycle_supervisor(&case);
        }
        other => panic!("unknown lifecycle case: {other}"),
    }
}

fn run_lifecycle_worker(case: &str) {
    match case {
        "final-output-worker" => {
            assert_ne!(getsid(None).expect("getsid"), getpid());
            let pgrp = getpgrp();
            assert_eq!(tcgetpgrp(std::io::stdin()).expect("tcgetpgrp"), pgrp);
            let _tty = fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open("/dev/tty")
                .expect("open /dev/tty");
            let mut stdout = std::io::stdout().lock();
            stdout.write_all(&vec![b'x'; 200_000]).unwrap();
            stdout.write_all(b"FINAL").unwrap();
            stdout.flush().unwrap();
        }
        "leaked-mode-worker" => {
            let stdin = std::io::stdin();
            let mut attrs = tcgetattr(&stdin).expect("tcgetattr");
            attrs.local_modes ^= LocalModes::ECHO;
            tcsetattr(&stdin, OptionalActions::Now, &attrs).expect("tcsetattr");
        }
        "raw-roundtrip-worker" => {
            let stdin = std::io::stdin();
            let original = tcgetattr(&stdin).expect("tcgetattr");
            let mut raw = original.clone();
            raw.make_raw();
            tcsetattr(&stdin, OptionalActions::Now, &raw).expect("set raw");
            tcsetattr(&stdin, OptionalActions::Now, &original).expect("restore cooked");
        }
        other => panic!("unknown lifecycle worker: {other}"),
    }
}

fn run_lifecycle_supervisor(case: &str) {
    enter_session();
    let current = env::current_exe().expect("current test exe");
    let current_str = current.to_str().expect("utf8 exe path");
    let mut worker_env = base_environment();
    let worker_case = format!("{case}-worker");
    worker_env.insert("MANT_PTY_LIFECYCLE_CASE".into(), worker_case.into());
    let spec = SessionCheck {
        program: current_str,
        args: &["--exact", "pty_session_lifecycle_child", "--nocapture"],
        expected_interactive: false,
        env: &worker_env,
        stdin_bytes: None,
        returncodes: &[0],
        diagnostic: None,
        wait_for_raw: false,
    };

    match case {
        "final-output" => {
            let output = check_in_session::<fn(&Child, &OwnedFd)>(&spec, None);
            let mut expected = vec![b'x'; 200_000];
            expected.extend_from_slice(b"FINAL");
            assert!(
                contains_bytes(&output, &expected),
                "final PTY output lost (got {} bytes)",
                output.len()
            );
        }
        "leaked-mode" => {
            let outcome = std::panic::catch_unwind(|| {
                check_in_session::<fn(&Child, &OwnedFd)>(&spec, None);
            });
            let payload = outcome.expect_err("supervisor must detect leaked terminal mode");
            let message = payload
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| payload.downcast_ref::<&str>().copied())
                .unwrap_or_default();
            assert!(
                message.contains("terminal mode leaked"),
                "unexpected panic message: {message}"
            );
        }
        "raw-roundtrip" => {
            check_in_session::<fn(&Child, &OwnedFd)>(&spec, None);
        }
        other => panic!("unknown lifecycle supervisor: {other}"),
    }
}

#[test]
fn pty_display_supervisor_child() {
    let Ok(case) = env::var("MANT_PTY_DISPLAY_CASE") else {
        return;
    };
    enter_session();
    let root = PathBuf::from(env::var("MANT_PTY_FIXTURE_ROOT").expect("fixture root"));
    let env_map = base_environment();

    if let Some(width_str) = case.strip_prefix("pager-rows:") {
        let width: u16 = width_str.parse().expect("valid width");
        check_pager_rows(&root.join("styled.md"), &env_map, width);
        return;
    }
    if let Some(rest) = case.strip_prefix("signal:") {
        run_signal_case(&root, &env_map, rest);
        return;
    }
    run_standard_display_case(&root, env_map, &case);
}

fn run_signal_case(
    root: &Path,
    env_map: &std::collections::BTreeMap<std::ffi::OsString, std::ffi::OsString>,
    spec_str: &str,
) {
    let parts: Vec<&str> = spec_str.split(':').collect();
    let display = parts[0];
    let sig_num: i32 = parts[1].parse().expect("signal number");
    let wait_for_raw = parts[2] == "raw";
    let signal = if sig_num == libc::SIGINT {
        Signal::INT
    } else {
        Signal::TERM
    };
    let long_path = root.join("long.md");
    let long_str = long_path.to_str().expect("utf8 path");
    let codes = [-sig_num, 128 + sig_num];
    check_in_session(
        &SessionCheck {
            program: MANT_BIN,
            args: &["--input", long_str, "--display", display],
            expected_interactive: true,
            env: env_map,
            stdin_bytes: None,
            returncodes: &codes,
            diagnostic: None,
            wait_for_raw,
        },
        Some(|child: &Child, _master: &OwnedFd| {
            send_signal(child, signal).expect("send termination signal");
        }),
    );
}

fn run_standard_display_case(
    root: &Path,
    mut env_map: std::collections::BTreeMap<std::ffi::OsString, std::ffi::OsString>,
    case: &str,
) {
    let input = |file: &str, extra: &[&str]| -> Vec<String> {
        let mut args = vec!["--input".into(), root.join(file).to_string_lossy().into()];
        args.extend(extra.iter().map(|s| (*s).to_owned()));
        args
    };
    let (args, interactive, stdin_bytes): (Vec<String>, bool, Option<&[u8]>) = match case {
        "short-text" => (input("short.md", &["--format", "text"]), false, None),
        "long-text" => (input("long.md", &["--format", "text"]), true, None),
        "coloured-text" => (
            input("long.md", &["--format", "text", "--color", "always"]),
            true,
            None,
        ),
        "wrapped-text" => (input("wrapped.md", &["--format", "text"]), true, None),
        "direct-text" => (input("long.md", &["--display", "direct"]), false, None),
        "markdown" => (input("long.md", &["--format", "markdown"]), false, None),
        "markdown-pager" => (
            input("long.md", &["--format", "markdown", "--display", "pager"]),
            true,
            None,
        ),
        "automatic-reader" => (input("long.md", &[]), true, None),
        "dumb-term" => {
            env_map.insert("TERM".into(), "dumb".into());
            (input("long.md", &[]), false, None)
        }
        "piped-stdin" => (
            vec![
                "--input".into(),
                "-".into(),
                "--input-format".into(),
                "markdown".into(),
            ],
            false,
            Some(b"# Stdin\n\nBody.\n"),
        ),
        "help" => (vec!["--help".into()], false, None),
        other => panic!("unknown display case: {other}"),
    };

    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    check_in_session::<fn(&Child, &OwnedFd)>(
        &SessionCheck {
            program: MANT_BIN,
            args: &arg_refs,
            expected_interactive: interactive,
            env: &env_map,
            stdin_bytes,
            returncodes: &[0],
            diagnostic: None,
            wait_for_raw: false,
        },
        None,
    );
}

fn check_pager_rows(
    path: &Path,
    environment: &std::collections::BTreeMap<std::ffi::OsString, std::ffi::OsString>,
    width: u16,
) {
    let (master, slave) = open_pty().expect("openpty");
    ioctl_tiocsctty(&slave).expect("TIOCSCTTY");
    set_winsize(&slave, 3, width).expect("TIOCSWINSZ");
    let original = TerminalModeSnapshot::from_termios(&tcgetattr(&slave).expect("tcgetattr"));
    set_nonblocking(&master).expect("nonblocking");

    let mut child = Command::new(MANT_BIN)
        .args([
            "--input",
            path.to_str().expect("utf8 path"),
            "--format",
            "text",
            "--display",
            "pager",
            "--color",
            "always",
        ])
        .stdin(Stdio::from(slave.as_fd().try_clone_to_owned().unwrap()))
        .stdout(Stdio::from(slave.as_fd().try_clone_to_owned().unwrap()))
        .stderr(Stdio::from(slave.as_fd().try_clone_to_owned().unwrap()))
        .env_clear()
        .envs(environment)
        .spawn()
        .expect("spawn pager");

    let mut all_output = Vec::new();
    let outcome = run_pager_row_assertions(&mut child, &master, &slave, width, &mut all_output);

    let actual = TerminalModeSnapshot::from_termios(&tcgetattr(&slave).expect("final tcgetattr"));
    if child.try_wait().ok().flatten().is_none() {
        let _ = child.kill();
        let _ = child.wait();
    }
    ignore_sighup();
    drop(master);
    drop(slave);

    outcome.expect("pager row assertions");
    assert_eq!(actual.normalized_host(), original.normalized_host());
}

fn read_pager_output(
    master: &OwnedFd,
    all_output: &mut Vec<u8>,
    marker: Option<&[u8]>,
    width: u16,
) -> String {
    let mut output = Vec::new();
    let duration = if marker.is_some() {
        Duration::from_secs(5)
    } else {
        Duration::from_millis(180)
    };
    let end = Instant::now() + duration;
    while Instant::now() < end {
        if poll_readable(master, Duration::from_millis(20)).unwrap_or(false) {
            match read_chunk(master) {
                Ok(ChunkRead::Data(chunk)) if !chunk.is_empty() => {
                    output.extend_from_slice(&chunk);
                    if marker.is_some_and(|m| contains_bytes(&output, m)) {
                        break;
                    }
                }
                Ok(ChunkRead::Closed) => break,
                Ok(ChunkRead::Data(_) | ChunkRead::WouldBlock) => {}
                Err(error) => panic!("pager read error: {error}"),
            }
        }
    }
    all_output.extend_from_slice(&output);
    if let Some(m) = marker {
        assert!(
            contains_bytes(&output, m),
            "width={width}: missing marker {:?} in tail {:?}",
            String::from_utf8_lossy(m),
            String::from_utf8_lossy(&all_output[all_output.len().saturating_sub(4000)..])
        );
    }
    String::from_utf8_lossy(&output).into_owned()
}

fn run_pager_row_assertions(
    child: &mut Child,
    master: &OwnedFd,
    slave: &OwnedFd,
    width: u16,
    all_output: &mut Vec<u8>,
) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !contains_bytes(all_output, b"\x1b[?1049h") && Instant::now() < deadline {
        let _ = read_pager_output(master, all_output, None, width);
    }
    assert!(contains_bytes(all_output, b"\x1b[?1049h"));

    let mut observed = 0usize;
    for key in [b"j", b"j", b"j", b"k", b"\x04", b"\x15"] {
        write_all_fd(master, key).map_err(|e| e.to_string())?;
        let text = read_pager_output(master, all_output, None, width);
        observed += assert_green_z_glyphs(&text, width);
    }
    assert!(
        observed > 0,
        "width={width}: expected green z glyphs while scrolling"
    );

    for columns in [120, 20, width] {
        set_winsize(slave, 3, columns).map_err(|e| e.to_string())?;
        send_signal(child, Signal::WINCH).map_err(|e| e.to_string())?;
        let text = read_pager_output(master, all_output, None, width);
        assert_green_z_glyphs(&text, width);
    }

    write_all_fd(master, b"/").map_err(|e| e.to_string())?;
    let _ = read_pager_output(master, all_output, Some(b"\x1b[?25h"), width);
    for key in [b"B", b"o", b"d", b"y"] {
        write_all_fd(master, key).map_err(|e| e.to_string())?;
        let _ = read_pager_output(master, all_output, None, width);
    }
    write_all_fd(master, b"\r").map_err(|e| e.to_string())?;
    let _ = read_pager_output(master, all_output, Some(b"\x1b[?25l"), width);
    write_all_fd(master, b"n").map_err(|e| e.to_string())?;
    let _ = read_pager_output(master, all_output, None, width);

    write_all_fd(master, b"/").map_err(|e| e.to_string())?;
    let _ = read_pager_output(master, all_output, Some(b"\x1b[?25h"), width);
    write_all_fd(master, b"z+\r").map_err(|e| e.to_string())?;
    let _ = read_pager_output(master, all_output, Some(b"\x1b[?25l"), width);
    let mut searched = 0usize;
    for key in [b"n", b"N", b"n"] {
        write_all_fd(master, key).map_err(|e| e.to_string())?;
        let text = read_pager_output(master, all_output, None, width);
        searched += assert_green_z_glyphs(&text, width);
    }
    assert!(
        searched > 0,
        "width={width}: expected green z glyphs in search"
    );

    for columns in [20, 80, width] {
        set_winsize(slave, 3, columns).map_err(|e| e.to_string())?;
        send_signal(child, Signal::WINCH).map_err(|e| e.to_string())?;
        let text = read_pager_output(master, all_output, None, width);
        assert_green_z_glyphs(&text, width);
    }

    for query in [b"NEVER_PRESENT\r".as_slice(), b"92\r".as_slice()] {
        write_all_fd(master, b"/").map_err(|e| e.to_string())?;
        let _ = read_pager_output(master, all_output, Some(b"\x1b[?25h"), width);
        write_all_fd(master, query).map_err(|e| e.to_string())?;
        let _ = read_pager_output(master, all_output, Some(b"\x1b[?25l"), width);
        assert!(child.try_wait().map_err(|e| e.to_string())?.is_none());
        for key in [b"n", b"N"] {
            write_all_fd(master, key).map_err(|e| e.to_string())?;
            let text = read_pager_output(master, all_output, None, width);
            assert_green_z_glyphs(&text, width);
            assert!(child.try_wait().map_err(|e| e.to_string())?.is_none());
        }
    }

    // Cancel search via unambiguous CSI-u Escape and verify colors survive.
    write_all_fd(master, b"/").map_err(|e| e.to_string())?;
    let _ = read_pager_output(master, all_output, Some(b"\x1b[?25h"), width);
    write_all_fd(master, b"\x1b[27u").map_err(|e| e.to_string())?;
    let _ = read_pager_output(master, all_output, Some(b"\x1b[?25l"), width);
    write_all_fd(master, b"k").map_err(|e| e.to_string())?;
    let text = read_pager_output(master, all_output, None, width);
    assert_green_z_glyphs(&text, width);

    write_all_fd(master, b"q").map_err(|e| e.to_string())?;
    let exit_deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            let _ = read_pager_output(master, all_output, None, width);
            assert!(status.success(), "width={width}: pager exited {status:?}");
            assert!(contains_bytes(all_output, b"\x1b[?1049l"));
            return Ok(());
        }
        if Instant::now() >= exit_deadline {
            return Err(format!("width={width}: pager did not exit after q"));
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn terminal_display_and_restoration() {
    for case in ["final-output", "leaked-mode", "raw-roundtrip"] {
        run_in_session_child(
            "pty_session_lifecycle_child",
            &[("MANT_PTY_LIFECYCLE_CASE", case)],
        );
    }

    let root = env::temp_dir().join(format!("mant-display-pty-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("create fixture dir");
    fs::write(root.join("short.md"), "# Short\n\nBody.\n").unwrap();
    let long_body = (0..80)
        .map(|i| format!("Paragraph {i}."))
        .collect::<Vec<_>>()
        .join("\n\n");
    fs::write(root.join("long.md"), format!("# Long\n\n{long_body}")).unwrap();
    fs::write(
        root.join("wrapped.md"),
        format!("# Wrapped\n\n{}", "wide text ".repeat(200)),
    )
    .unwrap();
    let styled_body = (0..20)
        .map(|i| format!("Paragraph {i}."))
        .collect::<Vec<_>>()
        .join("\n\n");
    fs::write(
        root.join("styled.md"),
        format!(
            "# Pager\n\n<!-- mant:entries role=option -->\n- `--{}`: Body.\n\n{styled_body}",
            "z".repeat(256)
        ),
    )
    .unwrap();
    let root_str = root.to_str().expect("utf8 root");

    for case in [
        "short-text",
        "long-text",
        "coloured-text",
        "wrapped-text",
        "direct-text",
        "markdown",
        "markdown-pager",
        "automatic-reader",
        "dumb-term",
        "piped-stdin",
        "help",
        "pager-rows:20",
        "pager-rows:40",
        "pager-rows:80",
        "pager-rows:120",
    ] {
        run_in_session_child(
            "pty_display_supervisor_child",
            &[
                ("MANT_PTY_DISPLAY_CASE", case),
                ("MANT_PTY_FIXTURE_ROOT", root_str),
            ],
        );
    }

    for display in ["tui", "pager"] {
        for sig in [libc::SIGINT, libc::SIGTERM] {
            for mode in ["noraw", "raw"] {
                let spec = format!("signal:{display}:{sig}:{mode}");
                run_in_session_child(
                    "pty_display_supervisor_child",
                    &[
                        ("MANT_PTY_DISPLAY_CASE", &spec),
                        ("MANT_PTY_FIXTURE_ROOT", root_str),
                    ],
                );
            }
        }
    }

    let _ = fs::remove_dir_all(&root);
}
