# Crate compatibility changelog

This changelog records public API, semantic-compatibility, migration notes,
and notable performance improvements for ManT's independently versioned Rust
crates. Routine internal refactors and tests are omitted unless they change an
observable contract. Product-level features, installers, and native artifacts
remain documented in the curated
[GitHub Releases](https://github.com/BryanHeBY/ManT/releases).

Version `0.9.0` was the final lockstep publication. Later entries name the
affected crate and version explicitly; absence of a crate from an entry means
that crate was not published for that change.

## Unreleased

### mant-render

- Omit generated definition-list padding when a hard break ends the shared
  body row before any visible content. Preserve authored whitespace and
  subsequent rows in text and TUI output.
- Keep the outline-path emphasis in Markdown excerpts for sections with empty
  headings. Preserve trailing whitespace outside the emphasis.
- Render multiline outline labels on one line in text and Markdown query
  reports. Exported Markdown outlines keep entries under their original
  sections, and selected document content retains its hard breaks.

### libmandoc-rs

- Keep empty tbl text blocks as valid vertical span owners. Parsing and
  rendering a spanning table preserve surrounding content and distinguish a
  cell with no text from a cell containing an empty input row.
- Capture native diagnostic codes and positions separately from display text.
  Path spelling no longer changes completeness findings, and Unix path bytes
  outside UTF-8 no longer prevent loading recoverable manual pages.
- Resolve strict Unix include roots consistently across relative and absolute
  source labels while preserving the approved directory boundary.
- The 0.15 Rust AST exposes the executed first IP operand's number-register
  provenance through `NodeFlags::ip_incremented_register`. Initialize it
  explicitly or use `..NodeFlags::default()` in exhaustive flag literals.
- Expose `NodeFlags::authored_tag` for a validated mdoc `Tg` target. The flag
  follows the native ID when validation moves it to its final owner. Existing
  serialized ASTs default the flag to `false`.
- Expose `Node::inline_invocation` for executed `Dv`, `Er`, `Ev`, and `Va`
  nodes reopened at punctuation. The identity is parse-local. Older
  serialized nodes default the field to `None`.
- Expose `NodeFlags::table_leading_space` for a tbl start that requests
  leading device spacing. Older serialized ASTs default it to `false`.
- Expose `TableColumnMetrics::motion_argument()` for native motion lengths
  and optional drawing glyphs.

### mant-codec

- Preserve the live cursor when a word retreats over unprinted source cells.
  Keep gap positioning separate from word scalars so accepted rows and
  surviving link labels follow the terminal field. Transfer already printed
  advances without duplication, and print trailing advances only when later
  ink accepts them. Preserve leading motion on resumed hard rows.
- Preserve literal row origins when a native retreat crosses the field origin.
  Keep surviving underline strokes on definition rows that the device closes.
- Preserve authored no-fill row boundaries before invisible mdoc nodes,
  including explicit targets that validation moves to a visible operand.
- Keep nested mdoc enclosure operands from changing an outer option's
  declaration scope. Recognize independent options with executed argument
  or path values after a numeric comparison.
- Keep the surviving glyphs, link labels, printed spaces and hard rows from
  accepted roff fields after horizontal motion. Run-in definition labels and
  bodies retain the order painted by the shared field.
- Preserve hard rows and clickable labels when a run-in definition body
  overwrites part of its label's terminal field. Keep generated padding at
  its actual position so it cannot split an otherwise joined word.
- Recognize paired Unicode angle delimiters in native flag values and retain
  complete signatures and independent aliases after numeric comparisons.
- Resolve declaration aliases at native parameter boundaries, including
  native enclosure events, literal brackets, tight separators and split
  relative paths. Keep independent options discoverable and exclude grouped
  alternatives and multiword explanations from direct declarations.
- Keep the accepted space count and surviving links when a word-end marker
  is followed by a continuation, horizontal move, or breakpoint. Appended
  font runs preserve earlier overprint coverage.
- Keep native punctuation inside flag assignments, distinguish comparisons
  from grouped values, and recognize adjacent typed fragments of dotted paths.
- Preserve the native row and word gap when a roff word-end marker follows
  buffered whitespace. Order surviving overstruck glyphs within an accepted
  field by their final columns, including styles, links and search positions.
- Keep independently authored mdoc option names after a complete value.
  Recognize grouped values and split path operands without promoting detached
  explanatory words to signatures.
- Carry a proved native cursor across an invisible control tail. Automatic
  spacing that traverses that tail can no longer introduce a hard line.
- Preserve complete native flag spellings such as `-std=c++17` and recognize
  connectors on adjacent typed operands without absorbing explanatory words.
- Keep an earlier native glyph cover when replay repositions the surviving
  styled suffix, including its printed separator and search range.
- Preserve an accepted hard line before a replayed word whose native font
  decoration precedes its first visible glyph.
- Validate native assignment connectors within the same argument group.
  Recognize typed address and path fragments while keeping explanations
  out of exact signatures.
- Preserve accepted hard rows and surviving link labels across late roff
  rewinds, including boundaries with deferred blanks and font decoration.
- Keep subsection whitespace and its references on an already published
  hanging paragraph's row. Preserve Unicode whitespace accepted by the
  formatter.
- Recognize touching native path fragments and literal alternatives in
  complete option signatures. Keep detached explanatory notes out of
  exact entry queries.
- Keep the space before a surviving glyph when the original word is
  overprinted. Keep editable word breaks live through tight entry and
  font-only escapes, preserving the surviving link's source.
- Accept balanced option suffixes with complete argument evidence across
  literal and native delimiters. Require touching fragments for dotted
  values and accept punctuation-only native paths.
- Keep both authored blank labels when a man subsection closes the
  preceding body's row, including when the heading has no other text.
- Keep accepted glyphs, hard rows and link ranges when roff horizontal motion
  crosses an earlier slot or generated word separator. Retain styled,
  linked subsection padding on its accepted row after terminal overprinting.
- Recognize native mdoc path operands and dotted values in exact option
  signatures. Keep detached explanatory parentheses out of the signature and
  preserve the original owner and its short-name targets.
- Keep glyph sources and styles available until native word writes settle.
  A later overwrite can reveal earlier glyphs through backspaces, word-end
  markers and horizontal advances while preserving link ranges and names.
  Large device-only advances retain an editable suffix across later words.
  Consecutive word-end markers retain the earlier word's editable cells.
  A row closed at a subsection boundary stays with its original owner.
  Replaying an omitted separator preserves the accepted glyphs and hard
  rows on either side, including beside links and definition labels.
  An empty man section heading retains its identity and only adds spacing
  that the formatter actually produces.
  Field spacing persists across consecutive headings and empty native tags
  until a real device endline. A marker before a discretionary break can
  retain a pending zero-advance glyph across native word boundaries. The
  accepted row determines whether an overstrike covers the glyph and its
  link. A later operand can consume the last breakable blank before a
  marker closes its pass. Subsection padding accepted on the preceding row
  adds no heading row.
- Keep a zero-advance glyph and its link when a later backspace prints on
  another row. Resolve covered cells through the same accepted pass after
  a proved local rewind, and retain buffered input after a cursor-only move.
- Move live padding before a man subsection into its accepted reading row,
  preserving authored fixed spaces and independently completed blank rows.
  Close emphasis in Markdown excerpt paths before authored trailing spaces.
- Keep literal and macro-generated argument groups equivalent in mdoc
  command lists, including balanced brackets across text fragments of a
  single parameter.
  Native pipes between independent invocations still suppress standalone
  names. Adjacent native parameter fragments provide the same bracket
  evidence to invocation and comma-alias recognition.
  Inner native enclosures keep their bracket evidence local, including
  quoted arguments and independently declared aliases after an enclosure.
  An authored closer after the native BODY can pair with its BLOCK's
  leading delimiter. A run of attached closers can complete one parameter.
  Pair authored delimiters across nested BODY entry and exit, preserving
  independent comma aliases even when a neighboring pipeline is unnameable.
- Expose both the short option name and its full invocation when an executed
  literal equals sign joins the option to a complete proved right-hand side.
  Keep wrapped and compound parameters intact and leave trailing prose or
  unrelated links outside the queryable signature.
- Keep page-wide table occurrence numbers in column display audit records.
  Preserve provable missing-row bounds when exact alignment exceeds its
  budget, and reject duplicate display identities in audit input.
- Resolve tbl word-end marks against the native accepted cell range.
  Horizontal advances retain exactly the part of a compressed run reached
  by the field scan, preventing both rejected text and extra empty rows.
  Word-end requests place the break at the accepted position inside a cell,
  including when a pending backstep consumes one of several spaces.
- Keep source glyphs, links and accepted separators accurate through
  successive roff word overwrites. A word-end request in a table stays
  with the word that executes it, including after a width-only fold.
- Recognize complete compound `Nm` names in command directories and
  quoted operands inside option groups. A pipeline between independent
  invocations no longer supplies an entry name for its left operand.
- The 0.15 roff APIs use `libmandoc-rs` 0.15. Preserve literal numeric
  definitions when a discarded macro argument performed the register increment.
- Keep compact mdoc displays on a separate row from the definition label
  when the native display entry closes the label's row.
- Keep mdoc displays after `El` in their parsed container, so they stay out
  of the preceding item's explanation and excerpt.
- Execute the implicit word keep of mdoc system-name macros in prose and
  displays, preserving words protected by the native nonbreaking space.
- Resolve short relative rewinds, pending word gaps and generated enclosure
  delimiters from their accepted native writes. Preserve the source link of
  a surviving glyph even when another link has the same label.
- Keep ordinary wrapping in edited tbl cells responsive. Use the native
  field width when it determines a hard break or which glyph survives.
  An explicit word-end break no longer hardens the rest of a wrapped cell.
- Bind the complete leading mdoc program or command in definition heads.
  Parenthesized operands stay in the form, and unrelated groups no longer
  determine whether assignments and independent names can be queried.
- Require invocation evidence for program names followed by descriptive
  text. Keep independent declarations queryable at their own ranges and
  reject option spellings glued from multiple native flag invocations.
- Keep each surviving glyph's style, link, and declaration identity when
  native writes retreat into a preceding word. Function punctuation takes
  part in the same write order.
- Preserve source order and spacing around relative indent continuations
  of numbered man list items.
- Publish valid single-mailbox `mailto:` links from roff as email references
  so the labels remain clickable through Markdown export and readback.
- Decode named Unicode and numbered roff escapes to the same HTML attribute
  codepoints when they spell the same link destination.
- Preserve per-term option and argument evidence across man `TP` and
  `TQ`, and bind `OP` names only from complete executed keys.
- Bind supported mdoc errors, constants, variables and function names to their
  original definition heads. Complex declarators keep their complete readable
  form and description.
- Bind each independent mdoc variable or function in a combined definition.
  Keep constants in an explicitly separated argument tail out of the names.
- Bind mixed mdoc subjects in source order. Keep an explicitly delimited
  argument tail out of the name index across mixed prefixes and enclosures.
- Bind parallel mdoc fields to their shared description. Track argument
  tails through constants without queryable names and through complete
  custom enclosure delimiters.
- Bind numbered BSD error names and annotated constants at their exact
  ranges. Keep types, descriptions and unproved enclosed arguments out
  of direct definition results.
- Keep the subject of a BSD constant declaration when a complete
  parenthetical note follows it. Preserve parameter scope across ordinary
  annotations and require a visible word boundary around each bound name.
- Keep BSD declaration names when native punctuation splits an invocation
  across multiple AST nodes. Preserve variable names before complete
  parenthetical notes and use the executed glyphs to distinguish a visible
  enclosure from text glued to the name.
- Use accepted `Ev` operands to distinguish an environment name, its value,
  and its annotation. Retain declaration names through nested `Eo`/`Ec`
  annotations with matching visible marks and native bodies.
- Preserve overwritten glyph and link ownership when another roff word
  appends an editable break marker. Keep the hard rows accepted by the same
  field in text, Markdown readback, search and the reader. Resolve coverage
  from consecutive backspaces across invisible controls on a proved pass.
- Keep complete mdoc flag assignments with comparison signs, literal
  connectors before enclosure closers, path roots, MIME parameters and
  globs. Keep relative paths after explanatory text from extending the
  preceding word's declaration proof.
- Keep link labels, addresses, and styled descriptions in their executed
  declaration operands. Their punctuation cannot introduce extra names.
- Preserve the exact fragment of an argument-less mdoc `Tg` when a user
  macro emits it and its target at the same source position.
- Preserve author fragments through native validation rewrites and retain
  structural targets inside extended definition heads.
- Place column paragraph and display targets at their native cell positions.
  Keep separate canonical IDs for repeated tags, including already-normalized
  author aliases.
- Publish display BODY targets after authored opening punctuation. Keep
  independent destinations when parent and child structures use the same tag.
- Keep native column display row closures with or without zero-width targets.
  Markdown table fences reuse already completed gaps between data rows.
- Keep native tbl cell text and formatter effects inside extended definition
  labels. Visible searches respect the boundary between a tight list label
  and a nested list or Markdown code fence.
- Read environment aliases from executed operands. Balanced templates,
  assignment values and unrelated operands cannot publish their inner words
  as names. Internal font changes preserve the complete proved name.
- Project native column display origins once and retain separately executed
  spacing even when a display starts in the first field.
- Resolve `Sx` through validated heading destinations and authored phrases,
  including headings whose macros generate different display text.
- Use pinned HTML escape validation for link destinations. Invalid escapes
  preserve pending destination skips, and terminal-only glyph recovery does
  not add characters to an address.
- Preserve row boundaries and source-backed cell content in extended
  definition labels. Cell text remains visible without publishing aliases.
- Bind independent environment operands joined by an authored `No or`.
  Restrict exact form matches when another operand is glued to the subject.
- Preserve formulas, links and original label spelling in ordinal-shaped
  definitions. Export wide ordered lists with portable continuation markers
  or explicit number labels when the opening marker exceeds nine digits.
- Retain literal angle brackets in native link addresses and recognize exact
  validator-approved section tags containing punctuation.
- Preserve styled declaration operands beside table cells and keep proved
  names when an unrelated operand prevents a complete form match.
- Preserve the first visible table cell's word boundary, explicit definition
  head spacing and the original page name in recovered table text blocks.
- Keep independently executed rows, table cells and fixed blanks in ordinal
  labels. Preserve nonconsecutive visible ordinals in Markdown and emit
  semantic declarations only for list forms the reader can reconstruct.
- Resolve punctuated multiword section references to unique authored targets.
  Report uncertain source labels separately from structural audit violations.
- Preserve independent paragraph, term and section destinations when they
  share an authored tag. An ambiguous `Sx` keeps its rendered label and
  reports an unresolved destination.
- Report incomplete option-list inference for leading code terms in manual
  and document links, using the same grammar as bare code terms.
- Preserve tbl row breaks and the first cell's word boundary beside an
  occupied definition label. Keep declarations inside table-bearing
  annotations out of the name index.
- Preserve proved environment names on either side of a top-level delimiter
  and keep native punctuation flags before an independent typed operand.
- Retain quoted leading blanks in authored ordinal labels when replacing the
  label with an ordered marker would change the layout.
- Keep trailing ASCII spaces in authored definition labels while aligning the
  shared description from the printable label end. CLI, TUI and Markdown
  use this reading rule for separated, indented fields.
- Use tbl's painted rules, numeric padding and measured horizontal motion to
  preserve word boundaries. Retain opening spacing and completed cell rows
  in phrasing and block tables.
- Keep an independently separated declaration in its original definition
  when a table and an enclosure also appear in the label. Keep cell text and
  unsupported connectors out of the name index.
- Recover independently delimited command and function subjects after a
  weak prefix. Keep punctuation inside a single prose operand from starting
  a new declaration.
- Account for tbl cursor retreats, absolute motion, and drawn lines when
  measuring the first printed field. Unprinted cells do not add a word
  separator, and completed empty rows keep their native count.
- Keep the author words after a drawn line and a native word-end break.
  Preserve table word boundaries when overstrike, cursor movement, or a
  drawn stroke in an earlier cell affects the first printed field.
- Use the same native write order for word-end breaks in prose and table
  cells. Preserve surviving styled text, source word boundaries, and the
  completed rows of inline tables in definition labels.
- Keep the editable native field across formatter words. Apply drawings,
  cursor moves, numeric table padding and overstrikes before accepting a
  word-end break. Preserve the surviving links and combining marks.
- Keep blank overstrikes in the active native field across operands.
  Preserve word boundaries across continued source lines, and apply the
  same overwrite rules to prose and table cells before publishing links.
- Keep overwritten source glyphs and their link labels available while an
  exact native slot suffix remains editable. A later trim can expose an
  earlier glyph. Measure roff table breakpoints in source order with
  zero-advance escapes, and replay blank overstrikes in table cells.
- Keep surviving bold glyphs, generated flag dashes and word separators
  through native field edits. Measure the raw spelling of overstrike
  operands before committing table rows.
- Bind independent native declaration groups across accepted delimiters.
  Punctuation inside an operand or attached to a name cannot start another
  group.
- Recognize mixed declarations with their full grammars and parent context.
  Retain address-family values, compound command names, option aliases and
  environment names, with explicit coverage diagnostics at the name limit.
- Keep option choices and command operands searchable in their original
  definitions. Reserve direct names and the name budget for declarations
  with independent evidence. A separate symbolic suffix remains readable
  in a command form without extending the command name.
- Keep assignment values and invocation arguments inside their original
  definition. Preserve distinct direct owners for independently declared
  options and terms with the same spelling.
- Preserve compound `Nm`/`Cm` command names across distinct signatures
  and keep reopened typed operands on the assignment's value side.
- Omit the unused operands of the obsolete mdoc `Db` macro while retaining
  the native validation diagnostic.
- Resume roff anchor suffix allocation from the last candidate for each slug.
  Repeated names retain their assigned IDs and exact-spelling reservations.
- Preserve literal Markdown heading tails through export and readback.
  Honor canonical author IDs and use final owners for both local and
  self-document fragments, including collisions and ambiguous aliases.
- Preserve literal thematic and list marker prefixes on Markdown hard rows
  through repeated export and readback. Keep heading levels and section bodies.
- Escape a literal `+++` physical line in Markdown headings and prose so
  metadata parsing cannot consume the surrounding content on readback.
- Keep generated semantic entry IDs within the selector limit, including
  when a long form cannot publish names. The full form remains readable.
- Fit roff and Markdown section IDs within the selector byte budget after
  disambiguation. Preserve full headings and their original fragments.
- Reserve all full roff section spellings before shortening IDs, so a
  generated abbreviation cannot take a later heading's exact fragment.
- Resolve abbreviated `Sx` references only through a unique heading with
  one complete parenthetical qualifier, after checking the exact title.
- Require a nonblank `Sx` subject and count eligible qualifiers after
  multiple authored separator spaces when checking ambiguity.
- Apply the selector byte limit to authored Markdown entry IDs and aliases.
  Keep rejected entries readable under their generated IDs and prevent
  rejected author claims from redirecting a relation to another entry.
- Check declaration names against their executed operand roles. An `Ar`
  placeholder cannot complete a concrete option, symbol, environment
  variable or command name. Standalone operand labels and independent
  declarations still receive exact name bindings. Forward and backward
  search templates preserve the shared description of later literal commands.
- Qualify mdoc search templates from their executed signs and arguments.
  Spacing controls such as `Sm` preserve later declaration groups when the
  words join. Overwritten arguments and signs cannot create template evidence
  or turn parameter text into a declaration name.
- Recognize encoded mdoc search signs in the original formatter word.
  Preserve the visible form through escape recovery and keep clipped `Ar`
  operands out of declaration names.
- Preserve mdoc search-argument roles through nested wrappers and controls.
  A surviving bare template can keep the following declaration group.
  Zero-width formatter words still participate in execution, and a protected
  argument does not mask a later independently declared name.
- Retain the leading search-argument roles inside an enclosure when a
  later declaration or unknown word ends the search expression.
- Bind independent mdoc option and term names after search arguments.
  Preserve each accepted name range through wrappers and mixed declarations.
- Keep mdoc search operands connected through `Sy`, `Em`, `Li`, `Bf` and
  `Bk` while preserving their fonts, source order and executed spacing.
- Preserve declaration names, parameter exclusions and reading groups when
  native navigation consumes a source-proven reference marker. Bind later
  names to the surviving text in their original operands.
- Resolve qualified `Sx` references only for a unique authored target and
  retain BR/IR operand styling and neighboring text inside and outside the link.
- Preserve leading, trailing and repeated ordinary spaces in mathematical
  exports with explicit LaTeX spacing and nonbreaking MathML references.
  Remove false spacing-loss warnings for representable blanks. Retain
  diagnostics for control whitespace and encode MathML tabs and line endings
  as numeric references so formula HTML stays on one line.
- Recognize native digit-prefixed identifier spellings and encode common ASCII
  comparison operators as single LaTeX relations, retaining authored text
  without unnecessary unknown-role or unsupported-atom findings.

### mant-loader

- Fall back to manual directory scanning when the available host databases
  contain no usable installed pages, including malformed or stale whatis files.
- The 0.15 roff report and error APIs use the native types from
  `libmandoc-rs` 0.15.
- Resolve standalone installed roff aliases using the native control marks,
  opening BOM, ordinary comments, and allowed whitespace and empty requests.

### mant-engine

- Track equation owners by source occurrence when macro expansion repeats
  coordinates, and verify the literal rows and joined words in definition
  HEADs. Structure audits isolate damaged compressed pages and keep retry
  order scoped to the enumerated corpus roots.
- In structure audits, check empty field flushes between definition displays,
  verify equation owners, and rotate failed scans within the page quota.
- Check generated list markers independently from equal authored words,
  verify short-display punctuation and retained hard rows, and locate each
  proved equation at its table cell. Structure audit v25 rechecks stale
  ledgers and preserves human review notes.
- Check mixed definition terms in execution order, with independent evidence
  for repeated words, Unicode spacing, literal rows and column equations.
  Report partial term evidence and ambiguous owners separately.
- Share item HEAD dispatch across native state and structure audits.
  Check executed nested structures at their rendered definition term.
- Keep native display and table audit numbers stable when mandoc skips a
  list item head retained only for diagnostics.
- Count displays and column tables in extended mdoc definition headings
  when assigning native audit occurrences.
- Number literal displays in structure audits by native source occurrence,
  including preceding displays with no visible text at the same coordinates.
- The 0.15 resolver and query error APIs use the loading types from
  `mant-loader` 0.15.

### mant-ir, mant-query, mant-render and mant-ui

- Unreleased 0.15 document IR includes
  `Inline::ExternalLinkContinuation` for the visible remainder of a split
  external reference. Exhaustive Rust matches need a continuation arm, and
  older document JSON readers reject pages that contain the new variant.
  The complete IR can activate both parts but inventories the source link
  once; portable Markdown keeps the primary link and emits the continuation
  as text. This does not change the frozen wire families.
- Report conflicts with the document overview and keep exact path-based access
  to the corresponding content. Reject malformed typed Markdown destinations
  consistently across validation, lookup, navigation and export while
  preserving their readable labels. Document and query wire schemas use v0.14.
- Preserve the original overview conflict in Markdown excerpts and evidence
  reports. Selection by path keeps the content readable while ambiguous
  anchors and links stay inactive across sections, entries and support blocks.
- Apply fragment-alias ambiguity checks to addressable Markdown, including
  documents without an overview. Same-snapshot excerpts keep unique local
  destinations. Standalone v0.14 reports disable local navigation for an
  affected source while preserving text, external links and manual references.
- Scope fragment anchors to their source in composed Markdown explanations.
  Local links resolve to the first displayed marker for their exact
  destination. Targets omitted from the page retain readable labels.
- Retain nested entry ancestors in search results and omit descendants already
  included by a selected parent in an excerpt.
- Preserve option styling and each reference's outline location when aligning
  the body of a definition with a padded label.
- Display multiline entry forms as one label in terminal and TUI outlines.
  The TUI uses the same label for visible text, matching and highlighting.
  Structured outline results retain the complete form and its hard breaks.
- The 0.15 `mant-render` Markdown option APIs accept the option types from
  `mant-codec` 0.15.

### mant and mant-protocol

- The WASI reader wakes for live search and other reader timers while it
  waits for terminal input, so search previews no longer need a second key.
- Keep source and semantic coverage in MCP page metadata, and distinguish an
  exhausted search result page from a search with no matches.
- Document and query JSON report the version of the running `mant` program.
  The default Rust response constructor identifies `mant-protocol` and lets
  embedding applications supply their own publisher identity. Parser identity
  and v0.14 response schemas remain the same.

### Dependency maintenance

- Update the MCP SDK and macros together to 3.15.0, unicode-segmentation to
  1.14.0, and ureq to 3.6.0. Archive downloads retain the existing Rustls
  ring provider and bundled trust roots without changing process-wide TLS state.
- Replace the yanked Serde 1.0.229 family with 1.0.230 in checked-in locks.
- Update flate2 to 1.1.11, zip to 9.6.1 and zstd to 0.14.4. Refresh the workspace
  and fuzz locks and regenerate distributable notices. Rust 1.88 remains
  supported.

## 0.14.0 - 2026-11-14

This release selects the ten native/IR/reader crates at
`0.14.0` and `mant-sources` at `0.10.3`. Native process clients migrate to the
complete `v0.14` family. Markdown mathematical output defaults to LaTeX, with
explicit MathML and readable selections. The compatibility notes below cover
those migrations and the updated independently published package requirements.

### mant-ir, mant-protocol, mant-codec, mant-loader, mant-query, mant-render, mant-engine, mant-ui and mant 0.14.0

- Account for first-line offsets when checking whether list markers and
  paragraphs share a spacing budget. Empty unsupported text no longer
  adds a phantom TUI row or restarts the gap budget.
- Resolve a rooted outline's selector once and project only the selected
  subtree. Its entry rows and references share the original location,
  including when a synthetic overview or quick-reference node is absent.
- Highlight command synopses in ordinary paragraphs as well as code blocks,
  including nested usage sections. Distinguish command names, options,
  replaceable arguments and syntax delimiters while retaining source fonts,
  normal paragraph wrapping, links, search and copied text. Share conservative
  argument recognition with validated entry forms and use a blue-cyan
  placeholder color through the existing theme system.
- Keep synopsis and entry argument highlighting responsive on long runs of
  ellipses or URI-like text. Link and argument recognition are unchanged.
- Extend TUI syntax colors to option summaries and source-marked option
  references in ordinary text. Distinguish embedded argument templates,
  response files and compiler option punctuation while preserving source
  fonts, links, formulas, normal wrapping and copied text. Keep recognition
  responsive on long or heavily marked text.
- Preserve explicit mathematical atom roles and distinguish opaque formula
  content from parsed atoms. Validate expression shape and operator arity at
  shared decoding boundaries. Retain malformed native operands through an
  explicit, diagnosed readable fallback instead of dropping the document.
  Checked operation, decoration and matrix views borrow the original tree.
- Retire `EquationExpression::size` and its wire field. Native eqn size values
  were not executed font sizes and must not be treated as points or pixels.
  Native snapshots retain the numeric evidence. Unsupported selections report
  bounded semantic coverage without changing terminal reading text.
- Advance the complete native request/response family to `v0.14` and migrate
  formula payloads and all exact discriminators together, rather than replacing
  only version strings. Published v0.13 schemas and examples remain frozen.
  Doctor and tldr-update retain their independent families.
- Add dependency-free, bounded MathML Core and restricted LaTeX formula
  encoders in `mant-codec::math`. Callers select strict rejection or reported
  best effort for unsupported mathematical facts. Malformed expressions and
  resource exhaustion always fail without returning partial markup.
- Default Markdown documents and fragments to inline/display LaTeX with
  readable best-effort fallback. Add `MarkdownOptions::math` and
  `MarkdownFragmentOptions::math`, and support `--markdown-math latex|mathml|readable`
  across full documents, excerpts and explanation reports. Individual formula
  errors and aggregate mathematical budgets preserve readable document content.
  Addressable artifacts expose bounded conversion reports and final-byte ranges.
- Add `MarkdownMath::Mathml` for namespaced inline/display MathML embedded
  directly as single-line HTML fragments. MathML shares the mathematical
  conversion budgets, loss reports and readable fallbacks. Viewers must retain
  HTML and support MathML. LaTeX remains the default Markdown math mode.
- Normalize recovered eqn piles with no actual rows into transparent sequences.
  Keep unbraced prefixes and subsequent actual rows in separate owners, and
  preserve matrix column roles. MathML follows the pinned native HTML operation
  structure with explicit Core fences, resolved fonts and Unicode atom roles,
  retaining all rows in unequal-height matrix columns.
- Preserve custom lower-decoration symbols in shared formula reading text.
  Normalize the exact former collapsed-bottom cache when decoding formula
  JSON after bounded validation. In-memory cache checks remain strict.
- Charge failed formula validation and readable-cache checks against cumulative
  Markdown math budgets. Preserve complete readable output after exhaustion.
  Add a single-pass validation work report and align checked/default limit
  classification, including cached owners and rejected presentation candidates.
- Introduce `mant.markdown/v2` search descriptors with required
  `math: "readable"`. Reproduce them using `READABLE_ADDRESSABLE` or
  `--preserve-anchors --markdown-math readable`, preserving mathematical symbols
  in visible search. Published v0.13 and older protocol snapshots stay frozen.
  The checked mathematical export API exposes strict conversion/resource errors.
- Encode ASCII operator ellipses as `\ldots`, including normalized GNU `ldots`
  from native manuals. Quoted literal dots retain their literal representation.
- Keep delimiter-origin equations in their surrounding paragraph across source
  line breaks, including POSIX floating-point and integer-limit descriptions.
  Preserve explicit display equations and literal owners independently of
  source-line position. Document MathJax text-mode configuration, literal POSIX
  notation and target-format approximation warnings.
- Preserve authored quotes and escaped quote characters after inline equations,
  including macro arguments, links and preformatted examples. Follow native
  HEAD/BODY ownership for definition terms and join equation suffixes using
  executed line boundaries.
- Keep source hard lines, pending characters and word spacing when inline
  formulas follow roff controls. Execute eqn operands through the shared word
  pipeline, including empty atoms and authored blanks. Publish complete
  mathematical owners after native acceptance, with diagnosed text recovery
  for genuinely overwritten or fragmented formulas.
- Match native printing of trailing spaces and tabs. Preserve empty rows,
  fixed Unicode blanks and recovery glyphs while omitting padding left
  unprinted by the native formatter.
- Keep filled source lines beginning with a tab on the current row. Apply
  the native ASCII-space line rule when visiting text inside enclosures and
  definition terms, so generated punctuation, continuations and field gaps
  stay in execution order.
- Add complete POSIX, BSD, illumos and X11 mathematical regression pages for
  inline paragraphs, scripts, integral limits, matrices and readable formulas
  inside code examples. Align the structure audit with executed inline origin
  and native single-character glyphs, retaining detection of missing formulas.

### mant-sources 0.10.3

- Publish the inherited dependency requirements for toml, ureq, zip, zstd and
  libc under a new patch version. The loader and executable require
  `mant-sources ^0.10.3` so Cargo installations receive these dependency floors.
  The package remains independently versioned.

### Dependency maintenance

- Upgrade the paired rmcp SDK and macros to 3.9.0 to resolve
  RUSTSEC-2026-0462, an unbounded HTTP response buffering issue.
- Update toml to 1.2.1 and cc to 1.11.1 across the affected Rust lockfiles.
  Refresh install-action to 2.90.3 and CodeQL upload-sarif to 4.39.3 using
  verified release commit pins, and regenerate the dependency license report.
- Update zip to 9.3.0 and install-action to its verified 2.88.0 release
  commit, superseding the pending dependency PRs. Regenerate the locked
  multi-platform license report without changing archive extraction policy.
- Require pulldown-cmark 0.13.6 and refresh all seven Rust lockfiles to
  resolve RUSTSEC-2026-0433, a nested image-wikilink parsing complexity issue.
- Refresh all seven Rust lockfiles to current Rust 1.88-compatible releases,
  including the paired rmcp SDK/macros 3.8.0, arboard 3.7.0, pulldown-cmark
  0.13.5, ureq 3.5.0, zip 9.1.2, tokio 1.54.1 and cc 1.10.0. Keep the frozen
  document/query protocols and MSRV unchanged; newer parking_lot and uuid
  releases requiring a newer compiler remain outside the supported graph.
  Remove the obsolete hashbrown 0.16 duplicate exception.
- Refresh GitHub Actions using verified release commit pins. Upgrade the
  reproducible notice generator to cargo-about 0.9.3 and explicitly select
  cargo-llvm-cov 0.9.1 for coverage.
- Require zstd 0.14.3 and refresh the workspace/fuzz locks to zstd-safe 8.2.0
  and zstd-sys 2.1.2, resolving RUSTSEC-2026-0391, RUSTSEC-2026-0398,
  RUSTSEC-2026-0403 and RUSTSEC-2026-0410. Replace the withdrawn Windows
  clipboard dependency with clipboard-win 5.4.3 and refresh distributable
  dependency notices. Compression limits and supported formats are unchanged.

### mant-codec, mant-ir and mant-ui 0.14.0

- Preserve word and link content across roff zero-width controls and accepted
  line breaks. Keep the spaces that print and the original ownership of
  surviving label text.
- Keep a single projected separator when native zero advance consumes an
  authored blank. Preserve surviving word ranges and link styles through
  restarted rows, and emit accepted hard breaks before delayed glyphs.
- Preserve filled roff alignment groups as hard rows through Markdown
  export and reimport. Explicit paragraph spacing remains part of the
  document structure.
- Preserve the native device row after a short `HP` field when the reading
  line already ended. A later conditional break can still retire a pending
  zero-advance escape before the next word or section heading.
- Keep completed empty roff alignment rows as hard lines, including
  request-only groups. Markdown preserves those rows independently of
  an adjacent paragraph gap.
- Retire unprinted word separators at their native pass boundary. Later
  breaks preserve authored spaces, accepted glyphs, link ownership and
  completed hard rows in reading output and Markdown round trips. Keep
  accepted empty passes before a following word, at EOF and in no-fill.
- Return printed roff spaces to their original definition term when the
  definition body flushes its shared field, including spaces in link labels.
- Preserve source blanks accepted around native word-end markers and
  breakpoint restarts.
- Preserve accepted spaces, glyphs, and link labels when leading negative roff
  motion rewinds a pending overstrike. A rewind outside the supported device
  model no longer lets a partial execution result discard source text.
- Preserve one hard row per native endline when a kept word pass rejects
  its remaining input.
- Keep leading literal horizontal motion in native word acceptance when
  it consumes generated padding or clears a pending backstep.
- Preserve a zero-advance base and its combining marks until the accepted
  native pass shows whether a later glyph covers the base.
- Keep native line boundaries inside no-fill man URL and mail labels,
  including when the formatter rejects a later word pass.
- Preserve completed empty rows at the end of section headings in terminal
  reading and excerpts.
- Preserve native blank rows at hanging, paragraph and section boundaries.
  Apply alignment to each accepted row across styled text and link labels.
- Execute the empty `.HP` body’s closing space and section spacing against the
  active vertical-space debt. Keep literal source rows in their original owner
  when transparent structures finish a native line.
- Execute man and mdoc section spacing from the native predecessor and active
  spacing debt. Preserve the difference between empty man peers, empty mdoc
  subsections, and mdoc sections with transparent BODY children.
- Keep pending man text with its source owner when a heading completes the
  same native input. A word-end break no longer adds a blank heading line
  or publishes text the formatter rejects; actual empty rows and authored
  section destinations remain intact.
- Keep empty rows between words in the preceding section without repeating
  them before the next heading. Only accepted, surviving glyphs from the
  preceding section turn its trailing empty rows into interior rows.
  Execute the section's source-line entry before heading text so relative
  motion cannot consume the wrong buffered glyph or revive rejected text.
- Keep retained literal spaces and hard lines without repeating a completed
  row as extra spacing. Preserve the accepted word after horizontal motion
  even when a later native pass rejects the following text.
- Keep shared native cells in the old source row until a heading or field
  consumes them. An invisible cell no longer creates a phantom literal or
  blank paragraph, and a filled man link starts in its actual source mode.
  Preserve completed empty rows when a word-end break suppresses a heading,
  and distinguish live zero-width graphs from bare breaks after printed tags.
- Keep printed separators and line breaks with their original words when
  native marker passes restart across multiple operands.

- Keep deferred native word spaces in their original acceptance ranges,
  including empty operands, retained link labels, and grouped word breaks.
  Preserve complete inline code owners when execution splits their words.
- Execute empty roff text according to its native visit. Reset zero-advance
  state at unconditional alignment flushes and close authored TAB rows once.
  Recover man `OP` from its first two operands and retain the native diagnostic
  for excess arguments.

- Carry proven roff declaration names, groups and hanging owners through
  link publication. Preserve no-fill spacing and hard lines inside active
  labels, keep generated leading padding outside links, and retain literal
  reference suffixes. Report partial annotation coverage when a display
  formula belongs to a label but cannot be represented inside it.

- Materialize one reference per authored, representable roff annotation after
  native field acceptance. Keep distinct equal-target occurrences separate,
  retain authored leading blanks and delayed cells' birth styles, and prevent
  text born after a real label-root closure from acquiring the old link.
  Share destination storage and group equivalent runs instead of copying long
  URIs per delayed glyph or blank. Unrepresentable cross-reference fragments
  retain all accepted text and report semantic coverage without claiming
  content loss. Frozen IR and query schemas remain unchanged.

- Preserve delayed recovery text's original annotation and font independently
  of zero-advance glyph survival. New links, include/code spans and generated
  markers no longer absorb preceding recovery; recovery inside a label stays
  inside it. Keep native field acceptance and bounded table refusal intact,
  with permanent source, Markdown, query, CLI and TUI regressions.

- Complete native tbl column entry before row-buffer flush, including missing
  trailing data, spans, invisible input, numeric padding and effective rule
  widths. Preserve following text, links and declaration names; keep genuine
  surviving zero-advance controls distinct. Retain authored spaces around
  skipped horizontal motion and keep its nonbreaking separator in shared
  field execution. Literal execution state survives output-owner returns.
- Expose owned table layout kinds and native width evidence in libmandoc-rs,
  with a bounded borrowed solver independent of the optional renderer.
  Keep semantic cells and the frozen v0.13 document/query protocols unchanged.

- Retire completed synopsis field widths at their native scope exit, consume
  parent input once at table entry, and run ordinary list HEAD/BODY geometry
  through the shared field lifecycle. Keep subsequent prose, table topology
  and nested display origins intact across output owners.
- Require the original effective Markdown reference definition's source
  identity during recovery, including equal-URI/title collisions. Keep proof
  caches isolated and refuse unprovable context-dependent uses with a bounded
  diagnostic before inspecting their metadata.
- Preserve original logical-row layout when code CR normalization creates
  exported rows, in ordinary literals and table cells alike. Cross-node CRLF,
  first-line corrections and artifact byte ranges share one linear projection.
- Keep scoped list and display origins relative to their actual content owner,
  including signed outdents, without restoring consumed device rows or stale
  column flags. Preserve nested column headings on their original row and run
  each ordinary item and display BODY post before subsequent paragraph spacing.
  Apply list offsets at the original HEAD pre, restore column coordinate bases
  together, and keep temporary indentation alive across empty conditional
  newlines. Literal completion retains its original source owner.
- Retain source blank-line spacing after nested Markdown lists even when the
  parser includes the next line's indentation in the preceding list range.
  Keep original source coordinates and literal content unchanged.
- Keep ordinary margin-change flushes tied to live native input cells. Avoid
  duplicate separators and preserve joined words across empty operands, `Ns`
  and spacing-mode changes; keep tagged-field alignment independent.
- Form role-aware table reading text before Markdown framing. Preserve Text
  CR as the terminal-safe replacement glyph without turning it into a hard
  line; retain genuine code newline rules. Build artifact owner ranges from
  the final payload bytes so UTF-8 expansion or CRLF contraction cannot shift
  later owners.
- Preserve bounded raw-source recovery evidence when admitting Markdown links.
  Reject changed or unprovable target identities without dropping labels,
  including repaired reference IDs and definitions exposed by recovery.
  Keep label/title cleansing separate and reuse original reference bindings
  under explicit parsing and copying budgets.
- Export ordinary text literally and activate only checked typed links. Keep
  invalid link labels in the surrounding inline context without repairing URI
  spaces or reinterpreting literal angle URLs; encode typed tldr information
  links explicitly. Preserve already encoded valid destination identities.
- Normalize Markdown physical LF, CRLF and CR before parsing while retaining
  original byte and line coordinates. Code spans use one space per source line
  ending; preserved unsupported reading fragments no longer expose CRLF as
  terminal replacement glyphs. Entity-decoded CR remains distinct content.
- Locate decoded reference-title diagnostics at the effective definition and
  report each affected field once, including references following leading hard
  rows. Labels and inline-link titles retain their individual source ranges.
  Admit recovered target identities before inspecting title metadata so
  rejected links cannot diagnose discarded titles or consume a later valid
  reference's diagnostic slot.
- Execute native enclosure operands without conflating empty words, invisible
  cells and escaped content. Preserve `Es`/`En` hard lines, font effects and
  zero-advance state across prose, literals and definition owners.
- Establish complete local word and name-field sessions for admitted table
  fragments, preserving genuine `Nm` HEAD/BODY boundaries and transactional
  fallback without expanding recovery limits.
- Keep ordinary `It` and nested `Nm` HEAD/BODY parts in one live native field.
  Preserve their word boundaries, hard lines, pending glyphs and resolved BODY
  origins across paragraph and literal owners, including continuation layout
  and authored leading spaces.
  Keep declaration ownership independent of native fill mode, and retire
  completed projections at actual macro and device boundaries while retaining
  unconsumed requests across output drains.
- Normalize forbidden entity-decoded controls on the first Markdown read with
  original source-range diagnostics. Safely serialize permitted CR, content
  BOM scalars and metadata through repeated readback; apply the same checked
  safety projection to authored IR, code and fallback encoding. Invalid destinations
  containing controls remain non-activatable rather than becoming another URI.
- Preserve full source adjacency in recovered table-cell and bibliography
  bodies, including synopsis flushes and pending zero-advance state.
- Execute empty words against the incoming separator register before applying
  the current spacing mode, preserving tight off-to-on transitions and the
  independent effects of real zero-width cells, continuations and KEEP.
  Keep that register independent of plain/field storage and distinguish direct
  field flushes from real newlines, including empty-buffer line entries.
- Check retained Markdown links against their original label meaning inside
  actual brackets, including conservative style recovery. Preserve literal
  destination/title entities, trailing backslashes and control whitespace
  without turning metadata into visible hard lines or extra link content.
- Preserve complete source sibling context while dispatching function arguments,
  including synopsis line flushes and same-line prefix/flag joins.
- Execute repeated `Sm on` requests against the live native buffer without
  resetting continuation, zero-advance or keep state.
- Validate final Markdown bytes after row-edge escaping, preserving accepted
  child meanings during conservative style recovery. Protect text/link seams
  from becoming images, including transparent link labels and repeated export.
  Retain heading hard rows through their final Markdown framing.
  Preserve authored Unicode tails in mapped artifacts and keep semantic
  metadata from adding visible separator spaces.
- Keep Unicode edge whitespace outside Markdown emphasis delimiters without
  dropping the inner text's representable style or changing its scalars.
- Preserve one live native input buffer when entering synopsis fields from
  ordinary prose. Execute synopsis pre/post rules in nested and structural
  contexts alike, including function-name fields and their argument flushes.
  Keep display presentation separate from source fill mode, so authored and
  generated closing words execute after the display's actual post. Ordinary
  source lines now obey the same `Sm` word-spacing state as macro operands.
  Keep accepted leading field gaps outside link labels and preserve the
  escaped blank of run-in definitions without duplicating their word seam.
- Validate nested Markdown delimiters against accepted child semantics before
  adding an outer wrapper. Keep text, code, links, hard rows and available
  styles stable through repeated parser readback without self-validating a
  candidate's already reinterpreted delimiter spans.

- Preserve authored direct siblings around native HEAD/BODY views: transparent
  `Xo`, enclosures, function declarations, one-line displays, definitions,
  headings and synopsis names execute in source order with their original
  content owners. Keep generated punctuation, font scopes and pending words
  in the shared execution flow; skipped native arguments remain skipped.
  Preserve cleared HEAD flags across output drains, including invisible
  no-fill words inside man synopsis bodies. Execute synopsis field posts
  before draining output owners, retaining TAB references and consuming
  temporary indentation at the actual BODY boundary. Apply `fi`/`nf` line
  requests to the content preceding the fill-mode change.
- Carry native sentence-end flags through node exits and actual word writes,
  including bibliography punctuation, rather than guessing spacing from final
  text. Preserve ordinary and kept-word separator cells in field consumption.
- Validate complete Markdown phrasing when choosing adjacent emphasis
  delimiters. Preserve alternating styles, code, links and hard rows without
  leaking delimiter characters into visible text; bound encoding work by the
  input pieces rather than repeatedly scanning an accumulated prefix.

- Decode manual-reference identities independently of visible labels and
  formatter registers. Keep per-operand escape rules separate from HTML URL
  template execution; preserve invalid operands for diagnostics without
  manufacturing clickable targets. Retain terminal macro font transitions,
  suffixes and late pending-glyph link ownership. Apply the same identity
  decoder to adjacent roff reference families.
- Resolve native field TAB advances from the actual accepted print receipt,
  including changed tab stops and detached run-in heads. Keep unprinted
  padding out of field-fit decisions while preserving source ownership;
  generic Markdown and IR TAB layout remains source-neutral.

### mant-query 0.14.0

- Validate and count search occurrences before fine range construction. Build
  presented lines and scalar indexes lazily for retained results, avoiding
  repeated long-line copies for skipped pages and capped occurrences without
  changing grouping, pagination, context or source positions.

### libmandoc-rs 0.14.0

- Add optional `Node::equation_inline` evidence captured from executed equation
  delimiter mode at node allocation. Older owned snapshots decode
  with absent evidence and retain the prior source-line fallback when lowered.

- Retain recognized function and complete literal mathematical atom roles in
  owned equation snapshots before native font splitting erases their identity.
  Add `EquationBox::atom_role` without changing native parsing, font selection
  or HTML/terminal rendering. Preserve quoted mathematical atoms as literals
  and retain original native size integers for auditing.

- Add `RenderFormat::Markdown` in 0.14.0. Native `mdoc(7)` rendering uses
  the existing bounded `Renderer` API and returns diagnostics for omitted
  `tbl(7)` tables and `eqn(7)` formulas. Resolved `man(7)` input returns
  `Unsupported`. Update exhaustive format matches for the new variant.

- Keep native HTML sections and link boundaries intact when a paragraph
  or fill request closes a tag still held by an enclosing node. Close scopes
  opened after the saved tag detached, so text following a synopsis stays
  outside its table. Preserve the surviving ancestors and paragraph or
  literal continuation.

- Reserve cumulative owned-transfer bytes before copying enclosure strings,
  source spellings, tags, metadata, diagnostics and table storage. Charge each
  actual owned copy while retaining shared-layout and separate equation limits;
  reject over-budget transfers without leaving a live native session.

### mant-render and mant-ui 0.14.0

- Add title separators only when the document or excerpt body contributes a
  physical row. Zero-width navigation stays addressable without adding a
  blank line; authored hard rows and explicit spacing still contribute.

- Share source-preserving hard-row geometry and TAB expansion. CLI table
  measurement, soft wrapping, alignment and decorated slices now agree on
  terminal columns; retain a TAB's significant extent in declared fields.
  Keep the frozen document protocols unchanged.

- Consume internal soft-wrap separators once in CLI table cells, avoiding
  spurious blank rows and center/right alignment drift while retaining authored
  hard rows, edge whitespace, nonbreaking spaces and complete ANSI/OSC wrappers.
  TUI forced character wrapping also retains nonbreaking-space cells and their
  original search identity at narrow viewports.
- Preserve automatic table grid lines between original data rows after stacked
  fallback, with or without an outside frame. Do not repeat explicit rules or
  split fully continuing row spans; retain grid boundaries around empty data rows.

### mant-ui

- Preserve authored edge whitespace and exact soft separators through resize.
  Keep logical searches stable for TABs, multiple spaces and styled text;
  retain separate source groups in nested tables and propagate TAB tail extent
  through declared-field placement, alignment and copy/link coordinates.
  Preserve sanitized control glyphs as display cells at every width instead
  of reclassifying them as unpainted soft separators.

- Advance inline scalar and link-interval cursors and consume wrapping suffixes
  by index. Avoid accumulated-prefix scans, per-glyph full link scans and
  repeated vector-head moves while preserving grapheme conflict rules and
  original navigation positions. Add deterministic workload regressions.

- Match complete outline titles, entry names and reference fields independently,
  including anchored regexes on fields contained in a longer title. Deduplicate
  nodes and coincident display highlights after matching.
- Keep Search-menu case, syntax and wrap settings on the open search surface,
  retaining its draft and cursor. From reading mode, restore the last confirmed
  surface and query, matching the corresponding keyboard controls.

## 0.13.0 - 2026-10-21

This release publishes the ten native/IR/reader crates at `0.13.0` and the
independently versioned `mant-sources` at `0.10.2`.

The compatibility changes below accompany Content-first keyboard reading,
less-style live regex search, complete native code blocks with retained syntax
colors, and responsive tables with authored borders. Existing storage defaults
and `mant.toml` behavior are unchanged from 0.12.1. Native process clients must
migrate together to the `v0.13` contract family; this is not a wire-compatible
0.12 patch.

### mant-ir, mant-protocol, mant-codec, mant-loader, mant-query, mant-render, mant-engine, mant-ui and mant 0.13.0

- Share terminal table stroke selection through `mant_render::table_border`
  without moving glyphs or themes into IR. TUI table measurement now borrows
  existing cell owners rather than copying styled content and link maps;
  existing column measurement, wrapping and fallback policies are unchanged.
- Omit exactly one empty initial row from a complete roff code block with
  nonblank body, as an explicit reading policy shared by JSON, CLI, TUI and
  Markdown export. Preserve two or more initial rows, entirely blank blocks,
  authored whitespace, internal/trailing rows and shared definition seams.
  Markdown-authored code blocks remain literal. Rebase row hints and semantic
  positions before identifying entries; no IR fields or schema versions change.
- Preserve cell-local authored literal rows, unsupported-text spaces and
  addressable anchors in portable table Markdown. Keep anchors outside the
  fence without duplicating original owners or shifting their artifact ranges.
- Retain authored table frames, default grid strokes and row-local column
  borders through native loading, JSON, CLI and TUI. Generic cells gain a soft
  `preferredWidthColumns`, separate from sequential declared-column layout;
  readers allocate columns and wrap prose before choosing source-order fallback.
  Centering and rules use the final frame, and spanning cells align in their
  complete region without internal dividers. Widen cell spans to positive u32
  to prevent silent truncation at 65,535; reject aggregate logical-column
  overflow. Update Rust table/row/cell literals and v0.13 clients;
  the published v0.12 family stays frozen. Frame glyphs and alignment padding
  stay outside body search, links and selection.
- Preserve whole-table placement and the declared logical column range with
  optional `Table.alignment` and `columnCount`. Native tbl `center`/`centre`
  now reaches CLI and TUI independently of captions and cell alignment;
  unoccupied trailing columns and `T&` layout changes retain their extent.
  Explicit left/center/right selects a content-sized frame; omission keeps
  automatic flow and its existing final-cell viewport alignment. All table
  rules follow that frame and its bounded source-order fallback, while CLI
  also honors cell alignment. Navigation and source coordinates stay attached
  to original content. Update Rust table literals with the two optional fields
  and regenerate v0.13 clients; frozen v0.12 remains unchanged.
- Unify native manual queries across CLI, interactive citations and linked
  document traversal. Prefer an exact main category, then allow alphabetic
  extensions when it is absent: `mant 1 ed` and an `ed(1)` citation can open
  `ed(1p)`. Suffixed categories remain exact. Catalog addresses, filters,
  explicit entry-set domain paths and history remain exact, including the
  topic spelling on Windows. Report actual selected identities and preserve
  original citation labels; read or parse failures never select another page.
  `ManualRequest::new` and `ManualIndex::find` retain exact lookup; opt into
  query selection with `ManualRequest::query` or `ManualIndex::find_query`.
  Update Rust `ManualRequest` literals with the new `lookup_mode` field.
  v0.13 navigation requests with `kind: "manual"` now retain query
  intent even with a section; use `kind: "address"` for precise reopening.
  Pure reference/outline projections retain unresolved manual intent rather
  than claiming a selected destination. No document IR fields or wire shapes
  change; synchronize current schema descriptions, leaving v0.12 frozen.
- Normalize equations into source-neutral text, operations, sequences, groups,
  piles and matrices. Replace `EquationPosition`/`position` with
  `EquationOperator`/`operator` and descriptive fraction, square-root and limit
  names; serialize equation enums as kebab-case. Remove parser argument counters
  and replace `summarizedOperandGroup` with mathematical `operandScope`.
  Producers retain grouping and complete readable text, including opaque/deep
  operands; update Rust constructors and regenerate v0.13 clients.
  Retired fields/enum spellings are rejected; frozen v0.12 contracts are unchanged.
- Replace table `advance_limit_columns`/`advanceLimitColumns` with
  `max_alignment_padding_columns`/`maxAlignmentPaddingColumns`, a declarative
  alignment-region preference rather than a formatter advance instruction.
  Preserve placement, authored trailing spaces, extra-field capacity and cell
  row boundaries. The native producer retains the historical 256-cell mapping;
  the separate consumer padding/work budget is not document metadata.
- Add source-neutral row alignment and first-visual indentation preferences to
  owner-local `InlineLayout`. `RowLayoutHint::indent_columns` still corrects both
  first and continued origins; the new `first_line_indent_columns` corrects only
  the first, and `alignment` selects left, center or right within an actual
  viewport. Migrate Rust literals with explicit fields or `..Default::default()`;
  use `row_layout()` and `RowLayoutHint::resolve()` to retain the whole preference.
- Retain counted `.ce`/`.rj` alignment and execute `.ti` against the pinned CVS
  offset and actual line-end lifecycle before projecting accepted row origins.
  Keep macro registers private, author text and pure hard breaks unchanged, and
  preserve existing code-block spacing/background and HANG word-boundary rules.
  Viewport readers resolve placement after wrapping; deterministic unbounded
  text and ordinary Markdown use the left alignment fallback.
- Follow the pinned man `SY` HEAD/BODY offsets and actual `HP` first-child
  post when handing off row origins. No-fill synopsis names and arguments
  retain separate literal owners when their origins differ. An `HP` first
  TEXT row now closes even with `\c`, replacing the prior joined portable
  projection; Roff requests and empty TEXT do not trigger that common post.
- Advance the native request/response and CLI contract family to `v0.13`, with
  `mant-ir ^0.13.0` and matching dependent crate versions. `mant-ir 0.12.0` is
  already published: its closed schemas and checked-in examples stay frozen.
  Existing `v0.12` markers are not accepted by the new family; negotiate complete
  discriminators. The independent doctor, tldr-update and Markdown-coordinate
  contracts remain unchanged. Coordinate native dependents on
  `libmandoc-rs ^0.13.0`; storage/configuration contracts are unchanged.

### libmandoc-rs and mant-codec 0.13.0

- Expose shared owned tbl layout rows, native border strokes, logical cell
  columns and width evidence without expanding missing cell owners. Repeated
  data rows share immutable `Arc<TableLayout>` storage; serde support retains
  values after a real JSON roundtrip. Native cell spans use u32. Lowering bounds
  derived row-edge copies and reports `manual.table-layout-reduced` when it
  simplifies an over-budget table, retaining every body owner and logical span.
- Add `Node.table_alignment` and `table_column_count` for finalized tbl
  placement and declared logical extent. The latter includes unoccupied tails
  and later `T&` declarations; leading rules retain the same table identity.
  Add `None` fields to downstream Rust node literals. Snapshot/serde transfer
  preserves these facts without inserting data cells or modifying vendor
  sources; C/Rust size, alignment and field-offset checks cover the extension.
- Refresh the pinned mandoc CVS source to `cvs-20261013T025419Z`, with a new
  independently reproduced pristine oracle. Preserve the local patch series
  and owned AST shape. Restore no-fill mode when a list item implicitly
  closes a display; fix horizontal-rule drawing with escaped delimiters and
  retire the upstream macOS sandbox-init probe.
- Match the upstream complete-spelling rule for escaped special-character
  delimiters. Treat the named `:` character as an optional zero-width breakpoint
  on both terminal devices, distinct from a zero-width graph or explicit U+200B.
  Preserve HTML-compatible link identity and source-owned field consumption.
  Re-run active fixture sources before updating their oracle bindings; retain
  historical captures under their original identities.
- Publish the refreshed native catalog as `libmandoc-rs 0.13.0`, not a 0.12
  patch: `special_character(":")` now returns `Visible('\u{200b}')` instead of
  `ZeroWidth`. `Visible` denotes a catalog scalar, not terminal cell width;
  review matches that classified `:` as a zero-width graph control. Native
  reference bytes also follow the new formatter. Upgrade all native dependents
  together because the `links` boundary cannot link both minor versions.

### mant-sources 0.10.2

- Update private download/archive dependencies, including `ureq 3.4.2`,
  `zip 9.0.3`, `zstd 0.14.2` and `sha2 0.11.1`. Preserve bounded extraction,
  unsafe-path/link rejection and transactional updates; public APIs, directory
  resolution, `mant.toml` and source ownership remain unchanged.

### Dependency maintenance

- Lock `rustls-webpki 0.103.16` and `webpki-roots 1.0.10` to reject distrusted
  emSign certificate paths (RUSTSEC-2026-0382 and RUSTSEC-2026-0381), without
  changing the TLS feature set or configuration paths. Regenerate the
  distributable Rust dependency notices for the corrected graph.
- Upgrade the exactly paired MCP SDK and generated macros to `3.5.1`, retaining
  the Rust `1.88` floor and existing feature selection. Update the locked native
  build dependency `cc` to `1.8.0` in both workspace and fuzz graphs, and regenerate
  the distributable Rust dependency notices. SDK maintenance itself does not
  change native wire contracts.
- Refresh remaining major direct dependencies to their current stable releases,
  including `clap 4.6.7`, `libc 0.2.190`, `schemars 1.2.3`, `signal-hook 0.4.5`,
  `textwrap 0.16.4`, `thiserror 2.0.21`, `tokio 1.53.3`, `serde_json 1.0.154`
  and `toml 1.1.8`. Keep existing features, the Rust 1.88 floor and frozen v0.12
  snapshots; synchronize workspace, fuzz and independent-consumer lockfiles.
- Lock `rustls 0.23.46` to include the fixes for RUSTSEC-2026-0346 through
  RUSTSEC-2026-0349 without broadening TLS features.
- Refresh commit-pinned workflow dependencies: install-action `2.87.26`,
  upload-artifact `7.0.2`, download-artifact `8.0.2` and CodeQL `4.38.3`.
  Keep existing workflow permissions, tool versions and release boundaries.

### mant-codec 0.13.0

- Keep each continuous roff no-fill/literal display in one complete
  `Preformatted` owner. Internal paragraph/space breaks remain blank code rows,
  and changing row origins use existing row hints, so TUI backgrounds and
  Markdown fences no longer split at formatter drains. Preserve styles, link
  identity, anchors and executed spacing; independent displays and semantic
  structures remain separate. Block paths can change with normalization;
  always resolve references against the resulting document snapshot.
- Preserve the actual destination of a single TLDR `More information:` link
  before flattening presentation markup. Exclude surrounding sentence punctuation
  from browser targets, retain meaningful terminal dots and URL spelling, and
  keep those dots inside re-encoded Markdown links. Leave ambiguous/bare metadata
  fallbacks and reader activation safeguards intact; no IR schema change.

### Verification tooling (outside crate source sets)

- Bound one-shot verification disk use by disabling incremental compilation and
  defaulting Rust dev/test debug information to line tables while respecting
  explicit debug preferences. Preserve ordinary development/release profiles
  and restore the Windows caller's environment. Include CI defaults in cache
  keys before restoration.
- Clean packaged-source workspace debug artifacts, generated archives and
  scratch sources on success, failure and ordinary interruption while reusing
  third-party caches. Preserve release artifacts and the locked mandoc oracle;
  retain actual archive-source tests rather than substituting checkout binaries.

### mant-ui and mant 0.13.0

- Preserve syntax colors inside source bold/italic/code wrappers, including
  roff `.B/.BI` C synopses such as `regex(3)`. Centralize display composition in
  the theme: source fallback appearance, lexical colors, retained source font
  modifiers, then link/name/form affordances and interaction overlays. Keep
  unknown-token/bounded-scan fallback, ordinary prose, IR, copy/search text and
  TLDR behavior unchanged; no additional dependency or language guessing.
- Read with Content focus by default and use less-style movement/search:
  `j/k`, `g/G`, half-page `d/u` or `Ctrl+d/u`, full-page Space/`f`/`b`, and
  `Tab` to switch to Outline. `/`/`?` previews case-sensitive regex matches
  while typing; `n`/`N` repeats/reverses the confirmed direction. These are
  deliberate default changes; see the updated manual and F1 help. Uppercase
  `B` replaces lowercase `b` for toggling the sidebar, and F1 replaces `?` for
  opening help. CLI/protocol search defaults are unchanged.

- Make TUI search follow less-style reading: case-sensitive regexes by default,
  `/` forward and `?` backward from the current position, with `n` repeating
  and `N` reversing the last direction. Enter confirms and returns to reading
  with highlights retained; empty Enter repeats the last pattern. F1 opens help.
  Add explicit Literal, Ignore/Smart case and opt-in Wrap controls in the search
  field and menu. Invalid patterns stay editable without literal fallbacks;
  default searches stop at boundaries and partial results never wrap.
  Keep live previews responsive through long records and complex regexes,
  preserve logical anchors through reflow, and retain CLI/protocol defaults.
- Open documents with Content focus: browse with `j/k`, `g/G` and half-page
  `d/u` or `Ctrl+d/u`; use Space/`f`/`b` or page keys for full-page reading.
  Tab/Shift+Tab switches to/from Outline without moving the page. Space folds
  nodes only in Outline; uppercase `B` toggles the sidebar in either region.
  English status hints and scrollable help explain the active controls. Keep
  focus distinct from the selected reading location, correct unavailable focus
  on resize/sidebar changes, and leave focus ownership out of painting. No
  persistent first-run files or configurable keymaps are introduced.
- Preview page and Outline search while typing, without unexpected jumps.
  Large-document searches run in cancellable batches and show provisional or
  limited counts; explicit result navigation waits before wrapping incomplete
  results. Retain confirmed queries independently of drafts, preserve Unicode
  highlighting through reflow, and bound query/result memory. Public IR, host
  capabilities and synchronous rendered-search APIs remain unchanged.
- Keep single-page search bound to the newly opened snapshot. Retain explicit
  multi-page scope order with at most one extra current snapshot rather than
  searching only the initial page or retaining every visited document.
- Keep command-synopsis context across more-indented, signature-only hard rows
  after explicit option-group evidence, without leaking it across blank lines,
  unindented rows or executable/code syntax. Recognize closed option candidates
  independently of a preceding command while retaining real pipeline, logical
  operator, quote, escape and substitution distinctions. Use more distinct
  mauve-purple delimiters/choices and blue operators for both entry and code
  roles; preserve independently customizable roles and the bounded scan limits.
- Accent validated parameter, command and configuration-key forms with independent
  entry delimiter/operator/choice-separator theme roles. Align hardcoded defaults
  with code accents, protect bound names and quoted/escaped/URL text, and leave
  prose and generic terms unchanged. Cache source-bound accents for body and
  complete outline labels; preserve them through wrapping, middle truncation,
  reference badges and search, with interaction overlays applied last. Keep
  bounded neutral fallback and unchanged IR, copy text and navigation identities.
- Accent structural parentheses, brackets, braces and synopsis candidate
  markers in mauve purple, with a separate blue operator role for pipes, redirects and
  other lexical operators. Retain both option alternatives and original
  placeholder markers; keep quoted, commented, escaped and URL content protected.
- Track bounded nested shell parameter, command, arithmetic and process
  substitutions so opening/closing delimiters compose consistently with variable
  names, modifiers, fallback words and nested quotes. Keep the complete-block
  64 KiB limit and neutral fallback above 64 contexts without modifying IR,
  authored text, layout or the separate TLDR presentation.
- Resolve cached lexical roles through a borrowed code-style set in the shared
  theme rather than scanner-owned colors. Defaults remain hardcoded and
  customizable internally; semantic scan tests are independent of palette
  assertions. Source font modifiers survive lexical accents without repainting
  token colors; validated names and interaction overlays retain precedence.

- Cache bounded fragment verification per immutable document view instead of
  rescanning the full IR on every local jump or history restoration. Use the
  existing one-million-step hard ceiling for target-index construction so large
  manuals such as `ffmpeg-all` can restore saved tab locations. Keep independent
  reference-inventory limits, duplicate/alias checks and transactional rejection
  of incomplete or ambiguous destinations; rebuilt snapshots are revalidated.

## 0.12.1 - 2026-10-08

This release publishes `mant`, `mant-loader`, `mant-engine` and `mant-ui` at
`0.12.1`, and `mant-sources` at `0.10.1`. The remaining six crates retain their
published `0.12.0` versions. Native v0.12 wire contracts and frozen snapshots
are unchanged. Users upgrading from before 0.12 should also read the
[0.12.0 release notes](https://github.com/BryanHeBY/ManT/releases/tag/v0.12.0)
for storage migration and client compatibility.

### mant-sources 0.10.1

- Share bounded Windows directory classification and native-byte comparison
  keys. Accept ordinary slash/backslash disk and complete UNC paths, preserve
  supported extended namespaces, and reject drive/root-relative paths,
  incomplete UNC and other device namespaces. Include configuration-directory
  and default/XDG suffixes in the final path bound without filesystem probing.
- Accept optional `[man] inherit_paths`, independently of `discover`, with both
  flags defaulting to true. Preserve omitted declarations separately from
  explicit values without changing the current single-file discovery behavior
  or introducing system-level application configuration.
- Share bounded, read-only configuration path expansion across `mant.toml`
  and personal `man.conf`: authored `~`, `~/`, `~\`, `%NAME%` and `%%` use one
  implementation. Insert environment values only once without shell evaluation,
  globbing or recursively expanding inserted tilde/percent text. Preserve native
  path bytes, use host environment-name case rules, and reject missing/empty
  variables, malformed expansions, control characters and paths exceeding
  4096 encoded bytes. Escape literal percent signs as `%%` in authored paths on
  all three platforms, including TOML literal strings. Directory-category
  environment values and `sources.toml` locations are not expanded again.

### mant-loader 0.12.1

- Use shared Windows validation and comparison for personal directives, path
  maps, fragment deduplication and final roots. Preserve disk/UNC roots, do not
  lossily merge native names, and prevent ambiguous Windows roots from reaching
  the manual index while retaining ordinary cwd-relative environment roots.
- Apply the shared expansion to every personal `man.conf` root, map and
  one-level `MANCONFIG` path. Retain absolute-root validation, bounded fragment
  globbing and per-line diagnostics; native system configuration dialects and
  environment directory/list overrides remain unchanged. TOML relative paths
  still resolve against their configuration directory.

### mant-engine and mant-ui 0.12.1

- Require the updated loader/source minimum versions so fresh registry
  resolutions cannot select a pre-expansion implementation. Public wire
  contracts and frozen v0.12 schema snapshots are unchanged.

### mant 0.12.1

- Require the updated source, loader, engine and UI minimum versions without
  changing native v0.12 wire contracts.
- Align Windows installer directory validation and comparison with the shared
  runtime fixtures. Preserve roots, path whitespace and extended namespace
  semantics; never equate `C:\` with `C:` or accept incomplete/device paths.
  Run pure helper checks on PowerShell hosts and retain isolated native Windows
  lifecycle coverage. Keep single-root storage, receipt ownership and PATH
  mutation boundaries unchanged.

### Installer scripts (outside crate source sets)

- Retain the existing minimal state-directory install receipt; print its path
  and explain optional legacy-file cleanup after successful installation and
  already-current checks. Keep ownership, migration and PATH behavior unchanged.
  Document that active receipts/directories, external tldr caches and still-used
  configuration/source paths must be retained; directory overrides are not
  rewritten. Do not introduce separate migration logs or cleanup-status files.

## 0.12.0 - 2026-10-08

This release publishes `mant-ir`, `mant-protocol`, `mant-codec`, `mant-loader`,
`mant-query`, `mant-render`, `mant-engine`, `mant-ui`, `mant`, and `libmandoc-rs`
at `0.12.0`, and independently publishes `mant-sources` at `0.10.0`.
The development notes below describe changes consolidated into the final
v0.12 contracts; intermediate unpublished forms are not compatibility baselines.
Published v0.11 and earlier schema snapshots remain unchanged. See the curated
GitHub Release for product highlights and user-facing migration instructions.

### mant-sources 0.10.0

- Unify application configuration, data and cache directories on Linux, macOS
  and Windows: `~/.config/mant`, `~/.local/share/mant` and `~/.cache/mant`.
  `MANT_CONFIG_HOME`, `MANT_DATA_HOME` and `MANT_CACHE_HOME` select final
  directories; XDG category variables supply shared bases on all three hosts.
  AppData and macOS Library are no longer implicit ManT storage fallbacks.
- Read optional bounded `mant.toml` with `[paths] data_home/cache_home` and
  `[man] paths/discover`. Move `sources.toml` to the configuration directory;
  retain the data-root base of relative local Git repository paths. Application
  environment overrides win over TOML; TOML wins over XDG/default data and cache.
- Add explicit installer-only legacy-storage migration, preserving originals,
  destination configuration, relative Git identity and installed source metadata.
  Refuse active updates, conflicting data, links/special files and oversized
  migrations. Ordinary discovery never migrates or creates storage.

### mant-loader 0.12.0

- Apply shared application settings to manual discovery and the private tldr
  cache. With `man.discover = true`, explicit TOML roots precede personal
  `man.conf` fallback roots, host discovery and supplemental roots. Empty TOML
  roots retain fallback; `discover = false` isolates explicit roots. Complete
  `MANT_MANPATH`/`MANPATH` overrides retain their existing semantics.
- Support the bounded personal `man.conf` directive subset on all platforms,
  retaining platform-native system configuration dialects. Preserve external
  tldr AppData/Library compatibility; missing Windows cache variables no longer
  prevent private-cache discovery. Add a configuration error to `TldrCacheError`.

### mant 0.12.0

- Retain only proven same-destination manual ownership with manual installation
  disabled on both installers. Windows same-version shortcuts require a working
  binary at the selected destination; old receipt versions are display-only.
  Serialize empty Windows ownership inventories as `[]`, never `[null]`.
  Use literal Windows file paths and normalize separators and dot components
  for directory/receipt/PATH comparisons. Cover install, relocation, upgrade
  and uninstall in an isolated Windows regression suite.
- Align one-line installer defaults, private path-resolution/migration bridges
  and doctor diagnostics with the shared directory contract. Upgrade known old
  default storage before activating the new binary; retain custom destinations
  and original configuration/data. Windows binaries now default to
  `~/.local/bin`; uninstall never removes this shared PATH entry. Internal
  installer receipts use the Unix-like state directory on all three hosts;
  legacy receipts remain readable for upgrade/uninstall without introducing a
  public `MANT_STATE_HOME` option. See `docs/configuration.md` for migration rules.

### libmandoc-rs 0.12.0

- Scope the MSVC C4701 false-positive exception to pinned upstream
  `mdoc_validate.c`: `rewrite_macro2len()` reads its numeric width only on
  branches that initialized it. Other upstream files and all owned shims
  retain their existing strict uninitialized-variable checks.
- Exclude generated Python bytecode and cache directories from the published
  test source set, including when explicit package includes override Git ignores.
- Replace the Rust `Node::macro_name: Option<String>` field with
  `Node::macro_token: Option<MacroToken>`. Typed `RoffMacro`, `ManMacro`, and
  `MdocMacro` identities cover the pinned named-token inventory; only unknown
  names retain owned strings. Known names avoid per-node string allocations.
  Update struct literals and macro matches. The optional serde representation
  retains the `macro_name` string property and canonical parsed-AST identities;
  this change stays within the unpublished v0.12 API.
- Reuse already checked strings during owned AST and table transfer, avoiding
  an extra copy for ordinary text while retaining both visible and native
  sentinel spellings where required. Strict UTF-8 validation, NULL/empty
  distinctions, transfer budgets and public ownership contracts are unchanged.
- Grow native `.tr`/`.char` converted word storage geometrically with the
  existing checked append helper. Translation lookup, protected escapes,
  replacement fonts and the pinned malformed-escape behavior are unchanged;
  the storage bound applies to each accepted append run, not the whole parser.
- Refresh the pinned mandoc CVS source again at 2026-09-27 13:09:54 UTC.
  `LIBMANDOC_VERSION` is now `cvs-20260927T130954Z`. At that refresh, the
  then-current 27 local patches replayed unchanged; upstream changed only
  `Makefile`, `NEWS`, and the table width calculation in `out.c`. This source
  refresh does not change the crate
  or document schema version.
- The preceding CVS refresh pinned the tree at
  2026-09-20 12:21:15 UTC. At that point `LIBMANDOC_VERSION` was
  `cvs-20260920T122115Z`; the source inventory records every upstream revision
  and SHA-256. Builds remain offline.
- Retain the owned Rust AST model, memory-only input, strict include roots,
  bounded parsing and per-thread session isolation. Native tokens and generated
  syntax now follow the pinned upstream, including distinct `P`/`LP` paragraphs,
  `soquiet`, and updated SYNOPSIS declarations. Consumers matching private
  upstream syntax should recheck their lowering rather than assume 1.14.6 trees.
- The optional native renderer follows the new upstream basic-unit layout:
  its default body indent is five columns and its HTML structure has changed.
  Output capture, UTF-8 width, limits and concurrent isolation remain supported.
  Update native-renderer golden output deliberately; this is not a change to
  ManT's own text/TUI renderer or its versioned document contracts.
- Follow upstream's deliberate removal of the nonportable `.St -xsh4.2`
  alias (`st.c` revision 1.17, 2022-01-13). It now emits an `unknown standard
  specifier` error diagnostic instead of generating the old standard text.
  Migrate sources to the supported, portable `.St -xpg4.2`; the old alias is
  not restored locally.
- Restack local changes into independent upstream-candidate fixes and explicit
  embedding policies. The active vendor source may be a pinned release or CVS
  snapshot; Git history owns earlier baselines, not parallel patch stacks.
- Preserve whether each native table row is data, a whole-row rule, or a
  per-column layout rule. Adding `Node::table_row_kind` is source-breaking for
  downstream exhaustive `Node` destructuring and struct-literal consumers, so
  the crate advances with the rest of the unpublished contract family rather
  than silently mixing the new snapshot with older lowering.
- Retain declared column widths in `Node::columns` and cross-scope closure
  evidence in `NodeFlags::broken`. Add `NormalizedListKind::Dash` and
  `DisplayKind::Unfilled`; the latter preserves source rows without replacing
  tab stops. Update struct literals and exhaustive matches. `table_start` now
  identifies the first executed table span, including a leading rule or empty
  row, rather than only the first data row.
- Add `EquationBox::gnu_ldots` as whole-token normalization evidence after
  macro expansion and before font splitting. Quoted text and fragments of
  tokens such as `ldots2` retain their literal spelling. Source-neutral IR
  receives the normalized text rather than interpreting token names itself.
- Add the optional public `Diagnostic::code` field and stable
  `DiagnosticCode::EscapeDepthLimit` and `InputProcessingLimit` classifications.
  Known safety omissions remain distinguishable from ordinary native warnings
  without matching diagnostic prose. Update `Diagnostic` struct literals and
  exhaustive code matches. Owned equation transfer and native cleanup avoid
  recursive stack growth while retaining depth, node and byte limits.
- Enable `compat-pandoc`, `compat-libbsd`, and `compat-gnu-eqn` by default,
  preserving the existing font aliases, `.Lb libbsd` catalogue entry, and
  qualified GNU `ldots` normalization. Each feature controls its corresponding
  `MANT_MANDOC_COMPAT_*` C macro. Embedders can select them independently with
  `default-features = false`; `render` and `serde` remain opt-in. Cargo feature
  selection applies to the linked crate, not individual parser instances.
  Core correctness and safety limits remain active without compatibility
  features; this configuration is not a pristine upstream reference.

### mant-ir, mant-protocol, mant-codec, mant-loader, mant-query, mant-render, mant-engine and mant 0.12.0

- Refresh the pinned mandoc source to `cvs-20261006T140200Z`. List width samples
  of the form `.macro text` use the text only; manual section suffixes can fall
  back to the first character for volume titles while keeping the full section
  and explicit volume precedence. Register a reproducible pristine oracle,
  replay active field fixtures against it, retain historical fixture identities,
  and recognize the updated native page headers in audit tools.
- Organize document validation, Markdown artifacts and table projection, shared
  roff flow, and TUI lowering into private modules with explicit responsibilities.
  Group large row, table and reference test suites by contract with shared
  fixtures. Existing execution state, public APIs and regression assertions stay
  intact.
- Resolve adjacent Markdown block seams from exported syntax, authored hard
  rows and explicit spacing. Fences, rules and nested list/definition content
  no longer gain blank rows on repeated import/export. Leading hard rows use
  an interruptible newline entity; artifacts and detached fragments share the
  same assembly while retaining links, original owners and search byte ranges.
- Classify Markdown fragments by authored rows, retained positive spacing and
  actual block syntax independently of navigation. Root, section and nested
  navigation cannot turn thematic rules into Setext headings, create empty
  paragraphs or discard spacing-only containers. Separate unsupported text and
  inline equations keep hard row boundaries. A literal with no children emits
  no fence; an authored empty literal row remains a code block. Original IR,
  link identities and mapped owner ranges are retained. Retained ordered
  markers keep their original ordinals and required CommonMark framing;
  inherited final-item spacing and authored table data rows remain physical.
  Source hard tails and EOF spacing are consumed once using the last leaf's
  syntax, without changing the raw HTML reader policy.
- Preserve zero-width definition navigation through final Markdown block
  assembly without adding paragraph gaps. Retain hard tails, explicit BODY
  spacing, nested list and rule syntax, and original owner ranges. Navigation-only
  list paragraphs do not add a copied marker gap; authored rows and spaces remain.
- Unify effective definition BODY selection across text, TUI and both Markdown
  projections. Borrow the original block index and leading boundary with
  `DefinitionBodyRef`; empty prose and navigation-only roots retain their
  anchors without interrupting a shared row. Preserve authored literal rows,
  hard breaks, positive spacing and subsequent blocks. Existing convenience
  accessors delegate to the same rule; the unpublished v0.12 wire is unchanged.
- Preserve nested definition word and row boundaries in portable Markdown
  tables instead of inserting a colon. Keep executed leading BODY spacing,
  authored whitespace and owner ranges through actual Markdown readback.
- Reuse prepared physical-cell receipts for early and late text table fallback,
  avoiding invented blank rows for no-output cells while retaining authored
  empty literal rows and completed spacing. Apply a shared definition row's
  origin after HEAD/BODY composition so an open tail's hint survives.
- Make `Inline::LineBreak` a pure hard boundary. Paragraphs, literal blocks,
  headings, and typed `DefinitionTerm` labels own optional sparse `inlineLayout`
  row hints; styles and links remain transparent. Update consumers and struct
  literals, regenerate the unpublished v0.12 schema, and reject the retired
  line-break indentation and bare term-array shapes. Execution-proven first-row
  positioning no longer becomes searchable or copyable text; authored spaces
  and NBSP remain content. Preserve separate first/wrapped origins and open
  tails, with strict hint budgets and checked owner-relative mappings.
- Treat ordinary Markdown paragraph, heading and definition-label row hints
  as reading layout, without exporting generated NBSP into body text. Preserve
  authored whitespace, hard rows, styles and link identities in one shared
  inline encoding context. Share terminal list markers and inherited item
  spacing across reading consumers; keep literal export policy separate.
  Preserve authored row-edge spaces/tabs and independently whitespace-only
  definition roots instead of applying the retired Markdown trimming policy;
  navigation-only roots still contribute no text or hard row.

- Dispatch owned roff, man and mdoc macros by typed native identities throughout
  lowering, sharing the same control and enclosure classification. Visible
  text, links, field execution and source-neutral IR contracts are unchanged.
- Keep native audit profiler macro-name JSON usable without enabling the
  optional `libmandoc-rs/serde` feature, and migrate target profiler test nodes
  to the typed macro field.
- Open TUI manual links and manual catalog entries with their native target plus
  an available cached command quick reference. Add `LoadPolicy::ManualWithTldr`
  independently of source selection: explicit and resolver-selected section `1`
  and `8` families may attach tldr; API and other non-command pages do not.
  Keep registered Markdown, tldr-only fallback and cache updates outside this
  policy. History reopens follow it; explicit CLI `--manual` still excludes tldr.
  Update exhaustive `LoadPolicy` matches; serialized v0.12 contracts are unchanged.

- Extend the still-unreleased `v0.12` document wire with parsed equation
  structure and reject a conflicting readable text projection. Outline,
  excerpt, explanation, search, and scope results expose known content loss
  separately from semantic coverage and pagination. The `v0.12` fixtures and
  schema snapshot now describe this current unpublished shape.
- Advance the unpublished native request, document, outline, excerpt,
  explanation, search, scope, and catalog contract family to `v0.12`. Published
  `v0.11` golden contracts remain checked in and unchanged. All affected Rust
  crates use `0.12.0` and `^0.12.0` internal dependencies; `mant-sources`
  advances independently to `0.10.0` for the storage/configuration changes.
- Separate `DefinitionItem.head_body_relation` / `headBodyRelation` from
  `DefinitionLayout.body_alignment` / `bodyAlignment`. The closed relation
  defaults to `{"type":"separate"}`; `shared` contains only `wordBoundary`
  (`joined` or `separated`). Alignment (`after-term` or `indented`) remains an
  independent preference. Joined words receive no synthetic separator, including
  at exact field capacity. Move the convenience accessor to
  `DefinitionItem::inline_term()` and synchronize all consumers and strict
  unpublished v0.12 wire contracts; reject retired or mixed carriers.
- Retain inferred hanging declarations with nonzero continuation indentation
  as their original paragraph under a plain list owner. Preserve sparse row
  hints, source ranges, complete Block0 forms, multipart name bindings, templates
  and bounded-recognition diagnostics. Ordinary preferred IDs remain unchanged;
  a generated collision suffix may change with the corrected owner topology,
  while authored anchors and current owner addressing remain intact.
- Use one accepted inline body for reading, Markdown, search and copy. Retire
  the unpublished intermediate `Inline::PortableDisplay` variant,
  `portable-display` / `display` wire shapes, and `MarkdownOptions.native_text`
  option. Remove these from downstream constructors and consumers. Native
  `.Bx` glyphs and accepted link URI text are no longer replaced or hidden by
  a second spelling; owned AST `Node::native_text` and `TableCell::native_text`
  remain execution evidence.
- Add `Block::Table.column_preferences` / `columnPreferences` for optional
  source-neutral widths, gaps, advance limits and excess-field capacity.
  Producers resolve mdoc's source rules; readers measure their actual viewport
  before bounded placement or source-order stacking. Reject the retired
  `columnWidths` field in the unpublished v0.12 wire. Explicit zero constraints
  remain distinct from absence, and generated positioning has a separate budget
  that never limits authored content. Column preferences and table cells require
  JSON objects; positional arrays are rejected.
- Preserve current data-row closures with `TableCell.break_after` / `breakAfter`,
  independently of open literal tails and completed empty rows. Keep hard rows
  through nested tables, responsive fallback, Markdown readback and actual
  JSON/UI copy and link ranges. Closing an existing empty data row preserves
  that row; a closure never creates an additional blank row.
  Add `ListKind::Dash` for distinct dash markers, with shared list defaults.
- Add the closed `TableRow.kind` fact (`data`, `horizontal-rule`,
  `double-horizontal-rule`, or a per-column `layout-rule`) to `mant-ir` and the
  native protocol family. Add the closed `TableCell.kind` fact so partial tbl
  layout rows and data-cell rules remain visible beside ordinary cells without
  leaking ignored operands. Code constructing `TableRow` or `TableCell` must
  initialize the new fields. Text and TUI renderers now preserve empty table
  rows and distinguish whole-row, per-column, single, double, connecting, and
  isolated rules instead of inferring them from cell contents.
- Preserve equation operands, sequence and operator grouping, decoration
  scope, and independently authored fences, including half-open intervals.
  Unequal matrices use a compact column representation when rectangular
  expansion would exceed the projection budget, retaining every actual operand
  without quadratic separator growth.
- Bound recursive structure by its final position in query-shaped JSON,
  including surrounding lists and styled inlines. Deep equation or document
  subtrees retain readable text with semantic-coverage diagnostics rather than
  producing JSON that ordinary readers cannot deserialize. Equation text leaves
  retain `summarizedOperandGroup` when their parent still needs grouping;
  Rust `EquationExpression` constructors must initialize the corresponding
  `summarized_operand_group` field.
  Actual native truncation instead reports content-coverage loss; summarizing
  structure alone does not make `contentComplete` false.
- Reject inbound document, outline, excerpt, explanation, search, and scoped
  responses whose completeness summaries contradict retained coverage findings
  or known incomplete children. Omitted summaries still default to complete
  only when consistent with retained evidence. A false summary remains valid
  when bounded transport has omitted the detailed diagnostics.

- Adopt `libmandoc-rs ^0.12.0` through the roff loading path. Paragraph font
  resets cover the newly preserved `P` and `LP` tokens. Standalone `soquiet`
  redirects use the same exact-name and confined-source rules as `so`.
- Require the updated codec/loader in downstream production dependencies so a
  fresh resolution cannot mix the CVS parser with pre-migration lowering.
  Published v0.11 protocol shapes and schema snapshots remain unchanged. No
  release tag is implied by these notes.
- Select all three native compatibility features explicitly in `mant-codec`
  and `mant-loader`, preserving ManT's reading policy independently of the
  native crate's implicit defaults.
- Reduce native text recording overhead in `mant-codec`'s `roff` feature by
  batching ordinary text runs and avoiding repeated UTF-8 conversions and
  width scans for printable ASCII. Active word-end breaks, suppressed blanks,
  control cells, zero-width glyphs and Unicode retain their ordered execution
  paths. Text, Markdown and JSON output remain unchanged; public APIs and the
  unpublished v0.12 wire contract are unchanged.
- Avoid temporary decoder and text-run buffers for escape-free, terminal-safe
  roff text. Active escapes, pending breaks, zero-width glyphs and control
  cells keep their existing ordered execution. Final field scans copy native
  cells and registers without duplicating unrelated projection ownership.
- Reduce canonical Markdown source-mapping overhead by eliminating temporary
  strings for each visible character and directly mapping unchanged text.
  Visible search retains exact UTF-8 source spans, escaped prefixes, entity
  fallback and code-span line-ending normalization. Public APIs and the
  unpublished v0.12 wire contract are unchanged.
- Reduce Markdown encoding passes and temporary allocations: semantic export
  eligibility runs only when requested, row/style/code/link escaping writes
  into shared buffers, and transparent labels retain their common inline
  context. Angle-URL recognition scans forward without repeatedly searching
  accumulated suffixes, including malformed openings. Canonical output,
  supported styles, link policy and artifact ownership remain unchanged.
- Execute visible link labels, SYNOPSIS names, definition heads, generated
  punctuation and literal content in the same text state as ordinary prose.
  Output ownership changes no longer terminate continuations or pending
  zero-advance glyphs. Source-line flags, including repeated coordinates from
  macro expansion, determine no-fill boundaries before handler dispatch.
- Restore mdoc BODY scopes using actual font-stack checkpoints, retaining
  updates to surviving slots and the independent previous-font register.
  Cross-scope closes execute post once; display restoration occurs at the
  executed close rather than overwriting later `.nf` state on helper return.
  Man macro pre/post font selections remain observable through subsequent
  `\fP`, even when a paragraph return preserves its active text tail.
- Keep `.UR`/`.MT` bodies structural: paragraphs, list labels and nested links
  retain their content and boundaries. Truly empty bodies use the address as
  clickable text; control-only bodies remain distinct. Generated terminal
  delimiters execute even for empty targets, so link eligibility cannot change
  subsequent continuation, word-end break or zero-advance consumption.
- Retain independent `.Pp` paragraph spacing in raw mdoc no-fill flow, including
  preceding `.sp` and continued lines. Execute `.fi`/`.nf` line boundaries in
  both macro packages even when the requested mode is unchanged, without
  inserting extra blank rows or changing counted alignment-group behavior.
- Preserve literal `.IP`/`.TP` tags such as shell editing keys `#`, `=`, `*`,
  `^` and `$`. Only a complete, source-proven named bullet is converted into
  a bullet list; plain punctuation and `o` retain their authored spelling.
  Ambiguous unstyled marks remain presentation-only rather than inventing
  semantic terms or values; explicitly marked key names remain addressable.
- Keep legacy `.UC`/`.AT` metadata and `.DT` tab-control operands out of
  printable fallback in root, filled and literal content.
- Treat successfully decoded empty table cells as valid results: zero-width
  `\&` and font controls no longer reappear as visible source text. Escaped
  literal backslashes and diagnostic-bearing unknown content remain intact.
- Apply table fonts before decoding each cell and restore its local font scope
  afterward. In-cell `\fR`/`\fP` switches remain effective; CR/CB/CI code
  presentation is separate from the execution register used by later text.
  Optional source-backed cell enrichment has a cumulative page budget and
  retains native payload on refusal. Delimiter-like equation text in native
  table cells stays opaque rather than being reparsed with an invented eqn
  environment.
- Derive typed external targets for bibliography `%U` and canonical RFC `%R`
  fields while preserving their authored labels. Native reading of a
  label-replaced `.Lk` retains `label: uri` instead of hiding the address.
- Preserve executed paragraph distance when a `PP`/`P`/`LP` body contains only
  formatter controls before a following relative scope. Empty lowered content
  no longer cancels the source's blank row; `PD=0` and section-initial behavior
  remain unchanged.
- Keep a definition label on its own line when the start of its body executes
  a line-boundary request. `TP`/`IP`/`TQ` fitting no longer loses that boundary
  while lowering a detached body; later requests do not retroactively affect
  the label, and ordinary run-in definitions retain their layout.
- Resolve mdoc `Sx` links from their authored section phrase rather than their
  formatter-mutated label. Persistent `Sm` or zero-advance state can still
  change the displayed spelling without silently redirecting the typed link.
- Preserve native sibling adjacency while executing `An` state in section
  headings, so `Fl` and `Pf` retain their source-defined joins. Heading and
  diagnostic-list font scopes now also retain the terminal previous-font
  register effects consumed by later `\fP`. Structural heading breaks remain
  visible in document content, while outlines, breadcrumbs, and tabs derive a
  normalized single-line label instead of exposing a replacement character.
- Keep mdoc inset and diagnostic heads, their generated one- or two-cell gap,
  and the first body word in one formatter execution stream. Zero-advance
  glyphs can therefore be overwritten at the native head/body boundary
  without turning an IR ownership split into a spurious line flush.
- Consume definition fields from ordered native cell writes, including
  zero-width cells, pending glyphs, automatic separators and explicit breaks.
  Accepted prefixes cannot be revoked by a later rejected suffix, and rejection
  retires with its own field rather than deleting a subsequent BODY paragraph.
  Physical row ownership crosses HEAD/BODY independently of semantic names or
  whether the projected label contains non-whitespace text. Responsive HANG
  reading retains words lost solely to device margin overflow; explicit
  word-end break rejection continues to follow the pinned CVS contract.
- Preserve definition-field execution across repeated `.mc` requests. Each
  flush now recomputes the remaining row width, retains fixed-width blank
  glyphs, and distinguishes empty formatter words from visible cells. `.ti`
  keeps its preceding field boundary without rendering the device-specific
  temporary offset as document padding.
- Resolve automatic paragraph distance and empty-TEXT vertical requests
  through the same negative `.sp` cancellation state. `VerticalSpace` carries
  completed blank rows, not requests for consumers to execute again. Completed
  rows survive output drains and semantic wrappers once; empty formatter words,
  `\&` cells and raw empty TEXT keep their distinct native behavior.
- Recognize declaration names only from complete accepted source evidence.
  Font wrappers and native operand boundaries no longer split or invent names;
  comma-separated options with bare, delimited or uppercase parameters retain
  their exact selectable spellings. Share parameter token syntax between
  declaration restarts and complete-head validation, retaining capitalized,
  mixed case, underscore-prefixed and Unicode parameters while keeping quoted
  values and parameter-internal dash spellings opaque. Hanging `.HP`/`.IP`
  content receives entry ownership only when its declaration is proved, without
  changing authored prose or treating argument tokens as option names.
- Bound recognized option groups to 256 explicitly spelled names. When native
  `Fl` evidence proves omitted selectors, `manual.semantic-entry.name-limit`
  reports semantic coverage loss while retained prose stays content-complete.
  Uncertain prose alone does not prove known semantic loss.
- Preserve leading and repeated Markdown hard rows with the shared canonical
  `<br />` grammar for paragraph and list phrasing. Local phrasing parses reuse
  the full document's reference definitions, so full, collapsed and shortcut
  links retain targets and original input ranges before or after the hard-row
  block; headings and ordinary HTML retain their separate parsing rules.
- Encode joined definition text and omitted Manual/Section link wrappers in
  one inline context. Representable adjacent strong, emphasis and code spans
  read back without exposing delimiters as text. Where CommonMark cannot
  express a joined-word emphasis boundary, export flattens that style while
  retaining every glyph; native IR and JSON keep the original style. Original
  IR identities and artifact ranges remain separate. Resolved BODY hard rows
  and positive leading spacing remain hard or paragraph boundaries, while
  Markdown may simplify numeric vertical distance and export literal
  descriptions as separate fences.
- Classify native input-execution and escape-budget omissions as known content
  loss throughout document and query responses. Safe partial content remains
  available with false completeness summaries; ordinary warnings do not imply
  lost text, and fatal native errors remain errors.

### mant-ui 0.12.0

- Remove dialog ellipses from Manual, Navigate and Search action labels so
  they cannot be mistaken for clipped text. Actions and shortcuts are unchanged.
- Add current-document Outline search with `Ctrl+G`, a Search-menu action and
  shared bottom-field editing with independent page/outline query state.
  Match complete titles, entry names/forms and existing reference labels/targets;
  exclude synthetic group labels, counts and tree chrome. Count nodes once and
  retain logical field ranges across truncation, wrapping and resize. Highlight
  hidden-hit context, reveal visited ancestor paths temporarily and keep the exit
  position visible without overwriting user folds or opening linked documents.
  Bound search text and result inventories and disclose partial coverage. Reset
  Outline results on snapshot replacement; n/N resumes the last used confirmed
  scope. Update keyboard help, reader documentation and the self manual.
- Add case-insensitive `Alt+M/E/V/N/S/H` menu access and menu-local letter
  switching alongside the existing F10 and arrow-key controls. Underline only
  each title's initial without changing title/tab widths or colors.
  Show contextual keyboard guidance while menus are open and expand TUI help
  to include the controls. Preserve reading/search state on dismissal and keep
  document-finder, reference-chooser and help input modal. Keep right-side
  popups visible on narrow terminals with matching mouse-hit positions.
- Scan complete preformatted blocks with dependency-free, language-neutral
  lexical rules for mixed command, source-code and configuration examples.
  Extend common keywords, keep URLs and parameter values out of comment/option
  accents, distinguish shell prompts from variable/expansion markers, and
  retain Git-style brackets and tldr-style placeholders without rewriting text.
  Preserve multiline quote/comment state across authored spans and hard rows;
  cache accents before wrapping and keep emphasis/name/link styles stronger.
  Let native code fonts supply the neutral base without erasing token colors.
  Apply the same cues to every language tag, including self-manual `text`
  synopses; blocks exceeding 64 KiB use neutral text. Align option names with
  green parameter entries and conservative command heads with peach tldr
  commands, leaving teal to headings. Brighten Git-style brackets and choice
  markers; restrict angle placeholders to command/option contexts.
- Shorten synthetic outline labels to `Entries` and `Doc Refs`. Distinguish
  coral entry groups, lavender reference groups, cyan underlined references and
  yellow inventory notices;
  keep outline sections blue and body headings teal. Inline code now uses
  neutral text with a subtle background. Resolve outline/body colors and font
  modifiers through private semantic theme roles, with separate selection and
  search overlays and a hardcoded default theme.
- Keep complete Unicode graphemes together in document wrapping, including
  combining marks, flags and joined emoji across source styles. Search,
  selection, copy and link hit testing now use the same terminal-cell geometry
  as the rendered glyphs. A glyph wider than the entire viewport is replaced
  once for display while its original text remains searchable. Selection
  copies the visible replacement in this narrower-than-one-glyph case.
- `mant` requires `mant-ui ^0.12.0` for this fix.
- Project links from source scalar ranges only after forming complete row
  graphemes and expanding tabs. A link covering part of one glyph remains
  clickable; distinct targets sharing a glyph require explicit navigation
  rather than silently opening the first target.
- Preserve hard rows in multiline `Unsupported` fallback rather than replacing
  newlines with `�`. Apply resolved inline row origins, definition word seams,
  shared literal first rows and declared table widths through reading, explain,
  hit testing, selection and copy. Semantic link wrapping does not add or remove
  physical rows, and fallback addresses retain clickable ranges.

## 0.11.0 - 2026-09-11

This release prepares `mant-ir`, `mant-protocol`, `mant-codec`, `mant-loader`,
`mant-query`, `mant-render`, `mant-engine`, `mant-ui`, and `mant` at `0.11.0`,
`libmandoc-rs` at `0.10.0`, and `mant-sources` at `0.9.3`. These are independent
crate versions, not a return to lockstep publication. The v0.11 development
notes below describe the changes consolidated into this release; intermediate
unpublished APIs and schemas are not compatibility baselines. The final
checked-in v0.11 contracts supersede those intermediate forms, while published
v0.10 and earlier schema snapshots remain unchanged.

- `mant` exposes independent `roff`, `tui`, `pager`, `mcp`, and `update` Cargo
  features, all enabled by default. Minimal builds retain direct Markdown and
  cached-tldr queries, schemas and offline inspection; disabled execution flags
  are omitted from help. Native catalogs remain read-only metadata even without
  a parser. Protocol schemas continue describing the complete contract.
- The unpublished `mant::run_process` entry is synchronous; remove `.await` at
  native process call sites. Only an explicit MCP session creates its runtime.
  `mant::run` and the component crates remain the embedding interfaces.

- Explicit tldr update implementation moves from `mant-engine` to the `mant`
  host. The engine's former `tldr-update` feature and updater exports are
  removed; all library feature combinations remain read-only. CLI maintenance
  behavior and the independent update response schema are unchanged.

### mant-engine 0.11.0

- The engine now exposes complete-request validation and loader/query workflows
  only. Import memory parsing from `mant-codec`, local acquisition from
  `mant-loader`, pure snapshot queries from `mant-query`, and report formatting
  from `mant-render`; temporary engine forwarding exports are removed.
  Replace `query_markdown_text` / `query_roff_bytes` with loader `load_*`
  functions when no query execution is needed. Shared semantic values remain
  in `mant-ir` and process contracts in `mant-protocol`.

### mant-ui 0.11.0

- Sidebar siblings now align independently of whether they contain entries,
  references or subsections. Tree guides use the final parent-linked forest;
  expanded last siblings and wrapped title/badge rows no longer suggest false
  nesting. Scrollbar reflow retains the final row-to-node hit mapping without
  changing document structure, selectors or reference targets.
- The reader is an embedded component with explicit grouped host services;
  native terminal acquisition, clipboard/open delivery and static paging move
  into `mant`. It can be driven from an existing event loop without creating
  an asynchronous runtime or loading documents itself.
- `App::from_shared(ReaderOptions)` accepts immutable `Arc<ResolvedContent>`
  snapshots. Current content, loaded scope, copy requests and navigation reuse
  the exact snapshot; equal addresses do not merge different revisions. The
  borrowed convenience constructors remain available with documented copy
  costs. Page changes now cancel stale queued sidebar-resize work.

### mant-render 0.11.0

- New independently usable presentation boundary formats existing IR and
  protocol DTOs as body text, JSON, and outline/excerpt/search/explanation
  reports. It owns semantic style composition and borrowed grapheme-safe cell
  slices, without loading documents, executing queries, enabling native codecs
  or controlling a terminal. Document Markdown encoding remains in `mant-codec`.
- Unreleased `mant-engine` consumers must import report functions from
  `mant-render`; there is no engine rendering facade. Presentation roles,
  name-style maps, reference badges and catalog formatting likewise move from
  `mant-protocol` to `mant-render`. Stable entry label modes and kind labels
  remain in protocol. Copyable destinations use `mant_ir::LinkTarget::to_uri`
  rather than the removed `reference_target_uri` wrapper. This Rust API owner
  change does not alter the v0.11 wire schema or independent crate versions.

### mant-query 0.11.0

- Pure outline, content selection, explanation, search and reference projection
  now have an independent crate. Queries borrow existing IR or a validated
  `QueryScopeView`; they do not depend on local discovery, loading or rendering.
  Global collection ordering, paging, content budgets and coverage are unchanged.
- Markdown-scope search retains the explicit non-native codec dependency for
  canonical text and source mapping. Use `mant-query` directly for existing
  snapshots; `mant-engine` continues composing complete load-and-query requests.

### mant-loader 0.11.0

- New read-only loading boundary owns installed-document discovery, bounded
  local inputs, manual roots, cached quick references, and ordered scope
  traversal. It accepts `LoadSpec` and `LoadPolicy`, independently of query views.
  `mant-engine` composes this loader with request validation and query execution.
- Default features support Markdown without compiling a native parser or source
  acquisition backend. The explicit `roff` feature enables native manual loading;
  unsupported native inputs return a capability error before native acquisition.
  Source updates remain explicit host operations. Existing engine consumers use
  `LoadPolicy` in place of the former `QueryPolicy` name.

### mant-codec 0.11.0

- New independently usable memory-only codec: Markdown and tldr are available
  by default; `roff` explicitly enables native man/mdoc lowering. Source labels
  do not authorize file reads or includes. Semantic recognition and Markdown
  annotation import/export share one implementation, separate from loading,
  querying, and report presentation.
- Canonical Markdown artifacts borrow source IR and keep text, owner ranges,
  and lazy anchor maps together. Detached report fragments use
  `MarkdownFragmentOptions`, which cannot request unchecked semantic metadata;
  whole-document semantic export retains its representability checks.

### mant-sources 0.9.3

- Reject non-portable archive member components before host path assembly,
  including drive-relative prefixes, alternate streams, reserved Windows
  devices and trailing dots/spaces. This intentionally tightens archive
  acceptance on Unix too; native configuration path syntax is unchanged.
- Reject FIFO and other non-regular configuration/metadata inputs without
  blocking source discovery, doctor or updates. Preserve user configuration
  symlinks while rejecting managed metadata links at the Unix open boundary.
- Tar source updates now validate the entire remaining gzip/zstd transport
  after the tar end marker, including checksums, truncated trailers and
  concatenated compression members. Trailing zero padding consumes the same
  expanded-byte budget; nonzero suffixes and concatenated independent tar
  archives are rejected before activation. One tar stream split across
  compression members/frames remains supported. Previously, stopping at the
  tar marker could accept an invalid compression trailer or unchecked tail.

### Ongoing v0.11 development

- Unpublished v0.11 diagnostics now require explicit `impact` (`none` or
  `semantic-coverage`). Producers and IR validation declare coverage failures;
  queries and semantic Markdown export consume the same source-neutral signal
  instead of recognizing private parser codes. Custom producers must populate
  the field; missing or unknown impacts are rejected. This deliberately changes
  only the unreleased v0.11 schema and does not imply exhaustive semantic recall.

- Terminal setup now releases already registered signal handlers if a later
  handler registration fails. Normal teardown and explicit signal termination
  share the same single-owner cleanup path without changing inherited masks.

- Reference target copying now emits reusable link destinations rather than
  display labels. Shared IR URI conversion preserves Markdown document suffixes,
  literal manual-name parentheses, percent signs and fragments; unsupported
  representations are rejected instead of silently changing the target.

- `mant-ui` keeps combining marks and joined emoji intact in associated outline
  labels, including wrapping and narrow-sidebar clipping. Reference badge limits
  also stop at complete grapheme boundaries without increasing the scan budget.

- Associated heading/form references now appear on their existing outline rows,
  independently styled from entry names. TUI `O` opens a source-aware reference
  chooser and `Shift+Y` copies a chosen target; content Enter/expansion stays local.
  Body references keep their groups and the full occurrence inventory is unchanged.
- Unpublished v0.11 outlines retain exact entry `owner` coordinates, and validated
  form associations carry their semantic owner. Offline clients can join these
  structural facts without guessing from IDs or labels; partial pages never prove
  target uniqueness. Regenerate consumers from the current v0.11 schema.
- Bundled manuals validate actual cross-document links in their installed namespace,
  document native `man:` authoring/export rules, and distinguish current upstream
  references from the vendored mandoc 1.14.6 contract.

- `mant-ui` 0.11 adds collapsed document/manual reference groups backed by original content occurrences. Selecting a reference reveals its source; Enter opens it and Shift+Y copies its target. Wrapped headings, terms and table cells retain their source positions across resize. Failed or ambiguous destination fragments leave the current page, tabs and history unchanged. Exact catalog addresses no longer fall back to another source, and unqualified manual links retain manual-only resolution without inventing a section.

- `mant-ir`/`mant-protocol`/`mant-engine` 0.11 separate content reads from link discovery. `ContentSelector` replaces string selectors: use closed path/ID objects in request JSON and MCP, and `path:...`/`id:...` in the CLI (bare canonical paths remain accepted). Names and aliases belong to explain, not read/outline-root fallback. Same-named entries remain independent evidence; duplicate IDs still report ambiguity.
- Outlines expose an independent bounded reference inventory with exact/lower-bound/unknown counts, occurrence paging, source-read coordinates and staged target resolution. Default summaries select document/manual links without cloning all labels/forms or loading target pages; `none` skips traversal. `DocumentReference` is shared by semantic relationships and scope; scope uses the same walk, preserves relation source order and discloses incomplete outbound scans.
- The unreleased v0.11 request/response schema changes in place, including authoritative heading content, typed selectors, reference records and scope scan coverage. Consumers must regenerate from the current v0.11 schema; paths/positions remain snapshot-local and do not detect stale coordinates across edits. No published protocol snapshot is changed.

- Pager search indexes visible physical rows rather than ANSI escape bytes,
  including colon-form colors. A query with no matches preserves the viewport
  instead of panicking; wrapped-row regex anchors retain physical-row semantics.

### Parent-relative document geometry (unreleased v0.11)

- Document and section headings now preserve their original inline links and
  styles. A Markdown H1 is retained once as visible content, including in a
  heading-only document. The unreleased IR/schema replaces plain section
  titles with `Heading`; native bibliographic metadata remains distinct.

- Captured `ce`/`rj` requests now execute embedded line breaks before their
  group-end flush in every fill mode, matching the selected mandoc behavior.
  Ordinary `br` remains unchanged; font and fill state still propagate.

- Roff control operands no longer leak into body text or create phantom
  paragraphs in filled, no-fill and nested display paths. Shared control
  classification preserves supported state changes. `ce`/`rj` retain their
  actual counted content and line boundaries while omitting device alignment;
  their control count is not mistaken for a printable word.

- Retained mdoc `Pp` requests in literal/unfilled displays add their own
  paragraph spacing even after `sp` or a continued word, with targets kept
  after the gap. Display predecessor detection now shares native logical
  sibling rules with inline lookahead: font-only words and retained empty
  scopes count, but comments and transparent controls do not.

- No-fill rows now follow executed native AST events, not source-line gaps:
  skipped conditionals and unused macros cannot invent whitespace, repeated
  and trailing empty rows survive, and `sp` operands never become body text.
  Explicit requests retain the shared gap limit. Literal content containing
  just one empty row is distinguished from an anchor-only block.
- Nested mdoc displays preserve their own offset, mode, targets and inherited
  predecessor spacing, then restore the outer origin. Native nested-display
  portability warnings remain visible. TP/TQ run-in fitting uses only the final
  open label row, consistently in CLI and TUI.
- CLI document/section/node facades preserve source section spacing and tail
  requests. Literal first/last blank rows are no longer trimmed, including
  Markdown fences and excerpts; page-title furniture remains a separate gap.

- TUI narrow views reduce excessive first/continuation indentation together
  to preserve a readable content area. Resize does not rebuild semantic
  indexes or alter source positions; links, search and visual-cell selection
  use the same wrapped cell map, including one/two-column fallbacks.

- Resolve source paragraph gaps before presentation; preserve independent
  consecutive spacing requests, explicit zero and Markdown rule boundaries.
  Transparent containers share the 4096-row gap budget instead of multiplying
  it. Native overflow is diagnosed. First list-paragraph gaps precede the whole
  marked item; first paragraphs in relative scopes retain source predecessors.
- `ListItem.layout: ListItemLayout` preserves exact per-item paragraph distance,
  including changes within one recovered man list. Missing spacing inherits
  compactness; explicit zero suppresses it. Rust producers must initialize the
  new field (usually `ListItemLayout::default()`); the unpublished v0.11 schema
  includes the closed object. Headless continuations retain independent `sp`.
- TUI zero-width targets no longer manufacture rows, reset pending gaps or add
  a synthetic term gap to body-only definitions. They resolve at the next
  visible row, or the document-end sentinel when no content follows.
- Tables with signed outdents use source-order stacked cells at the actual
  parent origin, preserving links and exact anchors instead of prematurely
  clipping cell-local positions. Ordinary nonnegative tables retain columns.

- Paragraph layout now has `continuationIndentColumns` for hanging hard/soft
  lines. Man `HP` preserves this geometry and updates the prevailing tag width;
  `in` executes bounded literal positions with CVS HEAD's macro-base restore
  semantics rather than groff's previous-position swap. mdoc ignores `in`.
  Literal-mode boundaries consume the hanging first line, including empty
  transitions. Entering `HP` while already in no-fill mode preserves its first
  physical line separately; continued lines and literal blank rows remain intact.
- Definition layout now carries resolved signed `bodyIndentColumns` and
  `minTermGapColumns`; native man tag widths, relative-indent scopes and mdoc
  list/display styles retain their actual geometry. Source distances are
  accumulated before cell rounding. Reconstructed lists and continuations
  rebase only their moved roots, preserving source body columns.
- `mant-ir` layout indentation is now signed and relative to the actual content
  parent. The closed layout object rejects unknown fields. Source lowering
  keeps source positions separate from IR parent origins; reparenting changes
  only the moved root, not every descendant.
- `mant-render` text and `mant-ui` compose parent origins once, share marker
  collision and cell-width rules, and preserve separate source term lines
  instead of inserting commas. Zero-width targets do not introduce blank rows.
  Markdown list nesting no longer multiplies the section's indentation.
- `mant-ir` exposes pure geometry helpers; the unpublished v0.11 schema
  reflects signed block origins. Consumers must not treat these displacements
  as unsigned cumulative margins.

### Recovered declaration context (unreleased v0.11)

- Preserve consecutive native declaration groups as optional definition-list
  annotations without changing physical owners, names, source positions or
  layout. Explanation responses carry a page-local context pool, separate from
  alias evidence, so empty short declarations can retrieve their group's
  explanation even with a one-owner result limit. Scope pools are document-local.
- Extend the unpublished IR and explanation schemas together. Consumers must
  check support references and `supportOmitted` as well as the owner's content;
  an empty independent description no longer means no explanation is available.
- Copy and display each context once, validate owner-local position references,
  and reserve direct bodies/context before optional mention previews. Preserve
  headless `IP` continuations after nested definitions, including Bash mapfile's
  callback, clearing and return-status notes.
- Reject ordinary command argument alternatives and adjacent environment
  template slots as executable names while retaining complete forms. Recover
  independently bounded long options after a pattern head, including GNU gzip's
  `--fast` and `--best`, without expanding the pattern.
- Keep base foreground/font state at its original visible position during pager
  search; matching overlays no longer move wrapped-row colors past the glyphs.

### Independent native definition ownership

- Independent man `IP`/`TP` and mdoc `It` declarations no longer share a body
  merely because they are compact or preceding items are empty. Explicit `TQ`
  head continuations still have one owner; multiple forms never imply aliases.
  This intentionally splits formerly merged IDs/paths and can return several
  direct declarations of the same name. An empty declaration retains its form
  and source; separately labelled declaration-group context can make the
  following explanation accessible without borrowing its physical ownership.
- Complete `TP` tags using named roff bullet escapes now become ordinary list
  items rather than semantic `•` entries. Literal operator definitions remain
  addressable; this is not a global punctuation filter.
- Declaration separators now respect bracket nesting and styled parameter
  boundaries across inline wrappers. Argument alternatives no longer introduce
  spurious command names; explicit subsequent declarations and literal shell
  operator names remain supported, without rewriting their original forms.
- Hanging paragraph recovery now requires a complete declaration head.
  Environment groups no longer salvage isolated names from rejected prose,
  and ordinary option explanations cannot claim later indented examples as
  new definitions. Explicit diagnostic/term definitions remain intact.
- Native mdoc heads now retain `Fl`/`Ev` role evidence through definition
  normalization, including punctuation flags and environment placeholders.
  `Ic`/`Cm` can supply names without forcing a Command classification. These
  private witnesses do not create entries from body mentions or add wire fields.
- Named declarations support bounded annotations/placeholders, exact dotted
  configuration keys and single assignment names. Genuine Terms can retain
  names without being reclassified as commands/options. Templates and prose
  remain unexpanded; complete forms, default values and case are preserved.
- Preserve compact styled parameter syntax and repetition markers when checking
  hanging heads. Mixed environment groups retain concrete names beside opaque
  templates without expanding them or accepting prose. This protects Git range
  options, repeated parameters and generated environment declarations while
  retaining the complete-head exclusion for ordinary explanations.
- Recover complete hanging command/configuration/variable declarations and
  retain explicit spacing before their indented bodies. Complete local flags
  override inherited value/configuration categories. Finite short/long pairs
  separated by whitespace or `or` bind both names without inventing aliases;
  argument/prose suffixes remain guarded by whole-head validation.
- Fixed-panel query checks also cover unstyled dotted keys under Variables,
  italic mixed-case assignment headings under topical sections, and ellipses
  after an explicit argument. Adjacent literal macro runs retain multiword
  command names such as `zfs get`; argument alternatives never become names.
- Role selection now treats inherited categories as defaults: nested setting
  assignments and variable-like names are not blindly accepted Values, and
  mixed-case configuration assignments do not become environment variables.
  Environment Commands and Command Descriptions retain their command family.
  This exposes 136 real command descriptions in the existing Git fixture,
  preserves native literal `Cm -` as a Term, and does not imply runtime domains.

### Explanation match locations (unreleased v0.11)

- Name/Form evidence now carries actual matched spellings and bounded source
  occurrences; Identity evidence names its matched fields. Ordinary name bindings
  are independent of query matches. Typed scalar locations resolve against the
  returned forms/body, including definition terms and remapped single-item excerpts.
- New required detail-omission flags, preview content locations and bounded
  metadata replace unit Name/Form/Identity payloads in the unpublished v0.11
  family. Clients must regenerate against that schema; no legacy shapes are accepted.
  Optional details count toward the existing copy budget and can make body
  omission happen earlier without changing classification or owner pagination.

### Shared entry presentation

- Preserve colors and attributes when the pager independently redraws a soft-wrapped
  continuation or resizes. Keep logical source text and existing search/selection
  mapping intact. The pinned static/search pager implementation and licenses now
  ship privately with mant-ui so registry installations receive the same fix.

- Give environment-variable names a separate Magenta/MAUVE family across CLI
  and TUI views, distinct from structural headings, links and general variables.

- Outline text keeps the path and full title on the primary line, with IDs,
  summaries and relationships in labeled hanging lines. Plain/ANSI now share one
  tree renderer. TUI compact/expanded labels use the same explicit label modes,
  including complete-form fallback when no validated name exists.

- Explain reports separate title, matched basis, kind and original content;
  plain source lines have no generated frame, while CommonMark uses blockquotes.
  Class/owner boundaries remain visible without color. Forms are omitted only
  when that record displays the complete matching owner; empty independent
  definitions and omitted bodies have distinct notices. ANSI uses response-local match ranges and ordinary name bindings,
  not prefix guessing. Single/scope and decoded JSON share the same renderer;
  CommonMark retains source wrappers and verbatim fenced code.

- Full/node CLI text now styles source-bound spans through the shared block
  renderer. A documented name no longer colors an unrelated longer word,
  placeholder or list marker. Rendering no longer clones the full document
  merely to style text, and ANSI/plain use the same block-layout implementation.

- TUI body colors now follow validated owner-local name bindings instead of
  treating every code span alike. Nested code and links preserve source bold
  and italic styling; emphasis remains primary text, and link affordances
  survive semantic and code accents. Layout, search and copy text are unchanged.

- Keep generic Term titles and names in the primary foreground instead of
  treating them as muted metadata. CLI and TUI share semantic palette families
  and stable kind labels, with Value distinct from Term and Match distinct from
  command color. Palette choices do not change semantic kinds or identities.

### mant-ir 0.11.0

- Restrict ordinary-list starts to `ListKind::Ordered { start: Option<u64> }`.
  JSON uses a tagged kind object and rejects the old string kind/outer start,
  or any start on bullet/plain lists. Unknown, zero, non-one and u64::MAX
  starts retain their semantics; renderers and excerpts share saturating ordinals.
- Move definition-item `inline_term` and `spacing_before_lines` into
  `layout: DefinitionLayout` (JSON `layout`). Preserve inherited versus explicit
  zero spacing and existing inline/hanging geometry. Old top-level fields and
  null layout are rejected; Rust consumers initialize `layout` explicitly.
- Converge both item shapes on `entry: Option<EntryFacts>`, with structured
  `EntryKind`, `NameCase` and derived `names`. Remove `DefinitionIdentity`,
  `DefinitionRole`, `DefinitionCase` and semantic `aliases`; migrate Rust
  consumers and unreleased v0.11 JSON together. Old/unknown fields are rejected,
  not ignored. Explicit `aliasGroups`, `aliasOf` and fragment aliases are unchanged.
- Require explicit form references for both content-owner kinds; empty forms
  mean unknown and never fall back to native terms. Invalid forms or names do
  not erase owners/children. Every selectable name needs an exact binding;
  rejected names/aliases are omitted from derived projections while independent
  valid Form, identity and literal evidence remain usable. Complete term forms
  borrow content rather than clone it.
- Add optional original-item `source` to both `ListItem` and `DefinitionItem`;
  Rust literals must initialize it. Native excerpts now report the item location,
  not the containing list. Unannotated definitions transparently expose nested
  semantic entries, matching ordinary-list ownership.

- Separate documented-name occurrences from explicit `aliasGroups` and
  same-document `aliasOf` facts. Validate visible-head binding, group disjointness,
  exact member identity, unique compatible targets and cycles without merging
  or rewriting content. Markdown declarations, semantic indexes, outlines and
  independent explanation consumers now preserve these distinct relationships.

- Introduce common `EntryFacts` for native definitions and ordinary list items,
  borrowed `EntryOwner` views, and validated owner-relative form references.
  `ListItem` gains an optional `entry`; Rust struct literals must initialize it.
  Both content owners use the same facts type with explicit `forms`; no legacy
  type alias remains. Ordinary content remains authoritative and is not
  reconstructed from these references. This deliberately revises the unreleased
  v0.11 document schema; Markdown production and all query consumers support
  both content-owner kinds.

- Add sparse `TableGrid` coordinates and bounded slot expansion for shared
  table presentation without changing the serialized table shape.

- Share direct semantic-child ownership between indexing and choice-domain
  validation. Explicit choices require nonempty value children; invalid
  producer claims make semantic projections incomplete.
- Separate normalized document-local `NodeId` values from exact
  source-authored fragment aliases on document roots, sections, and inline
  anchors. `DocumentIndex` resolves either spelling without admitting
  noncanonical identities or guessing between ambiguous fragments.
- Retain an inline anchor's addressable-owner source span independently from
  its nested IR placement, allowing target-conservation tools to distinguish
  neighbouring paragraphs, definitions, list items, and table cells.
- Make one semantic entry ID its authoritative local content address, replace
  the redundant target vector with explicit linked-document relationships,
  and attach source-declared cross-document value domains to definitions.
- Restrict semantic document references to Markdown and manual destinations,
  centralize namespace-only resolution, and remove the unused union domain.
- Validate cross-document entry domains in the shared IR, including non-empty
  references, native manual-section grammar, role sets, duplicate roles, and
  optional source provenance used to retain relationship order.
- Publish a shared classification for IR identity and relationship diagnostics
  that make semantic projections incomplete.

### mant-protocol 0.11.0

- Classify explanation owners as direct-entry, related-entry, entry-mention
  or context-mention before global paging. Add fixed four-class `counts`,
  `order: class-then-source`, Unicode match previews and omission flags.
  Scope uses one flat evidence page with `documentIndex` references into BFS
  source reports; remove nested per-document query/body/cursor copies. Global
  ordinals now follow class, document, then IR order, not source order alone.

- Introduce `mant.explanation/v0.11` and `ExplanationOptions`. Explain requests
  return independent name/form/literal/explicit-relationship evidence, not a
  unique excerpt. Scope results move from `matches`/`missed` to
  `result.explanation` with global paging, per-source reports, outcome,
  coverage and independent truncation. Consumers must inspect `outcome`, not
  assume one record or infer no-evidence from an empty later page.
- Expose explicit `aliasGroups` and `aliasOf` separately from selectable
  outline names. Update the authorized unreleased v0.11 snapshot in place;
  unrelated native/source/doctor contracts and published snapshots are unchanged.

- Change the unreleased excerpt `document-entry.entry` to a single-item IR
  block, preserving ordinary list content, numbering and layout instead of
  requiring every owner to be a standalone native definition.

- Carry document-wide `semanticsComplete` and the logical source `address` in
  excerpts and independent explanations; compact content retains an
  incomplete-semantics notice even when parser findings are hidden.
- Advance the native process family to v0.11 and expose optional
  `fragmentAliases` beside normalized document, section, and anchor identities.
  The published v0.10 schema snapshot remains immutable.
- Finalize the unreleased outline contract with a top-level logical `address`,
  typed `documentTargets`, protocol-owned resolved entry domains, and the
  broader `semanticsComplete` signal. Remove the redundant entry `targets`.

### mant-engine 0.11.0

- Recognize singular COMMAND/SUBCOMMAND headings like their plural forms,
  using complete heading words and preserving option/environment precedence.
  Affected native entries intentionally become commands with documented names
  and command-derived IDs; this is a semantic correction, not a color change.
- Keep a nonempty form/identity fallback in search entry titles without
  inventing selectable names. Search and strict navigation share the compact
  label policy; outlines explicitly prefer complete forms.
- Preserve structural tables/lists through nested mdoc enclosures and font
  scopes, and carry font and spacing state out of every structural consumer.
  Literal source lines follow macro descendants; ordinary filled text keeps
  word boundaries under `Sm off` while macro operands still obey that mode.
- Execute mdoc link labels before URI font controls and preserve the distinct
  scopes of `Lk`, multi-address `Mt`, `In` and `Xr`. Compact links retain typed
  targets even when the URI is not repeated as visible text. Function commas
  now use the next logical operand, respecting authored punctuation and
  intervening prose without replaying controls.
- Accept table recovery output, formatter state and diagnostics atomically;
  rejected candidates cannot leak state, while successful control-only cells
  still apply their effects. These lowering corrections, including the filled
  text and literal-line boundary changes above, do not change the wire schema.
- Preserve generated function/reference font and spacing effects, including
  nested `Sm`, and keep ordinary `Fo` declarations in their surrounding prose.
  SYNOPSIS declarations retain their independent boundaries. Empty `Eo`/`Ec`
  scopes consume word events and do not leak internal joins to following text.
- Carry scoped fonts into bibliographies and table recovery, keeping generated
  author conjunctions and rolling back rejected recovery state. Preserve font
  changes across physical lines inside man `EX`/`SY`, resetting at scope exit.
- Decode numbered glyphs in mandoc's 8-bit terminal range, with terminal-safe
  control filtering; unsupported or malformed indices remain visibly escaped
  instead of disappearing or being misinterpreted as arbitrary Unicode.
- Preserve tables, list terms, every column cell and navigation targets inside
  literal/unfilled displays, including nested font scopes. No-fill line layout
  no longer flattens structural payloads into an incomplete inline sequence.
- Treat zero-width text as a word event, separately from anchors and hidden
  nodes, so consumed no-space controls cannot fabricate joined option names.
  Preserve real inter-word boundaries without exporting trailing padding.

- Preserve decoded literal font spellings such as `\efB` in all styles;
  never reinterpret visible text as another round of roff controls. A real
  `groff_man_style(7)` fixture guards the complete four-font definition term.

- Model mdoc font-selecting macros as effective font scopes, not additive
  styles: local escapes override the macro default, and scope exit restores
  the outer current font without rolling back mandoc's previous-font register.
  Keep plain text and transparent macros unscoped; carry `Bf` defaults through
  nested lists and displays without adding paragraph breaks. Preserve the
  separate man font policy; test IR styles as well as Markdown.

- Bound generated `Fl` prefix joins to their operands, preserving the space
  before external arguments after empty or zero-width operands while retaining
  explicit `Ns`/`Pf` controls and zero-width targets. Preserve the distinct
  operand-less form's join to the next non-text sibling on the same line.

- Preserve mdoc inline boundary effects across prose and styled siblings:
  apostrophes attach on both sides, generated enclosure closers consume internal
  joins, and `Ns`/`Pf` honor native source-line and successor conditions.
  Definition forms, literal displays and supported tbl recovery share the same
  output-order composition without changing stored IR or schema contracts.

- Match Windows `MANCONFIG` wildcard components without ASCII case
  distinctions, including configuration filenames and wildcard directories.
  Preserve actual path spelling, shared scan limits and fragment deduplication;
  Unix wildcard matching remains case-sensitive.

- Bind recognized names from the grammar's original byte ranges, including
  Vim-style `-w{number}`, enclosing punctuation, leading whitespace and
  cross-style `[-+]O`. Native and inferred Markdown definitions retain their
  complete forms and direct Name explanation evidence without broadening
  explicit Markdown declaration or marker admission rules.
- Preserve the original head source when hanging paragraphs become definitions
  and when man `.TP/.TQ` or mdoc `.It` heads share a body. Explain and search
  report the first head rather than a later surviving head or a missing source.

- Preserve nearest semantic ownership when table cells flatten into portable
  Markdown. Compose byte ranges alongside rendered content, instead of deriving
  item boundaries from HTML anchor markers; text and Markdown presentation stay
  unchanged, including nested ordinary/definition owners and sparse tables.

- Strict binding exposed native option-name truncation at internal `+` signs.
  Preserve complete spellings such as `-nostdinc++` and `-Wc++11-compat`;
  previously truncated selectors no longer address those definitions. IDs for
  corrected names and their former collision groups must be rediscovered.
- Bind already recognized native names immediately before angle-delimited
  arguments, including Clang's `-D<NAME>` and `-fno-builtin-<function>` forms.
  Keep complete authored forms and reject invalid bindings independently.
- Reuse validated names within immutable selection snapshots and skip repeated
  name validation when there are no explicit alias groups to project. This does
  not bypass validation of names or nonempty relationships.

- Propagate bounded BSD/mandoc configuration expansion findings through native
  root discovery to doctor, including macOS fragments and Linux mandoc fallback.
  Truncated patterns no longer silently omit roots without an inspection finding.

- Share Markdown metadata constraints between import and semantic export.
  Valid public IR exceeding alias-group, member, ID or JSON payload limits
  falls back to ordinary Markdown for the whole document, rather than emitting
  annotations that the reader would reject.

- Recognize literal mentions beside typographic Unicode quotes and CJK
  punctuation, including unspaced prose. Keep executable punctuation and
  Unicode name continuations from turning longer names into prefix evidence.

- Keep executable punctuation in literal matching: `-#` no longer matches
  `-###`, nor `--` the longer `--%` marker; sentence boundaries and parameter
  forms remain usable evidence. Semantic Markdown export now proves one
  infer/fixed attached-value policy for the whole list, preserving fixed names
  and relationships or falling back to ordinary Markdown for the document.
- Retain bounded borrowed explanation plans before globally selecting a page;
  later direct/related entries can displace lower-priority mentions at the
  candidate cap. Preserve real matched-block coordinates and complete-query
  preview windows. Compact rendering distinguishes definitions from mentions
  without rewriting IR or including unrelated full mention bodies. Add
  `resolve_explanation_block` for snapshot-local preview coordinates.

- Introduce an independent bounded `explain_query` evidence collector and
  `mant.explanation/v0.11` result: preserve independent same-name owners,
  distinguish names/forms/literal support/explicit relations, and report
  semantic result paging separately from body and relationship bounds.

- Add opt-in semantic Markdown export for homogeneous explicitly declared
  ordinary-list owners, including IDs, explicit aliases and value domains.
  Unsupported documents retain portable content without claiming a lossless
  semantic round trip; IR JSON remains the complete serialization.

- Accept bounded, annotation-only `mant:entry` JSON for explicit IDs,
  visible-name alias groups and same-document alias relationships. Validate
  forward references, subject/case compatibility and cycles through the shared
  IR policy; reject competing objects atomically and invalid relationship fields
  independently while keeping original content and successful sibling entries.

- Separate inline definition first-paragraph hanging layout from standalone
  description blocks. Continuations now retain their structural indentation
  in text and the TUI regardless of label width; explicit leading and
  inter-paragraph spacing survives the join. No IR wire fields were added.

- Recognize local links to ordinary list-item entries as valid navigation
  targets without inserting redundant anchors into their visible content.
  Missing IDs, duplicate identities and role collisions still report errors.

- Reject local exhaustive-choice claims after partial child extraction or a
  failed child-list declaration, while preserving successful siblings and
  visible content. Failures propagate through ordinary nested bullet and
  ordered containers to their nearest semantic owner, without leaking past
  recognized child entries or across unrelated document content. Explicit and
  inferred open choices remain non-exhaustive.
  Bind declarations to original parser item positions, not the first retained
  content block, so removing leading comments cannot lose failure or domain ownership.

- Keep indented definition continuations together across explicit vertical
  spacing, including GCC help classes, qualifiers and trailing examples.
  Bound lookahead at the next substantive block; do not absorb outer content
  or trailing spacing. Hanging definitions share the same boundary. This also
  removes Clang's spurious detached `-O4 and higher` entry while retaining the
  real `-O4` alias and its complete optimization-level explanation.

- Align plain-text non-inline definition indentation with the IR/TUI's
  four-column description origin (previously two columns in plain text).
  This prevents a continuation's layout from drifting when its semantic
  ownership is restored. TUI indentation is unchanged.

- Preserve ordinary Markdown list items while adding semantic facts, with
  final-IR name/form bindings instead of deleting head delimiters. Explicit
  role/case declarations support ordered lists and reject invalid items
  independently. Nested content, numbering, tightness and links remain intact.

- Share entry coordinates and original-content excerpts across ordinary list
  items and native definitions. Read, outline, search, scope traversal and TUI
  navigation now support both, including explicit Markdown authoring.

- Retain every visible name inside linked native definition heads and stop
  name extraction at adjacent styled parameters (`-L` plus italic `dir`).
  Preserve complete displayed forms and fixed names such as `-Wall` / `-O2`;
  a bold invocation fragment no longer becomes a malformed command name.

- Retain historical `-h/--help` option aliases across Markdown and native
  manuals without splitting argument paths or assignment values into names.
  Slash candidates retain inline styling until parameter exclusion, including
  adjacent mdoc `Ar` and man alternating-font arguments.
- Ignore empty styling wrappers when locating an option invocation, so
  emphasized metavariables after alias punctuation cannot become selectors.
- Preserve continuation and pending spacing across nested no-fill styling
  containers by sharing the source-line cursor and inline formatter state.
  Explicit breaks and spacing requests remain visible to that state while
  entering a font scope, avoiding an extra blank row at styling boundaries.
- Extract option and styled command names per alias group without treating
  argument tokens or environment-assignment values as additional aliases.
  Command context follows semantic ancestry, not visual indentation; malformed
  variable subscripts remain visible with an unclassified-entry diagnostic.
- Resolve decoded Markdown fragments exactly, without stripping another `#`,
  trimming authored whitespace, changing case, or guessing a normalized ID.
- Preserve literal display breaks, spacing controls, font state and explicit
  continuations; ordinary man paragraphs reset the prevailing tag width.
  Distinguish mdoc typewriter `Qq`/`Qo` from typographic `Dq`/`Do` quotes.
- Derive Markdown list tightness from direct parser-item structure, independently
  of nested list spacing. LF, CRLF, CR and space/tab blank lines share source
  location and paragraph-spacing rules without changing original byte offsets.
- Keep literal HTML anchors searchable in code and use parsed HTML/item
  ranges for internal source-map markers and semantic search ownership.
- Consume Markdown semantic directives in the original parser event tree;
  removing a directive cannot merge independent lists or spread a role/domain.

- Retain separate native table boundaries and logical columns after spans;
  text and Markdown no longer shift the following cell left.

- Preserve the complete visible glyph after `\z`, including named glyphs,
  while approximating its zero advance in renderer-neutral text.
- Share stateful man font decoding across prose and table recovery: explicit
  resets override macro defaults, consecutive text keeps its font, and `fP`
  restores the previous selection. Retain `.ft` and `.SM` font behavior.
- Preserve empty mdoc enclosures and authored `Eo` delimiter placement by
  visiting structural parts exactly once, including table recovery.
- Lower every mdoc `Mt` operand as its own email link, retaining multiple
  addresses and trailing punctuation in prose and recovered table cells.
- Preserve one function argument per `Fo`/`Fa` operand; quoting defines
  multi-word parameters, and controls/targets no longer consume argument slots.
- Make tbl cell recovery transactional: unsupported mixed block/inline
  requests keep the complete native payload or complete source spelling,
  never a partial reconstruction that silently drops earlier text.

- Decode local Markdown path/fragment escapes once before validation and
  re-encode logical destinations when rendering Markdown, preserving spaces,
  Unicode, literal percent escapes, and registered-source confinement.

- Classify URI schemes and authorities before relative Markdown destinations,
  so external `.md` URLs cannot create local document links or scope edges.

- Render mdoc `.In` as a header reference in prose and as an include directive
  only at a synopsis source-line start, including recovered table cells.

- Preserve the optional brackets and option/metavariable styling of man `.OP`
  requests inside and outside command synopses.

- Reuse dialect-specific native inline parsing for supported tbl text blocks,
  preserving nested calls, explicit enclosure closers, links, and cross-line
  spacing state instead of reconstructing a separate flat macro language.

- Preserve validated argument-less `.Tg` destinations and original fragment
  spellings when recovering explicit targets on empty mdoc list items.
- Carry pending list targets' native owner source spans through attachment,
  rather than attributing recovered targets to a later item or table row.

- Bound cumulative native indentation and report excessive or unsupported
  offsets instead of overflowing; display offsets now share horizontal unit
  conversion with definition widths.
- Reject special files at the shared manual-path configuration boundary before
  and after opening. Unix nonblocking opens prevent FIFO fragments, including
  macOS `MANCONFIG` matches, from hanging discovery while preserving regular
  file symlinks and existing read budgets.
- Accept local `mant:domain choices=exhaustive|open` declarations with structural
  validation. Reject mixed domain modes and incompatible child kinds while
  keeping entries and their visible descriptions addressable.
- Let Markdown authors separate invocation forms with `|` between code terms
  while retaining comma-grouped aliases within each form. Both forms share one
  entry identity, and empty alternatives reject the declaration atomically.
- Escape adjacent plain-text runs as one unit so AST segmentation cannot
  introduce redundant intraword escapes. Preserve delimiter protection at
  actual style boundaries and clarify raw-Markdown versus visible search.
- Deduplicate unresolved scope links per origin and cache failed qualified
  resolutions within a request, without hiding distinct referring documents.
- Preserve argument-less `.Tg` targets that remain on their own native owner,
  including `Va`, `Pa`, and `Ar`, and keep exact leading hyphens in authored
  destinations. Only retained native targets reserve the section namespace.
- Bound manual configuration work across directory enumeration, wildcard
  matching, path components, and fragments, not just successful matches.
  Windows configuration reads share byte and line limits; root directives
  now consistently denote literal directories while `MANCONFIG` expands globs.

- Recognize semantic-entry directives at arbitrary CommonMark list depth and
  preserve complete non-option names rather than splitting punctuation inside
  a code span.
- Accept a document link wrapping one code term as an entry destination, and
  add item-scoped `mant:domain` declarations for evidence-backed value spaces
  in relative Markdown documents or exact native manuals.
- Include linked entry destinations and entry-set domains in bounded document
  traversal in authored source order, and show both relationships in expanded
  compact outlines. Plain-text CLI outlines now share that renderer, preserve
  resolved Markdown fragments, and distinguish labels from destinations.
- Attach `mant:domain` to the structural CommonMark list item rather than a
  coincidental source line, including multiline, nested, blank-line, and CRLF
  forms. Require exact directive names and reject duplicate roles or malformed
  manual references without reporting a complete semantic projection.
- Treat repeated `mant:domain` declarations on one entry as ambiguous: retain
  the diagnostic but attach and traverse none of the competing relationships.

### libmandoc-rs 0.10.0

- Retain the first data row of each native table in `NodeFlags::table_start`,
  independently of leading rules and `T&` layout changes.

- Expose effective table-cell content kinds, including layout-rule precedence
  and connecting versus isolated horizontal rules, for faithful consumers.

- Reject excessive native syntax nesting before validation and syntax/equation
  nesting before reference rendering; release both trees iteratively so depth
  errors and truncated ownership transfers remain safe to clean up.
- Close incomplete root font-macro scopes at EOF without dispatching the
  synthetic root token as a macro; malformed `.I`, `.B`, `.R`, `.SM`, and
  `.SB` inputs now report recoverable findings instead of aborting the process.
- Avoid an upstream assertion when an explicit mdoc `.Tg` precedes an already
  tagged section by preserving the existing section target instead of trying
  to assign it twice.
- Preserve the authored `-tag`, `-diag`, `-hang`, `-inset`, or `-ohang`
  subtype of normalized mdoc definition lists so semantic consumers do not
  need to recover source syntax after parsing.
- Treat this as a breaking pre-1.0 release because the preserved subtype adds
  a field to the public owned `Node` structure; downstream structure literals
  must initialize `definition_list_style`.

### mant-engine 0.11.0

- Discover `%APPDATA%\ManT\man` as the primary automatic Windows native-manual
  root after configured `man.conf` entries and before the
  `%USERPROFILE%\.local\share\man` compatibility fallback. Explicit
  `MANT_MANPATH` and `MANPATH` behavior is unchanged.
- Extend the ManT-owned Windows `man.conf` with bounded, one-level
  `MANCONFIG` fragments, PATH-conditioned `MANPATH_MAP` entries, trailing
  `MANDATORY_MANPATH` roots, optional double-quoted paths, and case-insensitive
  single-pass `%NAME%` expansion. Invalid directives are omitted and exposed
  through the new `inspect_manual_roots` diagnostics used by `mant --doctor`.
- Match process-environment names with Windows' case-insensitive semantics,
  deduplicate final roots by Windows path equivalence, stop traversing
  `MANCONFIG` patterns once the 256-fragment budget is exhausted, and diagnose
  both that truncation and known directives with missing arguments.
- Separate Windows `MANCONFIG` resource limits into at most 4096 matching path
  candidates traversed and at most 256 unique configuration fragments loaded,
  so overlapping patterns neither waste fragment capacity nor bypass the scan
  bound.
- Keep target-only native definition containers as zero-width navigation
  placements without manufacturing empty `term-entry-*` semantic entries.
- Retain formatter-generated native anchors independently of semantic-entry
  discovery, including function destinations whose normalized spelling
  collides with a surrounding section identity.
- Preserve exact Markdown heading IDs and explicit mdoc `.Tg` spellings as
  fragment aliases while assigning every destination a normalized internal
  identity. Addressable Markdown emits both forms and local references continue
  to resolve to the canonical target.
- Retain explicit `.Tg` destinations before empty mdoc bullet, ordered, plain,
  column, and definition items, including target-only list bodies, instead of
  discarding the target when the item has no visible descendant.

- Reconstruct source-proven man(7) `.IP` and `.TP` enumerations as ordered
  lists from the first punctuated item, keep sibling `.RS` continuations in
  that item, and stop exposing singleton footnotes or numbered steps as
  semantic entries while preserving bare numeric value domains such as
  `0`/`1`.
- Recover complete consecutive numbered procedures authored as mdoc
  `Bl -tag` lists while retaining singleton, gapped, mixed-style, bare, and
  decimal terms as definitions.
- Preserve validated mdoc targets moved by libmandoc onto paragraph, display,
  list, item, function, and section owners; keep `.Tg` zero-width; and run the
  same navigation-resolution passes over root and section content. Explicit
  `.Tg` spellings and automatic wrapper fallbacks now come from source tokens,
  so inherited parser tags and renderer spacing cannot change a destination.
- Add an independent target-conservation audit and a licensed `libpipeline(3)`
  regression fixture so invisible destination loss is covered separately from
  visible-content, structure, CommonMark, and renderer-layout audits.
- Upgrade target conservation to an exhaustive v2 owner policy: every native
  deep-link owner is retained, deliberately excluded with a reason, or fails
  review as unclassified. Compare one shared parse on both sides, audit exact
  fragment aliases and normalized identities, and report unexpected targets,
  role collisions, invalid identities, duplicates, and dangling links as
  distinct signals.
- Upgrade target conservation to an occurrence-aware v3 contract that binds
  every logical AST owner to a compatible IR role, section, and container;
  same-named unrelated identities and arbitrary hexadecimal suffixes no longer
  produce false-clean audit results.
- Upgrade target conservation to a position-aware v4 contract that matches
  each obligation to the source line of its concrete addressable owner and
  reports targets moved onto same-kind sibling structures as both missing and
  unexpected.
- Add a separate semantic-entry precision audit for ordinal definitions,
  empty entries, and invalid value-domain children, while retaining aliasless
  generic and note-section entries as reviewable census signals rather than
  language-specific rejection rules.
- Upgrade semantic precision to a v2 source-side conversion ledger. Every mdoc
  ordinal candidate records its authored definition-list subtype and term
  sequence, and its expected retained/recovered disposition must match the IR
  block at the same source line, exposing over-conversion even after the
  original term has disappeared.

### mant-ui 0.11.0

- Defer POSIX termination until pager setup completes, restore raw mode and the
  alternate screen, then terminate with the original signal. Early and active
  paging interruptions share the same restoration guarantee as the reader.

- Preserve table-cell anchors and exact fragment aliases through cell wrapping,
  narrow-view stacking and nested tables; destinations resolve to their own
  content row rather than disappearing or falling back to the table start.
- Share logical span-aware column placement with CLI output.

- Apply the same Unicode scalar lowercase transform to search queries and
  rendered text, preventing identical Greek sigma text from being missed
  while retaining exact cell highlights through expansions and wrapping.

- Resolve exact document, section, and inline fragment aliases to the same TUI
  rows as their normalized internal targets.
- Emphasize literal commands and options in tldr examples while leaving
  replaceable placeholders in the ordinary foreground color, matching their
  source semantics in both the TUI and one-shot terminal presentation.

### mant 0.11.0

- Migrate CLI/request JSON/MCP explain to bounded multi-evidence results.
  Readable zero/multiple results now exit 0; strict `--node` and `mant_read`
  retain ambiguity errors. `--limit`/`--offset` page owners globally and
  `--explain-content-bytes` bounds payload copies. MCP exposes equivalent
  `maxResults`/`offset`/`contentBytes`, independently of Unicode character paging.
  Update help, schema discovery, protocol description and the independent clap
  self-manual oracle; real names and declared alias groups are checked separately.
- Make all public CLI options addressable in the self manual, including
  document-scope, input, discovery, doctor, and dry-run options previously
  described only in prose or tables. Keep their examples and constraints in
  the semantic definition returned by explanation and outline queries.
- Replace the independent help examples with the self-manual's generated,
  embedded TLDR. Both help and no-argument usage end with the quick reference
  followed by optional self-manual commands, styled consistently with help.
  No installed documentation is required to display the examples.
- Replace `--ui` and `--no-pager` with the independent
  `--display auto|direct|pager|tui` policy. Migrate explicit reader invocations to
  `--display tui`, and noninteractive invocations to `--display direct`.
  Automatic terminal text queries now share the less-like pager with catalog
  output; short content prints directly, while stdin requests and machine
  outputs never automatically page. Explicit interactive modes require a
  usable terminal, and format/colour rules remain independent of delivery.
- Point help and missing-action diagnostics to `mant mant` for full reading and
  `mant mant --outline` for focused exploration, without automatically loading
  documentation or changing the TUI.
- Default all CLI document queries to text, including redirected full reading,
  stdin documents, and request JSON. Use `--format markdown` for the former full
  output default; `--preserve-anchors` still selects Markdown explicitly.
  Share full/excerpt text colour presentation without changing visible layout.
  Automatic TUI reading, MCP presentations, and JSON maintenance reports remain
  unchanged.
- Advertise and accept the v0.11 native protocol family required by the new
  fragment-alias wire model.

## 0.10.0 - 2026-08-31

### mant-ir 0.10.0

- Add a rebuildable `SemanticIndex` that keeps content definitions independent
  from semantic discovery, preserves exact aliases separately from authored
  forms, reconstructs nested command/parameter/value ownership, and exposes
  compact `EntrySummary` coverage.
- Expand entry semantics to distinguish commands; option, marker, and operand
  parameters; configuration keys; environment variables; variables; values;
  and generic terms. Add evidence-backed value domains without heuristically
  inferring cross-document sets from prose.
- Extend `OutlinePath` with nested entry coordinates such as `2.3/e4/e2`.
- Centralize external-URI and conservative email-address validation, including
  RFC 3986 ASCII registered names, root dots, percent-encoded hosts, HTTP
  authority, IPv6 and port structure, percent-decoded single-recipient mailto
  validation, and inverse percent-encoding for typed email targets.
  Validate source spans attached to producer diagnostics as well as document
  content.

### mant-protocol 0.10.0

- Advance the complete native protocol family from v0.9 to v0.10. This is a
  breaking wire change; v0.9 clients must regenerate schemas and send the new
  discriminators.
- Replace outline `detail` with the tagged `entries` projection (`none`,
  `summary`, `all`, or selected kinds) and optional `root`. The default summary
  reports semantic coverage without materializing every entry.
- Expand outline entry nodes with typed kinds, exact aliases, authored forms,
  content targets, optional value domains, summaries, and nested children.
  Exact paths and IDs win before aliases, and ambiguous aliases return stable
  candidates.
- Define kind-filtered outlines as matching entries plus their structural
  ancestors, with filtered summaries and an explicitly empty node set when no
  selected kind exists.
- Give scoped search one authoritative global pagination contract. Per-document
  groups now carry only their canonical Markdown render descriptor and globally
  numbered hits; nested local offsets, continuation cursors, and totals are
  removed from the unreleased v0.10 wire shape.
- Version explicit tldr maintenance output as `mant.tldr-update/v1` and expose
  its independent generated schema without adding mutation to MCP.
- Publish the shared 16-selector maximum and enforce it at every native,
  in-process, and MCP excerpt boundary rather than relying on schema metadata.
- Include doctor and tldr-update in `--schema all` while retaining their
  independent discriminator families, and require every published search
  occurrence to contain at least one presented line range.

### mant-engine 0.10.0

- Build every outline from the source-neutral semantic index. Native man/mdoc
  definitions now retain grouped forms, including alternative mdoc terms, and
  nested option/value hierarchies without duplicating content definitions.
- Add `build_outline_projection` for summary, full, role-filtered, and rooted
  discovery while retaining `build_outline_with_detail` as an in-process
  compatibility convenience.
- Give outline, excerpt lookup, explanation, addressable Markdown, and search
  ownership one nested entry-coordinate topology. Every projected term or
  nested entry path now round-trips through focused reads.
- Recognize multi-item key-binding command groups under topical headings and
  preserve complete hyphenated Readline command names as exact aliases.
- Recognize complete hyphenated Readline variable names inside variable
  sections. Their first segments are never aliases or IDs, so names such as
  `bind-tty-special-chars` cannot silently shadow the `bind` builtin.
- Separate inferred native semantic IDs from formatter navigation anchors and
  derive role-qualified IDs from complete recognized names, preventing short
  anchors such as `set` or `re` from shadowing unrelated exact aliases.
- Normalize formatter-generated man and mdoc anchors through the semantic ID
  slug rule, allocate repeated tags uniquely against section identities, and
  reserve all resulting anchors before assigning semantic entry IDs.
- Make generated entry collision IDs content-addressed and native section IDs
  independent of unrelated siblings, so reordering cannot silently redirect a
  returned ID. Paths remain explicit source-order coordinates.
- Use one selector resolver for excerpts, rooted outlines, and explanations:
  exact path, exact ID, exact alias, then shorthand. Explanation now rejects a
  resolved structural node instead of bypassing it for a lower-precedence
  same-spelled entry.
- Apply one context-bounded environment-variable grammar to native and
  Markdown definitions, including shell, PowerShell provider, Windows percent,
  and single-assignment forms. Complete terms and explicit trailing default
  annotations are parsed without first-word truncation; unresolved native
  definitions remain visible with a structured incompleteness diagnostic
  rather than promoting prose.
- Prune unrelated topology and recalculate summaries for selected-kind outline
  projections; a zero-match projection now renders an explicit empty result.
- Rebase scoped-search hit ordinals across breadth-first document order so one
  response never contains duplicate line-group numbers.
- Index semantic aliases and outline IDs once while producing discovery
  diagnostics, avoiding quadratic selector scans on definition-heavy manuals.
- Let explicit Markdown declarations produce every v0.10 semantic role and
  preserve strictly formed negated dash options such as
  `!--reloadEnvironment` without treating arbitrary `!name` tokens as options.
- Reserve explicit mdoc `.Tg` targets before allocating section IDs, and keep
  `.PD 0` as layout rather than using it to merge independent `.TP` entries.
- Preserve compact man `.TP` alias groups only across verified option-shaped
  terms, stopping at prose, indentation, and section boundaries so aliases
  share their description without merging unrelated definitions.
- Keep `.TP`, `.TQ`, and compact `.IP` alias groups on exact source-backed
  boundaries, preserve their authored order with a linear merge, and diagnose
  uncertain descriptions instead of absorbing unrelated pending heads.
- Clamp search `lineRanges` to the exact trailing-space-trimmed UTF-8 lines
  published in previews and context so structured coordinates never point
  outside their presented text.
- Bound compiled regex programs and DFA caches, omit matches that exist only
  in source-map anchors or synthetic separators, and keep structured matched
  text and ranges on the anchor-free presentation surface.
- Enforce selector length and excerpt-count bounds inside the projection engine
  so preloaded and standard-input producers cannot bypass request validation.
- Classify mailto recipients only after shared decoding and structural
  validation, serialize typed email targets through the inverse shared encoder,
  and keep invalid targets visible but inert in deterministic Markdown.
- Require `mant-sources ^0.9.2` so the source-health guarantees cannot resolve
  to an older compatible patch through an existing lockfile.

### mant-ui 0.10.0

- Align the interactive Outline with protocol discovery: collapsed entry
  groups display direct, nested, and authored-form counts, while expansion
  reveals the complete role-aware hierarchy and multi-form labels.
- Keep the default Outline dense by labeling semantic entries with exact
  aliases instead of parameter-heavy authored forms. The selected entry still
  expands to its complete form, and **View → Full Outline Labels** can wrap all
  visible labels for review.
- Anchor the selected Outline node to its current viewport row across full-label
  changes, whole-tree expansion or collapse, and sidebar-width reflow, moving
  it only when terminal bounds or complete-title visibility require it.
- Keep dismissed search highlights hidden across redraws and resizing while
  retaining the confirmed query for later navigation.
- Represent host-activatable external links with a validated `ExternalUri` so
  Markdown and tldr producers share the same HTTP(S)/mailto policy. Embedding
  callbacks now receive `&ExternalUri` instead of an unclassified `&str`;
  rejected schemes remain visible but inert.
- Reuse the IR's structural URI validator at that activation boundary, rejecting
  malformed percent escapes, userinfo, empty ports, IPv6 authorities, and
  mailto dot-atoms while retaining valid query-bearing mailto actions.
- Reserve a one-column Outline scrollbar gutter only when its narrow layout
  actually overflows, preserving final label cells without wasting sidebar
  width in non-scrolling outlines.
- Restore raw mode and the alternate screen from the normal event loop before
  re-raising POSIX termination signals, while a second signal retains its
  immediate default behavior.

### mant 0.10.0

- Make `--outline` return section topology plus semantic summaries by default.
  Use `--outline-entries none|summary|all|KINDS` to control expansion and
  `--outline-root SELECTOR` to focus one section or entry. The former
  `--outline=entries|sections|options` syntax is removed.
- Give `mant_outline` the same `entries` and `root` inputs as native request
  JSON, keeping MCP, CLI, and the TUI on one projection model.
- Guide agents through stateless summary → rooted expansion → focused read
  calls while preserving returned paths and stable IDs across each step.
- Expose catalog regex/case/result offsets and search representation/global
  offsets through MCP. Scoped search presentation now reports one unambiguous
  global matching-line-group total and never emits a document-local CLI cursor.
- Preserve the bounded prose-only explain probe in scoped CLI and MCP results,
  including its document, outline node, and line as a qualified failure; truly
  absent selectors remain sparse misses.
- Present empty kind-filtered outlines consistently in terminal, deterministic
  text, CommonMark, and MCP output instead of returning the full section tree.
- Give completely missed scoped explanations an executable next step: native
  output names the complete outline command, while MCP names `mant_outline`
  and `mant_search` without leaking CLI-only flags.
- Apply the same 512-Unicode-scalar, control-free selector validation and usage exit
  status to single-document and multi-document outline/read/explain requests.
- Sanitize and bound every MCP error through the same presentation boundary as
  successful pages, without exposing physical registry paths or panic details.
- Launch native Windows external links through the absolute System32 handler
  path instead of executable name lookup, and sanitize dynamic TUI notices at
  their final terminal-rendering boundary.
- Require `mant-sources ^0.9.2` for maintenance commands so an existing
  lockfile cannot retain the pre-health-check implementation.
- Describe healthy installed sources as locally consistent in offline doctor
  reports and state explicitly that remote freshness was not checked.
- Reject oversized or control-bearing standard-input node selectors through the
  same engine-owned validation used by file, logical-document, and JSON inputs.
- Keep multiline regex parser diagnostics readable through independently
  sanitized lines, and recover MCP stdio after malformed, deeply nested, or
  oversized frames while bounding framework-generated parameter errors.

### mant-sources 0.9.2

- Reject linked managed-source roots and metadata during registration.
- Compare the recorded document count with the materialized Markdown count so
  doctor reports count-mismatched caches and update reacquires the source.
- Use complete-object depth-one clones on Windows, avoiding Git for Windows
  failures while hydrating a blob-filtered no-checkout clone by pathspec.
- Bound the complete decompressed tar stream before parsing so hidden GNU
  long-name/long-link and local PAX metadata cannot allocate outside source
  acquisition budgets.
- Apply one physical managed-root gate to update, discovery, doctor, and
  metadata reads; apply the registry's logical-path normalization during
  installation; and reject invisible Unicode formatting identities.
- Accept explicit archive `./` components, but charge every tar entry before
  type dispatch so directory and metadata payloads cannot evade expanded-size
  limits.
- Parse configured logical document identities independently of host path
  rules, rejecting backslashes before Windows can reinterpret them while
  converting discovered native relative paths to portable slash-separated
  identities at the filesystem boundary.
- Validate raw ZIP names and tar member bytes as POSIX archive identities
  before constructing host paths, preserving valid slash-separated archives
  on Windows while rejecting non-portable backslash members.

See the complete [ManT 0.10.0 release notes](https://github.com/BryanHeBY/ManT/releases/tag/v0.10.0).

## 0.9.1 - 2026-08-24

### mant-ir 0.9.1

- Establish the first independently versioned patch baseline without changing
  the public Rust model or its Serde representation.

### mant-protocol 0.9.1

- Replace the exact `mant-ir =0.9.0` package edge with `mant-ir ^0.9.0`, so
  compatible IR patch releases can coexist in one resolved dependency graph.
- Retain the complete v0.9 wire shape and discriminator family; this crate
  release does not require clients to regenerate schemas or migrate requests.

### mant-sources 0.9.1

- Establish the first independently versioned patch baseline without changing
  the public registry, configuration, or update contracts.

### mant-ui 0.9.1

- Add terminal-cell-aware mouse text selection and typed host clipboard
  requests. Visual selections remain plain text, while complete addressable
  nodes can request deterministic Text or structurally complete Markdown;
  synthetic Outline groups are rejected.
- Add the `run_with_catalog_and_scope_and_copy` embedding boundary. Existing
  run functions retain their signatures and report an in-reader notice if an
  embedding host without clipboard integration invokes a copy action.
- Copy a completed mouse selection immediately, show successful copies in a
  short-lived non-modal popup, and omit presentation-only tldr panel borders
  from visual text. Size Edit menus from their complete item labels so copy
  actions remain visible and clickable.
- Continuously scroll the document while a selection drag remains at either
  vertical viewport edge, and let Shift-modified clicks or drags extend the
  retained selection by preserving its true mouse-down anchor and moving its
  active endpoint before copying it.
- Replace the upper-right document title with a clickable, bounded tab stack.
  Tabs retain first-open order and the last selected semantic node, deduplicate
  logical documents, remain transactional across host load failures, and use
  terminal-aware middle truncation plus overflow controls.

### mant-engine 0.9.1

- Prevent embedded `.so` requests from reading process-working-directory
  files when ManT parses untrusted manual content with includes denied.
- Bound raw mdoc enclosure reconstruction inside `tbl` text cells and retain
  overflow tokens as visible text instead of allowing deeply nested source to
  overflow parser or renderer stacks.
- Preserve formatter-owned commas when one mdoc `Fa` invocation supplies
  multiple parameters to a block-form function declaration.
- Keep later `tbl` text-block cells aligned when an earlier empty `T{ T}` cell
  is normalized away by libmandoc.
- Carry an outer mdoc `.Sm off` state into preformatted displays, decode the
  NetBSD `\\[vc]` named character, and retain visible digits immediately after
  signed legacy `\\s` size escapes.
- Project bounded native-tree omissions as
  `manual.syntax-depth-truncated` and `manual.equation-depth-truncated`
  diagnostics so structured consumers need not match warning prose.
- Require `libmandoc-rs ^0.9.1`, the first release containing the native parser
  fixes this engine now relies on, and publish these changes as
  `mant-engine 0.9.1`.

### libmandoc-rs 0.9.1

- Enforce `IncludePolicy::Deny` at the native file-open boundary while keeping
  the caller-selected top-level file readable; an unset include root no longer
  permits an implicit process-working-directory fallback.
- Apply a 10,000-replay aggregate budget across all roff `.while` statements
  and user-macro calls in one parse, preventing individually bounded loops from
  multiplying into process-scale memory exhaustion.
- Add compatible explicit `man`/`mdoc` input selection and bounded,
  cross-platform `SourceBundle` trees for caller-owned `.so` resolution with
  no host-filesystem fallback.
- Add a default-off `render` feature for bounded libmandoc ASCII,
  locale-independent UTF-8, and HTML reference output. Rendering never writes
  to process standard output, rejects overflow without returning a partial
  result, and does not replace ManT's existing owned-AST integration.
- Make the strict `IncludePolicy::Root` filesystem boundary available on
  Windows. The Rust resolver rejects lexical escapes and reparse points,
  verifies the opened file remains beneath the approved root, supports
  relative and gzip-compressed `.so` targets, and keeps `SourceTree` Unix-only.
- Resolve same-directory `.so` targets correctly when both the approved root
  and top-level Windows source path are relative to the process directory.
- Make Windows file and include handling match the supported Unix contract for
  explicit and fallback gzip paths, `./` components, source identity, and
  pre-epoch or permissively normalized manual dates; reject reserved devices
  and in-root reparse points explicitly.
- Preserve populated `.TP`/`.TQ` heads ending in a `\\c` continuation when a
  following tag starts, so long and short option spellings remain aliases
  instead of deleting the first tag.
- Make parsing and reference rendering independent of the caller's locale,
  and let callers pin the fallback operating-system value for a bare mdoc
  `.Os` through `Parser::with_mdoc_operating_system`.
- Normalize private libmandoc layout sentinels before exposing AST text or
  validated tags. Report syntax/equation depth truncation through typed
  `DiagnosticCode` values, and fail without writing to process stderr when
  private diagnostic capture cannot be created.
- Namespace every bundled C definition under `mant_vendored_*` so linking the
  crate no longer injects generic symbols such as `strlcpy`, `ohash_init`, or
  `mparse_alloc` into downstream binaries.
- Scope the Rust gzip decoder to Windows production builds while retaining
  cross-platform gzip fixtures as development dependencies; Unix production
  file transport continues to use libmandoc's native zlib path.
- These additive changes ship as `libmandoc-rs 0.9.1`.

### mant 0.9.1

- Sanitize dynamic newlines in single-line stderr failures so document names
  and filesystem-derived identities cannot forge `hint:`, `warning:`, or other
  diagnostic lines. Intentional multi-line tldr advice remains independently
  sanitized and styled.
- Provide native Linux, macOS, and Windows system-clipboard integration for the
  interactive reader. The clipboard is initialized lazily and retained for
  the TUI session; copy payloads are rejected above 4 MiB rather than
  truncated.
- Route clipboard writes through OSC 52 before touching a native display in
  WSL, SSH, and VS Code remote sessions, while retaining OSC 52 as the local
  fallback when native clipboard access fails. Terminal delivery is
  write-only and therefore cannot claim that the outer terminal accepted it;
  reject terminal payloads above 400 KiB before Base64 expansion rather than
  reporting success for a control string common terminals will discard.
- Require `mant-ui ^0.9.1`, the first compatible release that exposes the
  typed clipboard callback used by the executable.

### Workspace publication transition

- This publication establishes `0.9.1` for all seven crates once, because
  the four dependent package manifests must publish their internal dependency
  changes from exact `=0.9.0` requirements to explicit caret requirements,
  while every package-visible post-0.9.0 change receives a new immutable crate
  identity. The dependency roots establish the same independent-version
  baseline. This packaging transition does not by itself change public Rust
  APIs or the
  `mant.request/v0.9` and related process protocol identifiers.
- Published `mant-protocol 0.9.0` still requires exactly `mant-ir 0.9.0`; a
  consumer that also requires `mant-ir 0.9.1` can receive an unresolvable
  dependency graph rather than a second compatible-line copy. Starting with
  the first independently published `mant-protocol 0.9.1`, its `mant-ir ^0.9.0`
  requirement accepts compatible `0.9.x` releases, including `0.9.1`, but not
  `0.10.0`.
- A future dependency minimum is raised when a crate adopts a newer API. For
  example, use `^0.9.2` when `0.9.2` is the first compatible dependency, and
  publish a new version of the dependent crate with that manifest change.
  Breaking pre-1.0 changes require a new minor version and corresponding
  dependent releases.

## 0.9.0 - 2026-08-22

All seven crates were published at `0.9.0`; internal edges in that published
dependency graph use exact `=0.9.0` requirements and therefore form one
lockstep compatibility set.

### Breaking compatibility changes

- `mant-protocol`, `mant-engine`, and `mant` advanced native process contracts
  from the v0.8 family to `mant.request/v0.9`, `mant.query/v0.9`,
  `mant.document/v0.9`, `mant.catalog/v0.9`, and the related v0.9
  discriminators. Clients must regenerate schemas with `mant --schema all`;
  v0.8 requests are rejected by the 0.9 process boundary.
- `mant` changed MCP paging to stateless Unicode-scalar offsets. Clients pass
  the returned `nextChar` as `startChar` instead of retaining an opaque cursor.
- `mant_search.maxMatches` is capped at 100; `mant_find.maxResults` remains
  capped at 10,000.

See the complete [ManT 0.9.0 release notes](https://github.com/BryanHeBY/ManT/releases/tag/v0.9.0).
