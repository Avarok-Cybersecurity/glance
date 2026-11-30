//! aria-required-children: an element whose role needs owned elements owns at least one of
//! the allowed roles and none outside them (rules-aria-context.md). Option `reviewEmpty`: roles
//! whose empty containers are reviewed rather than failed. any: aria-required-children.

use alloc::string::String;
use alloc::vec::Vec;
use serde_json::{Value, json};

use super::has_role_attr_and_visible;
use crate::aria::{is_global_attr, required_context, required_owned};
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::name::subtree_text;
use crate::facts::owns::{is_presentational_first, owned_elements, owned_role, single_role};
use crate::facts::roles::role;
use crate::page::Page;
use crate::snapshot::NodeId;

/// Only a single-token role is judged (case 47: `role="list foo"` is inapplicable).
fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let own = page.snapshot().attr(n, "role").and_then(single_role);
    Ok(has_role_attr_and_visible(page, n)?
        && role(page, n)?.is_some_and(|r| Some(r) == own && !required_owned(r).is_empty()))
}

fn review_empty(o: &CheckOptions) -> Result<Vec<&str>, CheckError> {
    let bad = || CheckError::bad_options("aria-required-children", "expected reviewEmpty");
    o.get("reviewEmpty")
        .and_then(Value::as_array)
        .ok_or_else(bad)?
        .iter()
        .map(|v| v.as_str().ok_or_else(bad))
        .collect()
}

/// Why an element without a role was owned: its first global ARIA attribute, else
/// `tabindex` (cases 5, 38, 46).
fn owning_attr<'a>(page: &Page<'a>, n: NodeId) -> &'a str {
    let snap = page.snapshot();
    snap.attrs(n)
        .map(|(name, _)| name)
        .find(|name| is_global_attr(name))
        .unwrap_or("tabindex")
}

/// An unallowed owned element as data names it. `Presentational` ones are named by attribute
/// alone when every unallowed element is one, and with their role otherwise (cases 34, 39-46).
enum Unallowed {
    Named(String),
    Presentational { role: String, attr: String },
}

fn unallowed(page: &Page<'_>, n: NodeId, r: Option<&str>) -> Unallowed {
    let snap = page.snapshot();
    let attr = |p: &Page<'_>| String::from(owning_attr(p, n));
    match (r, snap.attr(n, "role")) {
        (Some(_), Some(v)) => Unallowed::Named(alloc::format!("[role={}]", v.trim())),
        (Some(_), None) => Unallowed::Named(String::from(snap.tag(n))),
        (None, Some(v)) if is_presentational_first(v) => Unallowed::Presentational {
            role: String::from(v.trim()),
            attr: attr(page),
        },
        (None, _) => Unallowed::Named(alloc::format!("{}[{}]", snap.tag(n), owning_attr(page, n))),
    }
}

fn unallowed_data(list: &[Unallowed]) -> Value {
    let all_presentational = list
        .iter()
        .all(|u| matches!(u, Unallowed::Presentational { .. }));
    let mut names: Vec<String> = Vec::new();
    for u in list {
        let name = match u {
            Unallowed::Named(s) => s.clone(),
            Unallowed::Presentational { attr, .. } if all_presentational => {
                alloc::format!("[{attr}]")
            }
            Unallowed::Presentational { role, attr } => alloc::format!("[role={role}][{attr}]"),
        };
        // Each descriptor once, in first-seen order; `related` keeps every element.
        if !names.contains(&name) {
            names.push(name);
        }
    }
    let key = if all_presentational {
        "unallowedPresentational"
    } else {
        "unallowed"
    };
    json!({"messageKey": key, "values": names.join(", ")})
}

/// The owned elements, a `group` the role allows standing for what it owns in turn.
fn owned(
    page: &Page<'_>,
    n: NodeId,
    allowed: &[&str],
    out: &mut Vec<(NodeId, Option<&'static str>)>,
) -> Result<(), CheckError> {
    for e in owned_elements(page, n)? {
        let r = owned_role(page, e)?;
        if r == Some("group") && allowed.contains(&"group") {
            owned(page, e, allowed, out)?;
        } else {
            out.push((e, r));
        }
    }
    Ok(())
}

fn evaluate(page: &Page<'_>, n: NodeId, o: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    let snap = page.snapshot();
    let review = review_empty(o)?;
    if snap.attr(n, "aria-busy") == Some("true") {
        return Ok(CheckOutcome::with_data(
            Tri::True,
            json!({"messageKey": "aria-busy"}),
        ));
    }
    let Some(r) = role(page, n)? else {
        return Ok(CheckOutcome::bare(Tri::True));
    };
    let allowed = required_owned(r);
    let mut found = Vec::new();
    owned(page, n, allowed, &mut found)?;
    let (mut ok, mut bad, mut related) = (false, Vec::new(), Vec::new());
    for (e, er) in found.iter().copied() {
        match er {
            Some(x) if allowed.contains(&x) => ok = true,
            // A role that needs this container as its context is not unallowed, though it does
            // not satisfy it either (a table's caption: aria-required-parent/23).
            Some(x) if required_context(x).contains(&r) => {}
            // DPUB roles are neither allowed nor unallowed (cases 48-50).
            Some(x) if x.starts_with("doc-") => {}
            _ => {
                bad.push(unallowed(page, e, er));
                related.push(e);
            }
        }
    }
    if !bad.is_empty() {
        let mut out = CheckOutcome::with_data(Tri::False, unallowed_data(&bad));
        out.related = related;
        return Ok(out);
    }
    if ok {
        return Ok(CheckOutcome::bare(Tri::True));
    }
    let empty = found.is_empty() && subtree_text(page, n)?.trim().is_empty();
    let result = if review.contains(&r) && empty {
        Tri::Undefined
    } else {
        Tri::False
    };
    Ok(CheckOutcome::with_data(result, json!(allowed)))
}

pub const RULE: Rule = Rule {
    id: "aria-required-children",
    applies,
    checks: &[Check {
        id: "aria-required-children",
        evaluate,
    }],
    after: None,
};
