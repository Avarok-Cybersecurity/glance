//! Form controls color-contrast tests: which input types paint text, and which controls are
//! text entry fields whose empty value turns a failure into `emptyValue`
//! (docs/spec/rules-visual-color-contrast-1.md § Applicability; probed: x-input-types,
//! x-empty-value).

use crate::page::Page;
use crate::snapshot::NodeId;

/// The input types HTML defines; any other value is the text state.
const KNOWN_INPUT_TYPES: [&str; 22] = [
    "hidden",
    "text",
    "search",
    "tel",
    "url",
    "email",
    "password",
    "date",
    "month",
    "week",
    "time",
    "datetime-local",
    "number",
    "range",
    "color",
    "checkbox",
    "radio",
    "file",
    "submit",
    "image",
    "reset",
    "button",
];

/// Types whose control paints text: a value, a button label, or (date, time, file) the text the
/// browser draws for an empty value (probed: x-input-types).
const TEXT_INPUTS: [&str; 16] = [
    "text",
    "search",
    "email",
    "url",
    "tel",
    "password",
    "number",
    "button",
    "submit",
    "reset",
    "date",
    "month",
    "week",
    "time",
    "datetime-local",
    "file",
];

pub fn input_shows_text(page: &Page<'_>, n: NodeId) -> bool {
    // Not trimmed: `type=" image"` is no type HTML defines, so it is the text state
    // (x-input-type-padded).
    let ty = page.snapshot().attr(n, "type").unwrap_or("");
    ty.is_empty()
        || TEXT_INPUTS.iter().any(|t| t.eq_ignore_ascii_case(ty))
        || !KNOWN_INPUT_TYPES.iter().any(|t| t.eq_ignore_ascii_case(ty))
}

/// Input types that show a button label or a file chooser, never a typed value.
const LABELLED_INPUTS: [&str; 4] = ["button", "submit", "reset", "file"];

/// A text entry control (`textarea`, or an `input` showing text that is not a button or file
/// chooser) whose value is empty or white space.
pub fn is_empty_entry(page: &Page<'_>, n: NodeId) -> bool {
    let snap = page.snapshot();
    let entry = snap.is_html(n, "textarea")
        || (snap.is_html(n, "input") && {
            let ty = snap.attr(n, "type").unwrap_or("");
            !LABELLED_INPUTS.iter().any(|t| t.eq_ignore_ascii_case(ty))
        });
    entry && snap.value(n).unwrap_or("").trim().is_empty()
}
