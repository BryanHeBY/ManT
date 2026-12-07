//! Compile-time CLI capabilities. Protocol schemas intentionally stay complete.

// In an all-feature build every arm happens to be true; retaining the individual
// cfg expressions is essential to the single-feature and no-default contracts.
#[allow(clippy::match_like_matches_macro)]
pub(super) const fn enabled(feature: &str) -> bool {
    // A normal match (rather than environment inspection) keeps help deterministic.
    match feature.as_bytes() {
        b"roff" => cfg!(feature = "roff"),
        b"zstd" => cfg!(feature = "zstd"),
        b"host-manual-db" => cfg!(feature = "host-manual-db"),
        b"manual-scan" => cfg!(feature = "manual-scan"),
        b"manual-extended-paths" => cfg!(feature = "manual-extended-paths"),
        b"markdown" => cfg!(feature = "markdown"),
        b"markdown-update" => cfg!(feature = "markdown-update"),
        b"tldr" => cfg!(feature = "tldr"),
        b"tldr-update" => cfg!(feature = "tldr-update"),
        b"tui" => cfg!(feature = "tui"),
        b"desktop" => cfg!(feature = "desktop"),
        b"pager" => cfg!(feature = "pager"),
        b"schema" => cfg!(feature = "schema"),
        b"mcp" => cfg!(feature = "mcp"),
        _ => false,
    }
}

/// Filter clap's relationships together with their corresponding skipped fields.
/// A disabled argument must neither parse nor remain as a dangling group ID.
pub(super) fn argument_ids<const N: usize>(ids: [&'static str; N]) -> Vec<&'static str> {
    ids.into_iter()
        .filter(|id| match *id {
            "manual" | "man_section" => enabled("roff"),
            "source" => enabled("markdown"),
            "tldr" => enabled("tldr"),
            "schema" => enabled("schema"),
            "mcp" => enabled("mcp"),
            "update_docs" | "prune_docs" | "dry_run" => enabled("markdown-update"),
            "update_tldr" => enabled("tldr-update"),
            _ => true,
        })
        .collect()
}

/// Explicit action metadata preserves the full build's established synopsis.
pub(super) fn usage() -> String {
    let mut lines = vec!["mant <SELECTOR> [OPTIONS]"];
    if enabled("roff") {
        lines.push("mant <MAN_SECTION> <NAME> [OPTIONS]");
    }
    lines.extend([
        "mant --document <SELECTOR>... [--follow-links] [OPTIONS]",
        "mant --input <PATH|-> [--input-format <FORMAT>] [OPTIONS]",
        "mant --list [FILTERS]",
        "mant --find <PATTERN> [FILTERS]",
        "mant --request-json [--format <FORMAT>] [--compact]",
        "mant --doctor [--format <text|json>] [--compact]",
    ]);
    if enabled("schema") {
        lines.push("mant --schema <CONTRACT> [--compact]");
    }
    if enabled("markdown-update") {
        lines.extend([
            "mant --update-docs [--compact]",
            "mant --prune-docs [--dry-run] [--compact]",
        ]);
    }
    if enabled("tldr-update") {
        lines.push("mant --update-tldr [--compact]");
    }
    lines.push("mant --protocol-version [--compact]");
    if enabled("mcp") {
        lines.push("mant --mcp");
    }
    lines.join("\n       ")
}

pub(super) const fn about() -> &'static str {
    match (enabled("roff"), enabled("markdown")) {
        (true, true) => "Read or query structured local manuals and Markdown",
        (true, false) => "Read or query structured local manuals",
        (false, true) => "Read or query structured local Markdown",
        (false, false) => "Read or query structured local documentation",
    }
}

pub(super) const fn selector_help() -> &'static str {
    if enabled("roff") {
        "Document selector, or a man-style `MAN_SECTION NAME` pair"
    } else {
        "Document selector"
    }
}

pub(super) const fn follow_links_help() -> &'static str {
    match (enabled("roff"), enabled("markdown")) {
        (true, true) => "Follow typed links between registered Markdown and native manuals",
        (true, false) => "Follow typed links between native manuals",
        (false, true) => "Follow typed links between registered Markdown documents",
        (false, false) => "Follow typed links between loaded documents",
    }
}

pub(super) const fn input_help() -> &'static str {
    match (enabled("roff"), enabled("markdown")) {
        (true, true) => "Read one explicit Markdown or roff file; use `-` for standard input",
        (true, false) => "Read one explicit roff file; use `-` for standard input",
        (false, true) => "Read one explicit Markdown file; use `-` for standard input",
        (false, false) => "Read one explicit document file; use `-` for standard input",
    }
}

pub(super) const fn stdin_format_error() -> &'static str {
    match (enabled("roff"), enabled("markdown")) {
        (true, true) => "--input - requires --input-format markdown or roff",
        (true, false) => "--input - requires --input-format roff",
        (false, true) => "--input - requires --input-format markdown",
        (false, false) => "--input - requires a compiled document parser",
    }
}

pub(super) const fn list_help() -> &'static str {
    if enabled("markdown") {
        "List locally available documents grouped by source and manual section"
    } else {
        "List locally available documents grouped by manual section"
    }
}

pub(super) const fn kind_help() -> &'static str {
    if enabled("markdown") {
        "Restrict document discovery to Markdown or native manuals"
    } else {
        "Restrict document discovery to native manuals"
    }
}

#[cfg(feature = "roff")]
pub(super) const fn manual_help() -> &'static str {
    match (enabled("markdown"), enabled("tldr")) {
        (true, true) => "Print only a native manual, bypassing Markdown and tldr content",
        (false, true) => "Print only a native manual, bypassing tldr content",
        (true, false) => "Print only a native manual, bypassing Markdown content",
        (false, false) => "Print only a native manual",
    }
}

pub(super) const fn doctor_help() -> &'static str {
    match (enabled("markdown"), enabled("roff"), enabled("tldr")) {
        (true, true, true) => {
            "Diagnose local paths, sources, manuals, and tldr caches without changing them"
        }
        (false, true, true) => {
            "Diagnose local paths, manuals, and tldr caches without changing them"
        }
        (true, false, true) => {
            "Diagnose local paths, sources, and tldr caches without changing them"
        }
        (true, true, false) => "Diagnose local paths, sources, and manuals without changing them",
        (false, true, false) => "Diagnose local paths and manuals without changing them",
        (true, false, false) => "Diagnose local paths and sources without changing them",
        (false, false, true) => "Diagnose local paths and tldr caches without changing them",
        (false, false, false) => "Diagnose local paths without changing them",
    }
}

pub(super) const fn format_help() -> &'static str {
    if enabled("tui") {
        "Output format. Document queries default to text; interactive full reading opens the TUI"
    } else {
        "Output format. Document queries default to text"
    }
}

pub(super) const fn display_help() -> &'static str {
    match (enabled("tui"), enabled("pager")) {
        (true, true) => {
            "Choose automatic presentation, direct printing, a pager, or the document TUI"
        }
        (true, false) => "Choose automatic presentation, direct printing, or the document TUI",
        (false, true) => "Choose automatic presentation, direct printing, or a pager",
        (false, false) => "Choose automatic presentation or direct printing",
    }
}

#[cfg(test)]
mod tests;
