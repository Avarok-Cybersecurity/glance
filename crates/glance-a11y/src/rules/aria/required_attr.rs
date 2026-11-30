//! aria-required-attr: an element with a `role` attribute has the states and properties its
//! effective role requires (rules-aria-attrs-prohibited-required.md, tables-roles §2).
//! Native checkboxes and radios supply `aria-checked`; a state the element's exposed internals
//! set counts as present (integration-fixtures.md §6(a)). any: aria-required-attr (the spec says
//! all; the differential cases show it listed under any).

use alloc::vec::Vec;
use serde_json::json;

use super::has_role_attr_and_visible;
use crate::aria::is_presentational_role;
use crate::aria::{RequiredWhen, required_attrs};
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::focus::{input_type_is, is_focusable};
use crate::facts::roles::{explicit_role, role};
use crate::page::Page;
use crate::snapshot::NodeId;

/// The element supplies the attribute natively (differential cases 12, 16, 17, 28-36):
/// checkboxes and radios their check state, `h1`-`h6` their level, `input`, `select`,
/// `textarea` and `progress` their value. `meter` does not.
fn native(page: &Page<'_>, n: NodeId, attr: &str) -> bool {
    let snap = page.snapshot();
    let input_of = |types: &[&str]| {
        snap.is_html(n, "input") && types.iter().any(|t| input_type_is(page, n, t))
    };
    match attr {
        "aria-checked" => input_of(&["checkbox", "radio"]),
        "aria-level" => ["h1", "h2", "h3", "h4", "h5", "h6"]
            .iter()
            .any(|h| snap.is_html(n, h)),
        "aria-valuenow" => ["input", "select", "textarea", "progress"]
            .iter()
            .any(|t| snap.is_html(n, t)),
        _ => false,
    }
}

fn evaluate(page: &Page<'_>, n: NodeId, _: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    let snap = page.snapshot();
    // A presentational role requires nothing, even when a conflict restores the native role
    // (`<select role=none>`, cases 51-53).
    if explicit_role(page, n).is_some_and(is_presentational_role) {
        return Ok(CheckOutcome::bare(Tri::True));
    }
    let Some(r) = role(page, n)? else {
        return Ok(CheckOutcome::bare(Tri::True));
    };
    let mut missing = Vec::new();
    for req in required_attrs(r) {
        let needed = match req.when {
            RequiredWhen::Always => true,
            // Required unless the combobox is collapsed (cases 3-5, 21, 26).
            RequiredWhen::Expanded => !snap
                .aria_value(n, "aria-expanded")
                .is_some_and(|v| v.eq_ignore_ascii_case("false")),
            RequiredWhen::Focusable => is_focusable(page, n)?,
        };
        let present = snap
            .aria_value(n, req.name)
            .is_some_and(|v| !v.trim().is_empty());
        if needed && !present && !native(page, n, req.name) {
            missing.push(req.name);
        }
    }
    Ok(if missing.is_empty() {
        CheckOutcome::bare(Tri::True)
    } else {
        CheckOutcome::with_data(Tri::False, json!(missing))
    })
}

pub const RULE: Rule = Rule {
    id: "aria-required-attr",
    applies: has_role_attr_and_visible,
    checks: &[Check {
        id: "aria-required-attr",
        evaluate,
    }],
    after: None,
};
