//! Image maps: which `<map>` an `<area>` belongs to and which image uses that map.

use crate::page::Page;
use crate::snapshot::NodeId;

/// The nearest flattened-tree `<map>` ancestor of an element.
pub fn map_of(page: &Page<'_>, n: NodeId) -> Option<NodeId> {
    let snap = page.snapshot();
    snap.ancestors(n).find(|&a| snap.is_html(a, "map"))
}

/// The first `<img>` in the map's root whose `usemap` is `#` followed by the map's `name`
/// (or, without a name, its `id`), compared exactly.
pub fn image_using_map(page: &Page<'_>, map: NodeId) -> Option<NodeId> {
    let snap = page.snapshot();
    let name = snap.attr(map, "name").or_else(|| snap.attr(map, "id"))?;
    let root = snap.root(map);
    snap.nodes().find(|&n| {
        snap.is_html(n, "img")
            && snap.root(n) == root
            && snap
                .attr(n, "usemap")
                .and_then(|u| u.strip_prefix('#'))
                .is_some_and(|u| u == name)
    })
}

/// For an `<area>` inside a `<map>`: the image using the map, else the map. Visibility of such
/// an area is that of its proxy (concepts-visibility.md, observed matrix).
pub fn area_proxy(page: &Page<'_>, n: NodeId) -> Option<NodeId> {
    if !page.snapshot().is_html(n, "area") {
        return None;
    }
    let map = map_of(page, n)?;
    Some(image_using_map(page, map).unwrap_or(map))
}
