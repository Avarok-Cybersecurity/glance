//! Roles over hand-built snapshots (docs/spec/concepts-roles.md).

mod support;

use glance_a11y::aria::RoleType;
use glance_a11y::facts::roles::{
    PresentationConflict, explicit_role, get_role_type, implicit_role, presentation_conflict, role,
};
use glance_a11y::generated::snapshot_columns::NS_SVG;
use glance_a11y::snapshot::NodeId;
use support::{Builder, ReplayHost, page, with_page};

fn one(tag: &str, attrs: &[(&str, &str)]) -> Option<&'static str> {
    let (mut b, body) = page(Some("en"));
    let n = b.el(Some(body), tag, attrs);
    let snap = b.build();
    with_page(&snap, &mut ReplayHost::new().with_default_style(), |p| {
        role(p, n).unwrap()
    })
}

#[test]
fn role_attribute_tokens() {
    assert_eq!(one("div", &[("role", " BUTTON ")]), Some("button"));
    assert_eq!(one("div", &[("role", "foo button")]), Some("button"));
    assert_eq!(one("div", &[("role", "generic")]), None);
    assert_eq!(one("div", &[("role", "widget")]), None, "abstract");
    assert_eq!(one("span", &[("role", "image")]), Some("image"));
    assert_eq!(
        one("section", &[("role", "doc-chapter")]),
        Some("doc-chapter")
    );
}

#[test]
fn presentational_conflict_table() {
    type Case = (
        &'static str,
        &'static [(&'static str, &'static str)],
        Option<&'static str>,
    );
    let cases: &[Case] = &[
        ("h1", &[("role", "presentation")], Some("presentation")),
        ("button", &[("role", "none")], Some("button")),
        ("a", &[("href", "#"), ("role", "none")], Some("link")),
        ("div", &[("role", "presentation"), ("tabindex", "0")], None),
        ("div", &[("role", "none"), ("aria-label", "x")], None),
        ("div", &[("role", "none"), ("aria-describedby", "d")], None),
        ("div", &[("role", "none"), ("aria-busy", "true")], None),
        ("img", &[("role", "none"), ("alt", "x")], Some("none")),
        ("img", &[("role", "none"), ("aria-label", "x")], Some("img")),
        ("img", &[("alt", "")], Some("presentation")),
        ("img", &[("alt", ""), ("aria-label", "Logo")], Some("img")),
        ("img", &[("alt", ""), ("tabindex", "0")], Some("img")),
        (
            "button",
            &[("role", "presentation"), ("disabled", "")],
            Some("presentation"),
        ),
    ];
    for (tag, attrs, want) in cases {
        assert_eq!(one(tag, attrs), *want, "<{tag} {attrs:?}>");
    }
}

#[test]
fn conflict_reasons() {
    let (mut b, body) = page(Some("en"));
    let f = b.el(
        Some(body),
        "img",
        &[("role", "presentation"), ("tabindex", "0")],
    );
    let g = b.el(
        Some(body),
        "img",
        &[("role", "none"), ("aria-live", "polite")],
    );
    let both = b.el(
        Some(body),
        "img",
        &[("role", "none"), ("tabindex", "0"), ("aria-live", "off")],
    );
    let none = b.el(Some(body), "img", &[("role", "none")]);
    let snap = b.build();
    with_page(&snap, &mut ReplayHost::new().with_default_style(), |p| {
        assert_eq!(
            presentation_conflict(p, f).unwrap(),
            Some(PresentationConflict::Focusable)
        );
        assert_eq!(
            presentation_conflict(p, g).unwrap(),
            Some(PresentationConflict::GlobalAria)
        );
        assert_eq!(
            presentation_conflict(p, both).unwrap(),
            Some(PresentationConflict::GlobalAria)
        );
        assert_eq!(presentation_conflict(p, none).unwrap(), None);
    });
}

#[test]
fn inherited_presentation() {
    let (mut b, body) = page(Some("en"));
    let table = b.el(Some(body), "table", &[("role", "presentation")]);
    let tbody = b.el(Some(table), "tbody", &[]);
    let tr = b.el(Some(tbody), "tr", &[]);
    let td = b.el(Some(tr), "td", &[]);
    let ul = b.el(Some(body), "ul", &[("role", "none")]);
    let li = b.el(Some(ul), "li", &[("role", "presentation")]);
    let span = b.el(Some(li), "span", &[]);
    let li2 = b.el(Some(ul), "li", &[]);
    let li3 = b.el(Some(ul), "li", &[("tabindex", "0")]);
    let snap = b.build();
    with_page(&snap, &mut ReplayHost::new().with_default_style(), |p| {
        for n in [tbody, tr, td] {
            assert_eq!(role(p, n).unwrap(), Some("presentation"));
        }
        assert_eq!(role(p, li).unwrap(), Some("presentation"));
        assert_eq!(role(p, span).unwrap(), None, "content is unaffected");
        assert_eq!(role(p, li2).unwrap(), Some("none"));
        assert_eq!(
            role(p, li3).unwrap(),
            Some("listitem"),
            "a focusable item keeps its role"
        );
    });
}

