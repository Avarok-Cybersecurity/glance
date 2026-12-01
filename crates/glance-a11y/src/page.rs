//! Page = Snapshot + Host + memo caches. Rules and facts read the page only through this type,
//! so every host answer is fetched at most once per node per run.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::{OnceCell, RefCell};

use crate::facts::FactCache;
use crate::facts::cache::memo;
use crate::host::{
    Host, HostError, InlineDeclaration, MediaState, Pseudo, Rect, ScrollBox, StyleSheets, Viewport,
};
pub use crate::page_style::Style;
use crate::page_style::StyleCache;
use crate::snapshot::{NodeId, Snapshot};
use crate::style::{GroupStyle, StyleGroup};

type Slots<T> = Vec<OnceCell<T>>;

fn slots<T>(n: usize) -> Slots<T> {
    (0..n).map(|_| OnceCell::new()).collect()
}

/// One run's view of the page.
pub struct Page<'a> {
    snap: &'a Snapshot,
    host: RefCell<&'a mut dyn Host>,
    styles: StyleCache,
    border_boxes: Slots<Rect>,
    client_rects: Slots<Box<[Rect]>>,
    text_rects: Slots<Box<[Rect]>>,
    scrolls: Slots<ScrollBox>,
    inline_styles: Slots<Box<[InlineDeclaration]>>,
    viewport: OnceCell<Viewport>,
    style_sheets: OnceCell<StyleSheets>,
    pseudo_owners: OnceCell<Option<Box<[bool]>>>,
    facts: FactCache<'a>,
    initiator: bool,
    in_focus_order: bool,
    host_shown: bool,
    fast: bool,
}

impl<'a> Page<'a> {
    pub fn new(snap: &'a Snapshot, host: &'a mut dyn Host) -> Self {
        let n = snap.len();
        Self {
            snap,
            host: RefCell::new(host),
            styles: StyleCache::new(n),
            border_boxes: slots(n),
            client_rects: slots(n),
            text_rects: slots(n),
            scrolls: slots(n),
            inline_styles: slots(n),
            viewport: OnceCell::new(),
            style_sheets: OnceCell::new(),
            pseudo_owners: OnceCell::new(),
            facts: FactCache::new(n),
            initiator: true,
            in_focus_order: true,
            host_shown: true,
            fast: false,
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

    /// Fast mode (RunOptions::fast): rules and facts may make the trades listed in
    /// conformance/fast/trades.json, and only those. A page made with [`Page::new`] is exact.
    #[must_use]
    pub fn fast_mode(mut self, fast: bool) -> Self {
        self.fast = fast;
        self
    }

    /// Whether this run is in fast mode.
    pub fn fast(&self) -> bool {
        self.fast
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

    /// Computed style of an element (or its pseudo-element), read one group at a time.
    pub fn style(&self, n: NodeId, pseudo: Pseudo) -> Style<'_, 'a> {
        Style::new(self, n, pseudo)
    }

    pub(crate) fn style_group(
        &self,
        n: NodeId,
        pseudo: Pseudo,
        group: StyleGroup,
    ) -> Result<&GroupStyle, HostError> {
        self.styles.get(n, pseudo, group, || {
            self.host.borrow_mut().styles(n, pseudo, group)
        })
    }

    /// The element's `::before` / `::after` generates content: its computed `content` is
    /// neither `none` nor `normal` (an empty string `""` is generated content).
    pub fn generates_content(&self, n: NodeId, pseudo: Pseudo) -> Result<bool, HostError> {
        let c = self.pseudo_content(n, pseudo)?.trim();
        Ok(!matches!(c, "none" | "normal" | ""))
    }

    /// Computed `content` of an element's `::before` / `::after` (its content style group,
    /// a single property, so asking costs one read).
    pub fn pseudo_content(&self, n: NodeId, pseudo: Pseudo) -> Result<&str, HostError> {
        if pseudo == Pseudo::None {
            return Err(HostError::new("pseudoContent", "not a pseudo-element"));
        }
        self.style(n, pseudo).content().map(String::as_str)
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

    /// The declarations of an element's inline `style`.
    pub fn inline_style(&self, n: NodeId) -> Result<&[InlineDeclaration], HostError> {
        let fetch = || {
            let mut out = Vec::new();
            self.host.borrow_mut().inline_style(n, &mut out)?;
            Ok(out.into_boxed_slice())
        };
        memo(&self.inline_styles[n.idx()], fetch).map(|b| &**b)
    }

    pub fn viewport(&self) -> Result<Viewport, HostError> {
        memo(&self.viewport, || self.host.borrow_mut().viewport()).copied()
    }

    /// The document's style sheets.
    pub fn style_sheets(&self) -> Result<&StyleSheets, HostError> {
        memo(&self.style_sheets, || self.host.borrow_mut().style_sheets())
    }

    /// Whether `n` may own an absolutely positioned `::before`/`::after` (Host::pseudo_owners):
    /// false proves it owns none, so its pseudo-elements need not be read.
    pub fn may_own_positioned_pseudo(&self, n: NodeId) -> Result<bool, HostError> {
        let owners = memo(&self.pseudo_owners, || {
            let v = self.host.borrow_mut().pseudo_owners()?;
            match v {
                Some(v) if v.len() != self.snap.len() => Err(HostError::new(
                    "pseudoOwners",
                    "one answer per row expected",
                )),
                v => Ok(v.map(Vec::into_boxed_slice)),
            }
        })?;
        Ok(owners.as_ref().is_none_or(|o| o[n.idx()]))
    }

    /// The elements a selector matches. Not memoised: rules ask for few, distinct selectors.
    pub fn select_all(
        &self,
        selector: &str,
        scope: Option<NodeId>,
    ) -> Result<Vec<NodeId>, HostError> {
        let mut out = Vec::new();
        self.host
            .borrow_mut()
            .select_all(selector, scope, &mut out)?;
        Ok(out)
    }

    /// Playback facts of a media element. Not memoised: one rule asks once per element.
    pub fn media(&self, n: NodeId) -> Result<MediaState, HostError> {
        self.host.borrow_mut().media(n)
    }

    /// Resolved `href` of an HTML `<a>`. Not memoised: facts::targets asks once per link.
    pub fn link_url(&self, n: NodeId) -> Result<String, HostError> {
        self.host.borrow_mut().link_url(n)
    }

    /// Hit test. Not memoised: callers ask for distinct points.
    pub fn elements_from_point(&self, x: f64, y: f64) -> Result<Vec<NodeId>, HostError> {
        let mut out = Vec::new();
        self.host.borrow_mut().elements_from_point(x, y, &mut out)?;
        Ok(out)
    }
}
