//! Resolves logical document names across registered sources, manuals, and tldr.

#[cfg(feature = "markdown")]
use super::load_markdown_text;
use super::{
    DocumentAddress, FullDocumentMode, LoadError, LoadHost, LoadPolicy, LoadedManual,
    ManualLoadError, ManualRequest, QuickReferenceMode, RegisteredLookupPhase, RegisteredSelection,
    RegisteredSelectionGroup, ResolvedContent, TldrDocument,
};
use crate::ManualLookupMode;

pub(super) fn query_named_document(
    name: &str,
    requested_source: Option<&str>,
    requested_manual_section: Option<&str>,
    policy: LoadPolicy,
    host: &dyn LoadHost,
    layout: Option<&mut Option<mant_codec::DecodedLinkDocument>>,
) -> Result<ResolvedContent, LoadError> {
    query_named_with_mode(
        name,
        requested_source,
        requested_manual_section,
        policy,
        host,
        ManualLookupMode::Compatible,
        layout,
    )
}

fn query_named_with_mode(
    name: &str,
    requested_source: Option<&str>,
    requested_manual_section: Option<&str>,
    policy: LoadPolicy,
    host: &dyn LoadHost,
    lookup_mode: ManualLookupMode,
    layout: Option<&mut Option<mant_codec::DecodedLinkDocument>>,
) -> Result<ResolvedContent, LoadError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(LoadError::EmptyName);
    }
    if let Some(address) = DocumentAddress::parse_catalog_path(name) {
        if requested_source.is_some() || requested_manual_section.is_some() {
            return Err(LoadError::ConflictingSourceSelectors);
        }
        return query_catalog_address(name, &address, policy, host, layout);
    }
    let section = requested_manual_section.map(str::trim);
    if section.is_some_and(|section| !crate::is_manual_section(section)) {
        return Err(LoadError::InvalidManualSection);
    }
    let section = section.map(ToOwned::to_owned);
    let source = requested_source.map(str::trim);
    if source.is_some_and(str::is_empty) {
        return Err(LoadError::InvalidSource);
    }
    let plan = policy.named_resolution_plan(section.is_some());
    if source.is_some() && (section.is_some() || plan.document == FullDocumentMode::NativeManual) {
        return Err(LoadError::ConflictingSourceSelectors);
    }
    let candidates = match lookup_mode {
        ManualLookupMode::Compatible => host.name_candidates(name),
        ManualLookupMode::Exact => vec![name.to_owned()],
    };

    if plan.quick_reference == QuickReferenceMode::Only {
        if !host.tldr_available() {
            return Err(LoadError::TldrBackendUnavailable);
        }
        if source.is_some() && !host.markdown_available() {
            return Err(LoadError::MarkdownBackendUnavailable);
        }
        if let Some(section) = section.as_deref()
            && !crate::is_command_manual_section(section)
        {
            return Err(LoadError::TldrManualSection {
                section: section.to_owned(),
            });
        }
        return query_tldr_only(name, &candidates, source, host);
    }

    if source.is_some() && !host.markdown_available() {
        return Err(LoadError::MarkdownBackendUnavailable);
    }

    // Personal documents and positive-priority sources form the preferred
    // registration phase. Explicit source selection always wins regardless of
    // its configured rank. Non-positive sources are consulted only after the
    // priority-zero native-manual phase fails.
    if plan.document == FullDocumentMode::Priority && host.markdown_available() {
        let registered = host
            .locate_registered_document(&candidates, source, RegisteredLookupPhase::BeforeBuiltin)
            .map_err(|detail| LoadError::Registry { detail })?;
        if let Some(registered) = registered {
            return query_registered_document(name, &registered, host);
        }
        if source.is_some() {
            return Err(LoadError::NoReadableContent {
                name: name.to_owned(),
            });
        }
    }

    if plan.document == FullDocumentMode::NativeManual && !host.native_available() {
        return Err(LoadError::NativeBackendUnavailable { tldr_topic: None });
    }
    let manual = if host.native_available() {
        load_manual(
            name,
            &candidates,
            section.as_deref(),
            lookup_mode,
            host,
            layout,
        )
        .map_err(LoadError::Manual)
    } else {
        Err(LoadError::NativeBackendUnavailable { tldr_topic: None })
    };

    let tldr = match plan.quick_reference {
        QuickReferenceMode::AttachToCommandManual if host.tldr_available() => match &manual {
            Ok(manual) if manual_accepts_tldr(manual) => host.read_tldr(name).ok().flatten(),
            Err(_)
                if section
                    .as_deref()
                    .is_none_or(crate::is_command_manual_section) =>
            {
                host.read_tldr(name).ok().flatten()
            }
            Ok(_) | Err(_) => None,
        },
        QuickReferenceMode::AttachToCommandManual | QuickReferenceMode::Exclude => None,
        QuickReferenceMode::Only => unreachable!("tldr-only queries returned before manual I/O"),
    };

    match plan.document {
        FullDocumentMode::Priority => {
            finish_unqualified_manual(name, &candidates, manual, tldr, host)
        }
        FullDocumentMode::NativeManual => finish_selected_manual(name, manual, tldr),
        FullDocumentMode::None => unreachable!("tldr-only queries returned before manual I/O"),
    }
}

