//! image-alt and button-name with the shared checks, over hand-built snapshots
//! (docs/spec/rules-structure-media-images.md, rules-names-forms-buttons-links.md).

mod support;

use glance_a11y::RunOptions;
use glance_a11y::snapshot::{NodeId, Snapshot};
use serde_json::{Value, json};
use support::replay::style;
use support::{Builder, ReplayHost, page};

fn run(rule: &str, snap: &Snapshot, host: &mut ReplayHost) -> Value {
    let opts = RunOptions::for_rules(&[rule]).unwrap();
    let out = glance_a11y::run(snap, host, &opts).unwrap();
    serde_json::from_str::<Value>(&out.to_json().unwrap()).unwrap()["rules"][0].clone()
}

/// The rule's outcome and the (group, id, data) of the checks listed for its one node.
fn one(
    rule: &str,
    build: impl FnOnce(&mut Builder, NodeId, &mut ReplayHost),
) -> (String, Vec<(String, String, Value)>) {
    let (mut b, body) = page(Some("en"));
    let mut host = ReplayHost::new().with_default_style();
    build(&mut b, body, &mut host);
    let snap = b.build();
    let r = run(rule, &snap, &mut host);
    let result = r["result"].as_str().unwrap().to_string();
    let node = ["passes", "violations", "incomplete"]
        .iter()
        .find_map(|g| r[g].as_array().and_then(|a| a.first()).cloned());
    let checks = node.map_or_else(Vec::new, |n| {
        ["any", "all", "none"]
            .iter()
            .flat_map(|g| {
                n[g].as_array()
                    .unwrap()
                    .iter()
                    .map(|c| {
                        (
                            g.to_string(),
                            c["id"].as_str().unwrap().to_string(),
                            c["data"].clone(),
                        )
                    })
                    .collect::<Vec<_>>()
            })
            .collect()
    });
    (result, checks)
}

fn ids(checks: &[(String, String, Value)]) -> Vec<&str> {
    checks.iter().map(|(_, id, _)| id.as_str()).collect()
}

fn img(attrs: &'static [(&'static str, &'static str)]) -> (String, Vec<(String, String, Value)>) {
    one("image-alt", |b, body, _| {
        b.el(Some(body), "img", attrs);
    })
}

#[test]
fn image_alt_cases() {
    let (r, c) = img(&[("alt", "Logo")]);
    assert_eq!(
        (r.as_str(), ids(&c)),
        ("passed", vec!["has-alt", "alt-space-value"])
    );
    let (r, c) = img(&[]);
    assert_eq!(r, "failed");
    assert_eq!(
        ids(&c),
        vec![
            "has-alt",
            "aria-label",
            "aria-labelledby",
            "non-empty-title",
            "presentational-role"
        ]
    );
    assert_eq!(c[3].2, json!({"messageKey": "noAttr"}));
    assert_eq!(c[4].2, Value::Null);
    let (r, c) = img(&[("alt", "")]);
    assert_eq!(r, "passed");
    assert_eq!(
        c[1],
        (
            "any".into(),
            "presentational-role".into(),
            json!({"role": "presentation"})
        )
    );
    let (r, c) = img(&[("alt", "\u{a0}")]);
    assert_eq!((r.as_str(), ids(&c)), ("failed", vec!["alt-space-value"]));
    assert_eq!(img(&[("role", "none")]).1[0].2, json!({"role": "none"}));
    assert_eq!(img(&[("title", "Logo")]).1[0].1, "non-empty-title");
    assert_eq!(img(&[("aria-labelledby", "nope")]).0, "failed");
    let (_, c) = img(&[("role", "presentation"), ("tabindex", "0")]);
    assert_eq!(c[4].2, json!({"messageKey": "focusable", "role": "img"}));
    let (_, c) = img(&[("role", "none"), ("aria-live", "polite")]);
    assert_eq!(c[4].2, json!({"messageKey": "globalAria", "role": "img"}));
    let (_, c) = img(&[("role", "none"), ("aria-live", "polite"), ("tabindex", "0")]);
    assert_eq!(c[4].2, json!({"messageKey": "both", "role": "img"}));
    assert_eq!(img(&[("role", "button")]).0, "failed");
    let (r, c) = img(&[("alt", ""), ("aria-label", "Logo")]);
    assert_eq!(
        (r.as_str(), ids(&c)),
        ("passed", vec!["has-alt", "aria-label", "alt-space-value"])
    );
}

