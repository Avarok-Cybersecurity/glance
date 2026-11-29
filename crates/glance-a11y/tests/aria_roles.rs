//! Role tables: docs/spec/rules-aria-tables-roles.md, concepts-aria-tables.md, concepts-roles.md.
use glance_a11y::aria::{
    RoleKind, RoleToken, RoleType, classify_role_token, explicit_role, first_token_role,
    has_presentational_children, is_abstract_role, is_deprecated_role, is_name_from_content,
    is_naming_prohibited, is_valid_role, prohibited_attrs, role_info, role_type,
};

fn words(s: &str) -> impl Iterator<Item = &str> {
    s.split_whitespace()
}

const ARIA12: &str = "alert alertdialog application article banner blockquote button caption \
    cell checkbox code columnheader combobox complementary contentinfo definition deletion dialog \
    directory document emphasis feed figure form grid gridcell group heading img insertion link \
    list listbox listitem log main marquee math menu menubar menuitem menuitemcheckbox \
    menuitemradio meter navigation none note option paragraph presentation progressbar radio \
    radiogroup region row rowgroup rowheader scrollbar search searchbox separator slider \
    spinbutton status strong subscript superscript switch tab table tablist tabpanel term textbox \
    time timer toolbar tooltip tree treegrid treeitem";
const DPUB: &str = "doc-abstract doc-acknowledgments doc-afterword doc-appendix doc-backlink \
    doc-biblioentry doc-bibliography doc-biblioref doc-chapter doc-colophon doc-conclusion \
    doc-cover doc-credit doc-credits doc-dedication doc-endnote doc-endnotes doc-epigraph \
    doc-epilogue doc-errata doc-example doc-footnote doc-foreword doc-glossary doc-glossref \
    doc-index doc-introduction doc-noteref doc-notice doc-pagebreak doc-pagelist doc-part \
    doc-preface doc-prologue doc-pullquote doc-qna doc-subtitle doc-tip doc-toc";
const OTHER_VALID: &str = "comment mark suggestion sectionheader sectionfooter image text \
    graphics-document graphics-object graphics-symbol";
const ABSTRACT: &str = "command composite input landmark range roletype section sectionhead select structure widget window";
const INVALID: &str = "generic doc-pageheader doc-pagefooter associationlist \
    associationlistitemkey associationlistitemvalue label legend details summary frame iframe \
    password disclosure irrelevant foo";

#[test]
fn accepted_roles() {
    for r in words(ARIA12).chain(words(DPUB)).chain(words(OTHER_VALID)) {
        assert!(is_valid_role(r), "{r}");
        assert_eq!(
            role_info(r).map(|i| i.kind),
            Some(RoleKind::Concrete),
            "{r}"
        );
    }
}

#[test]
fn abstract_and_invalid_roles() {
    for r in words(ABSTRACT) {
        assert!(!is_valid_role(r) && is_abstract_role(r), "{r}");
        assert_eq!(role_type(r), Some(RoleType::Abstract), "{r}");
    }
    for r in words(INVALID) {
        assert!(!is_valid_role(r) && !is_abstract_role(r), "{r}");
        assert_eq!(classify_role_token(r), RoleToken::Unknown, "{r}");
    }
}

#[test]
fn lookups_ignore_ascii_case() {
    assert!(is_valid_role("BUTTON"));
    assert_eq!(
        role_info("Doc-Chapter").map(|i| i.name),
        Some("doc-chapter")
    );
}

#[test]
fn role_types_follow_get_role_type() {
    let t = |r| role_type(r).map(RoleType::as_str);
    assert_eq!(t("button"), Some("widget"));
    assert_eq!(t("main"), Some("landmark"));
    assert_eq!(t("list"), Some("structure"));
    assert_eq!(t("nope"), None);
    assert_eq!(t("grid"), Some("composite"));
    assert_eq!(t("combobox"), Some("composite"));
    assert_eq!(t("dialog"), Some("window"));
    assert_eq!(t("alertdialog"), Some("window"));
    assert_eq!(t("doc-chapter"), Some("landmark"));
    assert_eq!(t("doc-noteref"), Some("link"));
    assert_eq!(t("graphics-document"), Some("structure"));
    assert_eq!(t("search"), Some("landmark"));
    assert_eq!(t("region"), Some("landmark"));
}

#[test]
fn deprecated_roles() {
    let all: Vec<_> = words(ARIA12)
        .chain(words(DPUB))
        .chain(words(OTHER_VALID))
        .filter(|r| is_deprecated_role(r))
        .collect();
    assert_eq!(all, ["directory", "doc-biblioentry", "doc-endnote"]);
}

