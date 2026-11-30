//! Elements whose naming is prohibited without a role attribute
//! (rules-aria-attrs-prohibited-required.md § Prohibited set).
use glance_a11y::aria::{
    is_naming_prohibited_element, is_naming_prohibited_foreign, is_naming_prohibited_html,
};

#[test]
fn naming_prohibited_elements() {
    let yes = "abbr b bdi bdo caption cite code data dd del div em figcaption i ins kbd label legend \
        mark p pre q rt s samp small span strong sub sup time u var";
    for tag in yes.split_whitespace() {
        assert!(is_naming_prohibited_element(tag, false), "{tag}");
    }
    assert!(is_naming_prohibited_element("a", false));
    assert!(!is_naming_prohibited_element("a", true));
    assert!(is_naming_prohibited_element("area", false));
    assert!(!is_naming_prohibited_element("area", true));
    for tag in ["button", "section", "nav", "img", "applet", "input", "h1"] {
        assert!(!is_naming_prohibited_element(tag, false), "{tag}");
    }
}

#[test]
fn unknown_html_elements_are_naming_prohibited() {
    for tag in [
        "font", "CENTER", "tt", "marquee", "menuitem", "bgsound", "foo", "xmp",
    ] {
        assert!(is_naming_prohibited_html(tag, false), "{tag}");
    }
    for tag in [
        "my-el", "applet", "basefont", "frame", "image", "noframes", "section", "nav",
    ] {
        assert!(!is_naming_prohibited_html(tag, false), "{tag}");
    }
    assert!(is_naming_prohibited_html("div", false));
}

#[test]
fn foreign_elements_without_native_role_are_naming_prohibited() {
    for tag in ["g", "rect", "text", "foreignObject", "use"] {
        assert!(is_naming_prohibited_foreign(true, tag, false), "{tag}");
    }
    assert!(!is_naming_prohibited_foreign(true, "svg", false));
    assert!(!is_naming_prohibited_foreign(true, "title", false));
    assert!(!is_naming_prohibited_foreign(true, "a", true));
    assert!(is_naming_prohibited_foreign(true, "a", false));
    assert!(!is_naming_prohibited_foreign(false, "math", false));
    assert!(is_naming_prohibited_foreign(false, "mi", false));
}
