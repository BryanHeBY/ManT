# mant-ir

`mant-ir` defines `ManT`'s normalized, source-neutral document intermediate
representation. Native man/mdoc syntax and Markdown parser events are lowered
into the same owned tree before projection, search, rendering, or interactive
navigation.

Use this crate when an in-process component needs to inspect, transform, index,
or render a document without depending on the parser that produced it. It does
not perform source lookup, parsing, rendering, filesystem access, or process
protocol handling.

## Responsibility boundary

The document IR is **enhanced Markdown after source execution**: a complete
content tree with source-neutral semantics and resolved layout facts. It is
neither a source AST nor an instruction stream, and it is not a screenshot of
one terminal at one width. TUI, CLI text, Markdown export and future HTML/UI
consumers must be able to consume the same document without understanding
roff macros, parser node flags, registers, or native formatter lifetimes.

The boundary has three layers:

| Layer | Owns |
| --- | --- |
| Source producer (`mant-codec`, source AST in `libmandoc-rs`) | Macro expansion, fill modes, fonts, counters, pending rows, native execution and recovery decisions |
| Document IR | Complete paragraphs/code blocks, lists/definitions, tables, mathematical structure, links, anchors, semantic annotations and resolved spacing/origin/alignment facts |
| Consumer | Theme colors, code accents, surfaces, viewport wrapping, clipping, responsive table layout and format-specific export syntax |

A resolved layout fact describes the result, not how to obtain it. Relative
indentation, hard-row alignment, explicit blank rows and shared definition
head/body boundaries are legitimate extensions. Source requests, device
advance operations, parser argument counters, pending execution receipts and
UI-only background-joining instructions are not. Provenance and diagnostics
can describe the source or a reduction, but must not become rendering commands.

Preserve complete content owners. One continuous literal display should become
one `Preformatted`, with internal blank lines, styled inlines and owner-local
row layout. A paragraph request or indentation change inside that display does
not itself create a second code block. Independent displays and real nested
structures retain their boundaries. Consumers must not reconstruct the owner
by joining neighboring fragments or inspecting the original source. Do not
flatten tables, definitions or links merely to make their terminal background
continuous.

Normalized content and optional layout remain distinct. A width-dependent
consumer may translate supported layout facts to its own presentation (for
example, HTML alignment or monospace-relative indentation); it must disclose or
document unsupported preferences rather than inventing lost source text.
Markdown is a checked projection and need not round-trip every enhancement.
No format may reinterpret layout as semantic ownership or change copy/search
text to simulate padding.

### Review checklist for model changes

- Can a Markdown or custom producer construct the same fact without a native
  parser, and can an HTML consumer interpret it without a roff emulator?
- Is the value content, a semantic relationship, resolved layout, provenance,
  or a diagnostic? If it describes a source operation or a pending transition,
  resolve it in the producer instead.
- Does the authoritative tree already express it? Do not add mutable duplicate
  text, parser child counters or a second pre-wrapped body.
- Are naming, nesting, defaults and validation defined in document terms?
  Preserve meaningful distinctions with explicit structures, not native
  sentinels or overloaded flags.
- Verify original text, ownership, links/anchors, row layout and diagnostics
  through JSON round trips and each current consumer. A terminal screenshot
  alone is not model acceptance evidence.
- Change an unreleased wire family deliberately and document migration. Never
  rewrite a frozen schema or weaken an assertion to hide a representation loss.

Formula placement resolves to `Inline::Equation` inside its complete content
owner or `Block::Equation` for a display. An inline delimiter at the start of
an input line still belongs to the surrounding paragraph in filled text.
Native delimiter-origin evidence stays in the source producer and its owned
syntax snapshot. Consumers receive the resolved content relationship.

Formula operands participate in the producer's shared word execution before
their mathematical owner is published. Pending glyphs retain their original
text/link ownership, and source hard rows and blank-word effects are resolved
alongside ordinary prose. A complete accepted formula retains one expression
and its checked readable value. When actual overstrike, rejection or internal
hard rows fragment that owner, the producer retains the accepted reading and
reports semantic coverage. Native word receipts and private occurrence keys
remain within the lowering operation.

