# Development guide

This guide is for contributors. User-facing installation and command examples
live in the [project README](../README.md).

## Documentation and local work records

Keep `docs/` focused on maintained user guides, architecture decisions and
reusable development procedures. Update the authoritative page in place;
do not add per-session review replies, commit-by-commit acceptance histories,
machine-specific timings, raw logs or temporary measurement JSON here.

Keep those work records in an untracked local review directory or the existing
ignored `target/` output directories. Report verification results in the change
discussion and CI; retain release evidence with the release workflow artifacts.
Extract enduring design constraints into the appropriate guide. Regression
fixtures, protocol snapshots and intentional audit ledgers remain versioned
at their established locations: they are executable contracts, not work logs.

For performance comparisons, retain already-built baseline binaries, use fixed
source identities, warm both versions, and alternate runs without concurrent
builds or tests. Measure native loading separately from rendering/serialization;
report timing and peak memory together. Keep raw samples outside `docs/` and
do not rebuild historical trees in temporary directories on a space-constrained
host. Use the repository's existing build directory and leave isolated package
compilation to CI when local constraints prohibit it.

For document geometry work, the local layout probe separates native parsing,
index construction, immutable view construction and resize at 40/80/120 cells:

```sh
cargo run --locked --release -p mant-ui --example layout_profile -- /path/to/manual.1.gz 'label to locate'
```

The same probe accepts an explicit `.md` path and reports outline references
none/summary/all and independent explanation time between loading and TUI
construction. Record occurrence/target precision, charged steps/bytes and
retained records alongside elapsed time; a fast truncated scan is not a full
inventory. For process peak memory, run the already-built example under the
platform's resource measurement tool. Do not compare debug and release timings
or attribute baseline IR allocation to the new reference index.

The probe also times application construction with the current document
already present in its caller-owned scope. Append repeatable `--scope=PATH`
arguments to include additional documents; ordinary token arguments still
locate text in the primary document, and `--` makes all remaining arguments
literal tokens. For example:

```sh
cargo run --locked --release -p mant-ui --example layout_profile -- /path/to/gcc.1.gz --scope=/path/to/git.1.gz --scope=docs/manuals/mant.md '--help'
```

The current document is moved into the scope without a preparation-time clone;
additional loading is reported separately as `scope_prepare_ms`, before
`app_current_in_scope_ms` starts. Both report the complete scope document count.
Application timing includes its internally constructed view and ownership/copy
costs, but excludes source parsing, caller scope preparation and App teardown.
It is not a pure clone measurement and should not be subtracted from the
independent view timing to infer exact copy costs. Process peak RSS covers the
whole probe, including earlier queries and all preloaded scope documents, not
only application construction. Record every scope input hash alongside the
primary input when comparing runs.

Add `--shared` to measure `app_shared_scope_ms` using caller-owned `Arc`
snapshots instead of the convenience API's owned-document copying. Snapshot
preparation occurs before application timing, and each invocation constructs
only one application. Compare separate, alternating runs with identical scope
inputs; whole-process RSS still includes all earlier loading and queries.

It reports source-token columns when a token fits on one row; a wrapped/absent
token is not a failed search. Reuse one `DocumentView` for width changes, record
the input hash and producer commit, and compare source-relative columns after
removing page/UI margins. Deterministic source probes in the engine and UI tests
pin rules independently of the installed host corpus. Native layout research
uses the explicitly recorded reference revisions and a groff cross-check.
The active native baseline is mandoc `cvs-20261013T025419Z`, pinned to
2026-10-13 02:54:19 UTC in `crates/libmandoc-rs/upstream/SOURCE`; its
`FILES` manifest records source hashes and CVS revisions. Historical audit
results retain their original renderer identities and source hashes. The
vendored source subset excludes upstream `regress/`; upstream test licenses
are not imported implicitly by choosing a parser baseline.

## Prerequisites

- Linux with glibc, macOS, or Windows
- Rust 1.88 or newer with `cargo`, `clippy`, and `rustfmt`
- For native-manual work: GCC on Linux, Clang on macOS, or MSVC on Windows;
  Unix also needs zlib development headers

CI formats and lints with the current stable Rust release, while a separate job
checks the Rust 1.88 minimum. Update the local stable toolchain before checking a
change, and run formatting and strict Clippy before the complete test boundary:

```sh
rustup update stable
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
```

The workspace vendors libmandoc and maintains its own manual index, so system
`man` and `mandoc` executables are not prerequisites. Markdown parsing and the
deterministic fixture suite do not require installed manual sources either.

## Start from a fresh clone

Build and run the unified command directly through Cargo:

```sh
cargo run --locked -p mant -- git
cargo run --locked -p mant -- --input README.md
```

Run the complete local verification boundary before handing off a change:

```sh
bash scripts/check.sh
```

On Windows, run the native product boundary from PowerShell:

```powershell
.\scripts\check-windows.ps1
```

It tests `libmandoc-rs`, `mant-ir`, `mant-protocol`, `mant-sources`, `mant-codec`, `mant-loader`, `mant-query`, `mant-render`, `mant-engine`, `mant-ui`, and `mant`,
including the shared roff fixture suites.
The Windows boundary also runs `scripts/checks/check-windows-installer.ps1`
against the built product and locally checksummed ZIP assets. It covers fresh
installation, same-version shortcuts, executable/document relocation, legacy
migration and literal-path uninstall without network requests or persistent
user PATH writes.

The product crates are workspace `default-members`, so a bare `cargo build`,
`cargo test`, or `cargo clippy` works on Windows. Both platform verification
scripts include the standalone `libmandoc-rs` package and native parser tests.
They also run that package with `--all-features`, as does native macOS CI, so
its default-off reference renderers and Serde contract execute on every
supported target without enabling unrelated workspace maintenance features.

Keep large test entry files as module hubs organized by behavior. CLI host
tests separate terminal policy, document output, protocol inputs, queries and
maintenance commands, with shared host/document fixtures in `tests/support`.
Argument tests separate presentation, source selection, query views, Markdown
and actions. Native navigation tests separate content, references, target
identity and target ownership. Preserve test inputs, assertions and feature
guards when moving cases; do not turn shared fixtures into another harness.

### Verification disk usage and cleanup

The one-shot verification scripts disable Cargo incremental compilation and
default dev/test Rust debug information to `line-tables-only`. Backtrace file and
line information remains available; explicit `CARGO_PROFILE_DEV_DEBUG` and
`CARGO_PROFILE_TEST_DEBUG` preferences are respected. For example, set them to
`2` when full Rust debugger information is needed. These settings are scoped to
verification subprocesses (and restored by the Windows gate); ordinary
`cargo build` profiles and release settings are unchanged. CI declares the same
defaults before dependency-cache restoration so profile changes participate in
cache keys.

