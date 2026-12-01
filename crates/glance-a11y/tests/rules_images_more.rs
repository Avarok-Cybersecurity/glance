//! area-alt, input-image-alt, object-alt, role-img-alt, svg-img-alt and server-side-image-map
//! over hand-built snapshots (docs/spec/rules-structure-media-images.md).

mod support;

use glance_a11y::generated::snapshot_columns::NS_SVG;
use glance_a11y::snapshot::NodeId;
use serde_json::json;
use support::replay::{rect, style};
use support::rule_pages::check_page;
use support::{Builder, ReplayHost};

type Build = fn(&mut Builder, NodeId, &mut ReplayHost);

fn area(b: &mut Builder, body: NodeId, attrs: &[(&str, &str)]) {
    let map = b.el(Some(body), "map", &[("name", "m")]);
    let mut all = vec![("href", "#")];
    all.extend_from_slice(attrs);
    b.el(Some(map), "area", &all);
}

#[test]
fn area_alt_cases() {
    let (r, n) = check_page("area-alt", |b, body, _| area(b, body, &[("alt", "Go")]));
    assert_eq!((r.as_str(), n[0].ids()), ("passed", vec!["non-empty-alt"]));
    let (r, n) = check_page("area-alt", |b, body, _| area(b, body, &[]));
    assert_eq!(r, "failed");
    assert_eq!(n[0].data("non-empty-alt"), json!({"messageKey": "noAttr"}));
    assert_eq!(n[0].ids().len(), 4);
    let (_, n) = check_page("area-alt", |b, body, _| area(b, body, &[("alt", "  ")]));
    assert_eq!(
        n[0].data("non-empty-alt"),
        json!({"messageKey": "emptyAttr"})
    );
    let (r, _) = check_page("area-alt", |b, body, _| {
        area(b, body, &[("aria-hidden", "true")])
    });
    assert_eq!(r, "failed");
    let (r, _) = check_page("area-alt", |b, body, _| {
        let map = b.el(Some(body), "map", &[("name", "m")]);
        b.el(Some(map), "area", &[]);
        b.el(Some(body), "area", &[("href", "#")]);
    });
    assert_eq!(r, "inapplicable", "no href, or no map");
}

#[test]
fn input_image_alt_cases() {
    let input = |attrs: &'static [(&'static str, &'static str)]| {
        check_page("input-image-alt", move |b, body, _| {
            let mut all = vec![("type", "image")];
            all.extend_from_slice(attrs);
            b.el(Some(body), "input", &all);
        })
    };
    assert_eq!(input(&[("alt", "Go")]).0, "passed");
    let (r, n) = input(&[("value", "Go")]);
    assert_eq!((r.as_str(), n[0].ids().len()), ("failed", 6));
    assert_eq!(
        input(&[("title", "Go")]).1[0].ids(),
        vec!["non-empty-title"]
    );
    let (r, n) = check_page("input-image-alt", |b, body, _| {
        let l = b.el(Some(body), "label", &[("for", "i")]);
        b.text(l, "Go");
        b.el(Some(body), "input", &[("type", "image"), ("id", "i")]);
    });
    assert_eq!(r, "passed");
    assert_eq!(n[0].data("explicit-label"), json!({"explicitLabel": "Go"}));
    assert_eq!(n[0].related("explicit-label"), 1);
    let (r, _) = check_page("input-image-alt", |b, body, _| {
        b.el(Some(body), "input", &[("type", "IMAGE")]);
    });
    assert_eq!(r, "inapplicable", "type is matched exactly");
}

#[test]
fn object_alt_cases() {
    let obj: fn(&mut Builder, NodeId) -> NodeId =
        |b, body| b.el(Some(body), "object", &[("data", "x.swf")]);
    let (r, n) = check_page("object-alt", |b, body, _| {
        obj(b, body);
    });
    assert_eq!((r.as_str(), n[0].ids().len()), ("failed", 4));
    let fallback = |shown: bool| {
        check_page("object-alt", move |b, body, host| {
            let o = obj(b, body);
            let t = b.text(o, "Fallback");
            let boxes = if shown {
                vec![rect(8.0, 8.0, 60.0, 18.0)]
            } else {
                vec![]
            };
            host.rects.insert(t.0, boxes);
        })
        .0
    };
    assert_eq!(fallback(true), "inapplicable");
    assert_eq!(
        fallback(false),
        "failed",
        "a loaded object does not show its fallback"
    );
    let (r, _) = check_page("object-alt", |b, body, host| {
        let o = obj(b, body);
        let t = b.text(o, "   ");
        host.rects.insert(t.0, vec![]);
    });
    assert_eq!(r, "failed", "white space is not fallback content");
    let (r, _) = check_page("object-alt", |b, body, host| {
        let o = obj(b, body);
        let img = b.el(Some(o), "img", &[("alt", "Pic")]);
        host.rects.insert(img.0, vec![rect(8.0, 8.0, 20.0, 20.0)]);
    });
    assert_eq!(r, "inapplicable");
    let (r, n) = check_page("object-alt", |b, body, _| {
        b.el(Some(body), "object", &[("data", "x"), ("role", "none")]);
    });
    assert_eq!(
        (r.as_str(), n[0].data("presentational-role")),
        ("passed", json!({"role": "none"}))
    );
    let (r, _) = check_page("object-alt", |b, body, _| {
        b.el(Some(body), "object", &[]);
    });
    assert_eq!(r, "inapplicable");
}

