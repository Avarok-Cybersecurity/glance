//! The suffix a URL attribute (`href`, `src`) is matched by in a generated selector
//! (`a[href$="one"]`), or `None` when the full value is used. Inferred black-box from the
//! reference's outputs on 7,000 isolated values (docs/design/10-selectors.md, "URL suffixes").

/// The attributes whose values are treated as URLs.
pub const URL_ATTRS: [&str; 2] = ["href", "src"];

/// The longest suffix the reference uses; a longer candidate falls back to the full value.
const MAX_SUFFIX: usize = 25;

fn utf16_len(s: &str) -> usize {
    s.chars().map(char::len_utf16).sum()
}

/// A candidate passes when it is short enough, not too short, and (without a fragment) is not
/// mostly digits and has at least two characters before its last dot.
fn acceptable(cand: &str, hash: &str) -> bool {
    let len = utf16_len(cand);
    if len > MAX_SUFFIX {
        return false;
    }
    if len < 3 && !(hash == "#" && len >= 2) {
        return false;
    }
    if hash.is_empty() {
        let digits = cand.chars().filter(char::is_ascii_digit).count();
        if digits * 2 >= len {
            return false;
        }
        if cand
            .rfind('.')
            .is_some_and(|dot| utf16_len(&cand[..dot]) < 2)
        {
            return false;
        }
    }
    true
}

/// Joins the last `k` `/`-separated segments of `path`.
fn last_segments(path: &str, k: usize) -> &str {
    let mut start = path.len();
    for _ in 0..k {
        match path[..start].rfind('/') {
            Some(i) if start > 0 => start = i,
            _ => return path,
        }
    }
    &path[start + 1..]
}

/// The suffix of `value` to match with `$=`, or `None` to match the whole value with `=`.
/// Every candidate (last segments plus fragment, the host, or the host and `/`) is a tail of
/// the value, so it is returned as a slice of it.
pub fn suffix(value: &str) -> Option<&str> {
    if value.contains('?') || value.starts_with("javascript:") || value.starts_with("data:") {
        return None;
    }
    let (mut path, hash) = value.find('#').map_or((value, ""), |h| value.split_at(h));
    let mut host = None;
    let at = if path.starts_with("//") {
        Some(2)
    } else {
        path.find("://").map(|i| i + 3)
    };
    if let Some(at) = at {
        let rest = &path[at..];
        let (h, p) = rest.find('/').map_or((rest, ""), |s| rest.split_at(s));
        host = Some(h);
        path = p;
    }
    let seg = match host {
        Some(h) if path.is_empty() => h,
        _ => {
            let segments = path.split('/').count();
            let mut k = 1;
            let mut s = last_segments(path, k);
            while utf16_len(s) < 2 && k < segments {
                k += 1;
                s = last_segments(path, k);
            }
            s
        }
    };
    let cand = &value[value.len() - seg.len() - hash.len()..];
    if acceptable(cand, hash) {
        return Some(cand);
    }
    match host {
        Some(h) if !h.is_empty() && hash.is_empty() && path == "/" => {
            let h = h.strip_prefix("www.").unwrap_or(h);
            (utf16_len(h) < MAX_SUFFIX).then(|| &value[value.len() - h.len() - 1..])
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::suffix;

    /// Expected values are the reference's observed suffixes (docs/design/10-selectors.md).
    #[test]
    fn observed_suffixes() {
        let long = alloc::format!("/{}", "a".repeat(25));
        let cases: [(&str, Option<&str>); 28] = [
            ("/one", Some("one")),
            ("/x/y.html", None),
            ("https://ex.com/a", None),
            ("https://ex.com/a/b", Some("a/b")),
            ("https://ex.com", Some("ex.com")),
            ("/p#h", Some("/p#h")),
            ("#h", None),
            ("#hh", Some("#hh")),
            ("/aaa/b", Some("aaa/b")),
            ("/aaa/bb", None),
            ("/aa/", Some("aa/")),
            ("/a/", None),
            ("/x/y/", None),
            ("/ab12", None),
            ("/abc12", Some("abc12")),
            ("/ab.c", Some("ab.c")),
            ("/a.bc", None),
            ("/x/\u{e9}.png", None),
            ("https://www.mozilla.org/", Some("mozilla.org/")),
            ("https://www.mozilla.org", Some("www.mozilla.org")),
            ("//1/", Some("1/")),
            ("1#", Some("1#")),
            ("##", None),
            ("data:x", None),
            ("javascript:x", None),
            ("/p?q=1", None),
            (&long, Some(&long[1..])),
            ("/aaaaaaaaaaaaaaaaaaaaaaaaaa", None),
        ];
        for (v, want) in cases {
            assert_eq!(suffix(v), want, "{v}");
        }
    }
}
