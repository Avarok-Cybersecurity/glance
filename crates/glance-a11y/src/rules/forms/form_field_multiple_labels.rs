//! form-field-multiple-labels: a form field has at most one label (WCAG 3.3.2). Selects
//! rendered `<input>` (not types hidden, button, submit, reset, image), `<select>` and
//! `<textarea>` that assistive technology can reach. Check `multiple-label` (none): the
//! field's `<label for>`s, then every ancestor `<label>` nearest first, without those that are
//! not rendered; two or more send the field to review. The kept labels are related nodes.

use alloc::vec::Vec;

use super::input_of_type;
use super::label::NOT_LABELLED;
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::at::is_hidden_for_at;
use crate::facts::labels::explicit_labels;
use crate::facts::visibility::is_hidden_for_everyone;
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    let field = snap.is_html(n, "select")
        || snap.is_html(n, "textarea")
        || (snap.is_html(n, "input") && !input_of_type(page, n, &NOT_LABELLED));
    Ok(field && !is_hidden_for_at(page, n)?)
}

fn multiple_label(
    page: &Page<'_>,
    n: NodeId,
    _: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    let snap = page.snapshot();
    let mut labels = explicit_labels(page, n);
    let wrapping = core::iter::successors(snap.dom_parent(n), |&p| snap.dom_parent(p))
        .filter(|&a| snap.is_html(a, "label"));
    for a in wrapping {
        if !labels.contains(&a) {
            labels.push(a);
        }
    }
    let mut kept = Vec::with_capacity(labels.len());
    for l in labels {
        if !is_hidden_for_everyone(page, l)? {
            kept.push(l);
        }
    }
    let result = if kept.len() > 1 {
        Tri::Undefined
    } else {
        Tri::False
    };
    Ok(CheckOutcome {
        result,
        data: serde_json::Value::Null,
        related: kept,
    })
}

pub const RULE: Rule = Rule {
    id: "form-field-multiple-labels",
    applies,
    checks: &[Check {
        id: "multiple-label",
        evaluate: multiple_label,
    }],
    after: None,
};
