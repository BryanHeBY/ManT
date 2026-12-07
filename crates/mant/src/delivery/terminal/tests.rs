//! Real terminal acquisition/restoration with failures in the production UI.
#![cfg(all(unix, feature = "markdown"))]

#[path = "../../../tests/support/display_pty.rs"]
mod display_pty;

use std::{env, os::fd::OwnedFd, process::Child};

use display_pty::{
    SessionCheck, base_environment, check_in_session, enter_session, run_in_session_child,
    write_all_fd,
};

#[test]
fn recovery_child() {
    let Ok(case) = env::var("MANT_RECOVERY_TEST_CASE") else {
        return;
    };
    let content = mant_loader::load_markdown_text("# Recovery\n\nBody.\n", None).unwrap();
    if case == "panic" {
        let mut discover = |_: &mant_protocol::CatalogQuery| panic!("injected host callback panic");
        super::run_reader(
            mant_ui::ReaderOptions::new(std::sync::Arc::new(content)),
            &mut mant_ui::ReaderServices {
                discover_documents: Some(&mut discover),
                ..Default::default()
            },
        )
        .unwrap();
        panic!("expected discovery callback to panic");
    }
    assert_eq!(case, "initialization");
    initialization_failure(&content);
}

#[test]
fn recovery_supervisor_child() {
    let Ok(case) = env::var("MANT_RECOVERY_SUPERVISOR_CASE") else {
        return;
    };
    enter_session();
    let exe = env::current_exe().expect("current test executable");
    let exe_str = exe.to_str().expect("utf8 exe path");
    let mut env_map = base_environment();
    env_map.insert("MANT_RECOVERY_TEST_CASE".into(), case.clone().into());

    let returncodes: &[i32] = if case == "panic" { &[101] } else { &[0] };
    let diagnostic: Option<&[u8]> = if case == "panic" {
        Some(b"injected host callback panic")
    } else {
        None
    };

    check_in_session(
        &SessionCheck {
            program: exe_str,
            args: &[
                "--exact",
                "delivery::terminal::tests::recovery_child",
                "--nocapture",
            ],
            expected_interactive: true,
            env: &env_map,
            stdin_bytes: None,
            returncodes,
            diagnostic,
            wait_for_raw: false,
        },
        Some(|_child: &Child, master: &OwnedFd| {
            if case == "panic" {
                write_all_fd(master, b"\x0f").expect("write Ctrl+O trigger");
            }
        }),
    );
}

#[test]
fn panic_and_initialization_failure_restore_a_real_pty() {
    for case in ["panic", "initialization"] {
        run_in_session_child(
            "delivery::terminal::tests::recovery_supervisor_child",
            &[("MANT_RECOVERY_SUPERVISOR_CASE", case)],
        );
    }
}

#[allow(unsafe_code)] // Test-only fd fault injection in a disposable child.
fn initialization_failure(content: &mant_ir::ResolvedContent) {
    use std::os::fd::AsRawFd;
    unsafe extern "C" {
        fn dup2(old: std::ffi::c_int, new: std::ffi::c_int) -> std::ffi::c_int;
    }
    let tty = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/tty")
        .unwrap();
    let (broken, peer) = std::os::unix::net::UnixStream::pair().unwrap();
    drop(peer);
    // Only this disposable child changes fd 1; the libtest harness runs before
    // and after the injection with a working stdout. Neither file is closed
    // while its descriptor is passed to dup2.
    // Use EPIPE, not EBADF: Rust stdout deliberately treats a closed/invalid
    // descriptor as a sink, so a read-only fd would not test an I/O error.
    assert_eq!(unsafe { dup2(broken.as_raw_fd(), 1) }, 1);
    let result = super::run_reader(
        mant_ui::ReaderOptions::new(std::sync::Arc::new(content.clone())),
        &mut mant_ui::ReaderServices::default(),
    );
    assert_eq!(unsafe { dup2(tty.as_raw_fd(), 1) }, 1);
    // Stdout retains failed buffered sequences until fd restoration; the
    // harness sees both enter/leave commands and verifies final termios too.
    assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::BrokenPipe);
}
