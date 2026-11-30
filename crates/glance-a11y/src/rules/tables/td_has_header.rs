//! td-has-header (experimental): in large data tables every data cell with content has a header
//! (WCAG 1.3.1). Applies to data tables (facts::data_table) larger than 3 by 3 (at least 3
//! rows and 3 columns, and 4 of one) that assistive technology can reach. all: td-has-header, which fails when a
//! non-empty `td` has no `th` before it in its row or above it in its column (observed: a `th`
//! mid-table heads only the cells to its right and below; `scope=row` heads only its
//! row, `scope=col` only its column) and no `headers` attribute (whatever
//! it points at); the cells lacking one are related nodes, in document order. Data null.

use alloc::vec::Vec;

use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::at::is_hidden_for_at;
use crate::facts::data_table::is_data_table;
use crate::facts::name::subtree_text;
use crate::facts::tables::{grid, row_cells, rows};
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    if !page.snapshot().is_html(n, "table") || is_hidden_for_at(page, n)? {
        return Ok(false);
    }
    let g = grid(page, n);
    let (rows, cols) = (g.len(), g.first().map_or(0, Vec::len));
    Ok(rows >= 3 && cols >= 3 && (rows >= 4 || cols >= 4) && is_data_table(page, n)?)
}

fn td_has_header(page: &Page<'_>, n: NodeId, _: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    let snap = page.snapshot();
    let g = grid(page, n);
    let scope = |c: Option<NodeId>, s: &str| {
        c.is_some_and(|c| snap.is_html(c, "th") && snap.attr(c, "scope") != Some(s))
    };
    let mut lacking = Vec::new();
    for cell in rows(page, n).into_iter().flat_map(|r| row_cells(page, r)) {
        if !snap.is_html(cell, "td")
            || snap.attr(cell, "headers").is_some()
            || subtree_text(page, cell)?.is_empty()
        {
            continue;
        }
        let headed = g.iter().enumerate().any(|(r, line)| {
            line.iter().enumerate().any(|(c, &slot)| {
                slot == Some(cell)
                    && (line[..c].iter().any(|&s| scope(s, "col"))
                        || g[..r].iter().any(|l| scope(l[c], "row")))
            })
        });
        if !headed {
            lacking.push(cell);
        }
    }
    Ok(CheckOutcome {
        result: if lacking.is_empty() {
            Tri::True
        } else {
            Tri::False
        },
        data: serde_json::Value::Null,
        related: lacking,
    })
}

pub const RULE: Rule = Rule {
    id: "td-has-header",
    applies,
    checks: &[Check {
        id: "td-has-header",
        evaluate: td_has_header,
    }],
    after: None,
};