fn manual_accepts_tldr(manual: &LoadedManual) -> bool {
    let DocumentAddress::Manual { manual_section, .. } = &manual.address else {
        return false;
    };
    crate::is_command_manual_section(manual_section)
}

fn query_catalog_address(
    selector: &str,
    address: &DocumentAddress,
    policy: LoadPolicy,
    host: &dyn LoadHost,
    layout: Option<&mut Option<mant_codec::DecodedLinkDocument>>,
) -> Result<ResolvedContent, LoadError> {
    match address {
        DocumentAddress::Markdown { .. } if policy == LoadPolicy::TldrOnly => {
            if !host.tldr_available() {
                return Err(LoadError::TldrBackendUnavailable);
            }
            if !host.markdown_available() {
                return Err(LoadError::MarkdownBackendUnavailable);
            }
            let registered = host
                .locate_registered_address(address)
                .map_err(|detail| LoadError::Registry { detail })?
                .ok_or_else(|| LoadError::TldrNotFound {
                    topic: selector.to_owned(),
                })?;
            query_registered_tldr(selector, &registered, host)?.ok_or_else(|| {
                LoadError::TldrNotFound {
                    topic: selector.to_owned(),
                }
            })
        }
        DocumentAddress::Markdown { .. }
            if policy.named_resolution_plan(false).document == FullDocumentMode::NativeManual =>
        {
            Err(LoadError::ConflictingSourceSelectors)
        }
        DocumentAddress::Markdown { .. } => {
            if !host.markdown_available() {
                return Err(LoadError::MarkdownBackendUnavailable);
            }
            let registered = host
                .locate_registered_address(address)
                .map_err(|detail| LoadError::Registry { detail })?
                .ok_or_else(|| LoadError::NoReadableContent {
                    name: selector.to_owned(),
                })?;
            query_registered_document(selector, &registered, host)
        }
        DocumentAddress::Manual {
            name,
            manual_section,
        } => query_named_with_mode(
            name,
            None,
            Some(manual_section),
            policy,
            host,
            ManualLookupMode::Exact,
            layout,
        ),
    }
}

fn query_tldr_only(
    name: &str,
    candidates: &[String],
    source: Option<&str>,
    host: &dyn LoadHost,
) -> Result<ResolvedContent, LoadError> {
    if host.markdown_available() {
        let before = host
            .locate_registered_document_groups(
                candidates,
                source,
                RegisteredLookupPhase::BeforeBuiltin,
            )
            .map_err(|detail| LoadError::Registry { detail })?;
        if let Some(tldr) = first_registered_tldr(name, before, host)? {
            return Ok(tldr);
        }
    }
    if source.is_some() {
        return Err(LoadError::TldrNotFound {
            topic: name.to_owned(),
        });
    }

    if let Some(tldr) = host.read_tldr(name).map_err(|detail| LoadError::Tldr {
        topic: name.to_owned(),
        detail,
    })? {
        return Ok(ResolvedContent {
            address: None,
            label: name.to_owned(),
            document: None,
            tldr: Some(tldr),
        });
    }

    if host.markdown_available() {
        let after = host
            .locate_registered_document_groups(
                candidates,
                None,
                RegisteredLookupPhase::AfterBuiltin,
            )
            .map_err(|detail| LoadError::Registry { detail })?;
        if let Some(tldr) = first_registered_tldr(name, after, host)? {
            return Ok(tldr);
        }
    }
    Err(LoadError::TldrNotFound {
        topic: name.to_owned(),
    })
}

fn first_registered_tldr(
    name: &str,
    groups: Vec<RegisteredSelectionGroup>,
    host: &dyn LoadHost,
) -> Result<Option<ResolvedContent>, LoadError> {
    for group in groups {
        let mut matches = Vec::new();
        for registered in group.documents {
            if let Some(tldr) = query_registered_tldr(name, &registered, host)? {
                matches.push(tldr);
            }
        }
        match matches.len() {
            0 => {}
            1 => return Ok(matches.pop()),
            _ => {
                let choices = matches
                    .iter()
                    .filter_map(|candidate| candidate.address.as_ref())
                    .map(DocumentAddress::catalog_path)
                    .collect::<Vec<_>>()
                    .join("', '");
                return Err(LoadError::Registry {
                    detail: format!(
                        "tldr selector '{name}' is ambiguous at one document priority: '{choices}'"
                    ),
                });
            }
        }
    }
    Ok(None)
}

fn query_registered_tldr(
    name: &str,
    registered: &RegisteredSelection,
    host: &dyn LoadHost,
) -> Result<Option<ResolvedContent>, LoadError> {
    let resolved = query_registered_document(name, registered, host)?;
    let Some(tldr) = resolved.tldr else {
        return Ok(None);
    };
    Ok(Some(ResolvedContent {
        address: resolved.address,
        label: resolved.label,
        document: None,
        tldr: Some(tldr),
    }))
}

