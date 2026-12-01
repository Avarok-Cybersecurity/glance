//! meta-viewport: no `<meta name="viewport">` stops the user from zooming (WCAG 1.4.4). Applies
//! to every `meta` element with `name="viewport"` (case-sensitive), in head or body.
//! Check `meta-viewport`, option `scaleMinimum`: `content` is split into `key=value` pairs at
//! commas and semicolons; a pair's value ends at a second `=`; keys and values are lower-cased
//! and trimmed. In source order, the
//! first pair that fails, with the pair as data (`"key=value"`): a non-empty `user-scalable`
//! whose number lies strictly between -1 and 1 or that has none, or a non-empty `maximum-scale`
//! from 0 up to below `scaleMinimum` or with no number (negative values pass). Values read as
//! numbers with `device-width`/`device-height` 10; `user-scalable` also takes `yes` and `no`
//! (observed).

use alloc::format;
use alloc::string::String;
use serde_json::Value;

use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    Ok(snap.is_html(n, "meta") && snap.attr(n, "name") == Some("viewport"))
}

/// The leading number of a value as `parseFloat` reads it; `None` when it starts with none.
pub fn leading_number(v: &str) -> Option<f64> {
    let s = v.trim_start();
    let b = s.as_bytes();
    let mut end = 0;
    if matches!(b.first(), Some(b'+' | b'-')) {
        end = 1;
    }
    let digits = |from: usize| b[from..].iter().take_while(|c| c.is_ascii_digit()).count();
    let int = digits(end);
    end += int;
    let mut frac = 0;
    if b.get(end) == Some(&b'.') {
        frac = digits(end + 1);
        if frac > 0 || int > 0 {
            end += 1 + frac;
        }
    }
    if int == 0 && frac == 0 {
        return None;
    }
    if matches!(b.get(end), Some(b'e' | b'E')) {
        let sign = usize::from(matches!(b.get(end + 1), Some(b'+' | b'-')));
        let exp = digits(end + 1 + sign);
        if exp > 0 {
            end += 1 + sign + exp;
        }
    }
    s[..end].parse().ok()
}

/// A viewport value as a number: `device-width` and `device-height` are 10, otherwise the
/// leading number (observed). `yes` and `no` count only for `user-scalable`.
fn viewport_number(v: &str) -> Option<f64> {
    match v {
        "device-width" | "device-height" => Some(10.0),
        _ => leading_number(v),
    }
}

/// The first pair of `content` that locks zooming, as `key=value`. With no `scale_minimum`
/// no number is below it (a JS comparison with `undefined`).
pub fn offending_pair(content: &str, scale_minimum: Option<f64>) -> Option<String> {
    for pair in content.split([',', ';']) {
        let Some((k, v)) = pair.split_once('=') else {
            continue;
        };
        let key = k.trim().to_ascii_lowercase();
        let value = v
            .split('=')
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        let bad = match key.as_str() {
            "user-scalable" if !value.is_empty() => match value.as_str() {
                "yes" => false,
                "no" => true,
                v => viewport_number(v).is_none_or(|x| x.abs() < 1.0),
            },
            "maximum-scale" if !value.is_empty() => match viewport_number(&value) {
                None => true,
                Some(x) => x >= 0.0 && scale_minimum.is_some_and(|m| x < m),
            },
            _ => false,
        };
        if bad {
            return Some(format!("{key}={value}"));
        }
    }
    None
}

fn meta_viewport(
    page: &Page<'_>,
    n: NodeId,
    options: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    let min = match options.get("scaleMinimum") {
        None => None,
        Some(v) => Some(v.as_f64().ok_or_else(|| {
            CheckError::bad_options("meta-viewport", "`scaleMinimum` must be a number")
        })?),
    };
    let content = page.snapshot().attr(n, "content").unwrap_or("");
    Ok(match offending_pair(content, min) {
        Some(pair) => CheckOutcome::with_data(Tri::False, Value::String(pair)),
        None => CheckOutcome::bare(Tri::True),
    })
}

pub const RULE: Rule = Rule {
    id: "meta-viewport",
    applies,
    checks: &[Check {
        id: "meta-viewport",
        evaluate: meta_viewport,
    }],
    after: None,
};
