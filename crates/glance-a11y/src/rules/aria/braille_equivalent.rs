//! aria-braille-equivalent: braille attributes have the plain equivalent they stand in for, an
//! accessible name for `aria-braillelabel` and a non-empty `aria-roledescription` for
//! `aria-brailleroledescription` (rules-aria-roles.md). Only review outcomes.
//! all: braille-roledescription-equivalent, braille-label-equivalent.

use serde_json::json;

use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::at::is_hidden_for_at;
use crate::facts::name::accessible_name;
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    let braille = ["aria-braillelabel", "aria-brailleroledescription"]
        .iter()
        .any(|a| snap.attr(n, a).is_some());
    Ok(snap.is_element(n) && braille && !is_hidden_for_at(page, n)?)
}

fn has_text(page: &Page<'_>, n: NodeId, attr: &str) -> bool {
    page.snapshot()
        .attr(n, attr)
        .is_some_and(|v| !v.trim().is_empty())
}

fn label(page: &Page<'_>, n: NodeId, _: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    let missing = has_text(page, n, "aria-braillelabel") && accessible_name(page, n)?.is_empty();
    Ok(CheckOutcome::bare(if missing {
        Tri::Undefined
    } else {
        Tri::True
    }))
}

fn roledescription(
    page: &Page<'_>,
    n: NodeId,
    _: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    if !has_text(page, n, "aria-brailleroledescription") {
        return Ok(CheckOutcome::bare(Tri::True));
    }
    let key = match page.snapshot().attr(n, "aria-roledescription") {
        None => "noRoleDescription",
        Some(v) if v.trim().is_empty() => "emptyRoleDescription",
        Some(_) => return Ok(CheckOutcome::bare(Tri::True)),
    };
    Ok(CheckOutcome::with_data(
        Tri::Undefined,
        json!({ "messageKey": key }),
    ))
}

pub const RULE: Rule = Rule {
    id: "aria-braille-equivalent",
    applies,
    checks: &[
        Check {
            id: "braille-roledescription-equivalent",
            evaluate: roledescription,
        },
        Check {
            id: "braille-label-equivalent",
            evaluate: label,
        },
    ],
    after: None,
};
