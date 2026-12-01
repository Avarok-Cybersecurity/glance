//! aria-hidden-body, aria-hidden-focus and modal inertness over hand-built snapshots
//! (docs/spec/rules-aria-hidden.md).

mod support;

use glance_a11y::facts::at::{is_blocked_by_modal, is_hidden_for_at};
use glance_a11y::facts::focus::is_focusable;
use glance_a11y::snapshot::NodeId;
use serde_json::Value;
use support::rules::{all_nodes, result, run_rule};
use support::{Builder, ReplayHost, page, with_page};

const F: &str = "aria-hidden-focus";

fn body_rule(attrs: &'static [(&'static str, &'static str)]) -> Value {
    run_rule("aria-hidden-body", &[], |b, body, _| {
        for (k, v) in attrs {
            b.set_attr(body, k, v);
        }
    })
}

#[test]
fn hidden_body() {
    assert_eq!(result(&body_rule(&[])), "passed");
    assert_eq!(result(&body_rule(&[("aria-hidden", "TRUE")])), "failed");
    assert_eq!(result(&body_rule(&[("aria-hidden", "foo")])), "passed");
}

/// The failing (or reviewed) checks of the only node, each with its related node ids.
fn listed(r: &Value) -> Vec<(String, Vec<u64>)> {
    let node = all_nodes(r)[0];
    node["all"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|_| r["result"] != "passed")
        .map(|c| {
            let rel = c["related"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| x["node"].as_u64().unwrap());
            (c["id"].as_str().unwrap().to_string(), rel.collect())
        })
        .collect()
}

fn hidden(build: impl FnOnce(&mut Builder, NodeId)) -> Value {
    run_rule(F, &[], |b, body, _| {
        let d = b.el(Some(body), "div", &[("aria-hidden", "true")]);
        build(b, d);
    })
}

#[test]
fn focusable_kinds_and_order() {
    let mut ids = (0, 0);
    let r = hidden(|b, d| {
        ids.0 = b.el(Some(d), "a", &[("href", "#")]).0 as u64;
        ids.1 = b.el(Some(d), "input", &[]).0 as u64;
        b.el(Some(d), "button", &[("tabindex", "-1")]);
        b.el(Some(d), "button", &[("disabled", "")]);
    });
    let want = vec![
        ("focusable-disabled".to_string(), vec![ids.1]),
        ("focusable-not-tabbable".to_string(), vec![ids.0]),
    ];
    assert_eq!((result(&r), listed(&r)), ("failed", want));
    assert_eq!(
        result(&hidden(|b, d| {
            b.el(Some(d), "p", &[]);
        })),
        "passed"
    );
}

#[test]
fn selection_is_exact_and_outermost() {
    let r = run_rule(F, &[], |b, body, _| {
        let outer = b.el(Some(body), "div", &[("aria-hidden", "true")]);
        b.el(Some(outer), "div", &[("aria-hidden", "true")]);
        b.el(Some(body), "div", &[("aria-hidden", "TRUE")]);
    });
    assert_eq!(all_nodes(&r).len(), 1);
}

#[test]
fn open_dialogs_ask_for_review() {
    let r = run_rule(F, &[], |b, body, _| {
        let d = b.el(Some(body), "div", &[("aria-hidden", "true")]);
        b.el(Some(d), "button", &[]);
        b.el(
            Some(body),
            "div",
            &[("role", "button"), ("aria-modal", "true")],
        );
    });
    assert_eq!(
        (result(&r), listed(&r)[0].0.as_str()),
        ("cantTell", "focusable-modal-open")
    );
    for attrs in [&[("role", "DIALOG")][..], &[("role", "alertdialog")][..]] {
        let r = run_rule(F, &[], |b, body, _| {
            let d = b.el(Some(body), "div", &[("aria-hidden", "true")]);
            b.el(Some(d), "button", &[]);
            b.el(Some(body), "div", attrs);
        });
        assert_eq!(result(&r), "failed");
    }
}

#[test]
fn a_modal_dialog_makes_the_rest_inert() {
    let (mut b, body) = page(Some("en"));
    let behind = b.el(Some(body), "button", &[]);
    let dialog = b.el(Some(body), "dialog", &[("open", "")]);
    let inside = b.el(Some(dialog), "button", &[]);
    b.modal(dialog);
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    with_page(&snap, &mut host, |p| {
        assert!(is_blocked_by_modal(p, behind) && is_hidden_for_at(p, behind).unwrap());
        assert!(!is_focusable(p, behind).unwrap());
        assert!(!is_blocked_by_modal(p, dialog) && !is_blocked_by_modal(p, inside));
        assert!(is_focusable(p, inside).unwrap());
    });
}

#[test]
fn a_document_with_a_frame_element_is_never_blocked_by_its_modal() {
    let (mut b, body) = page(Some("en"));
    let behind = b.el(Some(body), "button", &[]);
    b.el(Some(body), "iframe", &[("style", "display:none")]);
    let dialog = b.el(Some(body), "dialog", &[("open", "")]);
    b.modal(dialog);
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    with_page(&snap, &mut host, |p| {
        assert!(!is_blocked_by_modal(p, behind) && !is_hidden_for_at(p, behind).unwrap());
        assert!(is_focusable(p, behind).unwrap());
    });
}
