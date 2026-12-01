//! avoid-inline-spacing: inline styles do not pin text spacing with `!important` below the
//! WCAG 1.4.12 minimums, so user style sheets can still widen it. Applies to rendered
//! elements with a `style` attribute that hold rendered text. Checks (all):
//! `important-letter-spacing`, `important-word-spacing`, `important-line-height`, one
//! evaluate function driven by the options `cssProperty`, `minValue`, `normalValue`,
//! `multiLineOnly` and `noImportant`. Only the inline declaration's priority is read; the
//! value judged is the computed one, in units of the computed font size (`normal` counts as
//! `normalValue`, 0 when absent), against the font size of the text it reaches (the element's
//! own, else the first descendant inheriting it; none passes); a declared `inherit`, `unset`,
//! `revert` or `revert-layer` passes with the keyword as its value. Data `{value, minValue}`, value rounded to two decimals.

use alloc::string::String;
use alloc::vec::Vec;
use serde_json::{Value, json};

use crate::css::js_round;
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::at::is_hidden_for_at;
use crate::facts::text_boxes::descendants;
use crate::facts::text_boxes::{is_box_reachable, is_multi_line, rendered_text_nodes};
use crate::facts::visibility::is_visible_on_screen;
use crate::host::{HostError, Pseudo};
use crate::page::{Page, Style};
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    if !snap.is_element(n) || snap.attr(n, "style").is_none() || is_hidden_for_at(page, n)? {
        return Ok(false);
    }
    // Only where the text is matters: an element placed off the page still applies when its
    // text is on it (observed: avoid-inline-spacing/ais-off-page).
    for t in rendered_text_nodes(page, n)? {
        if let Some(p) = snap.parent(t).map(|p| box_owner(page, p))
            && is_visible_on_screen(page, p)?
            && is_box_reachable(page, p)?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Options lay out no box of their own: their text is where their `<select>` is.
fn box_owner(page: &Page<'_>, n: NodeId) -> NodeId {
    let snap = page.snapshot();
    let mut at = n;
    while snap.is_html(at, "option") || snap.is_html(at, "optgroup") {
        match snap.parent(at) {
            Some(p) => at = p,
            None => break,
        }
    }
    at
}

/// Absent options behave as the JS `undefined` they would be: no property, no minimum.
struct SpacingOptions<'a> {
    property: Option<&'a str>,
    min: Option<f64>,
    normal: f64,
    multi_line_only: bool,
    no_important: bool,
}

fn read_options<'a>(check: &str, o: &'a CheckOptions) -> Result<SpacingOptions<'a>, CheckError> {
    let bad = |why| CheckError::bad_options(check, why);
    let flag = |k: &str| o.get(k).and_then(Value::as_bool).unwrap_or(false);
    Ok(SpacingOptions {
        property: match o.get("cssProperty") {
            None => None,
            Some(v) => Some(
                v.as_str()
                    .ok_or_else(|| bad("`cssProperty` must be a string"))?,
            ),
        },
        min: match o.get("minValue") {
            None => None,
            Some(v) => Some(
                v.as_f64()
                    .ok_or_else(|| bad("`minValue` must be a number"))?,
            ),
        },
        normal: o.get("normalValue").and_then(Value::as_f64).unwrap_or(0.0),
        multi_line_only: flag("multiLineOnly"),
        no_important: flag("noImportant"),
    })
}

/// A computed length in px (`"2px"`); `None` for keywords.
fn px(v: &str) -> Option<f64> {
    v.trim().strip_suffix("px")?.parse().ok()
}

fn computed<'p>(s: Style<'p, '_>, property: &str) -> Result<Option<&'p String>, HostError> {
    Ok(match property {
        "letter-spacing" => Some(s.letter_spacing()?),
        "word-spacing" => Some(s.word_spacing()?),
        "line-height" => Some(s.line_height()?),
        _ => None,
    })
}

