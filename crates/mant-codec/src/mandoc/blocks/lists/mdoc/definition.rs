//! Lower definition-list heads and bodies without changing their execution scopes.

use super::super::LoweredDefinitionItem;
use super::{
    Block, DefinitionFlow, DefinitionHeadFlow, DefinitionItem, DefinitionListStyle, ListItem,
    ListKind, LoweringContext, MdocListItem, Node, NodeKind, RunInHeadStyle, definition_item,
    first_part_children, layout, ordinal_sequence, source_span, targets,
};

pub(super) fn lower_mdoc_definition_list(
    node: &Node,
    items: Vec<MdocListItem<'_>>,
    context: &LoweringContext<'_>,
    indent_columns: crate::mandoc::layout::SourceIndent,
    list_indent: crate::mandoc::layout::SourceIndent,
    paragraph_distance: &mut u16,
    formatter: &mut crate::mandoc::formatter::FormatterState,
) -> Block {
    let geometry = mdoc_definition_geometry(node, context);
    let mut all_ordinal_labels_replaceable = true;
    let mut previous_item_has_empty_body = false;
    let lowered_items = items
        .into_iter()
        .map(|item| {
            let mut lowered = lower_mdoc_definition_item(
                &item,
                context,
                list_indent,
                paragraph_distance,
                geometry,
                node,
                formatter,
            );
            // print_bvspace() looks at the immediately preceding AST node,
            // and suppresses only the next diag item's extra vertical row.
            if !node.compact
                && node.definition_list_style == Some(DefinitionListStyle::Diagnostic)
                && item.leading_controls.is_empty()
                && previous_item_has_empty_body
            {
                lowered.item.layout.spacing_before_lines = Some(0);
            }
            previous_item_has_empty_body =
                first_part_children(item.node, NodeKind::Body).is_empty();
            all_ordinal_labels_replaceable &= lowered.ordinal_label_can_be_replaced;
            lowered.item
        })
        .collect::<Vec<_>>();
    if node.definition_list_style == Some(DefinitionListStyle::Tag)
        && all_ordinal_labels_replaceable
        && let Some(first) = ordinal_sequence(&lowered_items)
    {
        let kind = ListKind::Ordered {
            start: Some(first.value()),
        };
        return Block::List {
            kind,
            compact: node.compact,
            items: lowered_items
                .into_iter()
                .enumerate()
                .map(|(index, item)| {
                    let ordinal = kind.ordinal(index).unwrap_or(u64::MAX);
                    let marker_width = mant_ir::geometry::coordinate(
                        mant_ir::geometry::text_width(&format!("{ordinal}. ")),
                    );
                    mdoc_list_item_from_definition(item, marker_width, source_span(node))
                })
                .collect(),
            layout: layout(indent_columns),
            source: source_span(node),
        };
    }
    Block::DefinitionList {
        declaration_groups: Vec::new(),
        items: lowered_items,
        compact: node.compact,
        layout: layout(indent_columns),
        source: source_span(node),
    }
}

fn mdoc_definition_geometry(
    node: &Node,
    context: &LoweringContext<'_>,
) -> crate::mandoc::layout::DefinitionGeometry {
    use crate::mandoc::layout::{DefinitionGeometry, Distance, TermPlacement};
    let width = node.width.as_deref().map_or(Distance::cells(8), |width| {
        context
            .measured_mdoc_distance(node, width, Distance::cells(6))
            .add(Distance::cells(2))
            .0
    });
    let head_field_columns = u16::try_from(width.position_columns().max(0)).unwrap_or(u16::MAX);
    match node.definition_list_style {
        Some(DefinitionListStyle::Hang) => DefinitionGeometry {
            body: width,
            placement: TermPlacement::RunIn,
            gap: 1,
            native_head_field_units: Some(width.nonnegative_basic_units()),
            head_field_columns,
            relation_override: None,
        },
        Some(DefinitionListStyle::Inset) => DefinitionGeometry {
            body: Distance::default(),
            placement: TermPlacement::RunIn,
            gap: 1,
            native_head_field_units: None,
            head_field_columns: 0,
            relation_override: None,
        },
        Some(DefinitionListStyle::Diagnostic) => DefinitionGeometry {
            body: Distance::default(),
            placement: TermPlacement::RunIn,
            gap: 2,
            native_head_field_units: None,
            head_field_columns: 0,
            relation_override: None,
        },
        Some(DefinitionListStyle::Overhang) => DefinitionGeometry {
            body: Distance::default(),
            placement: TermPlacement::Stacked,
            gap: 0,
            native_head_field_units: None,
            head_field_columns: 0,
            relation_override: None,
        },
        _ => DefinitionGeometry {
            body: width,
            placement: TermPlacement::Fit,
            gap: 2,
            native_head_field_units: Some(width.nonnegative_basic_units()),
            head_field_columns,
            relation_override: None,
        },
    }
}

