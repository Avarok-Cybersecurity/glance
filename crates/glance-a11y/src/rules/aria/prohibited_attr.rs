//! aria-prohibited-attr: `aria-label`/`aria-labelledby` are not used where naming is
//! prohibited (rules-aria-attrs-prohibited-required.md). The deciding role is the first token
//! of the `role` attribute before conflict resolution; without a usable token the element
//! itself decides, as it does under a DPUB role (`<span role=doc-pagebreak aria-label>` fails,
//! `<section role=doc-abstract aria-label>` passes). none: aria-prohibited-attr.

use alloc::vec::Vec;
use serde_json::{Value, json};

use super::has_aria_attr_and_visible;
use crate::aria::RoleType;
use crate::aria::{explicit_role, is_presentational_role};
use crate::aria::{
    first_token_role, is_naming_prohibited, is_naming_prohibited_foreign, is_naming_prohibited_html,
};
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::at::is_hidden_for_at;
use crate::facts::ids::idrefs;
use crate::facts::name::subtree_text;
use crate::facts::roles::{get_role_type, role};
use crate::generated::snapshot_columns::{NS_HTML, NS_MATHML, NS_SVG};
use crate::page::Page;
use crate::snapshot::NodeId;

/// The `elementsAllowedAriaLabel` option.
fn allowed_elements(o: &CheckOptions) -> Result<Vec<&str>, CheckError> {
    let bad =
        || CheckError::bad_options("aria-prohibited-attr", "expected elementsAllowedAriaLabel");
    o.get("elementsAllowedAriaLabel")
        .and_then(Value::as_array)
        .ok_or_else(bad)?
        .iter()
        .map(|v| v.as_str().ok_or_else(bad))
        .collect()
}

/// The role that decides, `None` when the element itself decides.
fn deciding_role(page: &Page<'_>, n: NodeId) -> Option<&'static str> {
    let snap = page.snapshot();
    let value = snap.attr(n, "role")?;
    let r = first_token_role(value).or_else(|| explicit_role(value))?;
    (!r.starts_with("doc-")).then_some(r)
}

/// Some ancestor has a widget or composite role (`<button><span aria-label>`, cases 51-71):
/// the element then decides nothing is prohibited.
fn inside_widget(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    for a in page.snapshot().ancestors(n) {
        if matches!(
            get_role_type(page, a)?,
            Some(RoleType::Widget | RoleType::Composite)
        ) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn naming_prohibited(page: &Page<'_>, n: NodeId, o: &CheckOptions) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    let allowed = allowed_elements(o)?;
    Ok(match deciding_role(page, n) {
        Some(r) => is_naming_prohibited(r),
        None => {
            let tag = snap.tag(n);
            // `xlink:href` does not make an SVG `a` a link here (observed).
            let href = snap.attr(n, "href").is_some();
            let by_tag = match snap.namespace(n) {
                NS_HTML => is_naming_prohibited_html(tag, href),
                NS_SVG => is_naming_prohibited_foreign(true, tag, href),
                NS_MATHML => is_naming_prohibited_foreign(false, tag, href),
                _ => false,
            };
            !allowed.contains(&tag) && by_tag && !inside_widget(page, n)?
        }
    })
}

/// The role reported in data: the resolved role, `null` for none, presentation and DPUB.
fn reported_role(page: &Page<'_>, n: NodeId) -> Result<Option<&'static str>, CheckError> {
    Ok(role(page, n)?.filter(|r| !is_presentational_role(r) && !r.starts_with("doc-")))
}

fn evaluate(page: &Page<'_>, n: NodeId, o: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    if !naming_prohibited(page, n, o)? {
        return Ok(CheckOutcome::bare(Tri::False));
    }
    let snap = page.snapshot();
    let prohibited: Vec<&str> = ["aria-label", "aria-labelledby"]
        .into_iter()
        .filter(|a| snap.attr(n, a).is_some_and(|v| !v.trim().is_empty()))
        .collect();
    if prohibited.is_empty() {
        return Ok(CheckOutcome::bare(Tri::False));
    }
    let r = reported_role(page, n)?;
    let count = if prohibited.len() == 1 {
        "Singular"
    } else {
        "Plural"
    };
    let labelledby = prohibited.contains(&"aria-labelledby");
    let refs = if labelledby {
        idrefs(page, n, "aria-labelledby")
    } else {
        Vec::new()
    };
    // A label counts as visible only when every element it names is (observed: one hidden
    // target among visible ones makes it no label; case 93).
    let mut resolves = !refs.is_empty();
    for &r in &refs {
        resolves &= !is_hidden_for_at(page, r)?;
    }
    let only_unresolved = labelledby && refs.is_empty() && prohibited.len() == 1;
    let key = match r {
        _ if resolves => alloc::format!("visibleLabel{count}"),
        _ if only_unresolved => "unresolvedLabel".into(),
        None => alloc::format!("noRole{count}"),
        Some(_) => alloc::format!("hasRole{count}"),
    };
    // A `select`'s options and a `textarea`'s text are not content here (cases 78-82).
    let control = snap.is_html(n, "select") || snap.is_html(n, "textarea");
    let review = resolves || only_unresolved || (!control && !subtree_text(page, n)?.is_empty());
    let data = json!({
        "role": r,
        "nodeName": snap.tag(n).to_ascii_lowercase(),
        "messageKey": key,
        "prohibited": prohibited,
    });
    let result = if review { Tri::Undefined } else { Tri::True };
    Ok(CheckOutcome::with_data(result, data))
}

pub const RULE: Rule = Rule {
    id: "aria-prohibited-attr",
    applies: has_aria_attr_and_visible,
    checks: &[Check {
        id: "aria-prohibited-attr",
        evaluate,
    }],
    after: None,
};