Native compatibility is resolved before publication: equation parser counters
become mathematical sequences/groups, not IR fields. A table's optional
`max_alignment_padding_columns` describes a resolved alignment region; its
historical native-device origin does not make it an author-declared width or a
consumer work budget. Removing a field must preserve the actual distinction it
currently carries; a renamed execution field is not a normalized result.

## Model at a glance

```text
ResolvedContent
├── address: DocumentAddress?       registered catalog identity
├── document: Document?             normalized full document
│   ├── meta + diagnostics
│   ├── heading?                    original displayed title inlines
│   ├── blocks                      content before the first heading
│   ├── sections[]                  recursive heading-backed content
│   │   └── blocks[]                paragraphs, lists, definitions, tables, …
│   └── ListItem / DefinitionItem   actual owners inside those blocks
│       └── entry: EntryFacts?      optional facts, never replacement content
│           └─> SemanticIndex       rebuildable entry hierarchy
└── tldr: TldrDocument?             distinct quick-reference channel
```

`Heading.content` preserves the authoritative inline title, including links,
styles, anchors and hard breaks. `Section.heading` is required; its plain label
is derived with `Heading::plain_text()`. A leading Markdown H1 becomes
`Document.heading`, not a duplicate paragraph or metadata title. Native TH/Dt
titles remain bibliographic metadata and do not fabricate displayed headings.
The ordinary immutable/mutable visitors include heading content in source order.

Names and kinds are independent: a `Term` may have exact bound names, while a
native template can have a proved parameter/environment kind but no supported
exact name. `terms` are native displayed content, `forms` reference authored
syntax, and `names` reference selectable spellings; none replaces an owner's
description. Nested entries record content ownership, not automatically a
complete runtime value domain. Configuration keys may describe fields inside
an option's argument. Only explicit `valueDomain` facts make that relationship.

`SemanticIndex::owner_at` maps a semantic outline path back to its exact
original list/definition item, including transparent nested containers and
table cells. This operation-local sidecar is built during the same owner walk,
not reconstructed by matching IDs or names. It does not add rendering facts to
the document, and compact summary traversal does not need to materialize it.

`Block::DefinitionList.declaration_groups` optionally records recovered reading
context: consecutive empty declaration heads followed by one described item.
Each `DeclarationGroup` is a checked half-open range in its containing list.
The last member supplies context, not inherited ownership or proof of aliases;
items, sources, children and value domains remain independent. Whole-document
rendering ignores the annotation. Transformations must rebase complete groups
or drop partial groups when slicing; IR round trips retain the annotation.

The important public families are:

| API | Purpose |
| --- | --- |
| `Document`, `Section`, `Block`, `Inline` | Source-neutral content tree |
| `ColumnPreferences` | Optional table widths, gap and positioning constraints; source interpretation stays in the producer |
| `ListItem`, `DefinitionItem`, `ListKind` | Distinct content shapes, independent of optional semantic annotation |
| `EntryFacts`, `EntryKind`, `NameCase` | Common facts and classification attached through either item's `entry` field |
| `EntryOwner`, `EntryForm`, `EntryContentSlice` | Borrowed content owners and validated final-IR form references, without duplicate bodies |
| `SemanticIndex`, `SemanticEntry`, `EntrySummary` | Rebuildable role-aware hierarchy, authored forms, and compact coverage |
| `DocumentAddress`, `MarkdownOrigin` | Exact identity in `ManT`'s catalog rather than a physical path |
| `NodeId`, `FragmentAlias`, `OutlinePath`, `TextRange` | Normalized local identities, exact source fragments, and coordinates |
| `DocumentIndex` | Immutable lookup sidecar derived from one document |
| `validate_document` | Shared structural invariant checks |
| `DocumentValidation` | One immutable document's index, typed relationship issues and complete invariant findings, reused within an operation |
| `entry_relation_issues`, `EntryRelationIssueKind` | Typed owner-specific relationship failures for producers and evidence consumers; the same policy backs document diagnostics |
| `is_normalized_node_id` | Shared canonical ID grammar, separate from uniqueness and selector reservation |
| `Visit`, `VisitMut` | Exhaustive read-only or mutable traversal |
| `ContentLocation`, `ContentBlockStep`, `EntryOwnerLocationRef` | Checked snapshot-relative heading/content/item positions; explicit mapping from entry-local slices |
| `scan_reference_scope`, `ReferenceScope`, `ReferenceScanLimits` | Bounded borrowed occurrences from original links, independent of semantic discovery |
| `ReferenceWorkBudget`, `reference_form_associations` | One shared work account for scanning and optional validated original-form association |

