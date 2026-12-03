//! Definition identity policy; coordinated by the parent discovery passes.
use super::{
    context::DefinitionContext,
    syntax::{environment_variable_body, infer_identity, is_ordinal_marker},
};
use crate::producer_identity::{allocate_content_id, short_fingerprint};
use mant_ir::inline_plain_text as plain_text;
use mant_ir::{
    Block, DefinitionItem, EntryFacts, EntryKind, EntryOwner, Inline, ListItem, NameCase, Section,
    ValueDomain,
    visit::{self, Visit},
};
use std::collections::{HashMap, HashSet};

pub(super) fn document_anchor_ids(blocks: &[Block], sections: &[Section]) -> HashSet<String> {
    struct Collector(HashSet<String>);

    impl<'ir> Visit<'ir> for Collector {
        fn visit_inline(&mut self, inline: &'ir Inline) {
            if let Inline::Anchor { id, .. } = inline
                && !super::is_internal_definition_owner_marker(id.as_str())
            {
                self.0.insert(id.to_string());
            }
            visit::walk_inline(self, inline);
        }
    }

    let mut collector = Collector(HashSet::new());
    for block in blocks {
        collector.visit_block(block);
    }
    for section in sections {
        collector.visit_section(section);
    }
    collector.0
}

pub(super) struct IdentityPlan {
    semantic: bool,
    pub(super) group_head: bool,
    pub(super) kind: EntryKind,
    pub(super) case: NameCase,
    pub(super) names: Vec<String>,
    occurrences: Vec<Vec<super::RecognizedName>>,
    excluded_forms: Vec<usize>,
    pub(super) value_domain: Option<ValueDomain>,
    pub(super) preferred: String,
    pub(super) limit: Option<super::syntax::DeclarationLimit>,
}

impl IdentityPlan {
    /// Reuse an accepted definition's identity while retaining its original
    /// paragraph as the complete Block0 form. Private markers must be removed
    /// before this captures public paths into the unchanged inline content.
    pub(super) fn original_block_facts(self, item: &DefinitionItem) -> Option<EntryFacts> {
        if !has_semantic_spelling(item, &self) {
            return None;
        }
        debug_assert_eq!(item.terms.len(), 1);
        let mut name_bindings =
            super::binding::native_name_bindings(item, &self.names, &self.occurrences);
        let mut forms = queryable_term_forms(item, &self.excluded_forms, &name_bindings);
        for part in name_bindings
            .iter_mut()
            .flat_map(|binding| &mut binding.occurrences)
            .chain(&mut forms)
            .flat_map(|form| &mut form.parts)
        {
            part.root = mant_ir::EntryInlineRoot::Block { index: 0 };
        }
        Some(EntryFacts {
            // The ordinary list allocation pass assigns the final ID.
            id: "pending-original-owner".into(),
            kind: self.kind,
            case: self.case,
            names: self.names,
            forms,
            name_bindings,
            alias_groups: Vec::new(),
            alias_of: None,
            value_domain: self.value_domain,
        })
    }
}

