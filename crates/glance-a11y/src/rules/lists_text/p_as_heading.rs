//! p-as-heading: a styled paragraph is not standing in for a heading (WCAG 1.3.1;
//! experimental). Applies to a rendered `<p>` without a `role` attribute that has text, is at
//! most one sentence (fewer than two runs of `.!?:;` in its `textContent`; observed), and has a
//! later sibling `<p>` with text, whatever elements come between (observed). all: p-as-heading
//! compares its styling with the first later sibling `<p>`, even an empty or hidden one. Each margin of option `margins` names some of `weight` (font-weight difference,
//! strictly greater), `italic` (the candidate italic, the next not) and `size` (font-size ratio
//! of whole pixels, strictly greater); a margin is met when all it names are. No margin met:
//! pass. Otherwise the text length ratio candidate / next decides: above `passLength` pass, at
//! most `failLength` fail, between them (or inside a `<blockquote>`, where a styled paragraph
//! may be a quotation) the check cannot tell. Lengths are `textContent` lengths; `oblique` is
//! not italic (observed). Styling is read from the deepest element that alone holds the
//! paragraph's text (a `<b>` or sized `<span>` covering it). Data null.

use alloc::string::String;
use alloc::vec::Vec;

use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::name::{collapse_whitespace, subtree_text, text_content};
use crate::facts::visibility::is_hidden_for_everyone;
use crate::host::Pseudo;
use crate::page::Page;
use crate::snapshot::NodeId;
use crate::style::FontStyle;

/// The `<p>` siblings after `n`, in order.
fn later_paragraphs<'p>(page: &'p Page<'_>, n: NodeId) -> impl Iterator<Item = NodeId> + 'p {
    let snap = page.snapshot();
    let mut kids = snap
        .parent(n)
        .into_iter()
        .flat_map(move |p| snap.children(p));
    kids.by_ref().find(|&c| c == n);
    kids.filter(move |&c| snap.is_html(c, "p"))
}

fn has_text(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    Ok(!subtree_text(page, n)?.is_empty())
}

/// `textContent` with white space collapsed: rendered or not (observed: a hidden next
/// paragraph still counts).
fn all_text(page: &Page<'_>, n: NodeId) -> String {
    let mut s = String::new();
    text_content(page, n, &mut s);
    collapse_whitespace(&s)
}

/// Runs of sentence punctuation: `One. Two` has one, `One. Two.` two, `One... Two?!` two.
/// `…`, `。` and full-width marks are not counted (observed).
fn sentence_marks(text: &str) -> usize {
    let mut runs = 0;
    let mut in_run = false;
    for ch in text.chars() {
        let mark = matches!(ch, '.' | '!' | '?' | ':' | ';');
        if mark && !in_run {
            runs += 1;
        }
        in_run = mark;
    }
    runs
}

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    if !snap.is_html(n, "p") || snap.attr(n, "role").is_some() || !has_text(page, n)? {
        return Ok(false);
    }
    if sentence_marks(&all_text(page, n)) > 1 {
        return Ok(false);
    }
    if is_hidden_for_everyone(page, n)? {
        return Ok(false);
    }
    Ok(later_paragraphs(page, n).any(|p| !all_text(page, p).is_empty()))
}

/// The deepest element that alone holds `p`'s text: descend while no direct text is
/// non-blank and exactly one element child has text.
fn styled_node(page: &Page<'_>, p: NodeId) -> Result<NodeId, CheckError> {
    let snap = page.snapshot();
    let mut cur = p;
    loop {
        let kids: Vec<NodeId> = snap.children(cur).collect();
        if kids
            .iter()
            .any(|&c| !snap.is_element(c) && !snap.text(c).trim().is_empty())
        {
            return Ok(cur);
        }
        let mut texted = Vec::new();
        for &c in kids.iter().filter(|&&c| snap.is_element(c)) {
            if has_text(page, c)? {
                texted.push(c);
            }
        }
        match texted.as_slice() {
            [only] => cur = *only,
            _ => return Ok(cur),
        }
    }
}

