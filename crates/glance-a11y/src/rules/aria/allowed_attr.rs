//! aria-allowed-attr: every known ARIA attribute is global or supported by the element's
//! effective role, the element may carry ARIA attributes at all, and no deprecated attribute
//! is used (rules-aria-attrs-allowed.md, tables-roles §1, tables-elements §2).
//! all: aria-allowed-attr, aria-allowed-attr-elm, aria-no-deprecated-attr;
//! none: aria-unsupported-attr.

use alloc::string::String;
use alloc::vec::Vec;
use serde_json::{Value, json};

use super::{aria_attrs, attr_pair, has_aria_attr_and_visible, plural_key};
use crate::aria::{
    CaseVerdict, case_verdict, element_allows_aria_attr, is_attr_allowed_on_role,
    is_custom_element_name, is_deprecated_attr, is_known_attr,
};
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::roles::{implicit_role, role};
use crate::page::Page;
use crate::snapshot::NodeId;

/// Extra attributes the options allow on the role: `{"<role>": ["aria-…", …]}`, or `null`.
fn extra_allowed<'o>(o: &'o CheckOptions, role: Option<&str>) -> Result<Vec<&'o str>, CheckError> {
    let names = match o {
        Value::Null => None,
        Value::Object(m) => role.and_then(|r| m.get(r)).and_then(Value::as_array),
        _ => {
            return Err(CheckError::bad_options(
                "aria-allowed-attr",
                "expected an object",
            ));
        }
    };
    Ok(names.map_or_else(Vec::new, |a| a.iter().filter_map(Value::as_str).collect()))
}

/// DPUB roles add no attributes of their own, but keep those of the element's native role
/// (`<a href role=doc-backlink aria-expanded>` and `<h2 role=doc-subtitle aria-level>` pass,
/// `<div role=doc-backlink aria-expanded>` fails; differential cases 22, 30, 33, 36, 37).
fn native_role(
    page: &Page<'_>,
    n: NodeId,
    r: Option<&str>,
) -> Result<Option<&'static str>, CheckError> {
    Ok(match r {
        Some(r) if r.starts_with("doc-") => implicit_role(page, n)?,
        _ => None,
    })
}

/// A custom element (defined or not) with no `role` attribute: without a role from its
/// internals, its non-global attributes need review (rules-aria-attrs-allowed.md).
fn is_roleless_custom_element(page: &Page<'_>, n: NodeId) -> bool {
    let snap = page.snapshot();
    snap.attr(n, "role").is_none() && is_custom_element_name(snap.tag(n))
}

fn allowed(page: &Page<'_>, n: NodeId, o: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    let r = role(page, n)?;
    let extra = extra_allowed(o, r)?;
    let native = native_role(page, n, r)?;
    let permitted = |name: &str| {
        is_attr_allowed_on_role(r, name)
            || native.is_some_and(|nr| is_attr_allowed_on_role(Some(nr), name))
            || extra.contains(&name)
    };
    let bad: Vec<String> = aria_attrs(page, n)
        .filter(|(name, _)| is_known_attr(name) && !permitted(name))
        .map(|(name, value)| attr_pair(name, value))
        .collect();
    if !bad.is_empty() && r.is_none() && is_roleless_custom_element(page, n) {
        return Ok(CheckOutcome::with_data(
            Tri::Undefined,
            json!({ "values": bad }),
        ));
    }
    if !bad.is_empty() {
        let data = json!({ "messageKey": plural_key(bad.len()), "values": bad });
        return Ok(CheckOutcome::with_data(Tri::False, data));
    }
    case_sensitivity(page, n)
}

/// Upper-case token values: fail when a case-sensitive browser would misread one, review when
/// it would only happen to read them right.
fn case_sensitivity(page: &Page<'_>, n: NodeId) -> Result<CheckOutcome, CheckError> {
    let of = |want: CaseVerdict| -> Vec<String> {
        aria_attrs(page, n)
            .filter(|(name, value)| case_verdict(name, value) == want)
            .map(|(name, value)| attr_pair(name, value))
            .collect()
    };
    let (result, values) = match (of(CaseVerdict::Misread), of(CaseVerdict::SameByFallback)) {
        (misread, _) if !misread.is_empty() => (Tri::False, misread),
        (_, same) if !same.is_empty() => (Tri::Undefined, same),
        _ => return Ok(CheckOutcome::bare(Tri::True)),
    };
    let data = json!({ "messageKey": "caseSensitive", "values": values });
    Ok(CheckOutcome::with_data(result, data))
}

fn allowed_on_element(
    page: &Page<'_>,
    n: NodeId,
    _: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    let tag = page.snapshot().tag(n);
    let bad: Vec<String> = aria_attrs(page, n)
        .filter(|(name, _)| is_known_attr(name) && !element_allows_aria_attr(tag, name))
        .map(|(name, value)| attr_pair(name, value))
        .collect();
    if bad.is_empty() {
        return Ok(CheckOutcome::bare(Tri::True));
    }
    let data = json!({
        "messageKey": plural_key(bad.len()),
        "nodeName": tag,
        "values": bad.join(", "),
    });
    Ok(CheckOutcome::with_data(Tri::False, data))
}

/// Deprecated attributes make the node need review rather than fail.
fn no_deprecated(page: &Page<'_>, n: NodeId, _: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    let found: Vec<&str> = aria_attrs(page, n)
        .map(|(name, _)| name)
        .filter(|name| is_deprecated_attr(name))
        .collect();
    Ok(if found.is_empty() {
        CheckOutcome::bare(Tri::True)
    } else {
        CheckOutcome::with_data(Tri::Undefined, json!(found))
    })
}

pub const RULE: Rule = Rule {
    id: "aria-allowed-attr",
    applies: has_aria_attr_and_visible,
    checks: &[
        Check {
            id: "aria-allowed-attr",
            evaluate: allowed,
        },
        Check {
            id: "aria-allowed-attr-elm",
            evaluate: allowed_on_element,
        },
        Check {
            id: "aria-no-deprecated-attr",
            evaluate: no_deprecated,
        },
        // No attribute is marked unsupported in the standards data, so this never fires.
        Check {
            id: "aria-unsupported-attr",
            evaluate: |_, _, _| Ok(CheckOutcome::bare(Tri::False)),
        },
    ],
    after: None,
};
