//! The Host trait: the only way out of the core to the page (docs/design/08-core-contract.md 8.3).
//! Every method is lazy; `Page` memoises the answers so a fact is fetched at most once per node.
//! Implemented by glance-wasm with imported JS functions, and in tests by a replay host.

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use crate::snapshot::NodeId;
use crate::style::{GroupStyle, StyleGroup};

/// Which box `styles` reads: the element itself or one of its generated pseudo-elements.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Pseudo {
    None,
    Before,
    After,
}

impl Pseudo {
    /// Wire value used by the JS host (0, 1, 2).
    pub fn code(self) -> u8 {
        match self {
            Self::None => 0,
            Self::Before => 1,
            Self::After => 2,
        }
    }
}

/// A rectangle in CSS pixels, relative to the viewport (`getBoundingClientRect` coordinates).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub fn right(&self) -> f64 {
        self.x + self.width
    }
    pub fn bottom(&self) -> f64 {
        self.y + self.height
    }
}

/// Scroll-container geometry of an element (client and scroll sizes, current offsets).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScrollBox {
    pub client_width: f64,
    pub client_height: f64,
    pub scroll_width: f64,
    pub scroll_height: f64,
    pub scroll_left: f64,
    pub scroll_top: f64,
}

/// The top window's viewport size and scroll offsets.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Viewport {
    pub width: f64,
    pub height: f64,
    pub scroll_x: f64,
    pub scroll_y: f64,
}

/// One longhand declaration of an element's `style` attribute, as the CSSOM reports it
/// (`style[i]`, `getPropertyValue`, `getPropertyPriority`): invalid declarations are dropped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlineDeclaration {
    pub name: String,
    pub value: String,
    pub important: bool,
}

/// A style rule nested in grouping rules (`@media`, `@supports`, …) or an `@import`ed sheet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaStyleRule {
    /// The shadow host whose open shadow root holds the sheet; `None` for the document.
    pub scope: Option<NodeId>,
    /// The preludes around the rule, outermost first: `@media <mediaText>`, `@supports <cond>`,
    /// `@import <mediaText>` and the like.
    pub context: Vec<String>,
    pub selector: String,
    /// The rule's declarations as the CSSOM serialises them (`style.cssText`).
    pub style: String,
}

/// What reading the style sheets of the document and of every open shadow root (`@import`s
/// followed)
/// gave: how many could be read, how many could not (reading threw, or a `<link>` style sheet
/// has none because it failed to load), and the media style rules of the readable ones.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StyleSheets {
    pub readable: u32,
    pub unreadable: u32,
    pub media_rules: Vec<MediaStyleRule>,
}

/// A host call failed. `method` names the Host method; `message` is the page's own error text.
#[derive(Debug, Clone, PartialEq)]
pub struct HostError {
    pub method: &'static str,
    pub message: String,
}

impl HostError {
    pub fn new(method: &'static str, message: impl Into<String>) -> Self {
        Self {
            method,
            message: message.into(),
        }
    }
}

impl fmt::Display for HostError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "host {} failed: {}", self.method, self.message)
    }
}

/// Lazy page facts. Each method is answered from the live page (wasm) or a recording (tests).
/// Rule agents extend this trait with one method per new fact, documented here.
pub trait Host {
    /// One group of the computed style of `node` (an element) or its pseudo-element: the
    /// group's properties in schema/styles.json.
    fn styles(
        &mut self,
        node: NodeId,
        pseudo: Pseudo,
        group: StyleGroup,
    ) -> Result<GroupStyle, HostError>;
    /// `getBoundingClientRect()` of an element.
    fn border_box(&mut self, node: NodeId) -> Result<Rect, HostError>;
    /// `getClientRects()` of an element (one rect per fragment), appended to `out`.
    fn client_rects(&mut self, node: NodeId, out: &mut Vec<Rect>) -> Result<(), HostError>;
    /// Client rects of a text node's runs, appended to `out`.
    fn text_rects(&mut self, text: NodeId, out: &mut Vec<Rect>) -> Result<(), HostError>;
    /// `document.elementsFromPoint(x, y)`, topmost first, limited to snapshot elements.
    fn elements_from_point(
        &mut self,
        x: f64,
        y: f64,
        out: &mut Vec<NodeId>,
    ) -> Result<(), HostError>;
    /// Scroll geometry of an element.
    fn scroll(&mut self, node: NodeId) -> Result<ScrollBox, HostError>;
    /// The viewport of the top window.
    fn viewport(&mut self) -> Result<Viewport, HostError>;
    /// The declarations of an element's inline `style`, appended to `out` in CSSOM order.
    fn inline_style(
        &mut self,
        node: NodeId,
        out: &mut Vec<InlineDeclaration>,
    ) -> Result<(), HostError>;
    /// The page's style sheets, read once per run.
    fn style_sheets(&mut self) -> Result<StyleSheets, HostError>;
    /// `querySelectorAll(selector)` in the document (`scope` `None`) or in the open shadow root
    /// of `scope`, limited to snapshot elements, in document order.
    fn select_all(
        &mut self,
        selector: &str,
        scope: Option<NodeId>,
        out: &mut Vec<NodeId>,
    ) -> Result<(), HostError>;
    /// Computed `content` of an element's `::before` or `::after` (never `Pseudo::None`): a
    /// cheap test of whether the pseudo-element exists before its whole style row is read.
    /// Added for color-contrast, which asks it of every element under each text.
    fn pseudo_content(&mut self, node: NodeId, pseudo: Pseudo) -> Result<String, HostError>;
    /// Playback state of an `<audio>` or `<video>` element (after metadata preloading).
    fn media(&mut self, node: NodeId) -> Result<MediaState, HostError>;
    /// The DOM `href` of an HTML `<a>` element: its `href` attribute resolved against the
    /// document's base URL. Added for target-size (links to one destination).
    fn link_url(&mut self, node: NodeId) -> Result<String, HostError>;
}

/// A media element's playback facts: `duration` (seconds; NaN when unknown, infinite for a
/// stream), `paused`, and `current_src` (the chosen source URL, fragment included).
#[derive(Debug, Clone, PartialEq)]
pub struct MediaState {
    pub duration: f64,
    pub paused: bool,
    pub current_src: String,
}
