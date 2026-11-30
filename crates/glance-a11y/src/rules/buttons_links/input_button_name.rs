//! input-button-name: every rendered `<input>` button that assistive technology can reach has a
//! name (WCAG 4.1.2). Selected by a `type` attribute that is exactly `button`, `submit` or
//! `reset` (case-sensitive: `type=BUTTON` is not selected), whatever the role or `disabled`.
//! any: non-empty-if-present, non-empty-value, aria-label, aria-labelledby, non-empty-title,
//! implicit-label, explicit-label, presentational-role.

use serde_json::json;

use super::super::checks::{
    ARIA_LABEL, ARIA_LABELLEDBY, EXPLICIT_LABEL, IMPLICIT_LABEL, NON_EMPTY_TITLE,
    PRESENTATIONAL_ROLE, attr_message_key, tri,
};
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::at::is_hidden_for_at;
use crate::page::Page;
use crate::snapshot::NodeId;

const TYPES: [&str; 3] = ["button", "submit", "reset"];

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    Ok(snap.is_html(n, "input")
        && snap.attr(n, "type").is_some_and(|t| TYPES.contains(&t))
        && !is_hidden_for_at(page, n)?)
}

/// Passes when there is no `value` attribute and the type supplies a default label (submit,
/// reset). Fails otherwise: with `messageKey` `has-label` when `value` is present and not the
/// empty string (as observed, white space included), with no data when it is absent or empty.
fn non_empty_if_present(
    page: &Page<'_>,
    n: NodeId,
    _: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    let snap = page.snapshot();
    Ok(match snap.attr(n, "value") {
        None => tri(snap.attr(n, "type").is_some_and(|t| t != "button")),
        Some("") => CheckOutcome::bare(Tri::False),
        Some(_) => CheckOutcome::with_data(Tri::False, json!({ "messageKey": "has-label" })),
    })
}

/// Passes when `value` is non-empty after trimming; fails with `messageKey` `noAttr` or
/// `emptyAttr`.
fn non_empty_value(
    page: &Page<'_>,
    n: NodeId,
    _: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    Ok(match attr_message_key(page.snapshot().attr(n, "value")) {
        None => CheckOutcome::bare(Tri::True),
        Some(key) => CheckOutcome::with_data(Tri::False, json!({ "messageKey": key })),
    })
}

pub const RULE: Rule = Rule {
    id: "input-button-name",
    applies,
    checks: &[
        Check {
            id: "non-empty-if-present",
            evaluate: non_empty_if_present,
        },
        Check {
            id: "non-empty-value",
            evaluate: non_empty_value,
        },
        ARIA_LABEL,
        ARIA_LABELLEDBY,
        NON_EMPTY_TITLE,
        IMPLICIT_LABEL,
        EXPLICIT_LABEL,
        PRESENTATIONAL_ROLE,
    ],
    after: None,
};
