//! The text around a link: its block's own inline content, cut into runs at every in-flow
//! block-level child (a `<div>` between two stretches of inline text starts a new run; only
//! the link's run counts, observed; so does a `<br>`), unless that child is inside a widget: a
//! block-level `<span>` or a `<br>` inside a link or button cuts nothing. Each run is split in two. Widget side: all text (hidden
//! text too) inside a widget, composite or link role element that is inline-level, visible on
//! screen and whose block is this block; a button's text weighs with the links, a tooltip's
//! does not. Other side: rendered, on-screen (not transparent) text outside such widgets and outside block-level
//! descendants, white space alone in an element included (`abc<span> </span>def` is seven
//! characters), and so is the text of an element with `content-visibility: hidden`: only the
//! text's element must be on screen (observed). Each side is concatenated, white space collapsed and trimmed, and counted in
//! characters.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use super::block_of;
use crate::facts::cache::memo;
use crate::facts::targets::{inline_level, is_widget};
use crate::facts::text_boxes::descendants;
use crate::facts::visibility::is_visible_on_screen;
use crate::host::{HostError, Pseudo};
use crate::page::Page;
use crate::snapshot::NodeId;
use crate::style::Display;

/// Per run `(other side, widget side)` lengths, and the run of every weighing widget.
pub(crate) type Runs = (Vec<(usize, usize)>, BTreeMap<NodeId, usize>);

/// Characters of `s` with white space collapsed and trimmed.
fn collapsed_len(s: &str) -> usize {
    let words: Vec<&str> = s.split_whitespace().collect();
    words.iter().map(|w| w.chars().count()).sum::<usize>() + words.len().saturating_sub(1)
}

/// A widget weighs with the links when it is laid out inline-level in `block` and shown
/// (a `display:block` button does not, nor one hidden, transparent or moved off screen,
/// observed).
fn weighs(page: &Page<'_>, w: NodeId, block: NodeId) -> Result<bool, HostError> {
    Ok(inline_level(page.style(w, Pseudo::None).display()?)
        && is_visible_on_screen(page, w)?
        && block_of(page, w)? == Some(block))
}

/// An element that ends the current run: laid out block-level directly in `block`, or any
/// `<br>`, even one with `display: none` (observed: #lt-br).
fn breaks_run(page: &Page<'_>, e: NodeId, block: NodeId) -> Result<bool, HostError> {
    if page.snapshot().is_html(e, "br") {
        return Ok(true);
    }
    let d = page.style(e, Pseudo::None).display()?;
    Ok(!inline_level(d)
        && !matches!(d, Display::Contents | Display::None)
        && block_of(page, e)? == Some(block))
}

fn nearest_widget(page: &Page<'_>, t: NodeId, block: NodeId) -> Result<Option<NodeId>, HostError> {
    for a in page.snapshot().ancestors(t).take_while(|&a| a != block) {
        if is_widget(page, a)? {
            return Ok(Some(a));
        }
    }
    Ok(None)
}

/// The text node's element is on screen: hidden or transparent (`opacity: 0`) text does not
/// count (observed: #lt-opacity).
fn shows(page: &Page<'_>, t: NodeId) -> Result<bool, HostError> {
    match page.snapshot().parent(t) {
        Some(p) => is_visible_on_screen(page, p),
        None => Ok(false),
    }
}

fn compute(page: &Page<'_>, block: NodeId) -> Result<Runs, HostError> {
    let snap = page.snapshot();
    let mut sides: Vec<(String, String)> = alloc::vec![(String::new(), String::new())];
    let mut run_of = BTreeMap::new();
    for d in descendants(page, block) {
        if snap.is_element(d) {
            // Nothing inside a widget cuts the run, whether it weighs or not (observed).
            let inside_widget = nearest_widget(page, d, block)?.is_some();
            if !inside_widget && breaks_run(page, d, block)? {
                sides.push((String::new(), String::new()));
            } else if is_widget(page, d)? && weighs(page, d, block)? {
                run_of.insert(d, sides.len() - 1);
            }
            continue;
        }
        let run = sides.last_mut().expect("one run at least");
        match nearest_widget(page, d, block)? {
            Some(w) if run_of.contains_key(&w) => run.1.push_str(snap.text(d)),
            None if shows(page, d)? && block_of(page, d)? == Some(block) => {
                run.0.push_str(snap.text(d));
            }
            _ => {}
        }
    }
    let counts = sides
        .iter()
        .map(|(o, w)| (collapsed_len(o), collapsed_len(w)))
        .collect();
    Ok((counts, run_of))
}

/// `(other side, widget side)` of the run holding `link` in `block`; `None` when the link
/// does not weigh there itself.
pub(super) fn counts_around(
    page: &Page<'_>,
    link: NodeId,
    block: NodeId,
) -> Result<Option<(usize, usize)>, HostError> {
    let (counts, run_of) = memo(&page.facts().block_text[block.idx()], || {
        compute(page, block)
    })?;
    Ok(run_of.get(&link).map(|&r| counts[r]))
}
