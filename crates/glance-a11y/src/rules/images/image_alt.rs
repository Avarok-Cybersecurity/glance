//! image-alt: every rendered `<img>` that assistive technology can reach has a text
//! alternative or is presentational (WCAG 1.1.1). `aria-hidden` and hidden images are
//! inapplicable, and so is an image whose role attribute turns it into something that is not
//! an image-like control (see [`keeps_image_alt`]).
//! any: has-alt, aria-label, aria-labelledby, non-empty-title, presentational-role;
//! none: alt-space-value.

use super::super::checks::{
    ALT_SPACE_VALUE, ARIA_LABEL, ARIA_LABELLEDBY, HAS_ALT, NON_EMPTY_TITLE, PRESENTATIONAL_ROLE,
};
use crate::engine::rule::{CheckError, Rule};
use crate::facts::at::is_hidden_for_at;
use crate::facts::owns::single_role;
use crate::page::Page;
use crate::snapshot::NodeId;

/// Concrete roles under which an `<img>` is still tested, as observed in the differential
/// suite (cases image-alt/24-36): image roles, presentation, and the controls and windows an
/// image can stand in for. Every other standard concrete role (landmarks, document
/// structure, `tab`, `scrollbar`, `separator`, `gridcell`, composites other than `combobox`
/// and `listbox`, `graphics-*`) makes the rule inapplicable.
const KEEP_IMAGE_ALT: [&str; 26] = [
    "alertdialog",
    "application",
    "button",
    "checkbox",
    "combobox",
    "dialog",
    "image",
    "img",
    "link",
    "listbox",
    "menuitem",
    "menuitemcheckbox",
    "menuitemradio",
    "meter",
    "none",
    "option",
    "presentation",
    "progressbar",
    "radio",
    "searchbox",
    "slider",
    "spinbutton",
    "switch",
    "textbox",
    "toolbar",
    "treeitem",
];

/// Only a `role` value that is a single token (ASCII case-insensitive, surrounding space
/// ignored) can exclude the image: a fallback list keeps the rule, whatever it holds
/// (`graphics-symbol img`, `img tab`), as do unknown, abstract and rejected roles (`foo`,
/// `widget`, `generic`), any DPUB role, and a missing or empty attribute.
fn keeps_image_alt(page: &Page<'_>, n: NodeId) -> bool {
    page.snapshot()
        .attr(n, "role")
        .and_then(single_role)
        .is_none_or(|r| r.starts_with("doc-") || KEEP_IMAGE_ALT.contains(&r))
}

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    Ok(
        page.snapshot().is_html(n, "img")
            && keeps_image_alt(page, n)
            && !is_hidden_for_at(page, n)?,
    )
}

pub const RULE: Rule = Rule {
    id: "image-alt",
    applies,
    checks: &[
        HAS_ALT,
        ARIA_LABEL,
        ARIA_LABELLEDBY,
        NON_EMPTY_TITLE,
        PRESENTATIONAL_ROLE,
        ALT_SPACE_VALUE,
    ],
    after: None,
};
