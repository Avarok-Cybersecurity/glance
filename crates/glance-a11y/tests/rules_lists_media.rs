//! list, listitem, definition-list, dlitem, marquee, duplicate-id-aria, video-caption and
//! audio-caption over hand-built snapshots (docs/spec/rules-structure-media-lists-text.md,
//! rules-structure-media-media.md).

mod support;

use glance_a11y::snapshot::NodeId;
use serde_json::json;
use support::Builder;
use support::replay::{rect, style};
use support::rules::{Node, check_page};

/// `<tag attrs>` holding one element child per `(tag, role)`; `""` adds a text child `x`.
fn parent_of(
    tag: &'static str,
    attrs: &'static [(&'static str, &'static str)],
    kids: &'static [(&'static str, &'static str)],
    rule: &str,
) -> (String, Vec<Node>) {
    check_page(rule, move |b, body, _| {
        let p = b.el(Some(body), tag, attrs);
        for (t, role) in kids {
            if t.is_empty() {
                b.text(p, "x");
                continue;
            }
            let attrs: Vec<(&str, &str)> = if role.is_empty() {
                vec![]
            } else {
                vec![("role", role)]
            };
            let c = b.el(Some(p), t, &attrs);
            b.text(c, "a");
        }
    })
}

#[test]
fn list_cases() {
    assert_eq!(
        parent_of(
            "ul",
            &[],
            &[("li", ""), ("script", ""), ("template", "")],
            "list"
        )
        .0,
        "passed"
    );
    let (r, n) = parent_of(
        "ul",
        &[],
        &[
            ("p", ""),
            ("div", ""),
            ("span", ""),
            ("", ""),
            ("p", ""),
            ("li", ""),
        ],
        "list",
    );
    assert_eq!(r, "failed");
    assert_eq!(
        n[0].data("only-listitems"),
        json!({"values": "p, div, span, #text"})
    );
    assert_eq!(n[0].related("only-listitems"), 4);
    let (_, n) = parent_of(
        "ol",
        &[],
        &[("div", "button"), ("li", "none"), ("div", "foo button")],
        "list",
    );
    assert_eq!(
        n[0].data("only-listitems"),
        json!({"values": "[role=button], [role=none], div"})
    );
    assert_eq!(
        parent_of("ul", &[], &[("div", "listitem")], "list").0,
        "passed"
    );
    assert_eq!(
        parent_of("ul", &[("role", "list")], &[("p", "")], "list").0,
        "inapplicable"
    );
    let (r, _) = check_page("list", |b, body, h| {
        let ul = b.el(Some(body), "ul", &[]);
        let p = b.el(Some(ul), "p", &[]);
        h.styles.insert(p.0, style(&[("display", "none")]));
        b.el(Some(ul), "li", &[("aria-hidden", "true")]);
    });
    assert_eq!(r, "passed");
}

#[test]
fn listitem_cases() {
    let li = |tag: &'static str, attrs: &'static [(&'static str, &'static str)]| {
        parent_of(tag, attrs, &[("li", "")], "listitem")
    };
    for (tag, attrs) in [
        ("ul", &[][..]),
        ("menu", &[]),
        ("div", &[("role", "list")]),
        ("ul", &[("role", "none")]),
        ("div", &[("role", "presentation")]),
    ] {
        assert_eq!(li(tag, attrs).0, "passed", "{tag} {attrs:?}");
    }
    let (r, n) = li("div", &[]);
    assert_eq!((r.as_str(), n[0].data("listitem")), ("failed", json!(null)));
    let (_, n) = li("ul", &[("role", "tablist")]);
    assert_eq!(n[0].data("listitem"), json!({"messageKey": "roleNotValid"}));
    let (_, n) = li("div", &[("role", "button")]);
    assert_eq!(n[0].data("listitem"), json!({"messageKey": "roleNotValid"}));
    assert_eq!(
        parent_of("div", &[], &[("li", "menuitem")], "listitem").0,
        "inapplicable"
    );
}

#[test]
fn definition_list_cases() {
    let dl = |kids: &'static [(&'static str, &'static str)]| {
        parent_of("dl", &[], kids, "definition-list")
    };
    assert_eq!(dl(&[("dt", ""), ("dd", "")]).0, "passed");
    assert_eq!(dl(&[]).0, "passed");
    for bad in [&[("dd", "")][..], &[("dt", "")], &[("dd", ""), ("dt", "")]] {
        let (r, n) = dl(bad);
        assert_eq!(
            (r.as_str(), n[0].ids()),
            ("failed", vec!["structured-dlitems"]),
            "{bad:?}"
        );
    }
    assert_eq!(dl(&[("dt", ""), ("dd", ""), ("dt", "")]).0, "passed");
    assert_eq!(dl(&[("dd", ""), ("dt", ""), ("dd", "")]).0, "passed");
    let (_, n) = dl(&[("p", ""), ("span", ""), ("", ""), ("dt", ""), ("dd", "")]);
    assert_eq!(
        n[0].data("only-dlitems"),
        json!({"values": "p, span, #text"})
    );
    assert_eq!(
        dl(&[
            ("dt", ""),
            ("span", "term"),
            ("div", "listitem"),
            ("dd", "")
        ])
        .0,
        "passed"
    );
    let (_, n) = check_page("definition-list", |b, body, _| {
        let dl = b.el(Some(body), "dl", &[]);
        let g = b.el(Some(dl), "div", &[]);
        b.el(Some(g), "dt", &[]);
        b.el(Some(g), "p", &[]);
    });
    assert_eq!(n[0].ids(), vec!["only-dlitems"]);
    assert_eq!(n[0].data("only-dlitems"), json!({"values": "div > p"}));
    assert_eq!(n[0].related("only-dlitems"), 1);
    assert_eq!(
        parent_of("dl", &[("role", "list")], &[("p", "")], "definition-list").0,
        "inapplicable"
    );
}

#[test]
fn dlitem_cases() {
    let item = |attrs: &'static [(&'static str, &'static str)], group: Option<&'static str>| {
        check_page("dlitem", move |b, body, _| {
            let dl = b.el(Some(body), "dl", attrs);
            let mut p = dl;
            if let Some(role) = group {
                let a: Vec<(&str, &str)> = if role.is_empty() {
                    vec![]
                } else {
                    vec![("role", role)]
                };
                p = b.el(Some(dl), "div", &a);
            }
            b.el(Some(p), "dt", &[]);
        })
    };
    assert_eq!(item(&[], None).0, "passed");
    assert_eq!(item(&[], Some("")).0, "passed");
    assert_eq!(item(&[], Some("presentation")).0, "passed");
    assert_eq!(item(&[], Some("listitem")).0, "failed");
    assert_eq!(item(&[("role", "list")], None).0, "passed");
    assert_eq!(item(&[("role", "group")], None).0, "failed");
    assert_eq!(parent_of("div", &[], &[("dd", "")], "dlitem").0, "failed");
    assert_eq!(
        parent_of("div", &[], &[("dt", "term")], "dlitem").0,
        "inapplicable"
    );
}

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