Reference scans visit authoritative heading and body inlines, preserving empty
labels and repeated destinations. They do not create entries or duplicate form
links. Callbacks borrow reusable position stacks; retaining a position requires
an explicit bounded `ContentLocationRef::to_owned()` operation. Reports distinguish
a complete scan from a work, depth, byte, position or consumer stop. A semantic
owner exposed during traversal means attached facts, not that every field in
those facts has been validated; optional form association checks original slices
atomically under the same work budget. Ordinary overview, section, block and
unannotated item roots do not require a `SemanticIndex`.

Positions describe the currently loaded IR, not source bytes, visible Unicode
scalar offsets or terminal cells. They can be rebuilt after serde but have no
cross-edit stability guarantee. Explanation block positions reuse the same
checked item/cell traversal while remaining relative to their returned block.

`project_content_slice` converts a checked owner-local UTF-8 slice into a
`RootTextRange` within that original inline root. `inline_scalar_len` supplies
the common scalar-counting rule: wrappers and anchors have no width in this
coordinate space, while an authored hard break occupies one position. Queries
and renderers share this conversion without a presentation dependency. It
validates coordinates, not semantic names; a valid slice alone does not prove
that its text is a bound executable name. Display cells and generated padding
are deliberately excluded.

`DocumentMeta::manual_section` is a native manual category such as `1` or
`3p`. A `Section` is a heading-backed content subtree. The names are kept
deliberately separate so consumers cannot confuse storage lookup with
within-document navigation.

## Content and semantic indexes

Layout is source-neutral geometry, not terminal decoration. Signed block
offsets are relative to the actual content parent; compose them once and clamp
only at the displayed leaf. A definition resolves its label/body displacement,
and a paragraph can separately displace continuation lines. Reparent only the
moved root, preserving the descendants' coordinates and source text.

`geometry` supplies the shared small core for display-cell measurement, signed
origin composition, definition run-in width, table outdent preservation and
bounded gap composition. These operations inspect resolved content without
allocating a rendered document. They do not choose a viewport, terminal style
or output format. Display cells are distinct from source bytes and semantic
scalar coordinates; gap request identities are operation-local, not serialized
document identities.

`geometry::block_layout`, `block_layout_mut` and `block_source` provide exhaustive
access to the optional fields on block variants. `geometry::rebase_roots` moves
only the supplied roots between resolved parent origins; descendants, source
spans, continuation offsets and spacing remain unchanged. Source macro/unit
interpretation stays in the producer, not in these helpers.

Block spacing is resolved before IR: zero is tight. Independent explicit gaps
add across transparent containers; repeated projections of one request belong
at only one consumption point. List-item and definition-item absent spacing instead inherits
compactness. Frontends cap a resolved boundary at 4096 rows, without merging
literal blank lines. Visual wrapping never changes source lines or entry facts.

