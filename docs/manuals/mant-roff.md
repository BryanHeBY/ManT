# mant-roff

## Name

mant-roff — native man, mdoc, tbl, eqn, and roff compatibility in ManT

## Description

ManT reads native manual pages through the vendored `libmandoc` `cvs-20261013T025419Z` parser, pinned to 2026-10-13 02:54:19 UTC, and lowers its validated owned syntax tree into [mant-ir(7)](mant-ir.md). The supported authoring languages are mandoc's [man(7)](https://mandoc.bsd.lv/man/man.7.html) and [mdoc(7)](https://mandoc.bsd.lv/man/mdoc.7.html), with the subset of roff requests, escapes, [tbl(7)](https://mandoc.bsd.lv/man/tbl.7.html), and [eqn(7)](https://mandoc.bsd.lv/man/eqn.7.html) that occur inside those manuals.

ManT is a semantic manual reader, not a general troff formatter. Device geometry, page headers and footers, traps, diversions, arbitrary postprocessor commands, and print-specific typography are outside its output model.

## Support Levels

This reference uses four distinct support levels:

| Level | Meaning |
| --- | --- |
| Semantic | ManT emits a dedicated IR node or typed property |
| Visible | libmandoc parses the construct and ManT retains its visible children, but source-specific semantics may be flattened |
| Presentation-only | Arguments are consumed and deliberately omitted because the IR has no device state |
| Rejected | Processing stops or the unsafe operation is denied |

A macro not listed as semantic may still be visible because libmandoc expands or validates it before lowering. That behavior is compatibility fallback, not a promise that every groff layout detail is reproduced.

## Input Boundary

Native discovery accepts ordinary, gzip, and zstd-compressed manual sources. Decompression and reads are bounded before bytes enter libmandoc. The original source path remains in the IR.

Input bytes use libmandoc's deterministic UTF-8/Latin-1 detection. A leading UTF-8 byte-order mark and recognized `coding: UTF-8`, `coding: latin-1`, `coding: iso-latin-1`, or `coding: ISO-8859-1` declarations select the corresponding supported path. A declaration naming another charset cannot make the parse more destructive: because the bundled converter cannot implement that charset, ManT retains automatic UTF-8/Latin-1 detection rather than replacing every high byte with `?`. This is a preservation fallback, not a promise to interpret arbitrary declared encodings such as ISO-8859-9.

Indexed redirect-only pages containing `.so target` may resolve only to another discovered page inside the same approved manual hierarchy. Standalone `--input` files reject `.so` redirects because no trusted hierarchy accompanies them. An embedded `.so` request is not followed; libmandoc reports the denied include while ManT preserves the surrounding page content.

A redirect-only page may begin with a UTF-8 BOM and contain blank lines,
empty requests or ordinary roff comments. One static `so` or `soquiet`
request is recognized after a default roff control mark and optional
horizontal whitespace. Line continuations and interpolated paths remain
with the parser.

libmandoc file inclusion is disabled. Requests that read, write, execute, pipe, or include arbitrary files remain denied or ignored by the upstream safe parser. ManT never invokes the host `man`, `groff`, `nroff`, or shell executable.

## Native-to-IR Semantic Mapping

Native macros are parser evidence, not frontend instructions. Lowering consumes
that evidence once and emits the same source-neutral facts used by Markdown:

| Native evidence | Shared IR result |
| --- | --- |
| `SH`/`SS`, `Sh`/`Ss` | Recursive `Section` nodes |
| `TP`/`TQ`/qualified `IP`, definition-form `It` | `DefinitionItem` content |
| Reliable option, command, variable, or value context | Optional `EntryFacts` on that content |
| `Tg` and resolvable `Sx` | Zero-width anchor or local section destination |
| `Xr`, `MR`, conservative structured manual reference | Typed `Manual` graph edge |
| `UR`/`UE`, `MT`/`ME`, `Lk`, `Mt` | External or email host-action target |

The rebuildable `SemanticIndex` later groups identified definitions into
logical entries while retaining authored forms and nested ownership. It does
not scan rendered prose to invent entries. Likewise, only typed manual targets
can expand a multi-document scope; link-looking text is not a graph edge. This
keeps native and Markdown queries aligned even though their producer syntax is
different. The complete shared model is defined by [mant-ir(7)](mant-ir.md).

An `Sx` destination uses the authored section phrase and validated native
heading targets, while its label is rendered through the active formatter
state. For example, `Sx printf 3` can reach `Sh Xr printf 3`, whose displayed
heading is `printf(3)`. Consequently `Sm off`
may display `NEXTSECTION` for `Sx NEXT SECTION`, and a preceding bare `\z` may
remove the first displayed glyph, without changing the typed destination.
Display text is never reverse-mapped into navigation identity.

Filled source lines and macro operands share the same spacing registers.
For example, `Sm off` joins ordinary `FIRST` and `SECOND` source words as
`FIRSTSECOND`; an already released separator before switching spacing off
still precedes the first word. Authored blanks, explicit `Ns` joins and `\c`
continuations retain their separate execution rules.

Each formatter word consumes the incoming separator state before the current
spacing mode selects the next word's state. Empty and font-only operands still
execute that transition. In particular, `Sm on` on an empty native buffer does
not create a separator that an earlier `Sm off` word suppressed. A real
zero-width cell such as `\&` remains distinct from an operand that writes no
cells, and an IR ownership change does not retire the native buffer.
Direct field flushes preserve the word register, while a real newline selects
NOSPACE even on an empty buffer. Moving between ordinary input and a temporary
function/name field does not create a second copy of this register.

Synopsis declarations execute their native pre, children and post in ordinary
flow, extended definition heads and transparent scopes alike. Entering `Nm`
preserves the existing input buffer until its real HEAD pre consumes it.
`Fn` and `Fo` use their temporary name field before arguments and flush their
generated suffix at the actual native boundary. One-line `D1`/`Dl` displays
have literal presentation without changing source fill mode: their post ends
the current row, then following closing punctuation executes with the next
word rather than being appended to the completed display.

A completed man `SY` BODY retires its finite HEAD field configuration after
its actual post. Subsequent prose uses the effective page field rather than
reconstructing the old command-name width. Nested active native or column
fields keep their own configuration until their scope ends; output drains do
not end those scopes.

Both native table dispatchers consume preceding parent input at the first
source table span. Later spans belong to that table's own column execution,
not to repeated invisible parent rows. Two authored tables retain separate
owners. Ordinary mdoc list HEAD/BODY phases share the same native geometry
operations as inline list execution: generated markers execute as words, their
presentation belongs to the list structure, and BODY placement cannot inherit
a retired marker's padding. Node returns restore geometry without restoring
consumed device rows, flags, fonts or continuation state.

The validated mdoc tree determines which blocks belong to an `It` description.
An offset display after `El` belongs to the enclosing section or list item, even
when it appears indented under the preceding label. Explanations and excerpts
use the same ownership as the full document.

An ordinary `Nm` inside an `It` description executes its HEAD and BODY in
the enclosing live field. Its BODY retains normal block handling; source-line
entry, field flush and native scope post keep their separate meanings when
output moves between paragraphs and literals. This preserves the selected
mandoc word boundaries and hard lines without frontend joins. Resolved BODY
origins also retain continuation indentation and authored leading spaces;
relative content layout does not replace the native source origin.
No-fill inside a name declaration preserves its styled paragraph and hard
rows; it does not turn the declaration into a code fence. Explicit literal
displays keep their own content kind. Completed native row state is retired
only after its actual source operation, independently of IR owner changes.

The same source-sibling entry rules apply inside admitted table-cell macro
recovery and bibliography bodies. Unsupported whole-table execution and an
independently valid recovered fragment remain separate compatibility cases;
rejected recovery keeps its native fallback rather than replaying macros.
An admitted fragment establishes a complete local ordinary-word session in
its actual dialect before entering a name field. Its `Nm` HEAD/BODY phases
share that live input, including pending glyphs and the field's resolved gap;
the final section boundary closes the native row before output is drained.
This does not expand the recovery language or its per-cell and session budgets.

The system-name macros `Bsx`, `Dx`, `Fx`, `Nx`, `Ox` and `Ux` execute their
native implicit word keep within the macro. Its nonbreaking spaces affect
which words survive field breaks. An outer `Bk` remains active across the
macro, and an unprotected sibling after the macro uses ordinary spacing.

## man Language

When `SH` or `SS` leaves a line live (for example, with `PD 0`), the
heading can finish the preceding body's buffered words. Reading output
keeps the body and heading as separate document elements. A word-end break
that closes the preceding row does not introduce an empty heading row;
actual empty rows and hard lines within the heading are preserved. If
mandoc rejects both pending body text and heading text, the authored section
destination and its following body are still available.

Empty rows followed by accepted text from the preceding body stay between
its words. The heading does not repeat them as spacing. If no later glyph
from the preceding body survives, its trailing empty rows remain, even when
the heading prints new text or covers a pending body glyph.
When only the body's live fixed spaces share a man subsection's first
accepted row, the heading carries those spaces on that row. A physical
blank row already ended by the formatter stays with the body. Font
overprints that resolve to fixed spaces preserve the same row and keep
the surviving spaces' styles and link ranges.
When the heading's first accepted pass closes that shared body row, its
printed source blanks join the body row with their original annotations.

A no-fill reading space from positive horizontal motion can occupy a row
of the preceding literal even when mandoc defers the advance until the
heading prints. The literal keeps that space and its hard lines. Completed
rows already represented there do not also become section spacing.

