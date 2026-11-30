//! table-fake-caption (experimental): data tables use `<caption>`, not a first row of one cell
//! spanning every column (WCAG 1.3.1). Applies to data tables (facts::data_table) that
//! assistive technology can reach. all: caption-faked, which fails when the table has more
//! than one column and its first row is a single cell spanning them all, even beside a real
//! caption.

use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::at::is_hidden_for_at;
use crate::facts::data_table::is_data_table;
use crate::facts::tables::grid;
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    Ok(page.snapshot().is_html(n, "table")
        && !is_hidden_for_at(page, n)?
        && is_data_table(page, n)?)
}

fn caption_faked(page: &Page<'_>, n: NodeId, _: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    let g = grid(page, n);
    let faked = g.first().is_some_and(|row| {
        row.len() > 1
            && row
                .first()
                .copied()
                .flatten()
                .is_some_and(|c| row.iter().all(|&s| s == Some(c)))
    });
    Ok(CheckOutcome::bare(if faked {
        Tri::False
    } else {
        Tri::True
    }))
}

pub const RULE: Rule = Rule {
    id: "table-fake-caption",
    applies,
    checks: &[Check {
        id: "caption-faked",
        evaluate: caption_faked,
    }],
    after: None,
};
