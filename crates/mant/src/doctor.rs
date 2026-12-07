//! Read-only installation diagnostics for the native CLI.

#[cfg(feature = "markdown")]
use std::fs;
#[cfg(feature = "roff")]
use std::path::Path;
use std::{collections::BTreeSet, fmt::Write as _};

use anstyle::{AnsiColor, Style};
use mant_protocol::{DoctorCheck, DoctorCheckStatus, DoctorEnvironment, DoctorReport};
#[cfg(feature = "markdown")]
use mant_sources::{
    ConfiguredSourceInspection, DocumentPaths, RegisteredDocumentOrigin, SourceInstallationStatus,
    SourceTransport,
};

use crate::provenance;

const OK_STYLE: Style = AnsiColor::Green.on_default().bold();
const INFO_STYLE: Style = AnsiColor::Cyan.on_default().bold();
const WARNING_STYLE: Style = AnsiColor::Yellow.on_default().bold();
const ERROR_STYLE: Style = AnsiColor::Red.on_default().bold();

struct DoctorBuilder {
    environment: DoctorEnvironment,
    checks: Vec<DoctorCheck>,
}

impl DoctorBuilder {
    fn new() -> Self {
        Self {
            environment: DoctorEnvironment {
                os: std::env::consts::OS.to_owned(),
                arch: std::env::consts::ARCH.to_owned(),
                data_root: None,
                config_path: None,
                documents_root: None,
                sources_root: None,
                manual_roots: Vec::new(),
                tldr_roots: Vec::new(),
            },
            checks: Vec::new(),
        }
    }

    fn push(
        &mut self,
        code: &str,
        status: DoctorCheckStatus,
        message: impl Into<String>,
    ) -> &mut DoctorCheck {
        self.checks.push(DoctorCheck {
            code: code.to_owned(),
            subject: None,
            status,
            message: message.into(),
            details: Vec::new(),
            remediation: None,
        });
        self.checks.last_mut().expect("doctor check was appended")
    }

    fn finish(self) -> DoctorReport {
        DoctorReport::new(
            provenance::process_producer(),
            self.environment,
            self.checks,
        )
    }
}

/// Inspect the current installation without creating storage, acquiring
/// update locks, invoking external programs, or accessing the network.
pub(crate) fn inspect_system() -> DoctorReport {
    let mut builder = DoctorBuilder::new();
    builder.push(
        "runtime.platform",
        DoctorCheckStatus::Ok,
        format!(
            "ManT {} on {}-{}",
            provenance::VERSION,
            std::env::consts::ARCH,
            std::env::consts::OS
        ),
    );
    inspect_libmandoc(&mut builder);
    inspect_application_settings(&mut builder);
    inspect_sources(&mut builder);
    inspect_manuals(&mut builder);
    inspect_tldr(&mut builder);
    builder.finish()
}

#[cfg(any(feature = "markdown", feature = "manual-extended-paths"))]
fn inspect_application_settings(builder: &mut DoctorBuilder) {
    use mant_sources::settings::{DirectoryKind, Settings};
    let settings = match Settings::load() {
        Ok(settings) => settings,
        Err(error) => {
            builder.push(
                "paths.configuration",
                DoctorCheckStatus::Error,
                error.to_string(),
            );
            return;
        }
    };
    for (kind, code, path) in [
        (
            DirectoryKind::Config,
            "paths.config-root",
            settings.config_home(),
        ),
        (
            DirectoryKind::Data,
            "paths.data-location",
            settings.data_home(),
        ),
        (
            DirectoryKind::Cache,
            "paths.cache-root",
            settings.cache_home(),
        ),
    ] {
        match path {
            Ok(path) => {
                let check = builder.push(code, DoctorCheckStatus::Info, path.to_string_lossy());
                check
                    .details
                    .push(format!("origin={}", settings.directory_origin(kind)));
            }
            Err(error) => {
                builder.push(code, DoctorCheckStatus::Error, error.to_string());
            }
        }
    }
    if let Ok(root) = settings.config_home() {
        let path = root.join("mant.toml");
        builder
            .push(
                "settings.configuration",
                DoctorCheckStatus::Info,
                if path.is_file() {
                    "loaded mant.toml"
                } else {
                    "mant.toml is absent; using environment/default settings"
                },
            )
            .subject = Some(path.to_string_lossy().into_owned());
        let environment = std::env::vars_os().collect();
        let home = mant_sources::settings::home(&environment, cfg!(windows));
        let legacy = if cfg!(windows) {
            mant_sources::settings::environment_value(&environment, "APPDATA", true)
                .map(|path| std::path::PathBuf::from(path).join("ManT"))
        } else if cfg!(target_os = "macos") {
            home.map(|path| path.join("Library/Application Support/ManT"))
        } else {
            mant_sources::settings::environment_value(&environment, "XDG_DATA_HOME", false)
                .map(std::path::PathBuf::from)
                .or_else(|| home.map(|path| path.join(".local/share")))
                .map(|path| path.join("mant"))
        };
        if let Some(legacy) = legacy {
            let old = legacy.join("sources.toml");
            if legacy != root && old.is_file() && !root.join("sources.toml").exists() {
                let check = builder.push(
                    "paths.legacy-configuration",
                    DoctorCheckStatus::Warning,
                    "legacy sources.toml exists but is not an implicit fallback",
                );
                check.subject = Some(old.to_string_lossy().into_owned());
                check.remediation = Some("rerun the installer to migrate, or copy configuration explicitly before pruning sources".to_owned());
            }
        }
    }
}

