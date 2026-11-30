//! meta-refresh: no timed refresh or redirect the user cannot control (WCAG 2.2.1). Applies to
//! `<meta http-equiv="refresh" content>` anywhere in the page (`http-equiv` compared exactly).
//! any: meta-refresh. The delay is the leading number of `content` (see [`redirect_delay`]). The check passes
//! when there is no valid delay, when the delay is at most `minDelay`, or when `maxDelay` is a
//! number and the delay exceeds it; `false` disables either bound. Data `{"redirectDelay": n}`
//! whenever a delay was read, null otherwise.

use serde_json::{Value, json};

use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    Ok(snap.is_html(n, "meta")
        && snap.attr(n, "http-equiv") == Some("refresh")
        && snap.attr(n, "content").is_some())
}

/// The delay in seconds: after leading white space, ASCII digits with an optional `.` and
/// fraction, followed by the end, white space, `;` or `,` (observed: `5.` and `5 url=/x` are
/// delays, `5abc` and `-1` are not).
pub fn redirect_delay(content: &str) -> Option<f64> {
    let s = content.trim_start();
    let int = s.bytes().take_while(u8::is_ascii_digit).count();
    let rest = &s[int..];
    let frac = rest
        .strip_prefix('.')
        .map_or(0, |r| 1 + r.bytes().take_while(u8::is_ascii_digit).count());
    let end = int + frac;
    let next = s[end..].chars().next();
    let ends = next.is_none_or(|c| c.is_whitespace() || c == ';' || c == ',');
    (int > 0 && ends).then(|| s[..end].trim_end_matches('.').parse().ok())?
}

/// A bound option: a number; `false` or absent for none (observed: configuring only
/// `maxDelay` leaves no lower bound).
fn bound(options: &CheckOptions, key: &str) -> Result<Option<f64>, CheckError> {
    match options.get(key) {
        None | Some(Value::Bool(false)) => Ok(None),
        Some(v) => v
            .as_f64()
            .map(Some)
            .ok_or_else(|| CheckError::bad_options("meta-refresh", "bounds are numbers or false")),
    }
}

fn meta_refresh(
    page: &Page<'_>,
    n: NodeId,
    options: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    let (min, max) = (bound(options, "minDelay")?, bound(options, "maxDelay")?);
    let content = page.snapshot().attr(n, "content").unwrap_or_default();
    let Some(delay) = redirect_delay(content) else {
        return Ok(CheckOutcome::bare(Tri::True));
    };
    let pass = min.is_some_and(|m| delay <= m) || max.is_some_and(|m| delay > m);
    Ok(CheckOutcome::with_data(
        if pass { Tri::True } else { Tri::False },
        json!({ "redirectDelay": delay }),
    ))
}

pub const RULE: Rule = Rule {
    id: "meta-refresh",
    applies,
    checks: &[Check {
        id: "meta-refresh",
        evaluate: meta_refresh,
    }],
    after: None,
};
