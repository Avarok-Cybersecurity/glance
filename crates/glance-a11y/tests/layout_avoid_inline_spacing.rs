//! avoid-inline-spacing over hand-built snapshots (docs/spec/rules-visual-layout.md).

mod support;

use glance_a11y::host::InlineDeclaration;
use serde_json::{Value, json};
use support::outcome::{nodes, run_rule};
use support::replay::{rect, style};
use support::{ReplayHost, page};

fn decl(name: &str, value: &str, important: bool) -> InlineDeclaration {
    InlineDeclaration {
        name: name.into(),
        value: value.into(),
        important,
    }
}

/// A `<p style>` holding one text node laid out in `lines` runs, with `computed` styles.
fn run(
    inline: Vec<InlineDeclaration>,
    computed: &[(&str, &str)],
    lines: usize,
    options: &[(&str, Value)],
) -> Vec<(String, Vec<(String, Value)>)> {
    let (mut b, body) = page(Some("en"));
    let p = b.el(Some(body), "p", &[("style", "x")]);
    let t = b.text(p, "Some text");
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    host.styles.insert(p.0, style(computed));
    host.inline.insert(p.0, inline);
    let runs = (0..lines)
        .map(|i| rect(8.0, 8.0 + 22.0 * i as f64, 60.0, 18.0))
        .collect();
    host.text_rects.insert(t.0, runs);
    let r = run_rule("avoid-inline-spacing", &snap, &mut host, options);
    nodes(&r)
}

#[test]
fn important_spacing_below_the_minimum_fails_in_font_size_units() {
    let n = run(
        vec![decl("word-spacing", "2px", true)],
        &[("word-spacing", "2px")],
        1,
        &[],
    );
    assert_eq!(n[0].0, "violations");
    assert_eq!(
        n[0].1,
        vec![(
            "important-word-spacing".into(),
            json!({"value": 0.13, "minValue": 0.16})
        )]
    );
}

#[test]
fn normal_letter_spacing_counts_as_zero() {
    let n = run(vec![decl("letter-spacing", "normal", true)], &[], 1, &[]);
    assert_eq!(
        n[0].1,
        vec![(
            "important-letter-spacing".into(),
            json!({"value": 0.0, "minValue": 0.12})
        )]
    );
}

#[test]
fn spacing_without_important_is_not_judged() {
    let n = run(
        vec![decl("letter-spacing", "0px", false)],
        &[("letter-spacing", "0px")],
        1,
        &[],
    );
    assert_eq!(n[0].0, "passes");
    assert!(n[0].1.iter().all(|(_, d)| d.is_null()));
}

#[test]
fn line_height_is_judged_only_over_several_lines() {
    let one = run(
        vec![decl("line-height", "1", true)],
        &[("line-height", "16px")],
        1,
        &[],
    );
    assert_eq!(one[0].0, "passes");
    assert_eq!(one[0].1[2], ("important-line-height".into(), Value::Null));
    let two = run(
        vec![decl("line-height", "1.25", true)],
        &[("line-height", "20px")],
        2,
        &[],
    );
    assert_eq!(
        two[0].1,
        vec![(
            "important-line-height".into(),
            json!({"value": 1.25, "minValue": 1.5})
        )]
    );
}

#[test]
fn configured_options_replace_the_defaults() {
    let opt = json!({"cssProperty": "letter-spacing", "minValue": 0.2});
    let n = run(
        vec![decl("letter-spacing", "0.15em", true)],
        &[("letter-spacing", "2.4px")],
        1,
        &[("important-letter-spacing", opt)],
    );
    assert_eq!(n[0].1[0].1, json!({"value": 0.15, "minValue": 0.2}));
    let no_property = run(
        vec![decl("letter-spacing", "0px", true)],
        &[("letter-spacing", "0px")],
        1,
        &[("important-letter-spacing", json!({"minValue": 0.2}))],
    );
    assert_eq!(no_property[0].0, "passes");
}
