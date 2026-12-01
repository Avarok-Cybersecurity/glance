//! label-content-name-mismatch: a widget named from its content but labelled with
//! `aria-label`/`aria-labelledby` keeps its visible text in its name (WCAG 2.5.3). Selects
//! rendered elements assistive technology can reach whose effective role is a widget role named
//! from content, that are named by a non-empty `aria-label` or by `aria-labelledby` targets with
//! text, and that have visible text content. Check `label-content-name-mismatch` (any): passes
//! when the visible text (text in parentheses dropped), normalised, occurs in the normalised
//! accessible name as a contiguous run of whole words; cannot tell when that text is a single
//! character or only symbols, when they match only once full-width forms are folded, nor
//! (`messageKey` `valueText`) on a mismatch for roles whose name may carry a value text. Ligature-icon detection (options `pixelThreshold`,
//! `occurrenceThreshold`) needs glyph rendering and is not performed.

use serde_json::json;

use super::mismatch_text::{contains_words, half_width, without_parentheses, words};
use crate::aria::{RoleType, is_name_from_content, role_type};
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::at::is_hidden_for_at;
use crate::facts::name::{accessible_name, aria_label, labelledby_text};
use crate::facts::roles::{own_role, role};
use crate::facts::visible_text::visible_text;
use crate::page::Page;
use crate::snapshot::NodeId;

/// Roles whose name a value text may complete, so a mismatch cannot be judged.
const VALUE_TEXT_ROLES: [&str; 5] = [
    "checkbox",
    "radio",
    "switch",
    "menuitemcheckbox",
    "menuitemradio",
];

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    // The role is read from the whole `role` value: several tokens give the native role
    // (case 41).
    let Some(r) = own_role(page, n)? else {
        return Ok(false);
    };
    if role_type(r) != Some(RoleType::Widget) || !is_name_from_content(r) {
        return Ok(false);
    }
    let labelled = aria_label(page, n).is_some() || !labelledby_text(page, n)?.is_empty();
    if !labelled || is_hidden_for_at(page, n)? {
        return Ok(false);
    }
    Ok(!visible_text(page, n)?.is_empty())
}

fn evaluate(page: &Page<'_>, n: NodeId, _: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    let visible = words(&without_parentheses(&visible_text(page, n)?));
    let letters: usize = visible.iter().map(|w| w.chars().count()).sum();
    // A single character goes to review, unless it is an ASCII digit (ACT 2ee8b8 failed 15).
    let digit =
        visible.len() == 1 && visible[0].len() == 1 && visible[0].as_bytes()[0].is_ascii_digit();
    if letters <= 1 && !digit {
        return Ok(CheckOutcome::bare(Tri::Undefined));
    }
    let name = accessible_name(page, n)?;
    if contains_words(&words(name), &visible) {
        return Ok(CheckOutcome::bare(Tri::True));
    }
    let text = without_parentheses(&visible_text(page, n)?);
    if contains_words(&words(&half_width(name)), &words(&half_width(&text))) {
        return Ok(CheckOutcome::bare(Tri::Undefined));
    }
    if role(page, n)?.is_some_and(|r| VALUE_TEXT_ROLES.contains(&r)) {
        let data = json!({ "messageKey": "valueText" });
        return Ok(CheckOutcome::with_data(Tri::Undefined, data));
    }
    Ok(CheckOutcome::bare(Tri::False))
}

pub const RULE: Rule = Rule {
    id: "label-content-name-mismatch",
    applies,
    checks: &[Check {
        id: "label-content-name-mismatch",
        evaluate,
    }],
    after: None,
};