`Block::Table.column_preferences` carries `ColumnPreferences`: preferred content
widths, a default two-cell gap, and optional alignment-region/extra-field constraints.
Generic readers resolve these at the actual viewport; they do not infer native
gap rules from the width count. Empty widths use content-derived layout with the
supplied gap; alignment/extra-field constraints are retained but apply only to
declared-field layout. The codec supplies mdoc's explicit 4/3/1 gap,
256-cell maximum alignment region and ten-cell extra-field content capacity,
excluding any added gap. This region is a resolved historical native-device
preference, not an author-declared limit. Retained trailing spaces occupy the
region and are never clipped. An independent 4096-cell generated-padding budget
falls back to source
order while preserving every prepared and later cell. Cell trees, spans,
reading order and links remain authoritative and are never replaced by a
pre-wrapped second body. JSON uses the closed `columnPreferences` object and
rejects the retired `columnWidths` and `advanceLimitColumns` fields.
Only the complete default is omitted;
zero constraints remain distinct from absence.

`TableCell.break_after` (`breakAfter`) defaults to false. True closes the current
physical data row after that cell, before the next cell. The row may be occupied
by an earlier cell or already exist as an empty structural data row; closing it
adds no body scalar or additional empty row. Navigation-only carrier rows remain
nonprinting. This boundary remains distinct from an inline break's open tail and
an already completed empty row. Producers resolve it; readers consume the fact
without source formatter state.

`Block::Table.alignment` optionally places a content-sized table frame at the
left, center or right of its actual parent content area. It applies to the
complete table, including its horizontal rules, rather than independently
centering rows or changing cell alignment. An absent value retains automatic
flow: an owner-local alignment hint in the final cell may use the remaining
parent width. Explicit `left` instead selects a finite content-sized frame, so
it is distinct from absence and is serialized. Consumers resolve the frame at
their viewport and may stack cells in source order when the frame does not fit;
the preference does not create padding text, alter ownership or fix a device
width in the document.

`Block::Table.column_count` (`columnCount`) optionally preserves the table's
logical column range, including unoccupied trailing columns and the extent of
a rule-only table. It is a positive count, not a preferred display width, and
must cover every cell span and layout-rule column. Absence derives the range
from those rows. Large counts must not cause dense allocations:
`TableGrid::with_column_count` keeps storage proportional to original cells,
and `bounded_table_rows_with_column_count` uses sparse plans beyond 256 columns.
Neither fact duplicates empty cell owners. These optional fields join the
v0.13 contract; published v0.12 remains unchanged.

`Table.borders: TableBorders` records author-specified outside and grid edges.
Its optional `outer`, `inner_rows` and `inner_columns` strokes are `single` or
`double`; an empty object is omitted. `TableRow.column_borders` adds ordered,
unique row-local edges at logical boundaries `0..=columnCount`, including the
outside edges. A coincident local/default edge uses the stronger stroke.
Consumers suppress grid edges inside horizontal or vertical spans using the
table topology. Existing authored rule rows and rule cells remain distinct;
grid preferences must not duplicate those lines. None of these preferences
chooses colors, line-drawing glyphs, terminal cell widths or fixed coordinates.
Missing trailing columns and very large counts must not expand border facts
into dense cells or unbounded generated output.

`TableCell.preferred_width_columns` (`preferredWidthColumns`) is a positive
soft preferred content width, independently of the authoritative cell blocks.
Unlike `ColumnPreferences.widths`, it does not select declared-field placement
or a fixed capacity. A reader may narrow the column and visually wrap ordinary
prose before resorting to source-order stacking. Geometry helper
`allocate_table_columns` distributes the available content area, excluding
outside borders, with an eight-cell soft minimum or the column's shorter
preferred width. It accepts at most 256 dense columns and a 4096-cell gap
budget; work stays bounded independently of the numeric viewport width.
Whole-table alignment places the final frame after this responsive allocation.
`rowSpan` counts data rows, including explicit empty continuation cells;
standalone rule rows and navigation-only carriers do not consume the span.
The owner remains top-aligned
with one content tree, and covered rows suppress intersecting grid segments.
Both `TableCell` spans use positive u32 ranges in v0.13, preserving
topology beyond 65535 without saturating later cell positions. A row's complete
logical column range must also fit u32; serde and document validation reject
overflow before platform-sized position arithmetic can hide it. Sparse plans
retain each original cell once and do not allocate covered columns or rows.
Global border preferences alone create no data rows: navigation-only carriers
remain transparent, while a row-local authored column edge is physical output.