#[test]
fn name_from_content_including_deviations() {
    let yes = "button cell checkbox columnheader gridcell heading link menuitem menuitemcheckbox \
        menuitemradio option radio row rowheader sectionhead switch tab tooltip treeitem \
        directory section figure listitem rowgroup table term text graphics-object doc-backlink \
        doc-biblioref doc-glossref doc-noteref";
    for r in words(yes) {
        assert!(is_name_from_content(r), "{r}");
    }
    for r in words("dialog region img list textbox main doc-chapter") {
        assert!(!is_name_from_content(r), "{r}");
    }
}

#[test]
fn presentational_children() {
    let yes = "button checkbox img math menuitemcheckbox menuitemradio meter option progressbar \
        radio scrollbar separator slider switch tab image doc-pagebreak graphics-symbol";
    for r in words(yes) {
        assert!(has_presentational_children(r), "{r}");
    }
    for r in words("link menuitem treeitem gridcell heading textbox combobox searchbox spinbutton")
    {
        assert!(!has_presentational_children(r), "{r}");
    }
}

#[test]
fn naming_prohibited_roles() {
    let yes = "caption code deletion emphasis generic insertion mark none paragraph presentation \
        strong subscript suggestion superscript";
    for r in words(yes) {
        assert!(is_naming_prohibited(r), "{r}");
        assert_eq!(prohibited_attrs(r), ["aria-label", "aria-labelledby"]);
    }
    for r in words("button region doc-abstract img") {
        assert!(!is_naming_prohibited(r), "{r}");
        assert!(prohibited_attrs(r).is_empty());
    }
}

#[test]
fn role_attribute_parsing() {
    assert_eq!(explicit_role(" button "), Some("button"));
    assert_eq!(explicit_role("BUTTON"), Some("button"));
    assert_eq!(explicit_role("\tbutton\n"), Some("button"));
    assert_eq!(explicit_role("foo button"), Some("button"));
    assert_eq!(explicit_role("button foo"), Some("button"));
    assert_eq!(explicit_role("widget button"), Some("button"));
    assert_eq!(explicit_role("generic"), None);
    assert_eq!(explicit_role("foo bar"), None);
    assert_eq!(explicit_role(""), None);
    assert_eq!(explicit_role("list directory"), Some("list"));
    assert_eq!(explicit_role("foo directory"), Some("directory"));
    assert_eq!(first_token_role("none button"), Some("none"));
    assert_eq!(first_token_role("foo list"), None);
    assert_eq!(classify_role_token("Widget"), RoleToken::Abstract("widget"));
    assert_eq!(classify_role_token("LINK"), RoleToken::Concrete("link"));
}

#[test]
fn presentational_conflict_resolution() {
    use glance_a11y::aria::presentational_role_is_ignored as ignored;
    assert!(!ignored("presentation", false, false)); // <h1 role=presentation>
    assert!(ignored("none", true, false)); // <button role=none>
    assert!(ignored("NONE", false, true)); // <div role=none aria-label=x>
    assert!(!ignored("button", true, true));
}

#[test]
fn roledescription_support_by_role() {
    use glance_a11y::aria::{
        DEFAULT_ROLEDESCRIPTION_SUPPORTED_ROLES as SUPPORTED, RoleDescriptionSupport as S,
        roledescription_support as support,
    };
    for r in [
        "button",
        "img",
        "image",
        "checkbox",
        "radio",
        "combobox",
        "menuitemcheckbox",
    ] {
        assert_eq!(support(Some(r), SUPPORTED), S::Supported, "{r}");
    }
    for r in ["region", "heading", "link", "listitem", "paragraph"] {
        assert_eq!(support(Some(r), SUPPORTED), S::Review, "{r}");
    }
    assert_eq!(support(None, SUPPORTED), S::NoRole);
    assert_eq!(support(Some("presentation"), SUPPORTED), S::NoRole);
    assert_eq!(support(Some("region"), &["region"]), S::Supported);
}

#[test]
fn landmarks() {
    use glance_a11y::aria::is_landmark_role;
    for r in words("banner complementary contentinfo form main navigation region search doc-toc") {
        assert!(is_landmark_role(r), "{r}");
    }
    for r in words("landmark dialog list doc-abstract") {
        assert!(!is_landmark_role(r), "{r}");
    }
}

#[test]
fn every_role_row_is_reachable_by_binary_search() {
    let all = [
        ARIA12,
        DPUB,
        OTHER_VALID,
        ABSTRACT,
        "generic doc-pageheader doc-pagefooter",
    ];
    for r in all.iter().flat_map(|s| words(s)) {
        assert_eq!(role_info(r).map(|i| i.name), Some(r), "{r}");
    }
}
