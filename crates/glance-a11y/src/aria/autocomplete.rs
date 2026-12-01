//! The `autocomplete-valid` grammar (rules-names-forms-misc.md, rules-aria-tables-values.md §3):
//! HTML's autofill detail tokens, plus the engine's extra state terms and review values.

/// Field names that stand alone (list A without the contact fields).
pub const FIELD_NAMES: &[&str] = &[
    "name",
    "honorific-prefix",
    "given-name",
    "additional-name",
    "family-name",
    "honorific-suffix",
    "nickname",
    "username",
    "new-password",
    "current-password",
    "one-time-code",
    "organization-title",
    "organization",
    "street-address",
    "address-line1",
    "address-line2",
    "address-line3",
    "address-level4",
    "address-level3",
    "address-level2",
    "address-level1",
    "country",
    "country-name",
    "postal-code",
    "cc-name",
    "cc-given-name",
    "cc-additional-name",
    "cc-family-name",
    "cc-number",
    "cc-exp",
    "cc-exp-month",
    "cc-exp-year",
    "cc-csc",
    "cc-type",
    "transaction-currency",
    "transaction-amount",
    "language",
    "bday",
    "bday-day",
    "bday-month",
    "bday-year",
    "sex",
    "url",
    "photo",
];

/// Contact field names (list B): valid alone or after a contact token.
pub const CONTACT_FIELD_NAMES: &[&str] = &[
    "tel",
    "tel-country-code",
    "tel-national",
    "tel-area-code",
    "tel-local",
    "tel-local-prefix",
    "tel-local-suffix",
    "tel-extension",
    "email",
    "impp",
];

pub const CONTACT_TOKENS: &[&str] = &["home", "work", "mobile", "fax", "pager"];
pub const ADDRESS_TYPE_TOKENS: &[&str] = &["shipping", "billing"];

/// The `stateTerms` option default (spec-defined interface); `on` and `off` always count.
pub const DEFAULT_STATE_TERMS: &[&str] = &[
    "none",
    "false",
    "true",
    "disabled",
    "enabled",
    "undefined",
    "null",
];
/// The `ignoredValues` option default (spec-defined interface).
pub const DEFAULT_IGNORED_VALUES: &[&str] = &["text", "pronouns", "gender", "message", "content"];

/// The check options. Both lists must be given; the defaults above are what the spec defines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AutocompleteOptions<'a> {
    pub state_terms: &'a [&'a str],
    pub ignored_values: &'a [&'a str],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AutocompleteOutcome {
    Valid,
    Invalid,
    /// The field position holds an `ignoredValues` token.
    NeedsReview,
}

fn one_of(token: &str, list: &[&str]) -> bool {
    list.iter().any(|t| t.eq_ignore_ascii_case(token))
}

fn is_section(token: &str) -> bool {
    let b = token.as_bytes();
    b.len() > 8 && b[..8].eq_ignore_ascii_case(b"section-")
}

/// Judges an `autocomplete` value: lower-cased (ASCII), split on Unicode white space (`&nbsp;`
/// and the ideographic space separate tokens too).
/// Grammar: one state term alone; or `[section-*] [shipping|billing]` then a field name, or
/// a contact token and a contact field name, then an optional trailing `webauthn`. A field
/// position holding an ignored value makes the outcome review when the rest is well formed.
pub fn autocomplete_outcome(value: &str, opts: &AutocompleteOptions<'_>) -> AutocompleteOutcome {
    let mut tokens = [""; 6];
    let mut n = 0;
    for t in value.split(char::is_whitespace).filter(|t| !t.is_empty()) {
        if n == tokens.len() {
            return AutocompleteOutcome::Invalid;
        }
        tokens[n] = t;
        n += 1;
    }
    let tokens = &tokens[..n];
    if let [only] = tokens {
        let state = one_of(only, &["on", "off"]) || one_of(only, opts.state_terms);
        if state {
            return AutocompleteOutcome::Valid;
        }
    }
    let mut i = 0;
    let at = |i: usize| tokens.get(i).copied();
    if at(i).is_some_and(is_section) {
        i += 1;
    }
    if at(i).is_some_and(|t| one_of(t, ADDRESS_TYPE_TOKENS)) {
        i += 1;
    }
    let contact = at(i).is_some_and(|t| one_of(t, CONTACT_TOKENS));
    if contact {
        i += 1;
    }
    let Some(field) = at(i) else {
        return AutocompleteOutcome::Invalid;
    };
    let is_field = one_of(field, CONTACT_FIELD_NAMES) || (!contact && one_of(field, FIELD_NAMES));
    let ignored = !is_field && one_of(field, opts.ignored_values);
    if !is_field && !ignored {
        return AutocompleteOutcome::Invalid;
    }
    i += 1;
    if at(i).is_some_and(|t| t.eq_ignore_ascii_case("webauthn")) {
        i += 1;
    }
    match (i == tokens.len(), ignored) {
        (false, _) => AutocompleteOutcome::Invalid,
        (true, true) => AutocompleteOutcome::NeedsReview,
        (true, false) => AutocompleteOutcome::Valid,
    }
}
