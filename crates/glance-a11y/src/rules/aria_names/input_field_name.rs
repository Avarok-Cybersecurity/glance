//! aria-input-field-name: input widgets (`combobox`, `listbox`, `searchbox`, `slider`,
//! `spinbutton`, `textbox`) have a name (WCAG 4.1.2); content does not name them. A
//! `role=combobox` element holding an `<input>` (the ARIA 1.0 pattern; any input type, as
//! observed) is left out: the input is the field. any: aria-label, aria-labelledby, non-empty-title;
//! none: no-implicit-explicit-label.

use super::super::checks::{
    ARIA_LABEL, ARIA_LABELLEDBY, NO_IMPLICIT_EXPLICIT_LABEL, NON_EMPTY_TITLE,
};
use super::has_exact_role;
use crate::engine::rule::{CheckError, Rule};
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

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    if !has_exact_role(page, n, &ROLES)? {
        return Ok(false);
    }
    let combobox = page.snapshot().attr(n, "role") == Some("combobox");
    Ok(!(combobox && has_input_descendant(page, n)))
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
