//! HTML element tables: implicit roles (concepts-roles.md, rules-aria-tables-elements.md §1),
//! elements that take no ARIA (§2), naming-prohibited elements and allowed roles.
use glance_a11y::aria::{
    AllowedRoles, ElementAriaPolicy, ImplicitRoleContext, allowed_roles, element_allows_aria_attr,
    element_aria_policy, implicit_role, is_naming_prohibited_element,
};

/// An element description for the tests: attributes plus the context answers.
#[derive(Default)]
struct El {
    attrs: Vec<(&'static str, &'static str)>,
    named: bool,
    aria_named: bool,
    sectioned: bool,
    grid: bool,
    heads_row: bool,
    in_details: bool,
}

impl ImplicitRoleContext for El {
    fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.iter().find(|(n, _)| *n == name).map(|(_, v)| *v)
    }
    fn has_accessible_name(&self) -> bool {
        self.named
    }
    fn is_named_by_aria(&self) -> bool {
        self.aria_named
    }
    fn in_sectioning_scope(&self) -> bool {
        self.sectioned
    }
    fn in_grid_table(&self) -> bool {
        self.grid
    }
    fn heads_row(&self) -> bool {
        self.heads_row
    }
    fn is_summary_of_details(&self) -> bool {
        self.in_details
    }
}

fn with(attrs: &[(&'static str, &'static str)]) -> El {
    El {
        attrs: attrs.to_vec(),
        ..El::default()
    }
}

fn role(tag: &str, el: &El) -> Option<&'static str> {
    implicit_role(tag, el)
}

#[test]
fn unconditional_mappings() {
    let plain = El::default();
    let table = "article:article aside:complementary body:document button:button \
        datalist:listbox details:group fieldset:group optgroup:group dfn:term dt:term \
        dd:definition dialog:dialog figure:figure h1:heading h6:heading hr:separator \
        li:listitem main:main math:math menu:list ol:list ul:list meter:meter nav:navigation \
        option:option output:status progress:progressbar search:search table:table \
        textarea:textbox tr:row tbody:rowgroup thead:rowgroup tfoot:rowgroup td:cell \
        th:columnheader";
    for pair in table.split_whitespace() {
        let (tag, want) = pair.split_once(':').unwrap();
        assert_eq!(role(tag, &plain), Some(want), "{tag}");
        assert_eq!(role(&tag.to_ascii_uppercase(), &plain), Some(want), "{tag}");
    }
    let none = "html head address b blockquote code del ins div dl em hgroup p pre small span \
        strong sub sup svg time mark iframe video audio canvas label legend object embed picture \
        abbr cite q s u i kbd samp var wbr ruby data map template noscript script style title \
        meta link base a area section form summary";
    for tag in none.split_whitespace() {
        assert_eq!(role(tag, &plain), None, "{tag}");
    }
}

#[test]
fn conditional_mappings() {
    assert_eq!(role("a", &with(&[("href", "#")])), Some("link"));
    assert_eq!(role("area", &with(&[("href", "")])), Some("link"));
    let named = El {
        named: true,
        ..El::default()
    };
    assert_eq!(role("form", &named), Some("form"));
    let aria_named = El {
        aria_named: true,
        named: true,
        ..El::default()
    };
    assert_eq!(role("section", &aria_named), Some("region"));
    assert_eq!(
        role("section", &named),
        None,
        "title alone does not make a region"
    );
    assert_eq!(role("header", &El::default()), Some("banner"));
    assert_eq!(role("footer", &El::default()), Some("contentinfo"));
    let scoped = El {
        sectioned: true,
        ..El::default()
    };
    assert_eq!(role("header", &scoped), None);
    assert_eq!(role("footer", &scoped), None);
    assert_eq!(role("img", &with(&[("alt", "")])), Some("presentation"));
    assert_eq!(
        role("img", &with(&[("alt", ""), ("title", "t")])),
        Some("presentation")
    );
    assert_eq!(role("img", &with(&[("alt", "x")])), Some("img"));
    assert_eq!(role("img", &El::default()), Some("img"));
    assert_eq!(role("select", &El::default()), Some("combobox"));
    assert_eq!(role("select", &with(&[("multiple", "")])), Some("listbox"));
    assert_eq!(role("select", &with(&[("size", "4")])), Some("listbox"));
    assert_eq!(role("select", &with(&[("size", "1")])), Some("combobox"));
    let grid = El {
        grid: true,
        ..El::default()
    };
    assert_eq!(role("td", &grid), Some("gridcell"));
    let row_head = El {
        heads_row: true,
        ..El::default()
    };
    assert_eq!(role("th", &row_head), Some("rowheader"));
    let summary = El {
        in_details: true,
        ..El::default()
    };
    assert_eq!(role("summary", &summary), Some("button"));
}