The following [man(7)](https://mandoc.bsd.lv/man/man.7.html) macros documented by mandoc have dedicated lowering behavior:

| Macros | ManT result |
| --- | --- |
| `TH` | Title, native manual section, date, source, and volume metadata |
| `SH`, `SS` | Top-level sections and child sections |
| `P`, `PP`, `LP` | Paragraph boundaries and retained vertical spacing |
| `HP` | Hanging paragraph first/continuation origins; width inherited by later tagged paragraphs |
| `RS`, `RE` | Nested indentation boundary |
| `IP`, `TP`, `TQ` | Adjacent bullet/dash runs, ordered-list or definition-list items, explicit multi-tag heads, hanging layout, and widths |
| `PD` | Paragraph, list-item, definition-item, and heading spacing |
| `B`, `SB` | Strong inline content |
| `I` | Emphasized inline content |
| `BI`, `BR`, `IB`, `IR`, `RB`, `RI` | Alternating inline font runs without inserted spaces |
| `EX`, `EE` | Preformatted no-fill region through libmandoc's fill state |
| `SY`, `YS` | Synopsis head plus body; inside `EX` the source lines remain one preformatted block |
| `UR`, `UE` | Inline external link; a label and its target both remain visible without splitting the surrounding sentence |
| `MT`, `ME` | Inline email link; a label and its address both remain visible without splitting the surrounding sentence |
| `MR` | Typed manual-page reference |

`UR` and `MT` execute their BODY through the ordinary man node driver. Their
block entry observes the active no-fill source line, so a preceding `\c`
continues into the label and a pending `\z` glyph can be overstruck there.
The macro itself does not force a new row. When the BODY has no syntax
children, the HEAD address is the visible, clickable link label; a BODY with
nonprinting children such as `\&` remains distinct from an absent BODY.
The terminal-style closing words execute even if the target decodes to empty,
so they settle pending formatter state before the following text. In no-fill
mode, a label's trailing `\p` breaks before those closing words; `\p\c`
continues the same row. A `PP`, `P`, or `LP` inside the label starts a new
paragraph, then returns its active final word to the enclosing link's closing
words. An empty target does not create a typed link. This follows the pinned CVS
`man_term.c::print_man_node()`/`post_UR()` execution order and
`man_html.c::man_UR_pre()` label choice.
The shared man/mdoc node entry executes `NODE_NOFILL | NODE_LINE` before
dispatching even a state-only request such as `ft`, `PD`, `ta`, `ll`, or `po`.
This closes the previous source row unless `\c` requested continuation; the
request itself does not force a row break.
The link annotation excludes a trailing physical line break: a label ended
by `fi` remains one no-fill row, followed immediately by the closing address
on the next row.

`PP`, `P`, and `LP` start a new paragraph but do not close the final BODY
word on return. Their leading distance follows the pinned CVS
`man_term.c::print_bvspace()` source-sibling rule: a first-child `RS` can
pass its predecessor to an inner paragraph, while a first child of another
BODY cannot; transparent requests such as `ft` and `PD` do not count as
predecessors. The same source rule supplies leading distance for `HP`, `IP`,
and `TP`. A `SY` declaration applies it unless its direct previous visible
sibling is another `SY`; an intervening `YS` starts a new spaced declaration.
Each automatic distance executes through the terminal's `skipvsp` state, so
a preceding negative `sp` can cancel rows requested by `PP`, `SY`, `HP`,
`IP`, or `TP`. Printable man BLOCK, HEAD, and BODY nodes still perform their
generic Roman font transitions at entry and exit even without a macro post
handler; these transitions update the previous-font register used by `\fP`.

`br` inside a flow becomes an immediate inline line break. The `\p` escape instead requests a break at the next breakable field boundary, either ordinary word space or an optional `\:` breakpoint; it crosses tight `Ns` joins and non-breaking spaces, and repeated requests before that boundary are idempotent. A following `\c` can continue the current formatter word but does not cancel that pending word-end break. This `\p\c` ordering follows the pinned mandoc CVS formatter; GNU troff can diagnose or project such non-portable combinations differently. `sp` becomes explicit vertical space. Filled source lines normally join with spaces; an indented input line and no-fill input preserve line boundaries. No-fill rows follow executed AST events; independent `sp` requests accumulate, while skipped conditions and uncalled macro definitions do not contribute rows. The completed-code-block reading exception below removes one qualifying initial row after execution; other rows retain their native meaning. A final unescaped `\c` suppresses the next implicit space or line break and joins the next input line directly. Word spacing and physical-line continuation remain independent: a generated or explicitly empty formatter word consumes the latter even when it adds no visible glyph.

Inside a definition field, `\p` remains an ordered native buffer cell until
`term_fill()` consumes its actual word separator. A preceding operand's marker
is not decoded again against the next TEXT's internal spaces. This keeps the
same line result when validation represents several words in one TEXT or as
separate operands, including diagnostic BODY text and suppressed separators.

When one word combines `\p` with drawing, horizontal motion, or overstrike,
ManT resolves the native writes before projecting the accepted text. Prose,
headings, link labels, definition labels, and table cells use that write
order. Reading output omits device-only strokes and retains authored word
boundaries between surviving glyphs.
Short relative rewinds can edit proven slots even without a word-end marker.
Entry rewinds can reuse the live field's proven slots across operands before
an actual native flush. The preceding glyph can remain provisional across
font controls, links, and a source continuation. A combining mark remains
readable when a subsequent advancing graph covers its earlier base. When
absolute motion can reach previously written cells whose positions cannot
be proved, the reading projection preserves the authored words.
Blank overstrikes can change the field even when their own operand has no
readable glyph. The next operand uses the result of those writes and any
removed trailing blanks. A positive device advance at a source continuation
keeps a word boundary when a later accepted glyph prints it. An internal
zero-width control can sit between a glyph and the backspace that covers
it. Prose and raw table cells publish the surviving glyphs from the
accepted pass. A tty link loses glyphs covered by a later write. A rejected
field can still retain its authored destination as an empty link.
A later edit can expose an earlier overstrike glyph while the relevant
native slots remain live. The replay uses a bounded suffix with a proved
write cursor, including across automatic word blanks. A surviving glyph
appears in the accepted order and keeps its original style and link, even
if it was pending under `\z`. Native copies of a bold glyph refer to one
author glyph. Successive writes keep each earlier glyph's position within
its original source word, including when it moves into a separate run.
A horizontal move that only changes the write cursor leaves buffered input
available for the next accepted pass. Coverage of a pending glyph or its
padding is settled within that pass, including when a new word rewrites
an invisible control or blank at a proved live slot.
A queued blank can cover it when a later device write on the same pass
makes the blank print. That gap can move or disappear with its native
slot while the field stays live. A
generated `Fl` dash follows the same device writes and can survive when
either bold copy remains. An empty overstrike can leave a pending retreat
active across words. Consecutive backspaces can cover earlier glyphs across
invisible fill controls within the same accepted pass. A surviving blank still
separates the next accepted word even when the current operand's entry blank
was trimmed. If
the suffix would split an active overstrike, it cannot authorize an edit
to the earlier owner. Raw table columns use native measurement before
executing the cell words. Inside an overstrike, measurement and execution
read the same raw operand spelling. For example, `\o'\&'` supplies an
ampersand. Outside the overstrike, source `\:` has zero width and can
consume the measurement path's pending `\z`.

Generated inset/diagnostic gaps keep the native nonbreaking cells for
execution, including overstrikes and field acceptance. Their surviving reading
projection uses ordinary spaces or resolved definition layout, as before;
it does not turn generated padding into authored nonbreaking text. Explicit
source nonbreaking spaces remain distinct. The accepted generated word and
the following word's actual spacing state determine their shared word seam.

An empty macro parameter is not automatically a physical blank line: ManT follows mandoc's macro-set-specific word behavior, preserving zero-width row glyphs such as `\&` separately from pure font state. A groff `\z` operand is an overstrike glyph with no advance: ManT consumes its complete control spelling and retains a final literal glyph when no later glyph can cover it. Executed `fi`/`nf` inside `SY` or a display switch the actual content mode; a filled run resumes ordinary source-word and indented-line handling. Explicit argument and enclosure wrapper boundaries remain observable even when their child text shares one macro call-site line number.

Man synopsis `SY` uses the actual first BODY node's fill mode when closing
its HEAD; a later `nf` does not retroactively separate an initially shared
row. The HEAD performs an unconditional field flush, including an empty
field, and retains its TAB reference. Changing the IR content owner does not
execute another physical newline or discard an already completed empty row.
The `fi`/`nf` line request consumes the preceding content before switching
fill mode, including when the old native buffer is empty but TAB state remains.

An empty native TEXT node follows the pinned CVS text visitor: man uses
`term_vspace()` for every visited empty TEXT, while mdoc does so only for a
`NODE_LINE` text node. Other empty mdoc TEXT nodes, including inline siblings
of `In`, execute as formatter words. A vertical-space visit consumes negative
`.sp` debt in filled and no-fill flow. A preceding `\c` takes the visitor's `term_newln()`
branch and remains active across successive empty TEXT nodes. Direct formatter
words remain distinct: `\&` clears the debt, and
`BR` operands call `term_word()` from their macro handler even when empty.
Whitespace-only formatter words also occupy a native row even if terminal
`term_fill()` prints no glyph; their IR row is retained when a paragraph ends.
In no-fill output, an accepted zero-width graph followed by ordinary trailing
spaces likewise completes a physical row. Receipt filtering may remove those
unprinted trailing spaces, but preserves the accepted row even when its
projected text becomes empty. The row is recorded once at its native close, independently
of whether a temporary output fragment previously contained visible spaces.
An empty TEXT's completed `term_vspace()` row stays distinct from a paragraph
terminator when filled output is split. It adds to a later `PP` distance and
survives `fi`/`nf`. A later whitespace-only formatter word can occupy one
additional physical row when the next request closes it; a direct empty `BR`
operand does not assert an empty TEXT row.
Successive empty mdoc formatter words can still write an automatic separator
cell on the second `term_word()` call. It occupies one native row when a later
source line or control request closes it; a single empty word or an `Ns` join
does not create that cell. When a later glyph prints deferred separators,
each separator remains in the native word's acceptance range.
Once a completed row and its invisible cell have moved to block spacing, that
cell is not projected again by the paragraph's empty-word fallback.
Native `term_newln()` and `term_flushln()` can close a physical row without
consuming `TERMP_NONEWLINE`. Accordingly, `\c` survives source empty TEXT,
line requests, and IR paragraph/literal drains until a formatter word executes.
An explicit `.sp` first closes an occupied native row and then asserts its
requested vertical rows. With an empty field, the conditional close emits
nothing: it does not add another blank row. A bare `\z` remains armed there;
a buffered `\zX` is occupied content and is settled by the close.
In mdoc definition items, generated `-diag` and `-inset` padding is a formatter
word but does not count as visible BODY content. The pending HEAD row settles
when the current BODY node executes an actual glyph; zero-width cells, empty
operands, and font-only nodes leave it pending. This follows
`mdoc_term.c::termp_it_pre()` and the shared `term_word()` execution order.
If a definition HEAD ends with a completed `\z` glyph, the first generated
inset/diagnostic fixed space retains that glyph in the term and uses its
position; the BODY receives only the remaining separator cells. This follows
`term.c::encode1()` when `TERMP_BACKBEFORE` meets an escaped space.
Draining the HEAD's IR term does not reset the native word separator or its
current row. If the generated separator has no cell left, an empty BODY word
can still consume the no-space setting before the following visible word.
An occupied native HEAD row is distinct from a HEAD row actually represented
by an IR term. A whitespace term in an inset or diagnostic list, including
`\~` and `\0`, represents its row; `\&` alone does not. In detached tag and
hang heads, `term_fill()` discards a field made only of ordinary breakable
spaces; fixed blanks remain cells. Only a represented, still open HEAD row can
consume an invisible BODY row on an explicit break. In no-fill, an empty or
font-only BODY word also cannot reproject the HEAD's cell; a new `\&` cell can
occupy its own BODY row. An explicit final HEAD `br` or `sp` closes the row
once; additional vertical rows stay in the term or transfer to the description
when no visible term can represent them. A later BODY `br` or `sp` owns its new
row independently. Empty formatter words can write an automatic separator
cell after a preceding hard break even while the last visible character is
that break. A bare pending `\p` and the next `br`/`sp` request close the same
occupied row once. A man `IP` with an executed empty tag word similarly keeps
its terminal row in the description while remaining a semantic headless
continuation of the preceding labelled item. A hang field's BODY gap is
decided from the last provable device
row: earlier field padding alone cannot settle it, and breakable spaces or
zero-width breakpoints may wrap within the final field. When its final column
cannot be proved, the projection retains the word separator.
In TAG and HANG HEADs, `\p` remains buffered until a later formatter word or
field flush. Blank/control-only words cannot themselves establish a hard row;
if an ordinary separator follows `\p` before any native graph,
`term_fill()` discards the unprinted buffer while its anchors and typed targets
remain available to queries. A literal tab is a native graph, so it does not
qualify as that separator. TAG may leave NOBREAK before HEAD returns, but the
same buffered-word rule still applies to its remaining HEAD text.
The native field graph includes a completed `\zX` cell before its delayed IR
glyph appears; a bare `\z` supplies no graph. Each `term_flushln()` commits
only its accepted prefix, so a later field discarded by `term_fill()` cannot
remove already printed text, including styled text or a link label. A semantic
wrapper may span that boundary: its accepted and pending slices stay separate
during field execution, then return as one semantic link in the IR.
HANG retains source words after an overrun margin flush when only device
width would reject them; this is the frozen content-preserving difference
from CVS terminal output. An explicit `\p` in the current field still uses the
ordered CVS acceptance rule. Actual field targets continue to control Tab
origin and row geometry when the responsive reading scan preserves words.
The content-preserving principle generalizes beyond that HANG case: whenever
only device width would reject buffered words, the lowering keeps the source
text in the IR instead of dropping it. Three families that once leaked around
this rule — enclosure closers from `.Op`-style macros crossing a wipe, a
`.mc` suffix after a TAG overrun, and marker-only word fragments — now retire
through the shared execution receipts and no longer retain content; the HANG
overrun retention above remains the only frozen deviation of this class.
HANG source-line flushes retain `trailspace` until the
next formatter word; an intervening `br` clears it with BRIND instead of
printing an extra separator. Definition HEAD ownership follows actual
physical-line execution: closing a formatting scope alone does not prove
that its row ended. A subsequent invisible BODY row belongs to a new row
only after the shared formatter has closed the HEAD's row.
An inset item with no HEAD child generates no separator word at all, so that
case does not consume formatter word state.
Definition HEAD/BODY placement uses the executed physical row after generated
inset/diagnostic words and zero-row controls have run. An ordinary block such
as `Bq` is not evidence that the HEAD row closed; neither native
`NODE_BROKEN` nor a future BODY `.nf` decides its physical line. A `\c`
continuation can keep the row active across a scope close.
The `It` BODY wrapper enters through its own `NODE_LINE`/`NODE_NOFILL`
event before the inset/diagnostic pre-handler generates its separator word.
This execution point decides the row handoff using the current continuation
register; later BODY requests cannot retroactively change that decision.
The first literal BODY block may share the HEAD line only when that execution
still leaves the line open. `sp 0`, `ce 0`, and `rj 0` call `term_newln()` but
can leave a HANG row open, whereas an inset BODY's generated spacing word
consumes `\c` before the next no-fill source line.

Definition row origins are resolved when the native field actually flushes.
`mdoc_term.c::print_mdoc_node()` processes a no-fill source-line event before
saving a node's offset and margin; roff requests return before the normal
geometry restore, while non-text mdoc nodes restore their entry offset after
children and post. A later source-line event can therefore print a buffered
word at the request's changed offset, while an outer scope return can restore
the original offset before the final word prints. Previously submitted rows
retain their origin. The resulting owner-local `inlineLayout.rowHints` crosses
JSON and is consumed by text, explain, Markdown, TUI, and visual selection
copying. Each hint contains a zero-based logical `row`, signed
`indentColumns`, and optional first-visual displacement and alignment;
`LineBreak` itself is a pure hard break. Paragraph and literal
blocks, document and section headings, and each DefinitionTerm carry their
own optional layout beside their single original inline body. Definition terms
serialize as `{content, inlineLayout?}` objects, not nested inline arrays.
These layout cells never enter original-text or link scalar coordinates.
These hints cover the selected list-field and roff-request offsets with their
source-line flush and node-restoration lifetimes. Other device geometry keeps
the existing responsive projection: for example, the additional four-column
SYNOPSIS `Fo` BODY margin from `termp_fo_pre()` is not a portable row-origin
promise. Explicit hard lines, body order, and executed boundaries remain required
reading content across these layouts.

Row counting passes through style and link wrappers and counts actual newlines
inside Text, Code and readable equations as well as LineBreak nodes. Anchors
do not advance it. A correction applies independently to one logical row's
first visual origin and its soft-wrap continuation origin, after signed parent
and hanging geometry are composed. For parent 0, block indent 2, hanging
displacement 4 and correction +1, these origins are 3 and 7. The next hard row
uses its own correction, never a previous row's temporary offset. Final padding
is bounded only at the visible leaf. Optional `firstLineIndentColumns` further
corrects only the first visual line, preserving the ordinary continuation
origin. Optional `alignment` is `left`, `center` or `right` within the reader's
available content area. These source-neutral preferences have no roff register,
request count, device width or second copy of the body.

An empty or anchor-only owner has an initial row position without requesting
blank output. `A\n` leaves row 1 open; `A\n\n` closes row 1 as an empty row and
leaves row 2 open. A hint at an empty or open trailing position adds no glyph,
completed row or clickable region. An independent literal settles its authored
trailing rows at its container end; an adjoining table cell can instead occupy
an open tail. Completed empty rows and VerticalSpace remain independently
consumed output and cannot be reused as that tail.

The producer records a proven generated first-row position as a row-0 hint
instead of inserting Text spaces when no preceding hard break exists. Only
padding with native generation evidence moves: authored whitespace, NBSP,
fixed blanks and word separators remain in the body. Final name bindings,
link occurrences, excerpt/explain locations and artifact maps are rebuilt from
that body. Their numeric offsets can change while selecting the same accepted
glyphs; old Text spaces without generation evidence are not guessed away.
Ordinary Markdown paragraphs, headings and definition terms omit these reading
origins. Author whitespace, NBSP, accepted hard rows and typed link labels remain
under the existing Markdown projection rules. A multiline label keeps one Link
wrapper; layout hints do not split it into extra occurrences.
Row-edge ASCII author spaces and tabs use character entities that decode to
the same characters, preserving them independently from any reading hint.
Fenced preformatted payload and flattened table output retain positive row
corrections as ASCII spaces before occupied rows. Negative corrections produce
no spaces; empty completed rows and open tails do not gain hint-only content.
These generated spaces remain literal payload on Markdown readback, so exported
scalar positions can differ from original text. Artifact and search coordinates
refer to actual exported bytes, including that padding; generated spaces have
no public reverse map to author scalars. Original body, names, links and owner
identity remain unchanged.

Hint displacements have the closed signed range -65535 through 65535. Strict
owner decoding rejects unordered, duplicate or out-of-range row addresses and
more than 4096 hints per owner, including invalid explicit zero hints.
Canonical output omits all-default hints and empty owner layouts. Roff
production additionally retains at most 65536 non-default hints in a document;
excess optional layout is omitted with `layout.row-hint-budget` and diagnostic
impact `none`. Accepted body text and content completeness remain intact.
The document total is a producer budget, not a whole-document JSON input cap.

Field consumption follows `term_fill()`'s accepted native-cell prefix. A `\p` after
an ordinary breakable blank can start the next pass before any graph, causing
that pass and its later suffix to be rejected; `X\p Y` and `X \p Y` therefore
have different accepted text. Styling and link wrappers do not commit a
rejected suffix or erase the accepted prefix. A TAG margin flush from `.mc`
leaves its next-word separator pending; closing HEAD before that word does not
print another row. The `.mc` flush also runs the ordinary native field
acceptance step before it starts the next field, so a `\p`-rejected suffix
cannot be revived by its output wrapper. Later `br`, `sp`, and aligned-line
requests drain that new field through the same acceptance step before they
change row ownership.

In ordinary prose, `.mc` only flushes when the native input buffer contains
cells. An empty request leaves the word-spacing register unchanged; an
occupied flush restores the native trailing-space distance rather than
inserting a fixed extra separator. Subsequent `Ns` and `Sm` operations still
control the automatic word boundary. Resolved tagged-field alignment retains
its separate layout contract.

The field buffer records native writes while each source or generated word
executes, including `\&` cells and glyphs still waiting for `\z` resolution.
An explicit flush result distinguishes an accepted field, a rejected first
pass, and an accepted prefix followed by rejection. Rejection applies only
to that field's remaining output owners; a real flush ends its identity, so
it cannot erase a later BODY paragraph. Semantic styles, hidden destinations
and HEAD/BODY ownership splits do not replace these native content facts.
The reading contract uses UTF-8 glyph execution: escaped fixed spaces and
Unicode zero-width characters pass through `encode1()`, while a KEEP word
separator and `\&` use internal buffered cells. The ASCII profile can differ
when `\z` interacts with such characters. Pending fields are scanned
incrementally rather than replaying their complete history at each word.
Every accepted or rejected real flush retires its native cells and output
owners together. Its captured device result is handed forward once; it is
not recomputed using the position that the same flush just advanced.
An IR drain alone neither retires that buffer nor clears its row registers.

Literal Tab cells use the current `.ta` stops, including relative stops and
periodic `T` definitions. Configuration survives output-owner changes.
A filled `.ta` changes stops without flushing its existing buffer: pending
scan widths are invalidated, while fields already retired stay committed.
Automatic width-pass boundaries are projected at the real flush, using its
current configuration. Authored hard breaks keep their word ownership;
they cannot be reinterpreted as a split at a later scalar. HEAD/BODY joins
use the final physical column from that same device receipt, not a second
scan against an earlier width or the historical sum of projected text.
Filled source-line entries insert the native Tab reference once per executed
node; source coordinates identify provenance rather than event identity.
Field bounds, Tab origin, and the half-EN overrun tolerance remain in basic
units until the device decision. Deferred blank segments round individually
when a glyph prints, following the character device's advance rule.
mdoc section BODY entries, `D1`/`Dl` BLOCK entries and column-list completion
install the default five-column stops; man `DT` performs its own reset.
A literal `Bd` BODY installs eight-column stops, while an unfilled `Bd`
preserves the current configuration. Display completion does not restore a
previous stop set. Pending input is flushed before such a reset.
Display and transparent-container entry do not execute a future child's
formatter word: negative vertical-space debt survives until the actual word
or vertical-space request consumes it.
Fill-mode requests consume accepted or rejected pending content before
changing field flags, so a cached zero-advance glyph cannot reappear after
the rejected field ends.
A no-fill BODY source-line close also supersedes any earlier HEAD-column
or next-word spacing decision. Only an executed source continuation can
keep its first literal row beside the HEAD.
When a display entry closes an occupied definition row, its first word
starts on the next row. `Bd -compact` suppresses the extra blank row but
does not keep the display beside the HEAD.
Lists nested in a definition HEAD execute the same `Bl`/`It` phases for
column, run-in, measured-label and generated-marker styles. Their HEAD/BODY
words share the active field and font state. Native item post clears its
flags before the next item; returning to the outer HEAD restores local
geometry, without restoring flags that the item already cleared.
Each column BODY reinstalls its own pad/break flags, so nesting it in a
definition does not split its first heading from the remaining headings.
Ordinary item BODY completion executes its native line post before a later
`Pp`; draining the item's IR is not another physical line or vertical space.

Sibling HEADs and nested displays record row origins against their own content
owner. A display's block offset and an inline row hint must not count the same
indentation twice. Source scope restoration retains this owner coordinate base
separately from the live device row, and negative relative origins remain signed.
The original item HEAD pre applies its own list offset; a temporary collector
that still belongs to a shared HEAD/BODY row keeps that inline coordinate base.
Column source and reading origins restore together on source scope return.
Filled, ragged and literal displays execute their original BODY pre/post through
the same driver, before the resulting content owner drains.

An empty conditional `term_newln()` does not flush input or consume `.ti`.
Invisible native cells and an occupied device row still participate in that
decision. Unconditional field flushes keep their separate native behavior.
Completed literal rows retain the source location of their original content.

An empty mdoc operand such as `.No ""` has no `NODE_LINE` and still executes
an ordinary formatter word; its presence in HEAD does not by itself close
that row. An empty source TEXT with `NODE_LINE` executes vertical space.
Pending `\p` markers consume actual word separators, so the corresponding
hard break can belong to BODY when the shared HEAD field is finally flushed.

Display offsets use terminal-column unit conversion. Unsupported or excessive
offsets use the default indentation; cumulative indentation is capped at 4096
columns with a `manual.indentation-limit` warning rather than integer overflow.

The `IP` and `TP` macros are source-ambiguous: a leading mark can introduce a
list, an enumerated paragraph, or a glossary-style definition. Following the
pinned man HTML renderer, adjacent `IP` blocks form a list when the first raw
head tokens match `*`, `\-`, or the named bullet escapes `\(bu` and `\[bu]`.
The dash form retains a dash marker; star and named bullets retain bullet
markers but remain separate runs when their raw token classes differ. A lone
`IP`, a mixed pair, and `TP`/`TQ` keep their authored definition tags, even
when the tag draws as a bullet. Styled marks do not qualify for this adjacency
rule. For ambiguous single ASCII punctuation or `o` tags in `IP`, `TP`, or
`TQ`, an unstyled tag remains presentation with no semantic entry. Explicit
bold or code marking supplies a literal Term for an `IP` punctuation key; an
explicitly styled single dash in `TP`/`TQ` retains its operand identity. A
single-mark `TQ` keeps its own body even when the preceding `TP` body is
empty. A punctuated integer such as `1.`, `1)`, or `(1)` is sufficient evidence
for an ordered item, including a one-item footnote list. Bracketed numeric tags
as `[0]` remain exact definition labels: in man pages they commonly name array
slots or structure fields, and the current ordered-list IR has no field for
their non-decimal marker spelling. Retained punctuated numeric labels are
presentation only, not aliasless semantic entries; a nonnumeric label remains
eligible for its ordinary term grammar. Adjacent, same-style,
consecutively increasing marks join one list; a gap or style change begins a
new list at the explicit number. A bare integer is treated as ordered only
when the executed first `IP` operand is the complete result of a native
pre-increment operation, including via a forwarded macro argument. The
call's source coordinates cannot establish that relationship.
This preserves real option value domains such as `0`/`1` as definitions while
keeping numbered instructions and references out of the semantic-entry index.
An immediately following `RS` region remains content of the current item, as
required for generated references and hierarchically indented lists.

`RS` uses its authored finite literal distance, or the prevailing tag width when omitted; a new relative-indent scope starts with a seven-cell tag width and `RE` restores the outer scope. Distances accumulate in source basic units before conversion to terminal cells, preserving fractional offsets. `TP`/`IP` widths determine both label fitting and the actual description origin. Ordinary man paragraphs (`PP`, `P`, `LP`) restore the default seven-cell tag width; `HP` is not that reset boundary. Unsupported measurements and excessive cumulative offsets produce `manual.indentation-limit` rather than wrapping arithmetic. This layout policy does not change semantic parentage: visual indentation alone never turns a top-level command into its parameter.

mdoc definition styles retain distinct layout: `-tag` fits against its width, `-hang` permits run-in heads, `-inset` and `-diag` use one and two separating cells respectively without a fixed body indent, and `-ohang` places the body below the head. The inset and diagnostic cells execute in the same formatter stream as the head and body rather than forcing a head flush; a pending `\z` glyph can therefore consume or be consumed by those generated cells. Tag, hang, and overhang heads retain their native formatter boundary even when tag/hang presentation remains on one visual row. List `-offset` moves the complete list, not each descendant. Explicit widths use mdoc's two-cell buffer; native normalization supplies default bullet and enum widths. A width or offset without a recognized numeric unit is measured as printable text. `Bd` without an offset and `-offset left` do not add indentation; `indent` and `indent-two` resolve to six and twelve cells, and `D1`/`Dl` use six. Recovered numbered lists preserve their original body column rather than replacing it with a generic list indent.

When indented continuation blocks are reattached to a preceding definition, explicit vertical spacing does not by itself end ownership. A consecutive run of spacing belongs to that continuation only if the next content block remains more deeply indented. Same-level or outer content, other layout-less boundaries, and the end of a container stop collection; trailing spacing is left outside. This retains successive `RS` regions, nested definitions, and trailing examples in node excerpts without deleting blank lines or absorbing the next option or section. Hanging-definition recovery uses the same continuation boundary. Restoring content ownership does not declare those children to be an exhaustive value domain.

For an inline definition, only the initial paragraph is attached to the label's line. Subsequent paragraphs, code and nested blocks retain the same structural origin as a non-inline description, independently of label width. Explicit leading vertical space is kept between the term and description rather than trimmed away to force an inline presentation.

For multi-tag `TP`/`TQ` heads, only the final open label line participates in run-in width fitting. Earlier completed labels cannot force a short final label onto a separate body line. Explicit hard breaks close a label line; zero-width targets do not reopen it or create another line.

Man `TP`, `TQ`, and `IP` execute their HEAD's no-break field flush before
entering BODY. Its actual device row receipt determines whether a later
request can still close that HEAD row; rendered label presence alone cannot
decide this. BODY pre selects both no-space and no-newline, so an initially
empty visited TEXT executes `term_newln()` without asserting vertical space.
A bare `\z` writes no cell: it survives a close with neither buffered cells
nor an occupied device row, but is cleared when the real HEAD row is flushed.
BODY post and paragraph pre retain these execution rules even after the
HEAD's IR owner has been drained. Device-width fitting still permits the
existing responsive label layout; it does not create an authored hard break.

A definition BODY records its first accepted glyph and subsequent boundaries
in execution order. A link handler can print its description, then settle a
break while executing its generated colon and target. Rejection of those
later words cannot hide an already accepted description or move its first
glyph below the HEAD. Link and style packaging do not change these events.

Completed empty rows have one output owner. The formatter records each real
field-pass or vertical-space endline independently of visible characters;
zero-width NBRZW cells can complete an empty row. Draining a HEAD hands those
completed rows to the description layout without replaying the native cell.
An output owner change neither closes a still-open physical row nor retracts
a previously accepted prefix. Ordinary paragraph and literal destinations
consume the same accepted cell intervals; their different IR representations
preserve the same authored row events.

Paragraph distance is resolved at its source boundary. A first paragraph inside `RS` checks predecessors through enclosing relative scopes, including an ordered-item continuation; `RS` without a paragraph request adds no default gap. Independent positive requests add: `.sp 1` followed by `.sp 2` produces three blank rows, while `.sp 0` still breaks flow without adding a row. A negative `.sp` accumulates bounded skip-space debt that cancels later vertical rows until a formatter word resets it, matching mandoc's terminal request state. Renderers do not erase a following `PP` distance just because explicit spacing precedes it. A boundary exceeding 4096 rows is bounded with `manual.vertical-spacing-limit`; literal blank lines remain separate content. Text, node and explain output preserve hard lines and these gaps without imposing a soft-wrap width; the TUI reflows its immutable logical lines for the current viewport.

Document and section text facades consume the same source gaps, including spacing before subsections and explicit spacing at the end of a node. The page title has a separate one-line presentation separator. Preformatted content retains trailing, internal and entirely blank rows; an explicit empty text row is content, unlike an anchor-only block. The initial-row exception below applies only to a complete roff code owner. Executed spacing requests remain bounded layout events rather than being converted into unbounded literal rows.

`OP` retains its optional-argument brackets, bold option name, and emphasized metavariable both inside and outside a `SY` synopsis. Its formatter executes the first two operands, including empty ones. Excess operands are diagnosed without affecting the brackets or later text. `AT`, `DT`, `SM`, `UC`, and other libmandoc-recognized man macros retain printable children where available but do not currently have a dedicated ManT semantic variant. For example, `SM` does not preserve point size.

## Code-block Initial Rows

After source execution and complete `Preformatted` owner assembly, ManT omits
exactly one empty initial logical row when later nonblank body exists. This
reduces the common empty strip above shell examples in `sh(1p)` and `awk(1p)`.
It is an explicit ManT reading policy: pinned mandoc retains that executed row,
and groff behavior depends on the source's spacing context.

The rule removes only the first newline scalar, never indentation or a row
containing author spaces, Tab or NBSP. Zero or two-plus initial empty rows,
wholly blank blocks, internal and trailing empty rows remain intact. The first
literal BODY fragment of a shared definition relation is protected: its initial
break can separate HEAD from BODY rather than represent an independent empty
code row. Positive spacing before that BODY prevents sharing and restores the
ordinary independent-code-block rule. Separate displays are normalized
individually, never once per formatter drain.

Normalization precedes semantic identification and public positions. Remaining
row hints follow their original body rows; styles, navigation identities and
source spans remain attached to the same source content. JSON, text, TUI,
copying, search and Markdown export consume that one normalized IR. External
block spacing and code surfaces are unchanged. Markdown-authored code blocks
keep their exact leading rows, and Markdown reimport does not trim them.

## mdoc Structure

Option aliases come from invocation names separated by explicit alias punctuation, not arbitrary later dash-prefixed argument tokens. Emphasized argument spans retain their spelling in forms but cannot introduce another alias. This applies to historical slash notation as well: `Fl n Ns / Ns Ar -NUM` retains the form `-n/-NUM`, but only `-n` is addressable; `Fl n Ns / Ns Fl -number` exposes both `-n` and `--number`. Slashes inside argument spans or paths are not alias separators.

Styled command aliases are likewise grouped before separating each command name from its arguments. A single environment assignment retains its complete value, including commas and pipes, but only its variable name becomes a selector. Mixed assignments with unprovable name/value boundaries remain unclassified rather than introducing guessed aliases. Variable subscripts must be completely closed, with no trailing text or repeated brackets.

Declaration grouping preserves bracket nesting and parameter styling across inline wrappers. Commas and pipes inside `[a|b]`, `{+|-}`, or a styled parameter do not create names. A subsequent explicit declaration can resume at a literal separator, such as `-L` followed by an emphasized `dir,--FAKE` and literal `, --library`; only `-L` and `--library` are names. Unclosed or excessively nested syntax is kept as a complete form without guessing additional declarations. Literal shell commands such as `[` remain valid names.

Layout-inferred paragraph heads must pass a complete declaration check before an indented following block becomes their description. Finding one valid comma-separated word inside prose is insufficient: an environment declaration group is accepted or rejected as a whole. Option heads may contain bounded argument syntax and styled placeholders, but ordinary explanatory suffixes do not establish a new owner. Explicit `TP`/`IP`/definition `It` labels keep their authored boundary even when the label remains an unclassified Term.

An mdoc definition headed by `Fl` or `Ev` retains that option or environment-variable evidence independently of its section heading. This includes punctuation flags such as `-@`, `-%`, and `-,`, and an environment name followed by an `Ar` placeholder. `Ic` and `Cm` preserve literal naming evidence but do not alone prove that a definition is a command; a named Term is valid when context is inconclusive. Unsupported name syntax does not erase a proved native role. The same macros in ordinary body text remain inline mentions, not new definitions.

An existing mdoc definition head can bind the executed error code in
`Bq Er EINVAL`, the symbol in `Dv BIOCGBLEN Fa "u_int *"`, and the
identifier in a supported `Va`, `Fn`, or `Fo` declaration. The complete
form retains brackets, types, and arguments. Independently separated
subjects bind to their own ranges in source order, including mixed
`Va`, `Dv`, `Er`, and simple `Fa` field subjects in one definition.
A separately delimited `Fa` after a constant starts an argument tail even
when the preceding `Dv` spelling cannot bind a name. Complete native
enclosures, including paired custom `Eo` and `Ec` delimiters, can enclose
that argument. The tail stays readable without supplying selectors. A
tail started within an enclosure ends at its closing boundary. An attached
`Fa` annotation leaves later independent declarations eligible. Simple
`Va` declarations use the variable category. Function signatures, errors, constants, and standalone
types or argument labels use term entries. Arrays, C function-pointer
declarators, and ambiguous multiple-variable forms retain their complete
forms with no guessed identifier.

In a numbered `Er` definition, the surviving error symbol is the name.
The number and an independently styled description remain in the complete
form. A `Dv` definition similarly binds its subject while retaining attached
type and argument operands. Additional names require independent declaration
evidence such as complete comma-delimited symbols. A native invocation can
reopen after punctuation. Its continuation inside a complete parenthetical
note remains part of the original form, alongside command aliases, type text
or styled permission shorthand. A separately invoked declaration inside the
note does not prove another name. Name boundaries follow the accepted visible
text even when several native operands or styles contribute to a single word.

A combined definition can bind independent native declaration groups to the
same owner. A delimiter must be an accepted separator between groups. Commas
inside a function signature, a literal value or label, or a name glued to
adjacent text do not establish a new group.
Each group uses the same declaration grammar and section context as a
standalone label. This preserves a value in an address-family list or a
compound command in COMMANDS alongside other names. A pipe inside a command
invocation keeps its operand meaning. Parallel aliases require an explicit
separator and a separately proved name.
Native punctuation can end a macro's inline scope while leaving its argument
in the same invocation. Option choices such as `-M mask | time` remain in the
visible form. Only `-M` supplies a direct name and uses the name budget.
A separate `Sy` word after a `Cm` or `Ic` command remains in the complete
form. `Cm run Sy FILE` binds `run` as the name and still permits an exact
`run FILE` form lookup. The command name can include multiple executed
command words. A glued suffix does not prove a shorter name.
In a definition head, separately executed `Nm` and `Cm` or `Ic` words can
prove a compound command such as `zfs mount` before optional arguments.
Different signatures keep their own bindings and descriptions.
Assignment syntax can span native style boundaries and accept spaces around
`=`. Values such as `mode = red | blue` remain in the complete form under
`mode`. A `Dv`, `Ev`, `Er`, `Va` or `Fl` invocation reopened at a separator
still belongs to the same value. Command argument alternatives can continue
across commas and pipes and across the parser's reopened macro scopes.
A separate definition of the same spelling keeps its own queryable
identity and description.

Environment and variable definitions keep their names before one complete
trailing parenthetical note, including styled descriptions. The enclosing
marks and note remain in the form. A custom enclosure only separates a name
when its executed opening glyph supplies a visible word boundary.
Nested annotations retain each native body and its paired visible marks.
In an `Ev` declaration, the executed operand determines the name boundary,
including literal parentheses in a name such as `BASH_FUNC_home()`. An
assignment retains its value and any internal comma or pipe in the form.
A separate executed declaration can introduce another name after that value.
An independently emphasized description or link label can follow a complete
name across a visible word boundary. The description and the link's accepted
address retain their own punctuation, including when the whole reference
appears inside a proved annotation. A display join leaves the complete form
available for inspection without publishing a name made from attached text.
When the join cannot prove a declaration over the complete range, direct
queries match only names with their own source evidence. A standalone `No or`
between two independently executed `Ev` operands can bind both names to the
same definition. Text inside an annotation or assignment does not prove an
alternative.

Inside an environment declaration, a separate, valid literal name can precede
an `Ev` name at a top-level comma or pipe. An unfinished later group keeps its
text visible and prevents a complete-form match. Earlier proved names keep
their bindings. A table inside a declaration annotation stays inside that
annotation, so a styled name only inside the annotation cannot be promoted by
splitting at a cell boundary.

An outer enclosure can also wrap the declaration itself. In that position,
the declaration still uses its executed macro operands on either side of a
table. Table cells contribute readable content independently of the name
bindings. A top-level `No or` can separate two independently executed `Ev`
names across an intervening display or annotation.

In an executed man `TP` or `TQ` head, `OP` can bind a complete flag from its
first operand independently of the section heading. The second operand
remains an argument across font changes. Each `TQ` term retains its own name
and argument evidence after the terms are combined under one owner.

Complete named heads can retain bounded trailing parenthesized annotations or angle-bracket placeholders without adding those suffixes to names: `AUTO_CD (-J) <D>`, `NAME <TLS backend>`, and `update (-u)` preserve their full forms. Nested parenthesized defaults and literal key bindings such as `C-[` remain intact. A single assignment binds its left-hand name, not its value; assignment spelling alone does not prove an Option or ConfigurationKey role (`if=FILE` can remain a named Term). Configuration contexts support exact dotted keys. Templates such as `[url-protocol]_PROXY`, malformed groups and prose suffixes are not expanded into guessed names, and neither case variants nor annotations create alias relationships.

Complete command, configuration-key and variable heads can use the same paragraph-plus-indented-description shape as options. Command/variable recovery requires a complete head in a matching context; an inferred command paragraph additionally needs explicit invocation syntax or a typed manual reference whose visible label names the command. Bold prose alone does not establish a command owner. Explicit definition labels can still name a bare command. Variable recovery requires literal styling; configuration/variable contexts also accept complete unstyled dotted keys. A mixed-case assignment label such as `WorkingDirectory=` can establish a configuration head under a topical section, including when styled in italics. Spacing-only runs between a validated head and its deeper body are preserved, not treated as new owners. Recovery stops at outer content, another same-level head, a table boundary or the end of the container. A complete local dash declaration takes precedence over inherited value/configuration hints without changing its place in the document tree.

Adjacent literal native runs may form one multiword command name, such as `Nm zfs Cm get`; the first argument ends that name. Native literal heads with explicit option-group syntax can establish a command under a topical heading; other ambiguous `Ic`/`Cm` heads remain named Terms. Parameter alternations and later argument fragments never create extra names, and multiple names do not imply aliases.
Command-name evidence respects both authored parentheses or brackets and executed enclosure macros. Balanced brackets inside a single parameter, such as `Ar path[index]` or `Ar [source target\&]`, stay with that parameter and preserve the surrounding command's name. This also applies when the parser stores the parameter in several text nodes. At the outer level, a native pipe that joins two program invocations keeps their complete form without registering either side as an independent command name. A comma may still introduce an independent alias. The bare pipe and the native Roman-font spelling have the same meaning.

Authored punctuation can open before a native enclosure and close inside
it, or remain open when several nested enclosures end. A comma on the
outer level still separates independent declarations. For an explicit
`Fl` assignment, the complete form requires a proved right-hand side.
For example, `Fl a Ns Li \&= Ns Op Ar x` binds `-a` and publishes
`-a=[x]`. Compound parameters retain separators between typed arguments
and literal alternatives, including combinations like `--waitip=[4 | 6]`
and `-maproot=user:[group1:group2:...]`. A `Pa` directly in a value can
complete the assignment, including paths like `/` or `../`. Internal
dots can join adjacent fragments of a value, as in `Li example Ns Li .com`.
A detached bracketed or parenthesized suffix can extend the exact form
when its entire content has argument evidence. An argument or pathname
inside an explanation still leaves that explanation outside the exact form.

A complete option group can expose up to 256 explicitly spelled names, including
`-c --stdout --to-stdout`, `-a or --ascii`, and an authored numeric enumeration
such as `(-0, -1, -9)`. Repeated spellings retain their original occurrences;
multiple names do not imply aliases. A pattern such as `-#` never expands into
invented digit options. Exhausted or uncertain groups keep their readable form
without inventing selector names.
When a complete native `Fl` receipt proves that this limit omitted declared
selectors, `manual.semantic-entry.name-limit` records semantic coverage loss:
`semanticsComplete` is false, while the retained original form and description
keep `contentComplete` true. Unsupported weak prose or opaque parameter syntax
alone does not establish that known loss.

Recognition follows quote, bracket and parameter state across styles and links.
A negative-number argument, a following uppercase metavariable such as `-NUM`,
a quoted value, bracketed value or unstyled parameter cannot promote its internal `--word` fragments into names. A separately executed `Fl NUM` retains its
explicit `-NUM` spelling: both its generated dash and child word must have
matching accepted-byte evidence. A leading `Fl n` alone cannot authorize later
`No -NUM` or `Ar -NUM` as another declaration. A local italic font escape
inside that actual `Fl` does not change its proved option identity. Effective combined
bold and italic styling remains eligible at a literal name; pure italic
parameters do not. Entering a parameter remains meaningful through an in-word
font change. Native man alternating macros additionally retain the actual
`term_word()` operand identity through accepted output receipts, so a comma at
the end of one argument can introduce a new independently authored literal
operand without admitting a temporary bold span inside that argument. This
proof is private and operation-local; public IR contains only accepted text,
styles and exact name bindings.

Inherited section/parent categories are defaults, not accepted-value guarantees. Local option spellings and proved `Fl`/`Ev` roles take precedence. A setting assignment inside an option description can be a ConfigurationKey (`color=[yes|no]`); a mixed-case setting such as `Environment=` is not automatically an environment variable because its heading contains “Environment”. Uppercase underscore names nested under an option remain named Terms without separate environment evidence. Negative numbers and regex forms are not promoted by the local flag rule. These are bounded, best-effort category rules, not runtime validation or exhaustive value-domain declarations.

The required mdoc prologue and structural macros are normalized as follows:

| Macros | ManT result |
| --- | --- |
| `Dd`, `Dt`, `Os` | Date, title, native manual section, architecture, and OS metadata |
| `Sh`, `Ss` | Top-level sections and child sections |
| `Nm`, `Nd` | Strong document name and NAME description dash |
| `Pp` | Explicit vertical paragraph separation |
| `Tg` | Zero-width navigation anchor when validated by libmandoc; no visible placeholder text |
| `Sx` | Resolved same-document section link. A unique validated native target takes precedence, first by exact spelling and then by a key that maps word separators to underscores while retaining authored punctuation. A validated authored target at the same key on a non-heading owner prevents the section link. Exact titles and uniquely eligible parenthetically qualified headings are fallbacks. A qualifier may follow ASCII space or tab. Unresolved references keep their original text. A control-only label produces no visible link range. |
| `Xr` | Typed link to a manual name and section |
| `Lk`, `Mt` | External URI or email link; an unlabeled target remains visible and any trailing sentence punctuation stays outside the link |
| `Bx` | Accepted native children retain the authored lifecycle operand plus `BSD`; version forms retain canonical `versionBSD` names with an optional `-release` suffix |

Validated libmandoc tags on man and mdoc definitions are retained for page-local
navigation. Every target receives a normalized internal `NodeId`, allocated
uniquely against section IDs and earlier targets before IR validation. Mdoc `Tg`
destinations additionally retain their validated spelling as a fragment alias at
the same location. Values such as `Mixed.Target` and `--option` remain valid
external deep links. Libmandoc resolves an argument-less `Tg` against the first
text argument of the next logical node during validation. The selected spelling
survives later operand normalization and follows the target to its final owner.
Automatic wrapper fallbacks likewise use source tokens, so spacing and
decoration cannot change an identity.

When libmandoc moves a target onto a paragraph, display, list, item, function
block, or section wrapper, ManT attaches it to the corresponding addressable
descendant or section without adding visible text. Display and list wrappers
retain their targets inside extended definition heads. A display BODY target
follows its authored opening delimiters in prose, lists, and literal displays.
In a column list, a row target stays at its `It`, and a paragraph or display
target follows the spacing or delimiters that precede its native owner in that
cell. Parent and child structures with the same authored target each retain
their own destination. Target-only
and empty mdoc list items retain zero-width anchors for bullet, dash, ordered, plain,
column, and definition layouts. Root and section content share local-link and
traditional-manual-reference resolution.

Authored target recovery applies only when native validation left no surviving owner for that destination. A hidden `Tg` whose ID moved to a later paragraph does not create another anchor at the original stream position. Repeated native targets share an ambiguous author alias, including when its spelling already matches the canonical form. Each owner has a reachable canonical ID, and existing suffixed IDs retain their destinations. Navigation carriers do not create list items for paragraph spacing: that request belongs to normalized native `It` blocks, even when a target-only IR item preserves an otherwise empty list destination.

A table row containing one unspanned text cell of anchor-only paragraphs is a navigation carrier. It adds no physical row in text, Markdown or TUI output. TUI navigation waits for the next physical output; Markdown preserves its anchor markers outside table fences. Empty text, hard breaks, literal rows and completed vertical rows retain their separate output facts. Multi-cell and spanning rows preserve their physical topology even when they contain no visible glyphs.

After source lowering, ManT assigns semantic identities only inside a reliable structural context. Definition lists under environment sections recognize a complete term in bare `NAME`, shell `$NAME`, PowerShell `$Env:NAME` and `${Env:NAME}`, Windows `%NAME%`, or one assignment `NAME=value` form through the same grammar used by explicit Markdown declarations. The assignment value is not part of the selector. Named variables and similar entries may also carry one explicitly delimited trailing parenthetical annotation, such as Readline's `(On)` default notation; that annotation remains in the authored form but not the selector. A generic technical term may retain complete `::` qualification such as `Class::ISA`, strip a bounded optional suffix such as `istrip[=<bool>]`, or keep a lower-case callable head before all-uppercase placeholders such as `getservbyname NAME,PROTO`. A single colon, URI-like spelling, array subscript, mixed-case prose, or arbitrary trailing words remain unclassified. ManT never takes only the first word of a term, and a composite heading such as `ENVIRONMENT OPTIONS` selects the more specific option grammar. Generic paragraph-plus-relative-indent recovery uses a complete declaration check in its matching semantic context. Ordinary prose and unrelated uppercase terms are never scanned or promoted. A definition-shaped term that fails the selected grammar remains visible as an unclassified term and emits `manual.semantic-entry.unclassified-definition`; the outline then reports `semanticsComplete: false` rather than claiming a complete semantic inventory.

Command contexts accept `COMMAND`/`COMMANDS`, `SUBCOMMAND`/`SUBCOMMANDS`, and
the explicit `BUILTIN COMMAND`/`BUILTIN COMMANDS` phrase as complete normalized
words, not arbitrary substrings such as `SUBCOMMANDER`. More specific option,
environment and variable contexts keep their precedence: `SUBCOMMAND OPTIONS`
does not promote every definition to a command. Correcting a previously
unclassified command can intentionally change its kind, names and derived ID;
the authored form and body remain unchanged.

In an authored mdoc definition head, a complete leading `Nm` can bind the
program by itself. Consecutive accepted `Cm` and `Ic` words can extend it to
a command name. A standalone name followed by a tail requires invocation
evidence such as an option, argument, or argument group. For example,
`Nm tool Ar file` and `Nm tool Qo file Qc` can bind `tool`, while
`Nm HAMMER No version 2-` remains a descriptive label. An independently
executed declaration after a separator uses its own evidence. Implicit
enclosures can contain that separator, and glued `Fl` invocations cannot
form one new option spelling. Operands stay in the readable form, and an
edited or partial command word cannot prove a different name.
An authored bracket can open at the boundary between accepted arguments,
such as `Ar path[ Ns Ar index ]`. Invocation and comma-alias recognition
use those same boundaries while testing whether a pipe is inside the group.
Quoted and unquoted argument fragments use the same displayed word edges.
Paired native enclosures protect their internal punctuation from the parent
scan, so an outer comma can introduce another independently bound declaration.
Inside a command directory, one `Nm` can author a complete multiword name
such as `zpool iostat`. A pipe between independent program invocations
keeps their source form without adding a name for either invocation.
Ordinary `Nm` references in a description or synopsis retain their source role.

Independent `IP`, `TP`, and definition-form `It` items retain separate semantic
owners, including items without a description. Neither `PD 0`, a later `PD`
reset, font changes nor suppressed line breaks prove shared ownership. An
explicit `TQ` adds a tag only to the immediately preceding empty definition;
several such tags retain their source order under one owner. Multiple names or
forms do not imply an explicit alias relationship.

An mdoc `Fl` assignment can retain a pathname split across touching
operands, such as `Fl a= Ns Pa / Ns Pa foo`. A real word separator ends the
path. In a detached argument group, a typed argument can be joined to a
literal `Li` alternative, as in `Ar opt | Li auto`. Connectors such as
`|`, `=`, and a touching `@` join the operands at their own group level.
Punctuation inside an `Ar` operand stays in that operand, including comparison
signs in `size<1024` and `pkg>=2`. An edge connector can join a touching
operand. A generated enclosure closer leaves a literal trailing connector
in place, as in `[login@]`. A leading slash or relative path after a real
space starts a new value, including when a later macro supplies its suffix.
A nested group must prove its own value before contributing to its parent.
A single `Fl` can spell a complete assignment such as `-std=c++17`,
`-a=/`, `-a=[0-9]*`, or `-a=text/plain;charset=utf-8`. Native `Op`
and `Oo` can also supply optional values such as `[host]`. An authored
bracket in the assignment's `Fl` text can enclose later operands, as in
`--skip=[-][sample|hh:mm:ss.ss]`. A group describing a default or other
explanatory text remains readable in the HEAD while excluded from exact
option queries.

In an mdoc `Ev` declaration, accepted native operands delimit names, values
and supplements. Commas and pipes within balanced templates or within the
same assignment value do not introduce aliases. A separator followed by
an independently executed declaration can delimit a new name. Each group
uses its own assignment and operand evidence. A balanced parenthesis that
is part of the name, such as `BASH_FUNC_home()`, can precede an independent
alias. Internal font changes retain the complete proved spelling. An explicit
literal continuation can form part of a name. A path, reference label or
other independent operand remains readable in the authored form without
providing name evidence, even when source spacing glues it to a name.

An executed man `HP` can provide a semantic head for its directly following
headless `IP` when the complete declaration passes inferred-head admission and
both actual node boundaries share the same execution generation. The private
witness binds real node identities, complete source/styled content and original
layout. Equal indentation or an empty `IP` label alone does not prove ownership;
ordinary prose, a labeled successor, an intervening paragraph/request/structure
or absent direct description declines recovery. The existing plain-list owner
keeps the original `HP` block as `Block0`, with exact name byte ranges, and the
proved `IP` carrier as the description. Fonts, paragraph distance, hanging
continuation and body origins stay on their original blocks. Further unproved
headless items remain readable without extending this semantic proof.
Portable Markdown uses the existing plain-list `- ` export; its readback
preserves readable content, without promising native HP geometry or serialized
entry facts.

Declaration adjacency uses executed native flow generations, retained before
validation removes empty paragraphs. Active conditionals and invoked macros
can therefore end a reading group; skipped branches and uncalled macro bodies
cannot. Both source-backed loading and lowering an owned parser report consume
the same facts without scanning source lines or replaying roff conditionals.

This conservative boundary means that a short declaration in a compact manual
may have no independent body. Its names, complete form and source remain
addressable; explain can additionally supply a bounded declaration group's
original context, with its actual provider identified. ManT does not borrow the
next item's physical body or treat the lack of an independent description as
budget truncation. Truly isolated heads retain their containing-section reading
coordinates instead of silently taking unrelated later prose.

Single `TP` and `IP` tags retain their visible mark and term/body relationship,
including named roff bullets and escaped leading spaces. Only adjacent `IP`
blocks with matching native head classes convert to a list, retaining their
respective bodies, layout and targets without treating a presentation mark as
a discovered semantic entry.

## Manual References

ManT retains explicit manual-reference semantics and recognizes two conservative compatibility forms:

| Source form | ManT result |
| --- | --- |
| mdoc `.Xr name section` | Typed link to the exact manual name and section |
| GNU man `.MR name section` | Typed link to the exact manual name and section |
| Traditional styled `name` immediately followed by `(section)`, such as `.BR printf (3)` | Typed link when the font and punctuation structure is unambiguous |
| Legacy Sphinx `name(section) \%<>` | Typed link with the empty destination marker removed after validation |

The legacy Sphinx rule matches formatter evidence rather than rendered prose. It applies to discovered manuals and direct roff `--input` alike; it does not depend on a filename extension, MANPATH location, or a surrounding `SEE ALSO` section. Recognition is limited to filled, non-code text outside an authored link. An ordinary literal `<>` suffix remains visible, including after a traditional styled manual reference.

For this compatibility form, a manual name must contain 1–256 bytes of ASCII letters, digits, `.`, `_`, `+`, `:`, or `-`. A section must be a single `l` or `n`, or begin with `1` through `9` and continue with ASCII letters or digits, with a maximum length of 16 bytes. Path-like and email-like prefixes are rejected. These rules retain names such as `g++(1)` and `systemd.slice(5)` while rejecting ambiguous text such as `group(qgroup)`, `function(0)`, `/tmp/tool(1)`, and `user@tool(1)`.

Bare `name(section)` prose is never inferred as a link. Authors should prefer `Xr` or `MR`, which carry explicit semantics and avoid compatibility recognition entirely.

Parsing does not consult the installed manual index, so the same roff bytes produce the same IR and JSON on every host. An interactive consumer resolves the exact name and section only when the link is followed; an unavailable target leaves the current document and navigation history unchanged.

## mdoc Lists and Displays

`Bl`/`It`/`El` lists are normalized by list type:

| mdoc list type | IR result |
| --- | --- |
| `-bullet` | Bullet list |
| `-dash`, `-hyphen` | Dash list |
| `-enum` | Ordered list |
| `-diag`, `-hang`, `-inset`, `-ohang` | Definition list |
| `-tag` | Definition list, except a complete proven ordinal sequence |
| `-column` | Definition-list representation with column semantics retained by terms |
| `-item` | Plain list |

`-compact`, `-offset`, and `-width` are normalized where they affect terminal structure. Definition descriptions and list items retain nested blocks.

Consecutive mdoc `It` heads remain independent, even when they name the same option or only the final item has a body. Multiple forms inside a single `It`/`Xo` retain that authored owner. Empty items, their targets and source locations are not moved to the next described item.

Independence does not discard useful reading context. A bounded run of complete native declaration heads with no readable body, followed by a described declaration, can carry a `declarationGroups` annotation. Explain returns the group's original heads and final description as explicitly recovered context, not as aliases or inherited children/value domains. Source paragraph/container boundaries stop grouping; arbitrary later prose is never a fallback explanation. Ordinary Markdown items are not automatically grouped, and the annotation does not change full-document rendering.

A bare mdoc search form such as `/RE` or `?RE` can precede a group of
independently named commands. The form needs a source search sign and an
executed `Ar` argument with no intervening printable space. The sign can be
literal or encoded by a valid roff character escape. A recovered glyph can
retain the form without qualifying for a reading group. A clipped `Ar`
operand cannot supply a standalone name. The form can include a closing sign
and argument suffixes. `Xo`, `Bf`, `Bk` and the text styling macros `No`,
`Sy`, `Em` and `Li` can span the expression or just its operands. Their
original font and spacing effects apply to the displayed form. Spacing
requests and macro expansion take effect before this check. Enclosures
such as `Bq` and `Pq` and separate zero-width words still participate in
execution. A search sign outside an enclosure can supply the parameter
role for its leading arguments. An independent declaration or unknown
word ends that prefix and leaves the earlier parameter roles intact.
Independent names separated from the search arguments use their own
declaration grammar. Punctuation inside a quoted invocation argument stays
within that argument. For example, an `Fl` name derives from its accepted
dash and word together. An owner with mixed command and option names can
use the Term category while each name retains its original binding.

The same rule covers man `IP`/`TP` (including suppressed-newline heads) and
mdoc definition-style `It`; an explicit `TQ` multi-label owner remains one
member. Complete parameterized heads can supply Form evidence without invented
template names. Headless `IP` continuations after an item's `RS` region return
to the original definition, not to the last nested term: callback notes, examples
and return-status paragraphs remain available in that owner's explanation.

Some deployed mdoc pages use `Bl -tag` for numbered procedures instead of the
standard `Bl -enum`. ManT recovers ordered-list semantics only when the entire
tag list contains at least two described, consecutively increasing integers
with one explicit punctuation style such as `1.`/`2.`. A singleton, a gap, a
style change, a bare integer, or a decimal remains a definition term. So do
groups whose labels contain a formula, link, hard break, sign, or leading
zeroes. The generated list marker cannot retain those parts of the label.
This keeps procedures out of the semantic-entry index without reclassifying
numeric configuration values.

Displays lower as follows:

| Macros | ManT result |
| --- | --- |
| `Bd -literal`, `Bd -unfilled` | Preformatted flow; nested `tbl` rows remain structured tables |
| `Bd -filled`, `Bd -ragged` | Filled blocks; device alignment is not retained |
| `Bd -centered` | Filled blocks retain a centering alignment hint in the IR. Plain-text output without a viewport does not reproduce native centering |
| `D1`, `Dl` | Single preformatted display |
| `Bf -emphasis` | Scoped emphasis default; inner font selections can override it |
| `Bf -literal` | Scoped code default; inner font selections can override it |
| `Bf -symbolic` | Scoped strong default; inner font selections can override it |
| `An -split`, `An -nosplit` | Author layout mode used while forming visible author content |

Closing macros such as `Ed`, `Ef`, and `El` terminate libmandoc scopes and do not produce independent visible nodes.

Literal and unfilled flows preserve physical line boundaries without resetting inline font or spacing state. `br` ends a line once; `sp N` adds vertical blank rows rather than printing its argument; `Sm` changes spacing without adding a row. A trailing `\c` joins the following source line unless an explicit break intervenes.
Visible `An` words follow the same no-fill source-row entry rule as other text;
`An -split` and `An -nosplit` change author mode without adding a word.
State-only author requests retain a preceding `\c` continuation. A generated
closing delimiter buffered by bare `\z` remains attached to its physical row.

The line cursor follows executed descendant words, not just the outer macro. Thus a multiline `Fo`/`Fa` function keeps each argument's source line, and `Eo` delimiters retain their source positions around nested font scopes. Font and enclosure wrappers do not hide structural payloads: nested lists and tables remain blocks, with opening and closing content surrounding them.

Styling wrappers such as `Bf` are not line boundaries. Continuation and pending spacing pass through their opening and closing nodes, including a body containing only state requests. An explicit break inside a wrapper still terminates the current logical line.

No-fill changes line layout, not content reachability: nested tables and lists retain their cells, terms, bodies and targets even inside font scopes. Such structural payloads interrupt the current preformatted run rather than being flattened into partial inline text.

Nested displays likewise retain their own fill mode, offset, leading gap, targets, and source positions. Entering an inner `Bd`, `D1`, or `Dl` ends the current preformatted run; leaving it restores the outer origin. For example, nested offsets of `2n` and `3n` produce origins of 2, 5, then 2 cells, while an inner `D1` or `Dl` adds its own six-cell displacement. A first-child display retains predecessor context through outer displays: independent non-compact gaps accumulate when earlier content exists, but do not appear directly after a section heading. This follows ManT's selected mandoc behavior, not a claim that nested displays are portable: libmandoc's “nested displays are not portable” warning remains observable.

Within an active mdoc column field, display text and later sibling words keep
the same execution buffer. The temporary `D1`/`Dl` or `Bd -offset` origin
affects native row consumption until the real display post restores it;
restoring the offset does not undo an advance already printed on the device.
An accepted physical row's display origin uses the existing layout hint;
after a real row end, later rows return to their own origin. The responsive
column projection can omit additional padding partway through a cell row,
while retaining every resulting hard row and ordinary word boundary.
An entirely rejected field or a zero-width `\&` cell does not print an origin
advance. Ordinary declared-column overruns remain table placement and do not
insert line breaks into semantic cell names.

Literal TABs in ordinary text and code inside these native fields are resolved
at the actual field consumption boundary, using the active `ta` stops and tab
reference. Only advances accepted for printing become resolved spaces; a TAB left as
unprinted trailing padding cannot create another output cell. A run-in HEAD
remains pending until that same field is consumed, so a later `ta` request
can still affect its advance. Original source bytes and owned AST operands
remain available for provenance. This producer execution is distinct from
an authored TAB already present in Markdown or public IR, which terminal
readers expand using the shared eight-column hard-row layout rule.
Structured equations retain their separate mathematical projection.

An empty `Bd` still retains an executed spacing request and its role as a predecessor for the following source block. A non-plain mdoc `It` itself establishes a paragraph boundary for a first-child display; plain `-item` lists instead inherit the preceding sibling or outer context. This applies to definition and column bodies as well as marked lists, without changing their semantic ownership.

Display predecessors are native logical siblings, not emitted text: a font-only input word or retained empty `Bf` scope counts, while comments, suppressed nodes and transparent requests such as `ft`, `Sm` and `Tg` do not. A scope is not its own first child's predecessor. This follows the selected mandoc no-space behavior, which can differ from groff for invisible content immediately after a heading.

An actual `Pp` retained by native validation inside a literal or unfilled display contributes an independent paragraph gap, even after `sp` or a continued word. Its target belongs after that gap. Native validation can remove duplicate or superseded `Pp` requests; ManT does not recreate them from raw source. Inline `Pp` used in a definition head retains its separate label-break behavior.

## mdoc Inline Semantics

The following macros receive dedicated inline treatment:

| Semantics | Macros |
| --- | --- |
| Strong | `Nm`, `Fl`, `Cm`, `Ic`, `Sy`, `Ms` |
| Emphasis | `Ar`, `Pa`, `Em`, `Va`, `Vt`, `Ft`, `Fa`, `Ad`, `Fr` |
| Regular | `No`, `Dv` |
| Code | `Li` |
| Header reference | `In` (`<header>` in prose; `#include <header>` at the start of a synopsis source line) |
| Manual link | `Xr` |
| External or email link | `Lk`, `Mt` |
| Emphasized section link | `Sx` |
| No-space boundary | `Ns` |
| Visible no-space prefix | `Pf` (prefix retained) |
| Automatic spacing mode | `Sm on`, `Sm off` |
| Apostrophe attachment | `Ap` |
| Function declaration | `Fn` |
| Multi-line function declaration | `Fo`, `Fa`, `Fc` |

Delimiter macros preserve their visible punctuation and libmandoc spacing roles:

| Delimiters | Opening form | Closing form |
| --- | --- | --- |
| Optional brackets | `Op`, `Oo` | `Oc` |
| Brackets | `Bq`, `Bo` | `Bc` |
| Typographic double quotes (`“…”`) | `Dq`, `Do` | `Dc` |
| Typewriter double quotes (`"…"`) | `Qq`, `Qo` | `Qc` |
| Single quotes | `Sq`, `So`, `Ql` | `Sc` |
| Parentheses | `Pq`, `Po` | `Pc` |
| Braces | `Brq`, `Bro` | `Brc` |
| Angles | `Aq`, `Ao` | `Ac` |
| Arbitrary | `Eo opening`, body | `Ec closing` |
| Stateful (obsolete) | `Es opening closing`, then `En` | Resolved per `En` use |

The opener owns the complete scoped body in libmandoc's tree, so ManT surrounds that body once. Closing macros terminate the scope and do not emit a second delimiter. `Eo` and `Ec` retain their literal, author-supplied delimiters. The obsolete `Es` macro changes parser state but emits no text; libmandoc resolves that state onto each `En` invocation before ManT lowers it.

Generated enclosure marks write to the same live field as author text. If a
pending native retreat makes a closing mark cover an option letter, the
letter drops out of both the visible form and the option-name evidence.

Structural parts are views of a macro, not its complete visible content.
Direct children before HEAD or after BODY execute in their original sibling
order. Opening and closing delimiter flags control spacing; unflagged text is
still content. Enclosure punctuation belongs to BODY/ELEM pre/post, while
`Xo`/`Xc` remain transparent without adding paragraph boundaries. `Bf` and
`Fo` retain direct prefixes outside their HEAD/BODY font scopes.

The same rule applies to declarations and displays: a `Vt` tail such as an
authored semicolon executes after the BODY font is restored; `D1` and `Dl`
retain direct display prefixes and suffixes. An `It` prefix executes before
HEAD selects its font and field geometry, then belongs to the same definition
term. It does not become a separate paragraph, entry, or part of an adjacent
link label. Option bindings continue to address their accepted selectors;
literal term names retain the complete declaration spelling. Ordinary list
HEAD arguments that mandoc deliberately skips stay unexecuted, while their
direct authored siblings remain in the original item. Responsive list marker
placement is structural and does not reproduce a prefix's device column.

Section display text follows the same ordered traversal without changing the
HEAD-derived section identity used by `Sx`. SYNOPSIS name prefixes remain
outside the name's font scope. Native sentence-end flags take effect on real
node exits and subsequent word writes, including generated bibliography
punctuation; they are not inferred from the final visible period. Kept words,
no-space state and actual empty words retain their distinct separator effects.

Markdown export selects emphasis delimiters in a shared phrasing context and
checks the complete result with the Markdown parser. Adjacent styles must not
turn their delimiters into visible text, including across omitted link
wrappers. When Markdown cannot represent a style without changing that text,
the style may be simplified while code, navigation and authored hard rows
remain intact.

An empty `Eo`/`Ec` scope writes mandoc's invisible `\&` word, not a genuinely
empty operand. The former contributes a native cell; the latter can update
word spacing without occupying a physical row. Absent and present-empty
HEAD/BODY/TAIL operands remain distinct. An enclosure without a closing
delimiter still releases its internal no-space request at the native post.
Normalized `Es` operands retain their roff spelling and execute through the
same word decoder as text, including font changes, `\p`, `\z` and `\c`.
They are not flattened to delimiter strings before execution. Invisible
navigation targets and hidden nodes do not consume a word boundary.

Inline spacing follows output order across prose, definition heads, literal displays, and supported tbl source recovery. `Ap` attaches on both sides, including across styled siblings (`.No x Ap y` becomes `x'y`). A generated closing bracket or quote consumes an internal `Ns`/`Pf` boundary; it does not carry that boundary outside the enclosure. An explicitly external `Ns` can still join the following text. Styles and zero-width targets do not consume pending boundaries; real line and paragraph breaks terminate them.

The generated dash of `Fl` joins its own operands. An empty string or zero-width `\&` operand consumes that internal join and leaves the next external argument separate (`Fl "" Ar file` becomes `- file`). An operand-less `Fl` is different: it joins the next non-text sibling on the same source line (`Fl Ar file` becomes `-file`, and `Fl Fl Ar file` becomes `--file`). Zero-width targets remain non-consuming, but do not extend the internal join beyond its operand scope. Explicit `Ns`/`Pf` effects remain distinct and can still request an external join.

Font state has a different lifetime from spacing state. A font-selecting mdoc macro pushes its effective font, rather than adding a wrapper to the inherited style: `No` selects regular even inside `Bf -emphasis`, and `Em \fBword` produces bold, not bold-plus-emphasis. Explicit escapes override the macro's initial selection. On scope exit the outer current font resumes; the previous-selection register is not rolled back. ManT follows mandoc's font stack here: `No \fBword\fIinner` followed by `\fPtail` makes `tail` bold, while groff makes it italic.

Plain text and transparent macros such as `Pf` do not create font scopes. Their escapes can change subsequent text until another font selection intervenes. `Bf` establishes a scoped default through nested lists and displays; local macros can override it, and `Ef` resumes the outer font without inventing a paragraph or line boundary. ManT retains code presentation for `Li` and `Bf -literal`, although a terminal formatter may use its ordinary monospaced font. These rules do not change the separate font-reset policy for man macros. Spacing controls and zero-width targets remain independent of font push/pop.

Bibliographies and table cells inherit the enclosing font state; a rejected cell recovery does not commit its partial state. Generated function and manual-reference punctuation participates in the same output flow as its operands. `Fo` is an inline scope in ordinary prose, while SYNOPSIS retains declaration boundaries. Font changes inside a man `SY` body persist across physical no-fill lines and reset when that macro scope ends.

`Lk` executes its description operands in an emphasis scope, a generated colon in the inherited font, and then its URI word. The description-node topology selects that sequence: a label equal to the complete URI or its suffix still gets the colon and URI, and an empty or control-only description still executes the colon. With no description operand, the URI is the visible link label. A description operand that produces no accepted readable glyph, such as `""`, `\&`, or a `\zX` overprinted by the colon, also uses the accepted URI text as its clickable and portable label; the native colon remains outside that label. URI validation never removes safe description text. Both operands execute exactly once through the caller's formatter; a label-final `\c` is consumed by the generated colon, while a URI-final `\c` can join the following source line. `Mt` uses one emphasis scope for its complete address sequence. These rules follow `mdoc_term.c::termp_lk_pre()` and the pinned CVS font lifecycle. `UR` and `MT` retain their own man rules, including the ASCII `<` and `>` generated by `man_term.c::post_UR()`; ordinary Markdown links never acquire these macro-specific suffixes.

Link identity extraction is pure and does not execute font or zero-advance effects twice. `UR`, `MT`, `Lk`, `Mt` and `%U` decode their destinations according to the HTML attribute path in `html.c::print_encode(norecurse=1)`; the authored target word still executes separately in the native stream. Thus a device escape selects `html` for the destination and `utf8` for native text, a `\z` glyph is absent from the destination, and an overstrike takes its final source character, including an invalid trailing space. These facts remain typed identity data; URI/email validation controls host activation without changing the safe label or terminal target word. `%R` checks the original first operand before that decoding: only the exact `RFC ` prefix followed by ASCII digits qualifies for an rfc-editor target. The CVS loop also accepts an empty digit suffix. Font or zero-width escapes do not qualify an otherwise similar visible spelling. Typed destinations do not insert text into bibliography display. Decoded non-ASCII URI characters remain observable and are diagnosed under ManT's separate RFC 3986 URI policy rather than silently enabling host activation.

For link identities, named Unicode and numbered escapes use the same CVS
attribute rule. Decoded C0 and C1 controls and DEL become U+FFFD, with ASCII
tab retained for validation. An invalid escape does not consume a pending
`\z`. A supported terminal approximation of an unknown glyph supplies no
character to a link address. Visible text follows the terminal projection.
Inside an explicit destination, `\%<>` retains both authored angle brackets.
The destination follows the usual URI or mailbox validation, including when
it is invalid and its raw spelling remains in the document.

Markdown export retains its explicit angle-URI autolink policy. A native `UR` suffix such as `<https://example.org/utf8>` can therefore parse as an additional Markdown autolink beside the BODY label's typed destination, even when that destination ends in `html`. This is export syntax over existing visible text; it does not add a typed IR occurrence, native execution, or TUI activation range. Angle email text is escaped as literal Markdown text.

A URI destination from `UR`, `Lk`, or `%U` is an email reference when it is a
valid single-mailbox `mailto:` URI without headers or a fragment. It uses the
same single percent-decoding pass as Markdown and appears in the email
reference filter, alongside explicit `MT` and `Mt` addresses. Other URI
destinations retain their external classification, including valid `mailto:`
URIs with headers, fragments, or multiple recipients. The source label,
terminal suffix and punctuation retain their authored presentation.

Semantic link annotations keep delayed glyphs with their original source operand. For example, `.Mt \zX a@example.org` reads `Xa@example.org`: `X` keeps the first operand's font, while only `a@example.org` is linked and copied by an address selection. Pure target decoding cannot erase that pending glyph or move its activation range.

Native reading retains automatic separators that `term_word()` buffers and
`term_field()` prints, including a leading separator after an empty or
control-only word. A pass retires unprinted padding at its end. A later
`\p` or a newly cached zero-advance glyph acts only on the remaining
cells. Retiring a pass does not erase the next row's authored leading
space. If a prose flush prints an accepted pass before rejecting the
remaining input, its empty tail closes a hard row independently of a
following positive spacing request. The recorded geometry rules distinguish
these source-buffer cells from the common manual margin and approximate
device field origins.
Authored spaces and executed empty physical rows also remain observable.
Portable Markdown protects accepted row-edge ASCII spaces with character
entities, and literal fences retain their accepted native row payload.
Responsive HANG labels preserve the accepted hard-row sequence, while the
separately recorded BODY origin remains active.

Accepted inline children are the only visible body in native reading, Markdown, search, explain and TUI copy. BSD lifecycle operands keep the pinned validator's native spelling (for example, `-alphaBSD`); export does not insert lifecycle commentary. An accepted `Lk` colon and URI remain visible even when a descriptive label is clickable. Link identity is resolved after native field acceptance, including partial rejection. Private description and URI owners preserve output identity through field splits and are removed at IR drain; they neither execute another formatter word nor keep a page execution history. An earlier operand's delayed glyph cannot qualify a description or enter the fallback URI's activation range. If the native field rejects every link glyph, the authored destination still survives as typed identity with an empty label, matching the existing HTML identity contract; it has no visible activation range and does not recreate rejected prose or hard rows. Two authored occurrences with the same destination keep separate identities. Ordinary Markdown links retain their authored labels without roff-generated suffixes.

Definition item `headBodyRelation` records whether the row is separate or shared;
shared rows carry only their accepted joined/separated word boundary. The
independent `layout.bodyAlignment` retains the preferred first-body alignment.
It has no effect on separate rows; joined words receive no generated gap under
either alignment. These layout changes cannot change the accepted relation.
Plain text and TUI consume the same gap
rule. Canonical Markdown also retains joined paragraph words; it has no
alternate native-text switch. A literal BODY stays in a separate fenced block
within its list item with the same accepted payload. Those syntax lines do not
change native hard rows or owner identity. Visible and Markdown search address
the same canonical artifact, with scope controlling syntax visibility; each
response's byte ranges and line counts describe its exact addressable bytes.
Container closers and generated syntax retain their own final word decisions.
`In` retains code presentation while following the native prose/synopsis font
scope; `Xr` does not create a font scope.

Inside `Fo`, a generated comma separates adjacent logical `Fa` parameters. Nonprinting controls and targets do not break that adjacency, but intervening prose or a visible container does; an authored closing delimiter is not duplicated. Generated punctuation is emitted before following controls, so `.Fa x`, `.Sm off`, `.Fa y` retains `x, y`.

`Ns` suppresses a boundary only when libmandoc does not mark it as starting a source line. `Pf` retains its prefix but joins the next raw sibling only when that sibling exists on the same source line. `Fl` and synopsis entry instead use mandoc's logical sibling rules. These relationships come from the complete source parent, including when `Fa` arguments are dispatched separately. Line-start `Ns` and `Pf` without that successor are recovery cases, not recommended authoring forms; native diagnostics remain observable. Groff rejects bare line-start `Ap`, and can differ from mandoc on ordinary text under `Sm off`. ManT follows the selected mandoc word-spacing contract for both ordinary source text and macro operands.

`Sm on` also clears the current no-space boundary when the native input buffer
contains cells, even if automatic spacing was already on. Thus `FIRST Ns`
followed by `Sm on` and `SECOND` yields `FIRST SECOND`. An empty operand is
not a buffered zero-width character: `\&` occupies the native buffer while
an empty word alone does not. Enabling spacing does not end a `\c`-continued
source line or reset zero-advance and kept-word state. A real line flush retires
that buffer; earlier output cannot make a new line start with an extra space.
Repeating `Sm off` leaves the incoming word boundary unchanged, including a
boundary retained by an earlier on-to-off transition.

`Fn` and `Fo` retain the function name, join their arguments inside parentheses, and preserve the formatter-owned terminating semicolon when libmandoc marks the declaration for synopsis presentation. Each operand of `Fa` inside `Fo` is a separate parameter; quote multi-word parameters (`.Fa "const char *path"`). Spacing controls and zero-width targets retain their effect and position without becoming arguments. Outside `Fo`, `Fa` keeps ordinary spaced operands. The same `Fn` in prose remains an inline function reference without a semicolon. For example, `Fo audit_open` with two `Fa` lines lowers to `audit_open(arg1, arg2);` in `SYNOPSIS` rather than discarding the function name or punctuation.

Other standard mdoc semantic macros, including `Fd`, `Cd`, `Er`, `Ev`, `Rv`, `Ex`, `Lb`, `St`, `Rs`, and bibliography fields, currently use visible-child fallback. Text remains readable, but specialized typography, punctuation synthesis, or domain identity is not guaranteed unless listed above.

The pinned parser's `St` name catalogue includes the upstream OpenBSD entries
for C23 (`-isoC-2023`) and POSIX.1-2024 (`-p1003.1-2024`). The resulting
standard title is formatter-owned text; older BSD formatters can use slightly
different wording for the same source key.

## Roff Requests

libmandoc preprocesses macro definitions, strings, registers, conditionals, loops, translations, and supported compatibility requests before ManT receives the owned tree. ManT does not expose that formatter state as IR.

Each `.while` loop is limited to 10,000 body executions. One parse also permits
at most 10,000 aggregate body replays across all loops and user-macro calls;
the first source occurrence of each body is not a replay. Reaching either limit
keeps the finite prefix, emits libmandoc's infinite-loop diagnostic, and
continues with the source after the loop. These bounds apply equally to
discovered manuals and direct roff `--input`, so hostile formatter control flow
cannot hold a CLI or MCP parser session indefinitely or multiply many bounded
loops into unbounded memory growth.

Requests with direct lowering behavior are:

| Request | ManT result |
| --- | --- |
| `br` | Inline line break |
| `sp` | Vertical-space block, with normalized height |
| `nf`, `fi` | Enter and leave preformatted flow |
| `ft` | Changes the current/previous inline font without emitting its argument |
| `in` | Bounded man horizontal position: absolute or relative literal distance; no argument restores the current macro base; ignored in mdoc |
| `ad`, `na` | Adjustment state omitted |
| `hy`, `nh` | Hyphenation state omitted |
| `ne` | Page-layout reservation omitted |
| `nr` | Register request omitted after upstream evaluation |
| `ta` | Updates shared tab stops used by native field acceptance and line joins; exact device columns remain a view concern |
| `ll` | Device line length omitted; the reader controls its width |
| `po` | Updates the native page offset without ending a row; accepted row geometry preserves the offset relative to the reader's base origin |
| `mc` | Margin-character decoration omitted; its no-break formatter flush is retained |
| `ce` | Counted rows with viewport-relative center alignment |
| `rj` | Counted rows with viewport-relative right alignment |
| `ti` | Executes the pre-break and temporary native offset, then records accepted row presentation without inserting text padding |

`br`, `nf`, `fi`, and `ti` share the native pre-break sequence: select
`NOSPACE`, consume the current buffer under its existing field flags, then
update `BRIND`/`NOBREAK` and the fill mode. Source no-fill row events remain
separate from that request. An output-owner change does not execute either
event. `ti` then applies its absolute or signed relative distance to the active
offset. The pinned character device bounds the absolute origin at 72 cells and
restores the temporary amount only when an actual device line ends; merely
visiting an empty buffer or changing an IR owner does not consume it. Repeated requests and mdoc
node offset restoration therefore follow execution order rather than a
"next source line" shortcut. The producer retains this private execution state
and projects accepted row origins into `inlineLayout`, including the
first-visual-only correction needed when responsive soft wrapping differs from
the native page. Consumers do not execute the source request again.

`po` accepts a native horizontal length or an explicitly signed change to the
last requested offset. A missing or invalid operand exchanges the two request
registers. The native character device subtracts the last applied offset from
the live origin before clamping the new one between the page floor and 60
cells. A macro may replace the live origin without clearing those registers.
The formatting request emits no text: the producer projects the resulting
position on accepted rows, and the reader still supplies the viewport.
Width-dependent alignment from `ce` or `rj` applies only when the renderer has
a viewport width; redirected CLI output retains the row offset without guessing
a width.

The native field calculation keeps the common manual-page origin separate
from the public relative column. On a fresh row that origin already covers
the minimum field spacing; after an accepted encoded graph actually prints,
the spacing belongs to the same device row. A zero-width Unicode graph can
print that origin, whereas `\\&`, a tab reference, an empty field, or a
rejected field cannot. A real line end clears it; switching an IR owner or
restoring a node's geometry preserves it. Reading the final HEAD receipt
does not replace the minimum-spacing register or execute another flush.

An accepted graph overwritten by a later character still owns any field
padding that printed before it. The projection retains that padding at its
source-word boundary even when no corresponding character survives in the
IR, including an `Lk` label whose `\\z` glyph is covered by its generated
colon. Native acceptance and the print receipt determine this positioning;
link or font wrappers do not supply a second width-based decision.

Margin flushes also preserve native word state after consuming their buffer.
An empty word following `mc` can write an automatic blank without printing
deferred device padding. That blank belongs to the new buffer; later words
obey their current spacing state, including `Sm off`, without consuming or
printing the same reservation twice.

The native parser's breakable hyphen marker stays distinct from a literal
hyphen in a macro operand or an escaped `\-`. Its field candidate determines
the final HEAD row and BODY word boundary. The responsive projection keeps
the authored word complete rather than inserting a hard row at that device
hyphenation point. The first actual scan normalizes the marker to a literal
hyphen before deciding its accepted interval; later passes cannot break on
that same marker again. An uncommitted width prediction does not normalize
the live input cells.

Authored fixed blanks (`\0`, `\~`, or a Unicode nonbreaking space) are
encoded glyphs, including at a physical row's end. They survive a paragraph
or HEAD/BODY ownership drain; ordinary buffered spaces, tabs, and empty
formatter cells can instead be represented by completed empty-row counts.
Generated inset/diagnostic BODY separators retain their separate ownership
and cannot authorize deletion of an authored fixed blank.

Control operands are never printable descendants. The block, inline and display paths share this distinction while still executing supported font, fill and spacing effects. Logical-sibling transparency is separate: an ignored device effect does not automatically make its source node transparent, and a transparent `ft` or `Tg` still changes font state or retains a target.

The obsolete mdoc `Db` macro retains its native diagnostic. Its operands are
skipped in prose, displays, and definition labels, so they supply neither
visible words nor definition names. In tbl cell data, the native parser
supplies the operands directly to tbl, where they remain cell text.

`ce` and `rj` retain counted text rows, entry/exit line boundaries and nested
requests, and project `center` or `right` preferences onto their accepted row
owners. Their first native child is the control count, including a synthesized
default or invalid count spelling; only subsequent children own content.
Numeric words in that content remain visible. A native line-group flush can
produce an empty literal row even after another request already ended that
group; it is not another paragraph-distance request. A viewport reader resolves
alignment after wrapping against the current content area, not a captured
mandoc page width. With no viewport, text and Markdown use the left origin;
plain Markdown cannot preserve centering without adding source-specific markup.

Filled rows within a paragraph, including the entry into a group and its
return to ordinary prose, keep their executed hard breaks through Markdown
readback. A group containing only requests can still complete an empty hard
row. A count-only request has no group to flush. In a filled `HP`, entering
an alignment group moves the later rows to the hanging origin within the
same paragraph. A short first field can still occupy the native device row
after its reading line ends. A later conditional break flushes that row,
including any pending zero-advance escape. An explicit paragraph request
contributes its own resolved gap independently of a completed empty hard row.

An aligned field can follow an earlier field on the same native physical row,
particularly in tagged or hanging labels. Owner-local row alignment cannot
move only that suffix while keeping the prefix fixed. This layout is reduced
to left-to-right reading, with `manual.partial-row-alignment` recording the
presentation reduction. Native field consumption still determines accepted
words, their joined or separated boundaries, and actual hard row endings;
the reduction does not mark document content incomplete.

Inside these captured groups, `br`, `fi`, `nf` and the break preceding `ti` execute immediately before the unconditional group-end flush, independently of the surrounding fill mode. This follows mandoc's `roff_term_pre_ce` execution order: an embedded break after text can therefore leave a blank row that groff does not emit. Ordinary `br` outside a captured group does not gain that blank row, and fill/font state changes still apply normally.

The group-end flush clears both stages of `\z`, even when no glyph has been
buffered. An authored literal TAB row retains its source whitespace and is
counted once at its executed boundary.

Man's `.in` state is applied by lowering, not assumed to have been executed by parsing. Following the pinned mandoc CVS formatter, repeated argument-less `.in` requests restore the same current macro base (including an enclosing `RS`); they do not swap previous requested positions as groff does. Ordinary paragraph and structural macro boundaries restore their own geometry. `HP` records a distinct continuation displacement and updates the prevailing tag width. ManT retains explicit source hard breaks as well as that hanging displacement: it does not reproduce the character renderer's `HP` short-line flush artifact that can place text after `br` on the same row. Soft wrapping remains a view concern, and the deterministic unbounded text renderer does not invent soft breaks.

Man paragraph distance depends on source predecessors, including predecessors outside an enclosing `RS`; the first item in a newly created IR container is not necessarily the first source paragraph. Recovered ordered and bullet lists retain each item's resolved distance, including changes between zero and two rows, without splitting the list or changing entry ownership. Its gap precedes the entire marker and body and remains independent of explicit `sp` requests. A headless `IP` continuation likewise retains both its paragraph distance and any following explicit space. An invisible or empty tag does not itself become an additional content row: ManT does not reproduce a terminal formatter's empty-label flush artifact.

Man `nf`/`fi` and `EX`/`EE` boundaries execute their actual row and field
transitions independently of IR output splitting. In an existing no-fill
region, `HP` follows the pinned `print_man_node()` first-child post: a nonempty
TEXT or man macro that reaches the common exit closes its row and switches to
the hanging origin. That post closes the first TEXT row even when it ends in
`\c`. Roff requests, empty TEXT, equations and tables return before the common
exit; a later word cannot substitute for that original child. This replaces
the former portable simplification that joined the first `HP` source
continuation and then switched origins after the first visible line. Ordinary
no-fill continuation remains unchanged outside this native `HP` post.

`TS`/`TE` and `EQ`/`EN` are handled as structured preprocessors, described below. For the distinction between requests implemented, ignored, unsupported, and insecure in the pinned upstream parser, consult the [vendored roff(7) source](https://github.com/BryanHeBY/ManT/blob/main/crates/libmandoc-rs/vendor/mandoc-cvs-20261013T025419Z/roff.7), whose exact upstream revision and hash are recorded in the repository's `crates/libmandoc-rs/upstream/FILES` manifest. The [online mandoc roff(7) reference](https://mandoc.bsd.lv/man/roff.7.html) tracks an evolving revision rather than fixing the `cvs-20261013T025419Z` contract. ManT's local patches and stricter source/include boundary are described in this manual.

## Escapes

ManT decodes visible roff text after libmandoc parsing. These escape families have explicit behavior:

| Escape | Result |
| --- | --- |
| `\fX`, `\f(XX`, `\f[NAME]` | Strong, emphasis, combined, code, or regular font state |
| `\-` | Copyable ASCII hyphen-minus |
| `\e`, `\\` | Visible reverse solidus |
| `\ `, `\~`, `\0` | Visible space |
| `\c` at the end of an input line | Suppress the implicit space or line break before the next input line |
| `\h'N'` with a positive literal relative distance | Keep a reading space if an advance remains after any pending native backstep |
| Leading `\h'-N'` with a literal relative distance | Replay the edit within proven live field slots, including earlier word glyphs and entry padding |
| `\p` | Break at the next ordinary word boundary; a no-fill physical row settles any still-pending break |
| `\(XX`, `\[NAME]`, `\C'desc'` | Named special character from the pinned libmandoc catalog; bracketed `uXXXX` Unicode names and `_`-joined scalar sequences are decoded, while an unknown name remains visible in escaped source form |
| `\E` | Copy-mode-safe nested escape |
| `\N'number'` | Numbered glyph in the pinned mandoc terminal range 0–255, with control filtering; unsupported or malformed indices remain visibly escaped, not interpreted as arbitrary Unicode |
| `\X'tty: link URI'` | External terminal link start; `\X'tty: link'` ends it |

Named characters resolve through the complete character catalog compiled from the pinned libmandoc source, retaining its declared Unicode scalar—including typographic quotes—rather than applying presentation-only folds. Groff-style bracketed Unicode names such as `\[u2192]` and composite names such as `\[u0061_0301]` are decoded independently of that catalog. A name absent from both forms is retained as `\(XX`, `\[NAME]`, or `\C'desc'` instead of being silently deleted, while known zero-width controls remain invisible.

The historical single-character quote and underscore escapes use that same catalog: in particular, the right-quote form is the catalog acute accent, rather than a silently substituted ASCII apostrophe.

Font names map as follows:

| Roff font | IR style |
| --- | --- |
| `B`, `3` | Strong |
| `I`, `2` | Emphasis |
| `BI`, `4` | Strong emphasis |
| `C`, `CR`, `CW`, `V` | Code |
| `CB`, `VB` | Strong code |
| `CI`, `VI` | Emphasized code |
| `P` or a complete empty font operand | Restore the previous font selection |
| `R`, `1` | Regular |
| Unknown names or incomplete `\f` operands | Keep the current and previous font registers |

Font escapes execute only after the shared scanner accepts a complete operand
and `mandoc_font()` recognizes its spelling. A complete empty operand (`\f[]`)
selects the previous font, as does `\fP`; a bare `\f`, an unclosed name, or a
complete unknown name does not select Roman or the previous font. Empty standard
shape openings at end of input (`\f[` and `\f(`) remain literal text because
the native consumed extent does not include them.

Continuous man text retains font state across source line breaks. A font macro establishes its initial font without overriding later escapes inside its operands; ordinary man paragraph/font scopes reset to regular, while `SM` retains the current font. These rules also apply to inline-only table recovery.

For man request ordering, the reading IR follows the pinned terminal formatter: requests such as `.br` and `.ta` execute without resetting the current `.ft` font, and a later `\fP` restores the previous selection. The pinned HTML formatter resets Roman before request dispatch, so it can show different style runs for this sequence. The request operands remain hidden in both projections.

Adjacent runs with the same effective style are one semantic span in Markdown
output. For example, `\fB\-\fP\fB\-emulate\fP` becomes
`**--emulate**`, rather than two neighboring emphasis delimiters. Markdown
escaping is minimal but lossless: intraword underscores such as the one in
`PATH_SCRIPT` remain literal, while delimiter-active underscores are escaped.

Color, point size, vertical or non-literal motion, drawing, register, string, device, and postprocessor escape operands are consumed so control syntax cannot leak into prose. Their presentation effect is omitted. Overstrike `\o` retains surviving author glyphs, including bounded consecutive backspaces and the native trailing blank/tab trim. Link identity continues to follow the separate HTML-compatible source projection. A positive literal relative horizontal motion can contribute a reading space, including before a `\c` line join. If its only advance clears the pending native backstep, it adds no space. A short advance between glyphs in a proved native word can retain its width and annotation independently of the following glyph. A literal rewind can edit an earlier operand while the native cursor and affected slots are known, including when an interior word-end marker still awaits the native field flush. A raw space over an existing cell advances the input cursor without replacing the cell or adding another visible space. Motions into an unproved region preserve the authored reading text. Known zero-width spacing and formatter controls remain zero width. An otherwise undefined one-character escape follows roff's visible-trigger fallback after terminal-control filtering.

Large device-only advances can be compressed for reading. The resolved suffix remains editable by a short rewind, including when another word follows the advance. Consecutive pending word-end markers remain in the same live field until acceptance. At a section transition, ending the previous section's final row consumes its separator without adding a hard line to the title. Search, link and definition ranges follow the accepted glyphs.

A replayed separator contributes only when the native field prints its cells.
A rewind into just the current word's automatic separator leaves previous word
cells available for the final field pass. A proved suffix can include source
spaces and the decorated copies of its last glyphs. Earlier field slots remain
available to resolve hard rows and surviving labels.
A man `.SH` whose final heading field fits without ending a row retains
the section and its resolved paragraph distance. The unprinted tail
itself adds no blank row.
An empty tag or earlier heading can leave a minimum device separation for
the next field. A subsequent heading can consume it and end a real row.
When a subsection's padding shares the preceding text row, that padding
belongs to that text row, including authored Unicode spaces and their
links when a man `HP` paragraph has already been published. Later heading
rows and the subsection identity are preserved. At a discretionary
breakpoint the field scan retains the zero-advance glyph and its link if
the covering glyph prints on another row. The same accepted positions
decide whether a backstep leaves enough following source spaces to end a
word in a paragraph or a tbl cell.

The zero-advance `\z` escape consumes complete control operands and never exposes a partial glyph spelling. Its two formatter stages—waiting for a glyph and waiting for a later glyph to overstrike the completed glyph—are retained independently across adjacent source text, style operands, inline macro arguments, and formatter-generated syntax such as `OP` brackets. An ordinary filled-word boundary consumes the latter backtracking position without adding a visible blank; real line and cell boundaries settle any remaining glyph. Following the pinned mandoc CVS formatter, a following `\c` cancels only a still-unconsumed `\z`; after a zero-advance glyph has already been produced, a trailing `\c` remains a valid source-line continuation and the next glyph may overstrike it. GNU troff diagnoses or projects some of these non-portable `\z`/`\c` combinations differently. A final literal glyph remains visible when no later glyph can overstrike it; otherwise the linear projection omits the overstruck glyph.

The optional break `\:` writes a zero-width breakpoint, not a graph cell,
on both pinned terminal devices. It contributes no visible character but
participates in field consumption and physical-row
execution. This differs from `\&`, which writes a zero-width graph, and from
an explicitly authored Unicode U+200B. HTML character lookup represents the
breakpoint as U+200B; HTML-compatible link identity follows that lookup without
changing terminal text. This catalog entry does not make one-byte bracketed
or quoted spellings such as `\[:]` or `\C':'` valid special-character escapes.

Quoted escape delimiters retain their complete spelling. A special-character
escape closes an escaped delimiter only when that spelling matches; other
escape classes retain the upstream trigger-based closing rule. The numbered
character escape keeps its separate delimiter exception. Partial and invalid
escapes are classified by the parser result rather than their trigger alone.

Unknown named characters and unsupported numbered characters retain their
source spelling as semantic recovery. That spelling is not a formatter
operand: pinned `term.c::term_word()` buffers `ASCII_NBRZW` for these escapes
without invoking `encode1()`, so neither stage of `\z` is consumed. A spelling
encountered while waiting for the next glyph stays hidden; a spelling after
a completed zero-advance glyph retains source order whether that glyph
survives or is later overstruck. Native field acceptance uses the zero-width
cell, while output ownership records the recovery spelling separately.

Deferred spelling keeps the annotation of its original source operand even
when a later word releases it. Overwriting a preceding zero-advance glyph
does not transfer the surviving recovery into the next link, include/code
span or generated list marker. Conversely, recovery authored inside a label
remains part of that label. This rule preserves source order and font runs
without introducing an extra formatter boundary or changing native field
acceptance. Refused table enrichment cannot commit speculative annotations
or change earlier accepted or subsequent ordinary links.

One authored reference produces one typed occurrence when its accepted label
is representable in one content owner. Different source occurrences remain
separate even when their targets are equal. Deferred glyphs and surviving
held blanks retain their birth font, style and annotation; only native
acceptance decides whether they survive. Generated word separators and leading
horizontal-motion padding stay outside labels, while authored SP and NBSP
remain inside. Internal layout motion does not trim authored label content.
When positive motion follows a rewind, it can advance across existing
device slots while preserving their source glyphs. A generated separator
that is skipped or suppressed takes no scalar from an accepted source
glyph or its annotation.
An accepted buffered space can print with a following word on the same
row if the space's original glyph was overwritten. An unflushed marker
remains editable while a pending zero-advance glyph retains its input
cursor, including across font-only changes.

When native zero advance consumes the single ordinary space at the start of
a label, a surviving automatic separator can represent that space inside
the label. This equivalence applies at offset zero only, without rearming
zero advance, and the space is represented once. When earlier authored
spaces survive, those spaces stay in the label and the automatic separator
stays outside. Independently buffered empty words keep their own spacing.

For man `UR` and `MT`, a real paragraph, table or fill-mode boundary closes
the initial label root. Later text stays outside that reference, including
text released only by its generated closing punctuation. A conditional break
or unchanged fill-mode request does not create a new label root. An executed
hard break can remain inside that root. Leading no-fill spacing stays outside
the literal until a physical line belongs to it. When nested independent links,
distinct content owners or a display formula make a complete source label
unrepresentable, ManT retains its initial identity and all accepted text and
reports `manual.annotation-coverage` as `SemanticCoverage`. It does not report
content loss, invent another occurrence, or make an invalid target launchable.

Native declaration roles, operands, groups and hanging owners follow the
same verified source owner through link publication. A linked declaration
keeps its name bindings and shared description when the native evidence
remains valid.

Decoded text is never interpreted a second time as roff syntax. In particular, literal font-escape spellings authored with `\e` or `\[rs]` remain visible even when their letters resemble the currently selected font.

## Tables

Table execution enters the declared columns, including unoccupied trailing
slots, before completing any row buffer. This preserves following ordinary
text, reference labels and definition names without clearing a legitimately
surviving bare `\z`. Invisible input, numeric padding and in-cell rules differ
from whole-row borders. Width-dependent effects use the final native source
measurements, while CLI/TUI wrapping remains responsive. An optional T{} macro
recovery commits its effects once; refused recovery keeps native cell text.
Unprovable execution caused by bounded work is reported as content coverage
incomplete while safe cells and subsequent text remain available.


Text, Markdown and TUI preserve the logical column after a horizontal span; covered slots stay empty instead of shifting later cells left. Tables wider than 256 logical columns use explicit column labels in text/Markdown and stacked cells in the TUI, avoiding span-driven allocation amplification.

Mdoc `.Bl -column` keeps its ordered width declarations in `Table.columnPreferences.widths`:
measured content widths in display cells of ManT's UTF-8 reading device,
excluding the gap between columns. Roff escapes affect this measurement; a
numeric-looking declaration such as `8n` remains a width sample, not a scale
expression. The codec records the upstream 4/3/1-cell gap for fewer than, exactly,
or more than five declarations as `gapColumns`, along with
`maxAlignmentPaddingColumns:256` and `extraWidthColumns:10`. Generic terminal
consumers use these explicit preferences rather than interpreting a source macro
or choosing a native gap from the number of declarations. Additional cells start
after all declared fields, rather than adding an invented default stride. Their
ten-cell content capacity excludes any added gap. The last field keeps its
complete content.

These are preferred origins, not a promise of fixed viewport columns. Tables
without source constraints use the source-neutral default: empty widths, gap 2,
and no alignment-padding limit or extra-field width. Empty widths use
content-derived layout, consuming the gap while retaining any supplied
alignment/extra-field constraints for declared-field layout only. Explicit zero constraints remain
distinct from absence in IR and JSON. The retired `columnWidths` and
`advanceLimitColumns` wire fields are rejected in v0.13 rather than silently
discarded.
Plain and ANSI output use the same measurement before decoration. Successive
cells continue after the preceding cell's last physical row; they are never
zipped by local line number. A full field moves the following cell to a new
row. The native mapping supplies `maxAlignmentPaddingColumns:256`, a resolved
maximum alignment region after the preceding field's content extent, not a
formatter instruction or consumer work budget. Preserved trailing spaces
occupy that region and are never clipped; the next origin cannot precede the
complete output end. Hand-built or decoded preferences without that constraint
do not inherit it.
An independent 4096-cell generated-padding budget uses source-order fallback
when exceeded and preserves every prepared and later cell. More than 256
columns, span/rule combinations, and origins that require preserving signed
descendant coordinates use source-order
fallback. The TUI uses these same facts at readable widths and stacks cells
when a viewport cannot accommodate the declared starts; links, anchors,
search coordinates and selection follow the visible cell content.
Ordinary trailing separator padding is excluded from the field-fit decision,
while every preserved space remains part of visible placement. The next
cell's actual start cannot move backwards through that output padding.
An executed empty row remains completed when a cell changes output container;
the next cell starts after it. A final empty field may instead close a row
already occupied by a preceding field, which does not request another blank
row. Both terminal consumers use the same distinction.

The producer records a closed table data row after a cell as
`TableCell.breakAfter:true`.
For example, `.sp 1` inside an extended column head can close the printed `A`
row before `Ta B` without requesting an additional blank row. The cell body
remains `A`, with no invented inline newline; the next cell starts separately.
The same fact can close a row occupied by an earlier cell or an existing empty
structural data row; it does not request another empty row. Navigation-only
carrier rows remain nonprinting. Further executed empty rows remain their own
content or resolved spacing. The default false does not close an open tail or
undo an already completed row. The boundary is source-neutral: readers consume
it without replaying a request or retaining formatter state.

A display can close a column field even when its body has no visible glyphs.
Adding a `Tg` to that display changes navigation only. A completed row before
literal content retains its layout role, and the Markdown table fence reuses
an already completed boundary when it advances to the next data row.
Column display line origins are relative to the containing cell. The prior
field's ending and the display's own paragraph spacing are independent,
including when the display is the first content in a data row.

Nested lists, displays and tables retain their block identities. Their
responsive reading layout can differ from mandoc's device column geometry;
this never permits dropping or duplicating cell content, rules or spans.
Nested definition labels retain the HEAD/BODY row relation established by
their actual post: if the HEAD has closed its native row, the description
starts separately even when the enclosing column uses a responsive fallback.
This preserves execution boundaries without reproducing all device wrapping.
Markdown exports the logical table or its existing faithful fallback without
copying a second version of the text.

Separate native tables remain separate IR blocks even when adjacent. A `T&` layout restart changes rows within the same table; leading rule-only rows do not hide its boundary.

Rule cells retain their column positions but no printable body. Both layout rules and data rules suppress their payload; source recovery never resurrects that intentionally hidden text. Escaped literal underscores remain ordinary text.

[mandoc tbl(7)](https://mandoc.bsd.lv/man/tbl.7.html) rows become IR tables, including tables nested inside an mdoc literal or unfilled display. ManT retains cell text, left/center/right cell alignment, column spans, row spans, and parsed per-cell bold, italic, and code fonts supplied by libmandoc. Table `center`/`centre` becomes whole-table alignment, independently of a caption's `.ce` and header-cell `c`. The final declared logical column count includes unoccupied trailing columns and layout changes within `T&`; it does not fabricate empty cell owners. Width-aware readers center their chosen content-sized table region, and rules share its endpoints and responsive fallback.

When a table is inside a phrasing owner such as an extended definition label,
its readable cell content and fonts stay in that owner in row order, with
portable cell separation. The formatter's actual entry flush determines
whether preceding text stays on the same row. The first visible cell's
resolved alignment can supply a word separator. The occupied width of that
cell excludes ordinary trailing fill blanks and retains fixed blanks. A tbl
opening rule or device spacing request can close the live row before the first
cell. A cell's pending word-end break and the native row end close an occupied
row only once. Empty data rows retain their own line boundaries. The phrasing
form can simplify grid geometry. A drawn horizontal or vertical rule before
the first visible cell still establishes a word boundary. The first fill pass
counts native numeric padding and measures relative and absolute horizontal
motion, overwritten cells and drawn lines. Ordinary blank-only cells do not
insert a separator before the first printed cell.
The same opening spacing request applies to block tables and can be offset
by an earlier negative `.sp`. Cell execution supplies completed empty rows
independently of the table's final row boundary.

The reading projection can omit `\l` strokes while native acceptance still
accounts for the cells they wrote. A printable stroke can commit a pass before
a pending `\p`. An ordinary drawn space instead acts as a break candidate.
Neither adds author text to a search result. When a table cell overstrikes and
then moves, its alignment uses the native write cursor and the reading text
retains the surviving glyph.

Numeric alignment writes fixed blanks before the cell word. Those slots can
supply an accepted pass before `\p` or be overwritten by the cell's edits.
They carry no authored text. For a word-end marker or a backline whose
replacement must print on the same pass, an ordinary span uses its measured
column width to decide the accepted text. A native no-break field uses the
remaining page width from the cell's actual start. The span's own fill flag
controls that limit even inside a no-fill owner. Other cell edits retain a
responsive paragraph, with wrapping decided by the reading viewport.
Ordinary width folds within an accepted run stay soft even when the same
cell also contains an explicit `\p`. A marker at the start of a word
requests a break at that word's end. The reading projection keeps a device
boundary when crossing it would change which glyph survives or hide an
accepted device-only row.
When a positive motion writes several nonbreaking cells, each native pass
can normalize only its visited prefix. The rest stays fixed for the next
pass, even when ManT stores the motion as a single run.

Phrasing tables share the page's source recovery and work allowance with
block tables. An implicit
`Nm` in a recovered text block uses the enclosing page's executed name.
Cell text is searchable and retains its links. Name and complete-form
queries use independently proved declaration ranges with their original
styles and operand roles.

`box`/`frame`, `doublebox`/`doubleframe`, `allbox`, and the single/double
vertical boundaries declared with `|` are retained as author edge preferences.
CLI and TUI paint them around the final allocated columns, suppressing span
interiors and duplicate coincident grid/rule boundaries. Their gaps and glyphs
can differ from the native device. A spanning cell owns its complete region;
covered columns are not separately printed or searched. Logical spans above
65,535 retain their actual size and use bounded sparse presentation.

An occupied native `w()` slot supplies a soft cell width preference in display
columns. Readers may shrink columns and wrap ordinary cell prose at the actual
viewport; a long unwrapped paragraph does not by itself force the complete
table to stack. Existing sequential mdoc column preferences keep their distinct
placement rules. When such declared-field placement is combined with borders,
readers preserve the outside frame but may simplify interior grid lines; they
do not reinterpret those sequential fields as independent parallel cells.
Author text and hard rows remain authoritative. Frame/grid rails and
whole-table alignment padding do not enter body search, copied labels or link
hit ranges; ordinary structural-indent visual copying keeps its existing
policy. Exact native
column widths, numeric decimal alignment, equal-column sizing, vertical
positioning and the width preference of a never-occupied column are not a
pixel-equivalence contract.

Native layout declarations share owned storage. Lowering allows at most
65,536 derived row-edge copies per document; exceeding that allowance simplifies
the affected table's local edges consistently and emits
`manual.table-layout-reduced`. Outer/default grid facts, cell widths, original
contents and logical topology remain intact. This warning does not claim body
loss. Consumer viewport, padding and dense-column budgets independently select
a source-order fallback that retains every prepared cell.

Cell text passes through the same roff escape decoder as ordinary prose. CVS `mandoc` sends operands of high-level controls to `tbl`, while GNU `tbl` expands its inline man/mdoc language before formatting. ManT makes that divergence explicit: a source-backed `T{`/`T}` block containing only a bounded, self-contained inline macro sequence is parsed as one isolated inline fragment. It therefore preserves source meanings such as `.Fl Fl help` → `--help`, `.Ns` joins, `.Sm` spacing, mdoc enclosures, man font alternation, and typed `Mt`/`UR` links. The fragment never creates document structure, targets, includes, or semantic entries.

This compatibility recovery is deliberately closed. Lexical `\"` and `\#` comments apply first. A native roff request, an unknown or structural macro, an interpolation requiring the original string/register/macro-argument session, a typed parser safety-limit diagnostic, or a bounded-work limit declines the isolated parse. Ordinary recoverable parser warnings do not by themselves reject an otherwise complete inline fragment. In that case native table text is authoritative; if it is unavailable, ManT retains the complete raw tbl operand flow rather than a partial semantic subset. Native requests are still executed or suppressed before that fallback, so `.ll 50n`, `.po 0n`, and `.br` never leak control operands as visible text.

Recovery is transactional at the cell boundary. A complete admitted source fragment commits its formatter state only to that exact parser-marked text-block cell. Its original operand stream must agree with any nonempty native payload; matching presentation alone cannot prove macro execution. The raw fallback applies only to an empty native payload with the same cell-level execution proof. Rejected candidates do not publish their private formatter state or diagnostics. This preserves source-level inline intent where it is provable without turning table recovery into a second document parser.

Optional enrichment shares a page allowance: 4 MiB of scanned source, 4 MiB
of prepared and compared input, 256 candidate attempts, 65,536 output nodes,
and 4 MiB of output strings. Each source fragment is at most 64 KiB; an
oversized fragment declines only that cell, allowing smaller safe neighbors
to use the remaining page allowance. Attempts and copied work remain charged
after a candidate fails or is rejected. Reaching these limits retains complete
finalized native cell payloads and adds one `manual.table-recovery-budget`
warning with no coverage impact. It does not erase an existing content-loss
diagnostic or claim that every temporary native allocation is covered by this
optional allowance.

Finalized native rows, cells and spans remain the table's structural authority.
Ordinary source rows never create extra cells or revive rule and span payloads.
Without source text or a cell-level execution witness, lowering uses only the
owned native payload; a root file's matching line number is not source identity.

## Equations

Display [mandoc eqn(7)](https://mandoc.bsd.lv/man/eqn.7.html) input becomes an
`equation` block with source-neutral mathematical structure and a checked
readable text projection. The producer resolves native boxes into text,
operations, sequences, groups, piles and matrices; parser argument counters
and execution state do not enter IR. Delimiter-selected equations inside prose
remain inline equation nodes between the surrounding words, including when
the opening delimiter starts a new source line. The native producer retains
the executed delimiter origin separately from input-line position. Literal
owners preserve their own hard rows and readable formulas. Configuration-only
`EQ`/`EN` blocks emit no empty equation. The common complete, unquoted GNU
`ldots` macro is projected as `...`; quoted `"ldots"` remains literal text.

Quoted POSIX notation such as `2"^" N` and ordinary `X_ i` spellings stays
literal. Native `2 sup N` and `X sub i` operations become structured scripts.

Vertical piles retain actual row owners. Recovered `pile`, `pile x` and
`pile roman x` inputs become transparent sequences. `pile {}` and
`pile { x }` retain their authored empty or singleton row. For a recovered
`pile x above y`, the unbraced prefix stays inline before a pile containing
the actual `y` row. Matrix columns retain their axis role even when a column
contains an empty or font-wrapped row. This resolution follows the pinned
`eqn.c` row construction and `eqn_html.c` container selection. The readable
projection uses these resolved sequences, with grouping parentheses supplied
by explicit authored groups.

Equation control requests follow native input-line recognition. An `.EN`
embedded after mathematical text on the same line remains equation content.
The resulting atom text and native diagnostics retain that source spelling.

Native `tbl(7)` keeps delimiter-like cell text opaque. ManT decodes that native
word with the ordinary roff escape and font state, preserving its delimiters
and operands. It does not reparse the cell as an isolated equation: the owned
table has no executed `define` or delimiter environment, and source scanning
cannot distinguish ignored or uncalled configuration from executed state.
This preserves the reliable base payload without claiming recovered equation
structure or reporting a content loss. Native equations outside the table
continue to use the page's actual parsed environment.

An authored display is an independent IR block. The terminal reference can
write its equation words into the preceding text buffer; that device behavior
does not determine the display's IR boundary. Regression checks retain the
accepted preceding prose and the owned display separately. Inline equations
continue to occupy their original place among prose words.

Text, search and TUI consumers use the shared readable projection. JSON retains
the mathematical structure, and `mant-codec::math` can encode that structure as
`MathML` Core or a restricted LaTeX body. Markdown defaults to inline/display
LaTeX with reported best effort. `--markdown-math mathml` emits namespaced
inline/display `<math>` elements as single-line raw HTML fragments for viewers
that retain HTML and support MathML. `--markdown-math readable` selects the
shared reading projection. Both mathematical modes share conversion budgets
and loss reporting. Semantic reimport declarations require readable mode.
Renderer configuration and approximation boundaries are
documented in [mant-markdown(7)](mant-markdown.md#mathematical-export).
Each mathematical encoder reports target-format losses separately from the
producer's source diagnostics. Opaque table cells keep the native executed
word payload in the ordinary text path.

MathML follows the native HTML operation relationships using Core-compatible
explicit fences, resolved text styles and Unicode-aware atom roles. Every
stored matrix row is retained, including rows in columns taller than the
first column. This preserves accepted mathematical content through conversion.

Deeply nested equations and document trees are bounded before recursive Rust lowering. The owned native tree stops descending after 256 levels and returns the finite prefix. A separate native construction guard stops input dispatch after a syntax node exceeds 512 parent levels, before finalization and validation; that larger violation returns a whole-document parse error. Native reference renderers reject syntax or equation nesting beyond 256 levels independently of output size. Native tree cleanup is iterative.
Nested native escape arguments are likewise limited to 256 levels; a deeper
suffix is consumed as one rejected escape argument so parsing remains finite
without exposing its control spelling as prose. This actual omission carries
`manual.escape-depth-truncated`; ordinary native warnings do not imply lost
content. The Rust escape scanner has an independent finite work budget and
reports an exhausted scan as `manual.escape-scan-truncated`. A speculative
table recovery publishes this fact only when that cell candidate is accepted;
declined recoveries retain the original cell and do not taint the document.
The retained document carries `manual.syntax-depth-truncated` or
`manual.equation-depth-truncated`, respectively. Both have `content-coverage`
impact, as do the two escape omission reasons, so structured consumers can use the shared `contentComplete=false`
signal without matching diagnostic prose. Cumulative owned-transfer budgets
can instead reject an unsafe parse rather than return a misleading partial tree.

## Diagnostics and Fallback

libmandoc style, warning, error, and unsupported findings become structured document diagnostics with source locations when available. A nonfatal finding does not discard an otherwise useful manual.

Reaching a native input-processing budget emits
`manual.input-processing-limit` with `content-coverage` impact. A safe partial
document can retain rejected callable macros as literal syntax; this is not
complete execution of their generated text or semantic roles. Expansion and
replay limits can also omit an unexecuted suffix. The retained diagnostics
therefore make content and semantic completeness false in derived queries;
ordinary warnings retain their own impact. The classification does not raise
limits or convert a fatal native parse failure into a successful document.

Unknown source macros can be expanded by an earlier `.de` definition. If no visible semantic subtree results, ManT does not invent content. Formatter arguments such as widths, font names, register values, and macro-control tokens are never emitted merely to avoid dropping syntax.

Terminal-unsafe control bytes are masked before native parsing. Roff comments and nodes marked non-printing by libmandoc remain invisible.

## Compatibility Guidance

For manuals intended to work across mandoc, groff, and ManT:

1. Prefer standard [mdoc(7)](https://mandoc.bsd.lv/man/mdoc.7.html) semantic macros or the portable core of [man(7)](https://mandoc.bsd.lv/man/man.7.html).
2. Use `Xr` or `MR` for cross-manual links, `Sx` for mdoc section links, and `Lk`/`UR` for external links.
3. Use `Bl`/`It`, `TP`/`IP`, `Bd`, `EX`/`EE`, `tbl`, and `eqn` only where their retained structure matters.
4. Avoid relying on device geometry, page traps, custom diversions, color, point size, or arbitrary file inclusion.
5. Inspect a concrete normalized outline and its diagnostics with
   `mant --input ./widget.1 --input-format roff --outline --outline-entries all --format json --compact`.

## Upstream References

The upstream references define the source languages; this manual defines ManT's lowering contract:

- [mandoc mdoc(7)](https://mandoc.bsd.lv/man/mdoc.7.html)
- [mandoc man(7)](https://mandoc.bsd.lv/man/man.7.html)
- [mandoc roff(7)](https://mandoc.bsd.lv/man/roff.7.html)
- [mandoc_char(7)](https://mandoc.bsd.lv/man/mandoc_char.7.html)
- [GNU troff manual](https://www.gnu.org/software/groff/manual/groff.html)

The online mandoc manuals and GNU troff manual describe separate implementations;
neither is a promise that every feature exists in the pinned parser or ManT's
lowering. For fixed upstream version evidence use the pinned source and revision manifest above.
An [installed roff(7) manual](man:roff(7)) is a convenient local reading entry,
but its implementation and version depend on the system. It may describe groff,
not mandoc. Some distributions rename mandoc's pages; ManT does not guess those
names or redirect a missing topic to another implementation.

The HTTPS references are typed external links. Include them in an outline with
`--outline-references all --reference-types external`; the default
document/manual filter intentionally excludes them. The See Also links below
instead address shipped Markdown manuals: their `(7)` or `(5)` labels do not
turn them into native manual destinations.

## See Also

[mant(1)](mant.md), [mant-ir(7)](mant-ir.md), [mant-markdown(7)](mant-markdown.md), and [mant-protocol(5)](mant-protocol.md)
