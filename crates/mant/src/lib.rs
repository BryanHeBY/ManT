#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

mod application;
mod arguments;
mod cli;
#[cfg(feature = "tui")]
mod clipboard;
mod delivery;
mod doctor;
mod error;
#[cfg(feature = "desktop")]
mod external;
mod host;
mod installation;
mod json_boundary;
#[cfg(feature = "mcp")]
mod mcp;
mod output_policy;
mod presentation;
mod provenance;
mod request_input;
mod schema_output;
mod terminal;

use cli::run_with_host;
use host::SystemHost;
use std::io::{Read, Write};

mod process;
pub use process::run_process;

/// Exact stdio protocol exposed to external process clients.
pub use mant_protocol::CLI_PROTOCOL_VERSION;

/// Run one CLI invocation using explicit streams and return its exit status.
///
/// Keeping arguments and I/O streams injectable lets embedders (such as shell
/// builtins or WASI hosts) invoke `mant` directly without spawning a child
/// process or reading process-global stdio streams.
pub fn run(
    arguments: &[String],
    input: &mut dyn Read,
    output: &mut dyn Write,
    diagnostics: &mut dyn Write,
) -> u8 {
    if let Some(status) = installation::run(arguments, output, diagnostics) {
        return status;
    }
    run_with_host(
        arguments,
        input,
        output,
        diagnostics,
        &SystemHost::default(),
    )
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod embedder_tests {
    use super::run;

    #[test]
    fn injectable_run_executes_pure_stream_invocations_for_embedders() {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let status = run(
            &["--protocol-version".to_owned(), "--compact".to_owned()],
            &mut &b""[..],
            &mut out,
            &mut err,
        );
        assert_eq!(status, 0);
        assert_eq!(err, Vec::<u8>::new());
        assert!(
            String::from_utf8(out)
                .unwrap()
                .contains(super::CLI_PROTOCOL_VERSION)
        );

        #[cfg(feature = "markdown")]
        {
            let mut out = Vec::new();
            let mut err = Vec::new();
            let md = b"# Embedder\n\n## Usage\n\nIn-memory run.\n";
            let status = run(
                &[
                    "--input".to_owned(),
                    "-".to_owned(),
                    "--input-format".to_owned(),
                    "markdown".to_owned(),
                    "--format".to_owned(),
                    "text".to_owned(),
                ],
                &mut &md[..],
                &mut out,
                &mut err,
            );
            assert_eq!(status, 0);
            assert_eq!(err, Vec::<u8>::new());
            assert!(String::from_utf8(out).unwrap().contains("In-memory run."));
        }

        #[cfg(feature = "roff")]
        {
            let mut out = Vec::new();
            let mut err = Vec::new();
            let roff = b".TH EMBED 1\n.SH NAME\nembed \\- builtin\n";
            let status = run(
                &[
                    "--input".to_owned(),
                    "-".to_owned(),
                    "--input-format".to_owned(),
                    "roff".to_owned(),
                    "--format".to_owned(),
                    "text".to_owned(),
                ],
                &mut &roff[..],
                &mut out,
                &mut err,
            );
            assert_eq!(status, 0);
            assert_eq!(err, Vec::<u8>::new());
            assert!(String::from_utf8(out).unwrap().contains("builtin"));
        }
    }
}