fn lower_mdoc_definition_item(
    item: &MdocListItem<'_>,
    context: &LoweringContext<'_>,
    list_indent: crate::mandoc::layout::SourceIndent,
    paragraph_distance: &mut u16,
    geometry: crate::mandoc::layout::DefinitionGeometry,
    list: &Node,
    formatter: &mut crate::mandoc::formatter::FormatterState,
) -> LoweredDefinitionItem {
    context.lower_inline_with_spacing(
        item.leading_controls,
        formatter.spacing_enabled(),
        formatter,
    );
    let style = list.definition_list_style;
    let shares_pending_term_row = style != Some(DefinitionListStyle::Overhang);
    let head = first_part_children(item.node, NodeKind::Head);
    let mut lowered = definition_item(
        item.node,
        context,
        list_indent,
        paragraph_distance,
        geometry,
        DefinitionFlow {
            spacing_enabled: formatter.spacing_enabled(),
            paragraph_predecessor: true,
            shares_pending_term_row,
            head: match style {
                Some(DefinitionListStyle::Inset) => DefinitionHeadFlow::RunIn {
                    cells: u8::from(!head.is_empty()),
                    style: RunInHeadStyle::Plain,
                    compact: list.compact,
                    // mdoc_term.c:795-797: inset sets no pad/break flags.
                    flags: crate::mandoc::inline::FieldFlags::inset(),
                },
                Some(DefinitionListStyle::Diagnostic) => DefinitionHeadFlow::RunIn {
                    cells: 2,
                    style: RunInHeadStyle::Strong,
                    compact: false,
                    // mdoc_term.c:827-831: NOBREAK|BRIND, no HANG.
                    flags: crate::mandoc::inline::FieldFlags::diag(),
                },
                Some(DefinitionListStyle::Tag) => DefinitionHeadFlow::Detached {
                    author_break_effect: crate::mandoc::inline::AuthorBreakEffect::Field {
                        gap_cells: 2,
                        body_width_columns: geometry.body_columns(),
                        field_width_columns: geometry.head_field_columns,
                        // mdoc_term.c:805-814: NOBREAK|BRTRSP|BRIND, plus
                        // HANG exactly when the item has no BODY.
                        flags: crate::mandoc::inline::FieldFlags::tag(
                            first_part_children(item.node, NodeKind::Body).is_empty(),
                        ),
                    },
                },
                Some(DefinitionListStyle::Hang) => DefinitionHeadFlow::Detached {
                    author_break_effect: crate::mandoc::inline::AuthorBreakEffect::Field {
                        gap_cells: 1,
                        body_width_columns: geometry.body_columns(),
                        field_width_columns: geometry.head_field_columns,
                        // mdoc_term.c:800-804: NOBREAK|BRIND|HANG.
                        flags: crate::mandoc::inline::FieldFlags::hang(),
                    },
                },
                _ => DefinitionHeadFlow::Detached {
                    author_break_effect: crate::mandoc::inline::AuthorBreakEffect::Line,
                },
            },
        },
        formatter,
    );
    let published_head = item
        .node
        .children
        .iter()
        .find(|part| part.kind == NodeKind::Head);
    for target in item
        .targets()
        .into_iter()
        .rev()
        .filter(|target| published_head.is_none_or(|head| target.node_id != head.id))
    {
        targets::attach_definition_target(&mut lowered.item, target);
    }
    lowered
}

/// Drop source-visible ordinal terms after a complete mdoc tag list has proved
/// ordered-list semantics, while retaining any navigation targets attached to
/// those terms at the same item position.
fn mdoc_list_item_from_definition(
    item: DefinitionItem,
    marker_width: i32,
    source: Option<mant_ir::SourceSpan>,
) -> ListItem {
    let DefinitionItem {
        source: item_source,
        terms,
        mut description,
        layout: definition_layout,
        ..
    } = item;
    mant_ir::geometry::rebase_roots(
        &mut description,
        definition_layout.body_indent_columns,
        marker_width,
    );
    let mut anchors = Vec::new();
    for term in terms {
        targets::move_inline_anchors(term.content, &mut anchors);
    }
    let owner_source = targets::inline_anchor_owner_source(&anchors).or(source);
    targets::prepend_anchors(
        &mut description,
        anchors,
        mant_ir::LayoutHint::default(),
        owner_source,
    );
    ListItem {
        layout: mant_ir::ListItemLayout::default(),
        source: item_source,
        entry: None,
        blocks: description,
    }
}
