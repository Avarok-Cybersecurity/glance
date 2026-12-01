//! link-in-text-block: a link with a generated `::before` or `::after` cannot be told apart by
//! style (docs/spec/rules-visual-link-in-text-block.md, #pseudo-content).

mod support;

use serde_json::{Value, json};
use support::outcome::link::run_link;

const BEFORE: &str = "This is a paragraph of text with ";
const AFTER: &str = " and more words after it.";
const GREY: (&str, &str) = ("color", "rgb(51, 51, 51)");

#[test]
fn generated_content_makes_the_style_check_incomplete() {
    let g = run_link(BEFORE, AFTER, &[GREY], "\"x\"");
    assert_eq!(g[0].0, "incomplete");
    let want = json!({"messageKey": "pseudoContent"});
    assert_eq!(g[0].1, vec![("link-in-text-block-style".to_string(), want)]);
    let empty = run_link(BEFORE, AFTER, &[GREY], "\"\"");
    assert_eq!(
        empty[0].0, "incomplete",
        "an empty string is generated content"
    );
}

#[test]
fn a_passing_check_still_passes_with_generated_content() {
    let underline = [GREY, ("text-decoration-line", "underline")];
    let g = run_link(BEFORE, AFTER, &underline, "\"x\"");
    assert_eq!(g[0].0, "passes");
    assert_eq!(
        g[0].1,
        vec![("link-in-text-block-style".to_string(), Value::Null)]
    );
    let black = [("color", "rgb(0, 0, 0)")];
    assert_eq!(run_link(BEFORE, AFTER, &black, "\"x\"")[0].0, "passes");
}

#[test]
fn no_generated_content_leaves_the_link_failing() {
    assert_eq!(run_link(BEFORE, AFTER, &[GREY], "none")[0].0, "violations");
    assert_eq!(
        run_link(BEFORE, AFTER, &[GREY], "normal")[0].0,
        "violations"
    );
}
