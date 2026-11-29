//! target, ancestry and xpath (docs/spec/results-selectors.md examples).

mod support;

use glance_a11y::RunOptions;
use glance_a11y::select::Paths;
use glance_a11y::snapshot::NodeId;
use support::page;

fn paths_opts() -> RunOptions {
    let mut o = RunOptions::for_rules(&[]).unwrap();
    o.ancestry = true;
    o.xpath = true;
    o
}

fn plain(v: &[glance_a11y::results::SelectorPath]) -> String {
    match &v[0] {
        glance_a11y::results::SelectorPath::Plain(s) => s.clone(),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn ids_tags_classes_and_nth_child() {
    let (mut b, body) = page(Some("en"));
    let main = b.el(Some(body), "main", &[]);
    let uniq = b.el(Some(main), "div", &[("id", "a b")]);
    let d1 = b.el(Some(main), "div", &[("class", "note x")]);
    let d2 = b.el(Some(main), "div", &[("class", "note")]);
    let img = b.el(Some(main), "img", &[("src", "/i/a.png")]);
    let l1 = b.el(Some(main), "a", &[("href", "/one")]);
    let l2 = b.el(Some(main), "a", &[("href", "/two")]);
    let snap = b.build();
    let o = paths_opts();
    let p = Paths::new(&snap, &o);
    assert_eq!(plain(&p.target(NodeId(0))), "html");
    assert_eq!(plain(&p.target(uniq)), "#a\\ b");
    assert_eq!(plain(&p.target(d1)), ".x");
    assert_eq!(plain(&p.target(d2)), ".note:nth-child(3)");
    assert_eq!(plain(&p.target(img)), "img");
    assert_eq!(plain(&p.target(l1)), "a[href$=\"one\"]");
    assert_eq!(plain(&p.target(l2)), "a[href$=\"two\"]");
    assert_eq!(
        plain(&p.ancestry(d2)),
        "html > body > main > div:nth-child(3)"
    );
    assert_eq!(p.xpath(d2), vec!["/html/body/main/div[3]".to_string()]);
    assert_eq!(p.xpath(uniq), vec!["//div[@id='a b']".to_string()]);
}

#[test]
fn ancestors_prefix_a_non_unique_element() {
    let (mut b, body) = page(Some("en"));
    let mut spans = Vec::new();
    for _ in 0..3 {
        let s = b.el(Some(body), "section", &[]);
        spans.push(b.el(Some(s), "span", &[]));
    }
    let snap = b.build();
    let o = paths_opts();
    let p = Paths::new(&snap, &o);
    assert_eq!(plain(&p.target(spans[1])), "section:nth-child(2) > span");
    assert_eq!(
        p.xpath(spans[2]),
        vec!["/html/body/section[3]/span".to_string()]
    );
}

#[test]
fn a_unique_parent_tag_is_preferred_over_its_attributes() {
    let (mut b, body) = page(Some("en"));
    let a = b.el(Some(body), "a", &[("href", "/one")]);
    let inner = b.el(Some(a), "blink", &[]);
    let div = b.el(Some(body), "div", &[]);
    b.el(Some(div), "blink", &[]);
    let snap = b.build();
    let o = paths_opts();
    assert_eq!(plain(&Paths::new(&snap, &o).target(inner)), "a > blink");
}

#[test]
fn paths_json_answers_chosen_rows_and_rejects_text_rows() {
    let (mut b, body) = page(Some("en"));
    let main = b.el(Some(body), "main", &[("id", "m")]);
    let snap = b.build();
    let flags = r#"{"selectors":true,"ancestry":true,"xpath":false,"absolutePaths":false}"#;
    let json = glance_a11y::select::paths_json(&snap, flags, &[main.0]).unwrap();
    assert_eq!(
        json,
        format!(
            r##"[{{"node":{},"target":["#m"],"ancestry":["html > body > main"]}}]"##,
            main.0
        )
    );
    assert!(glance_a11y::select::paths_json(&snap, flags, &[9999]).is_err());
    assert!(glance_a11y::select::paths_json(&snap, "{}", &[main.0]).is_err());
}
