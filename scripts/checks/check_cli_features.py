#!/usr/bin/env python3
"""Exercise the supported CLI capability matrix without workspace feature merging."""

import json
import os
from pathlib import Path
import subprocess
import tempfile

if __package__:
    from .build_environment import verification_environment
else:
    from build_environment import verification_environment


ROOT = Path(__file__).resolve().parents[2]
FEATURES = {
    "roff",
    "zstd",
    "host-manual-db",
    "manual-scan",
    "manual-extended-paths",
    "markdown",
    "markdown-update",
    "tldr",
    "tldr-update",
    "tui",
    "desktop",
    "pager",
    "schema",
    "mcp",
}
IMPLIED_FEATURES = {
    "zstd": {"roff"},
    "host-manual-db": {"roff"},
    "markdown-update": {"markdown"},
    "tldr-update": {"tldr"},
    "desktop": {"tui"},
    "mcp": {"schema"},
}
RELEASE_PROFILES = [
    (
        "unix-slim-linux",
        {"roff", "zstd", "host-manual-db", "tldr", "tldr-update", "tui", "pager"},
    ),
    (
        "unix-slim-macos",
        {"roff", "host-manual-db", "tldr", "tldr-update", "tui", "pager"},
    ),
    (
        "wasm-online",
        {"roff", "manual-scan", "tldr", "markdown", "tui"},
    ),
]
MATRIX = [
    ("minimal", set()),
    *[(name, {name}) for name in sorted(FEATURES)],
    *RELEASE_PROFILES,
    ("default", FEATURES),
    ("all", FEATURES),
]


def require(condition, message):
    if not condition:
        raise AssertionError(message)


