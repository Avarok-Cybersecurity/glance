//! Name checks: `aria-label`, `aria-labelledby`, `non-empty-title`, `has-visible-text` and its
//! button variant `button-has-visible-text`.

use serde_json::json;

use super::{attr_message_key, tri};
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Tri};
use crate::facts::name::{aria_label, labelledby_text, subtree_text};
use crate::page::Page;
use crate::snapshot::NodeId;

/// Passes when `aria-label` is non-empty after trimming. Data null.
pub const ARIA_LABEL: Check = Check {
    id: "aria-label",
    evaluate: |page, n, _| Ok(tri(aria_label(page, n).is_some())),
};

/// Passes when `aria-labelledby` names at least one element with text. Data null.
pub const ARIA_LABELLEDBY: Check = Check {
    id: "aria-labelledby",
    evaluate: |page, n, _| Ok(tri(!labelledby_text(page, n)?.is_empty())),
};

/// Passes when `title` is non-empty after trimming; fails with `messageKey` `noAttr` (absent)
/// or `emptyAttr` (empty or white space).
pub const NON_EMPTY_TITLE: Check = Check {
    id: "non-empty-title",
    evaluate: non_empty_title,
};

fn non_empty_title(
    page: &Page<'_>,
    n: NodeId,
    _: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    Ok(match attr_message_key(page.snapshot().attr(n, "title")) {
        None => CheckOutcome::bare(Tri::True),
        Some(key) => CheckOutcome::with_data(Tri::False, json!({ "messageKey": key })),
    })
}

fn has_visible_text(
    page: &Page<'_>,
    n: NodeId,
    _: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    Ok(tri(!subtree_text(page, n)?.is_empty()))
}

/// Passes when the element's content gives text (name from content of the element itself:
/// AT-visible text, `alt` of images, `<title>` of svgs, open shadow content). Data null.
pub const HAS_VISIBLE_TEXT: Check = Check {
    id: "has-visible-text",
    evaluate: has_visible_text,
};

/// `has-visible-text` under the id button rules use.
pub const BUTTON_HAS_VISIBLE_TEXT: Check = Check {
    id: "button-has-visible-text",
    evaluate: has_visible_text,
};
