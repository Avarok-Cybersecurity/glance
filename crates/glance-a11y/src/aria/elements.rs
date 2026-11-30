//! Element-level ARIA restrictions: elements that take no ARIA attributes
//! (rules-aria-tables-elements.md §2), and elements whose naming is prohibited when they have no
//! role (rules-aria-attrs-prohibited-required.md).

/// Which ARIA attributes an element may carry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ElementAriaPolicy {
    Any,
    /// `br`, `wbr`, `picture`: only `aria-hidden`.
    OnlyAriaHidden,
    /// `col`, `colgroup`: none.
    NoAria,
}

pub fn element_aria_policy(tag: &str) -> ElementAriaPolicy {
    let is = |t: &str| tag.eq_ignore_ascii_case(t);
    if is("br") || is("wbr") || is("picture") {
        ElementAriaPolicy::OnlyAriaHidden
    } else if is("col") || is("colgroup") {
        ElementAriaPolicy::NoAria
    } else {
        ElementAriaPolicy::Any
    }
}

/// `aria-allowed-attr-elm`: may this element carry this ARIA attribute? `aria-colindextext`
/// and `aria-rowindextext` are let through everywhere (observed).
pub fn element_allows_aria_attr(tag: &str, attr: &str) -> bool {
    if attr == "aria-colindextext" || attr == "aria-rowindextext" {
        return true;
    }
    match element_aria_policy(tag) {
        ElementAriaPolicy::Any => true,
        ElementAriaPolicy::OnlyAriaHidden => attr == "aria-hidden",
        ElementAriaPolicy::NoAria => false,
    }
}

/// Elements without a `role` attribute on which `aria-label`/`aria-labelledby` are
/// prohibited (`a` and `area` only without `href`), sorted.
const NAMING_PROHIBITED_ELEMENTS: &[&str] = &[
    "abbr",
    "b",
    "bdi",
    "bdo",
    "caption",
    "cite",
    "code",
    "data",
    "dd",
    "del",
    "div",
    "em",
    "figcaption",
    "i",
    "ins",
    "kbd",
    "label",
    "legend",
    "mark",
    "p",
    "pre",
    "q",
    "rt",
    "s",
    "samp",
    "small",
    "span",
    "strong",
    "sub",
    "sup",
    "time",
    "u",
    "var",
];

/// The `elementsAllowedAriaLabel` option default (spec-defined interface).
pub const DEFAULT_ELEMENTS_ALLOWED_ARIA_LABEL: &[&str] = &["applet"];

pub fn is_naming_prohibited_element(tag: &str, has_href: bool) -> bool {
    if tag.eq_ignore_ascii_case("a") || tag.eq_ignore_ascii_case("area") {
        return !has_href;
    }
    NAMING_PROHIBITED_ELEMENTS
        .iter()
        .any(|t| t.eq_ignore_ascii_case(tag))
}

/// HTML elements the naming decision knows by tag: the elements of the HTML standard and a few
/// obsolete ones (observed: `applet`, `basefont`, `frame`, `frameset`, `image`, `noembed`,
/// `noframes`). Any other HTML element that is not a custom element (`font`, `center`, `tt`,
/// `marquee`, `menuitem`, `bgsound`, `foo`) has naming prohibited, like a `div`.
const KNOWN_HTML: &[&str] = &[
    "a",
    "abbr",
    "address",
    "applet",
    "area",
    "article",
    "aside",
    "audio",
    "b",
    "base",
    "basefont",
    "bdi",
    "bdo",
    "blockquote",
    "body",
    "br",
    "button",
    "canvas",
    "caption",
    "cite",
    "code",
    "col",
    "colgroup",
    "data",
    "datalist",
    "dd",
    "del",
    "details",
    "dfn",
    "dialog",
    "div",
    "dl",
    "dt",
    "em",
    "embed",
    "fieldset",
    "figcaption",
    "figure",
    "footer",
    "form",
    "frame",
    "frameset",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "head",
    "header",
    "hgroup",
    "hr",
    "html",
    "i",
    "iframe",
    "image",
    "img",
    "input",
    "ins",
    "kbd",
    "label",
    "legend",
    "li",
    "link",
    "main",
    "map",
    "mark",
    "math",
    "menu",
    "meta",
    "meter",
    "nav",
    "noembed",
    "noframes",
    "noscript",
    "object",
    "ol",
    "optgroup",
    "option",
    "output",
    "p",
    "param",
    "picture",
    "pre",
    "progress",
    "q",
    "rp",
    "rt",
    "ruby",
    "s",
    "samp",
    "script",
    "search",
    "section",
    "select",
    "selectedcontent",
    "slot",
    "small",
    "source",
    "span",
    "strong",
    "style",
    "sub",
    "summary",
    "sup",
    "svg",
    "table",
    "tbody",
    "td",
    "template",
    "textarea",
    "tfoot",
    "th",
    "thead",
    "time",
    "title",
    "tr",
    "track",
    "u",
    "ul",
    "var",
    "video",
    "wbr",
];

/// An HTML element without a `role` attribute has naming prohibited by its tag: a listed one
/// (`a` only without `href`), or one the naming decision does not know that is not a custom
/// element.
pub fn is_naming_prohibited_html(tag: &str, has_href: bool) -> bool {
    is_naming_prohibited_element(tag, has_href)
        || (!tag.contains('-') && !KNOWN_HTML.iter().any(|t| t.eq_ignore_ascii_case(tag)))
}

/// An SVG or MathML element without a `role` attribute has naming prohibited unless it has a
/// native role: the `svg` root, `title` and `a` with a link in SVG, the `math` root in MathML
/// (observed: `g`, `rect`, `text`, `use`, `image`, `foreignObject`, `a` without `href`, `mi` and
/// `mrow` are prohibited).
pub fn is_naming_prohibited_foreign(svg: bool, tag: &str, has_href: bool) -> bool {
    let is = |t: &str| tag.eq_ignore_ascii_case(t);
    if svg {
        !(is("svg") || is("title") || (is("a") && has_href))
    } else {
        !is("math")
    }
}
