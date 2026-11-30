//! autocomplete-valid: an `autocomplete` value follows the autofill grammar (WCAG 1.3.5).
//! Selects rendered `<input>` (not types hidden, button, submit, reset), `<select>` and
//! `<textarea>` that assistive technology can reach, with an `autocomplete` holding text, and
//! not `disabled`, `readonly` or `aria-disabled="true"`. Check `autocomplete-valid` (all),
//! options `stateTerms` and `ignoredValues` (string lists; rules.json holds the spec-defined
//! defaults, and a key missing from configured options means an empty list, as observed): fails
//! on an invalid value, cannot tell on an ignored field value. Data null.

use alloc::vec::Vec;

use serde_json::Value;

use super::input_of_type;
use crate::aria::{AutocompleteOptions, AutocompleteOutcome, autocomplete_outcome};
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::at::is_hidden_for_at;
use crate::page::Page;
use crate::snapshot::NodeId;

const ID: &str = "autocomplete-valid";

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    let control = snap.is_html(n, "select")
        || snap.is_html(n, "textarea")
        || (snap.is_html(n, "input")
            && !input_of_type(page, n, &["hidden", "button", "submit", "reset"]));
    let filled = snap
        .attr(n, "autocomplete")
        .is_some_and(|v| !v.trim().is_empty());
    let aria_disabled = snap
        .attr(n, "aria-disabled")
        .is_some_and(|v| v.trim().eq_ignore_ascii_case("true"));
    let inert = snap.attr(n, "disabled").is_some() || snap.attr(n, "readonly").is_some();
    Ok(control && filled && !aria_disabled && !inert && !is_hidden_for_at(page, n)?)
}

/// The string list under `key`; empty when the key is absent (configured options replace the
/// defaults as a whole, as observed).
fn list<'o>(options: &'o CheckOptions, key: &str) -> Result<Vec<&'o str>, CheckError> {
    let Some(value) = options.get(key) else {
        return Ok(Vec::new());
    };
    let items = value
        .as_array()
        .ok_or_else(|| CheckError::bad_options(ID, "a term list must be an array"))?;
    items
        .iter()
        .map(|v| {
            v.as_str()
                .ok_or_else(|| CheckError::bad_options(ID, "a term list must hold strings"))
        })
        .collect()
}

fn evaluate(
    page: &Page<'_>,
    n: NodeId,
    options: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    if !matches!(options, Value::Object(_)) {
        return Err(CheckError::bad_options(ID, "options must be an object"));
    }
    let state_terms = list(options, "stateTerms")?;
    let ignored_values = list(options, "ignoredValues")?;
    let value = page.snapshot().attr(n, "autocomplete").unwrap_or_default();
    let opts = AutocompleteOptions {
        state_terms: &state_terms,
        ignored_values: &ignored_values,
    };
    Ok(CheckOutcome::bare(
        match autocomplete_outcome(value, &opts) {
            AutocompleteOutcome::Valid => Tri::True,
            AutocompleteOutcome::Invalid => Tri::False,
            AutocompleteOutcome::NeedsReview => Tri::Undefined,
        },
    ))
}

pub const RULE: Rule = Rule {
    id: ID,
    applies,
    checks: &[Check { id: ID, evaluate }],
    after: None,
};
