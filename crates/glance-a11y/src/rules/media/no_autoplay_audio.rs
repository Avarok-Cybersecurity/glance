//! no-autoplay-audio: media that plays sound on its own stops within a few seconds or offers a
//! control (WCAG 1.4.2). Applies to `<audio>` and `<video>` with `autoplay`, a source (`src` or
//! a `<source>` child), no `muted` and no `paused` attribute. all: no-autoplay-audio, which
//! passes with `controls`, or when the playable duration is at most option `allowedDuration`
//! seconds: the media's duration, or the span of a `#t=start,end` media fragment on the chosen
//! source. `loop` makes any duration unbounded. Otherwise, or when the duration is unknown,
//! the check cannot tell (it never fails). Needs media metadata, which the run preloads.
//! Data null.

use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    if !(snap.is_html(n, "audio") || snap.is_html(n, "video")) {
        return Ok(false);
    }
    let has = |a: &str| snap.attr(n, a).is_some();
    let sourced = has("src") || snap.children(n).any(|c| snap.is_html(c, "source"));
    Ok(has("autoplay") && sourced && !has("muted") && !has("paused"))
}

/// One media-fragment time: seconds, optionally `npt:`-prefixed, or `h:mm:ss` / `mm:ss`.
fn seconds(t: &str) -> Option<f64> {
    let t = t.strip_prefix("npt:").unwrap_or(t);
    t.split(':').try_fold(0.0, |acc, part| {
        part.parse::<f64>().ok().map(|v| acc * 60.0 + v)
    })
}

/// The `t=` temporal fragment of `url` as `(start, end)`; an absent part is `None`.
fn fragment(url: &str) -> Option<(Option<f64>, Option<f64>)> {
    let (_, frag) = url.split_once('#')?;
    let t = frag.split('&').find_map(|p| p.strip_prefix("t="))?;
    let (start, end) = t.split_once(',').unwrap_or((t, ""));
    let part = |s: &str| if s.is_empty() { None } else { seconds(s) };
    Some((part(start), part(end)))
}

/// Seconds the media plays for: the fragment's span, else the duration from the start.
fn playable(duration: f64, current_src: &str) -> f64 {
    match fragment(current_src) {
        Some((start, Some(end))) => end - start.unwrap_or(0.0),
        Some((Some(start), None)) => duration - start,
        _ => duration,
    }
}

fn no_autoplay_audio(
    page: &Page<'_>,
    n: NodeId,
    options: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    let snap = page.snapshot();
    if snap.attr(n, "controls").is_some() {
        return Ok(CheckOutcome::bare(Tri::True));
    }
    let allowed = options
        .get("allowedDuration")
        .and_then(serde_json::Value::as_f64)
        .ok_or_else(|| {
            CheckError::bad_options("no-autoplay-audio", "allowedDuration is a number")
        })?;
    if snap.attr(n, "loop").is_some() {
        return Ok(CheckOutcome::bare(Tri::Undefined));
    }
    let m = page.media(n)?;
    let span = playable(m.duration, &m.current_src);
    Ok(CheckOutcome::bare(if span.is_finite() && span <= allowed {
        Tri::True
    } else {
        Tri::Undefined
    }))
}

pub const RULE: Rule = Rule {
    id: "no-autoplay-audio",
    applies,
    checks: &[Check {
        id: "no-autoplay-audio",
        evaluate: no_autoplay_audio,
    }],
    after: None,
};
