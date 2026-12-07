//! Regenerate the embedded CLI quick reference with the production TLDR parser.

#[cfg(feature = "tldr")]
#[path = "../tests/support/help_tldr_generation.rs"]
mod help_tldr_generation;

#[cfg(feature = "tldr")]
fn main() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let manual = std::fs::read_to_string(root.join("docs/manuals/mant.md"))
        .expect("read repository self manual");
    std::fs::write(
        root.join("crates/mant/src/arguments/help_tldr_generated.rs"),
        help_tldr_generation::generate(&manual),
    )
    .expect("write generated CLI quick reference");
}

#[cfg(not(feature = "tldr"))]
fn main() {
    panic!("generate_help_tldr requires the 'tldr' feature");
}
