//! `presentational-role`: passes when the effective role is `none` or `presentation` (data
//! `{"role": ...}`); fails with `messageKey` `globalAria`, `focusable` or `both` and the resolved role
//! when a declared presentational role was overridden; fails with `messageKey` `iframe` and
//! `nodeName` for an `<iframe>` that has a `title` attribute, empty or not (observed); fails
//! without data otherwise.

use serde_json::json;

use crate::aria::{is_presentational_role, role_tokens};
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Tri};
use crate::facts::roles::{
    PresentationConflict, declared_presentation, presentation_conflict, role,
};
use crate::page::Page;
use crate::snapshot::NodeId;

/// A presentational role named in a fallback list (`role="none foo"`, `role="foo none"`) does
/// not count (image-alt cases 37-39).
fn in_fallback_list(page: &Page<'_>, n: NodeId) -> bool {
    page.snapshot()
        .attr(n, "role")
        .is_some_and(|v| role_tokens(v).nth(1).is_some())
}

/// The effective role is presentational and not named in a fallback list: what
/// `presentational-role` passes on (an `<iframe title>` aside).
pub(crate) fn presentational(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    Ok(!in_fallback_list(page, n) && role(page, n)?.is_some_and(is_presentational_role))
}

fn evaluate(page: &Page<'_>, n: NodeId, _: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    if in_fallback_list(page, n) {
        return Ok(CheckOutcome::bare(Tri::False));
    }
    let resolved = role(page, n)?;
    if let Some(r) = resolved.filter(|r| is_presentational_role(r)) {
        let snap = page.snapshot();
        if snap.is_html(n, "iframe") && snap.attr(n, "title").is_some() {
            return Ok(CheckOutcome::with_data(
                Tri::False,
                json!({ "messageKey": "iframe", "nodeName": "iframe" }),
            ));
        }
        return Ok(CheckOutcome::with_data(Tri::True, json!({ "role": r })));
    }
    if declared_presentation(page, n)?.is_none() {
        return Ok(CheckOutcome::bare(Tri::False));
    }
    let key = match presentation_conflict(page, n)? {
        Some(PresentationConflict::GlobalAria) => "globalAria",
        Some(PresentationConflict::Focusable) => "focusable",
        Some(PresentationConflict::Both) => "both",
        None => return Ok(CheckOutcome::bare(Tri::False)),
    };
    Ok(CheckOutcome::with_data(
        Tri::False,
        json!({ "messageKey": key, "role": resolved }),
    ))
}

pub const PRESENTATIONAL_ROLE: Check = Check {
    id: "presentational-role",
    evaluate,
};