#[cfg(not(any(feature = "markdown", feature = "manual-extended-paths")))]
fn inspect_application_settings(builder: &mut DoctorBuilder) {
    builder.push(
        "settings.configuration",
        DoctorCheckStatus::Info,
        "mant.toml settings and extended manual paths are disabled in this build",
    );
}

#[cfg(feature = "roff")]
fn inspect_libmandoc(builder: &mut DoctorBuilder) {
    let probe = b".TH MANT-DOCTOR 1\n.SH NAME\nmant-doctor \\- installation probe\n";
    match mant_loader::parse_manual_bytes(Path::new("mant-doctor.1"), probe) {
        Ok(document) if !document.sections.is_empty() => {
            builder.push(
                "runtime.libmandoc",
                DoctorCheckStatus::Ok,
                "libmandoc parsed the built-in roff probe",
            );
        }
        Ok(_) => {
            builder.push(
                "runtime.libmandoc",
                DoctorCheckStatus::Error,
                "libmandoc returned an empty document for the built-in roff probe",
            );
        }
        Err(error) => {
            let check = builder.push(
                "runtime.libmandoc",
                DoctorCheckStatus::Error,
                "libmandoc could not parse the built-in roff probe",
            );
            check.details.push(error.to_string());
        }
    }
}

#[cfg(not(feature = "roff"))]
fn inspect_libmandoc(builder: &mut DoctorBuilder) {
    builder.push(
        "runtime.libmandoc",
        DoctorCheckStatus::Info,
        "native roff parsing is not enabled in this build",
    );
}

#[cfg(feature = "markdown")]
fn inspect_sources(builder: &mut DoctorBuilder) {
    let paths = match mant_sources::document_paths() {
        Ok(paths) => paths,
        Err(error) => {
            let check = builder.push(
                "paths.data-root",
                DoctorCheckStatus::Error,
                "the ManT data root could not be derived",
            );
            check.details.push(error.to_string());
            check.remediation = Some(
                "check mant.toml or set absolute MANT_CONFIG_HOME/MANT_DATA_HOME overrides"
                    .to_owned(),
            );
            return;
        }
    };
    record_paths(builder, &paths);
    inspect_data_root(builder, &paths);

    let inspection = match mant_sources::inspect_document_sources() {
        Ok(inspection) => inspection,
        Err(error) => {
            let check = builder.push(
                "sources.configuration",
                DoctorCheckStatus::Error,
                "document-source configuration could not be loaded",
            );
            check.details.push(error.to_string());
            check.remediation = Some("fix or remove the reported sources.toml".to_owned());
            return;
        }
    };
    let configured = inspection.sources.len();
    builder.push(
        "sources.configuration",
        if inspection.config_exists {
            DoctorCheckStatus::Ok
        } else {
            DoctorCheckStatus::Info
        },
        if inspection.config_exists {
            format!("loaded {configured} configured source(s)")
        } else {
            "sources.toml is absent; no managed sources are configured".to_owned()
        },
    );
    inspect_registered_documents(builder);

    let git_required = inspection
        .sources
        .iter()
        .any(|source| source.transport == SourceTransport::Git);
    for source in &inspection.sources {
        push_configured_source(builder, source);
    }
    for source in &inspection.orphaned {
        let check = builder.push(
            "sources.orphaned",
            DoctorCheckStatus::Warning,
            if source.removable {
                "an updater-owned source is absent from sources.toml"
            } else {
                "an unconfigured source entry cannot be verified for pruning"
            },
        );
        check.subject = Some(source.source.clone());
        check.details.push(source.path.clone());
        if let Some(error) = &source.error {
            check.details.push(error.clone());
        }
        check.remediation = Some(if source.removable {
            markdown_maintenance_hint("mant --prune-docs --dry-run")
        } else {
            "inspect the reported entry manually".to_owned()
        });
    }
    if git_required && cfg!(feature = "markdown-update") {
        if let Some(path) = mant_loader::find_host_executable("git") {
            let check = builder.push(
                "tools.git",
                DoctorCheckStatus::Ok,
                "Git is available for configured sources",
            );
            check.details.push(path.to_string_lossy().into_owned());
        } else {
            let check = builder.push(
                "tools.git",
                DoctorCheckStatus::Warning,
                "Git is required by a configured source but was not found on PATH",
            );
            check.remediation = Some("install Git and ensure it is on PATH".to_owned());
        }
    }
}