### Mathematical expressions

`EquationExpression` contains mathematical text, operations, sequences, groups,
piles and matrices. Producers resolve native counters into scope boundaries;
readers never replay parser rules. A `Group` establishes an operation boundary,
not visible parentheses. Independently authored `left` and `right` fences remain
literal content, including one-sided and explicitly empty fences.

`EquationKind::Text` is one mathematical atom. Its optional `atomRole` is
`identifier`, `number`, `operator`, `function`, `literal` or the omitted default
`unknown`. Roles are independent from font. Roman text alone does not prove a
function, and a literal atom is not automatically ordinary prose or a `MathML`
`mtext`. Producers retain proven token identity before source execution erases
it. Consumers do not run macro or symbol lookup on the stored spelling.

`font` selects mathematical text presentation and is inherited by descendant
atoms that select `None`. Fences, accents and generated operation glyphs keep
their own mathematical glyph behavior. This field does not select one uniform
font for every glyph of a composed expression. Target encoders document any
unsupported text font and report it separately from source diagnostics.

`EquationKind::Opaque` explicitly retains readable content whose internal
mathematical structure is unavailable. `operand_scope` preserves its atomic or
compound operand boundary independently from why the structure is missing.
An opaque fraction-like string is not a parsed fraction and must not be
reinterpreted as trusted TeX. Source reductions carry diagnostics separately.

`operator` names fractions, roots, scripts and limits. `operation_view()` gives
checked, named borrowed operands without flattening their original group, font
or fence wrappers. Scripts remain distinct from upper/lower limits. Exact
`top`/`bottom` strings are authoritative. `top_decoration()` and
`bottom_decoration()` expose recognized accent meanings plus the original
symbol, or `Custom`, without storing a second editable representation.
The shared reading spells a standard underline as `_` and a custom lower
decoration as ` _ (symbol)`. An explicitly empty lower decoration adds no
glyph. Exact stored symbols remain available to mathematical encoders.

`Pile` owns actual vertical rows. The roff producer resolves a recovered pile
with no row structure into a `Sequence`. If an unbraced inline prefix precedes
actual rows, a sequence owns that prefix followed by a pile of those rows.
Matrix columns retain their separate axis role, including empty and
font-wrapped rows. These resolved owners apply to every consumer.

Matrices retain column order, including columns with unequal row counts.
`matrix_view()` borrows the original columns group, piles and expression rows.
Axis fonts remain available, and individual rows retain their own fences and
decorations. A columns group or whole column with a fence or decoration is not
transparent row-major layout. The view returns `None` and the readable fallback
visits original operands, preserving those symbols instead of discarding them
or repeating them per cell. Alternative recovered operands remain
owned children even when the standard matrix view is unavailable. The view
checks at most 65,536 stored headers and never expands missing rectangular
cells. Consumers budget any row-major expansion independently.

`validate_shallow()` checks a node's payload, role, scope and exact operation
arity without recursively visiting its children. Deserialization applies these
same local rules once per node, and JSON Schema advertises their expressible
conditions. `validate(EquationValidationLimits)` additionally walks the complete
tree iteratively. Defaults are 65,536 nodes, depth 256 (root depth one), and
4 MiB of total stored UTF-8 atom, opaque, fence and decoration bytes. It does not
generate text, expand a matrix or copy the tree. Aggregate limits are a bounded
validation policy, not mathematical content or a promise that a JSON reader
accepts every such depth. Formula block and inline decoding checks the shared
readable cache after bounded validation, including formulas embedded directly
inside excerpts and explanation forms rather than a full document envelope.
At that decoding boundary, an exact legacy cache that collapsed every lower
decoration to `_` is normalized to the current reading. Other cache mismatches
are rejected. `validate_projection()` keeps strict canonical-cache validation
for independently constructed in-memory expressions.