struct Styling {
    weight: f64,
    italic: bool,
    size: f64,
}

fn styling(page: &Page<'_>, p: NodeId) -> Result<Styling, CheckError> {
    let s = page.style(styled_node(page, p)?, Pseudo::None)?;
    let px = s
        .font_size
        .strip_suffix("px")
        .and_then(|v| v.trim().parse::<f64>().ok())
        .ok_or_else(|| CheckError::new("TypeError", "p-as-heading: font-size is not in px"))?;
    Ok(Styling {
        weight: s.font_weight,
        italic: s.font_style == FontStyle::Italic,
        size: libm::floor(px),
    })
}

fn number(options: &CheckOptions, key: &str) -> Result<f64, CheckError> {
    options
        .get(key)
        .and_then(serde_json::Value::as_f64)
        .ok_or_else(|| CheckError::bad_options("p-as-heading", "lengths are numbers"))
}

fn margin_met(m: &serde_json::Value, c: &Styling, n: &Styling) -> Result<bool, CheckError> {
    let bad = || CheckError::bad_options("p-as-heading", "a margin names numbers and booleans");
    let obj = m.as_object().ok_or_else(bad)?;
    let mut met = !obj.is_empty();
    for (k, v) in obj {
        met &= match k.as_str() {
            "weight" => c.weight - n.weight > v.as_f64().ok_or_else(bad)?,
            "italic" => !v.as_bool().ok_or_else(bad)? || (c.italic && !n.italic),
            "size" => n.size > 0.0 && c.size / n.size > v.as_f64().ok_or_else(bad)?,
            _ => return Err(bad()),
        };
    }
    Ok(met)
}

fn p_as_heading(
    page: &Page<'_>,
    n: NodeId,
    options: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    let next = later_paragraphs(page, n)
        .next()
        .ok_or_else(|| CheckError::new("Error", "p-as-heading: no later paragraph"))?;
    let (c, other) = (styling(page, n)?, styling(page, next)?);
    let margins = options
        .get("margins")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| CheckError::bad_options("p-as-heading", "margins is a list"))?;
    let mut styled = false;
    for m in margins {
        styled |= margin_met(m, &c, &other)?;
    }
    if !styled {
        return Ok(CheckOutcome::bare(Tri::True));
    }
    let len = |x: NodeId| all_text(page, x).chars().count() as f64;
    let ratio = len(n) / len(next);
    let quoted = page
        .snapshot()
        .ancestors(n)
        .any(|a| page.snapshot().is_html(a, "blockquote"));
    Ok(CheckOutcome::bare(
        if ratio > number(options, "passLength")? {
            Tri::True
        } else if ratio <= number(options, "failLength")? && !quoted {
            Tri::False
        } else {
            Tri::Undefined
        },
    ))
}

pub const P_AS_HEADING: Check = Check {
    id: "p-as-heading",
    evaluate: p_as_heading,
};

pub const RULE: Rule = Rule {
    id: "p-as-heading",
    applies,
    checks: &[P_AS_HEADING],
    after: None,
};

#[cfg(test)]
mod tests {
    use super::sentence_marks;

    #[test]
    fn counts_runs_of_sentence_marks() {
        assert_eq!(sentence_marks("Heading"), 0);
        assert_eq!(sentence_marks("One. Two"), 1);
        assert_eq!(sentence_marks("One. Two."), 2);
        assert_eq!(sentence_marks("One... Two?!"), 2);
        assert_eq!(sentence_marks("Meet at 10:30; today"), 2);
        assert_eq!(sentence_marks("One. . Two"), 2);
        assert_eq!(
            sentence_marks("One\u{2026} Two\u{3002} Three\u{ff01}, four"),
            0
        );
    }
}
