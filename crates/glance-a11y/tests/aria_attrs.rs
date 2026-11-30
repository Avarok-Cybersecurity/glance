//! Supported, global, required attributes and role context: rules-aria-tables-roles.md §1-2,
//! rules-aria-tables-values.md §2.
use glance_a11y::aria::{
    GLOBAL_ATTRS, RequiredWhen, is_attr_allowed_on_role, is_deprecated_attr, is_global_attr,
    is_known_attr, required_attrs, required_context, required_owned, supported_attrs,
};

/// rules-aria-tables-roles.md §1, "Extra supported attributes per role", verbatim.
const EXTRA: &str = "\
alert: expanded
alertdialog: expanded, modal
application: activedescendant, expanded
article: expanded, posinset, setsize
banner: expanded
button: expanded, pressed
cell: colindex, colspan, expanded, rowindex, rowspan
checkbox: checked, expanded, readonly, required
columnheader: colindex, colspan, expanded, readonly, required, rowindex, rowspan, selected, sort
combobox: activedescendant, autocomplete, expanded, orientation, readonly, required
comment: level, posinset, setsize
complementary: expanded
contentinfo: expanded
definition: expanded
dialog: expanded, modal
directory: expanded
document: expanded
feed: expanded
figure: expanded
form: expanded
grid: activedescendant, colcount, expanded, level, multiselectable, readonly, rowcount
gridcell: colindex, colspan, expanded, readonly, required, rowindex, rowspan, selected
group: activedescendant, expanded
heading: expanded, level
image: expanded
img: expanded
link: expanded
list: expanded
listbox: activedescendant, expanded, multiselectable, orientation, readonly, required
listitem: expanded, level, posinset, setsize
log: expanded
main: expanded
marquee: expanded
math: expanded
menu: activedescendant, expanded, orientation
menubar: activedescendant, expanded, orientation
menuitem: expanded, posinset, setsize
menuitemcheckbox: checked, expanded, posinset, readonly, setsize
menuitemradio: checked, expanded, posinset, readonly, setsize
meter: valuemax, valuemin, valuenow, valuetext
navigation: expanded
note: expanded
option: checked, posinset, selected, setsize
progressbar: expanded, valuemax, valuemin, valuenow, valuetext
radio: checked, posinset, required, setsize
radiogroup: activedescendant, expanded, orientation, readonly, required
region: expanded
row: activedescendant, colindex, expanded, level, posinset, rowindex, selected, setsize
rowheader: colindex, colspan, expanded, readonly, required, rowindex, rowspan, selected, sort
scrollbar: orientation, valuemax, valuemin, valuenow, valuetext
search: expanded
searchbox: activedescendant, autocomplete, multiline, placeholder, readonly, required
separator: orientation, valuemax, valuemin, valuenow, valuetext
slider: orientation, readonly, required, valuemax, valuemin, valuenow, valuetext
spinbutton: activedescendant, readonly, required, valuemax, valuemin, valuenow, valuetext
status: expanded
switch: checked, expanded, readonly, required
tab: expanded, posinset, selected, setsize
table: colcount, expanded, rowcount
tablist: activedescendant, expanded, level, multiselectable, orientation
tabpanel: expanded
term: expanded
textbox: activedescendant, autocomplete, multiline, placeholder, readonly, required
timer: expanded
toolbar: activedescendant, expanded, orientation
tooltip: expanded
tree: activedescendant, expanded, multiselectable, orientation, required
treegrid: activedescendant, colcount, expanded, level, multiselectable, orientation, readonly, required, rowcount
treeitem: checked, expanded, level, posinset, selected, setsize";

const GLOBALS: &str = "aria-atomic aria-braillelabel aria-brailleroledescription aria-busy \
    aria-controls aria-current aria-describedby aria-description aria-details \
    aria-disabled aria-dropeffect aria-errormessage aria-flowto aria-grabbed aria-haspopup \
    aria-hidden aria-invalid aria-keyshortcuts aria-label aria-labelledby aria-live aria-owns \
    aria-relevant aria-roledescription";

#[test]
fn extra_attributes_match_the_spec_table() {
    for line in EXTRA.lines() {
        let (role, list) = line.split_once(": ").unwrap();
        let want: Vec<String> = list.split(", ").map(|a| format!("aria-{a}")).collect();
        assert_eq!(supported_attrs(role), want.as_slice(), "{role}");
    }
}

#[test]
fn roles_with_globals_only() {
    let none = "blockquote caption code deletion emphasis generic insertion mark none paragraph \
        presentation rowgroup strong subscript suggestion superscript time doc-chapter \
        doc-backlink graphics-document graphics-symbol widget foo";
    for r in none.split_whitespace() {
        assert!(supported_attrs(r).is_empty(), "{r}");
        assert!(!is_attr_allowed_on_role(Some(r), "aria-expanded"), "{r}");
        assert!(is_attr_allowed_on_role(Some(r), "aria-label"), "{r}");
    }
}