`validate_with_report(EquationValidationLimits)` returns the result and consumed
work from that same traversal. The report counts entered nodes, checked UTF-8
field lengths and the deepest entered node on success and failure. A depth or
shape failure includes its entered node. A byte failure includes the complete
length of the violating field. A node-limit failure stops before entering the
next node. These transient operation counts let consumers charge failed
attempts against cumulative work budgets.

`readable_text()` supplies one shared reading projection for text consumers.
Structured math-capable output uses the expression tree directly. Encoders
distinguish source coverage findings from target-format conversion losses.

In 0.13, equation enums began using kebab-case, `EquationOperator` replaced
`EquationPosition`, and parser counters/`summarizedOperandGroup` were retired.
The v0.14 model adds atom roles and explicit opaque content, checks node
combinations and operation arity, and removes the former bare `size` field.
That number combined allocation defaults and native size selections, with
relative syntax already conflated. Native `EquationBox.size` keeps
the original evidence. Producer diagnostics disclose unsupported selections
instead of forwarding an unexecuted request as IR geometry. Frozen v0.13 and
older wire snapshots remain unchanged.

Literal rows are content: an explicit empty text row in `Preformatted` is
different from an anchor-only block and ends the preceding gap boundary.
Frontends retain leading, trailing and entirely blank literal rows. For a
multi-line definition term, run-in fitting measures the final open label row,
not the longest earlier row; explicit hard breaks close that row.

Those rows are the producer's published reading content. The roff codec's
documented single-initial-empty-row normalization runs on complete independent
owners before entry identification and public positions, without changing this
model. Consumers do not trim again; Markdown-authored code remains literal.

`InlineLayout` belongs to a paragraph, preformatted block, heading or definition
term. Its sparse `RowLayoutHint` combines a common signed origin correction,
an optional first-visual-only correction and viewport-relative `TextAlignment`.
`RowLayoutHint::resolve()` keeps first and soft-wrap origins distinct;
`InlineLayout::row_layout()` returns all preferences for a logical hard row.
Alignment is applied after wrapping, with left placement when no viewport is
known. Hints on empty or open tail positions create no text or clickable cells.
Strong, emphasis and link wrappers share the owner's row coordinates.

Version `0.13.0` adds public `first_line_indent_columns` and `alignment` fields
to `RowLayoutHint`. Update existing Rust literals with explicit values or
`..Default::default()`. The published `0.12.0` contract remains frozen; native
wire consumers use the corresponding `mant.document/v0.15` family rather than
mixing version markers. Authoritative content, pure `LineBreak {}` and semantic
binding coordinates remain unchanged.

`DocumentIndex` addresses content nodes. `SemanticIndex` separately groups
identified content owners into commands, parameter families, configuration keys,
variables, values, and terms. A semantic entry keeps exact selectable names,
complete authored forms, explicit alias groups and same-document alias relations,
linked-document destinations, and nested ownership; it does not
replace or merge their original content. Unannotated list and definition items,
including those in table cells, are transparent to direct-child discovery;
annotated owners establish a boundary even when their forms or names are invalid.

Build both indexes and run shared validation after obtaining a document from
`mant-engine` or another trusted producer:

```rust
use mant_ir::{Document, DocumentIndex, SemanticIndex, validate_document};

fn inspect(document: &Document) {
    let content = DocumentIndex::build(document);
    let semantics = SemanticIndex::build(document);
    println!("{} addressable identities", content.iter().count());

    for entry in semantics.root() {
        println!("{}: {:?}", entry.id, entry.names);
        assert!(content.get(&entry.id).is_some());
        for target in &entry.document_targets {
            println!("  linked document: {:?}", target.reference);
        }
    }

    for diagnostic in validate_document(document) {
        eprintln!("{}", diagnostic.message);
    }
}
```

Entries owned by a heading are available through `SemanticIndex::section`.
Nested entries remain under their parent `SemanticEntry`; callers should not
flatten that hierarchy when ownership affects interpretation.

