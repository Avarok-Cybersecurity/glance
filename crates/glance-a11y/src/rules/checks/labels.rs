//! `<label>` checks: `implicit-label` (a wrapping label) and `explicit-label` (`<label for>`).
//! Passes when a label gives text, on a pass and on a failure where a label exists but gives no
//! text the data carries the label's text and the labels are related nodes. The labelled control
//! is skipped inside the label. A label that is not rendered still counts (its hidden text
//! included). An explicit label not visible on screen records no data; a wrapping label always
//! records its text, on screen or not (off-screen, `opacity:0`, clipped, `display:contents`, or
//! slotted into a `display:none` slot, observed).

use alloc::string::String;

use serde_json::{Value, json};

use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Tri};
use crate::facts::labels::{explicit_labels, implicit_label, label_text};
use crate::facts::visibility::is_visible_on_screen;
use crate::page::Page;
use crate::snapshot::NodeId;

/// When a label's text is recorded as the check's data.
#[derive(Clone, Copy)]
enum Record {
    Always,
    OnScreen,
}

/// Passes when one of `labels` gives text. The data is the text of the first such label (else
/// of the first label), null when `record` asks for an on-screen label and it is not; every
/// label is a related node.
fn labelled(
    page: &Page<'_>,
    n: NodeId,
    labels: &[NodeId],
    key: &str,
    record: Record,
) -> Result<CheckOutcome, CheckError> {
    let mut chosen: Option<(NodeId, String)> = None;
    for &label in labels {
        let text = label_text(page, label, n)?;
        let gives_text = !text.is_empty();
        if chosen.is_none() || gives_text {
            chosen = Some((label, text));
        }
        if gives_text {
            break;
        }
    }
    let Some((label, text)) = chosen else {
        return Ok(CheckOutcome::bare(Tri::False));
    };
    let result = if text.is_empty() {
        Tri::False
    } else {
        Tri::True
    };
    let recorded = match record {
        Record::Always => true,
        Record::OnScreen => is_visible_on_screen(page, label)?,
    };
    let data = if recorded {
        json!({ key: text })
    } else {
        Value::Null
    };
    Ok(CheckOutcome {
        result,
        data,
        related: labels.to_vec(),
    })
}

fn implicit(page: &Page<'_>, n: NodeId, _: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    let label: alloc::vec::Vec<NodeId> = implicit_label(page, n).into_iter().collect();
    labelled(page, n, &label, "implicitLabel", Record::Always)
}

fn explicit(page: &Page<'_>, n: NodeId, _: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    labelled(
        page,
        n,
        &explicit_labels(page, n),
        "explicitLabel",
        Record::OnScreen,
    )
}

pub const IMPLICIT_LABEL: Check = Check {
    id: "implicit-label",
    evaluate: implicit,
};

pub const EXPLICIT_LABEL: Check = Check {
    id: "explicit-label",
    evaluate: explicit,
};