pub(super) fn identity_plan(
    item: &DefinitionItem,
    context: DefinitionContext,
    hint: Option<super::NativeHeadRole>,
    operands: super::evidence::HeadOperands<'_>,
) -> IdentityPlan {
    let inferred = item.entry.is_none();
    let (kind, case, names, occurrences, excluded_forms, value_domain, limit, semantic) =
        item.entry.as_ref().map_or_else(
            || {
                let inferred = infer_identity(item, context, hint, operands);
                (
                    inferred.kind,
                    inferred.case,
                    inferred.names,
                    inferred.occurrences,
                    inferred.excluded_forms,
                    None,
                    inferred.limit,
                    inferred.semantic,
                )
            },
            |identity| {
                (
                    identity.kind,
                    identity.case,
                    identity.names.clone(),
                    super::syntax::name_occurrences(item, identity.kind),
                    Vec::new(),
                    identity.value_domain.clone(),
                    None,
                    true,
                )
            },
        );
    let name = names.first().cloned().unwrap_or_else(|| {
        item.terms
            .iter()
            .enumerate()
            .find(|(index, _)| excluded_forms.binary_search(index).is_err())
            .map_or_else(|| "entry".to_owned(), |(_, term)| plain_text(term))
    });
    let preferred = format!("{}-{}", role_id_prefix(kind), role_name_slug(kind, &name));
    // Whole template declarations can lack exact names. Reuse the bounded
    // declaration grammar once in this plan; group recovery does not scan or
    // invent another set of names later.
    let head_context = if hint == Some(super::NativeHeadRole::Environment) {
        DefinitionContext::EnvironmentVariables
    } else {
        context
    };
    // A definition label can be necessary for native layout without naming a
    // user-addressable concept. In particular, `.IP [1]` and singleton
    // `1.`/`(1)` tags survive as definitions when no complete list can prove
    // that they should become an ordered list. Do not turn that preserved
    // presentation marker into an aliasless `term` entry. Explicit producer
    // facts remain authoritative: this guard only applies to inferred native
    // identities that have no recognized spelling.
    let presentation_ordinal = inferred
        && names.is_empty()
        && !item.terms.is_empty()
        && item
            .terms
            .iter()
            .all(|term| is_ordinal_marker(plain_text(term).trim()));
    let semantic =
        semantic && hint != Some(super::NativeHeadRole::Presentation) && !presentation_ordinal;
    // A declaration group carries a stronger fact than adjacency: its final
    // member's body is useful reading context for every preceding member.
    // Keep that recovery to roles whose complete declaration grammar gives us
    // a concrete subject (options, commands, variables, and configuration
    // keys). Generic terms and values remain individually addressable, but a
    // run of them is often a generated contents/taxonomy list; borrowing the
    // final item's body would silently attach unrelated prose to every term.
    // This is deliberately independent of whether a generic form happens to
    // have an extractable selector name.
    let groupable_role = !matches!(kind, EntryKind::Term | EntryKind::Value)
        || head_context != DefinitionContext::Generic;
    let group_head = limit.is_none()
        && semantic
        && groupable_role
        && (!names.is_empty()
            || !item.terms.is_empty()
                && item.terms.iter().enumerate().all(|(index, term)| {
                    operands.for_term(index).is_some_and(|ranges| {
                        super::syntax::is_inferred_head_with_operands(term, head_context, ranges)
                    })
                }));
    IdentityPlan {
        semantic,
        group_head,
        kind,
        case,
        names,
        occurrences,
        excluded_forms,
        value_domain,
        preferred,
        limit,
    }
}

pub(super) fn list_identity_base(item: &ListItem) -> Option<String> {
    let facts = item.entry.as_ref()?;
    // Aliasless original-block owners retain the definition fallback: their
    // complete authored head supplies the preferred spelling, never padding
    // or a reconstructed selector name.
    let form_name = if facts.names.is_empty() {
        facts
            .forms
            .first()
            .and_then(|form| EntryOwner::List(item).form(form))
            .map(|content| plain_text(&content))
    } else {
        None
    };
    let name = facts
        .names
        .first()
        .map(String::as_str)
        .or(form_name.as_deref())
        .unwrap_or("entry");
    Some(format!(
        "{}-{}",
        role_id_prefix(facts.kind),
        role_name_slug(facts.kind, name)
    ))
}

pub(super) fn identify_list_item(
    item: &mut ListItem,
    used: &mut HashSet<String>,
    reserved: &HashSet<String>,
    preferred_counts: &HashMap<String, usize>,
) -> Option<EntryKind> {
    let mut preferred = list_identity_base(item)?;
    let facts = item.entry.as_ref()?;
    if preferred_counts
        .get(&preferred)
        .copied()
        .unwrap_or_default()
        > 1
        || reserved.contains(&preferred)
    {
        preferred = format!(
            "{preferred}-{}",
            semantic_fingerprint(EntryOwner::List(item), facts.kind, facts.case, &facts.names)
        );
    }
    let id = unique_id(&preferred, used, reserved);
    let facts = item.entry.as_mut()?;
    facts.id = id.into();
    Some(facts.kind)
}