Every `Diagnostic` carries a required `DiagnosticImpact`, independently of
severity and optional producer-defined codes. Rejected semantic declarations
or incomplete facts use `SemanticCoverage`; ordinary findings use `None`.
`semantics_complete` reads these effects directly, so custom producers need no
shared code naming convention. Preserve findings returned by IR validation.
Missing or unknown wire impacts are rejected rather than defaulting to complete.
This is validation coverage, not a guarantee of exhaustive discovery or fidelity.

### Construct either owner without changing content

This complete example starts with an ordinary item, adds facts to an identical
copy, and then constructs a distinct term-and-description item. Annotation does
not convert one shape into the other. A native or custom producer must record
known forms explicitly; missing forms never imply “use the terms”.

```rust
use mant_ir::{
    Block, DefinitionItem, DefinitionLayout, EntryContentSlice, EntryFacts,
    EntryForm, EntryInlineRoot, EntryKind, EntryNameBinding, EntryNameEvidence,
    EntryOwner, HeadBodyRelation, Inline, InlineLayout, LayoutHint, ListItem, NameCase,
};

fn facts(form: EntryForm) -> EntryFacts {
    EntryFacts {
        id: "command-run".into(), kind: EntryKind::Command,
        case: NameCase::Sensitive, names: vec!["run".into()],
        forms: vec![form.clone()],
        name_bindings: vec![EntryNameBinding {
            name: 0, evidence: EntryNameEvidence::Declared,
            occurrences: vec![form],
        }],
        alias_groups: Vec::new(), alias_of: None, value_domain: None,
    }
}
fn paragraph(children: Vec<Inline>) -> Block {
    Block::Paragraph {
        children, inline_layout: InlineLayout::default(),
        layout: LayoutHint::default(), source: None,
    }
}

// 1. Ordinary content is useful on its own, with no semantic owner.
let ordinary = ListItem {
    layout: mant_ir::ListItemLayout::default(),
    source: None, entry: None,
    blocks: vec![paragraph(vec![
        Inline::Code { value: "run".into() },
        Inline::Text { value: ": Start the task.".into() },
    ])],
};
assert!(EntryOwner::List(&ordinary).facts().is_none());

// 2. The same blocks, with an explicit reference to only their displayed name.
let mut annotated = ordinary.clone();
annotated.entry = Some(facts(EntryForm { parts: vec![EntryContentSlice {
    root: EntryInlineRoot::Block { index: 0 }, path: vec![0], bytes: None,
}] }));
assert_eq!(ordinary.blocks, annotated.blocks);
assert_eq!(EntryOwner::List(&annotated).validated_names().unwrap(), ["run"]);

// 3. A source-neutral definition owns actual terms and a separate description.
// This is an alternative owner, not another node with the same ID in one tree.
let definition = DefinitionItem {
    head_body_relation: HeadBodyRelation::Separate,
    source: None, layout: DefinitionLayout::default(),
    terms: vec![vec![Inline::Code { value: "run".into() }].into()],
    description: vec![paragraph(vec![Inline::Text {
        value: "Start the task.".into(),
    }])],
    entry: Some(facts(EntryForm::term(0))),
};
assert_eq!(EntryOwner::Definition(&definition).validated_names().unwrap(), ["run"]);
assert!(EntryOwner::Definition(&definition).forms().is_some());
```

`source: None` here denotes synthetic content. Parsers retain the original item
span, not the first surviving block after removing annotations. References bind
to the final owned content; complete term forms borrow the original inlines.
Invalid forms and invalid names are independent findings: neither deletes the
owner or its nested entries. Validate the completed document before consumption.

## Typed links and the document graph

`Inline::Link` carries a closed `LinkTarget` rather than an unclassified URL
string. `Section` targets stay inside the current document. `Document` and
`Manual` targets are logical cross-document edges that a resolver may follow
under explicit bounds. `External` and `Email` targets are host actions and must
not expand a documentation scope.

The IR intentionally does not resolve those edges. A `Document` target needs
the referring `DocumentAddress` so `mant-engine` can keep relative links inside
their registered source; a `Manual` target still requires catalog lookup and
explicit ambiguity handling. Renderers that cannot activate a target should
preserve the link's visible children.

