//! marquee, duplicate-id-aria, video-caption and audio-caption over hand-built snapshots
//! (docs/spec/rules-structure-media-lists-text.md, rules-structure-media-media.md).

mod support;

use glance_a11y::snapshot::NodeId;
use serde_json::json;
use support::Builder;
use support::replay::{rect, style};
use support::rule_pages::check_page;

#[test]
fn marquee_is_on_screen() {
    let run = |w: f64, h: f64| {
        check_page("marquee", move |b: &mut Builder, body: NodeId, host| {
            let m = b.el(Some(body), "marquee", &[]);
            host.styles.insert(
                m.0,
                style(&[
                    ("display", "inline-block"),
                    ("overflow-x", "hidden"),
                    ("overflow-y", "hidden"),
                ]),
            );
            for n in 0..3 {
                host.boxes.insert(n, rect(0.0, 0.0, 1264.0, 900.0));
            }
            host.boxes.insert(m.0, rect(8.0, 8.0, w, h));
        })
        .0
    };
    assert_eq!(run(1264.0, 20.0), "failed");
    assert_eq!(
        run(1264.0, 0.0),
        "passed",
        "an empty marquee clips itself away"
    );
}

#[test]
fn duplicate_id_aria_cases() {
    let (r, n) = check_page("duplicate-id-aria", |b, body, _| {
        b.el(Some(body), "span", &[("id", "a")]);
        b.el(Some(body), "span", &[("id", "b")]);
        b.el(Some(body), "span", &[("id", "b")]);
        b.el(Some(body), "span", &[("id", "b")]);
        b.el(Some(body), "span", &[("id", "c")]);
        b.el(Some(body), "span", &[("id", "c")]);
        b.el(Some(body), "button", &[("aria-describedby", "a b")]);
    });
    assert_eq!(r, "cantTell");
    assert_eq!(
        n.len(),
        2,
        "one node per referenced id; #c is not referenced"
    );
    assert_eq!(
        (n[0].group.as_str(), n[0].data("duplicate-id-aria")),
        ("passes", json!("a"))
    );
    assert_eq!(
        (n[1].group.as_str(), n[1].data("duplicate-id-aria")),
        ("incomplete", json!("b"))
    );
    assert_eq!(n[1].related("duplicate-id-aria"), 2);
    let (r, _) = check_page("duplicate-id-aria", |b, body, _| {
        b.el(Some(body), "label", &[("for", "i")]);
        b.el(Some(body), "input", &[("id", "i")]);
        b.el(Some(body), "input", &[("id", "i")]);
    });
    assert_eq!(r, "cantTell");
}

#[test]
fn caption_cases() {
    let media = |tag: &'static str, kind: Option<&'static str>, nested: bool| {
        check_page(&format!("{tag}-caption"), move |b, body, _| {
            let m = b.el(Some(body), tag, &[("src", "v")]);
            let p = if nested { b.el(Some(m), "div", &[]) } else { m };
            if let Some(k) = kind {
                b.el(Some(p), "track", &[("kind", k)]);
            }
        })
    };
    let (r, n) = media("video", None, false);
    assert_eq!((r.as_str(), n[0].ids()), ("cantTell", vec!["caption"]));
    assert_eq!(media("video", Some("captions"), false).0, "passed");
    assert_eq!(media("video", Some("CAPTIONS"), true).0, "passed");
    assert_eq!(media("video", Some("subtitles"), false).0, "cantTell");
    assert_eq!(media("audio", Some("descriptions"), false).0, "cantTell");
    let (r, _) = check_page("audio-caption", |b, body, h| {
        let a = b.el(Some(body), "audio", &[]);
        h.styles.insert(a.0, style(&[("display", "none")]));
    });
    assert_eq!(r, "cantTell", "audio applies hidden or not");
}