#[test]
fn image_alt_applicability() {
    assert_eq!(img(&[("aria-hidden", "true")]).0, "inapplicable");
    let hidden = one("image-alt", |b, body, h| {
        let i = b.el(Some(body), "img", &[]);
        h.styles.insert(i.0, style(&[("display", "none")]));
    });
    assert_eq!(hidden.0, "inapplicable");
    let labelled = one("image-alt", |b, body, _| {
        let s = b.el(Some(body), "span", &[("id", "l")]);
        b.text(s, "Logo");
        b.el(Some(body), "img", &[("aria-labelledby", "l")]);
    });
    assert_eq!(ids(&labelled.1), vec!["aria-labelledby", "alt-space-value"]);
}

fn button(
    build: impl FnOnce(&mut Builder, NodeId, &mut ReplayHost),
) -> (String, Vec<(String, String, Value)>) {
    one("button-name", build)
}

#[test]
fn button_name_cases() {
    let (r, c) = button(|b, body, _| {
        let n = b.el(Some(body), "button", &[]);
        b.text(n, "Save");
    });
    assert_eq!(
        (r.as_str(), ids(&c)),
        ("passed", vec!["button-has-visible-text"])
    );
    let (r, c) = button(|b, body, _| {
        b.el(Some(body), "button", &[]);
    });
    assert_eq!(r, "failed");
    assert_eq!(ids(&c).len(), 7);
    let (_, c) = button(|b, body, _| {
        b.el(Some(body), "button", &[("role", "presentation")]);
    });
    assert_eq!(c[6].2, json!({"messageKey": "focusable", "role": "button"}));
    let (r, c) = button(|b, body, _| {
        b.el(
            Some(body),
            "button",
            &[("role", "presentation"), ("disabled", "")],
        );
    });
    assert_eq!(
        (r.as_str(), c[0].2.clone()),
        ("passed", json!({"role": "presentation"}))
    );
    let (_, c) = button(|b, body, _| {
        b.el(Some(body), "button", &[("title", " ")]);
    });
    assert_eq!(c[3].2, json!({"messageKey": "emptyAttr"}));
    let (r, _) = button(|b, body, h| {
        let n = b.el(Some(body), "button", &[]);
        let s = b.el(Some(n), "span", &[]);
        b.text(s, "Save");
        h.styles.insert(s.0, style(&[("visibility", "hidden")]));
    });
    assert_eq!(r, "failed");
}

#[test]
fn button_name_labels() {
    let (r, c) = button(|b, body, _| {
        let l = b.el(Some(body), "label", &[("for", "b")]);
        b.text(l, "Save");
        b.el(Some(body), "button", &[("id", "b")]);
    });
    assert_eq!(
        (r.as_str(), c[0].1.as_str(), c[0].2.clone()),
        ("passed", "explicit-label", json!({"explicitLabel": "Save"}))
    );
    let (r, c) = button(|b, body, _| {
        let l = b.el(Some(body), "label", &[]);
        b.text(l, "Save ");
        b.el(Some(l), "button", &[]);
    });
    assert_eq!(
        (r.as_str(), c[0].2.clone()),
        ("passed", json!({"implicitLabel": "Save"}))
    );
    let (_, c) = button(|b, body, h| {
        let l = b.el(Some(body), "label", &[("for", "b")]);
        b.text(l, "Save");
        h.styles.insert(l.0, style(&[("display", "none")]));
        b.el(Some(body), "button", &[("id", "b")]);
    });
    assert_eq!(
        (c[0].1.as_str(), c[0].2.clone()),
        ("explicit-label", Value::Null)
    );
    let (r, c) = button(|b, body, _| {
        let l = b.el(Some(body), "label", &[]);
        b.el(Some(l), "button", &[]);
    });
    assert_eq!(
        (r.as_str(), c[4].2.clone()),
        ("failed", json!({"implicitLabel": ""}))
    );
}

#[test]
fn button_name_applicability() {
    let r = button(|b, body, _| {
        let d = b.el(Some(body), "div", &[("aria-hidden", "true")]);
        b.el(Some(d), "button", &[]);
        b.el(Some(body), "input", &[("type", "button")]);
        b.el(Some(body), "div", &[("role", "button")]);
    });
    assert_eq!(r.0, "inapplicable");
}
