//! Project emitted TAB advances when the plain input unit retires.

use std::collections::BTreeMap;

use super::super::{
    Inline, InlineExecutionState, NativeWordAnchor,
    field_buffer::{FieldBuffer, FillPass},
    output::{
        native_passes::{OwnerAcceptance, accepted_owners_with_tabs},
        tab_projection::{self, TabExpansion},
    },
};
use super::PLAIN_FIELD_TARGETS;

pub(super) struct PlainTabs {
    printed: Vec<(usize, usize)>,
    retained: Option<Vec<TabExpansion>>,
}

impl PlainTabs {
    pub(super) fn capture(
        execution: &InlineExecutionState,
        buffer: &FieldBuffer,
        passes: &[FillPass],
        (occupied, minbl): (bool, usize),
    ) -> Self {
        let mut presentation = execution.row_presentation;
        let mut row = (occupied, minbl);
        let (offset, viscol) = execution.definition.as_ref().map_or_else(
            || (0, execution.detached_device_row.map_or(0, |row| row.viscol)),
            |state| (state.field_offset_units, state.hang_row.viscol),
        );
        let printed = buffer.printed_pass_tabs(passes, PLAIN_FIELD_TARGETS, || {
            let (occupied, minbl) = std::mem::take(&mut row);
            // term_field() combines initial vbl with its first deferred
            // run. Include its share of ascii_advance() rounding/capping.
            let padding = if occupied {
                presentation
                    .field_placement_signed(
                        i64::try_from(offset).unwrap_or(i64::MAX),
                        viscol,
                        minbl,
                        true,
                    )
                    .projection_padding
            } else {
                let origin = i64::from(presentation.parent)
                    .saturating_add(presentation.source_offset_units(offset));
                usize::try_from(origin.max(0))
                    .unwrap_or(usize::MAX)
                    .max(minbl.saturating_mul(24))
            };
            presentation.endline_at(offset);
            padding
        });
        Self {
            printed,
            retained: None,
        }
    }

    pub(super) fn retain(
        &mut self,
        buffer: &FieldBuffer,
        anchors: &[NativeWordAnchor],
        passes: &[FillPass],
        preserve_literal_whitespace: bool,
    ) -> BTreeMap<String, OwnerAcceptance> {
        let (owners, mut tabs) = accepted_owners_with_tabs(
            buffer,
            anchors,
            passes,
            preserve_literal_whitespace,
            &self.printed,
        );
        rebase_retained_tabs(&mut tabs, &owners);
        self.retained = Some(tabs);
        owners
    }

    pub(super) fn apply(
        self,
        nodes: &mut [Inline],
        buffer: &FieldBuffer,
        anchors: &[NativeWordAnchor],
        passes: &[FillPass],
        output_start: usize,
    ) {
        if self.printed.is_empty() {
            return;
        }
        let tabs = self.retained.unwrap_or_else(|| {
            accepted_owners_with_tabs(buffer, anchors, passes, true, &self.printed).1
        });
        tab_projection::apply_from(nodes, output_start, &tabs);
    }
}

fn rebase_retained_tabs(tabs: &mut Vec<TabExpansion>, owners: &BTreeMap<String, OwnerAcceptance>) {
    let mut cursors = BTreeMap::<String, (usize, usize)>::new();
    tabs.retain_mut(|tab| {
        let omitted = &owners[&tab.owner].omitted_scalars;
        if omitted.is_empty() {
            return true;
        }
        let (next, removed) = cursors.entry(tab.owner.clone()).or_default();
        while let Some(omit) = omitted
            .get(*next)
            .filter(|omit| omit.range.end <= tab.scalar)
        {
            *removed += omit.range.len();
            *next += 1;
        }
        if omitted
            .get(*next)
            .is_some_and(|omit| omit.range.contains(&tab.scalar))
        {
            return false;
        }
        tab.scalar = tab.scalar.saturating_sub(*removed);
        true
    });
}
