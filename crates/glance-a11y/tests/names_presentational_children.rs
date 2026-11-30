//! An element whose own role (a single role token) has presentational children and does not
//! take its name from content gets no name from its content (observed on link-name and
//! button-name); several tokens, or such a role on a descendant, change nothing.

mod rule_support;
mod support;

use rule_support::one_el;

fn link(role: &str) -> String {
    one_el(
        "link-name",
        "a",
        &[("href", "#"), ("role", role)],
        Some("x"),
    )
    .result
}

#[test]
fn a_single_presentational_role_names_nothing_from_content() {
    for role in [
        "img",
        "image",
        "progressbar",
        "separator",
        "math",
        "IMG",
        " img ",
    ] {
        assert_eq!(link(role), "failed", "{role}");
    }
    let r = one_el("button-name", "button", &[("role", "img")], Some("x"));
    assert_eq!(r.result, "failed");
}

#[test]
fn content_roles_and_several_tokens_still_name_from_content() {
    for role in [
        "button", "checkbox", "tab", "link", "generic", "none", "img link", "img img",
    ] {
        assert_eq!(link(role), "passed", "{role}");
    }
}
