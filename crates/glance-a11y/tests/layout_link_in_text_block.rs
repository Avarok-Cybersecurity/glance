//! link-in-text-block over hand-built snapshots (docs/spec/rules-visual-link-in-text-block.md).

mod support;

use serde_json::{Value, json};
use support::outcome::{nodes, run_rule};
use support::replay::{rect, style};
use support::{ReplayHost, page};

type Groups = Vec<(String, Vec<(String, Value)>)>;

/// `<p>` holding `before`, an inline link styled `link`, then `after`.
fn run_in(before: &str, after: &str, link: &[(&str, &str)]) -> Groups {
    let (mut b, body) = page(Some("en"));
    let p = b.el(Some(body), "p", &[]);
    b.text(p, before);
    let a = b.el(Some(p), "a", &[("href", "#")]);
    b.text(a, "a link");
    b.text(p, after);
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    host.styles.insert(
        a.0,
        style(&[[("display", "inline")].as_slice(), link].concat()),
    );
    host.boxes.insert(a.0, rect(100.0, 8.0, 40.0, 18.0));
    host.paint = Some(vec![
        (a.0, rect(100.0, 8.0, 40.0, 18.0)),
        (p.0, rect(8.0, 8.0, 600.0, 18.0)),
    ]);
    nodes(&run_rule("link-in-text-block", &snap, &mut host, &[]))
}

fn run(before: &str, link: &[(&str, &str)]) -> Groups {
    run_in(before, " and more words after it.", link)
}

const BEFORE: &str = "This is a paragraph of text with ";

#[test]
fn a_dark_grey_link_in_black_text_fails_on_colour_and_style() {
    let g = run(BEFORE, &[("color", "rgb(51, 51, 51)")]);
    assert_eq!(g[0].0, "violations");
    let want = json!({"messageKey": "fgContrast", "contrastRatio": 1.66, "requiredContrastRatio": 3,
        "nodeColor": "#333333", "parentColor": "#000000"});
    assert_eq!(g[0].1[0], ("link-in-text-block".to_string(), want));
    assert_eq!(
        g[0].1[1],
        ("link-in-text-block-style".to_string(), Value::Null)
    );
}

#[test]
fn an_underline_or_a_visible_bottom_border_passes() {
    let grey = ("color", "rgb(51, 51, 51)");
    assert_eq!(
        run(BEFORE, &[grey, ("text-decoration-line", "underline")])[0].0,
        "passes"
    );
    assert_eq!(
        run(BEFORE, &[grey, ("border-bottom-width", "1px")])[0].0,
        "passes"
    );
    let clear = [
        grey,
        ("border-bottom-width", "1px"),
        ("border-bottom-color", "rgba(0, 0, 0, 0)"),
    ];
    assert_eq!(run(BEFORE, &clear)[0].0, "violations");
}

#[test]
fn a_background_with_contrast_passes_a_link_whose_colour_lacks_it() {
    let g = run(
        BEFORE,
        &[
            ("color", "rgb(51, 51, 51)"),
            ("background-color", "rgb(0, 0, 0)"),
        ],
    );
    assert_eq!(g[0].0, "passes");
}

#[test]
fn a_link_with_no_more_text_around_it_than_its_own_is_not_tested() {
    assert!(run_in("Hi ", "", &[("color", "rgb(51, 51, 51)")]).is_empty());
    assert_eq!(
        run_in("Hi there ", "", &[("color", "rgb(51, 51, 51)")]).len(),
        1
    );
}
