//! CLI input adaptation and presentation around complete document requests.
#[cfg(any(feature = "markdown", feature = "roff"))]
use crate::error::query_execution_failure;
#[cfg(feature = "markdown")]
use crate::request_input::read_utf8_input;
use crate::{
    application,
    arguments::{ColorMode, OutputOptions, QueryFormat, QuerySource},
    delivery,
    error::Failure,
    host::CliHost,
    presentation::{self, render_query_result},
    provenance,
    request_input::{NativeRequest, read_native_request, read_query_request},
};
#[cfg(feature = "roff")]
use crate::{error::query_failure, request_input::read_input_bytes};
use mant_loader::LoadPolicy;
use mant_protocol::{InputFormat, ScopeQueryRequest, ScopeRequestSchema};
use std::io::Read;

/// Normalized fields of a conventional CLI document query.
pub(super) struct QueryExecution {
    pub(super) source: QuerySource,
    pub(super) policy: LoadPolicy,
    pub(super) output: QueryOutput,
}

/// Resolved presentation policy shared by single- and multi-document queries.
#[derive(Debug, Clone, Copy)]
pub(super) struct QueryOutput {
    pub(super) presentation: OutputOptions,
    pub(super) pretty: bool,
    pub(super) preserve_anchors: bool,
    pub(super) target: presentation::OutputTarget,
}

impl QueryOutput {
    fn render_options(self) -> presentation::RenderOptions {
        presentation::RenderOptions {
            format: self.presentation.format(),
            pretty: self.pretty,
            preserve_anchors: self.preserve_anchors,
            color: self.presentation.color == ColorMode::Always,
            target: self.target,
            markdown_math: self.presentation.markdown_math,
        }
    }
}

/// Load one manual query and render the projection encoded in its request.
pub(super) fn execute_query(
    command: QueryExecution,
    input: &mut dyn Read,
    host: &dyn CliHost,
) -> Result<String, Failure> {
    let QueryExecution {
        source,
        policy,
        output,
    } = command;
    let source = match source {
        QuerySource::ScopeArguments { scope, view } => {
            return execute_scope_arguments(scope, view, output, policy, host);
        }
        QuerySource::StdinJson => match read_native_request(input)? {
            NativeRequest::Query(request) => QuerySource::Arguments(request),
            NativeRequest::Scope(request) => {
                return execute_scope_request(&request, output, host);
            }
        },
        source => source,
    };
    let mut result = match source {
        QuerySource::InputStdin { format, view } => {
            execute_stdin_input(format, &view, policy, input, host)?
        }
        source => {
            let request = read_query_request(source, input)?;
            application::execute_query(&request, policy, host)?
        }
    };
    let content_complete = match &result {
        mant_engine::QueryViewResult::Full(query) => query
            .document
            .as_ref()
            .is_none_or(|document| mant_ir::content_complete(&document.diagnostics)),
        mant_engine::QueryViewResult::Outline(outline) => outline.content_complete,
        mant_engine::QueryViewResult::Excerpt(excerpt) => excerpt.content_complete,
        mant_engine::QueryViewResult::Explanation(explanation) => explanation.content_complete,
        mant_engine::QueryViewResult::Search(search) => search.content_complete,
    };
    if !content_complete {
        eprintln!("mant: warning: source document content is incomplete; inspect diagnostics");
    }
    if policy == LoadPolicy::TldrOnly && output.presentation.format.is_none() {
        let color = output.presentation.color;
        let mant_engine::QueryViewResult::Excerpt(mant_protocol::QueryExcerpt {
            selections, ..
        }) = &result
        else {
            return Err(Failure::operational(
                "the tldr terminal presentation requires a tldr excerpt",
            ));
        };
        let document = selections.iter().find_map(|selection| match selection {
            mant_protocol::ExcerptSelection::Tldr { document, .. } => Some(document),
            _ => None,
        });
        return document.map_or_else(
            || Err(Failure::operational("no tldr quick reference is available")),
            |document| {
                Ok(delivery::tldr::render_tldr_terminal(
                    document,
                    color == ColorMode::Always,
                ))
            },
        );
    }
    let options = output.render_options();
    if options.format == QueryFormat::Json {
        provenance::identify_query_projection(&mut result);
    }
    render_query_result(&result, options)
}

