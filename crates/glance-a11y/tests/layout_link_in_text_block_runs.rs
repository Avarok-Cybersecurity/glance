//! link-in-text-block: what cuts the text around a link into runs, and what text counts
//! (docs/spec/rules-visual-link-in-text-block.md, #lt-br, #lt-opacity).

mod support;

use support::outcome::{nodes, run_rule};
use support::replay::{rect, style};
use support::{ReplayHost, page};

/// `<p>` holding a `<span>` styled `span` with text, then `between` (a `<br>` when set), then
/// a link: the number of nodes the rule reports.
fn tested(span: &[(&str, &str)], br: bool) -> usize {
    let (mut b, body) = page(Some("en"));
    let p = b.el(Some(body), "p", &[]);
    let s = b.el(Some(p), "span", &[]);
    b.text(s, "some words before it all");
    let br = br.then(|| b.el(Some(p), "br", &[]));
    let a = b.el(Some(p), "a", &[("href", "#")]);
    b.text(a, "the link");
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    host.pseudo_style = Some(style(&[("content", "none")]));
    host.styles.insert(
        s.0,
        style(&[[("display", "inline")].as_slice(), span].concat()),
    );
    host.styles.insert(a.0, style(&[("display", "inline")]));
    if let Some(br) = br {
        // Chrome computes `display: inline` for `<br>`.
        host.styles.insert(br.0, style(&[("display", "inline")]));
    }
    host.boxes.insert(a.0, rect(100.0, 8.0, 40.0, 18.0));
    host.paint = Some(vec![(a.0, rect(100.0, 8.0, 40.0, 18.0))]);
    nodes(&run_rule("link-in-text-block", &snap, &mut host, &[])).len()
}

#[test]
fn a_line_break_cuts_the_text_into_runs() {
    assert_eq!(tested(&[], false), 1);
    assert_eq!(tested(&[], true), 0);
}

#[test]
fn transparent_text_does_not_count() {
    assert_eq!(tested(&[("opacity", "0")], false), 0);
    assert_eq!(tested(&[("opacity", "0.5")], false), 1);
}
