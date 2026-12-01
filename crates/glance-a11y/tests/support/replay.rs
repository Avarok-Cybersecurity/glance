//! A Host that answers from recorded maps. Missing answers are errors, never defaults, except
//! that `with_default_style` may name the style every unlisted element has (test pages only).

use std::collections::BTreeMap;

use glance_a11y::host::{
    Host, HostError, InlineDeclaration, MediaState, Pseudo, Rect, ScrollBox, StyleSheets, Viewport,
};
use glance_a11y::snapshot::NodeId;
use glance_a11y::style::{GroupStyle, STYLE_PROPERTIES, StyleGroup, StyleRow};
use serde::Deserialize;

pub use super::style::{rect, style};

/// The `host` object of a recorded snapshot (conformance/snapshots/*.json).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Recording {
    pub styles: BTreeMap<u32, Vec<String>>,
    pub border_box: BTreeMap<u32, [f64; 4]>,
    pub viewport: [f64; 4],
}

pub struct ReplayHost {
    pub styles: BTreeMap<u32, StyleRow>,
    pub default_style: Option<StyleRow>,
    /// The style of every `::before` / `::after`, when set.
    pub pseudo_style: Option<StyleRow>,
    pub boxes: BTreeMap<u32, Rect>,
    /// Client rects of elements and text rects of text nodes, by row; a row not listed has no
    /// recorded answer.
    pub rects: BTreeMap<u32, Vec<Rect>>,
    pub viewport: Viewport,
    pub media: BTreeMap<u32, MediaState>,
    pub calls: usize,
    /// Hand-set answers of the other methods; a node without an entry is an error.
    pub scrolls: BTreeMap<u32, ScrollBox>,
    pub inline: BTreeMap<u32, Vec<InlineDeclaration>>,
    /// Hit tests: the topmost-first stack at a point is every listed (node, rect) containing
    /// it, in list order; `None` makes every hit test an error.
    pub paint: Option<Vec<(u32, Rect)>>,
    /// How often a hit test was asked.
    pub hit_calls: usize,
    pub sheets: Option<StyleSheets>,
    /// Answer of `pseudo_owners`; `None` (the default) lets every element own one.
    pub pseudo_owners: Option<Vec<bool>>,
    pub selections: BTreeMap<String, Vec<u32>>,
    /// Resolved `href` per `<a>` row.
    pub link_urls: BTreeMap<u32, String>,
}

impl ReplayHost {
    pub fn new() -> Self {
        let viewport = Viewport {
            width: 1280.0,
            height: 900.0,
            scroll_x: 0.0,
            scroll_y: 0.0,
        };
        Self {
            styles: BTreeMap::new(),
            default_style: None,
            pseudo_style: None,
            boxes: BTreeMap::new(),
            rects: BTreeMap::new(),
            viewport,
            media: BTreeMap::new(),
            calls: 0,
            scrolls: BTreeMap::new(),
            inline: BTreeMap::new(),
            paint: None,
            hit_calls: 0,
            sheets: None,
            pseudo_owners: None,
            selections: BTreeMap::new(),
            link_urls: BTreeMap::new(),
        }
    }

    /// Every element without its own entry has this style and a 100x20 box at (8, 8).
    pub fn with_default_style(mut self) -> Self {
        self.default_style = Some(style(&[]));
        self
    }

    pub fn from_recording(r: &Recording) -> Self {
        let mut h = Self::new();
        for (n, values) in &r.styles {
            let v: Vec<&str> = values.iter().map(String::as_str).collect();
            h.styles.insert(*n, StyleRow::parse(&v).unwrap());
        }
        for (n, [x, y, w, hh]) in &r.border_box {
            h.boxes.insert(*n, rect(*x, *y, *w, *hh));
        }
        let [width, height, scroll_x, scroll_y] = r.viewport;
        h.viewport = Viewport {
            width,
            height,
            scroll_x,
            scroll_y,
        };
        h
    }
}

fn missing(method: &'static str, n: NodeId) -> HostError {
    HostError::new(method, format!("no recorded answer for node {}", n.0))
}

