//! A Host that answers from recorded maps. Missing answers are errors, never defaults, except
//! that `with_default_style` may name the style every unlisted element has (test pages only).

use std::collections::BTreeMap;

use glance_a11y::host::{
    Host, HostError, InlineDeclaration, Pseudo, Rect, ScrollBox, StyleSheets, Viewport,
};
use glance_a11y::snapshot::NodeId;
use glance_a11y::style::{STYLE_PROPERTIES, StyleRow};
use serde::Deserialize;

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
    pub boxes: BTreeMap<u32, Rect>,
    pub viewport: Viewport,
    pub calls: usize,
    /// Hand-set answers of the other methods; a node without an entry is an error.
    pub client_rects: BTreeMap<u32, Vec<Rect>>,
    pub text_rects: BTreeMap<u32, Vec<Rect>>,
    pub scrolls: BTreeMap<u32, ScrollBox>,
    pub inline: BTreeMap<u32, Vec<InlineDeclaration>>,
    /// Hit tests: the topmost-first stack at a point is every listed (node, rect) containing
    /// it, in list order; `None` makes every hit test an error.
    pub paint: Option<Vec<(u32, Rect)>>,
    pub sheets: Option<StyleSheets>,
    pub selections: BTreeMap<String, Vec<u32>>,
}

pub fn style(pairs: &[(&str, &str)]) -> StyleRow {
    let base = [
        ("display", "block"),
        ("visibility", "visible"),
        ("opacity", "1"),
        ("content-visibility", "visible"),
        ("position", "static"),
        ("overflow-x", "visible"),
        ("overflow-y", "visible"),
        ("clip", "auto"),
        ("clip-path", "none"),
        ("color", "rgb(0, 0, 0)"),
        ("background-color", "rgba(0, 0, 0, 0)"),
        ("background-image", "none"),
        ("font-size", "16px"),
        ("font-weight", "400"),
        ("letter-spacing", "normal"),
        ("word-spacing", "0px"),
        ("line-height", "normal"),
    ];
    let values: Vec<&str> = STYLE_PROPERTIES
        .iter()
        .map(|p| {
            pairs
                .iter()
                .chain(base.iter())
                .find(|(k, _)| k == p)
                .map(|(_, v)| *v)
                .unwrap()
        })
        .collect();
    StyleRow::parse(&values).unwrap()
}

pub fn rect(x: f64, y: f64, width: f64, height: f64) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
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
            boxes: BTreeMap::new(),
            viewport,
            calls: 0,
            client_rects: BTreeMap::new(),
            text_rects: BTreeMap::new(),
            scrolls: BTreeMap::new(),
            inline: BTreeMap::new(),
            paint: None,
            sheets: None,
            selections: BTreeMap::new(),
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
    fn styles(&mut self, node: NodeId, pseudo: Pseudo) -> Result<StyleRow, HostError> {
        self.calls += 1;
        if pseudo != Pseudo::None {
            return Err(missing("styles", node));
        }
        self.styles
            .get(&node.0)
            .or(self.default_style.as_ref())
            .cloned()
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
            .client_rects
            .get(&node.0)
            .ok_or_else(|| missing("clientRects", node))?;
        out.extend_from_slice(r);
        Ok(())
    }
    fn text_rects(&mut self, text: NodeId, out: &mut Vec<Rect>) -> Result<(), HostError> {
        self.calls += 1;
        let r = self
            .text_rects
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
}

pub use super::recorded::{Recorded, load};