`LinkTarget::from_uri` and `LinkTarget::to_uri` share the single-pass URI boundary
used by Markdown and reference copying. Display labels are not link addresses:
serialization restores the equivalent `.md` suffix, encodes decoded components,
and distinguishes a manual topic containing parentheses from an explicit section.
Relative document addresses still refer to the original source namespace, not an
absolute catalog identity. Unrepresentable targets return `None` instead of a
modified destination; parsing preserves invalid input for ordinary IR diagnostics.
These helpers neither resolve a target nor authorize opening it.

`DocumentReference` is the document/manual subset shared by independent
entry-set relationships and scope traversal. It is not a second visible-link
store. `scan_navigation_scope` traverses original heading/body content under
one `ReferenceWorkBudget`, emitting selected link occurrences, optional exact
targets and independent entry-set relations. `ContentLocation` resolves original
inline paths; `ContentReveal` can also identify zero-width destinations without
pretending they are readable semantic entries. Consumers charge optional labels,
associations and materialization before copying, and must not report incomplete
scans as complete inventories. No visitor opens files or activates links.

`NodeId` is always the normalized internal identity used by indexes and typed
local links. A document root, section, or inline anchor may additionally carry
exact `FragmentAlias` values contributed by source syntax such as mdoc `.Tg`
or a Markdown heading ID. Those aliases preserve external deep links without
weakening the normalized-ID invariant. `DocumentIndex::fragment_target`
resolves either form only when it identifies one canonical target.
Inline anchors may additionally retain the `SourceSpan` of their addressable
owner. That provenance identifies the paragraph, definition, item, or cell to
which a zero-width destination belongs even when the anchor is physically
nested inside a descendant inline sequence.

### Discontiguous external references (unreleased 0.15)

A producer publishes one primary `Inline::Link` per supported authored
external reference. When independently owned text survives between parts of
its visible label, the remaining parts are `Inline::ExternalLinkContinuation`
nodes with the same external destination. They retain text, styling and native
activation but do not add occurrences to inventory, graph edges or pages.
A continuation's optional wire `owner` addresses the exact primary in the
original whole-document snapshot. On the full document, require that position
to resolve to a primary link with the same valid external target before
activation. Older unbound fragments or a failed resolution retain visible
content but are diagnosed as unproven and are not clickable. An excerpt may
retain the original owner coordinate without including it; do not rebase it or
treat the excerpt alone as proof.

Do not infer a continuation from equal URIs: separate source links to the
same URI are still separate primary nodes.

Portable Markdown has no discontiguous link label. Export the primary link
and preserve the continuation's visible content and styling without a second
link wrapper. JSON keeps both activation regions; older released protocol
snapshots are unchanged.

## Stability boundary

`TableGrid` places table cells in logical columns without allocating by span
width. It is shared by CLI and TUI table projection; bounded slot expansion
retains empty covered columns instead of shifting later cells to the left.

This is a typed Rust library contract for trusted in-process components. Its
Serde representation supports projections and tests, but serializing an IR
type directly does not create a stable process protocol. External consumers
should use `mant-protocol`, whose envelopes carry explicit schema identifiers
and compatibility rules.

Versioned CLI JSON contracts and compact MCP query projections live in
[`mant-protocol`](https://crates.io/crates/mant-protocol).
[`mant-codec`](https://crates.io/crates/mant-codec) owns parsing and document
encoding, [`mant-loader`](https://crates.io/crates/mant-loader) acquires local
content, [`mant-query`](https://crates.io/crates/mant-query) queries existing IR,
and [`mant-render`](https://crates.io/crates/mant-render) formats results.
[`mant-engine`](https://crates.io/crates/mant-engine) composes loading and queries.
The complete node and stability reference is
[`mant-ir(7)`](https://github.com/BryanHeBY/ManT/blob/main/docs/manuals/mant-ir.md).
Compatibility and migration notes are recorded in the
[crate changelog](https://github.com/BryanHeBY/ManT/blob/main/CHANGELOG.md).

## License

Apache-2.0.
