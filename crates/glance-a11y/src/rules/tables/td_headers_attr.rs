//! td-headers-attr: `headers` attributes point only at header cells of the same table (WCAG
//! 1.3.1). Applies to every `<table>` whose role is table, grid or treegrid and that assistive
//! technology can reach, one node per table.
//! all: td-headers-attr. Over the cells with `headers`: an id naming no cell of this table
//! (ids are looked up among this table's cells only, the last cell with the id winning: case 22)
//! fails with `messageKey` `cell-header-not-in-table` (the list is split on spaces only, so a
//! tab joins two ids into one), one naming a cell that is not a header with
//! `cell-header-not-th`, one naming the cell itself with `header-refs-self`. Only the first kind in that
//! order that any cell has is reported, its cells the related nodes (observed: a missing id
//! hides a `td` target elsewhere in the table). Without problems, blank `headers` values make
//! the check unable to tell, those cells related.

use alloc::vec::Vec;

use serde_json::{Value, json};

use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::at::is_hidden_for_at;
use crate::facts::roles::role;
use crate::facts::table_cells::header_role;
use crate::facts::tables::{row_cells, rows};
use crate::page::Page;
use crate::snapshot::NodeId;

/// Tables whose role is table, grid or treegrid (observed: `role=heading` and `role=region` are
/// inapplicable, an unknown role falls back to the implicit `table`).
fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    Ok(page.snapshot().is_html(n, "table")
        && role(page, n)?.is_some_and(|r| matches!(r, "table" | "grid" | "treegrid"))
        && !is_hidden_for_at(page, n)?)
}

/// A header cell is one whose role is columnheader or rowheader, whatever its tag, the role
/// taken from the whole `role` value (observed: `<td role=columnheader>` is a header, `<th
/// role=cell>` is not, `<th role="foo cell">` is and `<td role="foo rowheader">` is not).
fn is_header(page: &Page<'_>, h: NodeId) -> Result<bool, CheckError> {
    Ok(header_role(page, h)?.is_some())
}

/// The problems of one cell's `headers` list, as flags in [`ORDER`] order.
fn problems(
    page: &Page<'_>,
    cell: NodeId,
    cells: &[NodeId],
    value: &str,
) -> Result<[bool; 3], CheckError> {
    let snap = page.snapshot();
    let own = snap.attr(cell, "id");
    let mut found = [false; 3];
    for id in value.split(' ').filter(|id| !id.is_empty()) {
        let slot = if own == Some(id) {
            2
        } else {
            match cells
                .iter()
                .rev()
                .find(|&&c| snap.attr(c, "id") == Some(id))
            {
                Some(&h) if is_header(page, h)? => continue,
                Some(_) => 1,
                None => 0,
            }
        };
        found[slot] = true;
    }
    Ok(found)
}

/// Problem kinds by priority: the first kind any cell has is reported, with its cells.
const ORDER: [&str; 3] = [
    "cell-header-not-in-table",
    "cell-header-not-th",
    "header-refs-self",
];

fn td_headers_attr(
    page: &Page<'_>,
    n: NodeId,
    _: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    let snap = page.snapshot();
    let cells: Vec<NodeId> = rows(page, n)
        .into_iter()
        .flat_map(|r| row_cells(page, r))
        .collect();
    let mut by_kind: [Vec<NodeId>; 3] = Default::default();
    let mut blank = Vec::new();
    for &cell in &cells {
        let Some(value) = snap.attr(cell, "headers") else {
            continue;
        };
        if value.trim().is_empty() {
            blank.push(cell);
            continue;
        }
        for (kind, hit) in problems(page, cell, &cells, value)?.into_iter().enumerate() {
            if hit {
                by_kind[kind].push(cell);
            }
        }
    }
    if let Some(kind) = by_kind.iter().position(|c| !c.is_empty()) {
        return Ok(CheckOutcome {
            result: Tri::False,
            data: json!({ "messageKey": ORDER[kind] }),
            related: core::mem::take(&mut by_kind[kind]),
        });
    }
    Ok(if blank.is_empty() {
        CheckOutcome::bare(Tri::True)
    } else {
        CheckOutcome {
            result: Tri::Undefined,
            data: Value::Null,
            related: blank,
        }
    })
}

pub const RULE: Rule = Rule {
    id: "td-headers-attr",
    applies,
    checks: &[Check {
        id: "td-headers-attr",
        evaluate: td_headers_attr,
    }],
    after: None,
};
