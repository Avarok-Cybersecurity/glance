//! aria-required-parent: an element whose role needs a context sits in one (rules-aria-context.md).
//! The walk climbs owners (`aria-owns`, else the flattened parent), skipping elements without a
//! role; a `role` attribute counts only as a single token (`role="list foo"` gives no context),
//! else the implicit role does.
//! Option `ownGroupRoles`: roles whose group may sit in an element of the same role.
//! any: aria-required-parent.

use alloc::vec::Vec;
use serde_json::{Value, json};

use super::has_role_attr_and_visible;
use crate::aria::required_context;
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::owns::{owner, single_role};
use crate::facts::roles::{implicit_role, role};
use crate::page::Page;
use crate::snapshot::NodeId;

/// Only a single-token role is judged (case 33: `role="listitem foo"` is inapplicable).
fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let own = page.snapshot().attr(n, "role").and_then(single_role);
    Ok(has_role_attr_and_visible(page, n)?
        && role(page, n)?.is_some_and(|r| Some(r) == own && !required_context(r).is_empty()))
}

fn own_group_roles(o: &CheckOptions) -> Result<Vec<&str>, CheckError> {
    let bad = || CheckError::bad_options("aria-required-parent", "expected ownGroupRoles");
    o.get("ownGroupRoles")
        .and_then(Value::as_array)
        .ok_or_else(bad)?
        .iter()
        .map(|v| v.as_str().ok_or_else(bad))
        .collect()
}

/// The role an ancestor shows the walk; `None` when it is skipped.
fn ancestor_role(page: &Page<'_>, a: NodeId) -> Result<Option<&'static str>, CheckError> {
    let r = match page.snapshot().attr(a, "role") {
        Some(v) => single_role(v),
        None => implicit_role(page, a)?,
    };
    Ok(r.filter(|r| !matches!(*r, "generic" | "none" | "presentation")))
}

fn evaluate(page: &Page<'_>, n: NodeId, o: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    let own_group = own_group_roles(o)?;
    let Some(me) = page.snapshot().attr(n, "role").and_then(single_role) else {
        return Ok(CheckOutcome::bare(Tri::True));
    };
    let context = required_context(me);
    let mut wanted: Vec<&str> = context.to_vec();
    let mut after_group = false;
    let mut at = owner(page, n);
    while let Some(a) = at {
        at = owner(page, a);
        let Some(r) = ancestor_role(page, a)? else {
            continue;
        };
        if after_group && r == me && own_group.contains(&me) {
            continue;
        }
        // Groups may nest (case 26); the roles after them must not be groups.
        if r == "group" && context.contains(&"group") {
            wanted.retain(|w| *w != "group");
            after_group = true;
            continue;
        }
        if wanted.contains(&r) {
            return Ok(CheckOutcome::bare(Tri::True));
        }
        break;
    }
    Ok(CheckOutcome::with_data(Tri::False, json!(wanted)))
}

pub const RULE: Rule = Rule {
    id: "aria-required-parent",
    applies,
    checks: &[Check {
        id: "aria-required-parent",
        evaluate,
    }],
    after: None,
};
