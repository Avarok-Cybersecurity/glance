//! th-has-data-cells: every header cell of a data table describes something (WCAG 1.3.1).
//! Applies to HTML data tables (facts::data_table) that assistive technology can reach. all:
//! th-has-data-cells. Headers are `th` cells and cells whose role is columnheader or rowheader
//! (facts::table_cells; such a `td` acts as `scope=col` or `scope=row`). A header whose
//! `textContent` is not blank (hidden text included, labels and images not) describes something when another cell (empty ones and
//! headers included) whose `headers` name no element lies after it in its row (unless
//! `scope=col`) or below it in its column (unless `scope=row`), or when a cell names it in
//! `headers` (observed: a cell whose `headers` resolve elsewhere is not described by
//! position; one whose `headers` resolve to nothing is).
//! Otherwise the check cannot tell (the table needs review, never fails), and the headers that
//! describe nothing are related nodes. Data null.

use alloc::vec::Vec;

use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::at::is_hidden_for_at;
use crate::facts::data_table::is_data_table;
use crate::facts::ids::element_by_id;
use crate::facts::table_cells::{has_text, header_role};
use crate::facts::tables::{grid, row_cells, rows};
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    Ok(page.snapshot().is_html(n, "table")
        && !is_hidden_for_at(page, n)?
        && is_data_table(page, n)?)
}

/// Whether `th` heads a cell of the grid: one after it in its row (unless `scope=col`) or below
/// it in its column (unless `scope=row`), whose own `headers` name no element.
fn describes(page: &Page<'_>, g: &[Vec<Option<NodeId>>], th: NodeId, scope: Option<&str>) -> bool {
    let snap = page.snapshot();
    let free = |s: &Option<NodeId>| {
        s.is_some_and(|o| {
            o != th
                && !snap.attr(o, "headers").is_some_and(|h| {
                    h.split_ascii_whitespace()
                        .any(|id| element_by_id(page, snap.root(o), id).is_some())
                })
        })
    };
    g.iter().enumerate().any(|(r, line)| {
        line.iter().enumerate().any(|(c, &slot)| {
            slot == Some(th)
                && ((scope != Some("col") && line[c..].iter().any(free))
                    || (scope != Some("row") && g[r + 1..].iter().any(|l| free(&l[c]))))
        })
    })
}

fn th_has_data_cells(
    page: &Page<'_>,
    n: NodeId,
    _: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    let snap = page.snapshot();
    let g = grid(page, n);
    let cells: Vec<NodeId> = rows(page, n)
        .into_iter()
        .flat_map(|r| row_cells(page, r))
        .collect();
    let named = |th: NodeId| {
        snap.attr(th, "id").is_some_and(|id| {
            cells.iter().any(|&c| {
                snap.attr(c, "headers")
                    .is_some_and(|h| h.split_ascii_whitespace().any(|t| t == id))
            })
        })
    };
    let mut idle = Vec::new();
    for &th in &cells {
        let scope = if snap.is_html(th, "th") {
            snap.attr(th, "scope")
        } else {
            match header_role(page, th)? {
                Some("rowheader") => Some("row"),
                Some(_) => Some("col"),
                None => continue,
            }
        };
        if has_text(page, th) && !describes(page, &g, th, scope) && !named(th) {
            idle.push(th);
        }
    }
    Ok(CheckOutcome {
        result: if idle.is_empty() {
            Tri::True
        } else {
            Tri::Undefined
        },
        data: serde_json::Value::Null,
        related: idle,
    })
}

pub const RULE: Rule = Rule {
    id: "th-has-data-cells",
    applies,
    checks: &[Check {
        id: "th-has-data-cells",
        evaluate: th_has_data_cells,
    }],
    after: None,
};
