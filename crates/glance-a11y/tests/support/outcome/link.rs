//! link-in-text-block fixture shared by its test files: one link inside a paragraph.

use serde_json::Value;

use super::super::replay::{rect, style};
use super::super::{ReplayHost, page};
use super::{nodes, run_rule_in};

pub type Groups = Vec<(String, Vec<(String, Value)>)>;

/// `<p>` holding `before`, an inline link styled `link`, then `after`; every `::before` and
/// `::after` has the computed `content` given (`none` for none).
pub fn run_link(before: &str, after: &str, link: &[(&str, &str)], content: &str) -> Groups {
    run_link_in(false, before, after, link, content)
}

/// `run_link` in fast mode (`fast`) or exact mode.
pub fn run_link_in(
    fast: bool,
    before: &str,
    after: &str,
    link: &[(&str, &str)],
    content: &str,
) -> Groups {
    let (mut b, body) = page(Some("en"));
    let p = b.el(Some(body), "p", &[]);
    b.text(p, before);
    let a = b.el(Some(p), "a", &[("href", "#")]);
    b.text(a, "a link");
    b.text(p, after);
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    host.pseudo_style = Some(style(&[("content", content)]));
    host.styles.insert(
        a.0,
        style(&[[("display", "inline")].as_slice(), link].concat()),
    );
    host.boxes.insert(a.0, rect(100.0, 8.0, 40.0, 18.0));
    host.paint = Some(vec![
        (a.0, rect(100.0, 8.0, 40.0, 18.0)),
        (p.0, rect(8.0, 8.0, 600.0, 18.0)),
    ]);
    nodes(&run_rule_in(
        fast,
        "link-in-text-block",
        &snap,
        &mut host,
        &[],
    ))
}