#[cfg(not(feature = "markdown"))]
fn inspect_sources(builder: &mut DoctorBuilder) {
    builder.push(
        "runtime.markdown",
        DoctorCheckStatus::Info,
        "Markdown document loading is not enabled in this build",
    );
}

#[cfg(feature = "markdown")]
fn record_paths(builder: &mut DoctorBuilder, paths: &DocumentPaths) {
    builder.environment.data_root = Some(paths.root.to_string_lossy().into_owned());
    builder.environment.config_path = Some(paths.config.to_string_lossy().into_owned());
    builder.environment.documents_root = Some(paths.documents.to_string_lossy().into_owned());
    builder.environment.sources_root = Some(paths.sources.to_string_lossy().into_owned());
}

#[cfg(feature = "markdown")]
fn inspect_data_root(builder: &mut DoctorBuilder, paths: &DocumentPaths) {
    match fs::symlink_metadata(&paths.root) {
        Ok(metadata) if metadata.file_type().is_dir() => {
            builder.push(
                "paths.data-root",
                DoctorCheckStatus::Ok,
                "the ManT data root is a directory",
            );
        }
        Ok(_) => {
            let check = builder.push(
                "paths.data-root",
                DoctorCheckStatus::Error,
                "the ManT data root is not a directory",
            );
            check
                .details
                .push(paths.root.to_string_lossy().into_owned());
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            builder.push(
                "paths.data-root",
                DoctorCheckStatus::Info,
                "the ManT data root has not been created yet",
            );
        }
        Err(error) => {
            let check = builder.push(
                "paths.data-root",
                DoctorCheckStatus::Error,
                "the ManT data root could not be inspected",
            );
            check.details.push(error.to_string());
        }
    }
}

#[cfg(feature = "markdown")]
fn inspect_registered_documents(builder: &mut DoctorBuilder) {
    match mant_sources::list_registered_documents() {
        Ok(documents) => {
            let personal = documents
                .iter()
                .filter(|document| document.origin == RegisteredDocumentOrigin::Documents)
                .count();
            let managed = documents.len().saturating_sub(personal);
            builder.push(
                "documents.registry",
                if documents.is_empty() {
                    DoctorCheckStatus::Info
                } else {
                    DoctorCheckStatus::Ok
                },
                format!("indexed {personal} personal and {managed} managed document(s)"),
            );
        }
        Err(error) => {
            let check = builder.push(
                "documents.registry",
                DoctorCheckStatus::Error,
                "the registered Markdown catalog could not be built",
            );
            check.details.push(error.to_string());
        }
    }
}

