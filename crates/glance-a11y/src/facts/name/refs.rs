//! `aria-labelledby` references joined into text.

use alloc::string::String;
use alloc::vec::Vec;

use super::{Walk, controls, element_text};
use crate::facts::at::is_hidden_for_at;
use crate::host::HostError;
use crate::page::Page;
use crate::snapshot::NodeId;

/// The referenced elements' text. A form control that names itself gives no value (observed:
/// conformance/cases/label/71-labelledby-self-and-raw-text.html).
pub(super) fn join_refs(
    page: &Page<'_>,
    named: NodeId,
    refs: &[NodeId],
    walk: Walk,
) -> Result<String, HostError> {
    let mut parts = Vec::with_capacity(refs.len());
    for &r in refs {
        let w = Walk {
            include_hidden: walk.include_hidden || is_hidden_for_at(page, r)?,
            ..walk
        };
        if r == named && controls::embedded_value(page, r, w)?.is_some() {
            continue;
        }
        parts.push(element_text(page, r, w)?);
    }
    Ok(parts.join(" "))
}
