# ManT native engine and crate boundaries

ManT is one native documentation engine with three presentation boundaries:
an interactive TUI, deterministic command-line projections, and a read-only
MCP server. Native man/mdoc pages and Markdown enter the same renderer-neutral
document model before any interface sees them.

That model is enhanced Markdown after source execution, not a native AST,
formatter program or pre-rendered terminal snapshot. Producers publish complete
content owners plus source-neutral semantic relationships and layout facts;
TUI, CLI, Markdown export and future HTML/UI consumers choose surfaces, colors
and viewport layout. See the IR README's responsibility checklist before
adding fields or changing nesting. Literal output is assembled before this
boundary rather than repaired separately by each frontend.

The architecture follows four constraints:

- parse each source once and share the resulting semantics;
- keep filesystem and process authority outside renderers;
- make every structured host and process contract explicit and versioned, and
  keep agent presentation compact and bounded;
- keep ordinary reading local, bounded, and independent from host manual tools.

The [semantic explanation design](semantic-explanations.md) records the
content/annotation boundary: ordinary content owns presentation, names do not
imply alias equivalence, and evidence collection is distinct from exact node
navigation. The current public APIs and user manuals below describe the
implemented contracts.

## Layer model

```text
local sources ─> mant-loader ─> mant-codec ─> mant-ir
                    │              └─ libmandoc-rs (roff)
                    └─ mant-sources

mant-ir ─> mant-query ─> mant-protocol projections ─> mant-render
    ├─> mant-render (body text)                         │
    └─> mant-ui (interactive layout) <─ shared roles ────┘

mant-engine composes loading and queries; hosts choose render / UI delivery
```

The README overview likewise separates content flow from orchestration: local
sources enter the loader, the codec calls `libmandoc-rs` for a native roff AST
and lowers it into IR, and the engine coordinates loader/query calls without
containing those crates. The codec also encodes document Markdown from IR;
renderers delegate that encoding to the codec while composing query reports
themselves. The `mant` host selects independent render/UI delivery.
The overview is not an exhaustive call or dependency graph: shared protocol
contracts also serve host callbacks, and the TUI shares render styles and cells.

That diagram describes data ownership. The compile-time workspace dependency
direction is related but not identical:

```text
mant
├─ mant-ui (tui) ─> mant-ir / mant-protocol / mant-render
├─ mant-codec (no native features)
├─ mant-loader / mant-query
├─ mant-render ─> mant-ir / mant-protocol / mant-codec (no native features)
├─ mant-engine
│  ├─ mant-ir / mant-protocol
│  ├─ mant-loader
│  │  ├─ mant-ir / mant-protocol / mant-sources
│  │  ├─ mant-codec ─> mant-ir
│  │  │  └─ libmandoc-rs (roff)
│  │  └─ libmandoc-rs (roff report/error types)
│  └─ mant-query ─> mant-ir / mant-protocol / mant-codec (no native features)
├─ mant-sources (read-only; mutation requires update)
└─ mant-ir / mant-protocol
```

Arrows show production dependencies; they do not imply serialization. `mant-ui`
deliberately depends on both the direct IR and the stable catalog DTOs it
exchanges with its host. The engine's default `roff` feature enables the loader's
native path, which in turn enables the codec's native lowering. Standalone loader and codec default consumers need neither
libmandoc, native zstd, nor a C compiler. The loader's `roff` feature owns
optional source decompression and native report/error types. Engine-only native
audit dependencies are development dependencies, not another production loader.
`mant-render` owns human report renderers and delegates complete document
Markdown encoding to `mant-codec`. `mant-engine` delegates pure content queries
to `mant-query`, while `mant-ui` owns interactive terminal
presentation. The `mant` crate is the composition root and the only crate that
turns those components into the user-facing process.

The crates have deliberately asymmetric responsibilities:

| Crate | Owns | Does not own |
| --- | --- | --- |
| `mant-ir` | Logical document addresses; source-neutral document and quick-reference IR; typed node IDs and ranges; visitors and derived indexes | Versioned process envelopes, parsing, files, or rendering |
| `mant-protocol` | Shared query contracts, logical projections, versioned JSON DTOs, validation, and stable business labels | Parsing, files, query execution, full report rendering, terminal policy, transports, or processes |
| `libmandoc-rs` | An owned libmandoc parse tree, diagnostics, parser lifecycle, C build boundary, and default-off bounded upstream reference renderers | ManT types, source discovery, or ManT's semantic presentation |
| `mant-sources` | Registered Markdown discovery and optional transactional Git/archive installation | Native manuals, rendering, or MCP |
| `mant-codec` | In-memory Markdown/tldr decoding; optional libmandoc lowering; semantic annotation and identity production; portable document Markdown and source-bound artifacts | Source acquisition, discovery, query execution, protocol DTOs, terminal policy, or source updates |
| `mant-loader` | Read-only discovery, configuration and source I/O; optional native decompression/redirect policy; tldr composition; bounded BFS and owned loaded scopes | Query execution, report rendering, subprocesses, downloads, or cache updates |
| `mant-query` | Bounded strict selection, outline/excerpt/reference projections, search and independent explanation over existing IR; borrowed scope queries | Source discovery or loading, report rendering, native parsing, or input mutation |
| `mant-render` | Existing IR/DTO body and report formatting, semantic style composition, reference presentation, borrowed grapheme-safe cell primitives | Source loading, query execution, native parsing, terminal I/O, viewport state, or link activation |
| `mant-engine` | Complete-request validation and loader/query composition | Its own parser, source loader, query algorithms or report renderers; maintenance, CLI policy, terminal lifecycle, or MCP transport |
| `mant-ui` | Interactive navigation, document tabs, discovery requests, links, history, search, selection, typed copy requests, and widget layout | Filesystem lookup, source mutation, system clipboard access, or terminal acquisition/restoration |
| `mant` | User-facing modes, terminal detection and lifecycle, pager delivery, native/OSC 52 clipboard delivery, tldr/source updates, request JSON, schemas, and MCP stdio | A second parser or frontend-specific document model |