#[test]
fn globals() {
    let want: Vec<&str> = GLOBALS.split_whitespace().chain(["aria-actions"]).collect();
    let mut got: Vec<&str> = GLOBAL_ATTRS.to_vec();
    got.sort_unstable();
    let mut want_sorted = want.clone();
    want_sorted.sort_unstable();
    assert_eq!(got, want_sorted);
    for a in want {
        assert!(is_global_attr(a) && is_attr_allowed_on_role(None, a), "{a}");
    }
    assert!(!is_global_attr("aria-expanded"));
    assert!(is_attr_allowed_on_role(Some("LINK"), "aria-expanded"));
    assert!(!is_attr_allowed_on_role(Some("link"), "aria-checked"));
}

#[test]
fn known_and_deprecated_attributes() {
    for a in [
        "aria-grabbed",
        "aria-braillelabel",
        "aria-description",
        "aria-actions",
    ] {
        assert!(is_known_attr(a), "{a}");
    }
    for a in [
        "aria-colindextext",
        "aria-rowindextext",
        "aria-lable",
        "aria-",
        "aria-foo",
        "aria-Label",
        "data-aria-x",
        "role",
    ] {
        assert!(!is_known_attr(a), "{a}");
    }
    assert!(is_deprecated_attr("aria-grabbed") && is_deprecated_attr("aria-dropeffect"));
    assert!(!is_deprecated_attr("aria-hidden"));
}

#[test]
fn required_attributes() {
    let names = |r| required_attrs(r).iter().map(|a| a.name).collect::<Vec<_>>();
    for r in [
        "checkbox",
        "menuitemcheckbox",
        "menuitemradio",
        "radio",
        "switch",
    ] {
        assert_eq!(names(r), ["aria-checked"], "{r}");
    }
    assert_eq!(names("combobox"), ["aria-expanded", "aria-controls"]);
    assert_eq!(required_attrs("combobox")[1].when, RequiredWhen::Expanded);
    assert_eq!(required_attrs("combobox")[0].when, RequiredWhen::Always);
    assert_eq!(names("heading"), ["aria-level"]);
    for r in ["meter", "slider", "scrollbar", "separator"] {
        assert_eq!(names(r), ["aria-valuenow"], "{r}");
    }
    assert_eq!(required_attrs("separator")[0].when, RequiredWhen::Focusable);
    for r in [
        "option",
        "spinbutton",
        "tab",
        "treeitem",
        "gridcell",
        "row",
        "columnheader",
    ] {
        assert!(required_attrs(r).is_empty(), "{r}");
    }
}

#[test]
fn required_owned_in_data_order() {
    assert_eq!(required_owned("feed"), ["article"]);
    for r in ["grid", "table", "treegrid"] {
        assert_eq!(required_owned(r), ["rowgroup", "row"], "{r}");
    }
    assert_eq!(required_owned("list"), ["listitem"]);
    assert_eq!(required_owned("listbox"), ["group", "option"]);
    let menu = [
        "group",
        "menuitemradio",
        "menuitem",
        "menuitemcheckbox",
        "menu",
        "separator",
    ];
    assert_eq!(required_owned("menu"), menu);
    assert_eq!(required_owned("menubar"), menu);
    assert_eq!(
        required_owned("row"),
        ["cell", "columnheader", "gridcell", "rowheader"]
    );
    assert_eq!(required_owned("rowgroup"), ["row"]);
    assert_eq!(required_owned("suggestion"), ["insertion", "deletion"]);
    assert_eq!(required_owned("tablist"), ["tab"]);
    assert_eq!(required_owned("tree"), ["group", "treeitem"]);
    assert!(required_owned("radiogroup").is_empty());
}

#[test]
fn required_context_in_data_order() {
    assert_eq!(
        required_context("caption"),
        ["figure", "table", "grid", "treegrid"]
    );
    for r in ["cell", "columnheader", "gridcell", "rowheader"] {
        assert_eq!(required_context(r), ["row"], "{r}");
    }
    assert_eq!(required_context("listitem"), ["list"]);
    for r in ["menuitem", "menuitemcheckbox", "menuitemradio"] {
        assert_eq!(required_context(r), ["menu", "menubar", "group"], "{r}");
    }
    assert_eq!(required_context("option"), ["group", "listbox"]);
    assert_eq!(
        required_context("row"),
        ["grid", "rowgroup", "table", "treegrid"]
    );
    assert_eq!(required_context("rowgroup"), ["grid", "table", "treegrid"]);
    assert_eq!(required_context("tab"), ["tablist"]);
    assert_eq!(required_context("treeitem"), ["group", "tree"]);
    assert!(required_context("button").is_empty());
}

#[test]
fn attribute_table_is_sorted_and_complete() {
    use glance_a11y::aria::{ATTRS, attr_info};
    assert!(ATTRS.windows(2).all(|w| w[0].name < w[1].name));
    assert_eq!(ATTRS.len(), 52);
    for a in ATTRS {
        assert_eq!(attr_info(a.name), Some(a));
    }
}
