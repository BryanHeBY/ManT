use clap::{CommandFactory, ValueEnum};

use super::*;
use crate::arguments::{CatalogKindMode, Cli, DisplayMode, InputFormatMode, parse};

fn parses(args: &[&str]) -> bool {
    parse(&args.iter().map(ToString::to_string).collect::<Vec<_>>()).is_ok()
}

#[test]
fn clap_capability_surface_has_no_dangling_relationships() {
    Cli::command().debug_assert();
    let command = Cli::command();
    let flags = command
        .get_arguments()
        .filter_map(clap::Arg::get_long)
        .collect::<Vec<_>>();
    for (feature, flag, args) in [
        ("roff", "manual", vec!["demo", "--manual"]),
        ("roff", "man-section", vec!["demo", "--man-section", "1"]),
        ("markdown", "source", vec!["demo", "--source", "team"]),
        ("tldr", "tldr", vec!["demo", "--tldr"]),
        ("markdown-update", "update-docs", vec!["--update-docs"]),
        ("tldr-update", "update-tldr", vec!["--update-tldr"]),
        ("markdown-update", "prune-docs", vec!["--prune-docs"]),
        (
            "markdown-update",
            "dry-run",
            vec!["--prune-docs", "--dry-run"],
        ),
        ("schema", "schema", vec!["--schema", "all"]),
        ("mcp", "mcp", vec!["--mcp"]),
    ] {
        assert_eq!(flags.contains(&flag), enabled(feature), "{flag}");
        assert_eq!(parses(&args), enabled(feature), "{args:?}");
    }
    // Formerly conflicting identifiers must not break basic modes when skipped.
    for args in [
        #[cfg(feature = "markdown")]
        vec!["demo", "--source", "team"],
        #[cfg(feature = "tldr")]
        vec!["demo", "--tldr"],
        vec!["--doctor"],
        vec!["--request-json"],
        vec!["demo", "--preserve-anchors"],
        #[cfg(feature = "schema")]
        vec!["--schema", "all"],
        #[cfg(feature = "schema")]
        vec!["--schema", "tldr-update"],
    ] {
        assert!(parses(&args), "{args:?}");
    }
}

#[test]
fn value_enumeration_and_parser_share_the_same_capabilities() {
    for (feature, args, value) in [
        ("tui", vec!["demo", "--display", "tui"], DisplayMode::Tui),
        (
            "pager",
            vec!["demo", "--display", "pager"],
            DisplayMode::Pager,
        ),
    ] {
        assert_eq!(value.to_possible_value().is_some(), enabled(feature));
        assert_eq!(parses(&args), enabled(feature));
    }
    assert_eq!(
        InputFormatMode::value_variants()
            .iter()
            .filter_map(ValueEnum::to_possible_value)
            .any(|value| value.get_name() == "roff"),
        enabled("roff")
    );
    assert_eq!(
        InputFormatMode::value_variants()
            .iter()
            .filter_map(ValueEnum::to_possible_value)
            .any(|value| value.get_name() == "markdown"),
        enabled("markdown")
    );
    assert!(CatalogKindMode::Manual.to_possible_value().is_some());
    assert_eq!(
        CatalogKindMode::Markdown.to_possible_value().is_some(),
        enabled("markdown")
    );
    assert_eq!(
        parses(&["--input", "probe.1", "--input-format", "roff"]),
        enabled("roff")
    );
    assert!(parses(&["--list", "--kind", "manual"]));
    assert_eq!(
        parses(&["--list", "--kind", "markdown"]),
        enabled("markdown")
    );
    assert_eq!(
        parses(&["--input", "probe.md", "--input-format", "markdown"]),
        enabled("markdown")
    );
    assert!(parses(&["demo", "--format", "man"]));
}

#[test]
fn full_build_usage_is_byte_identical_and_partial_usage_omits_unavailable_actions() {
    if cfg!(all(
        feature = "roff",
        feature = "markdown-update",
        feature = "tldr-update",
        feature = "schema",
        feature = "mcp"
    )) {
        assert_eq!(usage(), crate::arguments::CLI_USAGE);
    }
    assert_eq!(usage().contains("mant --schema"), enabled("schema"));
    assert_eq!(usage().contains("mant --mcp"), enabled("mcp"));
    assert_eq!(
        usage().contains("mant --update-docs"),
        enabled("markdown-update")
    );
    assert_eq!(
        usage().contains("mant --update-tldr"),
        enabled("tldr-update")
    );
    assert_eq!(usage().contains("<MAN_SECTION>"), enabled("roff"));
}

#[test]
fn help_examples_use_explicit_capability_metadata() {
    let footer = crate::arguments::help::footer().to_string();
    for (description, requirements, _) in crate::arguments::help::EXAMPLES {
        assert_eq!(
            footer.contains(description),
            requirements.iter().all(|feature| enabled(feature)),
            "{description}"
        );
    }
    assert_eq!(
        footer.contains("Validate a local Markdown manual"),
        enabled("markdown")
    );
    assert!(footer.contains("mant mant --outline"));
    assert!(!footer.contains("requires="));
}

#[test]
fn rendered_help_descriptions_match_compiled_capabilities() {
    let rendered = Cli::command().render_help().to_string();
    assert_eq!(
        rendered.contains("registered Markdown"),
        enabled("markdown")
    );
    assert_eq!(
        rendered.contains("Markdown or native manuals"),
        enabled("markdown")
    );
    assert_eq!(
        rendered.contains("Read one explicit Markdown"),
        enabled("markdown")
    );
    assert_eq!(rendered.contains("roff file"), enabled("roff"));
    assert_eq!(
        rendered.contains("bypassing Markdown"),
        enabled("roff") && enabled("markdown")
    );
    assert_eq!(rendered.contains("tldr caches"), enabled("tldr"));
    assert_eq!(rendered.contains("opens the TUI"), enabled("tui"));
    assert_eq!(rendered.contains("a pager"), enabled("pager"));
}
