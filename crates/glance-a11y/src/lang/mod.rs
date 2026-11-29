//! Language tag validation as the lang rules observe it (docs/spec/concepts-focus-lang.md):
//! only the primary language subtag is checked, against the IANA Language Subtag Registry.

mod subtags;

pub use subtags::REGISTRY_FILE_DATE;

/// The trimmed text before the first `-`, case kept. `"  en-US "` gives `"en"`, `"-en"` gives
/// `""`, and a value that is empty after trimming gives `""`.
pub fn primary_subtag(value: &str) -> &str {
    let trimmed = value.trim();
    match trimmed.find('-') {
        Some(i) => &trimmed[..i],
        None => trimmed,
    }
}

/// True when `subtag` (any ASCII case) is a registered 2- or 3-letter primary language subtag,
/// or `qaa`.
pub fn is_registered_primary(subtag: &str) -> bool {
    let bytes = subtag.as_bytes();
    if !(2..=3).contains(&bytes.len()) || !bytes.iter().all(u8::is_ascii_alphabetic) {
        return false;
    }
    let index = bytes.iter().fold(0usize, |n, b| {
        n * 26 + usize::from(b.to_ascii_lowercase() - b'a')
    });
    let table: &[u64] = if bytes.len() == 2 {
        &subtags::TWO_LETTER
    } else {
        &subtags::THREE_LETTER
    };
    table[index >> 6] & (1u64 << (index & 63)) != 0
}

/// The observed acceptance of `lang` values:
/// - empty after trimming: invalid ("no language");
/// - an empty primary part (`"-en"`): valid, as observed;
/// - otherwise the primary subtag must be registered.
pub fn is_valid_lang(value: &str) -> bool {
    accept(value, is_registered_primary)
}

/// As [`is_valid_lang`], but with the `valid-lang` check's `value` option: a list of accepted
/// primary codes, compared ASCII case-insensitively, replacing the registry.
pub fn is_valid_lang_in(value: &str, primary_codes: &[&str]) -> bool {
    accept(value, |p| {
        primary_codes.iter().any(|c| c.eq_ignore_ascii_case(p))
    })
}

/// True when both values have the same primary subtag, ignoring ASCII case
/// (`html-xml-lang-mismatch`).
pub fn same_primary_subtag(a: &str, b: &str) -> bool {
    primary_subtag(a).eq_ignore_ascii_case(primary_subtag(b))
}

fn accept(value: &str, known: impl Fn(&str) -> bool) -> bool {
    if value.trim().is_empty() {
        return false;
    }
    let primary = primary_subtag(value);
    primary.is_empty() || known(primary)
}