#[test]
fn input_types() {
    let table = "-:textbox text:textbox email:textbox tel:textbox url:textbox password:textbox \
        color:textbox date:textbox file:textbox hidden:textbox bogus:textbox search:searchbox \
        button:button image:button reset:button submit:button checkbox:checkbox radio:radio \
        range:slider number:spinbutton CHECKBOX:checkbox";
    for pair in table.split_whitespace() {
        let (ty, want) = pair.split_once(':').unwrap();
        let el = if ty == "-" {
            El::default()
        } else {
            with(&[("type", ty)])
        };
        assert_eq!(role("input", &el), Some(want), "type={ty}");
    }
    for ty in ["text", "email", "tel", "url", "search"] {
        assert_eq!(
            role("input", &with(&[("type", ty), ("list", "d")])),
            Some("combobox"),
            "{ty}"
        );
    }
    assert_eq!(role("input", &with(&[("list", "d")])), Some("combobox"));
    assert_eq!(
        role("input", &with(&[("type", "password"), ("list", "d")])),
        Some("textbox")
    );
}

#[test]
fn elements_without_aria() {
    assert_eq!(element_aria_policy("br"), ElementAriaPolicy::OnlyAriaHidden);
    assert_eq!(
        element_aria_policy("wbr"),
        ElementAriaPolicy::OnlyAriaHidden
    );
    assert_eq!(
        element_aria_policy("picture"),
        ElementAriaPolicy::OnlyAriaHidden
    );
    assert_eq!(element_aria_policy("col"), ElementAriaPolicy::NoAria);
    assert_eq!(element_aria_policy("colgroup"), ElementAriaPolicy::NoAria);
    assert_eq!(element_aria_policy("div"), ElementAriaPolicy::Any);
    assert!(element_allows_aria_attr("br", "aria-hidden"));
    assert!(!element_allows_aria_attr("br", "aria-label"));
    assert!(!element_allows_aria_attr("col", "aria-hidden"));
    for tag in ["br", "col", "picture"] {
        assert!(element_allows_aria_attr(tag, "aria-colindextext"), "{tag}");
        assert!(element_allows_aria_attr(tag, "aria-rowindextext"), "{tag}");
    }
    assert!(element_allows_aria_attr("div", "aria-checked"));
}

#[test]
fn naming_prohibited_elements() {
    let yes = "abbr b bdi caption cite code data dd del div em figcaption i ins kbd label legend \
        mark p pre q rt s samp small span strong sub sup time u var";
    for tag in yes.split_whitespace() {
        assert!(is_naming_prohibited_element(tag, false), "{tag}");
    }
    assert!(is_naming_prohibited_element("a", false));
    assert!(!is_naming_prohibited_element("a", true));
    for tag in ["button", "section", "nav", "img", "applet", "input", "h1"] {
        assert!(!is_naming_prohibited_element(tag, false), "{tag}");
    }
}

#[test]
fn allowed_roles_spot_checks() {
    let only = |tag: &str, el: &El| match allowed_roles(tag, el) {
        AllowedRoles::Only(r) => r.to_vec(),
        other => panic!("{tag}: {other:?}"),
    };
    assert_eq!(allowed_roles("div", &El::default()), AllowedRoles::Any);
    for tag in [
        "area", "base", "body", "datalist", "head", "html", "meta", "script", "style", "template",
        "textarea", "title",
    ] {
        let el = with(&[("href", "#")]);
        assert_eq!(allowed_roles(tag, &el), AllowedRoles::NoRole, "{tag}");
    }
    assert_eq!(
        allowed_roles("select", &with(&[("multiple", "")])),
        AllowedRoles::NoRole
    );
    assert!(only("a", &with(&[("href", "#")])).contains(&"button"));
    assert!(!only("a", &with(&[("href", "#")])).contains(&"heading"));
    assert!(only("button", &El::default()).contains(&"switch"));
    assert_eq!(only("img", &with(&[("alt", "")])), ["none", "presentation"]);
    assert!(only("li", &El::default()).contains(&"tab"));
    assert!(only("ul", &El::default()).contains(&"tablist"));
    assert_eq!(
        only("input", &with(&[("type", "radio")])),
        ["menuitemradio"]
    );
}
