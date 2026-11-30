//! HTML tables (the HTML table model, simplified): rows, the cell grid with `colspan` and
//! `rowspan`, and the data-versus-layout decision the table rules share.

use alloc::vec;
use alloc::vec::Vec;

use crate::page::Page;
use crate::snapshot::NodeId;

/// The `tr` rows of a table in tree order: its own `tr` children and those of its `thead`,
/// `tbody` and `tfoot` children. Nested tables are not entered.
pub fn rows(page: &Page<'_>, table: NodeId) -> Vec<NodeId> {
    let snap = page.snapshot();
    let mut out = Vec::new();
    for c in snap.children(table) {
        if snap.is_html(c, "tr") {
            out.push(c);
        } else if ["thead", "tbody", "tfoot"]
            .iter()
            .any(|t| snap.is_html(c, t))
        {
            out.extend(snap.children(c).filter(|&r| snap.is_html(r, "tr")));
        }
    }
    out
}

/// The `td` and `th` children of a row.
pub fn row_cells<'p>(page: &'p Page<'_>, row: NodeId) -> impl Iterator<Item = NodeId> + 'p {
    let snap = page.snapshot();
    snap.children(row)
        .filter(move |&c| snap.is_html(c, "td") || snap.is_html(c, "th"))
}

fn span(page: &Page<'_>, cell: NodeId, attr: &str, min: usize, max: usize) -> usize {
    page.snapshot()
        .attr(cell, attr)
        .and_then(|v| v.trim().parse::<usize>().ok())
        .map_or(1, |v| v.clamp(min, max))
}

/// The cell grid: `grid[row][col]` is the cell covering that slot, `None` where no cell does.
/// `rowspan=0` extends to the last row.
pub fn grid(page: &Page<'_>, table: NodeId) -> Vec<Vec<Option<NodeId>>> {
    let rows = rows(page, table);
    let mut g: Vec<Vec<Option<NodeId>>> = vec![Vec::new(); rows.len()];
    for (r, &row) in rows.iter().enumerate() {
        let mut col = 0;
        for cell in row_cells(page, row) {
            while g[r].get(col).is_some_and(Option::is_some) {
                col += 1;
            }
            let cs = span(page, cell, "colspan", 1, 1000);
            let rs = match span(page, cell, "rowspan", 0, 65534) {
                0 => rows.len() - r,
                n => n.min(rows.len() - r),
            };
            for line in g.iter_mut().skip(r).take(rs) {
                if line.len() < col + cs {
                    line.resize(col + cs, None);
                }
                for slot in &mut line[col..col + cs] {
                    *slot = Some(cell);
                }
            }
            col += cs;
        }
    }
    let width = g.iter().map(Vec::len).max().unwrap_or(0);
    for line in &mut g {
        line.resize(width, None);
    }
    g
}
