//! Fast mode: the `fast` run option reaches the core as a required field, and with no trades
//! made a fast run reports exactly what an exact run reports (docs/COMPAT.md, Fast mode).

mod support;

use glance_a11y::RunOptions;
use support::{ReplayHost, page};

const BASE: &str = r#""rules":[],"checks":{},"page":true,"initiator":true,"inFocusOrder":true,"hostShown":true,"selectors":true,"ancestry":false,"xpath":false,"absolutePaths":false,"resultTypes":null"#;

fn parse(extra: &str) -> Result<RunOptions, glance_a11y::EngineError> {
    RunOptions::from_json(&format!("{{{BASE}{extra}}}"))
}

#[test]
fn a_request_without_fast_is_rejected() {
    let err = parse("").unwrap_err();
    assert!(err.message.contains("fast"), "{}", err.message);
}

#[test]
fn fast_is_read_from_the_options_json() {
    assert!(parse(r#","fast":true"#).unwrap().fast);
    assert!(!parse(r#","fast":false"#).unwrap().fast);
}

#[test]
fn a_fast_field_that_is_not_a_boolean_rejects_the_run() {
    assert!(parse(r#","fast":"yes""#).is_err());
    assert!(parse(r#","fast":1"#).is_err());
    assert!(parse(r#","fast":null"#).is_err());
}

#[test]
fn default_options_are_exact() {
    assert!(!RunOptions::for_rules(&["html-has-lang"]).unwrap().fast);
}

#[test]
fn with_no_trades_fast_and_exact_runs_are_identical() {
    let (mut b, body) = page(None);
    b.el(Some(body), "blink", &[]);
    let snap = b.build();
    let mut opts = RunOptions::for_rules(&["html-has-lang", "blink"]).unwrap();
    let run = |opts: &RunOptions| {
        let mut host = ReplayHost::new().with_default_style();
        glance_a11y::run(&snap, &mut host, opts)
            .unwrap()
            .to_json()
            .unwrap()
    };
    let exact = run(&opts);
    opts.fast = true;
    assert_eq!(run(&opts), exact);
}

#[test]
fn a_page_is_exact_unless_the_run_is_fast() {
    let (b, _) = page(None);
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    let exact = glance_a11y::page::Page::new(&snap, &mut host);
    assert!(!exact.fast());
    assert!(exact.fast_mode(true).fast());
}