#[cfg(feature = "markdown")]
fn push_configured_source(builder: &mut DoctorBuilder, source: &ConfiguredSourceInspection) {
    let (status, message, remediation) = match source.status {
        SourceInstallationStatus::Ready => (
            DoctorCheckStatus::Ok,
            "configured source is installed and consistent with local configuration",
            None,
        ),
        SourceInstallationStatus::Missing => (
            DoctorCheckStatus::Warning,
            "configured source is not installed",
            Some("mant --update-docs"),
        ),
        SourceInstallationStatus::Stale => (
            DoctorCheckStatus::Warning,
            "installed source does not match its active configuration",
            Some("mant --update-docs"),
        ),
        SourceInstallationStatus::Invalid => (
            DoctorCheckStatus::Warning,
            "installed source is invalid or unreadable",
            Some("mant --update-docs"),
        ),
    };
    let check = builder.push("sources.installation", status, message);
    check.subject = Some(source.source.clone());
    check.details.push(format!(
        "transport={}, priority={}",
        match source.transport {
            SourceTransport::Git => "git",
            SourceTransport::Archive => "archive",
        },
        source.priority
    ));
    if let Some(revision) = &source.revision {
        check.details.push(format!("revision={revision}"));
    }
    if let Some(documents) = source.documents {
        check.details.push(format!("documents={documents}"));
    }
    if source.status == SourceInstallationStatus::Ready {
        check
            .details
            .push("remote freshness was not checked".to_owned());
    }
    if let Some(detail) = &source.detail {
        check.details.push(detail.clone());
    }
    check.remediation = remediation.map(markdown_maintenance_hint);
}

fn inspect_manuals(builder: &mut DoctorBuilder) {
    let discovery = mant_loader::inspect_manual_roots();
    for diagnostic in &discovery.diagnostics {
        push_manual_path_diagnostic(builder, diagnostic);
    }
    let roots = discovery.roots;
    builder.environment.manual_roots = roots
        .iter()
        .map(|root| root.to_string_lossy().into_owned())
        .collect();
    let existing = roots.iter().filter(|root| root.is_dir()).count();
    let index = mant_loader::ManualIndex::from_roots(roots);
    let pages = index.pages().len();
    let db_roots = index.database_roots().len();
    let sections = index
        .pages()
        .iter()
        .map(|page| page.section.as_str())
        .collect::<BTreeSet<_>>()
        .len();
    let status = if pages > 0 {
        DoctorCheckStatus::Ok
    } else if !cfg!(feature = "manual-scan") || cfg!(windows) {
        DoctorCheckStatus::Info
    } else {
        DoctorCheckStatus::Warning
    };
    let message = if pages == 0 && !cfg!(feature = "manual-scan") {
        format!(
            "discovered {existing} existing manual root(s) for direct lookup; recursive directory scanning is disabled"
        )
    } else if db_roots > 0 {
        format!(
            "indexed {pages} native manual page(s) in {sections} section(s) from {existing} existing root(s) ({db_roots} via host manual database)"
        )
    } else {
        format!(
            "indexed {pages} native manual page(s) in {sections} section(s) from {existing} existing root(s)"
        )
    };
    let check = builder.push("manuals.index", status, message);
    if pages == 0 && cfg!(feature = "manual-scan") && !cfg!(windows) {
        check.remediation = Some("install manual pages or set MANT_MANPATH".to_owned());
    }
}

fn push_manual_path_diagnostic(
    builder: &mut DoctorBuilder,
    diagnostic: &mant_loader::ManualPathDiagnostic,
) {
    let check = builder.push(
        "manuals.configuration",
        DoctorCheckStatus::Warning,
        &diagnostic.message,
    );
    check.subject = Some(diagnostic.config_path.to_string_lossy().into_owned());
    if let Some(line) = diagnostic.line {
        check.details.push(format!("line={line}"));
    }
    check.remediation = Some("fix or remove the reported man.conf directive".to_owned());
}

