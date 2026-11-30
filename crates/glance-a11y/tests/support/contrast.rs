//! color-contrast fixtures shared by the color-contrast test files: a run of the one rule and
//! a page with one paragraph of text.

use glance_a11y::RunOptions;
use glance_a11y::snapshot::{NodeId, Snapshot};
use serde_json::Value;

use super::replay::{rect, style};
use super::{ReplayHost, page};

pub fn run(snap: &Snapshot, host: &mut ReplayHost) -> Value {
    let opts = RunOptions::for_rules(&["color-contrast"]).unwrap();
    let out = glance_a11y::run(snap, host, &opts).unwrap();
    serde_json::from_str::<Value>(&out.to_json().unwrap()).unwrap()["rules"][0].clone()
}

/// The default test style, with pseudo-elements that generate nothing.
pub fn contrast_host() -> ReplayHost {
    let mut host = ReplayHost::new().with_default_style();
    host.pseudo_style = Some(style(&[("content", "none")]));
    host.styles.insert(1, style(&[("display", "none")]));
    host
}

/// `<body><p>Some text</p></body>`, the paragraph's text box at (8, 8, 80, 18).
pub fn one_p() -> (Snapshot, NodeId, ReplayHost) {
    let (mut b, body) = page(Some("en"));
    let p = b.el(Some(body), "p", &[]);
    let t = b.text(p, "Some text");
    let mut host = contrast_host();
    host.rects.insert(t.0, vec![rect(8.0, 8.0, 80.0, 18.0)]);
    host.boxes.insert(0, rect(0.0, 0.0, 1280.0, 900.0));
    host.boxes.insert(2, rect(0.0, 0.0, 1280.0, 900.0));
    (b.build(), p, host)
}