`mant-ir` is deliberately the semantic center, while `mant-engine` is the
execution layer that queries content acquired by `mant-loader`. Codec
inputs are caller-owned text/bytes and metadata labels; decoding never grants
access to paths named by those labels. Parsing, annotation and document encoding
have one implementation in `mant-codec`. Source I/O and scope acquisition have
one owner in `mant-loader`; selection and evidence queries have one owner in
`mant-query`; body and report presentation have one owner in `mant-render`.
These eleven workspace crates are actual boundaries. Explicit tldr maintenance
belongs to the executable host. The engine exposes its complete-request workflows,
not forwarding aliases for codec, loader, query or rendering APIs. There is no
protocol-to-render dependency. The
engine's render dependency is development-only, retaining cross-layer regression
tests without granting production workflows presentation authority.
Interactive queries pass an in-memory `ResolvedContent` directly to
`mant-ui`; human renderers also consume
the in-memory model. They do not serialize through JSON or spawn a child
process. Structured host and process interactions instead use
`mant-protocol`: the TUI catalog callbacks, one-shot request JSON, CLI query
JSON, JSON Schema, and MCP all share its logical identities and projections.
CLI and request boundaries serialize versioned envelopes; MCP renders focused
projections as bounded text or CommonMark rather than exposing the complete
AST.
Source update and prune commands use their own schema-marked maintenance
reports owned by `mant-sources`; they do not become document protocol variants.

The executable enables all fourteen orthogonal capabilities by default:
`roff`, `zstd`, `host-manual-db`, `manual-scan`, `manual-extended-paths`,
`markdown`, `markdown-update`, `tldr`, `tldr-update`, `tui`, `desktop`,
`pager`, `schema`, and `mcp`. Each capability can be selected independently
(with explicit feature implications: `zstd` and `host-manual-db` imply `roff`,
`markdown-update` implies `markdown`, `tldr-update` implies `tldr`, `desktop`
implies `tui`, and `mcp` implies `schema`). Missing capabilities remove their
CLI execution switches, not protocol schema variants.

Three canonical release build profiles share the same codebase:

- **Full (`default`)**: all fourteen features enabled for Linux, macOS, and Windows.
- **Unix Native Slim**: `roff,host-manual-db,tldr,tldr-update,tui,pager` (plus
  `zstd` on Linux; omitted on macOS). Disables `manual-extended-paths`,
  `manual-scan`, `markdown`, `markdown-update`, `desktop`, `schema`, and `mcp`,
  following strictly native Unix manual path conventions, pure-Rust read-only
  host manual database readers (`man-db` GDBM `index.db`, `mandoc.db(5)`,
  plain-text `whatis`), O(1) single-page path probing for un-indexed roots, and
  OSC 52 clipboard output without pulling `mant-sources`, `toml`, `ureq`, `tar`,
  `zip`, `schemars`, `rmcp`, `tokio`, or `arboard`.
- **WASM Online (`wasm32-wasip1`)**: `roff,manual-scan,tldr,markdown,tui` for
  in-process shell embedders such as `brush`. Uses `libmandoc-rs`'s checked-in
  `config/wasi.h` memory-only build, `mant-ui` decoupled from `crossterm`, and
  `mant::run` injectable stdio streams.

Manual inventory is read-only metadata and remains available without native
parsing. Process startup is synchronous; only explicit MCP delivery creates an
asynchronous runtime. Embedded reader services and immutable document snapshots
do not acquire the terminal. The host owns reader and pager sessions, restoring
their shared resource ledger on normal exit, failure, panic and supported Unix
signals.

### Rendering and terminal layout

Report renderers consume already materialized protocol values. They cannot
rediscover sources, continue a graph traversal, run a search, or infer a second
semantic index. Plain and decorated text share one block-layout implementation;
decoration must preserve visible text and boundary whitespace. Document Markdown
remains a codec format, while outline, excerpt, search and explanation Markdown
are reports composed from those existing values and source-bound codec mappings.

