//! Native (host-language) text alternatives (HTML-AAM as the spec records them): `alt`, input
//! button defaults, `<label>`s of form controls (only for the element being named), and the
//! naming child of `fieldset`, `figure`, `table`, `details` and `svg`.

use alloc::string::String;
use alloc::vec::Vec;

use super::{Skip, Walk, element_text};
use crate::aria::is_presentational_role;
use crate::facts::at::is_hidden_for_at;
use crate::facts::labels::labels_of;
use crate::facts::roles::role;
use crate::generated::snapshot_columns::{NS_HTML, NS_SVG};
use crate::host::HostError;
use crate::page::Page;
use crate::snapshot::NodeId;

const NOT_TEXT: [&str; 8] = [
    "button", "submit", "reset", "image", "checkbox", "radio", "range", "hidden",
];

/// The `type` of an input, ASCII-lower-cased, `text` when absent.
fn input_type(page: &Page<'_>, n: NodeId) -> String {
    page.snapshot()
        .attr(n, "type")
        .map_or_else(|| String::from("text"), |t| t.trim().to_ascii_lowercase())
}

/// An `<input>` that takes typed text (not a button, toggle, range, file-less hidden field).
pub(crate) fn is_text_input(page: &Page<'_>, n: NodeId) -> bool {
    page.snapshot().is_html(n, "input") && !NOT_TEXT.contains(&input_type(page, n).as_str())
}

fn attr_text(page: &Page<'_>, n: NodeId, name: &str) -> Option<String> {
    page.snapshot()
        .attr(n, name)
        .filter(|v| !v.trim().is_empty())
        .map(String::from)
}

fn first_child_text(
    page: &Page<'_>,
    n: NodeId,
    ns: u8,
    tag: &str,
    walk: Walk,
) -> Result<Option<String>, HostError> {
    let snap = page.snapshot();
    let child = snap
        .children(n)
        .find(|&c| snap.is_element(c) && snap.namespace(c) == ns && snap.tag(c) == tag);
    child
        .map(|c| element_text(page, c, walk.child()))
        .transpose()
}

/// The text of the labels of a control, joined with a space; hidden labels contribute
/// nothing and the control is skipped inside its own label.
pub(crate) fn labels_text(
    page: &Page<'_>,
    n: NodeId,
    walk: Walk,
) -> Result<Option<String>, HostError> {
    let mut parts = Vec::new();
    for label in labels_of(page, n) {
        if is_hidden_for_at(page, label)? {
            continue;
        }
        let w = Walk {
            skip: Some(Skip {
                node: n,
                own_label: false,
            }),
            ..walk.child()
        };
        parts.push(element_text(page, label, w)?);
    }
    Ok((!parts.is_empty()).then(|| parts.join(" ")))
}

/// The native text alternative of `n`, if its markup defines one.
pub(crate) fn native_text(
    page: &Page<'_>,
    n: NodeId,
    walk: Walk,
) -> Result<Option<String>, HostError> {
    let snap = page.snapshot();
    if role(page, n)?.is_some_and(is_presentational_role) {
        return Ok(None);
    }
    if snap.namespace(n) == NS_SVG && snap.tag(n) == "svg" {
        return first_child_text(page, n, NS_SVG, "title", walk);
    }
    if snap.namespace(n) != NS_HTML {
        return Ok(None);
    }
    let root = !walk.started;
    Ok(match snap.tag(n) {
        "img" | "area" => attr_text(page, n, "alt"),
        "input" => match input_type(page, n).as_str() {
            "submit" => attr_text(page, n, "value").or(Some(String::from("Submit"))),
            "reset" => attr_text(page, n, "value").or(Some(String::from("Reset"))),
            "button" => attr_text(page, n, "value"),
            "image" => attr_text(page, n, "alt").or(Some(String::from("Submit"))),
            "hidden" => None,
            _ if root => labels_text(page, n, walk)?,
            _ => None,
        },
        "select" | "textarea" | "meter" | "output" | "progress" if root => {
            labels_text(page, n, walk)?
        }
        "fieldset" => first_child_text(page, n, NS_HTML, "legend", walk)?,
        "figure" => first_child_text(page, n, NS_HTML, "figcaption", walk)?,
        "table" => first_child_text(page, n, NS_HTML, "caption", walk)?,
        "details" => first_child_text(page, n, NS_HTML, "summary", walk)?,
        _ => None,
    })
}