fn finish_selected_manual(
    name: &str,
    manual: Result<LoadedManual, LoadError>,
    tldr: Option<TldrDocument>,
) -> Result<ResolvedContent, LoadError> {
    match manual {
        Ok(manual) => Ok(ResolvedContent {
            address: Some(manual.address),
            label: name.to_owned(),
            document: manual.document,
            tldr,
        }),
        Err(error) if tldr.is_some() => Err(with_tldr_hint(error, name)),
        Err(error) => Err(error),
    }
}

fn finish_unqualified_manual(
    name: &str,
    candidates: &[String],
    manual: Result<LoadedManual, LoadError>,
    tldr: Option<TldrDocument>,
    host: &dyn LoadHost,
) -> Result<ResolvedContent, LoadError> {
    match manual {
        Ok(manual) => Ok(ResolvedContent {
            address: Some(manual.address),
            label: name.to_owned(),
            document: manual.document,
            tldr,
        }),
        Err(error) => {
            if host.markdown_available() {
                let registered = host
                    .locate_registered_document(
                        candidates,
                        None,
                        RegisteredLookupPhase::AfterBuiltin,
                    )
                    .map_err(|detail| LoadError::Registry { detail })?;
                if let Some(registered) = registered {
                    return query_registered_document(name, &registered, host);
                }
            }
            if tldr.is_some() {
                Err(with_tldr_hint(error, name))
            } else {
                Err(error)
            }
        }
    }
}

fn with_tldr_hint(error: LoadError, topic: &str) -> LoadError {
    match error {
        LoadError::Manual(error) => LoadError::ManualWithTldr {
            error,
            topic: topic.to_owned(),
        },
        LoadError::NativeBackendUnavailable { .. } => LoadError::NativeBackendUnavailable {
            tldr_topic: Some(topic.to_owned()),
        },
        other => other,
    }
}

fn query_registered_document(
    name: &str,
    registered: &RegisteredSelection,
    host: &dyn LoadHost,
) -> Result<ResolvedContent, LoadError> {
    if !host.markdown_available() {
        return Err(LoadError::MarkdownBackendUnavailable);
    }
    #[cfg(feature = "markdown")]
    {
        let path = &registered.path;
        let source_path = path.to_string_lossy().into_owned();
        let source = host
            .read_markdown(path)
            .map_err(|detail| LoadError::Markdown {
                path: source_path.clone(),
                detail,
            })?;
        let mut query = load_markdown_text(&source, Some(source_path))?;
        name.clone_into(&mut query.label);
        query.address = Some(registered.address.clone());
        Ok(query)
    }
    #[cfg(not(feature = "markdown"))]
    {
        let _ = (name, registered);
        Err(LoadError::MarkdownBackendUnavailable)
    }
}

fn load_manual(
    requested_name: &str,
    candidates: &[String],
    section: Option<&str>,
    lookup_mode: ManualLookupMode,
    host: &dyn LoadHost,
    layout: Option<&mut Option<mant_codec::DecodedLinkDocument>>,
) -> Result<LoadedManual, ManualLoadError> {
    let mut first_locate_error = None;
    let mut located = None;
    for candidate in candidates {
        let request = ManualRequest {
            name: candidate.clone(),
            manual_section: section.map(ToOwned::to_owned),
            lookup_mode,
        };
        match host.locate_manual(&request) {
            Ok(page) => {
                located = Some(page);
                break;
            }
            Err(error) => {
                first_locate_error.get_or_insert(error);
            }
        }
    }
    let Some(page) = located else {
        let error =
            first_locate_error.unwrap_or_else(|| "no name candidates were available".to_owned());
        return Err(ManualLoadError::NotFound {
            name: requested_name.to_owned(),
            detail: error,
        });
    };

    let source_path = page.path.clone();
    let address = DocumentAddress::Manual {
        name: page.name.clone(),
        manual_section: page.section.clone(),
    };
    let mut decoded = if layout.is_some() {
        host.parse_manual_with_layout(&page)
    } else {
        host.parse_manual(&page)
            .map(mant_codec::DecodedLinkDocument::from_plain)
    }
    .map_err(|detail| ManualLoadError::Parse {
        name: requested_name.to_owned(),
        detail,
    })?;
    let document = decoded.document();
    if document.sections.is_empty() && document.blocks.is_empty() {
        let diagnostics = document
            .diagnostics
            .iter()
            .map(|diagnostic| {
                let location = diagnostic.source.map_or_else(String::new, |source| {
                    format!(" at {}:{}", source.line, source.column)
                });
                format!("{:?}{location}: {}", diagnostic.level, diagnostic.message)
            })
            .collect::<Vec<_>>();
        return Err(ManualLoadError::Empty {
            name: requested_name.to_owned(),
            path: source_path,
            diagnostics,
        });
    }
    // Missing source metadata must describe the selected page, not a broader
    // query such as `1` which may have resolved to an installed `1p` page.
    decoded.use_manual_section_if_missing(page.section);
    let document = if let Some(layout) = layout {
        *layout = Some(decoded);
        None
    } else {
        Some(decoded.into_document())
    };
    Ok(LoadedManual { document, address })
}