Stable entry labels stay in protocol because query projections also need them.
Rendering-only name maps borrow the original inline roots for one operation;
equal text in another owner never acquires its styling. Pure owner/scalar
coordinates, shared layout geometry and reusable target URI encoding stay in IR.
The render crate supplies grapheme-safe slices of already sanitized display text,
not source-coordinate rewrites. UI adapters retain Ratatui styles, continuous
style runs, wrapping policy, viewport caches, anchor rows, hit maps and selection.
Copying a target calls its IR URI encoder rather than reusing a readable label.

Multi-document operations use `mant-protocol::DocumentScope` as a host-neutral input. `mant-loader::DocumentLoader` resolves its ordered roots, follows only typed IR `Document` and `Manual` edges, and returns one bounded breadth-first graph plus the loaded documents in matching order. Search, explanation, CLI JSON, and interactive search consume that same scope; they do not infer families from filename prefixes or merge independent document trees into one AST. The TUI receives the already loaded scope in memory, while its ordinary catalog finder remains a separate global host callback.

Scope loading has one private admission point for a new snapshot. It checks the
aggregate retained-content budget before committing the paired graph/content
records, address index, queue and byte count. A budget rejection leaves those
records unchanged; its caller records the appropriate unresolved root or frontier
reason. Duplicate roots and already loaded links update provenance without
retaining or charging for a second content snapshot.

The loading result keeps its graph and content private with immutable accessors
and a joint ownership-transfer operation. Pure collection queries instead accept
`mant_query::QueryScopeView`: borrowed IR plus a logical graph, never a loader service or a
callback capable of acquiring missing content. View construction validates exact
address/length/order alignment and graph provenance; the caller supplies one
coherent snapshot and retains responsibility for freshness. Query execution does
not serialize or clone entire documents. The application workflow joins loading
and querying and maps their errors, while global evidence order, source reports,
pagination and copy budgets remain in the query implementation.

This separation also explains why `mant-protocol` depends on `mant-ir`: its
DTOs project selected semantic types and provide explicit conversions,
but the IR never depends on a protocol version. Dependency direction therefore
keeps the semantic model usable without process framing.

### Internal ownership boundaries

Private modules preserve the public crate APIs and wire contracts. They make
the following operation-local handoffs explicit; none adds a global cache or
a second parser, selector resolver, or audit oracle.

| Owner | Handoff and invariant |
| --- | --- |
| Codec definitions | Styled form candidates retain parameter evidence; topology/context preparation precedes producer identity allocation. Shared IR validation and local navigation policy are not duplicated by the codec. |
| Query selectors | Typed paths and IDs resolve immutable content; producer recognition is not repeated during navigation. |
| Query explanation | An independent collector visits immutable IR owners and explicit relationships, preserving name/form/literal/relationship bases. Global scope pagination and content budgets do not alter strict navigation or source authority. |
| Codec lowering | Prepared Markdown pairs original events with source declarations. Roff flow state, target provenance, and table recovery plans preserve their distinct physical-line and owner policies. |
| Codec encoding | Complete document encoding owns canonical bytes and borrowed owner mappings; report fragments expose decoration without semantic declaration metadata. |
| Query search | A validated matcher is reused within one scope request. Canonical Markdown artifacts borrow original content and carry final anchor ranges; source-coordinate mapping remains separate from result collection. |
| Loader discovery and scope | One explicit loader snapshots registry/manual indexes. Admission pairs graph/content, address positions and budgets; readonly probes never launch a process or update a cache. |
| CLI and MCP | Native request decoding is separate from execution; rendered CLI data travels with its business status. Owned MCP presentations perform preparation before rendering, sanitization and character paging. |
| Sources | Read-only installation probes collect lazy facts, while callers retain their own trust policy. Selection precedes staging; only synced metadata produces a prepared installation for controlled activation. |
| UI | Logical fragments carry text and anchors together. A document session owns its view, viewport and width cache; explicit switch reasons preserve search only when appropriate. Terminal acquisition/restoration remains separate from host callbacks. |
| Native wrapper | Raw ABI views, synchronous session ownership, immediate owned transfer and optional renderer output are private boundaries. Bundle arguments retain their path allocations and borrowed source bytes for the complete call. |

Document validation separates indexed identity checks from the content visitor
and diagnostic classification. Its entry point preserves the order of source,
identity, content and relationship findings. The codec's `encode/artifact`
owns canonical bytes and borrowed node ranges; `encode/mapped` owns the same
text value through navigation and prefix transforms. `encode/blocks` handles
block syntax and assembly, while `encode/table_projection` flattens accepted
table rows without changing their word boundaries or semantic ownership.

The Markdown event cursor owns nesting accounting and original offsets. A
separate heading identity ledger allocates destinations and remaps exact fragment
aliases; the root/section driver preserves source order before title extraction
and entry annotation. Removing invisible declarations does not replace original
item identities with the position of their first remaining content block.

Developer profilers share JSON-lines framing only. Their schemas, expected
owners, observed structure and matching policies remain independent of
product lowering. Test modules are grouped by behavior rather than by the
historical review that introduced them.
Large suites register private contract groups and keep shared constructors
and assertions in one fixture module. Moving a test retains its source,
expected result, function name and configuration attributes.

