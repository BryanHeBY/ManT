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

#[cfg(test)]
mod tests;
