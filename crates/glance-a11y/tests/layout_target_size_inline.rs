//! target-size: the inline exception is decided between `<br>`s
//! (docs/spec/rules-visual-target-size-1.md, "Applicability"): a link is in a sentence only
//! when free text shares its stretch of the block's inline content; a soft wrap does not count.

mod support;

use support::outcome::{nodes, run_rule};
use support::replay::{rect, style};
use support::{ReplayHost, page};

/// `<p>Text.[<br>]<a href>link</a></p>`; returns whether the link was tested.
fn tested(br: bool) -> bool {
    let (mut b, body) = page(Some("en"));
    let p = b.el(Some(body), "p", &[]);
    b.text(p, "Text.");
    if br {
        b.el(Some(p), "br", &[]);
    }
    let a = b.el(Some(p), "a", &[("href", "/x")]);
    b.text(a, "link");
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    host.boxes.insert(body.0, rect(0.0, 0.0, 800.0, 600.0));
    host.styles.insert(p.0, style(&[("display", "block")]));
    host.styles.insert(a.0, style(&[("display", "inline")]));
    host.boxes.insert(p.0, rect(8.0, 10.0, 300.0, 40.0));
    let link = rect(8.0, 32.0, 30.0, 17.0);
    host.boxes.insert(a.0, link);
    host.link_urls.insert(a.0, "http://h/x".to_string());
    host.paint = Some(vec![(a.0, link), (p.0, rect(8.0, 10.0, 300.0, 40.0))]);
    !nodes(&run_rule("target-size", &snap, &mut host, &[])).is_empty()
}

#[test]
fn a_link_set_off_by_a_line_break_is_tested() {
    assert!(tested(true));
}

#[test]
fn a_link_after_text_is_not_even_when_it_wraps() {
    assert!(!tested(false));
}
