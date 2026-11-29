//! frame-title-unique: frame titles are unique (WCAG 4.1.2). Applies to `<iframe>` and
//! `<frame>` with a `title` that is not blank, when assistive technology can reach them
//! (`aria-label` does not count; presentational frames do). none: unique-frame-title, whose
//! data is the normalised title (lower-cased, white space collapsed and trimmed). The check
//! cannot tell when another applicable frame of the same document has the same normalised
//! title, so every frame of such a group needs review; it never fails. Frames of other
//! documents (nested frames) take part once frame runs combine results (pending).

use alloc::string::String;

use serde_json::Value;

use super::is_frame;
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::at::is_hidden_for_at;
use crate::facts::name::collapse_whitespace;
use crate::page::Page;
use crate::snapshot::NodeId;

/// The title as frames are compared: lower-cased, white space collapsed, trimmed.
pub fn normalised_title(title: &str) -> String {
    collapse_whitespace(&title.to_lowercase())
}

fn titled(page: &Page<'_>, n: NodeId) -> Option<String> {
    let title = page.snapshot().attr(n, "title")?;
    let t = normalised_title(title);
    (!t.is_empty()).then_some(t)
}

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    Ok(is_frame(page, n) && titled(page, n).is_some() && !is_hidden_for_at(page, n)?)
}

fn unique(page: &Page<'_>, n: NodeId, _: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    let own = titled(page, n).unwrap_or_default();
    let snap = page.snapshot();
    let mut shared = false;
    for other in snap.nodes().filter(|&o| o != n && snap.in_context(o)) {
        if titled(page, other).as_ref() == Some(&own) && applies(page, other)? {
            shared = true;
            break;
        }
    }
    let result = if shared { Tri::Undefined } else { Tri::False };
    Ok(CheckOutcome::with_data(result, Value::String(own)))
}

pub const RULE: Rule = Rule {
    id: "frame-title-unique",
    applies,
    checks: &[Check {
        id: "unique-frame-title",
        evaluate: unique,
    }],
    after: None,
};
