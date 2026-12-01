//! Computed style is read one group at a time (schema/styles.json groups): a group is read from
//! the host on its first use for an element and kept, and the other groups are not read.

mod support;

use glance_a11y::host::Pseudo;
use glance_a11y::page::Page;
use glance_a11y::style::{GroupStyle, STYLE_PROPERTIES, StyleGroup, StyleRow};
use support::page;
use support::replay::ReplayHost;

#[test]
fn the_groups_partition_the_properties() {
    let mut seen: Vec<&str> = StyleGroup::ALL
        .iter()
        .flat_map(|g| g.properties().iter().copied())
        .collect();
    seen.sort_unstable();
    let mut all = STYLE_PROPERTIES.to_vec();
    all.sort_unstable();
    assert_eq!(seen, all);
}

/// A valid computed value for every property, distinct per property where the type allows.
fn value(p: &str) -> String {
    match p {
        "display" => "inline".into(),
        "visibility" | "content-visibility" => "visible".into(),
        "position" => "absolute".into(),
        "overflow-x" => "hidden".into(),
        "overflow-y" => "scroll".into(),
        "font-style" => "italic".into(),
        "float" => "left".into(),
        "pointer-events" => "none".into(),
        "opacity" | "font-weight" => "0.5".into(),
        other => format!("v-{other}"),
    }
}

#[test]
fn a_group_parsed_from_its_values_is_that_group_of_the_full_row() {
    let all: Vec<String> = STYLE_PROPERTIES.iter().map(|p| value(p)).collect();
    let row = StyleRow::parse(&all.iter().map(String::as_str).collect::<Vec<_>>()).unwrap();
    for g in StyleGroup::ALL {
        let own: Vec<String> = g.properties().iter().map(|p| value(p)).collect();
        let own: Vec<&str> = own.iter().map(String::as_str).collect();
        assert_eq!(GroupStyle::parse(g, &own).unwrap(), row.group(g), "{g:?}");
    }
}

#[test]
fn each_group_is_read_once_and_only_when_asked_for() {
    let (b, body) = page(None);
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    let page = Page::new(&snap, &mut host);
    let layout = StyleGroup::Layout.properties();
    assert!(layout.contains(&"display") && layout.contains(&"position"));
    assert!(
        StyleGroup::Background
            .properties()
            .contains(&"background-color")
    );
    let s = page.style(body, Pseudo::None);
    s.display().unwrap();
    s.position().unwrap();
    page.style(body, Pseudo::None).display().unwrap();
    s.background_color().unwrap();
    drop(page);
    assert_eq!(host.calls, 2, "layout once, background once, nothing else");
}

#[test]
fn a_group_of_an_element_without_computed_style_is_uncomputed() {
    let empty = vec![""; StyleGroup::Layout.properties().len()];
    let GroupStyle::Layout(l) = GroupStyle::parse(StyleGroup::Layout, &empty).unwrap() else {
        panic!("layout group expected");
    };
    assert_eq!(l.display, glance_a11y::style::Display::Uncomputed);
}
