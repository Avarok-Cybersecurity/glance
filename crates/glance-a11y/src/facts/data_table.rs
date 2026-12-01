//! Data table or layout table. The spec leaves the heuristic open (rules-structure-media-
//! frames-tables.md: "a table with any `th` or a `caption` is treated as data"); the signals
//! below are glance's own, pinned by black-box cases under conformance/cases/table-fake-caption.

use super::roles::role;
use super::table_cells::header_role;
use super::tables::{grid, rows};
use crate::aria::is_presentational_role;
use crate::host::HostError;
use crate::page::Page;
use crate::snapshot::NodeId;

/// Markup that only data tables use: a caption, row groups or column groups, a `summary`, a
/// header cell (a `th`, or a cell whose whole `role` is columnheader or rowheader), or a `td` with `scope`, `abbr` or a non-blank `headers` (observed: `axis` and
/// `headers=""` do not count).
fn has_data_markup(page: &Page<'_>, table: NodeId) -> Result<bool, HostError> {
    let snap = page.snapshot();
    let structural = ["caption", "thead", "tfoot", "colgroup", "col"];
    if snap.attr(table, "summary").is_some()
        || snap
            .children(table)
            .any(|c| structural.iter().any(|t| snap.is_html(c, t)))
    {
        return Ok(true);
    }
    for r in rows(page, table) {
        for c in snap.children(r) {
            if snap.is_html(c, "th")
                || (snap.is_html(c, "td")
                    && (snap.attr(c, "scope").is_some()
                        || snap.attr(c, "abbr").is_some()
                        || snap
                            .attr(c, "headers")
                            .is_some_and(|h| !h.trim().is_empty())
                        || header_role(page, c)?.is_some()))
            {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// A data table: an HTML `<table>` whose role is not presentational, that is given a table
/// role explicitly, carries data-table markup or a non-zero `border` attribute, or that is
/// large: at least 2 rows and 2 columns, and at least 10 grid slots that a cell covers
/// (observed: 2x5 and 3x4 grids and a spanning row over 5 cells are data; 4x2, 3x3 and a
/// 5-over-4 ragged grid are layout; one-row and one-column grids are layout, `border="0"`
/// is not a border).
pub fn is_data_table(page: &Page<'_>, table: NodeId) -> Result<bool, HostError> {
    let snap = page.snapshot();
    if !snap.is_html(table, "table") {
        return Ok(false);
    }
    match role(page, table)? {
        Some(r) if is_presentational_role(r) => return Ok(false),
        Some("grid" | "treegrid" | "table") if snap.attr(table, "role").is_some() => {
            return Ok(true);
        }
        _ => {}
    }
    let bordered = snap
        .attr(table, "border")
        .is_some_and(|b| b.trim().parse::<f64>().map_or(true, |w| w > 0.0));
    if has_data_markup(page, table)? || bordered {
        return Ok(true);
    }
    let g = grid(page, table);
    let cols = g.first().map_or(0, alloc::vec::Vec::len);
    let filled = g.iter().flatten().filter(|s| s.is_some()).count();
    Ok(g.len() >= 2 && cols >= 2 && filled >= 10)
}
