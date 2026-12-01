//! td-has-header (experimental): in large data tables every data cell with content has a header
//! (WCAG 1.3.1). Applies to data tables (facts::data_table) larger than 3 by 3 (at least 3
//! rows and 3 columns, and 4 of one) that assistive technology can reach. all: td-has-header, which fails when a
//! data cell with content (facts::table_cells) has no labelled header before it in its row or
//! above it in its column (observed: a header mid-table heads only the cells to its right and
//! below; `scope=row` and `role=rowheader` head only their row, `scope=col` and
//! `role=columnheader` only their column) and no `headers` attribute (whatever it points at);
//! the cells lacking one are related nodes, in document order. Data null.

use alloc::vec::Vec;

use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::at::is_hidden_for_at;
use crate::facts::data_table::is_data_table;
use crate::facts::table_cells::{has_content, has_label, header_role};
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

/// How a cell heads others: `Some("row")` for its row only, `Some("col")` for its column only,
/// `Some("")` for both; `None` when it is no header or has no label. A `th` heads by `scope`, a
/// `td` by its header role (observed: cases 30-31).
fn heading(page: &Page<'_>, c: NodeId) -> Result<Option<&'static str>, CheckError> {
    let snap = page.snapshot();
    let by = if snap.is_html(c, "th") {
        match snap.attr(c, "scope") {
            Some("row") => "row",
            Some("col") => "col",
            _ => "",
        }
    } else {
        match header_role(page, c)? {
            Some("rowheader") => "row",
            Some(_) => "col",
            None => return Ok(None),
        }
    };
    Ok(has_label(page, c)?.then_some(by))
}

fn td_has_header(page: &Page<'_>, n: NodeId, _: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    let snap = page.snapshot();
    let g = grid(page, n);
    let cells: Vec<NodeId> = rows(page, n)
        .into_iter()
        .flat_map(|r| row_cells(page, r))
        .collect();
    let mut heads: Vec<(NodeId, &str)> = Vec::new();
    for &c in &cells {
        if let Some(by) = heading(page, c)? {
            heads.push((c, by));
        }
    }
    let heads_as = |c: Option<NodeId>, not: &str| {
        c.is_some_and(|c| heads.iter().any(|&(h, by)| h == c && by != not))
    };
    let mut lacking = Vec::new();
    for &cell in &cells {
        if !snap.is_html(cell, "td")
            || header_role(page, cell)?.is_some()
            || snap.attr(cell, "headers").is_some()
            || !has_content(page, cell)?
        {
            continue;
        }
        let headed = g.iter().enumerate().any(|(r, line)| {
            line.iter().enumerate().any(|(c, &slot)| {
                slot == Some(cell)
                    && (line[..c].iter().any(|&s| heads_as(s, "col"))
                        || g[..r].iter().any(|l| heads_as(l[c], "row")))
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
