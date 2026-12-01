//! Form-field checks: `non-empty-placeholder` (any), `hidden-explicit-label` (none),
//! `no-implicit-explicit-label` (none) and `focusable-no-name` (none).

use alloc::vec::Vec;
use serde_json::{Value, json};

use super::{attr_message_key, tri};
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Tri};
use crate::facts::at::is_hidden_for_at;
use crate::facts::focus::is_tabbable;
use crate::facts::labels::{explicit_labels, label_text_own_label, labels_of};
use crate::facts::name::{accessible_name, collapse_whitespace};
use crate::facts::roles::role;
use crate::page::Page;
use crate::snapshot::NodeId;

fn non_empty_placeholder(
    page: &Page<'_>,
    n: NodeId,
    _: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    Ok(
        match attr_message_key(page.snapshot().attr(n, "placeholder")) {
            None => CheckOutcome::bare(Tri::True),
            Some(key) => CheckOutcome::with_data(Tri::False, json!({ "messageKey": key })),
        },
    )
}

/// Passes when `placeholder` is non-empty after trimming; fails with `messageKey` `noAttr` or
/// `emptyAttr`.
pub const NON_EMPTY_PLACEHOLDER: Check = Check {
    id: "non-empty-placeholder",
    evaluate: non_empty_placeholder,
};

fn hidden_explicit_label(
    page: &Page<'_>,
    n: NodeId,
    _: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    let mut hidden = false;
    for label in explicit_labels(page, n) {
        hidden |= is_hidden_for_at(page, label)?;
    }
    Ok(tri(hidden && accessible_name(page, n)?.is_empty()))
}

/// Fires when a `<label for>` of the control is hidden from assistive technology and the
/// control has no accessible name from anything else. Data null.
pub const HIDDEN_EXPLICIT_LABEL: Check = Check {
    id: "hidden-explicit-label",
    evaluate: hidden_explicit_label,
};

fn no_implicit_explicit_label(
    page: &Page<'_>,
    n: NodeId,
    _: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    let data = role(page, n)?.map_or(Value::Null, |r| json!(r));
    let mut parts = Vec::new();
    for label in labels_of(page, n) {
        if !is_hidden_for_at(page, label)? {
            parts.push(label_text_own_label(page, label, n)?);
        }
    }
    let text = collapse_whitespace(&parts.join(" ")).to_lowercase();
    let differs = !text.is_empty() && !accessible_name(page, n)?.to_lowercase().contains(&text);
    let result = if differs { Tri::Undefined } else { Tri::False };
    Ok(CheckOutcome::with_data(result, data))
}

/// Cannot tell (review) when the text of the HTML `<label>`s that wrap or name (`for`) a
/// non-native field, joined, is not part of the field's accessible name (case ignored):
/// a label does not name such a field, so the two may differ. Data: the field's role.
pub const NO_IMPLICIT_EXPLICIT_LABEL: Check = Check {
    id: "no-implicit-explicit-label",
    evaluate: no_implicit_explicit_label,
};

fn focusable_no_name(
    page: &Page<'_>,
    n: NodeId,
    _: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    Ok(tri(
        is_tabbable(page, n)? && accessible_name(page, n)?.is_empty()
    ))
}

/// Fires when the element is in the sequential focus order and has no accessible name.
pub const FOCUSABLE_NO_NAME: Check = Check {
    id: "focusable-no-name",
    evaluate: focusable_no_name,
};