pub(super) fn identify_item(
    item: &mut DefinitionItem,
    plan: IdentityPlan,
    used: &mut HashSet<String>,
    reserved: &HashSet<String>,
    preferred_counts: &HashMap<String, usize>,
) -> EntryKind {
    // Native parser anchors are navigation destinations whose formatter tags
    // may contain only the first word of a term. Keep those anchors
    // addressable, but never reuse them as semantic entry IDs: doing so turns
    // `set-mark` into the misleading semantic ID `set`. Markdown producers
    // likewise provide kind/name evidence and leave allocation to this pass.
    let IdentityPlan {
        semantic,
        group_head: _,
        kind,
        case,
        names,
        occurrences,
        excluded_forms,
        value_domain,
        mut preferred,
        limit: _,
    } = plan;

    let mut anchors = Vec::new();
    for term in &item.terms {
        collect_anchor_ids(term, &mut anchors);
    }

    // Presentation marks and target-only definitions are not semantic concepts.
    // Keep their native anchors without manufacturing outline entries.
    if !semantic
        || (names.is_empty()
            && !item
                .terms
                .iter()
                .any(|term| !plain_text(term).trim().is_empty()))
    {
        item.entry = None;
        return EntryKind::Term;
    }

    if preferred_counts
        .get(&preferred)
        .copied()
        .unwrap_or_default()
        > 1
        || reserved.contains(&preferred)
    {
        preferred = format!(
            "{preferred}-{}",
            semantic_fingerprint(EntryOwner::Definition(item), kind, case, &names)
        );
    }
    let id = unique_id(&preferred, used, reserved);
    if !anchors.iter().any(|anchor| anchor == &id)
        && let Some(term) = item.terms.first_mut()
    {
        term.content.insert(0, Inline::anchor(id.clone()));
    }
    let name_bindings = super::binding::native_name_bindings(item, &names, &occurrences);
    let forms = queryable_term_forms(item, &excluded_forms, &name_bindings);
    item.entry = Some(EntryFacts {
        name_bindings,
        alias_groups: Vec::new(),
        alias_of: None,
        forms,
        id: id.into(),
        kind,
        case,
        names,
        value_domain,
    });
    kind
}

fn queryable_term_forms(
    item: &DefinitionItem,
    excluded: &[usize],
    bindings: &[mant_ir::EntryNameBinding],
) -> Vec<mant_ir::EntryForm> {
    use mant_ir::{EntryForm, EntryInlineRoot};
    if excluded.is_empty() {
        return (0..item.terms.len()).map(EntryForm::term).collect();
    }

    // The entire physical term remains available for reading. When it also
    // contains display-only or unproved text, just the actually declared
    // name spans can support direct matching in that term.
    let mut proved: Vec<_> = bindings
        .iter()
        .flat_map(|binding| &binding.occurrences)
        .filter_map(|form| {
            let start = form.parts.first()?;
            let EntryInlineRoot::Term { index } = start.root else {
                return None;
            };
            excluded.binary_search(&index).ok()?;
            let bytes = start.bytes.as_ref().map_or(0, |range| range.start);
            Some((index, &start.path, bytes, form))
        })
        .collect();
    proved.sort_by(|a, b| (a.0, a.1, a.2).cmp(&(b.0, b.1, b.2)));
    let mut proved = proved.into_iter().peekable();
    let mut forms = Vec::new();
    for index in 0..item.terms.len() {
        if excluded.binary_search(&index).is_err() {
            forms.push(EntryForm::term(index));
        } else {
            while let Some((_, _, _, form)) = proved.next_if(|part| part.0 == index) {
                forms.push(form.clone());
            }
        }
    }
    forms
}

