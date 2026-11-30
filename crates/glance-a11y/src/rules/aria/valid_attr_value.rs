//! aria-valid-attr-value: every known ARIA attribute holds a value of its type, its id
//! references resolve where the engine requires it, `aria-errormessage` points at a usable
//! message and `aria-level` stays within 1..=6 (rules-aria-attrs-valid.md).
//! all: aria-valid-attr-value, aria-errormessage, aria-level.

use alloc::string::String;
use alloc::vec::Vec;
use serde_json::json;

use super::{aria_attrs, attr_pair, has_aria_attr_and_visible, name_list};
use crate::aria::{AttrValueCheck, IdRefPolicy, ReviewKey, idref_policy, validate_attr_value};
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::at::is_hidden_for_at;
use crate::facts::ids::{element_by_id, idrefs};
use crate::facts::roles::role;
use crate::page::Page;
use crate::snapshot::NodeId;

/// The review key for an id that names no element: `noIdShadow` when the page has an open
/// shadow root (ids may then live in another tree), whichever tree the element is in
/// (cases 37-41; a closed root does not count, as the snapshot cannot see it).
fn no_id_key(page: &Page<'_>) -> &'static str {
    if page.snapshot().has_shadow_roots() {
        "noIdShadow"
    } else {
        "noId"
    }
}

/// `aria-controls` on a collapsed combobox (by attribute or exposed internals) may name an
/// element that does not exist yet.
fn collapsed_combobox(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let collapsed = page
        .snapshot()
        .aria_value(n, "aria-expanded")
        .is_some_and(|v| v.eq_ignore_ascii_case("false"));
    Ok(collapsed && role(page, n)? == Some("combobox"))
}

/// What an id-reference value adds to the verdict: `Some(true)` fail, `Some(false)` review.
fn idref_verdict(
    page: &Page<'_>,
    n: NodeId,
    name: &str,
    value: &str,
) -> Result<Option<bool>, CheckError> {
    let Some(policy) = idref_policy(name).filter(|_| !value.is_empty()) else {
        return Ok(None);
    };
    if !idrefs(page, n, name).is_empty() {
        return Ok(None);
    }
    Ok(match policy {
        IdRefPolicy::OneMustExist if name == "aria-controls" && collapsed_combobox(page, n)? => {
            None
        }
        IdRefPolicy::OneMustExist | IdRefPolicy::MustExist => Some(true),
        IdRefPolicy::ReviewIfNoneExist => Some(false),
        IdRefPolicy::NotChecked => None,
    })
}

fn valid_value(page: &Page<'_>, n: NodeId, o: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    let skipped = name_list("aria-valid-attr-value", o)?;
    let mut failed = Vec::new();
    let mut review: Option<(&str, String)> = None;
    for (name, value) in aria_attrs(page, n).filter(|(name, _)| !skipped.contains(name)) {
        match validate_attr_value(name, value) {
            None => {}
            Some(AttrValueCheck::Invalid) => failed.push(attr_pair(name, value)),
            Some(AttrValueCheck::NeedsReview(key)) => {
                let shown = match key {
                    ReviewKey::Empty => String::from(name),
                    ReviewKey::AriaCurrent => attr_pair(name, value),
                };
                review = Some((key.message_key(), shown));
            }
            Some(AttrValueCheck::Valid) => match idref_verdict(page, n, name, value)? {
                Some(true) => failed.push(attr_pair(name, value)),
                Some(false) => review = Some((no_id_key(page), attr_pair(name, value))),
                None => {}
            },
        }
    }
    Ok(match (failed.is_empty(), review) {
        (false, _) => CheckOutcome::with_data(Tri::False, json!(failed)),
        (true, Some((key, shown))) => CheckOutcome::with_data(
            Tri::Undefined,
            json!({ "messageKey": key, "needsReview": shown }),
        ),
        (true, None) => CheckOutcome::bare(Tri::True),
    })
}

/// Evaluated only while `aria-invalid` is present and not `false`.
fn errormessage(page: &Page<'_>, n: NodeId, _: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    let snap = page.snapshot();
    let invalid = snap
        .attr(n, "aria-invalid")
        .is_some_and(|v| !v.eq_ignore_ascii_case("false"));
    let Some(value) = snap.attr(n, "aria-errormessage").filter(|_| invalid) else {
        return Ok(CheckOutcome::bare(Tri::True));
    };
    let ids: Vec<&str> = value.split_ascii_whitespace().collect();
    let [id] = ids[..] else {
        if ids.is_empty() {
            return Ok(CheckOutcome::with_data(Tri::True, json!([value.trim()])));
        }
        let data = json!({ "messageKey": "unsupported", "values": ids });
        return Ok(CheckOutcome::with_data(Tri::False, data));
    };
    let Some(target) = element_by_id(page, snap.root(n), id) else {
        return Ok(CheckOutcome::with_data(Tri::Undefined, json!(ids)));
    };
    if is_hidden_for_at(page, target)? {
        let data = json!({ "messageKey": "hidden", "values": ids });
        return Ok(CheckOutcome::with_data(Tri::False, data));
    }
    let announced = role(page, target)? == Some("alert")
        || snap.attr(target, "aria-live").is_some()
        || idrefs(page, n, "aria-describedby").contains(&target);
    let result = if announced { Tri::True } else { Tri::False };
    Ok(CheckOutcome::with_data(result, json!(ids)))
}

/// `aria-level` above 6 is sent to review.
fn level(page: &Page<'_>, n: NodeId, _: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    let deep = page
        .snapshot()
        .attr(n, "aria-level")
        .and_then(|v| v.trim().parse::<i64>().ok())
        .is_some_and(|l| l > 6);
    Ok(CheckOutcome::bare(if deep {
        Tri::Undefined
    } else {
        Tri::True
    }))
}

pub const RULE: Rule = Rule {
    id: "aria-valid-attr-value",
    applies: has_aria_attr_and_visible,
    checks: &[
        Check {
            id: "aria-valid-attr-value",
            evaluate: valid_value,
        },
        Check {
            id: "aria-errormessage",
            evaluate: errormessage,
        },
        Check {
            id: "aria-level",
            evaluate: level,
        },
    ],
    after: None,
};
