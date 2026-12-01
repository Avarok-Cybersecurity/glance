//! p-as-heading: a styled paragraph is not standing in for a heading (WCAG 1.3.1;
//! experimental). Applies to a `<p>` in the accessibility tree without a `role` attribute whose `textContent` is
//! not blank and holds at most one run of sentence punctuation (`.`, `!`, `?`, `:`, `;`; a second
//! run makes it prose, not a heading), and that has a later `<p>` sibling with text (other
//! elements may stand between). all: p-as-heading compares it with its next `<p>` sibling, text
//! or not (an empty one gives an infinite length ratio). Each margin of option `margins` names some of `weight` (font-weight difference,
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
use crate::facts::at::is_hidden_for_at;
use crate::facts::name::{collapse_whitespace, subtree_text, text_content};
use crate::host::Pseudo;
use crate::page::Page;
use crate::snapshot::NodeId;
use crate::style::FontStyle;

/// The `<p>` siblings after (`forward`) or before `n`, nearest first.
fn p_siblings(page: &Page<'_>, n: NodeId, forward: bool) -> Vec<NodeId> {
    let snap = page.snapshot();
    let Some(parent) = snap.parent(n) else {
        return Vec::new();
    };
    let kids: Vec<NodeId> = snap.children(parent).collect();
    let at = kids.iter().position(|&c| c == n).unwrap_or(0);
    let side: Vec<NodeId> = if forward {
        kids[at + 1..].to_vec()
    } else {
        kids[..at].iter().rev().copied().collect()
    };
    side.into_iter().filter(|&c| snap.is_html(c, "p")).collect()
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

/// Maximal runs of sentence punctuation in `text` (observed set; `,` and `…` are not in it).
fn punctuation_runs(text: &str) -> usize {
    let is_stop = |c: char| matches!(c, '.' | '!' | '?' | ':' | ';');
    let mut runs = 0;
    let mut prev = false;
    for c in text.chars() {
        let stop = is_stop(c);
        runs += usize::from(stop && !prev);
        prev = stop;
    }
    runs
}

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    if !snap.is_html(n, "p") || snap.attr(n, "role").is_some() {
        return Ok(false);
    }
    let text = all_text(page, n);
    if text.is_empty() || punctuation_runs(&text) > 1 || is_hidden_for_at(page, n)? {
        return Ok(false);
    }
    Ok(p_siblings(page, n, true)
        .into_iter()
        .any(|next| !all_text(page, next).is_empty()))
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
    let s = page.style(styled_node(page, p)?, Pseudo::None);
    let px = s
        .font_size()?
        .strip_suffix("px")
        .and_then(|v| v.trim().parse::<f64>().ok())
        .ok_or_else(|| CheckError::new("TypeError", "p-as-heading: font-size is not in px"))?;
    Ok(Styling {
        weight: s.font_weight()?,
        italic: s.font_style()? == FontStyle::Italic,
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

/// Whether any margin of option `margins` sets candidate `c` apart from paragraph `other`.
fn any_margin(options: &CheckOptions, c: &Styling, other: &Styling) -> Result<bool, CheckError> {
    let margins = options
        .get("margins")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| CheckError::bad_options("p-as-heading", "margins is a list"))?;
    let mut met = false;
    for m in margins {
        met |= margin_met(m, c, other)?;
    }
    Ok(met)
}

fn p_as_heading(
    page: &Page<'_>,
    n: NodeId,
    options: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    let next = *p_siblings(page, n, true)
        .first()
        .ok_or_else(|| CheckError::new("Error", "p-as-heading: no next paragraph"))?;
    let c = styling(page, n)?;
    if !any_margin(options, &c, &styling(page, next)?)? {
        return Ok(CheckOutcome::bare(Tri::True));
    }
    let len = |x: NodeId| all_text(page, x).chars().count() as f64;
    let ratio = len(n) / len(next);
    if ratio > number(options, "passLength")? {
        return Ok(CheckOutcome::bare(Tri::True));
    }
    if ratio > number(options, "failLength")? {
        return Ok(CheckOutcome::bare(Tri::Undefined));
    }
    let quoted = page
        .snapshot()
        .ancestors(n)
        .any(|a| page.snapshot().is_html(a, "blockquote"));
    let like_prev = match p_siblings(page, n, false).first() {
        Some(&prev) => !any_margin(options, &c, &styling(page, prev)?)?,
        None => false,
    };
    Ok(CheckOutcome::bare(if quoted || like_prev {
        Tri::Undefined
    } else {
        Tri::False
    }))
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
    use super::punctuation_runs;

    #[test]
    fn counts_runs_of_sentence_punctuation() {
        assert_eq!(punctuation_runs("Heading"), 0);
        assert_eq!(punctuation_runs("One. Two"), 1);
        assert_eq!(punctuation_runs("One. Two."), 2);
        assert_eq!(punctuation_runs("One... Two?!"), 2);
        assert_eq!(punctuation_runs("Meet at 10:30; today"), 2);
        assert_eq!(punctuation_runs("One. . Two"), 2);
        assert_eq!(
            punctuation_runs("One\u{2026} Two\u{3002} Three\u{ff01}, four"),
            0
        );
    }
}
