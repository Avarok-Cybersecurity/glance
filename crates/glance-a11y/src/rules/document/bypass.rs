//! bypass: a page with links offers a way to skip repeated blocks (WCAG 2.4.1). Page level;
//! applies to the root `<html>` of a page whose document (not its shadow trees) holds an
//! `a[href]` of any namespace, and in a frame's document
//! with or without links (observed in frame runs). any: internal-link-present
//! (an `<a>` whose `href` is `#` and a non-empty fragment), header-present (a heading that
//! assistive technology can reach; related: the headings), landmark (a reachable `main`;
//! related: the mains). A check that finds nothing cannot tell, so the rule never fails: a
//! page with none of the three needs review.

use alloc::vec::Vec;

use super::is_document_html;
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::at::is_hidden_for_at;
use crate::facts::roles::role;
use crate::page::Page;
use crate::snapshot::NodeId;

/// `a[href]` elements of the document itself, in any namespace (SVG links count) but not in
/// shadow trees.
fn links<'p>(page: &'p Page<'_>) -> impl Iterator<Item = NodeId> + 'p {
    let snap = page.snapshot();
    snap.nodes().filter(move |&n| {
        snap.is_element(n)
            && snap.tag(n) == "a"
            && snap.root(n) == 0
            && snap.attr(n, "href").is_some()
    })
}

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    Ok(is_document_html(page, n) && (!page.initiator() || links(page).next().is_some()))
}

fn found(related: Vec<NodeId>) -> CheckOutcome {
    if related.is_empty() {
        return CheckOutcome::bare(Tri::Undefined);
    }
    CheckOutcome {
        result: Tri::True,
        data: serde_json::Value::Null,
        related,
    }
}

fn internal_link(page: &Page<'_>, _: NodeId, _: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    let snap = page.snapshot();
    let internal = links(page).any(|a| {
        snap.attr(a, "href")
            .and_then(|h| h.strip_prefix('#'))
            .is_some_and(|f| !f.is_empty())
    });
    Ok(CheckOutcome::bare(if internal {
        Tri::True
    } else {
        Tri::Undefined
    }))
}

/// Reachable elements whose effective role is `wanted`, in document order.
fn with_role(page: &Page<'_>, wanted: &str) -> Result<Vec<NodeId>, CheckError> {
    let snap = page.snapshot();
    let mut out = Vec::new();
    for n in snap.nodes().filter(|&n| snap.is_element(n)) {
        if role(page, n)? == Some(wanted) && !is_hidden_for_at(page, n)? {
            out.push(n);
        }
    }
    Ok(out)
}

pub const RULE: Rule = Rule {
    id: "bypass",
    applies,
    checks: &[
        Check {
            id: "internal-link-present",
            evaluate: internal_link,
        },
        Check {
            id: "header-present",
            evaluate: |page, _, _| Ok(found(with_role(page, "heading")?)),
        },
        Check {
            id: "landmark",
            evaluate: |page, _, _| Ok(found(with_role(page, "main")?)),
        },
    ],
    after: None,
};