fn execute_scope_arguments(
    scope: mant_protocol::DocumentScope,
    view: Option<mant_protocol::ScopeQueryView>,
    output: QueryOutput,
    policy: LoadPolicy,
    host: &dyn CliHost,
) -> Result<String, Failure> {
    let Some(view) = view else {
        return Err(Failure::usage(
            "multi-document output requires --search or --explain; use --display tui for interactive reading",
        ));
    };
    if policy != LoadPolicy::Combined {
        return Err(Failure::usage(
            "--manual and --tldr do not apply to multi-document scopes",
        ));
    }
    let request = ScopeQueryRequest {
        schema: ScopeRequestSchema::V0Dot14,
        scope,
        view,
    };
    execute_scope_request(&request, output, host)
}

fn execute_scope_request(
    request: &ScopeQueryRequest,
    output: QueryOutput,
    host: &dyn CliHost,
) -> Result<String, Failure> {
    let mut response = application::execute_scope_query(request, host)?;
    let content_complete = match &response.result {
        mant_protocol::ScopeQueryResult::Search { search } => search.content_complete,
        mant_protocol::ScopeQueryResult::Explain { explanation } => explanation
            .documents
            .iter()
            .all(|document| document.content_complete),
    };
    if !content_complete {
        eprintln!("mant: warning: source document content is incomplete; inspect diagnostics");
    }
    let options = output.render_options();
    if options.format == QueryFormat::Json {
        provenance::identify_scope_query(&mut response);
    }
    presentation::render_scope_query_result(&response, options)
}

fn execute_stdin_input(
    format: InputFormat,
    view: &mant_protocol::QueryView,
    policy: LoadPolicy,
    input: &mut dyn Read,
    host: &dyn CliHost,
) -> Result<mant_engine::QueryViewResult, Failure> {
    validate_markdown_policy(policy)?;
    #[cfg(not(any(feature = "markdown", feature = "roff")))]
    {
        let _ = (view, input, host);
        return Err(match format {
            InputFormat::Markdown => {
                Failure::operational("Markdown document loading requires the 'markdown' feature")
            }
            InputFormat::Roff => Failure::usage("native roff input is unavailable in this build"),
            InputFormat::Auto => unreachable!("stdin input format is validated by clap"),
        });
    }
    #[cfg(any(feature = "markdown", feature = "roff"))]
    {
        #[cfg(not(feature = "markdown"))]
        let _ = host;
        let query = match format {
            InputFormat::Markdown => {
                #[cfg(feature = "markdown")]
                {
                    let source =
                        read_utf8_input(input, mant_loader::MAX_MARKDOWN_BYTES, "Markdown input")?;
                    host.query_markdown(&source)?
                }
                #[cfg(not(feature = "markdown"))]
                return Err(Failure::operational(
                    "Markdown document loading requires the 'markdown' feature",
                ));
            }
            InputFormat::Roff => {
                #[cfg(feature = "roff")]
                {
                    let source =
                        read_input_bytes(input, mant_loader::MAX_MANUAL_BYTES, "roff input")?;
                    mant_loader::load_roff_bytes(&source)
                        .map_err(|error| query_failure(mant_engine::QueryError::Load(error)))?
                }
                #[cfg(not(feature = "roff"))]
                return Err(Failure::usage(
                    "native roff input is unavailable in this build",
                ));
            }
            InputFormat::Auto => unreachable!("stdin input format is validated by clap"),
        };
        mant_engine::project_query_view(query, view).map_err(query_execution_failure)
    }
}

fn validate_markdown_policy(policy: LoadPolicy) -> Result<(), Failure> {
    if policy != LoadPolicy::Combined {
        return Err(Failure::usage(
            "content-only policies do not apply to Markdown input",
        ));
    }
    Ok(())
}
