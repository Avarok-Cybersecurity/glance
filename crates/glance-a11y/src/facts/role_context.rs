//! The snapshot's answers to `aria::ImplicitRoleContext`. The two questions that need a name
//! (`form`, `section`) are computed before the table is consulted, and only for those tags, so
//! host errors surface as errors rather than as a guessed role.

use super::name::{aria_label, labelledby_text};
use super::roles::explicit_role;
use crate::aria::ImplicitRoleContext;
use crate::host::HostError;
use crate::page::Page;
use crate::snapshot::NodeId;

pub(crate) struct PageRoleContext<'p, 'a> {
    page: &'p Page<'a>,
    n: NodeId,
    named_by_aria: bool,
    titled: bool,
}

impl<'p, 'a> PageRoleContext<'p, 'a> {
    pub(crate) fn new(page: &'p Page<'a>, n: NodeId) -> Result<Self, HostError> {
        let snap = page.snapshot();
        let needs_name = snap.is_html(n, "form") || snap.is_html(n, "section");
        let named_by_aria =
            needs_name && (aria_label(page, n).is_some() || !labelledby_text(page, n)?.is_empty());
        let titled = snap.attr(n, "title").is_some_and(|t| !t.trim().is_empty());
        Ok(Self {
            page,
            n,
            named_by_aria,
            titled,
        })
    }
}

const SECTIONING_TAGS: [&str; 5] = ["article", "aside", "main", "nav", "section"];
const SECTIONING_ROLES: [&str; 5] = ["article", "complementary", "main", "navigation", "region"];

impl ImplicitRoleContext for PageRoleContext<'_, '_> {
    fn attr(&self, name: &str) -> Option<&str> {
        self.page.snapshot().attr(self.n, name)
    }

    /// The author-supplied name of a form: `aria-labelledby`, `aria-label` or `title` (forms do
    /// not take a name from their content).
    fn has_accessible_name(&self) -> bool {
        self.named_by_aria || self.titled
    }

    fn is_named_by_aria(&self) -> bool {
        self.named_by_aria
    }

    fn in_sectioning_scope(&self) -> bool {
        let snap = self.page.snapshot();
        snap.ancestors(self.n).any(|a| {
            SECTIONING_TAGS.iter().any(|t| snap.is_html(a, t))
                || explicit_role(self.page, a).is_some_and(|r| SECTIONING_ROLES.contains(&r))
        })
    }

    fn in_grid_table(&self) -> bool {
        let snap = self.page.snapshot();
        snap.ancestors(self.n)
            .find(|&a| snap.is_html(a, "table"))
            .and_then(|t| explicit_role(self.page, t))
            .is_some_and(|r| r == "grid" || r == "treegrid")
    }

    /// `scope=row` heads a row and `scope=col` a column; otherwise a `th` outside `thead`
    /// that is the first cell of its row and is followed by a `td` heads the row.
    fn heads_row(&self) -> bool {
        let snap = self.page.snapshot();
        let scope = snap.attr(self.n, "scope").map(str::trim);
        if scope.is_some_and(|s| s.eq_ignore_ascii_case("row")) {
            return true;
        }
        if scope.is_some_and(|s| s.eq_ignore_ascii_case("col")) {
            return false;
        }
        let Some(row) = snap.dom_parent(self.n).filter(|&r| snap.is_html(r, "tr")) else {
            return false;
        };
        if snap
            .dom_parent(row)
            .is_some_and(|g| snap.is_html(g, "thead"))
        {
            return false;
        }
        let mut cells = snap
            .children(row)
            .filter(|&c| snap.is_html(c, "td") || snap.is_html(c, "th"));
        cells.next() == Some(self.n) && cells.any(|c| snap.is_html(c, "td"))
    }

    fn is_summary_of_details(&self) -> bool {
        let snap = self.page.snapshot();
        snap.dom_parent(self.n)
            .is_some_and(|p| snap.is_html(p, "details"))
    }
}