Roff structural consumers pass an explicit formatter state containing current
and previous font selections and spacing mode. Source services do not hide
formatter state in interior-mutable cells. Shared streaming container boundaries
route borrowed children to inline or structural consumers; physical-line cursors
advance at executed words, independently of font wrappers. List controls execute
in source order instead of being replayed by a second spacing scan.

The text executor borrows the existing font and zero-advance registers through
one execution context. Named policy fields select source interpretation;
they do not replace independent native flags with an exclusive mode. Word
projection borrows its destination and registers for the duration of a write.
Changing an output owner therefore does not construct another text executor.

Definition fields record native cells at text execution, before semantic
projection. One incremental buffer decides accepted passes and rejected
suffixes; private output-owner markers map that decision through styles and
links without granting them native width. A real flush hands forward its
captured device position and retires its buffer once, while output drains
keep live execution facts. Shared Tab configuration and basic-unit field
bounds persist across those owners. Source scopes restore geometry at their
native return point; a helper return is not a formatter line boundary.
The selected reading contract preserves HANG words lost solely to margin
overflow, while explicit word-end break rejection follows the pinned CVS.
Nested list phases in a definition HEAD borrow that same field and word
execution state. List pre/post and generated labels execute in source order;
only their local geometry is saved. Item post clears the native list flags,
so returning from a nested list cannot resurrect the outer HEAD's old flags.
Each new column BODY installs its own flags. Ordinary item BODY returns run
their actual native post even when an enclosing field remains alive.

Accepted row origins use the current semantic owner's coordinate base, not a
previous sibling BODY's base. Owner changes rebase only this projection;
they do not move the native device row or consume input. Geometry checkpoints
restore that base with their source scope. Signed relative origins stay signed
through private carriers until they become the existing IR row hints, so an
outdent cannot turn into maximum positive padding.
Temporary collectors retain an explicitly shared inline owner while its device
row remains open. The original item HEAD pre installs its source list offset
after preceding siblings, and column origins return with their paired geometry.
An owner's row-coordinate base does not imply that structural BODY layout
already represents the field's minimum blank distance; HEAD word gaps remain
accepted content. Completed field passes project their captured receipt without
executing another conditional native newline.
Filled and literal displays use the same display driver: BODY pre and actual
post execute before an output drain. Conditional native newlines test live
input and device occupancy before adopting any simulated flush result.

The private definition modules separate cell consumption, output retirement,
fill-mode transitions, vertical rows and geometry checkpoints. Their methods
operate on the same execution state. Moving a handler between these modules
does not add a new state-transfer or restoration boundary.
The surrounding block-flow modules separate input boundaries, column operations
and output completion. Inline builder and execution lifecycle methods operate
on the original owner and register structs; module boundaries do not drain,
clone or recreate the active formatter.

Within inline output, word recording delegates native writes and rewind
execution to `record/input`, and authored pass projection with borrowed
prefix ownership to `record/passes`. Boundary dispatch delegates recorded-word
assembly to `boundary/word` and deferred padding to `boundary/spacing`.
These are phases over the same live registers and output owners, not new
execution scopes. Their existing receipts retain separator, row and input
retirement distinctions; module extraction must preserve their call order.

The mdoc list entry point dispatches ordinary, definition and column lists to
separate lowerers. Its shared `items` module only collects control slices and
target owners; those slices still execute once, in source order, in the chosen
lowerer. Moving collection does not introduce a formatter scope or a second
target-recovery policy.

UI lowering keeps one `DocumentBuilder` with its pending gaps and anchors.
Private block, inline, section, list, table and quick-reference modules add
logical content through that builder. Styled inline projection and navigation
inventory retain their existing separate owners in the document layer.

Text table layout prepares each admitted cell once. That result carries both
rendered rows and their visible counterparts, so width calculation and final
placement reuse the same content traversal. Visible rows supply display-cell
geometry; rendered rows retain opaque caller decoration, including closing
sequences on otherwise empty tails. Dense and sparse placement share this
prepared result. A placement fallback reuses it rather than lowering the cells
again; geometry and output budgets are checked before recursive cell layout.

The native wrapper copies borrowed libmandoc nodes before freeing the parse
session. It retains raw text sentinels beside printable text, table cell fonts,
normalized section and reference quote decisions, and mdoc body-close targets.
Borrowed C addresses are used only to resolve those targets during one transfer;
owned IDs cross the crate boundary. Successful internal strings require valid
UTF-8. Syntax and equation copies have cumulative node and byte budgets as
well as depth limits; known truncation enters the IR as a content-coverage
diagnostic. Native equation boxes remain structured through IR. Their checked
readable projection serves existing text consumers, and inline equations retain
their location among surrounding prose. Opaque tbl cells retain the native
operand stream: cell provenance alone does not prove the executed equation
delimiter or definition environment, so lowering does not infer equation
structure from root-source spelling. Optional source-backed T{} inline
enrichment has one cumulative page allowance for scan, input, attempts and
candidate output. Refusal retains finalized cell payloads; rejected candidates
cannot publish formatter state or diagnostics, and already spent work is not
refunded.

