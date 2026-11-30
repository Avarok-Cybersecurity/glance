//! A Host that answers from recorded maps. Missing answers are errors, never defaults, except
//! that `with_default_style` may name the style every unlisted element has (test pages only).

use std::collections::BTreeMap;

use glance_a11y::host::{Host, HostError, MediaState, Pseudo, Rect, ScrollBox, Viewport};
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
    /// The style of every `::before` / `::after`, when set.
    pub pseudo_style: Option<StyleRow>,
    pub boxes: BTreeMap<u32, Rect>,
    /// Per-node answers for `client_rects` (elements) and `text_rects` (text nodes).
    pub rects: BTreeMap<u32, Vec<Rect>>,
    /// The answer to every `elements_from_point`, and how often it was asked.
    pub hits: Option<Vec<NodeId>>,
    pub hit_calls: usize,
    /// Per-element `scroll` answers.
    pub scrolls: BTreeMap<u32, ScrollBox>,
    pub viewport: Viewport,
    pub media: BTreeMap<u32, MediaState>,
    pub calls: usize,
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
        ("font-style", "normal"),
        ("text-shadow", "none"),
        ("-webkit-text-stroke-width", "0px"),
        ("-webkit-text-stroke-color", "rgb(0, 0, 0)"),
        ("z-index", "auto"),
        ("float", "none"),
        ("pointer-events", "auto"),
        ("content", "normal"),
        ("width", "100px"),
        ("height", "20px"),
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
            pseudo_style: None,
            boxes: BTreeMap::new(),
            rects: BTreeMap::new(),
            hits: None,
            hit_calls: 0,
            scrolls: BTreeMap::new(),
            viewport,
            media: BTreeMap::new(),
            calls: 0,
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
            return self
                .pseudo_style
                .clone()
                .ok_or_else(|| missing("styles", node));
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
        let r = self
            .rects
            .get(&node.0)
            .ok_or_else(|| missing("clientRects", node))?;
        out.extend_from_slice(r);
        Ok(())
    }
    fn text_rects(&mut self, text: NodeId, out: &mut Vec<Rect>) -> Result<(), HostError> {
        let r = self
            .rects
            .get(&text.0)
            .ok_or_else(|| missing("textRects", text))?;
        out.extend_from_slice(r);
        Ok(())
    }
    fn elements_from_point(
        &mut self,
        _: f64,
        _: f64,
        out: &mut Vec<NodeId>,
    ) -> Result<(), HostError> {
        self.hit_calls += 1;
        let hits = self.hits.as_ref();
        out.extend_from_slice(
            hits.ok_or_else(|| HostError::new("elementsFromPoint", "not recorded"))?,
        );
        Ok(())
    }
    fn scroll(&mut self, node: NodeId) -> Result<ScrollBox, HostError> {
        self.scrolls
            .get(&node.0)
            .copied()
            .ok_or_else(|| missing("scroll", node))
    }
    fn pseudo_content(&mut self, node: NodeId, _: Pseudo) -> Result<String, HostError> {
        self.calls += 1;
        let row = self.pseudo_style.as_ref();
        row.map(|r| r.content.clone())
            .ok_or_else(|| missing("pseudoContent", node))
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
}

/// A snapshot recorded by scripts/record-snapshot.mjs: the collector's tables, its string
/// table and the eager host answers.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recorded {
    pub strings: Vec<String>,
    pub tables: glance_a11y::generated::snapshot_columns::Tables,
    pub host: Recording,
}

/// Decodes a recording into its snapshot and a host that replays it.
pub fn load(json: &str) -> (glance_a11y::snapshot::Snapshot, ReplayHost) {
    let rec: Recorded = serde_json::from_str(json).unwrap();
    let strings = glance_a11y::snapshot::StringTable::from_strings(&rec.strings).unwrap();
    let snap = glance_a11y::snapshot::Snapshot::from_parts(rec.tables, strings).unwrap();
    (snap, ReplayHost::from_recording(&rec.host))
}