#[cfg(feature = "tldr")]
fn inspect_tldr(builder: &mut DoctorBuilder) {
    let environment = std::env::vars().collect::<std::collections::BTreeMap<_, _>>();
    let platform = match mant_loader::HostPlatform::current() {
        Ok(platform) => platform,
        Err(error) => {
            let check = builder.push(
                "tldr.cache",
                DoctorCheckStatus::Info,
                "tldr cache conventions are unavailable on this platform",
            );
            check.details.push(error.to_string());
            return;
        }
    };
    let client = mant_loader::find_host_executable("tldr");
    let roots =
        match mant_loader::get_tldr_read_cache_dirs(&environment, platform, client.is_some()) {
            Ok(roots) => roots,
            Err(error) => {
                let check = builder.push(
                    "tldr.cache",
                    DoctorCheckStatus::Warning,
                    "tldr cache paths could not be derived",
                );
                check.details.push(error.to_string());
                return;
            }
        };
    builder.environment.tldr_roots = roots
        .iter()
        .map(|root| root.to_string_lossy().into_owned())
        .collect();
    let readable = roots.iter().filter(|root| root.is_dir()).count();
    let explicit_override = environment
        .keys()
        .any(|name| name.eq_ignore_ascii_case("MANT_TLDR_DIR"));
    let status = if readable > 0 {
        DoctorCheckStatus::Ok
    } else if explicit_override {
        DoctorCheckStatus::Warning
    } else {
        DoctorCheckStatus::Info
    };
    let check = builder.push(
        "tldr.cache",
        status,
        if readable > 0 {
            format!("found {readable} readable tldr cache root(s)")
        } else {
            "no readable tldr cache root was found".to_owned()
        },
    );
    if let Some(client) = client {
        check
            .details
            .push(format!("client={}", client.to_string_lossy()));
    }
    if readable == 0 {
        check.remediation = Some(tldr_maintenance_hint("mant --update-tldr"));
    }
}

#[cfg(not(feature = "tldr"))]
fn inspect_tldr(builder: &mut DoctorBuilder) {
    builder.push(
        "runtime.tldr",
        DoctorCheckStatus::Info,
        "tldr quick references are not enabled in this build",
    );
}

#[cfg(any(feature = "markdown", test))]
fn markdown_maintenance_hint(command: &str) -> String {
    if cfg!(feature = "markdown-update") {
        command.to_owned()
    } else {
        format!("use a ManT build with the markdown-update feature to run {command}")
    }
}

#[cfg(any(feature = "tldr", test))]
fn tldr_maintenance_hint(command: &str) -> String {
    if cfg!(feature = "tldr-update") {
        command.to_owned()
    } else {
        format!("use a ManT build with the tldr-update feature to run {command}")
    }
}

/// Render a bounded copy-friendly report. Only fixed status labels receive
/// terminal styling; inspected values remain ordinary text.
pub(crate) fn render_text(report: &DoctorReport, color: bool) -> String {
    let mut output = String::from("ManT doctor\n\n");
    for check in &report.checks {
        let label = match check.status {
            DoctorCheckStatus::Ok => "ok",
            DoctorCheckStatus::Info => "info",
            DoctorCheckStatus::Warning => "warning",
            DoctorCheckStatus::Error => "error",
        };
        let subject = check
            .subject
            .as_deref()
            .map_or_else(String::new, |subject| {
                format!(" [{}]", terminal_safe(subject))
            });
        let code = terminal_safe(&check.code);
        let message = terminal_safe(&check.message);
        if color {
            let style = match check.status {
                DoctorCheckStatus::Ok => OK_STYLE,
                DoctorCheckStatus::Info => INFO_STYLE,
                DoctorCheckStatus::Warning => WARNING_STYLE,
                DoctorCheckStatus::Error => ERROR_STYLE,
            };
            writeln!(
                output,
                "{style}[{label}]{style:#} {code}{subject}: {message}"
            )
            .expect("writing to String cannot fail");
        } else {
            writeln!(output, "[{label}] {code}{subject}: {message}")
                .expect("writing to String cannot fail");
        }
        for detail in &check.details {
            writeln!(output, "       {}", terminal_safe(detail))
                .expect("writing to String cannot fail");
        }
        if let Some(remediation) = &check.remediation {
            let remediation = terminal_safe(remediation);
            if color {
                writeln!(
                    output,
                    "       {INFO_STYLE}hint:{INFO_STYLE:#} {remediation}"
                )
                .expect("writing to String cannot fail");
            } else {
                writeln!(output, "       hint: {remediation}")
                    .expect("writing to String cannot fail");
            }
        }
    }
    writeln!(
        output,
        "\n{} ok, {} info, {} warning(s), {} error(s)",
        report.summary.ok, report.summary.info, report.summary.warnings, report.summary.errors
    )
    .expect("writing to String cannot fail");
    output
}

fn terminal_safe(value: &str) -> String {
    let mut safe = String::with_capacity(value.len());
    for character in value.chars() {
        if character.is_control() {
            safe.extend(character.escape_default());
        } else {
            safe.push(character);
        }
    }
    safe
}