One block driver retains routing and execution order. Container scopes, control
requests, filled flow, no-fill flow and synopsis declarations own their respective
transitions. Control classification is read-only; execution explicitly distinguishes
a consumed request from a boundary request whose inline content still needs to
be lowered. Returning from nested structural content transfers the executed
formatter state once, without replaying controls or draining pending targets early.

Filled text, literal rows, pending targets and hanging-paragraph origin remain
independent state axes. Each text buffer owns its payload and source positions;
taking it resets that buffer, not the other flow or persistent font selection.
The block state coordinates flush order, target attachment and first-line origin
consumption. Numbered-list progression is separate from shared declaration heads:
new ordinals require the physical output tail, while relative-indent continuations
retain their owner across separately emitted spacing. TQ head continuation still
requires an immediately pending empty definition and does not imply aliases.

## Shared document model

`mant-ir::Document` is the source-neutral in-memory representation. It contains
root content, recursive sections, blocks, inline nodes, layout hints, source
locations, diagnostics, and optional semantic entry facts. Node identities
use `NodeId`; exact Markdown coordinates use half-open UTF-8 `TextRange`
values; `DocumentIndex` provides a derived lookup sidecar without embedding
mutable caches in the tree. Syn-style `Visit` and `VisitMut` traits keep
cross-cutting passes exhaustive as the IR evolves.

Semantic discovery is a derived path through that shared model:

```text
source syntax
    └─> ListItem / DefinitionItem + entry: EntryFacts   authoritative owner facts
            └─> SemanticIndex + SemanticEntry   rebuildable concept hierarchy
                    └─> outline/excerpt          selective protocol projection
                            └─> CLI / TUI / MCP   shared selection and content
```

The index does not own another copy of the prose. Validated entry names select
an owner, forms preserve its complete authored syntax, the entry ID addresses
that original item, and children preserve semantic ownership. Linked-document
targets are separate typed relationships, not replacement content. An
outline may emit only summaries or selected kinds without changing the source
document.

Producer-specific evidence is resolved before it disappears: Markdown keeps
the original item/event identity through annotation removal; native lowering
records explicit term forms and styled name bindings after content normalization.
Both retain the original item source span. Shared IR validation then checks
forms, names and relationships independently. Unannotated containers are
transparent to semantic discovery, while any annotated child establishes an
owner boundary even when some of its facts are invalid. Link traversal still
visits the full tree in source order; it is not the direct-child index walk.

Search uses ranges composed alongside Markdown rendering, including flattened
table cells. HTML anchors control presentation/navigation, not semantic ownership.
The render operation's owner keys and validated-name caches are local to one
immutable document view; they are neither wire identities nor process caches.

Typed inline navigation forms a second, orthogonal graph:

```text
navigation identities
├─ Section / entry NodeId / Inline::Anchor  normalized current-document destinations
│  └─ FragmentAlias[]                     exact source-authored deep links
└─ Inline::Link target
   ├─ Section                              current-document reference
   ├─ Document / Manual                    bounded logical document edge
   └─ External / Email                     explicit host action
```

Only the `Document`/`Manual` branch expands a `DocumentScope`. This prevents external URIs,
page-local jumps, prose that resembles a manual name, and physical paths from
silently changing the documents searched by an agent or frontend.

At a structured integration boundary, `mant-protocol::DocumentResponse` adds
the exact `mant.document/v0.15` discriminator and producer metadata. `mant.query/v0.15`
combines an optional document response with an optional tldr quick reference
while preserving their different origins and licences.

The model carries intent that a renderer cannot safely recover from text:

- section and anchor IDs identify page-local destinations;
- native zero-width targets survive structural lowering even when libmandoc
  moves them onto paragraph, display, list, item, function, or section owners;
- entry facts remain attached to either item shape, while the rebuildable
  `SemanticIndex` classifies commands, parameter families, configuration keys,
  variables, values, and terms; it preserves selectable names separately from
  authored forms and reconstructs nested ownership;
- `Inline::Link` has an explicit target kind for a hierarchical Markdown
  document, installed manual, page-local section, external URI, or email;
- `OutlinePath` validates internal one-based outline addresses; its protocol
  projection is the serialized `NodePath`, distinct from filesystem paths and
  labels;
- external and email links remain distinct from local navigation without
  multiplying overlapping inline node variants.

The TUI activates these typed nodes and asks the `mant` host to resolve only
cross-document addresses. It never reconstructs a destination from a rendered
label or opens an arbitrary local path. Non-interactive renderers preserve the
visible link text even when their output medium cannot activate it.

Every versioned document-query payload carries an exact schema discriminator.
Rust Serde types are the serialization authority and Schemars derives Draft
2020-12 schemas from them. IR types reused by protocol projections are treated
as a wire-bearing semantic subset: CI snapshots their complete structural
schemas and rejects representation drift under an unchanged discriminator.
The complete compatibility rules and field-level contracts live in the
[protocol reference](../manuals/mant-protocol.md).

## Source resolution

