//! blink over hand-built snapshots (docs/spec/rules-structure-media-lists-text.md).

mod support;

use glance_a11y::RunOptions;
use glance_a11y::snapshot::NodeId;
use serde_json::{Value, json};
use support::replay::{rect, style};
use support::{ReplayHost, page};

fn run(snap: &glance_a11y::snapshot::Snapshot, host: &mut ReplayHost) -> Value {
    let opts = RunOptions::for_rules(&["blink"]).unwrap();
    let out = glance_a11y::run(snap, host, &opts).unwrap();
    serde_json::from_str::<Value>(&out.to_json().unwrap()).unwrap()["rules"][0].clone()
}

fn one_blink(attrs: &[(&str, &str)]) -> (glance_a11y::snapshot::Snapshot, NodeId) {
    let (mut b, body) = page(Some("en"));
    let blink = b.el(Some(body), "blink", attrs);
    b.text(blink, "Hi");
    (b.build(), blink)
}

#[test]
fn visible_blink_fails_with_is_on_screen_in_none() {
    let (snap, _) = one_blink(&[("aria-hidden", "true")]);
    let r = run(&snap, &mut ReplayHost::new().with_default_style());
    assert_eq!(r["result"], "failed");
    let node = &r["violations"][0];
    assert_eq!(node["target"], json!(["blink"]));
    assert_eq!(
        node["none"],
        json!([{"id": "is-on-screen", "impact": "serious", "data": null, "related": []}])
    );
    assert_eq!(node["any"], json!([]));
}

#[test]
fn hidden_blinks_pass() {
    let (snap, blink) = one_blink(&[]);
    let mut host = ReplayHost::new().with_default_style();
    host.styles.insert(blink.0, style(&[("display", "none")]));
    assert_eq!(run(&snap, &mut host)["result"], "passed");

    let mut host = ReplayHost::new().with_default_style();
    host.styles.insert(2, style(&[("display", "none")]));
    assert_eq!(
        run(&snap, &mut host)["result"],
        "passed",
        "hidden body hides the blink"
    );

    let mut host = ReplayHost::new().with_default_style();
    host.boxes.insert(blink.0, rect(-9999.0, 8.0, 20.0, 18.0));
    assert_eq!(
        run(&snap, &mut host)["result"],
        "passed",
        "off the left edge"
    );
}

#[test]
fn empty_inline_blink_with_a_line_box_fails() {
    let (snap, blink) = one_blink(&[]);
    let mut host = ReplayHost::new().with_default_style();
    host.boxes.insert(blink.0, rect(8.0, 8.0, 0.0, 18.0));
    assert_eq!(run(&snap, &mut host)["result"], "failed");
}

#[test]
fn empty_blink_with_a_zero_box_still_fails() {
    // Chromium reports an empty inline element as a 0x0 box; the reference still fails it.
    let (snap, blink) = one_blink(&[]);
    let mut host = ReplayHost::new().with_default_style();
    host.boxes.insert(blink.0, rect(8.0, 8.0, 0.0, 0.0));
    assert_eq!(run(&snap, &mut host)["result"], "failed");
}

#[test]
fn no_blink_is_inapplicable_and_needs_no_host() {
    let (b, _) = page(Some("en"));
    let mut host = ReplayHost::new();
    assert_eq!(run(&b.build(), &mut host)["result"], "inapplicable");
    assert_eq!(host.calls, 0);
}

#[test]
fn a_host_failure_becomes_the_rule_error() {
    let (snap, _) = one_blink(&[]);
    let r = run(&snap, &mut ReplayHost::new());
    assert_eq!(r["result"], "cantTell");
    assert_eq!(r["error"]["method"], "is-on-screen#evaluate");
    assert!(r["error"]["message"].as_str().unwrap().contains("styles"));
    assert_eq!(r["incomplete"][0]["none"][0]["id"], "error-occurred");
}