def verify(name, enabled, inputs, log):
    flags = [] if name == "default" else ["--no-default-features"]
    if name == "all":
        flags += ["--all-features"]
    elif enabled and name != "default":
        flags += ["--features", ",".join(sorted(enabled))]
    environment = verification_environment()
    environment["CARGO_TARGET_DIR"] = str(ROOT / "target")
    command = ["cargo", "build", "--locked", "--package", "mant", *flags,
               "--message-format=json-render-diagnostics"]
    build = subprocess.run(command, cwd=ROOT, env=environment, stdout=subprocess.PIPE,
                           stderr=log, encoding="utf-8", check=True)
    log.write(build.stdout)
    artifacts = [json.loads(line) for line in build.stdout.splitlines()]
    binary = next(Path(item["executable"]) for item in artifacts
                  if item.get("reason") == "compiler-artifact"
                  and item.get("target", {}).get("name") == "mant"
                  and "bin" in item["target"]["kind"] and item.get("executable"))
    tree = subprocess.check_output(
        ["cargo", "tree", "--locked", "--package", "mant", *flags,
         "--edges", "normal,build", "--target", "all", "--prefix", "none", "--format", "{p}"],
        cwd=ROOT, env=environment, encoding="utf-8",
    )
    packages = {line.split()[0] for line in tree.splitlines() if line.strip()}
    effective = set(enabled)
    for feature in list(effective):
        effective.update(IMPLIED_FEATURES.get(feature, set()))
    for feature, names in {
        "roff": {"libmandoc-rs"},
        "tui": {"mant-ui", "ratatui"},
        "desktop": {"arboard"},
        "pager": {"crossbeam-channel", "textwrap"},
        "schema": {"schemars"},
        "mcp": {"rmcp", "rmcp-macros", "tokio"},
        "markdown-update": {"ureq", "tar", "zip"},
    }.items():
        if feature in effective:
            require(names <= packages, f"{name}: missing enabled dependencies {names - packages}")
        else:
            require(not packages.intersection(names), f"{name}: leaked {packages.intersection(names)}")
    if "markdown" in effective or "manual-extended-paths" in effective:
        require("mant-sources" in packages, f"{name}: missing mant-sources")
    else:
        require(
            not packages.intersection({"mant-sources", "toml"}),
            f"{name}: leaked {packages.intersection({'mant-sources', 'toml'})}",
        )
    if "zstd" in effective or "markdown-update" in effective:
        require("zstd-sys" in packages, f"{name}: missing zstd-sys")
    else:
        require("zstd-sys" not in packages, f"{name}: leaked zstd-sys")
    if name == "wasm-online":
        wasi_tree = subprocess.check_output(
            ["cargo", "tree", "--locked", "--package", "mant", *flags,
             "--edges", "normal,build", "--target", "wasm32-wasip1", "--prefix", "none",
             "--format", "{p}"],
            cwd=ROOT, env=environment, encoding="utf-8",
        )
        wasi_packages = {line.split()[0] for line in wasi_tree.splitlines() if line.strip()}
        require(
            not wasi_packages.intersection(
                {"crossterm", "ratatui-crossterm", "signal-hook", "arboard", "zstd-sys"}
            ),
            f"{name}: leaked native/terminal dependencies on wasm32-wasip1: "
            f"{wasi_packages.intersection({'crossterm', 'ratatui-crossterm', 'signal-hook', 'arboard', 'zstd-sys'})}",
        )
    if not enabled:
        require(not packages.intersection({"cc", "zstd-sys", "flate2", "crossterm"}),
                f"{name}: minimal build acquired native/terminal dependencies")
        # Native and update-only regression suites must be gated with the
        # capabilities they call; building only the binary misses that boundary.
        subprocess.run(
            ["cargo", "check", "--locked", "--package", "mant", *flags, "--all-targets"],
            cwd=ROOT, env=environment, stdout=log, stderr=log, check=True,
        )

    runtime_env = dict(environment, XDG_DATA_HOME=str(inputs), APPDATA=str(inputs),
                       MANT_CONFIG_HOME=str(inputs / "config"),
                       MANT_DATA_HOME=str(inputs / "mant"),
                       MANT_CACHE_HOME=str(inputs / "cache" / "mant"),
                       HOME=str(inputs), USERPROFILE=str(inputs), LOCALAPPDATA=str(inputs),
                       XDG_CACHE_HOME=str(inputs / "cache"),
                       MANT_MANPATH=str(inputs / "man"), MANT_TLDR_DIR=str(inputs / "tldr"),
                       TERM="dumb", NO_COLOR="1")

    def run(args, text=None):
        result = subprocess.run([str(binary), *args], cwd=ROOT, env=runtime_env,
                                input=text, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                encoding="utf-8", timeout=30)
        log.write(f"\n$ mant {' '.join(args)}\nstdout ({len(result.stdout)} chars): "
                  f"{result.stdout[:2000]}\nstderr: {result.stderr[:2000]}\n")
        log.flush()
        require("\x1b" not in result.stdout + result.stderr, f"{name}: polluted redirected output")
        return result

    help_result = run(["--help"])
    require(help_result.returncode == 0, f"{name}: help failed")
    for feature, args in {
        "roff": ["--manual", "--man-section"],
        "markdown": ["--source"],
        "tldr": ["--tldr"],
        "schema": ["--schema"],
        "mcp": ["--mcp"],
        "markdown-update": ["--update-docs", "--prune-docs", "--dry-run"],
        "tldr-update": ["--update-tldr"],
    }.items():
        for flag in args:
            require((flag in help_result.stdout) == (feature in effective),
                    f"{name}: wrong help for {flag}")
            if feature not in effective:
                failure = run([flag])
                require(failure.returncode != 0 and "unexpected argument" in failure.stderr,
                        f"{name}: disabled flag accepted: {flag}")

    source = "# Probe\n\n## Options\n\nA Unicode body: café 日本.\n"
    result = run(["--input", "-", "--input-format", "markdown", "--outline", "--format", "json"], source)
    if "markdown" in effective:
        require(result.returncode == 0, f"{name}: Markdown query failed: {result.stderr}")
        require(json.loads(result.stdout), f"{name}: outline was not JSON")
        result = run(["--input", "-", "--input-format", "markdown"], source)
        require(result.returncode == 0 and "café 日本" in result.stdout,
                f"{name}: direct text behavior changed")
    else:
        require(result.returncode != 0 and "invalid value" in result.stderr,
                f"{name}: disabled Markdown input format still parsed")
        md_request = {"schema": "mant.request/v0.14", "input": {
            "kind": "file", "path": str(inputs / "probe.md"), "format": "markdown"},
            "view": {"kind": "full"}}
        result = run(["--request-json", "--format", "json"], json.dumps(md_request))
        require(result.returncode != 0 and "requires the 'markdown' feature" in result.stderr,
                f"{name}: wire request did not report disabled Markdown capability")
    for display in ["tui", "pager"]:
        result = run(["demo", "--display", display])
        require(result.returncode != 0, f"{name}: interactive display accepted redirected streams")
        if display not in effective:
            require("invalid value" in result.stderr, f"{name}: disabled display still parsed")
    if "schema" in effective:
        result = run(["--schema", "all", "--compact"])
        require(result.returncode == 0 and json.loads(result.stdout), f"{name}: schema unavailable")
        require('"roff"' in result.stdout, f"{name}: wire schema was narrowed by features")
    result = run(["--doctor", "--format", "json", "--compact"])
    report = json.loads(result.stdout)
    native = next(check for check in report["checks"] if check["code"] == "runtime.libmandoc")
    require(native["status"] == ("ok" if "roff" in effective else "info"),
            f"{name}: doctor misreported native capability")
    has_md_disabled = any(check["code"] == "runtime.markdown" for check in report["checks"])
    require(has_md_disabled == ("markdown" not in effective),
            f"{name}: doctor misreported markdown capability")
    has_tldr_disabled = any(check["code"] == "runtime.tldr" for check in report["checks"])
    require(has_tldr_disabled == ("tldr" not in effective),
            f"{name}: doctor misreported tldr capability")
    result = run(["--list", "--kind", "manual", "--format", "json", "--compact"])
    expected_manual_total = 1 if "manual-scan" in effective else 0
    require(
        result.returncode == 0 and json.loads(result.stdout)["total"] == expected_manual_total,
        f"{name}: unexpected manual catalog total (expected {expected_manual_total}): {result.stdout}",
    )
    if "roff" in effective:
        probe_query = run(["probe", "--format", "json", "--compact"])
        require(
            probe_query.returncode == 0 and json.loads(probe_query.stdout)["schema"].startswith("mant.query/"),
            f"{name}: direct single-page manual lookup failed: {probe_query.stderr}",
        )
    request = {"schema": "mant.request/v0.14", "input": {
        "kind": "file", "path": str(inputs / "probe.1"), "format": "roff"},
        "view": {"kind": "full"}}
    result = run(["--request-json", "--format", "json"], json.dumps(request))
    if "roff" in effective:
        require(result.returncode == 0 and json.loads(result.stdout), f"{name}: native input failed")
    else:
        require(result.returncode != 0 and "requires the 'roff' feature" in result.stderr,
                f"{name}: wire request did not report disabled native capability")


def main():
    require(not os.environ.get("CARGO_BUILD_TARGET"),
            "CLI feature probes must execute on the host; unset CARGO_BUILD_TARGET")
    logs = ROOT / "target" / "cli-feature-matrix"
    logs.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="mant-feature-inputs-", dir=ROOT / "target") as directory:
        inputs = Path(directory)
        (inputs / "man").mkdir()
        (inputs / "man" / "man1").mkdir()
        (inputs / "man" / "man1" / "probe.1").write_text(
            ".TH PROBE 1\n.SH NAME\nprobe \\- example\n", encoding="utf-8")
        (inputs / "probe.md").write_text("# Probe\n\nA readable document.\n", encoding="utf-8")
        (inputs / "probe.1").write_text(".TH PROBE 1\n.SH NAME\nprobe \\- example\n", encoding="utf-8")
        for name, features in MATRIX:
            print(f"Checking CLI features: {name}", flush=True)
            with (logs / f"{name}.log").open("w", encoding="utf-8") as log:
                verify(name, features, inputs, log)
    print(f"CLI capability matrix passed ({len(MATRIX)} builds and process probes)")


if __name__ == "__main__":
    main()