`mant-loader::DocumentLoader` owns one lazy snapshot of registered Markdown and
the native manual index. Reusing it keeps discovery and lookup consistent across
a TUI session; constructing a new loader observes current local state. The engine's
`DocumentResolver` owns a loader and combines its results with query execution.

Logical catalog addresses have three roots:

```text
documents/<path>
sources/<source>/<path>
manual/<section>/<name>
```

An unqualified selector checks personal Markdown first. Configured sources then
sort around native manuals at priority zero: positive sources precede manuals,
manuals precede zero and negative sources, and sources are ordered by descending
priority and ascending name. Exact paths precede unique component suffixes.
Collisions remain explicit instead of choosing an arbitrary file.
Physical input is a separate request variant and never becomes a positional
logical selector.

### Native manual pipeline

One immutable `ManualIndex` owns both catalog discovery and exact lookup. It
derives roots from `MANT_MANPATH`, `MANPATH`, and platform conventions, then
indexes raw, gzip, and zstd files in traditional `man<section>/` directories
and flat roots. Its dedicated path layer reads Linux man-db maps and mandatory
roots (or mandoc `man.conf`), macOS PATH, active-developer, `MANPATH`, and
`MANCONFIG` sources, and an optional ManT-owned `~/.config/mant/man.conf`
on all platforms, after explicit `mant.toml` roots. That personal parser materializes normalized directives in four phases: primary and
one-level fragment roots, current-PATH mappings, then mandatory roots. It
expands `%NAME%` once, matches Windows environment names case-insensitively,
stops traversing fragment patterns at the global bound, and keeps rejected or
truncated directives as non-fatal discovery diagnostics for `mant --doctor`.
With discovery enabled, native and compatibility roots follow, then the
configured data root's `man/` directory. `discover = false` skips personal and
native fallback, retaining only explicit TOML roots. Unix hosts retain user,
PATH-derived, and conventional system locations. All platforms share Unix-like
ManT config/data/cache defaults with environment and TOML overrides.
No lookup spawns the host `man`, `manpath`, or `xcode-select` program.

Rust owns source I/O and decompression before plain roff bytes cross the parser
boundary. Reads are capped for stored and decoded data. Redirect-only `.so`
aliases are resolved against the indexed collection with canonical-path,
cycle, depth, and total-byte checks. Directory symlinks are not traversed. An
explicitly indexed leaf symlink may identify an external file, but every `.so`
target must remain inside the logical manual root. Direct `--input` pages have
no collection root and therefore reject redirect-only aliases.

The loader's `manual_input` boundary owns these loading policies, cumulative
16 MiB stored/decoded budgets, the 16-redirect cap and `ManualError` categories.
The `mant-codec` roff byte API returns native parse errors, not loader errors. Its
standalone-alias recognizer is pure syntax: it does not validate or authorize
filesystem paths. Loading calls that recognizer before applying root policy,
then passes one borrowed prepared byte buffer to parsing/lowering. The source
label is metadata only, includes remain denied, and the loader attaches the
resolved alias metadata after success. Report-bearing calls return the same
owned native witness used for lowering, without a second parse or source copy.
This is a source-access boundary, not a claim of zero operating-system calls:
the native wrapper may allocate a private diagnostic capture file. Neither that
capture nor the metadata label authorizes loading another source.

`libmandoc-rs` wraps the bundled C parser behind a small private shim. Parser
calls retain the completed native session only while shallow borrowed node
snapshots are copied directly into owned Rust data; the session is released
before the fully owned result returns, and there is no intermediate owned C
AST. Reference-renderer calls instead format the tree in the same native
session without building the Rust AST. `mant-codec` alone lowers the owned
tree into `mant-ir`. Linux, macOS, and Windows use the same parser version;
Windows supplies bytes through a
checked memory-only configuration instead of exposing POSIX file transport to
C. ManT invokes libmandoc with native includes denied after Rust has resolved
the source chain.

The standalone crate additionally offers exact `man`/`mdoc` input selection
and two least-authority `.so` boundaries: a strict caller-approved filesystem
root on every native target, plus a bounded `SourceBundle` virtual tree with
no host-filesystem fallback. On Windows, the strict root is resolved and read
by Rust while the C parser remains memory-only; reparse points are rejected
and the opened handle's final path is checked against the approved root. Its
default-off `render` feature exposes
libmandoc's ASCII, locale-independent UTF-8, and HTML reference formatters
through a per-call output sink. These are library capabilities, not a second
ManT rendering path: `mant-codec` consumes the owned parser tree, while
`mant-render` reports and the UI render the resulting shared source-neutral IR.

The standalone parser defaults to the `compat-pandoc`, `compat-libbsd`, and
`compat-gnu-eqn` enhancements. Each can be selected independently with default
features disabled; the build script supplies the corresponding `MANT_MANDOC_*`
C macro. Codec and loader dependencies explicitly request all three to retain
ManT's reading contract. Safety limits, TLS, completeness reporting, flow/tbl
execution evidence and private FFI layout do not depend on these switches.
Owned equation text and codec lowering share `EquationBox::normalized_text()`;
the native renderer retains the pinned CVS equation behavior.