pub(super) fn has_semantic_spelling(item: &DefinitionItem, plan: &IdentityPlan) -> bool {
    plan.semantic
        && (!plan.names.is_empty()
            || item
                .terms
                .iter()
                .any(|term| !plain_text(term).trim().is_empty()))
}

fn role_name_slug(kind: EntryKind, name: &str) -> String {
    match (kind, name) {
        (
            EntryKind::Parameter {
                parameter_kind: mant_ir::ParameterKind::Marker,
            },
            "--",
        ) => return "end-of-options".to_owned(),
        (
            EntryKind::Parameter {
                parameter_kind: mant_ir::ParameterKind::Marker,
            },
            "--%",
        ) => return "stop-parsing".to_owned(),
        (
            EntryKind::Parameter {
                parameter_kind: mant_ir::ParameterKind::Operand,
            },
            "-",
        ) => return "dash".to_owned(),
        _ => {}
    }
    if kind == EntryKind::Variable {
        match name {
            "$?" => return "question-mark".to_owned(),
            "$$" => return "dollar-dollar".to_owned(),
            "$^" => return "caret".to_owned(),
            "$_" => return "underscore".to_owned(),
            _ => {}
        }
    }
    if kind == EntryKind::EnvironmentVariable
        && let Some(body) = environment_variable_body(name)
    {
        return document_id_slug(body);
    }
    let slug = document_id_slug(name);
    if slug.is_empty() {
        "entry".to_owned()
    } else {
        slug
    }
}

const fn role_id_prefix(kind: EntryKind) -> &'static str {
    match kind {
        EntryKind::Parameter {
            parameter_kind: mant_ir::ParameterKind::Option,
        } => "option",
        EntryKind::Parameter {
            parameter_kind: mant_ir::ParameterKind::Marker,
        } => "marker",
        EntryKind::Parameter {
            parameter_kind: mant_ir::ParameterKind::Operand,
        } => "operand",
        EntryKind::Command => "command",
        EntryKind::ConfigurationKey => "configuration",
        EntryKind::EnvironmentVariable => "environment",
        EntryKind::Variable => "variable",
        EntryKind::Value => "value",
        EntryKind::Term => "term",
    }
}

fn collect_anchor_ids(nodes: &[Inline], output: &mut Vec<String>) {
    struct Collector<'a>(&'a mut Vec<String>);

    impl<'ir> Visit<'ir> for Collector<'_> {
        fn visit_inline(&mut self, inline: &'ir Inline) {
            if let Inline::Anchor { id, .. } = inline {
                self.0.push(id.to_string());
            }
            visit::walk_inline(self, inline);
        }
    }

    let mut collector = Collector(output);
    for node in nodes {
        collector.visit_inline(node);
    }
}

fn semantic_fingerprint(
    item: EntryOwner<'_>,
    kind: EntryKind,
    case: NameCase,
    names: &[String],
) -> String {
    struct VisibleFingerprint(Vec<u8>);

    impl VisibleFingerprint {
        fn field(&mut self, value: &str) {
            self.0
                .extend_from_slice(&u64::try_from(value.len()).unwrap_or(u64::MAX).to_le_bytes());
            self.0.extend_from_slice(value.as_bytes());
        }
    }

    impl<'ir> Visit<'ir> for VisibleFingerprint {
        fn visit_block(&mut self, block: &'ir Block) {
            let marker = match block {
                Block::Paragraph { .. } => "paragraph",
                Block::Preformatted { .. } => "preformatted",
                Block::List { .. } => "list",
                Block::DefinitionList { .. } => "definition-list",
                Block::Table { .. } => "table",
                Block::Equation { value, .. } => {
                    self.field("equation");
                    self.field(value);
                    return;
                }
                Block::VerticalSpace { lines, .. } => {
                    self.field("vertical-space");
                    self.field(&lines.to_string());
                    return;
                }
                Block::ThematicBreak { .. } => "thematic-break",
                Block::Unsupported { name, text, .. } => {
                    self.field("unsupported");
                    self.field(name.as_deref().unwrap_or_default());
                    self.field(text);
                    return;
                }
            };
            self.field(marker);
            visit::walk_block(self, block);
        }

        fn visit_inline(&mut self, inline: &'ir Inline) {
            match inline {
                Inline::Text { value } => {
                    self.field("text");
                    self.field(value);
                }
                Inline::Code { value } | Inline::Equation { value, .. } => {
                    self.field("code");
                    self.field(value);
                }
                Inline::Strong { .. } => self.field("strong"),
                Inline::Emphasis { .. } => self.field("emphasis"),
                Inline::ExternalLinkContinuation { .. } | Inline::Link { .. } => self.field("link"),
                Inline::LineBreak { .. } => self.field("line-break"),
                Inline::Anchor { .. } => return,
            }
            visit::walk_inline(self, inline);
        }
    }

    let mut content = VisibleFingerprint(Vec::new());
    content.field(role_id_prefix(kind));
    content.field(match case {
        NameCase::Sensitive => "sensitive",
        NameCase::Insensitive => "insensitive",
    });
    for name in names {
        content.field(name);
    }
    if let EntryOwner::Definition(item) = item {
        for term in &item.terms {
            content.field("term");
            for inline in term {
                content.visit_inline(inline);
            }
        }
    }
    for block in item.blocks() {
        content.visit_block(block);
    }
    short_fingerprint(&content.0)
}

