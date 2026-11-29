//! Language tag acceptance, docs/spec/concepts-focus-lang.md and the lang rules in
//! rules-structure-media-document.md.
use glance_a11y::lang::{
    REGISTRY_FILE_DATE, is_registered_primary, is_valid_lang, is_valid_lang_in, primary_subtag,
    same_primary_subtag,
};

#[test]
fn spec_table_accepted_values() {
    let values = "en EN en-US zh-Hant fil cmn yue jbo tlh aaa iw ji mo sh zxx und mis mul qaa \
                  en- en--US -en en-zzzzzzzzz pt-BR fr";
    for v in values.split(' ').chain(["  en  "]) {
        assert!(is_valid_lang(v), "{v:?} should be valid");
    }
}

#[test]
fn spec_table_rejected_values() {
    let values = "en_US eng xx abcd qab qtz qqq x-pig i-klingon x-private xyz english zz-US \
                  zz-invalid";
    for v in values.split(' ').chain(["", " ", "\t\n"]) {
        assert!(!is_valid_lang(v), "{v:?} should be invalid");
    }
}

#[test]
fn primary_subtag_is_trimmed_text_before_first_hyphen() {
    assert_eq!(primary_subtag("  en-US "), "en");
    assert_eq!(primary_subtag("EN"), "EN");
    assert_eq!(primary_subtag("-en"), "");
    assert_eq!(primary_subtag("en_US"), "en_US");
    assert_eq!(primary_subtag("   "), "");
}

#[test]
fn primary_comparison_ignores_case_and_region() {
    assert!(same_primary_subtag("en-US", "en-GB"));
    assert!(same_primary_subtag("EN", "en"));
    assert!(!same_primary_subtag("en", "fr"));
}

#[test]
fn registered_primary_rejects_non_letters_and_odd_lengths() {
    assert!(is_registered_primary("de"));
    assert!(is_registered_primary("DE"));
    assert!(!is_registered_primary("d"));
    assert!(!is_registered_primary("d3"));
    assert!(!is_registered_primary("deut"));
    assert!(!is_registered_primary("dé"));
    assert!(!is_registered_primary(""));
}

#[test]
fn option_value_list_replaces_the_registry() {
    assert!(is_valid_lang_in("xyz-US", &["xyz"]));
    assert!(is_valid_lang_in("XYZ", &["xyz"]));
    assert!(!is_valid_lang_in("en", &["xyz"]));
    assert!(!is_valid_lang_in(" ", &["xyz"]));
}

#[test]
fn registry_date_is_recorded() {
    assert_eq!(REGISTRY_FILE_DATE.len(), 10);
    assert!(REGISTRY_FILE_DATE.starts_with("20"));
}
