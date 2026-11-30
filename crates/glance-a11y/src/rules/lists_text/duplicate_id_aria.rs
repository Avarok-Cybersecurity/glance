//! duplicate-id-aria: ids that ARIA or `<label for>` refer to are unique (WCAG 4.1.2). Applies
//! to the first element (tree order, per DOM root) carrying a referenced id, hidden or not.
//! any: duplicate-id-aria, with the id as data: passes when the id is unique; otherwise it
//! cannot tell (the node needs review) and the other elements with the id are related nodes.

use serde_json::Value;

use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::id_refs::{is_id_referenced, same_id};
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    Ok(same_id(page, n).first() == Some(&n) && is_id_referenced(page, n))
}

fn duplicate_id(page: &Page<'_>, n: NodeId, _: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    let id = page.snapshot().attr(n, "id").unwrap_or_default();
    let others: alloc::vec::Vec<NodeId> = same_id(page, n)
        .iter()
        .copied()
        .filter(|&o| o != n)
        .collect();
    Ok(CheckOutcome {
        result: if others.is_empty() {
            Tri::True
        } else {
            Tri::Undefined
        },
        data: Value::String(id.into()),
        related: others,
    })
}

pub const RULE: Rule = Rule {
    id: "duplicate-id-aria",
    applies,
    checks: &[Check {
        id: "duplicate-id-aria",
        evaluate: duplicate_id,
    }],
    after: None,
};
