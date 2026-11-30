//! aria-input-field-name: input widgets (`combobox`, `listbox`, `searchbox`, `slider`,
//! `spinbutton`, `textbox`) have a name (WCAG 4.1.2); content does not name them. A
//! `role=combobox` element holding an `<input>` (the ARIA 1.0 pattern; any input type, as
//! observed) is left out: the input is the field. So is a combobox's listbox popup, inside the
//! combobox or named by its `aria-controls` or `aria-owns` (cases 50-63). any: aria-label, aria-labelledby, non-empty-title;
//! none: no-implicit-explicit-label.

use super::super::checks::{
    ARIA_LABEL, ARIA_LABELLEDBY, NO_IMPLICIT_EXPLICIT_LABEL, NON_EMPTY_TITLE,
};
use super::has_exact_role;
use crate::engine::rule::{CheckError, Rule};
use crate::facts::ids::idrefs;
use crate::facts::roles::role;
use crate::page::Page;
use crate::snapshot::NodeId;

const ROLES: [&str; 6] = [
    "combobox",
    "listbox",
    "searchbox",
    "slider",
    "spinbutton",
    "textbox",
];

fn has_input_descendant(page: &Page<'_>, n: NodeId) -> bool {
    let snap = page.snapshot();
    snap.children(n)
        .any(|c| snap.is_html(c, "input") || has_input_descendant(page, c))
}

fn is_combobox(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    Ok(role(page, n)? == Some("combobox"))
}

fn is_combobox_popup(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    for a in snap.ancestors(n) {
        if is_combobox(page, a)? {
            return Ok(true);
        }
    }
    for c in (0..snap.len()).map(|i| NodeId(i as u32)) {
        if snap.is_element(c)
            && is_combobox(page, c)?
            && ["aria-controls", "aria-owns"]
                .iter()
                .any(|a| idrefs(page, c, a).contains(&n))
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    if !has_exact_role(page, n, &ROLES)? {
        return Ok(false);
    }
    let snap = page.snapshot();
    let combobox = snap.attr(n, "role") == Some("combobox");
    let listbox = snap.attr(n, "role") == Some("listbox");
    Ok(!(combobox && has_input_descendant(page, n)) && !(listbox && is_combobox_popup(page, n)?))
}

pub const RULE: Rule = Rule {
    id: "aria-input-field-name",
    applies,
    checks: &[
        ARIA_LABEL,
        ARIA_LABELLEDBY,
        NON_EMPTY_TITLE,
        NO_IMPLICIT_EXPLICIT_LABEL,
    ],
    after: None,
};