Packaged-source verification must compile the extracted archives: checkout
binaries cannot prove that published files, manifests and tests are complete.
It reuses the repository's third-party Cargo cache while fresh snapshot paths
force dirty same-version package sources to be checked. On success, failure or
ordinary interruption, the packaged gate runs `cargo clean --profile dev` with
an explicit list of the eleven workspace packages before deleting the scratch
source tree and generated archives. Shared dependencies, release outputs,
pre-existing package archives and `target/mandoc-migration/` are retained.
Packaging output (including Cargo's staging copies) stays inside the gate's
scratch tree, not the shared cache. Cargo may also remove checkout debug
artifacts for those same packages; the full gate's final build recreates the
requested executable. Do not run this gate concurrently with another Cargo
build. Cleanup failures are reported, not silently treated as a passing gate.

Keep task-owned `/tmp` files and disposable target snapshots inside a scoped
temporary-directory context or exit/finally cleanup. Abrupt termination such as
SIGKILL cannot run cleanup handlers. Never sweep unrelated temporary files or
delete the entire `target/` tree for routine cleanup: it also contains the fixed
mandoc oracle, locked archive and potentially requested audit evidence. Those
are not ordinary Cargo cache artifacts.

The default `mant-codec` feature set is independently checked by
`scripts/checks/check-codec-consumer.sh`. Its separate consumer workspace exercises
the public Markdown/tldr/encoding APIs and rejects enabled native, protocol,
engine or frontend dependencies in its normal/build graph. This is distinct
from workspace tests, where the product enables the codec's `roff` feature.
Both packaged codec feature surfaces are tested as well. All consumer build
products use the repository `target/` directory, not a temporary build directory.

`scripts/checks/check-loader-consumer.sh` independently exercises read-only Markdown
file loading with `mant-loader`'s default features. Its normal/build dependency
graph excludes native parsers, compression, source acquisition, engine queries,
and frontends. The default and `roff` loader surfaces also run as separate test
and packaged-source checks; workspace feature unification is not evidence for
the default-only boundary.

`scripts/checks/check-query-consumer.sh` builds an independent consumer that supplies
its own semantic IR and graph. It exercises single-document queries and borrowed
collection queries, and rejects enabled loader, renderer, frontend, native and
update dependencies. This guards against accidentally restoring host authority
through a query convenience API.

`mant-render` is tested independently and in the packaged-source workspace.
`scripts/checks/check-render-consumer.sh` exercises authored IR/DTO rendering from an
independent consumer and rejects query, loader, native and terminal dependencies.
It renders caller-supplied IR and protocol results without executing queries or
loading sources. Its codec dependency is Markdown-only; workspace feature
unification must not be mistaken for a native dependency of the renderer.
UI integration tests separately assert real terminal cells, because unchanged
concatenated text alone cannot prove correct grapheme rendering or hit maps.

`crates/mant-ui/tests/table_layout/{wrapping,fallback}.rs` exercises authored
IR through real JSON roundtrips, CLI text and TUI layout. Its exact assertions
cross word/slot boundaries, alignment, text/style/link owners, ANSI/OSC paint,
hard rows, original data-row grids, explicit rules, navigation carriers, empty
rows and continuing spans at wide and narrow viewports. Soft separators and
generated frame glyphs must not create source text or searchable rows.
`app/tests/outline_fields.rs` checks complete-field regexes through Markdown
loading and the real application; `navigation/search.rs` tests resumable scans
at tiny budgets. `app/tests/search_options.rs` compares actual Search-menu
events with shortcuts across both current and confirmed search surfaces.

`scripts/checks/check-ui-consumer.sh` embeds the reader with authored IR and explicit
host services. Its independent normal/build graph rejects loaders, queries,
native parsers, source updates and the static pager. Crossterm's own transitive
event dependencies do not grant this component terminal acquisition authority.

`scripts/checks/check_cli_features.py` runs twenty isolated product builds:
no default features (`minimal`), each of the fourteen orthogonal features
(`roff`, `zstd`, `host-manual-db`, `manual-scan`, `manual-extended-paths`,
`markdown`, `markdown-update`, `tldr`, `tldr-update`, `tui`, `desktop`,
`pager`, `schema`, `mcp`) alone, the three canonical slim/embedded release
profiles (`unix-slim-linux`, `unix-slim-macos`, `wasm-online`), the default
product, and all features. It inspects normal/build dependency graphs, exercises
the actual help and structured input/output boundary, verifies direct
single-page probing when `manual-scan` is disabled, and checks that schemas
remain complete when `schema` is enabled even if execution capabilities are
absent. The minimal case also compiles all test targets, guarding imports and
regression suites that require an optional capability. Native catalog metadata
remains discoverable without a native parser; reading native content must then
report the unavailable capability rather than a missing document.
The script runs in Linux, macOS and Windows verification, using Python 3's
standard library (`python3` on Unix, `python` on Windows). It does not replace
MCP session tests or real terminal recovery tests. Build products and disposable
probe inputs stay under repository `target/`; user data paths are isolated for
process probes. Do not run this matrix concurrently with another Cargo gate.
The packaged-source gate also runs `cargo test -p mant --no-default-features --lib`, so
the minimal surface cannot depend on files omitted from its published archive.

### Release build profiles

```sh
# Full edition (Linux, macOS, Windows)
cargo build --locked --release -p mant

# Unix Native Slim (Linux: includes zstd, excludes mant-sources/network/desktop/schema/mcp)
cargo build --locked --release -p mant --no-default-features \
  --features roff,zstd,host-manual-db,tldr,tldr-update,tui,pager

# Unix Native Slim (macOS: excludes zstd-sys as well)
cargo build --locked --release -p mant --no-default-features \
  --features roff,host-manual-db,tldr,tldr-update,tui,pager

# WASM Online (for WASI / brush shell embedding)
cargo build --locked --release -p mant --target wasm32-wasip1 --no-default-features \
  --features roff,manual-scan,tldr,markdown,tui
```

The WASI build needs a WASI C toolchain for the native roff parser. For a
standalone Wasmtime check on Unix, run:

```sh
python3 -m scripts.checks.check_wasi_reader target/wasm32-wasip1/release/mant.wasm
```

This uses an isolated pseudoterminal and checks that live search completes
without a second keystroke, then confirms the match and restores the screen on
exit. It is a runtime check, not part of the native feature matrix. When exposing
host manuals to Wasmtime, give the guest its own explicit preopen and point
`MANT_MANPATH` at the guest path, for example
`--dir /usr/share/man::/man --env MANT_MANPATH=/man`. Set a guest `HOME` or
the appropriate ManT directory overrides for the interactive reader.

`python3 -m scripts.checks.check_libmandoc_features` separately checks thirteen
isolated native configurations: all eight compatibility combinations, defaults,
render and serde without compatibility, their pair, and all features. It runs
the small public compatibility regression file and private C/Rust ABI size,
alignment and offset checks. `--case minimal` selects one configuration for
quick iteration. Linux, macOS and Windows gates invoke the same standard-library
Python module, avoiding workspace feature merging as evidence for disabled C
behavior. This is a correctness matrix, not a performance measurement.

The script checks formatting and installer syntax, runs every workspace test,
runs clippy with all targets and features, builds the optimized executable,
and smoke-tests its human and JSON surfaces. The result is
`target/release/mant`.

Unix process tests also use Python 3's standard-library PTY support to verify
display selection, wrapped overflow, short-output pass-through, and terminal
restoration after paging or TUI exit, including real CLI SIGINT/SIGTERM exits.
The executable host's private terminal harness also triggers a Rust host-callback panic and a
broken-output initialization error after raw-mode acquisition, checking exact
termios restoration and alternate-screen cleanup. These are disposable POSIX
children; they do not imply recovery from SIGKILL or machine failure.
Platform-neutral policy matrices and
redirected-process tests run on Windows as well; PTY checks do not substitute
for Windows Terminal interactive testing.

CLI help embeds generated TLDR examples from the leading preface in
`docs/manuals/mant.md`. After editing that preface, regenerate them with:

```sh
cargo run --locked -p mant --example generate_help_tldr
```

Commit the generated `crates/mant/src/arguments/help_tldr_generated.rs` with
the manual change. The normal `mant` integration tests compare it with the
production TLDR parser's output, so Unix and Windows verification catch drift.
The generated constants are included in the published crate; installed users
need neither the repository manual nor a generator to build or display help.

The repository's CLI manual-coverage test also compares clap's public option
metadata (including generated help/version flags and visible aliases) with
the self-manual's semantic entries. Every spelling must identify one actual
case-sensitive option definition, and clap aliases must belong to its explicitly
declared alias group. Other explanation evidence is allowed; the complete
response is not required to contain only that owner. Obsolete options must not remain
in the manual. This is a checkout-only corpus check because published crates
omit repository manuals; the coverage checker's synthetic regressions still
run against packaged sources. Add or change the authoritative entry whenever
the public CLI changes, rather than extending a separate option allowlist.

For semantic-entry changes, follow the
[content and explanation design constraints](architecture/semantic-explanations.md).
Preserve independent expected names and source content; neither more entries
nor more successful explain calls proves correctness. Annotation-only Markdown
work needs original-event comparisons of visible punctuation, lists, paragraphs,
links and hard breaks, plus IR binding/serde tests. These are acceptance
requirements enforced by the ordinary-owner and metadata regressions, not a
reason to remove comments and reparse a differently structured document.
Keep unique-navigation assertions on `select_excerpt`; explain has an independent
name/form/content/relationship oracle, bounded pagination, no-evidence and
partial-source tests. Semantic profilers count selectable names separately from
explicit alias groups/relations. Zero diagnostics or candidate counts alone do
not establish complete recall.

CI uses `--build-profile debug` for the final smoke test because its test and
Clippy steps have already populated that profile. Local checks keep `release`
as the default, and tagged publication performs a separate optimized build.
When an exact commit has already completed every full CI job on `dev`, a
fast-forward push of that commit to `main` verifies and reuses the recorded
check suite instead of executing it twice. Direct pushes to `main`, pull
requests, and manual runs still execute the full suite.
macOS adds native compile and test coverage without repeating the Linux lint
pass. Windows retains its full native verification boundary for Windows-only
path, shell, packaging, and parser behavior.

After pushing `dev`, monitor the run for that exact commit with `gh run watch`.
CI monitoring ends only when the full aggregate gate is green, not when a
failure has merely been reported. Inspect failed job logs, fix and test the
cause, add focused follow-up commits, push, and follow the new run. Preserve
already-pushed history; do not rewrite commits to hide failed iterations.

Project verification and release builds set
`LIBMANDOC_RS_DENY_WARNINGS=1`, which promotes warnings from libmandoc's C
build to errors on GCC, Apple Clang, and MSVC. The pinned CVS baseline retains a
documented MSVC baseline for `C4100`, `C4146`, `C4200`, `C4244`, and `C4267`.
`C4200` is confined to four C99 flexible-array members that MSVC diagnoses as
an extension even in C11 mode. ManT-owned C shim and compatibility sources do
not inherit that baseline. The crate leaves the policy disabled for ordinary
downstream builds so a new compiler warning cannot break an otherwise
compatible published dependency; maintainers can opt into the same strict
boundary for a focused command by setting the variable explicitly.

Each native job caches downloaded crates and compiled third-party dependencies
using a key derived from its Rust compiler, Cargo manifests, lockfiles, and
compiler environment. Workspace crates and incremental artifacts are excluded
to keep restore time and repository cache use bounded. Pull requests may
restore an existing cache but only branch pushes persist new entries.

### Table placement regressions

The table matrices use independent expectations for source facts, portable
Markdown and viewport geometry. A compact pipe projection and a TUI table need
not have identical columns. Never fold whitespace to validate hard rows or
rule endpoints.

| Boundary | Executable coverage |
| --- | --- |
| Native options and topology | `libmandoc-rs/tests/tables.rs` and codec `mandoc/tests/tables/placement.rs`: center/centre, leading rules, T&, unused tails, adjacent tables and mixed rules; exact pristine probes precede assertions |
| JSON and schema | IR `tests/table_placement.rs`, protocol `table_placement_contract_tests`, `layout_contract` and `schema_snapshot`: None versus explicit Left, positive count bounds, spans, duplicates, 256/257 and u32::MAX |
| Text layout | render `text/blocks/tests/table_frames.rs`: whole/cell/owner alignment, unknown width, ANSI, declared fields, global fallback and final origin bounds |
| Viewport layout and navigation | UI `document/tests/tables/placement.rs`: independent rule endpoints, nested containers, empty tails, resize, real buffers, links, anchors, search and copy; missing cell rows participate in padding budgets |
| Complete source path | UI `tests/tbl_placement.rs`: native source → actual query JSON → CLI/TUI and Markdown readback; caption, cell and table alignment remain separate |
| Frames, width and spans | `tests/fixtures/roff/table_layout/cases.json` binds 18 original complete sources to native facts; UI `tests/table_layout.rs` checks final frame placement, responsive prose, complete span regions, precise empty-cell receipts and bounded fallback after actual JSON |
| Real table sources | `table_layout/real_cases.json`: 7 immutable pages / 104 native tables, with 12 selected tables across awk, termios.h, sort, scanf, CMake, rclone and groff; original bytes, source-specific licenses, exact native runs and actual Markdown readback |

Explicit frames bound the last owner-row alignment at the frame edge. Automatic
tables retain the existing remaining-parent area for that owner preference;
ordinary cell alignment stays in its column. A fallback changes placement, not
physical-row receipts or owner identity. Document thematic breaks remain
independent from table rules. The unreleased v0.13 snapshot changes in place;
published v0.12 fixtures remain frozen.

Source identity checks run with
`python3 -m unittest scripts.roff.tests.test_table_fixture_contract`. The frame
matrix checks exact origins, endpoints and physical-row distances; it does not
fold whitespace. Native table widths/borders are facts to retain, while the
reader's final responsive gaps and soft wraps have independent expectations.
Compare real Unicode buffers and source coordinates separately from glyph
decoration. Known native parser warnings and unsupported tbl geometry remain
documented, rather than being reclassified as a clean full-fidelity result.

Focused commands are useful while iterating:

```sh
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace
cargo test --locked -p mant-ui
cargo build --locked --release -p mant
```

The explicit-input live-search probe separates initial view/layout preparation,
per-key editing, timer scan slices and redraw cost. It advances a host-provided
clock instead of sleeping, retains no diagnostic scratch files, and accepts a
manual source or Markdown file:

```sh
cargo run --locked -p mant-ui --example live_search_profile -- /path/to/gcc.1.gz --help
```

Scan work is transition-bounded even within long records/epsilon closures;
exact literal patterns retain the byte-bounded KMP fast path. Regex behavior
is compared with the upstream engine across scan budgets, including Unicode
boundaries, greedy/lazy repetition and branch priority. Initial renderer preparation
is measured separately and is not a promised wall-time-bounded search slice.
No host-specific performance threshold is asserted in CI. Deterministic reader
tests cover debounce/cancellation, partial counts, result navigation, Unicode
case policies, regex errors, direction/origin, nonwrapping boundaries, retained
highlighting, reflow and focus/overlay ownership using source-neutral input.

Run formatting and strict Clippy before the complete verification script.
Prefer named execution arguments and helpers that correspond to actual
ownership or ordered lifecycle steps. Keep a local lint exception only when
its reason remains part of the contract: independent native registers,
ordered formatter transitions, FFI/Serde layout, or an explicitly bounded
numeric conversion. Splitting a function solely to meet a line count is not
a substitute for a clear execution boundary.

### Complete roff code owners and initial rows

`tests/fixtures/roff/literal_leading_rows/cases.json` binds 23 original sources
to 92 pristine CVS ASCII/UTF-8/tree/lint runs. Native facts retain every
executed row; the separately recorded reading exception removes exactly one
empty initial row only from a completed independent code owner with nonblank
body. The fixture identity gate is
`python3 -m unittest scripts.roff.tests.test_literal_leading_rows`.

The producer policy tests cover empty Text/Code and nested annotation trees,
row-hint rebasing, negative origins, overflow, transparent BODY prefixes and
shared definition seams. The cross-consumer matrix in
`mant-ui/tests/literal_leading_rows.rs` exercises source loading, actual JSON
text, plain/ANSI output, TUI buffers and actual Markdown readback, including
real awk/sh examples. Markdown-authored fences remain literal. Native source
snapshots and approved reading expectations are separate; do not regenerate
native gold from the normalized IR or fold whitespace to compare row counts. Existing native-execution
unit matrices explicitly use the private pre-reading projection; that test-only
entry retains the full pipeline and original gold, while public codec/loading
entry points always apply the documented policy. The cross-consumer matrix
exercises those public entry points. Public legacy reader matrices keep their
sealed native gold and apply finite exact-source/row-window reading cards in
`roff_lowering/oracle_migrations/literal_reading.json` and the UI
`empty_word_columns/reading_policy.json`. The same fixture identity gate checks
these source bindings; they are not general leading-blank filters.

### Regression suites and fixture maintenance

Repository tools are grouped by responsibility under `scripts/`; see the
[tool directory guide](../scripts/README.md) for ownership and entrypoints.
Python tools run as modules from the checkout root. Keep CI sparse-checkout
lists, shell/PowerShell callers and embedded metadata tests synchronized with
tool paths.

Tests belong to the layer that owns the behavior. Native state tests stay next
to the private codec implementation; engine tests exercise the complete public
pipeline; render tests use source-neutral IR; reader and process tests use the
actual application and executable.

| Responsibility | Location | Inputs and assertions |
| --- | --- | --- |
| Formatter state and native field consumption | `mant-codec/src/mandoc/tests` and private inline test modules | Exact small roff literals, native cells and ownership receipts |
| Public roff pipeline and finite execution matrices | `mant-engine/tests/roff_lowering`, including `native_execution` | JSON string round trips, query/render contracts and pristine fixture records |
| Published JSON contracts | `tests/contracts` and `mant-protocol/tests` | Versioned schema snapshots and serialized examples |
| Text layout and reader geometry | Private `mant-render` and `mant-ui` test modules | Source-neutral IR, physical rows and measured coordinates |
| Native reader interactions | `mant-ui/tests` | Real Buffer cells, activation, selection, copying and resizing |
| Executable delivery and discovery | `mant/tests/process` | Child-process stdout, stderr, exit codes and isolated document roots |
| Real manual corpus | `tests/fixtures/roff/real` and distribution suites | Licensed source identities and domain-specific query gold |
| Real mathematical exports | `mant-engine/tests/real_mathematical_export.rs` and `real/mathematical-export` | Eight complete licensed pages, 86 formula owners, query JSON round trips, MathML/LaTeX, matrix axes, search and literal-context fallback |
| Shared engine test helpers | `mant-engine/tests/support` | Semantic reads and corpus assertions; helpers have no production API |

Only the semantic-read helper required by the packaged deterministic suites is
included in the engine source archive. Corpus helpers retain their checkout-only
boundary. Keep test helpers out of `src/` unless production actually uses them.

Roff modules, functions and fixture directories use behavior names rather than
review or implementation-stage names. Macro names, immutable case identifiers,
platform corpus names and protocol versions retain their meaning. Small inputs
may remain Rust literals. Existing readable `.1`/`.expected` pairs remain pairs;
finite generated families use JSON arrays, and large independent full-source
matrices use JSONL. Raw renderer HTML and terminal snapshots have separate
contracts and are not converted into normalized native word arrays.

When moving tests, record a bijection of files and registered test functions,
preserve source and expected bytes, and check that relative includes resolve
to the same fixtures. Run the relevant packaged source-set gate as well as the
workspace tests. A directory move does not authorize regenerated gold or weaker
whitespace assertions. Shared helpers may handle reference invocation, real
JSON decoding or reader actions; margin removal, empty-row handling and allowed
native recovery remain explicit in the suite that owns the assertion.

Large inline test modules can move beside their owner (`table/tests.rs`,
`entry/content/tests.rs`, `navigation/tests.rs`) without splitting cohesive
production logic. Codec table tests are grouped by fonts, columns, equations,
source recovery, layout and placement; standalone equation assertions belong
with equation contracts rather than acquiring table-specific dependencies.

Before writing or changing a roff behavior assertion, read its pinned CVS
execution path and run the exact complete input with the registered pristine
reference. Restore and preflight it with `scripts/rebuild_reference_mandoc.sh`
when needed. Keep native warnings, failed profiles and accepted reading-contract
differences explicit. Never record expectations from ManT output.

The legacy snapshot recorders read their checked-in sources as the sole case
definitions and verify the registered pristine oracle before writing:

```sh
bash scripts/roff/fixtures/regen_macro_consumer_matrix.sh --check
bash scripts/roff/fixtures/regen_shared_execution_matrix.sh --check
bash scripts/roff/fixtures/regen_field_retirement_matrix.sh --check
bash scripts/roff/fixtures/regen_definition_matrix.sh --check
bash scripts/roff/fixtures/regen_escape_matrix.sh --check
```

Omit `--check` only to record deliberately reviewed oracle changes. Each legacy
matrix retains its own historical projection: the definition matrix drops
empty rows, the escape matrix keeps them but normalizes inline spacing, and
the newer UTF-8 matrices preserve internal spaces and blank rows while trimming
row edges. The ASCII field matrix checks normalized row groups. These scopes
are not interchangeable; dedicated tests cover origins, trailing cells and
responsive wrapping separately.

The newer matrices have canonical full-source definitions and checked-in
pristine records. Their source checks run without a local reference binary:

```sh
python3 -m scripts.roff.fixtures.generate_roff_execution_fixtures --check-sources
python3 -m scripts.roff.fixtures.generate_roff_compatibility_fixtures --check-sources
python3 -m scripts.roff.fixtures.generate_roff_execution_fixtures --check \
  --evidence target/audits/native-execution-fixtures-check
python3 -m scripts.roff.fixtures.generate_roff_compatibility_fixtures --check \
  --evidence target/audits/native-compatibility-fixtures-check
```

The last two commands preflight the reference and replay the recorded profiles;
they never rewrite fixtures. See the [native fixture guide](../crates/mant-engine/tests/roff_lowering/native_execution/fixtures/README.md)
for strict row, accepted-content, recovery and portable-consumer scopes. Raw
profile evidence and temporary review records stay under `target`; durable
execution contracts belong in the manuals and contributor documentation.

Finite rule matrices supplement those historical suites without changing
their source identities or whitespace policies:

| Rule family | Permanent inputs | Consumer assertions |
| --- | --- | --- |
| Escape grammar | `mant-codec/src/mandoc/roff_escape/fixtures` | Kind, argument extent, recovery, font state, bounded work and public JSON |
| Field requests | `mant-engine/tests/roff_lowering/control_request_matrix` | Actual AST owner, accepted source intervals, native rows, word boundaries and JSON; supplementary fixed-blank, KEEP and pending-prefix scopes |
| Markdown hard rows | `mant-engine/tests/roff_lowering/markdown_hard_rows` | Both projections, real Markdown loading, source byte/scalar ranges and actual TUI buffers, resize, copy and activation |
| Controlled omission | `mant-engine/tests/escape_coverage` and `libmandoc-rs/tests/escape_coverage.rs` | Typed native/Rust receipts, all completeness summaries, real JSON, search pagination/ranges and independent feature/concurrency controls |

The common registry retains the original review source order. Replay keeps
raw native differences, source admission, qualified failures and uncovered
axes separate. `Review` means an applicable consumer dimension is still
unasserted; it is not a passing result. A native warning is evidence about
the input, not permission to skip its applicable content or row assertions.
AST coordinates provide provenance, while ancestry and node flags prove
which execution branch was reached. Native tree records end at LF;
`ASCII_HYPH` inside a TEXT payload does not start another record.

```sh
python3 -m scripts.roff.fixtures.replay_rule_boundaries --check-generation
python3 -m scripts.roff.fixtures.replay_rule_boundaries --collect --replay \
  --product target/debug/mant --evidence target/audits/rule-boundaries
```

Before replay, authenticate the active pristine reference identity and actual
bytes for ASCII, UTF-8, HTML, tree and lint. Exact presentation cards in
`tests/fixtures/roff/rule_boundaries` bind the complete source, native tree,
raw output and explicit generated-cell coordinates. Author fixed blanks,
hard-row edges, Unicode and adjacent text remain outside those allowances.
Source recovery cards use the locked pristine escape parser and separately
rendered witness inputs, never candidate output as gold. Fixture recorders
offer `--check`; they do not grant permission to rewrite failing expectations.
The normal verification script exercises stale bindings, invalid transport,
cache corruption, owner changes and consumer mutations as negative controls.

Dependency policy is declared in `deny.toml`. CI runs cargo-deny across all
features and every supported target family to reject known vulnerabilities,
yanked packages, unapproved licenses, wildcard requirements, and dependencies
from untrusted registries or Git repositories. With cargo-deny 0.20.2
installed, run the same audit locally:

```sh
cargo deny check
```

When refreshing dependencies, update the root, `fuzz/`, and all five
`tests/consumers/*` lockfiles. Select the highest releases compatible with
Rust 1.88 and upstream dependency constraints; do not silently raise the MSRV.
Keep the rmcp SDK and macros on the same exact release, and retain the frozen
schema generator pin unless a separate protocol migration is intended. Verify
GitHub Actions release tags against their full commit pins as part of the same
maintenance pass.

Native distribution notices are generated from the same locked, multi-target
graph with cargo-about 0.9.3. After changing dependencies, regenerate the
checked-in report and review its package and license mapping:

```sh
scripts/release/generate-rust-licenses.sh
scripts/release/generate-rust-licenses.sh --check
```

The first command refreshes the checked-in report; `--check` regenerates it
in a temporary file and fails without modifying the worktree when the report
is stale. CI uses the same check mode.

Pull requests also use GitHub dependency review. Dependabot supplies weekly
version updates, while security updates, secret scanning with push protection,
and private vulnerability reporting are repository settings rather than files
in the checkout. OpenSSF Scorecard publishes a weekly, externally visible
assessment and uploads its findings to GitHub code scanning.

## Repository map

```text
Cargo.toml                    Root Rust workspace and shared dependency policy
CHANGELOG.md                  Independent crate compatibility and migration history
deny.toml                     Dependency license, advisory, source, and ban policy
about.toml                    Distributable Rust dependency notice policy
LICENSE                       Apache-2.0 terms for ManT-authored work
LICENSES/                     Complete additional distribution license texts
THIRD_PARTY_NOTICES.md        Repository-wide third-party distribution map
THIRD_PARTY_LICENSES.html     Generated Rust dependency license report
SECURITY.md                   Supported versions and private reporting policy
crates/mant-ir/               Semantic IR, ResolvedContent, paths, visitors, validation, indexes
crates/mant-protocol/         Versioned request/response DTOs and JSON Schema
crates/mant-sources/          Local Markdown registry and transactional source updates
crates/mant-codec/            In-memory Markdown/tldr, optional roff lowering, document Markdown
crates/mant-loader/           Read-only catalogs, native roots, bounded inputs and linked scopes
crates/mant-query/            Pure semantic queries over existing content and borrowed collections
crates/mant-render/           Pure IR/DTO text and report formatting, roles and grapheme primitives
crates/mant-engine/           Request validation and loader/query composition
crates/mant-ui/               Ratatui reader, navigation, search, and terminal styling
crates/mant/                  CLI/MCP, terminal delivery and optional source/tldr maintenance
crates/libmandoc-rs/          Owned libmandoc parse/render API, private C shim, vendored source
fuzz/                        Standalone cargo-fuzz workspace
tests/contracts/             Stable JSON contract fixtures consumed by Rust tests
tests/fixtures/              Fixed Markdown and real roff integration sources
tests/consumers/codec-markdown/  Independent default-codec consumer and feature resolver
scripts/check.sh             Canonical local and CI verification sequence
scripts/check-windows.ps1    Native Windows verification sequence
scripts/checks/check-libmandoc-symbols.sh  Reject downstream-visible unprefixed C symbols
scripts/checks/check-packaged-crates.sh  Build and test exact published crate source sets
scripts/checks/check-codec-consumer.sh  Verify the standalone codec's pure-Rust dependency boundary
scripts/checks/check-loader-consumer.sh  Verify read-only, default-feature source loading
scripts/checks/check-query-consumer.sh  Verify pure queries over authored IR and borrowed scopes
scripts/checks/check-render-consumer.sh  Verify pure IR/DTO reports without query or host authority
scripts/checks/check-ui-consumer.sh  Verify reader embedding without loaders or terminal delivery
scripts/checks/check_cli_features.py  Eight isolated capability builds and process contract probes
scripts/build/build-and-smoke.sh   Unix debug/release product build and smoke test
scripts/build/build-and-smoke.ps1 Windows debug/release product build and smoke test
scripts/ci/find-successful-ci.sh  Exact-commit full CI verification for automation
scripts/release/generate-rust-licenses.sh  Rebuild the locked Rust license report
scripts/release/templates/    Release artifact generator inputs, not license texts
scripts/release/finalize-cyclonedx.mjs  Normalize generated release SBOMs reproducibly
scripts/ci/install-ci-native-dependencies.sh  Install native Linux CI prerequisites
scripts/install.sh           Latest-release installer for Linux and macOS
scripts/install.ps1          Latest-release installer for Windows x64
scripts/dev/fuzz.sh              Run selected cargo-fuzz targets for a bounded time
scripts/release/package-release.sh   Reproducible Linux release archive assembly
scripts/release/package-release.ps1 Windows x64 ZIP assembly
scripts/release/package-manuals.sh   Reproducible platform-independent manual archive
scripts/release/publish-crates.sh    Ordered independent-version crates.io publication
scripts/dev/update-protocol-schema-snapshot.sh  Regenerate a deliberate protocol snapshot
scripts/dev/update-reader-screenshot.sh  Host-stable Linux README screenshot capture
scripts/roff/audit/audit_roff_fidelity.py  Visible-content differential audit
scripts/roff/audit/audit_roff_all.py       Manifest-bound replay of all eight legacy dimensions
scripts/roff/audit/audit_roff_rendering.py  Source-bound content and exact-geometry census
scripts/roff/audit/check_roff_behavior_matrix.py  Reduced multi-width CLI/reader regression audit
scripts/roff/lib/roff_reference.py      Bounded POSIX reference-renderer execution
scripts/roff/audit/audit_roff_structure.py  Native AST-to-IR topology audit
scripts/roff/audit/audit_roff_projection.py  CommonMark round-trip topology audit
scripts/roff/audit/audit_roff_layout.py  Source-gated renderer layout audit
scripts/roff/audit/audit_roff_targets.py  Native zero-width target-conservation audit
scripts/roff/audit/audit_roff_semantics.py  Semantic-entry precision audit
scripts/roff/lib/roff_query_gold.py      Source-bound explanation gold comparisons
scripts/roff/audit/check_roff_audit_coverage.py  Cross-ledger corpus coverage verification
scripts/roff/lib/roff_audit_common.py  Shared roff audit identities and helpers
crates/mant-engine/examples/support/  Shared profiler framing, not semantic oracles
docs/architecture/           Design decisions and stable-boundary documentation
docs/installation.md         User installation methods and platform requirements
docs/sources.md              Markdown source configuration and update behavior
docs/manuals/mant.md          User command, discovery, TUI, and MCP overview
docs/manuals/mant-ir.md       In-process normalized model reference
docs/manuals/mant-protocol.md Process contracts and compact MCP interface reference
docs/manuals/mant-markdown.md Supported Markdown and semantic extensions
docs/manuals/mant-roff.md     Native manual compatibility and lowering levels
docs/releasing.md            Maintainer release procedure
docs/manuals/manifest.txt     Exact self-hosted manual set shipped in releases
docs/assets/                 README screenshots and documentation assets
```

### Reader module boundaries

`mant-ui/src/app/search` owns the application search surfaces. Its facade
selects the active editor; `input` owns editing and confirmation, `repaint`
owns shared scheduling constants and redraw throttling, and `page`/`outline`
retain their distinct scan jobs, result identities and navigation lifetimes.
The bounded pattern engine remains in `document`, independently of app state.

`navigation/search` keeps result identities at its facade. Its `scan` module
owns resumable matching and budgets; `presentation` owns context, complete
labels and grapheme-safe highlights. `app/menu` similarly separates fixed
model data, action dispatch and presentation. Menu mouse routing uses the
same width/left helpers as painting; a split cannot change hit geometry or
which active search editor an action operates on.

`app/render` composes the frame and delegates content, navigation, status/search
bars and finder drawing to panel modules. Each panel retains its final input
geometry; splitting drawing code must not change reflow, cache retention,
pointer cancellation or the order in which geometry becomes visible to input.

Table measurement borrows logical cell owners; it must not clone styled cell
trees solely to ignore a soft width hint in declared-field mode. CLI and TUI
share `mant-render::table_border` for terminal stroke characters and
`mant-render::line_layout` for source ranges, exact soft seams and local TAB
advances, while keeping viewport origins, theme and source-coordinate adapters
in their own consumers.
Whole-table frame width is projection metadata, not a synthetic content row;
data, whole-rule and per-column-rule states remain explicit. Column allocation
shares the IR geometry core; existing intrinsic CLI and preferred-span TUI
measurement policies are separate and must not be silently unified by a move.

Personal `man.conf` parsing lives in `mant-loader/src/manual_paths/personal_config`
on every platform. Host-native dialects remain in `bsd`, `man_db` and `macos`;
`path_rules` adapts the shared settings path identities for discovery and
personal path mappings. File/include limits belong to the personal loader,
not to the Windows path policy.

## Documentation ownership

Each topic has one authoritative home so examples and compatibility promises
do not drift between overview pages:

| Question | Authoritative document |
| --- | --- |
| What is ManT and how do I install it? | Root `README.md` and `docs/installation.md` |
| Which command, selector, or key should I use? | `mant(1)` in `docs/manuals/mant.md` |
| Which Markdown or roff constructs are retained? | `mant-markdown(7)` and `mant-roff(7)` |
| What does an in-process node mean? | `mant-ir(7)` and the `mant-ir` rustdoc |
| Which identities and projections cross host, JSON, or MCP boundaries? | `mant-protocol(5)`; generated schemas cover the structured JSON boundaries |
| How are document collections configured? | `docs/sources.md` |
| Which crate owns a behavior? | `docs/architecture/native-engine.md` and that crate's README/rustdoc |
| How is a release produced and attested? | `docs/releasing.md` |

Crate READMEs are included directly as crate-level rustdoc. Keep Rust examples
valid doctests and use repository-absolute HTTPS links for material that is
not packaged with the crate. User manuals remain ordinary Markdown so ManT can
parse and ship them as its own documentation library.

Generated paths are excluded from version control:

- `target/` and `fuzz/target/` — Cargo build output
- `dist/` — locally assembled release archives

## Testing boundaries

Rust is authoritative for parser correctness, IR and protocol contracts,
semantic option extraction, terminal presentation, process behavior, and
output rendering.
Fixed real roff sources in `tests/fixtures/roff/real/` are covered by native
integration tests; their provenance and licenses are documented in that
directory.

The downstream native-symbol namespace audit uses GNU `nm --defined-only` and
runs in Linux CI. macOS and Windows compile the same generated prefix map and
retain strict native warning, link, parser, and renderer checks, but those jobs
do not provide an equivalent exported-symbol inventory. The mixed-language
TSAN and ASan commands below are deliberate maintainer/release checks rather
than per-push gates; ordinary tests cannot substitute for their race and
memory instrumentation.

The file `docs/manuals/mant.md` is executable documentation. Tests parse it
through the supported Markdown subset, require its embedded quick reference
and semantic entries, and reject lossy fallback diagnostics.

### Cross-module regression boundaries

Keep exact source and owner assertions separate from presentation and resource
assertions. These permanent matrices cover different contracts; a passing
whitespace-folded snapshot does not substitute for any of them.

| Contract | Permanent tests and independent expectations |
| --- | --- |
| Native ownership budgets | `libmandoc-rs/src/ffi/owned/tests.rs`, `strings.rs` and `equations.rs`: small exact/one-byte/item boundaries, every actual enclosure copy, entry points and failure recovery; pinned source/oracle evidence precedes roff assertions. |
| Reference identity and display | `mant-engine/tests/roff_lowering/macro_consumer_matrix/manual_reference_contracts.rs`, codec identity unit tests and UI `tests/link_display.rs`: separate targets, safe labels, fonts, pending glyphs, JSON and actual pointer ranges. |
| Ordered native macro children | `mant-engine/tests/roff_lowering/ordered_container_children.rs`, `ordered_declaration_displays.rs`, `ordered_definition_heads.rs`, `ordered_nested_definition_heads.rs`, `ordered_plain_list_children.rs` and `ordered_section_heads.rs`: exact pristine inputs, direct sibling AST ownership, part pre/post timing, font scopes, transparent paragraph flow, names, links and real JSON/Markdown round trips. UI `document/tests/ordered_source_children.rs` also checks final Buffer cells, search, selection and target ranges through resize. |
| Native sentence words | `mant-engine/tests/roff_lowering/native_sentence_words.rs` and `reference_scope_children.rs`: real source-exit flags, direct operand exceptions, generated bibliography posts, kept/no-space words and exact hard rows. Codec field-buffer tests count separator-cell visits instead of using timing thresholds. |
| Synopsis name phases | `mant-engine/tests/roff_lowering/ordered_name_phases.rs` and `name_phase_matrix.rs`: owned HEAD/BODY presence, direct prefixes, original owner/source positions, filled/no-fill and nested contexts, fonts, actual word seams, signed source origins and parser readback. Native physical rows and semantic Markdown owner boundaries are asserted separately. |
| Synopsis source execution | `mant-engine/tests/roff_lowering/synopsis_execution.rs`: three actual AST contexts, eight declaration macros and four pending-prefix states, plus bounded pairwise transitions and generated-word controls. Fixtures retain all five pristine oracle profiles; buffer handoff and temporary function-field posts share one execution path. UI `document/tests/source_execution.rs` paints the core matrix into complete Buffers at 40/78 columns after JSON and real Markdown parsing. Native rows and canonical paragraph-owner framing have independent expectations. `synopsis_navigation.rs` checks complete source owners, independent search/copy coordinates and every link cell through resize, including generated gaps and repeated targets. |
| Display returns and source spacing | `mant-engine/tests/roff_lowering/display_return.rs` and `source_spacing.rs`: authored/generated closes, D1/Dl/Bd modes, recovery controls and complete source positions; spacing toggles, ordinary/macro words, Unicode, links, continuation and nested returns. Native rows are exact; explicitly recorded Markdown paragraph framing is verified against original owner shapes. |
| Pre-only synopsis boundaries | `mant-engine/tests/definition_body_breaks.rs`: empty declarations, repeated vertical requests and visible successors retain the original HEAD row and every completed invisible row. A macro pre hands its execution observations to the same BODY boundary handler as source text before any semantic owner drains. |
| Man synopsis field posts | `mant-engine/tests/no_fill_synopsis.rs` and `no_fill_synopsis/field_posts.json`: exact pristine rows for empty/nonempty HEADs, the actual first BODY node's fill mode, mixed-mode output drains, unconditional HEAD flushes, retained TAB references and pending zero-advance state. UI `document/tests/ordered_source_children.rs` also checks the resulting physical rows, word seams, final cells, search and selection. JSON round trips retain the original owners; source origins and the documented initial-code-row reading policy are covered separately. |
| Scoped content origins and physical rows | Codec `mandoc/tests/control_boundaries/scoped_layout/` seals 16 complete sources and 80 pristine profiles. Engine/UI `scoped_layout_boundaries.rs` check exact CLI rows, JSON, real painted cells, search, copy and two Markdown readers. Their `real_scoped_layout.rs` targets use the complete printf, bpf, bhyve and existing tmux fixtures for selected source-bound origins, column headings, literal TABs and paragraph boundaries. These checks do not certify whole-page native equivalence. |
| Markdown style sequences | Codec `encode/tests/inline_styles/sequences.rs` and engine `roff_lowering/markdown_style_sequences.rs`: complete parser readback of styled pairs/triples, code, transparent links, anchors and hard rows; bounded local parser work and one complete phrasing verification. |
| Nested Markdown styles | Codec `encode/tests/inline_styles/nested.rs` compares original IR meaning with two actual parser readbacks, including nested code/link labels and delimiter punctuation. Expected child semantics precede the candidate wrapper. Flat piece visits and bounded nested depth/length costs are counted separately; existing conservative style degradation is an explicit control. |
| Query work and frozen results | `mant-query/src/search/tests/compatibility.*` and `workload.rs`: complete baseline responses, pagination/counting and bounded retained mappings, including Unicode and skipped results. |
| Prepared hard-row geometry | `mant-render/src/line_layout/tests.rs` and `output/text/blocks/tests/tab_geometry.rs`: exact byte/scalar seams, local TAB phase, significant tails, frames, decoration and actual visit counts. |
| Executed native field TABs | `mant-engine/tests/roff_lowering/native_tab_fields.rs` and codec `field_buffer/flush.rs::tab_tests`: source-bound configured stops, real flushes, detached HEAD owners, accepted print advances, per-advance rounding/cap and linear visits. `control_request_matrix` keeps its original 3,906 row/word expectations; four existing responsive tail-join cards separately bind original AST operands and resolved IR owners. |
| Reader source projection | `mant-ui/src/document/tests/wrap_sources.rs`: owners/styles/widths after JSON, exact logical search, significant visual spaces, nested groups, declared-field parity, terminal Buffer and selection/link coordinates. |
| Reader preparation work | `mant-ui/src/document/inline.rs` workload tests and `wrap/{links,workload}.rs`: scalar cursor visits, interval events and suffix consumption. Preparation sorting/tree costs remain distinct from linear scan counts. |

These matrices explicitly enumerate their boundary combinations. They do not
claim all macros or all table layouts are equivalent across consumers. Ordinary
responsive tables still have adapter-specific placement and mixed row-border
junction policies; a mechanical module move must preserve those choices.
Use deterministic work counts for complexity assertions. Optional short timing
probes must state debug/release and operation/process scope; do not add fragile
absolute-latency test thresholds or repeat long benchmark panels for coverage.

### Fuzzing

The standalone `fuzz/` workspace keeps fuzz-only dependencies out of the
shipped crates. CI compiles every target on stable Rust; randomized execution
is a local or scheduled activity because a short nondeterministic CI run is not
a reliable security boundary.

The maintained targets follow externally supplied data rather than crate
boundaries:

- `markdown_parse` is the high-throughput Markdown parser target.
- `markdown_pipeline` exercises Markdown parsing, semantic selectors, search,
  outlines, excerpts, and every output renderer.
- `tldr_page` covers the TLDR subset and command-token parser independently.
- `roff_pipeline` crosses the native libmandoc boundary, exercises its bounded
  ASCII/UTF-8/HTML reference renderers, and then exercises the same semantic
  projections and renderers as Markdown.
- `catalog_query` covers bounded literal/regex discovery, hierarchical paths,
  relevance ordering, filters, and pagination without touching the host file
  system.

Curated seeds under `fuzz/corpus/` reach semantic comments, links, TLDR
placeholders, man and mdoc macros, and hierarchical catalog names quickly.
All targets cap individual inputs at 64 KiB so time is spent exploring syntax
rather than repeatedly rendering oversized documents. File discovery, archive
transactions, network downloads, and terminal event handling remain in
deterministic unit and integration tests because byte mutation cannot model
their state transitions faithfully.

Install `cargo-fuzz` and a nightly toolchain, then run every target serially.
The first argument is the number of seconds per target; additional arguments
select individual targets:

```sh
cargo install cargo-fuzz --locked
rustup toolchain install nightly --profile minimal
scripts/dev/fuzz.sh 60
scripts/dev/fuzz.sh 300 roff_pipeline markdown_pipeline
```

Minimize any artifact with `cargo fuzz tmin`, turn the minimized input into a
named regression test, and only then discard or archive the generated corpus.

On Linux, regenerate the README reader image with:

```sh
scripts/dev/update-reader-screenshot.sh
```

The script builds the release executable, registers the repository's ManT
manual in an isolated XDG hierarchy, explicitly overrides higher-priority
`MANT_*_HOME` variables, opens it in a fixed Xvfb/xterm surface, activates
View → Expand All, and captures the result. Caller configuration therefore
cannot redirect its document/config/cache roots. It requires Xvfb, xterm,
xdotool, Fontconfig, and ImageMagick; the pinned JetBrains Mono files and their
OFL-1.1 license live under `docs/assets/fonts/`. The script pins its font,
geometry, terminal settings, and interaction sequence. The rendering tools
come from the host, however, so byte-identical captures are expected only with
the same host toolchain. Always inspect the resulting image before committing
it.

`libmandoc-rs` also has a self-contained package boundary: its parser,
compression, include-policy, virtual source, diagnostics, optional `serde`,
and optional reference-renderer tests must pass from Cargo's staged package
directory without requiring fixtures from sibling crates.

Source installation activation has deterministic fault-injection tests over
every rename/parent-sync step, including failed rollback and recovery retries.
They use the real transaction ordering and on-disk old/new trees. A sync failure
after activation can leave the complete new tree installed; it is not a promise
of rollback or durability after power loss. These tests do not simulate storage
hardware failures or every document-writing/metadata-preparation failure.
Its heavier concurrency check stays outside routine CI and must instrument
both languages across the FFI boundary:

```sh
rustup toolchain install nightly --profile minimal
rustup component add rust-src --toolchain nightly
crates/libmandoc-rs/scripts/check-thread-safety
crates/libmandoc-rs/scripts/check-address-safety
```

The runner recompiles `std` with TSAN, explicitly instruments the vendored C
objects, uses an isolated target directory, and exercises in-memory parsing,
source-relative `.so`, virtual bundles, and all reference renderers. Use
`--rounds N` for a longer local soak. The ASan companion checks exact
caller-owned input tails, owned-AST access after releasing the native parser,
output-limit boundaries, and isolated deep-tree parse/render rejection plus
error cleanup in both languages. The runners support `x86_64`
and `aarch64` Linux/glibc and macOS; Windows retains ordinary concurrent and
boundary regressions in CI but is outside these local sanitizer runners. The
runners, patch series, and upstream checksum are repository maintenance inputs
and are intentionally absent from the published crate, which ships only the
resulting buildable vendor tree.

For ownership-transfer performance work, run the dependency-free generated
benchmark before and after the change on the same host and release profile:

```sh
cargo bench --locked --package libmandoc-rs --bench ast_transfer
```

It reports complete parse-to-owned-AST latency, input size, node count, and
estimated owned Rust payload for small, medium, and large generated manuals.
Treat its timing as comparative local evidence rather than a stable CI
threshold; sanitizer and semantic regression tests remain the correctness
gates.

When changing a versioned IR projection or protocol type, update the Rust contract,
generated-schema, process, and projection tests in the same change. External
stdio remains a closed boundary: unknown request fields and incompatible
response shapes fail before application code receives them. The in-process UI
consumes `mant_ir::ResolvedContent` directly and never serializes it first.

## Native fixtures

For independent behavior matrices, write minimal inputs and expected results
from the documented semantic contract in the existing Rust tests. Assert
aliases/forms, source ownership and exact line boundaries as appropriate, not
only global token presence. Reuse existing licensed real fixtures; do not copy
an external formatter's implementation, test harness or sample text into a new
regression merely by changing names. Reference rendering stays an explicitly
enabled local check, with output and environment details kept in its review
bundle rather than imported as unquestioned golden output. This does not
remove any existing attribution or license obligations.

Do not replace a real distribution fixture with a hand-written approximation
when fixing parser or lowering behavior. Add the smallest redistributable real
source that reproduces the problem, record its origin and license under
`tests/fixtures/roff/real/`, and assert the normalized structure rather than a
terminal screenshot. Renderer tests then verify the same IR independently.

### Roff fidelity audit

The existing real-fixture catalogue also feeds an optional differential audit against the host `man(1)` and groff renderer. External scans write to the corpus checkout; fixture commands keep their local paths even when `MANT_ROFF_CORPUS` is set:

```sh
export MANT_ROFF_CORPUS="$HOME/dev/mant-roff-corpus"
cargo build --package mant
cargo build --package libmandoc-rs --example roff_ast_profile
python3 -m scripts.roff.audit.audit_roff_fidelity --fixtures --json /tmp/mant-fidelity.json
python3 -m scripts.roff.audit.audit_roff_fidelity --manpath /usr/share/man --max-pages 100
python3 -m scripts.roff.audit.audit_roff_fidelity --manpath /usr/share/man --max-pages-per-section 25 --findings-only
python3 -m scripts.roff.audit.audit_roff_fidelity --manpath /usr/share/man \
  --source-pattern '^[.]Dd' --recheck-recorded --findings-only
python3 -m scripts.roff.audit.audit_roff_fidelity --manpath /usr/share/man \
  --max-pages-per-section 25 --syntax-priority \
  --syntax-cache /tmp/mant-roff-syntax.json.gz \
  --syntax-report /tmp/mant-roff-syntax-report.json --findings-only
python3 -m scripts.roff.audit.audit_roff_fidelity --manpath /usr/share/man \
  --max-pages-per-section 12 --syntax-priority \
  --review-dir /tmp/mant-roff-review
python3 -m scripts.roff.audit.audit_roff_fidelity --manpath /tmp/debian-man \
  --max-pages 200 --syntax-priority --dedupe-across-corpora \
  --syntax-cache /tmp/mant-debian-syntax.json.gz \
  --audit-db "$MANT_ROFF_CORPUS/audits/mant/current/FIDELITY_AUDIT.csv" \
  --corpus debian-sid-amd64 --findings-only
python3 -m scripts.roff.audit.audit_roff_fidelity --manpath /usr/share/man --max-pages-per-section 25 \
  --audit-db "$MANT_ROFF_CORPUS/audits/mant/current/FIDELITY_AUDIT.csv" --corpus archlinux-host
python3 -m scripts.roff.audit.audit_roff_fidelity --manpath /usr/share/man --recorded-only \
  --audit-db "$MANT_ROFF_CORPUS/audits/mant/current/FIDELITY_AUDIT.csv" --corpus archlinux-host
python3 -m scripts.roff.audit.audit_roff_fidelity --manpath /usr/share/man --retry-skipped \
  --audit-db "$MANT_ROFF_CORPUS/audits/mant/current/FIDELITY_AUDIT.csv" --corpus archlinux-host
python3 -m scripts.roff.audit.audit_roff_fidelity --manpath /usr/share/man --pending-only \
  --audit-db "$MANT_ROFF_CORPUS/audits/mant/current/FIDELITY_AUDIT.csv" --corpus archlinux-host
```

The audit compares NFC-normalized visible Unicode tokens and contiguous token phrases, plus narrowly source-conditioned whitespace and punctuation that carry mdoc semantics. A phrase may not cross a source-proven tbl cell boundary: terminal tbl alignment and ManT's portable ` | ` table projection have different physical ordering, while each cell remains subject to the ordinary token and phrase checks. It deliberately ignores general line wrapping, indentation, blank lines, typography, headers, footers, and ManT-specific visible link targets. A `REVIEW` result is a candidate for human inspection rather than a test failure; reference renderers and ManT intentionally differ in several presentation details. Stable path sampling uses the path and `--seed` to reproduce an initial bounded sample. Use `--max-pages-per-section` when broad coverage matters more than matching the host corpus distribution, repeat `--man-section` to focus on exact suffixes such as `1`, `3ssl`, or `8`, and repeat `--source-pattern` to require multiple multiline source shapes before sampling. Source-directed sweeps are the appropriate complement to random and AST-priority sampling when a rare macro family needs complete review.

When a bounded scan uses a ledger, its refresh sidecar also tracks which
paths have already been attempted. This lets unreadable files, recurring
failures, and aliases share the quota with newly discovered pages. Aliases
are rechecked even when their own bytes are unchanged. For mandoc comparisons,
static alias chains are followed only within the selected manual hierarchy
and only through verified source transports. Missing, unsafe, cyclic, and
unreadable chains are reported as non-comparable. JSON reports include
currently unreadable paths even when an earlier ledger record exists.

### Roff structure audit

Content comparison intentionally normalizes away line wrapping and layout, so it cannot detect every AST-to-IR topology error. The companion audit owns a narrower internal oracle: the same libmandoc AST that ManT lowers. It compares source-aware IR against observable no-fill lines, list and definition items, table rows and spans, relative indentation, explicit breaks, and typed links; terminal geometry remains out of scope.

```sh
cargo build --package mant-engine --example roff_structure_profile
python3 -m scripts.roff.audit.audit_roff_structure --fixtures --json /tmp/mant-structure.json
python3 -m scripts.roff.audit.audit_roff_structure --manpath /usr/share/man \
  --corpus archlinux-host --replay-fidelity-records --findings-only
python3 -m scripts.roff.audit.audit_roff_structure --manpath /usr/share/man \
  --source-pattern '^[.]nf$' --recheck-recorded --findings-only
```

[`STRUCTURE_AUDIT.csv`](../tests/fixtures/roff/STRUCTURE_AUDIT.csv) is an independent incremental ledger, while its [guide](../tests/fixtures/roff/STRUCTURE_AUDIT.md) defines the review lifecycle. The batch profilers and audit scripts are development tools: no host corpus, renderer, or batch profile is part of normal CI. CI runs only their dependency-free self-checks and the focused Rust regressions that follow a confirmed finding.

Path-based structure, projection, target and semantic audits verify the source
transport before attributing a profiler result to its decoded digest. They
accept plain sources, gzip and zstd when their suffix and contents agree with
the loader. Unsupported or invalid containers are reported as uncovered and
cannot supply clean coverage for the decoded page. Structure rechecks redirects
and symlinks even if the entry bytes match a ledger row, because the target may
have changed. Bounded layout scans give readable pages priority over transport
failures, so an unreadable file cannot consume every subsequent scan's budget.
The standalone semantic profiler and parser-side target profiler report
alias-only observations separately from indexed manual coverage. Their alias
review records distinguish a verified dependency from a missing or
non-comparable target. The structure, projection and fidelity audits exercise
indexed alias loads.

The separate CommonMark projection oracle catches valid-but-wrong Markdown
topology after lowering has already succeeded:

```sh
cargo build --package mant-engine --example roff_projection_profile
python3 -m scripts.roff.audit.audit_roff_projection --fixtures \
  --json /tmp/mant-projection.json
python3 -m scripts.roff.audit.audit_roff_projection --fixtures --recheck-recorded \
  --verify --findings-only
python3 -m scripts.roff.audit.audit_roff_projection --manpath /usr/share/man \
  --corpus archlinux-host --replay-fidelity-records --findings-only
```

It reparses full renders and a deterministic first/middle/last section sample,
then compares section trees, list nesting, fenced-block nesting, and literal
entity spellings that CommonMark would otherwise decode. Its
independent [`PROJECTION_AUDIT.csv`](../tests/fixtures/roff/PROJECTION_AUDIT.csv)
and [guide](../tests/fixtures/roff/PROJECTION_AUDIT.md) prevent a projection
finding from being mistaken for an AST-to-IR lowering failure.
The `--verify` form is read-only and gates every checked-in roff fixture in the
Unix CI boundary; local host corpora remain incremental and non-gating.

### Roff renderer-layout audit

The optional renderer-layout audit is separate from both the content and
AST-to-IR ledgers. It uses the same local `man(1)`/groff reference rendering as
the fidelity auditor, but only compares source-gated line boundaries, spacing,
and authored relative indentation within the documented lowering policy;
formatter-owned display gutters and body margins are out of scope. In
particular, current lowering retains bounded, unit-aware `RS` distances and
parent-relative `HP` first/continuation origins. Those are contracts, not
blanket exclusions; only documented native terminal flush artifacts and
device-owned placement remain intentional differences. The historical layout
oracle has limited evidence for those dimensions: its old clean rows cannot
prove the newer geometry contract. It does not re-run, modify, or invalidate
completed `FIDELITY_AUDIT.csv` or `STRUCTURE_AUDIT.csv` rows.

```sh
cargo build --package mant
python3 -m scripts.roff.audit.audit_roff_layout --manpath /tmp/new-release/share/man \
  --corpus new-release-amd64 --max-pages-per-section 20 \
  --json /tmp/mant-layout.json --findings-only
```

For a new layout pass over the exact bytes already completed by the existing
content audit, use `--replay-fidelity-records` with that corpus. This reads
`FIDELITY_AUDIT.csv` only as a source-identity index, accepting its comparable
`clean` and `review` rows but not historical `skipped` or `hard-failure`
records. The prior audit results remain immutable while the new observations
enter `LAYOUT_AUDIT.csv`.

[`LAYOUT_AUDIT.csv`](../tests/fixtures/roff/LAYOUT_AUDIT.csv) is evidence for
newly selected renderer-layout sweeps, not a claim that older
content/structure samples were retroactively checked. It is independent of
both older ledgers: a completed layout row never rewrites or upgrades their
historical conclusions. Its [guide](../tests/fixtures/roff/LAYOUT_AUDIT.md)
defines the narrow signal and review lifecycle. Do not add it to daily CI;
only its self-check and focused regressions derived from confirmed findings
belong there.

Structure and renderer-layout scans verify the source transport before
selecting candidates or assigning a decoded digest. They cover plain input
and gzip or Zstandard with matching headers and suffixes. Their JSON reports
list inaccessible, corrupt, and unsupported inputs under `uncovered_sources`.

### Pinned-reference content and geometry audit

For a full-corpus replay of the existing structural, projection, target and
semantic profiles plus fidelity/layout against both mandoc and groff, use:

```sh
cargo build --locked --release -p mant --bin mant -p mant-engine \
  --example roff_structure_profile --example roff_projection_profile \
  --example roff_target_profile --example roff_semantic_profile
python3 -m scripts.roff.audit.audit_roff_all --manifest /path/to/source-manifest.jsonl \
  --output target/all-roff-audits --mant target/release/mant \
  --mandoc target/mandoc-migration/reference/mandoc \
  --reference-id cvs-20261013T025419Z-linux-x86_64-gcc-16.2.1-reproducible \
  --oracle-attestation crates/libmandoc-rs/upstream/oracle/attestations/cvs-20261013T025419Z-linux-x86_64-gcc-16.2.1-reproducible.json \
  --oracle-archive target/mandoc-migration/freeze-cvs-20261013T025419Z/upstream-cvs-20261013T025419Z.tar.gz \
  --groff /usr/bin/groff \
  --profiler-dir target/release/examples
```

Restore the reference with `scripts/rebuild_reference_mandoc.sh` first. The
identity, attestation and archive above belong to the active registered Linux
oracle; use a matching registered identity and evidence on other hosts, never
relabel another build. Use `--plan` to check the inputs without executing audits.
Each of the eight dimensions retains its existing candidate rules, and records
execution errors,
resource limits and external-context coverage separately. The output directory
must be new; historical CSV acceptance is not rewritten. Results bind the
manifest, actual source bytes, binaries and rules, but do not attest a binary's
build provenance or all external include/macro resources. A completed scan can
still contain uncovered pages and pending candidates. Run the separate content
and source-geometry census and reduced multi-width reader matrix below too;
legacy layout scores alone do not establish exact indentation or blank rows.

Content assessment keeps its public orchestration in
`scripts/roff/lib/roff_content_explanations.py`. Private proof families under
`content_explanations/` cover literal NAME prefixes, glyphs, equations, lists
and external links; compatibility projection remains separate from raw
comparison and source-bound explanation. Both census runners hash the shared
`IMPLEMENTATION_FILES` contract, including every proof module. A rule move
must preserve its evidence and admission conditions and update that contract.

The two manifest-bound runners choose their default worker count from the
effective CPU affinity/cgroup capacity, available memory (reserving 1 GiB per
worker), and the soft file-descriptor limit, with a hard ceiling of 16. They
also retain only two worker waves of page records at once. This makes a normal
local full-corpus run use an appropriately wider parallel pass without turning
the corpus into an unbounded in-memory queue. Pass `--workers N` (1 through
16) only when intentionally overriding that host-local recommendation; use
`--batch-size N` (1 through 64) to reduce retained per-wave evidence on a
memory-constrained machine. Each result summary records the resolved plan.

Use the independent rendering census after parser, lowering or reader geometry
changes. Supply an explicitly built, **unpatched** fixed upstream mandoc; do not
use the embedding crate's renderer as the only reference. Keep its source
revision/manifest and binary hash alongside the results. Groff remains a second
reference for resolving candidates, not an automatic tie breaker.

The manifest runner keeps failed observations, but distinguishes product
failures from a closed audit boundary: a standalone `.so` redirect cannot be
semantic-profiled through production `--input` without catalog discovery, and
an incomplete source tree cannot resolve a redirect by guessing outside its
root. Likewise, a groff invocation that emits no comparable visible tokens or
fails before comparison cannot judge ManT content. Those rows remain explicitly
uncovered (with their original detail); they do not become lowering
hard-failures. A reference with visible text that ManT loses remains a hard
failure.

The runner retains every raw renderer finding. It may separately label a
candidate `explained` only when a bounded source model accounts for every
affected occurrence and a stricter residual comparison is clean. For example,
the model can prove one literal groff-only named glyph that the pinned mandoc
renderer drops. It refuses dynamic requests, source continuations, partial
inventories, and unrelated similarly spelled words; this is an audit
classification, never a blanket compatibility exemption or a product-clean
result.

Punctuation probes are declaration-local: the audit compares an authored mdoc
function declaration or multi-operand `.Fa` phrase only when that exact phrase
is present in the reference rendering. It does not infer a lost separator from
the total number of commas or semicolons in an unrelated manual body. Literal
Unicode escape examples likewise remain visible when authored as examples and
are not parser-leak candidates by themselves.

```sh
cargo build --release -p mant
cargo build --release -p mant-ui --example geometry_audit
python3 -m scripts.roff.audit.check_roff_behavior_matrix \
  --mant target/release/mant --reference /path/to/fixed-cvs/mandoc \
  --geometry-probe target/release/examples/geometry_audit \
  --output target/rendering-matrix
python3 -m scripts.roff.audit.audit_roff_rendering \
  --reference /path/to/fixed-cvs/mandoc --reference-id cvs-YYYYMMDD \
  --manifest /path/to/source-manifest.jsonl --output target/rendering-corpus
```

Without `--manifest`, the census selects checked-in real manuals. A manifest
row supplies `id`, `source_path` and optionally the historical decoded
`source_sha256`; each run records actual source/transport hashes and reports
historical mismatches rather than silently treating changed bytes as reviewed.
The matrix replays the retained 46+15 original inputs, new request/flow/target
cases and actual Ratatui cell evidence at widths 20, 40, 80 and 120. The full
census compares CLI text at a wide reference width; it is not a full-corpus
interactive TUI test. Neither command builds inside `/tmp`.

The content oracle preserves Unicode and short executable names, occurrences,
order and operand/control leakage. The geometry oracle compares source-bound
hard rows, exact gaps and relative origins; it does not implement a second
roff interpreter. Dynamic execution, unknown framing, ambiguous source owners
and budget exhaustion produce `partial`/`uncovered`, never `clean`. A target's
presence alone does not prove its correct row: the reduced matrix uses exact
target/visible-row checks from the reader probe. Table/device geometry still
needs specialized tests and source review.

These tools report differences as review candidates, not product defects.
Even punctuation, reference hyphenation or page framing can explain a candidate.
Header/footer removal is exact and recorded, never arbitrary first/last lines.
Content triage keeps the original findings and records a separate residual
comparison. A supported literal mdoc NAME prefix can explain its generated
`Nd` separator at the exact source/output occurrence; it cannot normalize
authored punctuation elsewhere. Unknown execution and incomplete comparisons
remain unclassified. An explained content difference does not accept geometry.
The census retains every finding within the comparator's disclosed limit,
instead of retaining only the first three. Saved raw artifacts are bounded,
risk-ranked representatives across categories and corpora; they are not the
first pages encountered or an exhaustive review. Priorities describe signals,
not confirmed defects. Consult `artifactIndex` for actually retained files;
an `artifactCandidateKey` alone does not mean that a raw artifact was saved.

Decode limits, unavailable tools and incomplete source context are audit
coverage conditions, not automatic lowering defects. Decoder binaries are
included in run identities. Timeout arguments constrain individual child
processes; they do not promise a total wall-time deadline for parent-side
decompression, hashing, JSON processing or an entire document. An inline
conditional include is a possible external dependency even when its branch
may not execute; changed control characters and computed requests are not
fully interpreted by the source-context detector.
Mutation self-tests establish a covered baseline, then remove/duplicate/reorder
content, leak operands, alter gaps/origins and relocate targets. They run in
the routine local gate without installing mandoc.

The census bounds input/decompression, subprocess CPU/memory/output, timeouts,
worker queues, alignment work, findings and saved raw artifacts. Process limits
are **not** a filesystem/network sandbox: use trusted corpora or an externally
isolated host. Ordinary audit exit success does not mean all candidates have
been reviewed; `--verify` additionally rejects review candidates and incomplete
coverage. Keep compact acceptance evidence under `tests/fixtures/roff/`, with
large raw reports in local `target/`. Never rewrite historical ledgers merely
to turn a new audit green.

### Roff target-conservation audit

Visible text and renderer comparisons cannot detect a zero-width destination
that disappears while all surrounding words remain intact. The independent
target audit therefore lowers the same owned libmandoc parse used as its
oracle, classifies every deep-link owner as retained, deliberately excluded,
or unclassified, and compares each retained owner occurrence with a compatible
canonical IR identity or exact authored fragment alias. The comparison keeps
AST child paths, source lines, owner macro/kind, section, required IR role, and
container class separate. Lowered anchors also retain their addressable owner
source span, and the profiler records their concrete block/item/definition/cell
path. A target moved onto a neighbouring owner therefore cannot satisfy the
original obligation merely because its name, role, section, and broad container
still agree:

```sh
cargo build --package mant-engine --example roff_target_profile
python3 -m scripts.roff.audit.audit_roff_targets --fixtures --recheck-recorded \
  --verify --findings-only
python3 -m scripts.roff.audit.audit_roff_targets --manpath /usr/share/man \
  --corpus archlinux-host --recheck-recorded --findings-only \
  --json /tmp/mant-roff-targets.json
```

The fixture form is part of the Unix verification boundary. Distribution
trees remain local release-time evidence and are recorded incrementally in
[`TARGET_AUDIT.csv`](../tests/fixtures/roff/TARGET_AUDIT.csv). Its
[guide](../tests/fixtures/roff/TARGET_AUDIT.md) defines the oracle, review
lifecycle, and latest complete sweep. Automatic section tags are not compared
as literal strings because ManT deliberately derives a section ID from the
complete visible title, while an explicit `Tg` destination remains exact.
Unknown owner classes, invalid or empty target identities/fragments, genuine
unexpected targets, role collisions, duplicates, and dangling links are
independent findings. Every candidate or native-parser failure requires manual
review; confirmed loss becomes a licensed real fixture and a focused Rust
assertion.

### Roff semantic-entry precision audit

Target conservation cannot detect lowering that preserves every destination
but incorrectly promotes numbered prose or a target-only placement artifact
to a semantic entry. The independent semantic profile inventories the final
`SemanticIndex`, its source context and value-domain origins, and scans the IR
for high-confidence classification errors. It also inventories punctuated
ordinal candidates directly from the owned mdoc AST, retains each authored
definition-list subtype and complete term sequence, and requires the final IR
block at that source line to have the intended retained or recovered shape.
This independent source-side ledger detects over-conversion after the original
definition term has already disappeared from the IR:

The companion declaration-group ledger is bidirectional where roff supplies a
real group fact: every final group must match its complete native owner run,
including AST path and executed flow epoch. A contiguous final semantic subset
may omit only a source-proven presentation template: an mdoc search form (for
example `/RE` with an `Ar` placeholder), a man dash-plus-italic parameter
template, or a plain title-style label. A missing, reordered, or merely
unnamed final owner never qualifies as that exception. Conversely, roff has no
declaration-group syntax: an ungrouped consecutive run is recorded as census
evidence, not a failure, because it can be an index, a taxonomy, or independent
definitions without a shared source body.
The profile separately counts those ungrouped runs as census evidence; they do
not share the historical `unresolvedRuns` failure counter.

```sh
cargo build --package mant-engine --example roff_semantic_profile
python3 -m scripts.roff.audit.audit_roff_semantics --fixtures --recheck-recorded \
  --verify --findings-only
python3 -m scripts.roff.audit.audit_roff_semantics --manpath /usr/share/man \
  --corpus archlinux-host --recheck-recorded --findings-only \
  --json /tmp/mant-roff-semantics.json
```

Punctuated integer `term` or `value` entries, entries with neither an alias nor a visible form,
and non-`value` children inside a `Choices` domain are review findings.
The ordinal source comparison flags qualifying `Bl -tag` sequences that
remain definitions or any owner with an irreplaceable label that becomes an
ordered list. For example, a linked numeral, a completed HEAD row, or a
table data span can require retaining the definition. The `ordinalDefinitions`
census is independent of the owner comparison and does not add violations.
Aliasless generic terms and entries in NOTES, FOOTNOTES, or REFERENCES are
reported as bounded census data, not failures: those categories can be valid
and require source-aware human judgment. The fixture ledger is
[`SEMANTIC_AUDIT.csv`](../tests/fixtures/roff/SEMANTIC_AUDIT.csv); its
[guide](../tests/fixtures/roff/SEMANTIC_AUDIT.md) records the exact contract
and links to the archived broad sweeps.

The same profiler accepts an optional `queries` array (at most 16 literals)
and calls the production explanation collector. It adds `queryProfiles` without
changing the ordinary census. Native AST paths at the returned source coordinates
are candidates for human inspection, not proof that the head/body belongs to that
owner. Reviewed query gold additionally fixes source SHA, full head, source
coordinates, exact kind/names, body witnesses, independent empty owners and
forbidden direct evidence. Counts alone are not a correctness oracle.

```sh
# Network-free checked-in sources only; part of scripts/check.sh.
python3 -m scripts.roff.audit.audit_roff_semantics --fixtures \
  --query-gold tests/fixtures/roff/ENTRY_QUERY_GOLD.json
# Optional archived panel; missing/drifted sources remain unresolved, never clean.
export MANT_ROFF_CORPUS="$HOME/dev/mant-roff-corpus"
python3 -m scripts.roff.audit.audit_roff_semantics \
  --query-gold "$MANT_ROFF_CORPUS/audits/mant-tracked/tests/fixtures/roff/ENTRY_QUERY_GOLD.json" \
  --query-root corpus=/path/to/restored-original-corpus-layout \
  --query-root host=/path/to/frozen-host-manuals \
  --query-root checkout="$PWD" \
  --json target/entry-query-audit.json
```

The checkout manifest contains only the 17 fixture queries. The full historical
199-query panel is archived in mant-roff-corpus; use its explicit path for an
external replay. Both manifests contain selection/provenance notes, not
third-party manual bodies.
An expectation may describe a reviewed conservative Term without claiming a
runtime grammar or complete value domain. Do not mechanically bless new output
as gold: review source, AST candidates and the specific direct body first. An
unreviewed query or omitted evidence is not a pass. A developer-only profiler
request with `snapshot` (a saved `QueryBundle`) and `queries` can replay old IR
through the current collector; label this separately from running an old binary.
It has no native AST witnesses and cannot establish historical timing or parser
behavior. Keep large raw snapshots and run logs outside `docs/`.

### Mandoc reference replay

Optional fidelity/layout reference execution uses a dedicated process group,
the requested wall-clock timeout, a CPU limit of `ceil(timeout) + 1` seconds,
1 GiB address space, a combined 64 MiB stdout/stderr budget and 16 MiB stdin
budget. Output-limit and timeout failures discard partial results instead of
comparing them. Child resource limits survive exec; output is drained while
input is written. The reference environment fixes `LC_ALL`/`LANG=C.UTF-8`,
`TZ=UTC`, width and pager/formatter settings, retaining only `PATH` and `TMPDIR`
from the caller; resolved manual roots are supplied explicitly. Run on a POSIX
audit host with that locale available. Pure profiler/ledger checks do not need
an external renderer.

This is a resource boundary, **not** a filesystem/network sandbox. A hostile
renderer can access host files or detach descendants; use trusted corpus input
or run the audit inside an externally restricted container/VM. Resource-limit
checks do not certify arbitrary third-party formatters as safe. The bounded
runner's self-tests are included in fidelity `--self-check`.

The supplementary mandoc route reuses the same exact historical source
identities rather than selecting a second sample. It is useful for native mdoc
punctuation and formatter behavior, but it does not replace groff as an
independent parser-family oracle.

Configure `MANT_ROFF_CORPUS=/path/to/mant-roff-corpus` for broad scans.
External ledger defaults then use its `audits/mant/current` directory; without
that variable they use untracked `target/roff-audits` (fidelity can still run
without a ledger). Fixture commands retain their checkout-local ledgers.
Explicit `--audit-db`, `--fidelity-db` and `--source-ledger` take precedence.
Replay immutable historical ledgers using explicit paths under the external
`audits/mant-tracked` snapshot; do not overwrite that imported evidence.

For the mandoc route, use the active registered reference ID, explicit absolute
reference executable, locked pristine archive and matching oracle attestation.
Both `audit_roff_fidelity` and `audit_roff_layout` expose the corresponding
`--reference-id`, `--reference`, `--oracle-archive` and `--oracle-attestation`
options. The renderer must pass preflight before source rows are recorded.

The content route sends decompressed bytes directly to mandoc and records its
package identity. It expands only pure redirect pages within the selected
manual hierarchy; embedded include execution remains deliberately out of
scope. Reconstruct missing corpus files from the exact official artifacts and
verify their decompressed hashes before replay. Downloaded corpus trees and retained audit artifacts belong in mant-roff-corpus,
with provenance and an explicit archive policy; do not commit them to ManT.

The independent [mandoc content guide](../tests/fixtures/roff/MANDOC_FIDELITY_AUDIT.md)
and [mandoc layout guide](../tests/fixtures/roff/MANDOC_LAYOUT_AUDIT.md) describe the fixture contract and link to historical scope, renderer identities
and human conclusions in mant-roff-corpus. Replay
corpora serially because atomic CSV checkpoints protect interruption, not
concurrent writers.

`--syntax-priority` replaces path-only ranking with deterministic greedy coverage over the actual owned libmandoc AST. The development-only `roff_ast_profile` example reports macro names, node roles and parent/child shapes, normalized list/display/font state, tables, equations, parser diagnostic classes, and rendering-relevant node flags without copying document text. It also reports bounded interaction features: a node or parent/child context paired with its flags and normalized attributes, plus attribute pairs on the same node. The sampler weights these combinations ahead of isolated features, first preferring shapes absent from the completed CSV ledger and then underrepresented and rarer forms. This distinguishes merely having seen `.SY`, a no-fill node, and a font from having exercised their exact combination.

`--syntax-report` records per-feature corpus, ledger, reused-source, and selected-page counts plus representative paths; it measures exercised parser structure, not semantic correctness. `--syntax-cache` avoids reparsing unchanged `(corpus, path, source hash)` identities and supports compact `.json.gz` files. Both the profiler response and cache carry a feature-schema identity, so changing the set of observed AST flags or shapes invalidates and rebuilds an older cache instead of silently treating stale profiles as complete. Profiling uses bounded subprocess batches and isolates an abnormal native-parser exit down to the exact page instead of losing the whole scan. Unreadable host paths remain visible as report errors but do not masquerade as syntax features.

`--review-dir` writes a local, untracked review bundle for every selected page: the decompressed source, normalized reference text, ManT text, its exact finding, and a path-safe manifest. Use a bounded syntax-prioritized selection to build a deliberate manual review batch. Retain selected evidence in mant-roff-corpus under its provenance and artifact policy, not in the ManT checkout. The regular JSON report and CSV ledger remain compact metadata rather than a copy of the reviewed corpus.

Treat fidelity loss as three related but distinct classes: an unhandled construct, a recognized construct with an unmapped operand, or an incorrectly lowered recognized construct. Structured parser/lowering diagnostics can expose the first two classes, but a zero diagnostic count never proves fidelity because the third class requires an external oracle or a focused semantic regression. The local differential audit is therefore the discovery surface; reproducible fixtures and exact Rust assertions remain the CI gate.

The optional CSV audit database makes successive local runs incremental. A page is omitted from a normal run only when its corpus name, relative path, and decompressed-source SHA-256 match a row whose automated scan completed; an upgraded page and a historical `scan_status=skipped` row are scanned again. For a newly extracted distribution or release corpus, `--dedupe-across-corpora` additionally reuses a completed record only when decompressed bytes, topic, and exact manual section all match. Sources containing `.so` or `.mso` are never reused this way because their result depends on the owning hierarchy. Reused pages remain visible in the syntax report with their originating corpus and path; they do not create misleading duplicate CSV scan rows.

Pages containing `.so` requests use the indexed-manual path with an exact derived `MANT_MANPATH`, so aliases exercise the product resolver and localized hierarchies do not fall through to the default language. Renderer failures and empty comparison surfaces are hard audit failures rather than silently accepted coverage. Automated candidates enter as `review_status=pending`; a later clean recheck clears that automated state. After inspecting the source and both renderings, mark durable conclusions `false-positive`, `confirmed-open`, or `confirmed-fixed` and explain the decision in `note`. `--retry-skipped` migrates historical gaps, `--pending-only` revisits unresolved signals, `--recheck-recorded` deliberately ignores the completion index, and `--recorded-only` re-runs every unchanged page represented by that corpus. For multiple roots, paths are relative to their common parent so same-named `man/` directories remain distinguishable. The CSV records corpus exploration; fixed fixtures and focused Rust tests, rather than the host database, remain the CI regression boundary.

The full oracle is a local and release-time discovery tool, not a per-push CI dependency. Ordinary CI runs only its dependency-free self-check plus the focused Rust regressions derived from confirmed findings. When the audit exposes real semantic loss, add the smallest licensed page to the existing source catalogue, document its provenance, and encode the confirmed behavior in the corresponding `crates/mant-engine/tests/<source>/` module or a shared assertion. Do not add an allowlist merely to silence an unexplained candidate. If one complete terminal-reference comparison is clean while the other only has a review, the manifest runner records the raw review but classifies its dimension as `explained` with `cross-reference-presentation-divergence`; it does not choose a global formatter winner, conceal raw evidence, or suppress two-sided and partial-coverage candidates.

Every new corpus expansion also has a manual review budget. Inspect every `REVIEW` and `HARD` result, then inspect representative clean pages that collectively cover the corpus's table forms, no-fill or display content, font changes, links or includes, and its dominant macro dialect (`man` or `mdoc`). Compare the source, the reference renderer, ManT text, and the structured result when a layout difference could hide an IR error. Record each external candidate's durable conclusion and corpus-level scope in mant-roff-corpus; the checkout `FIDELITY_AUDIT.csv` and guide are reserved for reproducible fixture coverage. When that review establishes that ManT preserves the source semantics more usefully than the observed terminal reference, add the exact source-hash-specific evidence to the external deviation ledger (or the checkout fixture-only ledger when the page is a tested fixture) instead of loosely calling the host formatter “wrong”. This makes the ledger evidence of both automated breadth and deliberate human inspection without turning host-specific presentation into a CI gate.

Prefer complete, immutable release artifacts for permanent corpus rows.
Rolling `current`, snapshot, and ports trees are useful bounded exploration,
but record their time-bound source identities and evidence under a distinct
external corpus snapshot. Record the verified artifact/build identity and
aggregate result alongside it. Promote only a confirmed defect's exact licensed source and
focused regression, or replay the whole tree under a stable release identity,
into the corresponding fixture or external corpus ledgers.

For the aligned mandoc route, use the exact `reference_id` plus `-T utf8 -O width=200` in the deviation row. The coverage check then requires that current-renderer evidence to match either a reviewed `false-positive` comparison or a `confirmed-fixed` source conclusion in `MANDOC_FIDELITY_AUDIT.csv`; ordinary wrapping, equivalent tokenization, repeated instances of an existing class, and deliberate ManT layout policy do not qualify.

The audit routes share an explicit source-identity baseline rather than merely
similar row counts. Structure and CommonMark projection cover every recorded
fidelity identity; renderer-layout covers the fidelity rows with a completed
two-renderer comparison. The mandoc content profile exactly replays that
historical baseline plus checked-in fixtures, and its layout profile covers
every comparable mandoc row. Target-conservation and semantic-entry precision
each cover every checked-in fixture while their broader distribution sweeps
remain independent. Other targeted groff/structure sweeps may remain
supersets. See
the [coverage contract](../tests/fixtures/roff/AUDIT_COVERAGE.md) and run
`python3 -m scripts.roff.audit.check_roff_audit_coverage` before concluding a local audit
expansion. The default command checks only retained checkout fixtures; broad
coverage checks must explicitly select the matching external ledger set. See
the [fixture/corpus boundary](../tests/fixtures/roff/README.md).

ManT intentionally does not expose this comparison as a user-facing
`mant --verify` fidelity certificate. A reference renderer is unavailable on
some supported platforms, installed macro packages and pages are host state,
and groff/mandoc presentation differences require human interpretation. A
successful comparison therefore cannot certify an arbitrary excerpt. For a
specific statement that will be quoted or published, use a source-directed
audit over the owning page, inspect the source and both renderings, and turn
any durable semantic invariant into a repository fixture.
