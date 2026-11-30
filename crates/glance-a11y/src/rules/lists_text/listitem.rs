//! listitem: every `<li>` is inside a list (WCAG 1.3.1). Applies to `<li>` without a role
//! attribute that assistive technology can reach. any: listitem, which passes when the
//! flattened parent is a `ul`, `ol` or `menu` without an explicit role, or any element whose
//! explicit role is `list`, `none` or `presentation` (observed: `<div role=presentation>`
//! passes). A parent with another explicit role fails with `messageKey` `roleNotValid`
//! (observed for `<div role=button>` too). Without a role attribute the parent passes when its
//! implicit role is `list`: `ul`, `ol`, `menu`, or a custom element whose exposed internals
//! give it that role (integration-fixtures.md §6(a)); any other parent fails without data.

use serde_json::json;

use crate::aria::is_presentational_role;
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::at::is_hidden_for_at;
use crate::facts::roles::{explicit_role, implicit_role};
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    Ok(snap.is_html(n, "li") && snap.attr(n, "role").is_none() && !is_hidden_for_at(page, n)?)
}

fn listitem(page: &Page<'_>, n: NodeId, _: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    let snap = page.snapshot();
    let Some(p) = snap.parent(n).filter(|&p| snap.is_element(p)) else {
        return Ok(CheckOutcome::bare(Tri::False));
    };
    Ok(match explicit_role(page, p) {
        Some("list") => CheckOutcome::bare(Tri::True),
        Some(r) if is_presentational_role(r) => CheckOutcome::bare(Tri::True),
        Some(_) => CheckOutcome::with_data(Tri::False, json!({ "messageKey": "roleNotValid" })),
        None if implicit_role(page, p)? == Some("list") => CheckOutcome::bare(Tri::True),
        None => CheckOutcome::bare(Tri::False),
    })
}

pub const RULE: Rule = Rule {
    id: "listitem",
    applies,
    checks: &[Check {
        id: "listitem",
        evaluate: listitem,
    }],
    after: None,
};