fn spacing(
    page: &Page<'_>,
    n: NodeId,
    o: &SpacingOptions<'_>,
    check: &str,
) -> Result<CheckOutcome, CheckError> {
    let Some(property) = o.property else {
        return Ok(CheckOutcome::bare(Tri::True));
    };
    let declared = page.inline_style(n)?.iter().find(|d| d.name == property);
    let Some(declared) = declared.filter(|d| d.important || o.no_important) else {
        return Ok(CheckOutcome::bare(Tri::True));
    };
    if o.multi_line_only && !is_multi_line(page, n)? {
        return Ok(CheckOutcome::bare(Tri::True));
    }
    // A declaration that defers to another origin pins nothing; its keyword is the value
    // reported (observed; `initial` is judged).
    let keyword = declared.value.trim().to_ascii_lowercase();
    if matches!(
        keyword.as_str(),
        "inherit" | "unset" | "revert" | "revert-layer"
    ) {
        return Ok(CheckOutcome::with_data(Tri::True, data(json!(keyword), o)));
    }
    let raw = computed(page.style(n, Pseudo::None), property)?
        .ok_or_else(|| CheckError::bad_options(check, "`cssProperty` is not a spacing property"))?;
    // With no computed style (media fallback content) the spacing cannot be told (observed).
    if raw.is_empty() {
        return Ok(CheckOutcome::with_data(Tri::Undefined, data(json!(""), o)));
    }
    // The spacing is judged against the font of the text it reaches: the element's own text,
    // else the first descendant whose text inherits it; reaching none, it passes (observed).
    let subject = if has_own_text(page, n) {
        n
    } else {
        match inheritors(page, n, property, raw)?.first() {
            Some(&d) => d,
            None => return Ok(CheckOutcome::bare(Tri::True)),
        }
    };
    let style = page.style(subject, Pseudo::None);
    let value = if raw.trim() == "normal" {
        o.normal
    } else {
        let font = px(style.font_size()?)
            .ok_or_else(|| CheckError::new("Error", "computed font-size is not in px"))?;
        let v = px(raw).ok_or_else(|| CheckError::new("Error", "computed spacing is not in px"))?;
        v / font
    };
    let fails = o.min.is_some_and(|m| value < m);
    let rounded = js_round(value * 100.0) / 100.0;
    let data = data(json!(rounded), o);
    if !fails {
        return Ok(CheckOutcome::with_data(Tri::True, data));
    }
    let related = inheritors(page, n, property, raw)?;
    Ok(CheckOutcome {
        result: Tri::False,
        data,
        related,
    })
}

/// `{value, minValue}`, without `minValue` when the option is absent.
fn data(value: Value, o: &SpacingOptions<'_>) -> Value {
    let mut d = json!({ "value": value });
    if let Some(m) = o.min {
        d["minValue"] = json!(m);
    }
    d
}

fn has_own_text(page: &Page<'_>, n: NodeId) -> bool {
    let snap = page.snapshot();
    snap.children(n)
        .any(|c| !snap.is_element(c) && !snap.text(c).trim().is_empty())
}

/// The descendant elements with text of their own whose computed `property` is the same as
/// `n`'s (`value`): the text the locked spacing reaches.
fn inheritors(
    page: &Page<'_>,
    n: NodeId,
    property: &str,
    value: &str,
) -> Result<Vec<NodeId>, CheckError> {
    let snap = page.snapshot();
    let mut out = Vec::new();
    for d in descendants(page, n) {
        if !snap.is_element(d) || !has_own_text(page, d) {
            continue;
        }
        if computed(page.style(d, Pseudo::None), property)?.map(String::as_str) == Some(value) {
            out.push(d);
        }
    }
    Ok(out)
}

fn letter(page: &Page<'_>, n: NodeId, o: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    spacing(
        page,
        n,
        &read_options("important-letter-spacing", o)?,
        "important-letter-spacing",
    )
}
fn word(page: &Page<'_>, n: NodeId, o: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    spacing(
        page,
        n,
        &read_options("important-word-spacing", o)?,
        "important-word-spacing",
    )
}
fn line(page: &Page<'_>, n: NodeId, o: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    spacing(
        page,
        n,
        &read_options("important-line-height", o)?,
        "important-line-height",
    )
}

pub const RULE: Rule = Rule {
    id: "avoid-inline-spacing",
    applies,
    checks: &[
        Check {
            id: "important-letter-spacing",
            evaluate: letter,
        },
        Check {
            id: "important-word-spacing",
            evaluate: word,
        },
        Check {
            id: "important-line-height",
            evaluate: line,
        },
    ],
    after: None,
};
