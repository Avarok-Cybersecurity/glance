//! frame-title, frame-title-unique and the core of frame-focusable-content over hand-built
//! snapshots (docs/spec/rules-structure-media-images.md).

mod support;

use glance_a11y::engine::rule::Tri;
use glance_a11y::rules::frames::frame_focusable_content::{applies_in, frame_focusable_content};
use glance_a11y::snapshot::NodeId;
use serde_json::{Value, json};
use support::rule_pages::{check_page, check_page_with};
use support::{Builder, ReplayHost, page, with_page};

fn frame(b: &mut Builder, body: NodeId, attrs: &[(&str, &str)]) -> NodeId {
    let mut all = vec![("src", "about:blank")];
    all.extend_from_slice(attrs);
    b.el(Some(body), "iframe", &all)
}

#[test]
fn frame_title_cases() {
    let (r, n) = check_page("frame-title", |b, body, _| {
        frame(b, body, &[("title", "Map")]);
    });
    assert_eq!(
        (r.as_str(), n[0].ids()),
        ("passed", vec!["non-empty-title"])
    );
    let (r, _) = check_page("frame-title", |b, body, _| {
        frame(b, body, &[("name", "map")]);
    });
    assert_eq!(r, "failed");
    let (r, n) = check_page("frame-title", |b, body, _| {
        frame(b, body, &[("role", "none")]);
    });
    assert_eq!(
        (r.as_str(), n[0].ids()),
        ("passed", vec!["presentational-role"])
    );
    let (r, n) = check_page("frame-title", |b, body, _| {
        frame(b, body, &[("role", "presentation"), ("title", "")]);
    });
    assert_eq!(r, "failed");
    let iframe = json!({"messageKey": "iframe", "nodeName": "iframe"});
    assert_eq!(n[0].data("presentational-role"), iframe);
    let (_, n) = check_page("frame-title", |b, body, _| {
        frame(b, body, &[("role", "presentation"), ("title", "A")]);
    });
    assert_eq!(n[0].ids(), vec!["non-empty-title"]);
    let (r, _) = check_page("frame-title", |b, body, _| {
        frame(b, body, &[("tabindex", "-1")]);
    });
    assert_eq!(r, "inapplicable");
    let (r, _) = check_page("frame-title", |b, body, _| {
        frame(b, body, &[("aria-hidden", "true")]);
    });
    assert_eq!(r, "inapplicable");
}

#[test]
fn frame_title_unique_cases() {
    let (r, n) = check_page("frame-title-unique", |b, body, _| {
        frame(b, body, &[("title", "Map A")]);
        frame(b, body, &[("title", " map  a ")]);
    });
    // Grouping by title is the after step at finish (js/src/frames/builtin-after.ts).
    assert_eq!(r, "passed");
    assert_eq!(n.len(), 2);
    assert_eq!(n[0].data("unique-frame-title"), json!("map a"));
    let (r, _) = check_page("frame-title-unique", |b, body, _| {
        frame(b, body, &[("title", "A")]);
        frame(b, body, &[("title", "B")]);
    });
    assert_eq!(r, "passed");
    let (r, _) = check_page("frame-title-unique", |b, body, _| {
        frame(b, body, &[("title", "A")]);
        frame(b, body, &[("title", "A"), ("aria-hidden", "true")]);
    });
    assert_eq!(r, "passed");
    let (r, _) = check_page("frame-title-unique", |b, body, _| {
        frame(b, body, &[("title", " ")]);
        frame(b, body, &[("aria-label", "A")]);
    });
    assert_eq!(r, "inapplicable");
}

/// Runs the frame-focusable-content core over a document built by `build`, as if every host
/// frame were in the focus order (`hosts_focusable`) or not.
fn focusable_content(
    hosts_focusable: bool,
    build: impl FnOnce(&mut Builder, NodeId),
) -> (bool, Option<Tri>) {
    let (mut b, body) = page(Some("en"));
    build(&mut b, body);
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    let html = NodeId(0);
    with_page(&snap, &mut host, |p| {
        let applies = applies_in(p, html, hosts_focusable);
        let result = applies.then(|| {
            frame_focusable_content(p, html, &Value::Null)
                .unwrap()
                .result
        });
        (applies, result)
    })
}

#[test]
fn frame_focusable_content_core() {
    let link = |b: &mut Builder, body: NodeId| {
        let a = b.el(Some(body), "a", &[("href", "#x")]);
        b.text(a, "x");
    };
    assert_eq!(focusable_content(true, link), (false, None));
    assert_eq!(focusable_content(false, link), (true, Some(Tri::False)));
    let quiet = |b: &mut Builder, body: NodeId| {
        let a = b.el(Some(body), "a", &[("href", "#x"), ("tabindex", "-1")]);
        b.text(a, "x");
        b.el(Some(body), "button", &[("disabled", "")]);
        b.el(Some(body), "p", &[]);
    };
    assert_eq!(focusable_content(false, quiet), (true, Some(Tri::True)));
    let nested = |b: &mut Builder, body: NodeId| {
        frame(b, body, &[]);
    };
    assert_eq!(focusable_content(false, nested), (true, Some(Tri::True)));
}

#[test]
fn frame_focusable_content_follows_the_run() {
    let link = |b: &mut Builder, body: NodeId, _: &mut support::ReplayHost| {
        let a = b.el(Some(body), "a", &[("href", "#x")]);
        b.text(a, "x");
    };
    let (r, _) = check_page("frame-focusable-content", link);
    assert_eq!(r, "inapplicable");
    let (r, n) = check_page_with("frame-focusable-content", link, |o| {
        o.initiator = false;
        o.in_focus_order = false;
    });
    assert_eq!((r.as_str(), n.len()), ("failed", 1));
    let (r, _) = check_page_with("frame-focusable-content", link, |o| {
        o.initiator = false;
        o.in_focus_order = false;
        o.host_shown = false;
    });
    assert_eq!(r, "inapplicable");
}

#[test]
fn bypass_applies_in_frames_without_links() {
    let (r, _) = check_page("bypass", |b, body, _| {
        b.el(Some(body), "p", &[]);
    });
    assert_eq!(r, "inapplicable");
    let (r, _) = check_page_with(
        "bypass",
        |b, body, _| {
            b.el(Some(body), "p", &[]);
        },
        |o| o.initiator = false,
    );
    assert_eq!(r, "cantTell");
}
