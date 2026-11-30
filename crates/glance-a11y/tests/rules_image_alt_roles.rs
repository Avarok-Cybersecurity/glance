//! image-alt applicability under explicit roles, and presentational roles in fallback lists
//! (differential cases image-alt/24-39).

mod support;

use serde_json::Value;
use support::rules::{data, result, run_rule};

fn img(role: &'static str) -> Value {
    run_rule("image-alt", &[], |b, body, _| {
        b.el(Some(body), "img", &[("src", "x.png"), ("role", role)]);
    })
}

#[test]
fn single_token_roles_outside_the_kept_set_exclude_the_image() {
    for role in [
        "graphics-symbol",
        "GRAPHICS-SYMBOL",
        " tab ",
        "heading",
        "region",
        "grid",
    ] {
        assert_eq!(result(&img(role)), "inapplicable", "{role}");
    }
}

#[test]
fn kept_roles_and_fallback_lists_keep_the_rule() {
    let kept = [
        "img",
        "button",
        "listbox",
        "dialog",
        "meter",
        "doc-cover",
        "foo",
        "widget",
        "generic",
        "",
        "graphics-symbol img",
        "img tab",
    ];
    for role in kept {
        assert_eq!(result(&img(role)), "failed", "{role}");
    }
}

#[test]
fn a_presentational_role_in_a_fallback_list_does_not_count() {
    assert_eq!(result(&img("none")), "passed");
    for role in ["none foo", "foo none", "presentation img"] {
        let r = img(role);
        assert_eq!(result(&r), "failed", "{role}");
        assert_eq!(data(&r, "presentational-role"), Some(Value::Null), "{role}");
    }
}