#[cfg(test)]
mod tests {
    use mant_protocol::{
        DoctorCheck, DoctorCheckStatus, DoctorEnvironment, DoctorReport, Producer,
    };
    #[cfg(feature = "markdown")]
    use mant_sources::{ConfiguredSourceInspection, SourceInstallationStatus, SourceTransport};

    #[cfg(feature = "markdown")]
    use super::push_configured_source;
    use super::{DoctorBuilder, push_manual_path_diagnostic, render_text, terminal_safe};

    fn report() -> DoctorReport {
        DoctorReport::new(
            Producer {
                name: "mant".to_owned(),
                version: "0.9.0".to_owned(),
                engine: None,
            },
            DoctorEnvironment {
                os: "linux".to_owned(),
                arch: "x86_64".to_owned(),
                data_root: None,
                config_path: None,
                documents_root: None,
                sources_root: None,
                manual_roots: Vec::new(),
                tldr_roots: Vec::new(),
            },
            vec![DoctorCheck {
                code: "sources.installation".to_owned(),
                subject: Some("team".to_owned()),
                status: DoctorCheckStatus::Warning,
                message: "configured source is not installed".to_owned(),
                details: vec!["transport=git, priority=1".to_owned()],
                remediation: Some("mant --update-docs".to_owned()),
            }],
        )
    }

    #[test]
    fn text_report_is_copy_friendly_and_colors_only_terminal_labels() {
        let plain = render_text(&report(), false);
        assert!(plain.contains("[warning] sources.installation [team]"));
        assert!(plain.contains("hint: mant --update-docs"));
        assert!(!plain.contains('\u{1b}'));

        let colored = render_text(&report(), true);
        assert!(colored.contains('\u{1b}'));
        assert!(colored.contains("sources.installation [team]"));
    }

    #[test]
    fn terminal_report_escapes_dynamic_control_characters() {
        assert_eq!(
            terminal_safe("path\u{1b}[2J\nnext"),
            "path\\u{1b}[2J\\nnext"
        );
    }

    #[test]
    #[cfg(feature = "markdown")]
    fn ready_sources_claim_only_local_consistency() {
        let mut builder = DoctorBuilder::new();
        push_configured_source(
            &mut builder,
            &ConfiguredSourceInspection {
                source: "team".to_owned(),
                transport: SourceTransport::Git,
                priority: 1,
                status: SourceInstallationStatus::Ready,
                revision: Some("0123456789abcdef".to_owned()),
                documents: Some(42),
                detail: None,
            },
        );

        let check = builder.checks.first().expect("source check");
        assert_eq!(
            check.message,
            "configured source is installed and consistent with local configuration"
        );
        assert!(
            check
                .details
                .iter()
                .any(|detail| detail == "remote freshness was not checked")
        );
        assert!(!check.message.contains("current"));
    }

    #[test]
    fn maintenance_remediation_respects_the_compiled_capability() {
        let tldr_hint = super::tldr_maintenance_hint("mant --update-tldr");
        if cfg!(feature = "tldr-update") {
            assert_eq!(tldr_hint, "mant --update-tldr");
        } else {
            assert_eq!(
                tldr_hint,
                "use a ManT build with the tldr-update feature to run mant --update-tldr"
            );
        }
        let md_hint = super::markdown_maintenance_hint("mant --update-docs");
        if cfg!(feature = "markdown-update") {
            assert_eq!(md_hint, "mant --update-docs");
        } else {
            assert_eq!(
                md_hint,
                "use a ManT build with the markdown-update feature to run mant --update-docs"
            );
        }
    }

    #[test]
    fn invalid_manual_configuration_is_visible_without_stopping_the_index() {
        let mut builder = DoctorBuilder::new();
        push_manual_path_diagnostic(
            &mut builder,
            &mant_loader::ManualPathDiagnostic {
                config_path: std::path::PathBuf::from(r"C:\Users\demo\man.conf"),
                line: Some(7),
                message: "manual path must be absolute".to_owned(),
            },
        );

        let check = builder.checks.first().expect("manual configuration check");
        assert_eq!(check.code, "manuals.configuration");
        assert_eq!(check.status, DoctorCheckStatus::Warning);
        assert_eq!(check.details, ["line=7"]);
        assert_eq!(
            check.remediation.as_deref(),
            Some("fix or remove the reported man.conf directive")
        );
    }
}
