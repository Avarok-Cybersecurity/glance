//! td-headers-attr: `headers` attributes point only at header cells of the same table (WCAG
//! 1.3.1). Applies to every `<table>` whose role is not presentational and that assistive
//! technology can reach, one node per table.
//! all: td-headers-attr. Over the cells with `headers`: an id naming no cell of this table
//! fails with `messageKey` `cell-header-not-in-table`, one naming a `td` with
//! `cell-header-not-th`, one naming the cell itself with `header-refs-self`. Only the first kind in that
//! order that any cell has is reported, its cells the related nodes (observed: a missing id
//! hides a `td` target elsewhere in the table). Without problems, blank `headers` values make
//! the check unable to tell, those cells related.

use alloc::vec::Vec;

use serde_json::{Value, json};

use crate::aria::is_presentational_role;
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::at::is_hidden_for_at;
use crate::facts::ids::element_by_id;
use crate::facts::roles::role;
use crate::facts::tables::{row_cells, rows};
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    Ok(page.snapshot().is_html(n, "table")
        && !role(page, n)?.is_some_and(is_presentational_role)
        && !is_hidden_for_at(page, n)?)
}

/// The problems of one cell's `headers` list, as flags in [`ORDER`] order.
fn problems(page: &Page<'_>, cell: NodeId, cells: &[NodeId], value: &str) -> [bool; 3] {
    let snap = page.snapshot();
    let own = snap.attr(cell, "id");
    let mut found = [false; 3];
    for id in value.split_ascii_whitespace() {
        let slot = if own == Some(id) {
            2
        } else {
            match element_by_id(page, snap.root(cell), id) {
                Some(h) if cells.contains(&h) && snap.is_html(h, "th") => continue,
                Some(h) if cells.contains(&h) => 1,
                _ => 0,
            }
        };
        found[slot] = true;
    }
    found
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
        for (kind, hit) in problems(page, cell, &cells, value).into_iter().enumerate() {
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
