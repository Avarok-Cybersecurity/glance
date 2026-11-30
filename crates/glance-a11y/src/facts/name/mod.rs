//! Accessible name and text (docs/spec/concepts-accessible-name.md; Accessible Name and
//! Description Computation 1.2 where the spec is silent), deviations included: CSS generated
//! content is ignored, idrefs resolve in the referring node's own root, `aria-valuetext` is
//! ignored, and a `<button>` takes its content before a `<label>`.
//!
//! Precedence for the node being named: `aria-labelledby` (not followed inside a labelled-by
//! traversal), the value of an embedded control (while recursing, or for the root in control
//! context), `aria-label`, the native text alternative, the content, `title`, `placeholder`.

mod content;
mod controls;
mod native;

use alloc::string::String;
use alloc::vec::Vec;

use super::at::is_hidden_for_at;
use super::cache::memo;
use super::ids::idrefs;
use super::visibility::is_hidden_for_everyone;
use crate::host::HostError;
use crate::page::Page;
use crate::snapshot::NodeId;

pub(crate) use content::{Skip, blank_aria_label, content, is_inline_level};
pub(crate) use controls::is_embedded_control;

/// The flags of `accessibleText(el, options)` (both `false` for a plain name).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextOptions {
    /// The element itself is treated as an embedded control: it contributes its value.
    pub in_control_context: bool,
    /// The element is named as the target of an `aria-labelledby`: its own `aria-labelledby`
    /// is not followed.
    pub in_labelled_by_context: bool,
}

impl TextOptions {
    /// The plain accessible name: neither flag.
    pub const NAME: Self = Self {
        in_control_context: false,
        in_labelled_by_context: false,
    };
}

/// The state of one traversal step.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Walk {
    /// Recursion has started: the current node is not the element being named.
    pub started: bool,
    pub in_control: bool,
    pub in_labelled_by: bool,
    /// Descendants hidden from assistive technology are included (inside a hidden root or a
    /// hidden `aria-labelledby` target).
    pub include_hidden: bool,
    /// The control a label is naming, skipped inside that label.
    pub skip: Option<Skip>,
}

impl Walk {
    pub(crate) fn child(self) -> Self {
        Self {
            started: true,
            in_control: false,
            ..self
        }
    }
}

/// `accessibleText(el, options)`: the text, whitespace collapsed and trimmed.
pub fn accessible_text(
    page: &Page<'_>,
    n: NodeId,
    options: TextOptions,
) -> Result<String, HostError> {
    let walk = Walk {
        started: false,
        in_control: options.in_control_context,
        in_labelled_by: options.in_labelled_by_context,
        include_hidden: is_hidden_for_at(page, n)?,
        skip: None,
    };
    Ok(collapse_whitespace(&element_text(page, n, walk)?))
}

/// The accessible name ([`accessible_text`] with [`TextOptions::NAME`]), memoised.
pub fn accessible_name<'p>(page: &'p Page<'_>, n: NodeId) -> Result<&'p str, HostError> {
    memo(&page.facts().name[n.idx()], || {
        accessible_text(page, n, TextOptions::NAME)
    })
    .map(String::as_str)
}

/// `aria-label` trimmed, when that leaves text (`commons.aria.label` for the attribute).
pub fn aria_label<'a>(page: &Page<'a>, n: NodeId) -> Option<&'a str> {
    page.snapshot()
        .attr(n, "aria-label")
        .map(str::trim)
        .filter(|l| !l.is_empty())
}

/// The text of the elements `aria-labelledby` names, each in labelled-by context, joined with
/// a space; collapsed and trimmed (`""` when none resolves).
pub fn labelledby_text(page: &Page<'_>, n: NodeId) -> Result<String, HostError> {
    let refs = idrefs(page, n, "aria-labelledby");
    let walk = Walk {
        started: true,
        in_control: false,
        in_labelled_by: true,
        include_hidden: false,
        skip: None,
    };
    Ok(collapse_whitespace(&join_refs(page, &refs, walk)?))
}

