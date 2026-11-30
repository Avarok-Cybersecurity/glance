//! Page = Snapshot + Host + memo caches. Rules and facts read the page only through this type,
//! so every host answer is fetched at most once per node per run.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::{OnceCell, RefCell};

use crate::facts::FactCache;
use crate::facts::cache::memo;
use crate::host::{Host, HostError, MediaState, Pseudo, Rect, ScrollBox, Viewport};
use crate::snapshot::{NodeId, Snapshot};
use crate::style::StyleRow;

type Slots<T> = Vec<OnceCell<T>>;

fn slots<T>(n: usize) -> Slots<T> {
    (0..n).map(|_| OnceCell::new()).collect()
}

/// One run's view of the page.
pub struct Page<'a> {
    snap: &'a Snapshot,
    host: RefCell<&'a mut dyn Host>,
    styles: [Slots<Box<StyleRow>>; 3],
    pseudo_contents: [Slots<Box<str>>; 2],
    border_boxes: Slots<Rect>,
    client_rects: Slots<Box<[Rect]>>,
    text_rects: Slots<Box<[Rect]>>,
    scrolls: Slots<ScrollBox>,
    viewport: OnceCell<Viewport>,
    facts: FactCache<'a>,
    initiator: bool,
    in_focus_order: bool,
    host_shown: bool,
}

impl<'a> Page<'a> {
    pub fn new(snap: &'a Snapshot, host: &'a mut dyn Host) -> Self {
        let n = snap.len();
        Self {
            snap,
            host: RefCell::new(host),
            styles: [slots(n), slots(n), slots(n)],
            pseudo_contents: [slots(n), slots(n)],
            border_boxes: slots(n),
            client_rects: slots(n),
            text_rects: slots(n),
            scrolls: slots(n),
            viewport: OnceCell::new(),
            facts: FactCache::new(n),
            initiator: true,
            in_focus_order: true,
            host_shown: true,
        }
    }

    /// The page of a document a run reaches: in the window the run started in (`initiator`)
    /// or in a frame, whose hosts are or are not all in the focus order, and whose own host is
    /// or is not large enough to show content. A page made with [`Page::new`] is the top
    /// window's, which no frame hosts.
    #[must_use]
    pub fn run_in(mut self, initiator: bool, in_focus_order: bool, host_shown: bool) -> Self {
        self.initiator = initiator;
        self.in_focus_order = in_focus_order;
        self.host_shown = host_shown;
        self
    }

    /// Whether this document is the one the run started in (not a frame's).
    pub fn initiator(&self) -> bool {
        self.initiator
    }

    /// Whether every frame hosting this document is in the focus order.
    pub fn in_focus_order(&self) -> bool {
        self.in_focus_order
    }

    /// Whether the frame hosting this document is large enough to show content.
    pub fn host_shown(&self) -> bool {
        self.host_shown
    }

    pub fn snapshot(&self) -> &'a Snapshot {
        self.snap
    }

    pub(crate) fn facts(&self) -> &FactCache<'a> {
        &self.facts
    }

    /// Computed style of an element (or its pseudo-element).
    pub fn style(&self, n: NodeId, pseudo: Pseudo) -> Result<&StyleRow, HostError> {
        let cell = &self.styles[pseudo.code() as usize][n.idx()];
        memo(cell, || {
            self.host.borrow_mut().styles(n, pseudo).map(Box::new)
        })
        .map(|b| &**b)
    }

    /// Computed `content` of an element's `::before` / `::after`.
    pub fn pseudo_content(&self, n: NodeId, pseudo: Pseudo) -> Result<&str, HostError> {
        let slot = match pseudo {
            Pseudo::Before => 0,
            Pseudo::After => 1,
            Pseudo::None => {
                return Err(HostError::new("pseudoContent", "not a pseudo-element"));
            }
        };
        memo(&self.pseudo_contents[slot][n.idx()], || {
            self.host
                .borrow_mut()
                .pseudo_content(n, pseudo)
                .map(String::into_boxed_str)
        })
        .map(|b| &**b)
    }

    pub fn border_box(&self, n: NodeId) -> Result<Rect, HostError> {
        memo(&self.border_boxes[n.idx()], || {
            self.host.borrow_mut().border_box(n)
        })
        .copied()
    }

    pub fn client_rects(&self, n: NodeId) -> Result<&[Rect], HostError> {
        let fetch = || {
            let mut out = Vec::new();
            self.host.borrow_mut().client_rects(n, &mut out)?;
            Ok(out.into_boxed_slice())
        };
        memo(&self.client_rects[n.idx()], fetch).map(|b| &**b)
    }

    pub fn text_rects(&self, n: NodeId) -> Result<&[Rect], HostError> {
        let fetch = || {
            let mut out = Vec::new();
            self.host.borrow_mut().text_rects(n, &mut out)?;
            Ok(out.into_boxed_slice())
        };
        memo(&self.text_rects[n.idx()], fetch).map(|b| &**b)
    }

    pub fn scroll(&self, n: NodeId) -> Result<ScrollBox, HostError> {
        memo(&self.scrolls[n.idx()], || self.host.borrow_mut().scroll(n)).copied()
    }

    pub fn viewport(&self) -> Result<Viewport, HostError> {
        memo(&self.viewport, || self.host.borrow_mut().viewport()).copied()
    }

    /// Playback facts of a media element. Not memoised: one rule asks once per element.
    pub fn media(&self, n: NodeId) -> Result<MediaState, HostError> {
        self.host.borrow_mut().media(n)
    }

    /// Hit test. Not memoised: callers ask for distinct points.
    pub fn elements_from_point(&self, x: f64, y: f64) -> Result<Vec<NodeId>, HostError> {
        let mut out = Vec::new();
        self.host.borrow_mut().elements_from_point(x, y, &mut out)?;
        Ok(out)
    }
}