/// Normalize a visible semantic name into a document-local identity base.
///
/// Source-specific producers use this same boundary for generated navigation
/// anchors so validation, entry discovery, and native permalink identities
/// cannot drift into separate slug dialects.
pub(crate) fn document_id_slug(value: &str) -> String {
    if value.trim_start_matches(['-', '/']) == "?" {
        return "help".to_owned();
    }
    let slug = value
        .trim_start_matches(['-', '/'])
        .chars()
        .flat_map(char::to_lowercase)
        .map(|character| {
            if character.is_alphanumeric() {
                character
            } else {
                '-'
            }
        })
        .collect::<String>()
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    if slug.is_empty() {
        "entry".to_owned()
    } else {
        slug
    }
}

fn unique_id(base: &str, used: &mut HashSet<String>, reserved: &HashSet<String>) -> String {
    allocate_content_id(base, &mut 0, |candidate| {
        !reserved.contains(candidate) && used.insert(candidate.to_owned())
    })
}

#[cfg(test)]
mod tests {
    use super::{HashSet, unique_id};
    use crate::producer_identity::MAX_CONTENT_ID_BYTES;

    #[test]
    fn long_entry_ids_are_distinct_normalized_and_bounded_after_collisions() {
        let stem = format!("term-{}", "中é".repeat(160));
        let first = format!("{stem}-first");
        let second = format!("{stem}-second");
        let mut used = HashSet::new();
        let reserved = HashSet::new();
        let original = unique_id(&first, &mut used, &reserved);
        let repeated = unique_id(&first, &mut used, &reserved);
        let different = unique_id(&second, &mut used, &reserved);
        for id in [&original, &repeated, &different] {
            assert!(id.len() <= MAX_CONTENT_ID_BYTES);
            assert!(mant_ir::is_normalized_node_id(id));
        }
        assert!(repeated.ends_with("-2"));
        assert_ne!(original, different);
        let reserved = HashSet::from([original]);
        let reserved_collision = unique_id(&first, &mut HashSet::new(), &reserved);
        assert_eq!(reserved_collision, repeated);

        let exact = format!("term-{}", "a".repeat(MAX_CONTENT_ID_BYTES - "term-".len()));
        assert_eq!(unique_id(&exact, &mut used, &reserved), exact);
        let exact_collision = unique_id(&exact, &mut used, &reserved);
        assert!(exact_collision.len() <= MAX_CONTENT_ID_BYTES);
        assert!(exact_collision.ends_with("-2"));
        assert_eq!(unique_id("term-short", &mut used, &reserved), "term-short");
        assert_eq!(
            unique_id("term-short", &mut used, &reserved),
            "term-short-2"
        );
    }
}