/// The text of `label`, with `skip` applied to the control it names. Content hidden from
/// assistive technology is included only when the label itself is not rendered (an
/// `aria-hidden` label gives `""`, a `display:none` one its text).
pub(crate) fn label_text_for(
    page: &Page<'_>,
    label: NodeId,
    skip: Option<Skip>,
) -> Result<String, HostError> {
    if blank_aria_label(page, label) {
        return Ok(String::new());
    }
    let walk = Walk {
        started: false,
        in_control: false,
        in_labelled_by: false,
        include_hidden: is_hidden_for_everyone(page, label)?,
        skip,
    };
    Ok(collapse_whitespace(&element_text(page, label, walk)?))
}

/// The element's content only (name from content of the element itself, its own attributes
/// ignored), collapsed and trimmed: the text behind `has-visible-text`.
pub fn subtree_text(page: &Page<'_>, n: NodeId) -> Result<String, HostError> {
    let walk = Walk {
        started: false,
        in_control: false,
        in_labelled_by: false,
        include_hidden: false,
        skip: None,
    };
    if !content::root_content_names(page, n)? {
        return Ok(String::new());
    }
    Ok(collapse_whitespace(&content(page, n, walk)?))
}

/// The concatenated data of every text node under `n`, as `textContent`.
pub fn text_content(page: &Page<'_>, n: NodeId, out: &mut String) {
    let snap = page.snapshot();
    for c in snap.children(n) {
        if snap.is_element(c) {
            text_content(page, c, out);
        } else {
            out.push_str(snap.text(c));
        }
    }
}

/// Runs of white space (`&nbsp;` and newlines included) become one space; the ends are trimmed.
pub fn collapse_whitespace(s: &str) -> String {
    let words: Vec<&str> = s
        .split(char::is_whitespace)
        .filter(|w| !w.is_empty())
        .collect();
    words.join(" ")
}

/// Referenced elements contribute even when hidden; a hidden one contributes all its text.
fn join_refs(page: &Page<'_>, refs: &[NodeId], walk: Walk) -> Result<String, HostError> {
    let mut parts = Vec::with_capacity(refs.len());
    for &r in refs {
        let w = Walk {
            include_hidden: walk.include_hidden || is_hidden_for_at(page, r)?,
            ..walk
        };
        parts.push(element_text(page, r, w)?);
    }
    Ok(parts.join(" "))
}

fn non_blank(s: String) -> Option<String> {
    (!s.trim().is_empty()).then_some(s)
}

/// The text one node contributes, uncollapsed.
pub(crate) fn element_text(page: &Page<'_>, n: NodeId, walk: Walk) -> Result<String, HostError> {
    let snap = page.snapshot();
    if !snap.is_element(n) {
        return Ok(String::from(snap.text(n)));
    }
    if !walk.in_labelled_by {
        let refs = idrefs(page, n, "aria-labelledby");
        let ref_walk = Walk {
            started: true,
            in_control: false,
            in_labelled_by: true,
            ..walk
        };
        if let Some(t) = non_blank(join_refs(page, &refs, ref_walk)?) {
            return Ok(t);
        }
    }
    if (walk.started || walk.in_control)
        && let Some(v) = controls::embedded_value(page, n, walk)?
    {
        return Ok(v);
    }
    if let Some(l) = aria_label(page, n) {
        return Ok(String::from(l));
    }
    if walk.started && blank_aria_label(page, n) {
        return Ok(String::new());
    }
    if let Some(t) = native::native_text(page, n, walk)?.and_then(non_blank) {
        return Ok(t);
    }
    if content::has_name_content(page, n)
        && (walk.started || content::root_content_names(page, n)?)
        && let Some(t) = non_blank(content(page, n, walk)?)
    {
        return Ok(t);
    }
    if !walk.started
        && snap.is_html(n, "button")
        && let Some(t) = native::labels_text(page, n, walk)?.and_then(non_blank)
    {
        return Ok(t);
    }
    let attr = |name: &str| snap.attr(n, name).map(str::trim).filter(|v| !v.is_empty());
    if let Some(t) = attr("title") {
        return Ok(String::from(t));
    }
    if !walk.started
        && native::is_text_input(page, n)
        && let Some(p) = attr("placeholder")
    {
        return Ok(String::from(p));
    }
    Ok(String::new())
}
