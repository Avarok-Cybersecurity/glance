//! The shared facts on pages recorded in Chromium (conformance/cases/facts/*.html, recorded to
//! conformance/snapshots/facts-*.json by scripts/record-snapshot.mjs), so they are checked
//! without a browser. Each page states the spec's expectation on the element itself:
//! `data-vis` (hidden for everyone, visible to AT, visible on screen as 0/1), `data-role` (the
//! effective role, "" for none), `data-focus` (focusable, tabbable as 0/1), `data-name` (the
//! accessible name) and `data-lang` (the inherited language).

mod support;

use glance_a11y::facts::at::is_visible_to_screen_readers;
use glance_a11y::facts::focus::{is_focusable, is_tabbable};
use glance_a11y::facts::lang::lang_of;
use glance_a11y::facts::name::accessible_name;
use glance_a11y::facts::roles::role;
use glance_a11y::facts::visibility::{is_hidden_for_everyone, is_visible_on_screen};
use glance_a11y::page::Page;
use glance_a11y::snapshot::NodeId;
use support::replay::load;
use support::with_page;

type Fact = fn(&Page<'_>, NodeId) -> String;

fn bits(v: &[bool]) -> String {
    v.iter().map(|&b| if b { '1' } else { '0' }).collect()
}

const FACTS: &[(&str, Fact)] = &[
    ("data-vis", |p, n| {
        bits(&[
            is_hidden_for_everyone(p, n).unwrap(),
            is_visible_to_screen_readers(p, n).unwrap(),
            is_visible_on_screen(p, n).unwrap(),
        ])
    }),
    ("data-role", |p, n| {
        role(p, n).unwrap().unwrap_or("").to_string()
    }),
    ("data-focus", |p, n| {
        bits(&[is_focusable(p, n).unwrap(), is_tabbable(p, n).unwrap()])
    }),
    ("data-name", |p, n| {
        accessible_name(p, n).unwrap().to_string()
    }),
    ("data-lang", |p, n| lang_of(p, n).unwrap_or("-").to_string()),
];

/// Every expectation on the page, checked; returns how many were checked.
fn check(page: &str, json: &str) -> usize {
    let (snap, mut host) = load(json);
    let mut wrong = Vec::new();
    let mut count = 0;
    with_page(&snap, &mut host, |p| {
        for n in snap.nodes().filter(|&n| snap.is_element(n)) {
            for (attr, fact) in FACTS {
                let Some(want) = snap.attr(n, attr) else {
                    continue;
                };
                count += 1;
                let got = fact(p, n);
                if got != want {
                    let text: String = snap.children(n).map(|c| snap.text(c)).collect();
                    wrong.push(format!(
                        "<{} {attr}={want:?}> {text:?}: got {got:?}",
                        snap.tag(n)
                    ));
                }
            }
        }
    });
    assert!(wrong.is_empty(), "{page}:\n{}", wrong.join("\n"));
    count
}

macro_rules! page {
    ($test:ident, $name:literal, $count:literal) => {
        #[test]
        fn $test() {
            let json = include_str!(concat!(
                "../../../conformance/snapshots/facts-",
                $name,
                ".json"
            ));
            let n = check($name, json);
            assert_eq!(n, $count, "{}: expectations found on the page", $name);
        }
    };
}

page!(visibility_page, "visibility", 35);
page!(roles_page, "roles", 71);
page!(focus_page, "focus", 31);
page!(names_page, "names", 58);
page!(lang_page, "lang", 6);
