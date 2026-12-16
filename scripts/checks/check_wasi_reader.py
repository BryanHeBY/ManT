#!/usr/bin/env python3
"""Exercise a built Mant WASI reader in a real Wasmtime pseudoterminal."""

import argparse
import errno
import os
from pathlib import Path
import pty
import re
import select
import subprocess
import tempfile
import time
import tty


CSI = re.compile(rb"\x1b\[[0-?]*[ -/]*[@-~]")


def wait_for_output(master, predicate, label, timeout=15):
    deadline = time.monotonic() + timeout
    output = bytearray()
    while (remaining := deadline - time.monotonic()) > 0:
        if not select.select([master], [], [], remaining)[0]:
            break
        try:
            output.extend(os.read(master, 65536))
        except OSError as error:
            if error.errno != errno.EIO:
                raise
            break
        if predicate(output):
            return
    raise AssertionError(f"{label}: terminal output ended with {bytes(output[-650:])!r}")


def check_reader(wasmtime, module, directory):
    manual = directory / "probe.md"
    manual.write_text(
        "# WASI reader probe\n\n" + "\n\n".join(
            f"## Section {index}\n\nRow {index}: fixture content."
            for index in range(16)
        ) + "\n\nOne unique WasiSearchNeedle.\n",
        encoding="utf-8",
    )
    command = [
        wasmtime, "run", "-C", "cache=n", "--dir", f"{directory}::/probe",
        "--env", "HOME=/probe", "--env", "TERM=xterm-256color",
        "--env", "COLUMNS=100", "--env", "LINES=24", str(module),
        "--input", "/probe/probe.md", "--display", "tui",
    ]
    master, slave = pty.openpty()
    try:
        tty.setraw(slave)
        with subprocess.Popen(command, stdin=slave, stdout=slave, stderr=slave) as process:
            try:
                wait_for_output(
                    master, lambda out: b"\x1b[?1049h" in out and b"Content" in out,
                    "reader entry",
                )
                os.write(master, b"j")
                wait_for_output(master, lambda out: b"\x1b[" in out, "scroll redraw")
                os.write(master, b"/WasiSearchNeedle")
                wait_for_output(
                    master,
                    lambda out: b"1/1" in CSI.sub(b"", out) and b"Enter select" in out,
                    "live search without another keystroke",
                    timeout=5,
                )
                os.write(master, b"\r")
                wait_for_output(master, lambda out: b"1 matches" in CSI.sub(b"", out), "search confirmation")
                os.write(master, b"q")
                wait_for_output(master, lambda out: b"\x1b[?1049l" in out, "terminal restoration")
                if process.wait(timeout=5) != 0:
                    raise AssertionError(f"reader exited with status {process.returncode}")
            finally:
                if process.poll() is None:
                    process.kill()
    finally:
        os.close(slave)
        os.close(master)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("module", type=Path)
    parser.add_argument("--wasmtime", default="wasmtime")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="mant-wasi-reader-") as temporary:
        check_reader(args.wasmtime, args.module.resolve(), Path(temporary))
    print("WASI reader: scroll, live search, confirmation, and terminal restoration passed.")


if __name__ == "__main__":
    main()