The active libmandoc baseline is the fixed mandoc `cvs-20261013T025419Z` snapshot,
checked out at 2026-10-13 02:54:19 UTC and recorded by a checksummed per-file
CVS revision manifest. Remaining mutable character, diagnostic, tag,
roff-request, formatter-tab, and HTML-ID globals are made thread-local by
local patches; equation substitution counters are already parser-owned
upstream. The shim keeps source roots and diagnostic capture thread-local
as well. Independent parser calls
therefore run concurrently without a process-wide lock; one-time native
initialization remains synchronized. Date conversion avoids process-global
timezone mutation and uses reentrant platform APIs where local time is
required. Recursive re-entry on one thread is not supported, and the Rust
node transfer and native equation expansion stop after 256 levels so hostile
nesting cannot carry an unbounded C tree into recursive Rust consumers. A
finite truncated tree remains successful and carries a typed parser finding;
native construction beyond 512 parent levels instead fails before finalization
or validation. Reference renderers preflight both syntax and equation depth
at 256 levels, and native cleanup is iterative. For truncated successful reports,
the codec lowers those findings as `manual.syntax-depth-truncated` and
`manual.equation-depth-truncated`. The pinned native input-budget error also
receives a stable `InputProcessingLimit` code, lowered as
`manual.input-processing-limit` with `ContentCoverage`. Its safe partial tree
can retain a rejected callable macro and its operands as literal words;
those words do not prove that the original macro executed. Expansion, replay
and input-stack guards can instead omit an unexecuted suffix. Query summaries
retain incomplete content and semantic coverage information through their
existing flags and diagnostics; ordinary warnings
keep their separate impact. This classification does not change native
limits or turn fatal parse failures into successful documents. A
mixed Rust/C ThreadSanitizer runner guards this boundary locally because
instrumenting only Rust would miss races inside the vendored parser and
optional formatters.

### Markdown and installed sources

`mant-codec` parses supplied Markdown through `pulldown-cmark` with source
positions. It lowers a
deliberate structural subset—headings, prose, emphasis, code, links, code
blocks, lists, tables, hard breaks, and thematic breaks—into the shared IR.
Unsupported blocks retain their exact visible source with diagnostics instead
of disappearing. Recognized definition lists receive the same semantic
identities as native-manual definitions.

The registry preserves extension-free relative paths below personal
`documents/` and each installed source. Discovery is bounded and rejects
case-only logical collisions for cross-platform safety. Personal documents may
use explicit leaf-file links to regular files, including external targets;
directory and broken links are ignored. Managed caches never follow links, and
source acquisition rejects selected Git or archive links before activation.
Relative Markdown references are resolved lexically within their current
source and cannot escape into another source.

The default `mant-sources` feature set is read-only. Only the native `mant` CLI
enables update support: shallow Git acquisition and bounded HTTP archives feed
the same staging and atomic activation transaction. MCP sees installed local
state but has no update, network, or prune operation. Configuration, provider
metadata, precedence, and cleanup behavior live in the
[document-source guide](../sources.md).

### Quick references

Tldr content remains a distinct `QueryBundle` channel rather than a special
document section. Cached tldr-pages data and a Markdown-owned tldr preface use
the same pure codec parser and presentation model, with origin metadata controlling
attribution. Projection path `0` and selector `tldr` expose this channel
without renumbering ordinary document sections. Explicit tldr resolution uses
the registered-document precedence groups, filters each group by actual
embedded content, and places the cache at the shared built-in priority-zero
boundary. This keeps source ranking in `mant-sources` and content policy in
`mant-loader` instead of duplicating either rule in the CLI.

Named lookup plans the full-document source and quick-reference policy as
orthogonal decisions. An explicit manual section fixes the full document to one
native category but still permits a section `1` or `8` quick reference under
the combined policy. `ManualWithTldr` also permits that attachment while always
requiring a native document, including for section-less interactive links.
Manual-only excludes it, and tldr-only omits the full document.
The CLI recognizes only explicit section forms; dotted logical names
are never reinterpreted after a failed lookup.

Cache locations, platform/language selection, reads and readonly executable
probes live in `mant-loader`; syntax parsing lives in `mant-codec`. Loader
never spawns an updater or creates a missing cache. Every engine feature is
read-only. Subprocess-backed updates through an installed tldr client or Git
live in the `mant` host maintenance module; the old engine `tldr-update` feature
and updater exports are removed. The host explicitly invokes maintenance, as
it does `mant-sources` acquisition. Reusable engine consumers receive discovery
and querying without update authority, while MCP exposes no update entry point
even in the full executable. Update staging, activation, failure reporting and
Windows command-interpreter handling retain the same implementation and tests.

## Presentation boundaries

### Interactive TUI

