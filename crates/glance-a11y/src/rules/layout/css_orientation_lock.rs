//! css-orientation-lock: style sheets do not lock the page to one orientation (WCAG 1.3.4).
//! One node, the document's `<html>`. Check `css-orientation-lock`, option `degreeThreshold`:
//! every style rule directly inside a top-level `@media` rule (not nested in another grouping
//! rule or an imported sheet), of the document or an open shadow root, whose condition names `orientation: portrait` or
//! `orientation: landscape` is read; a rotating function of `transform` (each on its own) or
//! the `rotate` property locks by [`locks_orientation`] (an absent `degreeThreshold` counts as
//! 0). Fails when one does, with the elements its selector matches as related nodes (none for
//! the selector `html` alone, as observed, though `:root` lists the html element); passes when the sheets are readable and none locks; cannot tell when no
//! sheet could be read or any sheet failed to load or to be read.

use alloc::vec::Vec;
use serde_json::Value;

use super::super::document::is_document_html;
use crate::css::angles::{locks_orientation, rotate_property, transform_rotations};
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    Ok(is_document_html(page, n))
}

fn names_orientation(media: &str) -> bool {
    let m: alloc::string::String = media
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<alloc::string::String>()
        .to_ascii_lowercase();
    m.contains("orientation:portrait") || m.contains("orientation:landscape")
}

/// The rotations, in degrees, a declaration block (`cssText`) applies.
fn rotations(css_text: &str) -> Vec<f64> {
    let mut out = Vec::new();
    for decl in css_text.split(';') {
        let Some((name, value)) = decl.split_once(':') else {
            continue;
        };
        let value = value.trim();
        let value = value.strip_suffix("!important").unwrap_or(value).trim();
        match name.trim().to_ascii_lowercase().as_str() {
            "transform" => {
                let r = transform_rotations(value);
                if !r.is_empty() {
                    out.extend(r);
                }
            }
            "rotate" => out.extend(rotate_property(value)),
            _ => {}
        }
    }
    out
}

fn css_orientation_lock(
    page: &Page<'_>,
    _: NodeId,
    options: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    let threshold = match options.get("degreeThreshold") {
        None => 0.0,
        Some(v) => v.as_f64().ok_or_else(|| {
            CheckError::bad_options("css-orientation-lock", "`degreeThreshold` must be a number")
        })?,
    };
    let sheets = page.style_sheets()?;
    if sheets.readable == 0 || sheets.unreadable > 0 {
        return Ok(CheckOutcome::bare(Tri::Undefined));
    }
    let mut locked = false;
    let mut related: Vec<NodeId> = Vec::new();
    for rule in &sheets.media_rules {
        let [only] = &rule.context[..] else {
            continue;
        };
        if !only.starts_with("@media ") || !names_orientation(only) {
            continue;
        }
        let locks = rotations(&rule.style)
            .into_iter()
            .any(|d| locks_orientation(d, threshold));
        if !locks {
            continue;
        }
        locked = true;
        if rule.selector.trim().eq_ignore_ascii_case("html") {
            continue;
        }
        for m in page.select_all(&rule.selector, rule.scope)? {
            if !related.contains(&m) {
                related.push(m);
            }
        }
    }
    if !locked {
        return Ok(CheckOutcome::bare(Tri::True));
    }
    related.sort();
    Ok(CheckOutcome {
        result: Tri::False,
        data: Value::Null,
        related,
    })
}

pub const RULE: Rule = Rule {
    id: "css-orientation-lock",
    applies,
    checks: &[Check {
        id: "css-orientation-lock",
        evaluate: css_orientation_lock,
    }],
    after: None,
};
