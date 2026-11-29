//! autocomplete-valid: rules-names-forms-misc.md cases and rules-aria-tables-values.md §3.
use glance_a11y::aria::{
    AutocompleteOptions, AutocompleteOutcome, CONTACT_FIELD_NAMES, DEFAULT_IGNORED_VALUES,
    DEFAULT_STATE_TERMS, FIELD_NAMES, autocomplete_outcome,
};

use AutocompleteOutcome::{Invalid, NeedsReview, Valid};

const DEFAULTS: AutocompleteOptions = AutocompleteOptions {
    state_terms: DEFAULT_STATE_TERMS,
    ignored_values: DEFAULT_IGNORED_VALUES,
};

fn outcome(v: &str) -> AutocompleteOutcome {
    autocomplete_outcome(v, &DEFAULTS)
}

/// (values separated by `|`, outcome), one row per black-box case.
const CASES: &[(&str, AutocompleteOutcome)] = &[
    ("email|Email|  email  |HOME EMAIL", Valid),     // 1
    ("nope|birthday|first-name|zip|phone", Invalid), // 2
    (
        "on|off|OFF|none|false|disabled|null|true|enabled|undefined",
        Valid,
    ), // 3
    ("on email|off email|true email", Invalid),      // 4
    (
        "text|gender|pronouns|message|content|home text|section-x text",
        NeedsReview,
    ), // 5
    (
        "section-a shipping name|section-x email|billing home tel|shipping cc-name",
        Valid,
    ), // 8
    (
        "shipping section-a name|section-|section-x|shipping|home",
        Invalid,
    ), // 9
    (
        "home email|work tel|mobile tel|fax tel|pager tel|home impp",
        Valid,
    ), // 10
    (
        "home name|home street-address|work url|tel home|tel-national home",
        Invalid,
    ), // 11
    (
        "email webauthn|username webauthn|name webauthn|work email webauthn",
        Valid,
    ), // 12
    ("webauthn|email email|off webauthn", Invalid),  // 12, 13
    ("foo", Invalid),                                // 15
];

const INVALID_EXAMPLES: &str = "birthday location xyz nope password date number phone address \
    zip city state search firstname first-name fullname company title age otp mail e-mail \
    telephone fname region street chrome-off nothanks new-email cc-exp-date middle-name job-title";

#[test]
fn black_box_cases() {
    for &(values, want) in CASES {
        for v in values.split('|') {
            assert_eq!(outcome(v), want, "{v:?}");
        }
    }
}

#[test]
fn every_field_name_passes_alone_and_contacts_after_a_contact_token() {
    for f in FIELD_NAMES.iter().chain(CONTACT_FIELD_NAMES) {
        assert_eq!(outcome(f), Valid, "{f}");
        assert_eq!(
            outcome(&format!("section-q billing {f} webauthn")),
            Valid,
            "{f}"
        );
    }
    for f in CONTACT_FIELD_NAMES {
        assert_eq!(outcome(&format!("work {f}")), Valid, "{f}");
    }
    for f in FIELD_NAMES {
        assert_eq!(outcome(&format!("mobile {f}")), Invalid, "{f}");
    }
    assert_eq!(FIELD_NAMES.len() + CONTACT_FIELD_NAMES.len(), 54);
}

#[test]
fn observed_invalid_examples() {
    for v in INVALID_EXAMPLES.split_whitespace() {
        assert_eq!(outcome(v), Invalid, "{v}");
    }
}

#[test]
fn options() {
    let no_ignored = AutocompleteOptions {
        ignored_values: &[],
        ..DEFAULTS
    };
    assert_eq!(autocomplete_outcome("text", &no_ignored), Invalid); // 6
    let nope = AutocompleteOptions {
        state_terms: &["nope"],
        ..DEFAULTS
    };
    assert_eq!(autocomplete_outcome("nope", &nope), Valid); // 7
    assert_eq!(autocomplete_outcome("on", &nope), Valid);
    assert_eq!(autocomplete_outcome("none", &nope), Invalid);
}

#[test]
fn empty_values_are_invalid() {
    // The rule never selects these (case 16); the grammar alone rejects them.
    assert_eq!(outcome(""), Invalid);
    assert_eq!(outcome("   "), Invalid);
}