impl Host for ReplayHost {
    fn styles(
        &mut self,
        node: NodeId,
        pseudo: Pseudo,
        group: StyleGroup,
    ) -> Result<GroupStyle, HostError> {
        self.calls += 1;
        let row = if pseudo != Pseudo::None {
            self.pseudo_style.as_ref()
        } else {
            self.styles.get(&node.0).or(self.default_style.as_ref())
        };
        row.map(|r| r.group(group))
            .ok_or_else(|| missing("styles", node))
    }
    fn border_box(&mut self, node: NodeId) -> Result<Rect, HostError> {
        self.calls += 1;
        let fallback = self
            .default_style
            .as_ref()
            .map(|_| rect(8.0, 8.0, 100.0, 20.0));
        self.boxes
            .get(&node.0)
            .copied()
            .or(fallback)
            .ok_or_else(|| missing("borderBox", node))
    }
    fn client_rects(&mut self, node: NodeId, out: &mut Vec<Rect>) -> Result<(), HostError> {
        self.calls += 1;
        let r = self
            .rects
            .get(&node.0)
            .ok_or_else(|| missing("clientRects", node))?;
        out.extend_from_slice(r);
        Ok(())
    }
    fn text_rects(&mut self, text: NodeId, out: &mut Vec<Rect>) -> Result<(), HostError> {
        self.calls += 1;
        let r = self
            .rects
            .get(&text.0)
            .ok_or_else(|| missing("textRects", text))?;
        out.extend_from_slice(r);
        Ok(())
    }
    fn elements_from_point(
        &mut self,
        x: f64,
        y: f64,
        out: &mut Vec<NodeId>,
    ) -> Result<(), HostError> {
        self.calls += 1;
        self.hit_calls += 1;
        let paint = self
            .paint
            .as_ref()
            .ok_or_else(|| HostError::new("elementsFromPoint", "not recorded"))?;
        let inside = |r: &Rect| x >= r.x && x < r.right() && y >= r.y && y < r.bottom();
        out.extend(
            paint
                .iter()
                .filter(|(_, r)| inside(r))
                .map(|(n, _)| NodeId(*n)),
        );
        Ok(())
    }
    fn scroll(&mut self, node: NodeId) -> Result<ScrollBox, HostError> {
        self.calls += 1;
        self.scrolls
            .get(&node.0)
            .copied()
            .ok_or_else(|| missing("scroll", node))
    }
    fn inline_style(
        &mut self,
        node: NodeId,
        out: &mut Vec<InlineDeclaration>,
    ) -> Result<(), HostError> {
        self.calls += 1;
        let d = self
            .inline
            .get(&node.0)
            .ok_or_else(|| missing("inlineStyle", node))?;
        out.extend_from_slice(d);
        Ok(())
    }
    fn style_sheets(&mut self) -> Result<StyleSheets, HostError> {
        self.calls += 1;
        self.sheets
            .clone()
            .ok_or_else(|| HostError::new("styleSheets", "not recorded"))
    }
    fn pseudo_owners(&mut self) -> Result<Option<Vec<bool>>, HostError> {
        self.calls += 1;
        Ok(self.pseudo_owners.clone())
    }
    fn select_all(
        &mut self,
        selector: &str,
        _scope: Option<NodeId>,
        out: &mut Vec<NodeId>,
    ) -> Result<(), HostError> {
        self.calls += 1;
        let rows = self
            .selections
            .get(selector)
            .ok_or_else(|| HostError::new("selectAll", format!("no answer for {selector}")))?;
        out.extend(rows.iter().map(|r| NodeId(*r)));
        Ok(())
    }
    fn viewport(&mut self) -> Result<Viewport, HostError> {
        self.calls += 1;
        Ok(self.viewport)
    }
    fn media(&mut self, node: NodeId) -> Result<MediaState, HostError> {
        self.calls += 1;
        self.media
            .get(&node.0)
            .cloned()
            .ok_or_else(|| HostError::new("media", format!("no media state for row {}", node.0)))
    }
    fn link_url(&mut self, node: NodeId) -> Result<String, HostError> {
        self.calls += 1;
        self.link_urls
            .get(&node.0)
            .cloned()
            .ok_or_else(|| HostError::new("linkUrl", format!("no link url for row {}", node.0)))
    }
}

pub use super::recorded::{Recorded, load};
