//! `StringTable::is` agrees with comparing `get`'s string, for any table and probe, multi-byte
//! characters and empty strings included.

use glance_a11y::snapshot::StringTable;
use proptest::prelude::*;

fn word() -> impl Strategy<Value = String> {
    prop_oneof![Just(String::new()), "[a-c]{1,3}", "[éß中😀a]{1,3}",].boxed()
}

proptest! {
    #[test]
    fn is_matches_get(strings in proptest::collection::vec(word(), 1..8), probe in word()) {
        let table = StringTable::from_strings(&strings).expect("table");
        for id in 0..table.len() as u32 {
            prop_assert_eq!(table.is(id, &probe), table.get(id) == probe);
            prop_assert!(table.is(id, table.get(id)));
        }
    }
}

#[test]
fn a_prefix_or_extension_is_not_the_string() {
    let table = StringTable::from_strings(&["ab", "abc", ""]).expect("table");
    assert!(table.is(0, "ab"));
    assert!(!table.is(0, "a"));
    assert!(!table.is(0, "abc"));
    assert!(table.is(2, ""));
    assert!(!table.is(2, "a"));
}
