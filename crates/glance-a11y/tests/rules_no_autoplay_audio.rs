//! no-autoplay-audio over hand-built snapshots with recorded media state
//! (docs/spec/rules-structure-media-media.md).

mod support;

use glance_a11y::host::MediaState;
use support::rule_pages::{check_page, check_page_with};
use support::{Builder, ReplayHost};

fn audio(
    attrs: &'static [(&'static str, &'static str)],
    duration: f64,
    src: &'static str,
) -> String {
    check_page(
        "no-autoplay-audio",
        move |b: &mut Builder, body, host: &mut ReplayHost| {
            let a = b.el(Some(body), "audio", attrs);
            let state = MediaState {
                duration,
                paused: false,
                current_src: src.to_string(),
            };
            host.media.insert(a.0, state);
        },
    )
    .0
}

const W: &str = "http://main.test/media/tone.wav";

#[test]
fn applicability() {
    assert_eq!(audio(&[("autoplay", "")], 5.0, ""), "inapplicable");
    assert_eq!(audio(&[("src", W)], 5.0, W), "inapplicable");
    assert_eq!(
        audio(&[("autoplay", ""), ("src", W), ("muted", "")], 5.0, W),
        "inapplicable"
    );
    assert_eq!(
        audio(&[("autoplay", ""), ("src", W), ("paused", "")], 5.0, W),
        "inapplicable"
    );
    let (r, _) = check_page("no-autoplay-audio", |b, body, host| {
        let a = b.el(Some(body), "audio", &[("autoplay", "")]);
        b.el(Some(a), "source", &[("src", W)]);
        let state = MediaState {
            duration: 2.0,
            paused: false,
            current_src: W.to_string(),
        };
        host.media.insert(a.0, state);
    });
    assert_eq!(r, "passed");
}

#[test]
fn durations() {
    let auto: &[(&str, &str)] = &[("autoplay", ""), ("src", W)];
    assert_eq!(audio(auto, 5.0, W), "cantTell");
    assert_eq!(audio(auto, 3.0, W), "passed");
    assert_eq!(audio(auto, f64::NAN, W), "cantTell");
    assert_eq!(audio(auto, f64::INFINITY, W), "cantTell");
    assert_eq!(
        audio(auto, 5.0, "http://main.test/media/tone.wav#t=0,2"),
        "passed"
    );
    assert_eq!(
        audio(auto, 5.0, "http://main.test/media/tone.wav#t=3"),
        "passed"
    );
    assert_eq!(
        audio(auto, 5.0, "http://main.test/media/tone.wav#t=npt:0:01,0:05"),
        "cantTell"
    );
    let looped: &[(&str, &str)] = &[("autoplay", ""), ("src", W), ("loop", "")];
    assert_eq!(audio(looped, 2.0, W), "cantTell");
    let controls: &[(&str, &str)] = &[("autoplay", ""), ("src", W), ("controls", "")];
    assert_eq!(audio(controls, 50.0, W), "passed");
}

#[test]
fn allowed_duration_option() {
    let (r, _) = check_page_with(
        "no-autoplay-audio",
        |b, body, host| {
            let a = b.el(Some(body), "audio", &[("autoplay", ""), ("src", W)]);
            let state = MediaState {
                duration: 5.0,
                paused: false,
                current_src: W.to_string(),
            };
            host.media.insert(a.0, state);
        },
        |o| {
            let c = o.checks.get_mut("no-autoplay-audio").unwrap();
            c.options = serde_json::json!({"allowedDuration": 10});
        },
    );
    assert_eq!(r, "passed");
}
