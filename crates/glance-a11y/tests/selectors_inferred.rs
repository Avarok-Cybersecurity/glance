//! The inferred selector heuristic (docs/design/10-selectors.md) on one page whose expected
//! values were all read from the reference, run on the same page as a black box.

mod support;

use glance_a11y::RunOptions;
use glance_a11y::results::SelectorPath;
use glance_a11y::select::Paths;
use glance_a11y::snapshot::{NodeId, Snapshot};
use support::page;

struct Page {
    snap: Snapshot,
    n: Vec<NodeId>,
}

/// body: img x3, p > button x3, a, span, button, x-a#h (shadow: div > span, em > div,
/// button[data-name=In], i#dd2), svg > clipPath#cp, div > b#dd2.
fn build() -> Page {
    let (mut b, body) = page(Some("en"));
    let mut n = Vec::new();
    for (role, label) in [("img", "x"), ("img", "y"), ("none", "x")] {
        let attrs = [("data-role", role), ("aria-label", label), ("alt", "a")];
        n.push(b.el(Some(body), "img", &attrs));
    }
    let p = b.el(Some(body), "p", &[]);
    n.push(b.el(Some(p), "button", &[]));
    n.push(b.el(Some(p), "button", &[("disabled", "")]));
    n.push(b.el(Some(p), "button", &[]));
    n.push(b.el(Some(body), "a", &[("href", "/en-US/blog/rss.xml")]));
    let long = "https://developer.mozilla.org/en-US/blog/rss.xml";
    n.push(b.el(Some(body), "span", &[("href", long)]));
    n.push(b.el(Some(body), "button", &[]));
    let host = b.el(Some(body), "x-a", &[("id", "h")]);
    let root = b.shadow(host);
    let sdiv = b.el(Some(host), "div", &[]);
    let sspan = b.el(Some(sdiv), "span", &[]);
    let em = b.el(Some(host), "em", &[]);
    let ediv = b.el(Some(em), "div", &[]);
    let sbutton = b.el(Some(host), "button", &[("data-name", "In")]);
    let si = b.el(Some(host), "i", &[("id", "dd2")]);
    for x in [sdiv, sspan, em, ediv, sbutton, si] {
        b.in_root(x, root);
    }
    n.extend([sdiv, ediv, sbutton, si]);
    let svg = b.el(Some(body), "svg", &[]);
    n.push(b.el(Some(svg), "clipPath", &[("id", "cp")]));
    let div = b.el(Some(body), "div", &[]);
    n.push(b.el(Some(div), "b", &[("id", "dd2")]));
    Page { snap: b.build(), n }
}

fn level(p: &SelectorPath) -> String {
    match p {
        SelectorPath::Plain(s) => s.clone(),
        SelectorPath::Shadow(v) => v.join(" | "),
    }
}

fn opts() -> RunOptions {
    RunOptions::for_rules(&[]).unwrap()
}

#[test]
fn targets_match_the_reference() {
    let pg = build();
    let o = opts();
    let p = Paths::new(&pg.snap, &o);
    let want = [
        r#"img[data-role="img"][aria-label="x"]"#,
        r#"img[aria-label="y"]"#,
        r#"img[data-role="none"]"#,
        "button:nth-child(1)",
        "button:nth-child(2)",
        "button:nth-child(3)",
        "a",
        "span",
        "body > button",
        "#h | :root",
        "#h | em > div",
        r#"#h | button[data-name="In"]"#,
        "#h | #dd2",
        "#cp",
        "#dd2",
    ];
    for (&n, w) in pg.n.iter().zip(want) {
        assert_eq!(level(&p.target(n)[0]), w);
    }
}

#[test]
fn xpath_ids_count_in_the_document_and_tags_are_lower_case() {
    let pg = build();
    let mut o = opts();
    o.ancestry = true;
    let p = Paths::new(&pg.snap, &o);
    let [.., si, cp, b] = pg.n[..] else {
        unreachable!()
    };
    assert_eq!(p.xpath(si), vec!["//i[@id='dd2']".to_string()]);
    assert_eq!(p.xpath(b), vec!["//b[@id='dd2']".to_string()]);
    assert_eq!(p.xpath(cp), vec!["//clippath[@id='cp']".to_string()]);
    assert_eq!(
        level(&p.ancestry(cp)[0]),
        "html > body > svg:nth-child(9) > clippath"
    );
    assert_eq!(level(&p.ancestry(NodeId(1))[0]), "html > head");
}

#[test]
fn a_shadow_id_the_document_lacks_is_not_an_xpath_step() {
    let (mut b, body) = page(Some("en"));
    let host = b.el(Some(body), "x-a", &[]);
    let root = b.shadow(host);
    let ul = b.el(Some(host), "ul", &[("id", "q")]);
    let li = b.el(Some(ul), "li", &[]);
    b.in_root(ul, root);
    b.in_root(li, root);
    let snap = b.build();
    let o = opts();
    let p = Paths::new(&snap, &o);
    assert_eq!(p.xpath(ul), vec!["/ul".to_string()]);
    assert_eq!(p.xpath(li), vec!["/ul/li".to_string()]);
}
