//! The inline exception of target-size (docs/spec/rules-visual-target-size-1.md,
//! "Applicability"): an inline-level target is in a sentence, and not tested, when its block
//! container holds rendered text that no target (nor form control) holds between the same two
//! `<br>`s as the target (a link in a sentence, a checkbox in a label with text). A link alone
//! in a list item, or set off by a `<br>`, is tested; a soft line wrap does not set it off
//! (observed).

use alloc::collections::btree_map::Entry;
use alloc::collections::{BTreeMap, BTreeSet};

use super::targets::inline_level;
use super::text_boxes::descendants;
use super::visibility::is_hidden_for_everyone;
use crate::host::{HostError, Pseudo};
use crate::page::Page;
use crate::snapshot::NodeId;
use crate::style::Display;

/// Elements whose text is part of a form control, never prose around a target.
const CONTROL_TEXT: [&str; 4] = ["select", "option", "optgroup", "textarea"];

/// The nearest flattened ancestor of `n` that is not inline-level (nor `display: contents`).
fn block_container(page: &Page<'_>, n: NodeId) -> Result<Option<NodeId>, HostError> {
    for a in page.snapshot().ancestors(n) {
        let d = page.style(a, Pseudo::None).display()?;
        if !inline_level(d) && d != Display::Contents {
            return Ok(Some(a));
        }
    }
    Ok(None)
}

/// A block container's own inline content cut at its `<br>`s: the segment each descendant
/// starts in, and the segments holding free text.
struct Segments {
    start: BTreeMap<NodeId, u32>,
    with_text: BTreeSet<u32>,
}

fn segments(
    page: &Page<'_>,
    block: NodeId,
    candidates: &BTreeMap<NodeId, u32>,
) -> Result<Segments, HostError> {
    let snap = page.snapshot();
    let mut out = Segments {
        start: BTreeMap::new(),
        with_text: BTreeSet::new(),
    };
    let mut seg = 0;
    for d in descendants(page, block) {
        out.start.insert(d, seg);
        if snap.is_html(d, "br") && block_container(page, d)? == Some(block) {
            seg += 1;
            continue;
        }
        if snap.is_element(d) || snap.text(d).trim().is_empty() {
            continue;
        }
        let held = snap.ancestors(d).take_while(|&a| a != block).any(|a| {
            candidates.contains_key(&a) || CONTROL_TEXT.iter().any(|t| snap.is_html(a, t))
        });
        if !held && block_container(page, d)? == Some(block) && !is_hidden_for_everyone(page, d)? {
            out.with_text.insert(seg);
        }
    }
    Ok(out)
}

/// The segments of each block container met, computed once.
#[derive(Default)]
pub(super) struct InlineException {
    blocks: BTreeMap<NodeId, Segments>,
}

impl InlineException {
    pub(super) fn in_text(
        &mut self,
        page: &Page<'_>,
        n: NodeId,
        candidates: &BTreeMap<NodeId, u32>,
    ) -> Result<bool, HostError> {
        if !inline_level(page.style(n, Pseudo::None).display()?) {
            return Ok(false);
        }
        let Some(block) = block_container(page, n)? else {
            return Ok(false);
        };
        let s = match self.blocks.entry(block) {
            Entry::Occupied(e) => e.into_mut(),
            Entry::Vacant(e) => e.insert(segments(page, block, candidates)?),
        };
        let Some(&first) = s.start.get(&n) else {
            return Ok(false);
        };
        let snap = page.snapshot();
        let inner = descendants(page, n)
            .into_iter()
            .filter(|&d| snap.is_html(d, "br"))
            .count() as u32;
        Ok(s.with_text.range(first..=first + inner).next().is_some())
    }
}