`mant-ui` receives a complete typed bundle plus host callbacks for catalog
discovery, document loading, copy delivery, and safe external URI handling.
Only a validated `ExternalUri` can cross the latter callback, so Markdown and
tldr link producers cannot bypass the shared HTTP(S)/mailto activation policy.
The state machine owns a hierarchical Outline tree whose collapsed entry
groups use the same direct/descendant/form summaries as the default protocol
outline and whose expanded nodes follow the same `SemanticIndex`, a bounded
document tab stack, terminal-cell selections, a complete-catalog finder, page search, typed
link hit regions, and bounded back/forward history. It emits plain-text visual
selections or complete semantic-node Text/CommonMark requests without opening
a system clipboard itself. Successful local jumps stay in memory;
cross-document requests return exact `DocumentAddress` values to the host.
Only HTTP(S) and `mailto` URIs may be delegated to the platform handler,
without invoking a shell.

### CLI and request JSON

Direct CLI projections and `--request-json` execute the same query engine.
Complete queries, outlines, excerpts, semantic explanations, searches, and
catalog results have independent versioned contracts. Human text and
CommonMark are renderers over those values rather than alternate parsers.

The composition root's `output_policy` separates content format, text colour,
and display mode. It resolves command capabilities and a once-sampled terminal
environment before execution; parsers and the IR do not inspect terminal state.
Automatic full reading uses the TUI, terminal-owned text projections may page,
and redirected or stdin-protocol queries remain direct. The process host's pager
receives already rendered, terminal-sanitized content, owns overflow/wrapping
and terminal restoration, and never queries documents itself. Its pinned vendor
implementation and complete licenses ship inside `mant`; they are not a reader
dependency. The embedded reader receives events, time and explicit capabilities
without acquiring raw mode, an alternate screen or signal handlers. Shared command
execution retains result status and stderr across direct and paged delivery.

Search renders one canonical CommonMark projection together with structured
semantic node ranges. A visible-text map then preserves exact generated
Markdown coordinates without rediscovering owners from rendered anchors. This
keeps literal and regular-expression results consistent across text and JSON
presentation.

### MCP stdio

`mant --mcp` keeps standard output exclusively for JSON-RPC and exposes only
five read-only local discovery and query tools. Closed input schemas derive
from Rust parameter types. MCP accepts logical document identities rather than
arbitrary host paths, never invokes Git or HTTP, and reads current local state
on each call. Successful results contain one bounded text block with
Unicode-scalar page metadata and no server-side paging state; they omit ASTs,
schema metadata, physical paths, and ordinary lowering diagnostics. CLI JSON
remains the structured diagnostic inspection surface.

Parsing runs in the MCP server process on blocking worker threads, with four
concurrent operations admitted by a semaphore. This is a work/concurrency
boundary, not process isolation: a native abort would still terminate the
server. The current design retains this architecture and hardens the shared
parser with bounded input and expansion, native regression tests, and
process-level checks that recoverable parse failures leave MCP usable.

## Layout ownership

Vertical spacing and filled inline flow are normalized before presentation.
Sections and blocks retain source-requested distance, explicit roff spacing
remains structured, list compactness stays on its owning list or item, and hard
breaks remain distinct from source wrapping. TUI, text, and CommonMark
renderers therefore adapt one layout model instead of reconstructing roff or
Markdown rules independently.

Native source distances and man macro bases remain private, bounded formatter
state. They retain basic-unit precision until converted to signed offsets from
the actual IR content parent. Definition ownership recovery rebases only moved
roots; it does not reinterpret those offsets as cumulative margins.
`mant-ir::geometry` owns the small source-neutral core for cell measurement,
signed origin composition, marker collision and gap rules. Its visibility walk
uses original IR inlines, not protocol styling; it adds no serialized fields.
Shared block layout/source access and root-only reparenting also belong to this
IR core. Producers choose ownership and source distances; the shared operation
translates only moved roots and leaves descendant coordinates and source spans
intact.
CLI text keeps gap events separate from literal
text until the complete flow is assembled; TUI uses the same boundary budget
while building logical rows. Empty containers cannot start a second budget.
The source producer gives each request one consumption point, rather than
deduplicating unrelated equal-sized requests in a renderer. Markdown producers
resolve their own blank-line rules, including thematic breaks.

## Verification boundary

Rust tests are authoritative for parsing, lowering, contracts, source
resolution, rendering, terminal interaction, and process behavior. Checked-in
real roff fixtures cover multiple distributions and cross-platform toolchains;
tests do not depend on manuals installed on the CI host.

The shipped `docs/manuals/mant.md` is executable documentation: tests parse it
through the supported Markdown pipeline, require its quick reference and
semantic entries, and reject lossy fallbacks. Contract fixtures are decoded
and regenerated by Rust, while real-document TUI tests verify that substantial
source text, anchors, and typed links survive terminal lowering.

Repository layout, local commands, fixture policy, and CI responsibilities are
documented in the [development guide](../development.md).

### Declared column fields

The owned AST transfers a column list's ordered declaration strings on its
`Bl` BLOCK only. Pointer/count pairs and aggregate allocation are checked
before the owned copy; ABI tests cover the new pointer and count offsets.

Lowering measures declaration content using the reading device and stores
display-cell widths, excluding inter-column spacing. `DeclaredColumns` is the
shared bounded consumer plan for terminal origins and source-order physical
rows. Decoration is applied after width measurement. Complex block identities
and signed origins keep the established faithful fallback, and the TUI adapts
the same facts to its viewport without changing link/search ownership.
