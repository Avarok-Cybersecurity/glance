//! aria-valid-attr: every `aria-*` attribute name is one WAI-ARIA (or the accepted 1.3 draft)
//! defines (rules-aria-attrs-valid.md). Names compare exactly, so `aria-Label` set through
//! `setAttributeNS` is unknown. any: aria-valid-attr.

use alloc::vec::Vec;
use serde_json::json;

use super::{aria_attrs, has_aria_attr_and_visible, name_list};
use crate::aria::is_known_attr;
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::page::Page;
use crate::snapshot::NodeId;

/// Fails with the unknown names, in attribute order; the options list names to accept.
fn evaluate(page: &Page<'_>, n: NodeId, o: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    let allowed = name_list("aria-valid-attr", o)?;
    let unknown: Vec<&str> = aria_attrs(page, n)
        .map(|(name, _)| name)
        .filter(|name| !is_known_attr(name) && !allowed.contains(name))
        .collect();
    Ok(if unknown.is_empty() {
        CheckOutcome::bare(Tri::True)
    } else {
        CheckOutcome::with_data(Tri::False, json!(unknown))
    })
}

pub const RULE: Rule = Rule {
    id: "aria-valid-attr",
    applies: has_aria_attr_and_visible,
    checks: &[Check {
        id: "aria-valid-attr",
        evaluate,
    }],
    after: None,
};
