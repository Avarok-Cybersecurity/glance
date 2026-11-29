//! Implicit (native) roles of HTML elements as the engine resolves them
//! (concepts-roles.md § Implicit roles, rules-aria-tables-elements.md §1), deviations from
//! html-aria included. Conditions that need the page are asked of the caller through
//! [`ImplicitRoleContext`]; only the questions a given tag needs are asked.

/// The page facts the implicit-role table depends on, supplied by the engine.
pub trait ImplicitRoleContext {
    /// The element's attribute value (`name` lower-case), `None` when absent.
    fn attr(&self, name: &str) -> Option<&str>;
    /// `form`: the element has a non-empty accessible name.
    fn has_accessible_name(&self) -> bool;
    /// `section`: a non-empty name comes from `aria-label` or `aria-labelledby` (a `title`
    /// alone does not make a region).
    fn is_named_by_aria(&self) -> bool;
    /// `header`/`footer`: inside `article`, `aside`, `main`, `nav`, `section`, or an element
    /// with one of those elements' roles.
    fn in_sectioning_scope(&self) -> bool;
    /// `td`: inside a table whose role is `grid` or `treegrid`.
    fn in_grid_table(&self) -> bool;
    /// `th`: heads a row (first in a body row followed by data cells, without `scope=col`).
    fn heads_row(&self) -> bool;
    /// `summary`: a summary of a `details` element.
    fn is_summary_of_details(&self) -> bool;
}

/// The implicit role of an element by tag name (ASCII case-insensitive); `None` when the
/// engine gives it none.
pub fn implicit_role(tag: &str, ctx: &impl ImplicitRoleContext) -> Option<&'static str> {
    let mut buf = [0u8; 16];
    let tag = lower(tag, &mut buf)?;
    Some(match tag {
        "a" | "area" => ctx.attr("href").map(|_| "link")?,
        "article" => "article",
        "aside" => "complementary",
        "body" => "document",
        "button" => "button",
        "datalist" => "listbox",
        "details" | "fieldset" | "optgroup" => "group",
        "dfn" | "dt" => "term",
        "dd" => "definition",
        "dialog" => "dialog",
        "figure" => "figure",
        "form" => ctx.has_accessible_name().then_some("form")?,
        "section" => ctx.is_named_by_aria().then_some("region")?,
        "header" => (!ctx.in_sectioning_scope()).then_some("banner")?,
        "footer" => (!ctx.in_sectioning_scope()).then_some("contentinfo")?,
        "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => "heading",
        "hr" => "separator",
        "img" => match ctx.attr("alt") {
            Some("") => "presentation",
            _ => "img",
        },
        "input" => input_role(ctx),
        "li" => "listitem",
        "main" => "main",
        "math" => "math",
        "menu" | "ol" | "ul" => "list",
        "meter" => "meter",
        "nav" => "navigation",
        "option" => "option",
        "output" => "status",
        "progress" => "progressbar",
        "search" => "search",
        "select" => select_role(ctx),
        "summary" => ctx.is_summary_of_details().then_some("button")?,
        "table" => "table",
        "td" => {
            if ctx.in_grid_table() {
                "gridcell"
            } else {
                "cell"
            }
        }
        "th" => {
            if ctx.heads_row() {
                "rowheader"
            } else {
                "columnheader"
            }
        }
        "textarea" => "textbox",
        "tr" => "row",
        "tbody" | "thead" | "tfoot" => "rowgroup",
        _ => return None,
    })
}

/// ASCII-lower-cases a short tag into `buf`; tags longer than the buffer have no role here.
pub(crate) fn lower<'b>(tag: &str, buf: &'b mut [u8; 16]) -> Option<&'b str> {
    let bytes = tag.as_bytes();
    let out = buf.get_mut(..bytes.len())?;
    for (o, b) in out.iter_mut().zip(bytes) {
        *o = b.to_ascii_lowercase();
    }
    core::str::from_utf8(out).ok()
}

fn input_role(ctx: &impl ImplicitRoleContext) -> &'static str {
    let ty = ctx.attr("type").unwrap_or("text");
    let is = |t: &str| ty.eq_ignore_ascii_case(t);
    let has_list = ctx.attr("list").is_some();
    if ["text", "email", "tel", "url", "search"]
        .into_iter()
        .any(is)
        && has_list
    {
        return "combobox";
    }
    if is("search") {
        "searchbox"
    } else if ["button", "image", "reset", "submit"].into_iter().any(is) {
        "button"
    } else if is("checkbox") {
        "checkbox"
    } else if is("radio") {
        "radio"
    } else if is("range") {
        "slider"
    } else if is("number") {
        "spinbutton"
    } else {
        // text, email, tel, url, password, color, date, file, hidden and unknown types.
        "textbox"
    }
}

/// `size` as HTML parses a non-negative integer; unparsable sizes count as absent.
fn select_size(ctx: &impl ImplicitRoleContext) -> Option<u64> {
    let v = ctx
        .attr("size")?
        .trim_matches(|c: char| c.is_ascii_whitespace());
    let digits = v.strip_prefix('+').unwrap_or(v);
    let end = digits
        .bytes()
        .position(|b| !b.is_ascii_digit())
        .unwrap_or(digits.len());
    digits[..end].parse().ok()
}

pub(crate) fn select_is_listbox(ctx: &impl ImplicitRoleContext) -> bool {
    ctx.attr("multiple").is_some() || select_size(ctx).is_some_and(|s| s > 1)
}

fn select_role(ctx: &impl ImplicitRoleContext) -> &'static str {
    if select_is_listbox(ctx) {
        "listbox"
    } else {
        "combobox"
    }
}