fn implicit_of(build: impl FnOnce(&mut Builder, NodeId) -> NodeId) -> Option<&'static str> {
    let (mut b, body) = page(Some("en"));
    let n = build(&mut b, body);
    let snap = b.build();
    with_page(&snap, &mut ReplayHost::new().with_default_style(), |p| {
        implicit_role(p, n).unwrap()
    })
}

#[test]
fn implicit_roles_that_need_the_page() {
    assert_eq!(implicit_of(|b, body| b.el(Some(body), "form", &[])), None);
    assert_eq!(
        implicit_of(|b, body| b.el(Some(body), "form", &[("title", "F")])),
        Some("form")
    );
    assert_eq!(
        implicit_of(|b, body| b.el(Some(body), "section", &[("title", "S")])),
        None
    );
    assert_eq!(
        implicit_of(|b, body| b.el(Some(body), "section", &[("aria-label", "S")])),
        Some("region")
    );
    let labelled = implicit_of(|b, body| {
        let l = b.el(Some(body), "span", &[("id", "l")]);
        b.text(l, "Named");
        b.el(Some(body), "section", &[("aria-labelledby", "l")])
    });
    assert_eq!(labelled, Some("region"));
    assert_eq!(
        implicit_of(|b, body| b.el(Some(body), "header", &[])),
        Some("banner")
    );
    let in_article = implicit_of(|b, body| {
        let a = b.el(Some(body), "div", &[("role", "article")]);
        b.el(Some(a), "footer", &[])
    });
    assert_eq!(in_article, None);
    let grid_cell = implicit_of(|b, body| {
        let t = b.el(Some(body), "table", &[("role", "grid")]);
        let tr = b.el(Some(t), "tr", &[]);
        b.el(Some(tr), "td", &[])
    });
    assert_eq!(grid_cell, Some("gridcell"));
    let row_header = implicit_of(|b, body| {
        let t = b.el(Some(body), "table", &[]);
        let tr = b.el(Some(t), "tr", &[]);
        let th = b.el(Some(tr), "th", &[]);
        b.el(Some(tr), "td", &[]);
        th
    });
    assert_eq!(row_header, Some("rowheader"));
    let col_header = implicit_of(|b, body| {
        let t = b.el(Some(body), "table", &[]);
        let tr = b.el(Some(t), "tr", &[]);
        b.el(Some(tr), "td", &[]);
        b.el(Some(tr), "th", &[])
    });
    assert_eq!(col_header, Some("columnheader"));
    let summary = implicit_of(|b, body| {
        let d = b.el(Some(body), "details", &[]);
        b.el(Some(d), "summary", &[])
    });
    assert_eq!(summary, Some("button"));
    assert_eq!(
        implicit_of(|b, body| b.el(Some(body), "summary", &[])),
        None
    );
    let svg_a = implicit_of(|b, body| {
        let a = b.el(Some(body), "a", &[("href", "#")]);
        b.ns(a, NS_SVG);
        a
    });
    assert_eq!(svg_a, None, "only HTML elements have implicit roles here");
}

#[test]
fn explicit_role_and_role_type() {
    let (mut b, body) = page(Some("en"));
    let d = b.el(Some(body), "div", &[("role", "dialog")]);
    let nav = b.el(Some(body), "nav", &[]);
    let n = b.el(Some(body), "span", &[("role", "doc-noteref")]);
    let plain = b.el(Some(body), "span", &[]);
    let snap = b.build();
    with_page(&snap, &mut ReplayHost::new().with_default_style(), |p| {
        assert_eq!(explicit_role(p, d), Some("dialog"));
        assert_eq!(explicit_role(p, nav), None);
        assert_eq!(get_role_type(p, d).unwrap(), Some(RoleType::Window));
        assert_eq!(get_role_type(p, nav).unwrap(), Some(RoleType::Landmark));
        assert_eq!(get_role_type(p, n).unwrap(), Some(RoleType::Link));
        assert_eq!(get_role_type(p, plain).unwrap(), None);
    });
}
