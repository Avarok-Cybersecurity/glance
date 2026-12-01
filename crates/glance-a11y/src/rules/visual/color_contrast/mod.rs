//! color-contrast: text has enough contrast with its background (WCAG 1.4.3), as observed in
//! docs/spec/rules-visual-color-contrast-1.md, -2.md and -3.md. One check, `color-contrast`, in
//! the `any` group. The background comes from the elements painted under the text
//! (`background`), the foreground from the text's colour, stroke and opacity (`foreground`),
//! and text shadows adjust both (`shadow`).

mod background;
mod check;
mod compose;
mod control;
mod disabled;
mod emoji;
mod foreground;
mod options;
mod order;
mod own_box;
mod pseudo;
mod sample;
mod shadow;
mod spread;
mod stack;
mod subject;
mod text;

use crate::engine::rule::{Check, CheckError, Rule};
use crate::page::Page;
use crate::snapshot::NodeId;

/// A computed length in px (`"16px"`, `"0px"`); `None` for anything else (`auto`, `normal`).
pub(crate) fn px(v: &str) -> Option<f64> {
    v.trim()
        .strip_suffix("px")
        .and_then(|n| n.parse::<f64>().ok())
        .filter(|n| n.is_finite())
}

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    Ok(subject::applies(page, n)?)
}

pub const COLOR_CONTRAST: Check = Check {
    id: "color-contrast",
    evaluate: check::evaluate,
};

pub const RULE: Rule = Rule {
    id: "color-contrast",
    applies,
    checks: &[COLOR_CONTRAST],
    after: None,
};
