//! Attribute value validation: rules-aria-attrs-valid.md and rules-aria-tables-values.md §1.
use glance_a11y::aria::{
    AttrValueCheck, AttrValueType, IdRefPolicy, ReviewKey, attr_value_type, idref_policy,
    validate_attr_value,
};

use AttrValueCheck::{Invalid, NeedsReview, Valid};

fn check(name: &str, value: &str) -> AttrValueCheck {
    validate_attr_value(name, value).unwrap_or_else(|| panic!("{name} is unknown"))
}

/// (attribute, value, outcome) from the black-box cases and the parsing notes.
const CASES: &[(&str, &str, AttrValueCheck)] = &[
    ("aria-checked", "true", Valid),
    ("aria-checked", "yes", Invalid),
    ("aria-checked", " true ", Invalid),
    ("aria-checked", "", NeedsReview(ReviewKey::Empty)),
    ("aria-checked", "MIXED", Valid),
    ("aria-checked", "undefined", Valid),
    ("aria-current", "x", NeedsReview(ReviewKey::AriaCurrent)),
    ("aria-current", "PAGE", Valid),
    ("aria-current", "", Valid),
    ("aria-haspopup", "", Valid),
    ("aria-haspopup", "dialog", Valid),
    ("aria-haspopup", "popover", Invalid),
    ("aria-level", "0", Invalid),
    ("aria-level", "7", Valid),
    ("aria-level", "+2", Valid),
    ("aria-level", "01", Valid),
    ("aria-level", "1.5", Invalid),
    ("aria-level", "1e3", Invalid),
    ("aria-level", " 3 ", Invalid),
    ("aria-level", "  3 ", Invalid),
    ("aria-level", "", NeedsReview(ReviewKey::Empty)),
    ("aria-valuenow", "1e3", Invalid),
    ("aria-valuenow", ".5", Valid),
    ("aria-valuenow", "-3", Valid),
    ("aria-valuenow", "1.5", Valid),
    ("aria-valuenow", "Infinity", Invalid),
    ("aria-valuenow", "0x10", Invalid),
    ("aria-valuenow", "", NeedsReview(ReviewKey::Empty)),
    ("aria-colspan", "0", Invalid),
    ("aria-colspan", "1", Valid),
    ("aria-rowspan", "0", Valid),
    ("aria-rowspan", "-1", Invalid),
    ("aria-setsize", "-1", Valid),
    ("aria-setsize", "0", Valid),
    ("aria-colcount", "-1", Valid),
    ("aria-rowcount", "0", Valid),
    ("aria-posinset", "0", Invalid),
    ("aria-relevant", "  text  ", Valid),
    ("aria-relevant", "additions text", Valid),
    ("aria-relevant", "additions nope", Invalid),
    ("aria-relevant", "TEXT", Invalid),
    ("aria-dropeffect", "copy Move", Invalid),
    ("aria-relevant", "", NeedsReview(ReviewKey::Empty)),
    ("aria-dropeffect", "copy move", Valid),
    ("aria-hidden", "TRUE", Valid),
    ("aria-hidden", "", NeedsReview(ReviewKey::Empty)),
    ("aria-expanded", "undefined", Valid),
    ("aria-busy", "undefined", Invalid),
    ("aria-invalid", "spelling", Valid),
    ("aria-live", "rude", Invalid),
    ("aria-label", "", Valid),
    ("aria-valuetext", "", Valid),
    ("aria-roledescription", "", Valid),
    ("aria-braillelabel", "", Valid),
    ("aria-describedby", "", Valid),
    ("aria-labelledby", "nope", Valid),
    ("aria-owns", "a b", Valid),
    ("aria-activedescendant", "a", Valid),
    ("aria-activedescendant", "a b", Invalid),
    ("aria-activedescendant", "", Valid),
    ("aria-errormessage", "e f", Valid),
    ("aria-orientation", "undefined", Valid),
    ("aria-sort", "other", Valid),
    ("aria-autocomplete", "both", Valid),
];

#[test]
fn value_cases() {
    for &(name, value, want) in CASES {
        assert_eq!(check(name, value), want, "{name}={value:?}");
    }
}

#[test]
fn unknown_attributes_have_no_type() {
    assert_eq!(validate_attr_value("aria-foo", "x"), None);
    assert_eq!(attr_value_type("aria-Label"), None);
}

#[test]
fn review_keys_are_the_message_keys() {
    assert_eq!(ReviewKey::Empty.message_key(), "empty");
    assert_eq!(ReviewKey::AriaCurrent.message_key(), "ariaCurrent");
}

#[test]
fn value_types() {
    assert_eq!(attr_value_type("aria-busy"), Some(AttrValueType::Boolean));
    assert_eq!(
        attr_value_type("aria-level"),
        Some(AttrValueType::Int { min: 1 })
    );
    assert_eq!(
        attr_value_type("aria-rowspan"),
        Some(AttrValueType::Int { min: 0 })
    );
    assert_eq!(
        attr_value_type("aria-setsize"),
        Some(AttrValueType::Int { min: -1 })
    );
    assert_eq!(
        attr_value_type("aria-valuemin"),
        Some(AttrValueType::Decimal)
    );
    assert_eq!(attr_value_type("aria-label"), Some(AttrValueType::String));
    assert_eq!(
        attr_value_type("aria-errormessage"),
        Some(AttrValueType::IdRefs)
    );
    assert_eq!(
        attr_value_type("aria-activedescendant"),
        Some(AttrValueType::IdRef)
    );
    let Some(AttrValueType::Tokens(t)) = attr_value_type("aria-relevant") else {
        panic!()
    };
    assert_eq!(t, ["additions", "all", "removals", "text"]);
    let Some(AttrValueType::Token(t)) = attr_value_type("aria-current") else {
        panic!()
    };
    assert_eq!(
        t,
        ["page", "step", "location", "date", "time", "true", "false"]
    );
}

#[test]
fn idref_policies() {
    // aria-actions: differential case aria-valid-attr-value/32-draft-names.
    for a in [
        "aria-controls",
        "aria-owns",
        "aria-flowto",
        "aria-details",
        "aria-actions",
    ] {
        assert_eq!(idref_policy(a), Some(IdRefPolicy::OneMustExist), "{a}");
    }
    for a in ["aria-labelledby", "aria-describedby"] {
        assert_eq!(idref_policy(a), Some(IdRefPolicy::ReviewIfNoneExist), "{a}");
    }
    assert_eq!(
        idref_policy("aria-activedescendant"),
        Some(IdRefPolicy::MustExist)
    );
    assert_eq!(
        idref_policy("aria-errormessage"),
        Some(IdRefPolicy::NotChecked)
    );
    assert_eq!(idref_policy("aria-label"), None);
}
