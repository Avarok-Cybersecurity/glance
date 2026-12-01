//! Colours under opacity groups (probed: x-opacity-groups). An element with `opacity` below 1
//! is composited as a group: its content, its own background included, is flattened first and
//! then faded over what lies under the element.
//!
//! - The background is that physical result: inside a group, an opaque layer hides the
//!   group's lower layers but the group still shows the page under it.
//! - The text colour is faded at each group, innermost first, over the backdrop between that
//!   group and the next one out (that group's own background included, its fade not); the
//!   outermost group fades over everything under it, down to the white canvas.
//!
//! Without a group both reduce to the plain walk: each layer composited over the one below.

use alloc::vec::Vec;

use super::foreground::opacity;
use crate::css::Rgba;
use crate::engine::rule::CheckError;
use crate::host::Pseudo;
use crate::page::Page;
use crate::snapshot::NodeId;

/// The walk's layers (raw `background-color`, owner), top to bottom.
pub type Layers = [(Rgba, NodeId)];

fn chain(page: &Page<'_>, n: NodeId) -> Vec<NodeId> {
    core::iter::once(n)
        .chain(page.snapshot().ancestors(n))
        .collect()
}

fn own(layers: &Layers, e: NodeId) -> Option<Rgba> {
    layers.iter().find(|&&(_, l)| l == e).map(|&(c, _)| c)
}

fn alpha(page: &Page<'_>, e: NodeId) -> Result<f64, CheckError> {
    Ok(page.style(e, Pseudo::None).opacity()?)
}

/// The chain elements with `opacity` below 1, innermost first.
fn groups(page: &Page<'_>, chain: &[NodeId]) -> Result<Vec<usize>, CheckError> {
    let mut out = Vec::new();
    for (i, &e) in chain.iter().enumerate() {
        if alpha(page, e)? < 1.0 {
            out.push(i);
        }
    }
    Ok(out)
}

/// Boxes under the text that are not its ancestors, each faded by its own opacity.
fn foreign_under(
    page: &Page<'_>,
    chain: &[NodeId],
    layers: &Layers,
    mut c: Rgba,
) -> Result<Rgba, CheckError> {
    for &(l, e) in layers {
        if !chain.contains(&e) {
            c = c.over(l.with_opacity(opacity(page, e)?));
        }
    }
    Ok(c)
}

/// The background under the text.
pub fn background_color(page: &Page<'_>, n: NodeId, layers: &Layers) -> Result<Rgba, CheckError> {
    let chain = chain(page, n);
    if groups(page, &chain)?.is_empty() {
        let mut color = Rgba::WHITE;
        for &(c, e) in layers.iter().rev() {
            color = c.with_opacity(opacity(page, e)?).over(color);
        }
        return Ok(color);
    }
    let mut content = Rgba::TRANSPARENT;
    for &e in &chain {
        if let Some(c) = own(layers, e) {
            content = content.over(c);
        }
        let o = alpha(page, e)?;
        if o < 1.0 {
            content = content.with_opacity(o);
        }
    }
    Ok(foreign_under(page, &chain, layers, content)?.over(Rgba::WHITE))
}

/// The text colour `text` as painted, `bg` being the background the text is judged against.
pub fn foreground_color(
    page: &Page<'_>,
    n: NodeId,
    text: Rgba,
    layers: &Layers,
    bg: Rgba,
) -> Result<Rgba, CheckError> {
    let chain = chain(page, n);
    let groups = groups(page, &chain)?;
    if groups.is_empty() {
        return Ok(text.over(bg));
    }
    let mut c = text;
    for (k, &g) in groups.iter().enumerate() {
        let next = groups.get(k + 1).copied();
        let mut backdrop = Rgba::TRANSPARENT;
        for &e in &chain[g + 1..next.map_or(chain.len(), |x| x + 1)] {
            if let Some(l) = own(layers, e) {
                backdrop = backdrop.over(l);
            }
        }
        if next.is_none() {
            backdrop = foreign_under(page, &chain, layers, backdrop)?.over(Rgba::WHITE);
        }
        c = c.with_opacity(alpha(page, chain[g])?).over(backdrop);
    }
    Ok(c)
}