#[test]
fn role_img_alt_cases() {
    let div = |role: &'static str, attrs: &'static [(&'static str, &'static str)]| {
        check_page("role-img-alt", move |b, body, _| {
            let mut all = vec![("role", role)];
            all.extend_from_slice(attrs);
            let d = b.el(Some(body), "div", &all);
            b.text(d, "Pic text");
        })
    };
    let (r, n) = div("img", &[]);
    assert_eq!(
        (r.as_str(), n[0].ids().len()),
        ("failed", 3),
        "inner text does not name it"
    );
    assert_eq!(div("image", &[("aria-label", "Pic")]).0, "passed");
    assert_eq!(div("IMG", &[]).0, "inapplicable");
    assert_eq!(div("img foo", &[]).0, "inapplicable");
    assert_eq!(div("img", &[("aria-hidden", "true")]).0, "inapplicable");
    let (r, _) = check_page("role-img-alt", |b, body, _| {
        b.el(Some(body), "img", &[("role", "img")]);
    });
    assert_eq!(r, "inapplicable");
    // Anything inside an <svg> belongs to svg-img-alt (black-box probes).
    let (r, _) = check_page("role-img-alt", |b, body, _| {
        let s = b.el(Some(body), "svg", &[]);
        b.ns(s, NS_SVG);
        let f = b.el(Some(s), "foreignObject", &[]);
        b.ns(f, NS_SVG);
        b.el(Some(f), "div", &[("role", "img")]);
    });
    assert_eq!(r, "inapplicable");
}

fn svg(
    role: &'static str,
    title: Option<&'static str>,
    in_g: bool,
) -> (String, Vec<support::rule_pages::Node>) {
    check_page("svg-img-alt", move |b, body, _| {
        let s = b.el(Some(body), "svg", &[("role", role)]);
        b.ns(s, NS_SVG);
        let mut parent = s;
        if in_g {
            parent = b.el(Some(s), "g", &[]);
            b.ns(parent, NS_SVG);
        }
        if let Some(t) = title {
            let el = b.el(Some(parent), "title", &[]);
            b.ns(el, NS_SVG);
            b.text(el, t);
        }
    })
}

#[test]
fn svg_img_alt_cases() {
    let (r, n) = svg("img", None, false);
    assert_eq!(r, "failed");
    assert_eq!(
        n[0].data("svg-non-empty-title"),
        json!({"messageKey": "noTitle"})
    );
    let (r, n) = svg("graphics-symbol", Some("Pic"), false);
    assert_eq!(
        (r.as_str(), n[0].ids()),
        ("passed", vec!["svg-non-empty-title"])
    );
    let (_, n) = svg("img", Some("  "), false);
    assert_eq!(
        n[0].data("svg-non-empty-title"),
        json!({"messageKey": "emptyTitle"})
    );
    let (_, n) = svg("img", Some("Pic"), true);
    assert_eq!(
        n[0].data("svg-non-empty-title"),
        json!({"messageKey": "noTitle"})
    );
    assert_eq!(svg("presentation", None, false).0, "inapplicable");
    // Inside an <svg>, any element with img, image or graphics-symbol applies; only the svg
    // itself applies as graphics-document (ACT 7d6734 passed 2, failed 3; black-box probes).
    let inner = |tag: &'static str, role: &'static str| {
        check_page("svg-img-alt", move |b, body, _| {
            let s = b.el(Some(body), "svg", &[]);
            b.ns(s, NS_SVG);
            let c = b.el(Some(s), tag, &[("role", role)]);
            b.ns(c, NS_SVG);
        })
        .0
    };
    assert_eq!(inner("circle", "graphics-symbol"), "failed");
    assert_eq!(inner("g", "img"), "failed");
    assert_eq!(inner("circle", "image"), "failed");
    assert_eq!(inner("circle", "graphics-document"), "inapplicable");
    assert_eq!(inner("circle", "IMG"), "inapplicable");
}

#[test]
fn server_side_image_map_needs_review() {
    let build: Build = |b, body, _| {
        let a = b.el(Some(body), "a", &[("href", "/m")]);
        b.el(Some(a), "img", &[("ismap", ""), ("alt", "m")]);
    };
    let (r, n) = check_page("server-side-image-map", build);
    assert_eq!(
        (r.as_str(), n[0].group.as_str()),
        ("cantTell", "incomplete")
    );
    assert_eq!(n[0].ids(), vec!["exists"]);
    let (r, _) = check_page("server-side-image-map", |b, body, h| {
        let i = b.el(Some(body), "img", &[("ismap", "")]);
        h.styles.insert(i.0, style(&[("display", "none")]));
        b.el(Some(body), "input", &[("type", "image"), ("ismap", "")]);
    });
    assert_eq!(r, "inapplicable");
}
