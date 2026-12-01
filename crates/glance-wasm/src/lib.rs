//! wasm-bindgen bindings of glance-a11y: `run` decodes the collector's snapshot buffer, runs the
//! core, and answers Host calls through methods of the JS host object (js/src/host/).
//! This crate uses std (allocator and panic handling on wasm32); the core stays no_std.
#![forbid(unsafe_code)]

mod api;
mod commons;
mod convert;
mod standards;

use glance_a11y::RunOptions;
use glance_a11y::host::{
    Host, HostError, InlineDeclaration, MediaState, Pseudo, Rect, ScrollBox, StyleSheets, Viewport,
};
use glance_a11y::snapshot::{NodeId, Snapshot};
use glance_a11y::style::{GroupStyle, StyleGroup};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    /// The JS host: an object whose methods read the live page (js/src/host/host.ts).
    pub type JsHost;
    #[wasm_bindgen(method, catch)]
    fn styles(this: &JsHost, node: u32, pseudo: u8, group: u8) -> Result<String, JsValue>;
    #[wasm_bindgen(method, catch, js_name = borderBox)]
    fn border_box(this: &JsHost, node: u32) -> Result<Vec<f64>, JsValue>;
    #[wasm_bindgen(method, catch, js_name = clientRects)]
    fn client_rects(this: &JsHost, node: u32) -> Result<Vec<f64>, JsValue>;
    #[wasm_bindgen(method, catch, js_name = textRects)]
    fn text_rects(this: &JsHost, node: u32) -> Result<Vec<f64>, JsValue>;
    #[wasm_bindgen(method, catch, js_name = elementsFromPoint)]
    fn elements_from_point(this: &JsHost, x: f64, y: f64) -> Result<Vec<u32>, JsValue>;
    #[wasm_bindgen(method, catch)]
    fn scroll(this: &JsHost, node: u32) -> Result<Vec<f64>, JsValue>;
    #[wasm_bindgen(method, catch)]
    fn media(this: &JsHost, node: u32) -> Result<String, JsValue>;
    #[wasm_bindgen(method, catch, js_name = linkUrl)]
    fn link_url(this: &JsHost, node: u32) -> Result<String, JsValue>;
    #[wasm_bindgen(method, catch)]
    fn viewport(this: &JsHost) -> Result<Vec<f64>, JsValue>;
    #[wasm_bindgen(method, catch, js_name = inlineStyle)]
    fn inline_style(this: &JsHost, node: u32) -> Result<String, JsValue>;
    #[wasm_bindgen(method, catch, js_name = styleSheets)]
    fn style_sheets(this: &JsHost) -> Result<String, JsValue>;
    #[wasm_bindgen(method, catch, js_name = selectAll)]
    fn select_all(this: &JsHost, selector: &str, scope: i32) -> Result<Vec<u32>, JsValue>;
    #[wasm_bindgen(method, catch, js_name = pseudoContent)]
    fn pseudo_content(this: &JsHost, node: u32, pseudo: u8) -> Result<String, JsValue>;
}

fn js_err(method: &'static str) -> impl Fn(JsValue) -> HostError {
    move |e| HostError::new(method, e.as_string().unwrap_or_else(|| format!("{e:?}")))
}

pub(crate) struct WasmHost<'a>(pub(crate) &'a JsHost);

impl Host for WasmHost<'_> {
    fn styles(
        &mut self,
        node: NodeId,
        pseudo: Pseudo,
        group: StyleGroup,
    ) -> Result<GroupStyle, HostError> {
        let joined = self
            .0
            .styles(node.0, pseudo.code(), group.code())
            .map_err(js_err("styles"))?;
        convert::style_group(group, &joined)
    }
    fn border_box(&mut self, node: NodeId) -> Result<Rect, HostError> {
        let v = self.0.border_box(node.0).map_err(js_err("borderBox"))?;
        convert::one_rect("borderBox", &v)
    }
    fn client_rects(&mut self, node: NodeId, out: &mut Vec<Rect>) -> Result<(), HostError> {
        let v = self.0.client_rects(node.0).map_err(js_err("clientRects"))?;
        convert::rects("clientRects", &v, out)
    }
    fn text_rects(&mut self, text: NodeId, out: &mut Vec<Rect>) -> Result<(), HostError> {
        let v = self.0.text_rects(text.0).map_err(js_err("textRects"))?;
        convert::rects("textRects", &v, out)
    }
    fn elements_from_point(
        &mut self,
        x: f64,
        y: f64,
        out: &mut Vec<NodeId>,
    ) -> Result<(), HostError> {
        let v = self
            .0
            .elements_from_point(x, y)
            .map_err(js_err("elementsFromPoint"))?;
        out.extend(v.into_iter().map(NodeId));
        Ok(())
    }
    fn scroll(&mut self, node: NodeId) -> Result<ScrollBox, HostError> {
        let v = self.0.scroll(node.0).map_err(js_err("scroll"))?;
        convert::scroll_box(&v)
    }
    fn pseudo_content(&mut self, node: NodeId, pseudo: Pseudo) -> Result<String, HostError> {
        self.0
            .pseudo_content(node.0, pseudo.code())
            .map_err(js_err("pseudoContent"))
    }
    fn viewport(&mut self) -> Result<Viewport, HostError> {
        let v = self.0.viewport().map_err(js_err("viewport"))?;
        convert::viewport(&v)
    }
    fn inline_style(
        &mut self,
        node: NodeId,
        out: &mut Vec<InlineDeclaration>,
    ) -> Result<(), HostError> {
        let joined = self.0.inline_style(node.0).map_err(js_err("inlineStyle"))?;
        convert::inline_style(&joined, out)
    }
    fn style_sheets(&mut self) -> Result<StyleSheets, HostError> {
        let json = self.0.style_sheets().map_err(js_err("styleSheets"))?;
        convert::style_sheets(&json)
    }
    fn select_all(
        &mut self,
        selector: &str,
        scope: Option<NodeId>,
        out: &mut Vec<NodeId>,
    ) -> Result<(), HostError> {
        let scope = scope
            .map_or(Ok(-1), |n| i32::try_from(n.0))
            .map_err(|_| HostError::new("selectAll", "scope row out of range"))?;
        let v = self
            .0
            .select_all(selector, scope)
            .map_err(js_err("selectAll"))?;
        out.extend(v.into_iter().map(NodeId));
        Ok(())
    }
    fn media(&mut self, node: NodeId) -> Result<MediaState, HostError> {
        let v = self.0.media(node.0).map_err(js_err("media"))?;
        convert::media_state(&v)
    }
    fn link_url(&mut self, node: NodeId) -> Result<String, HostError> {
        self.0.link_url(node.0).map_err(js_err("linkUrl"))
    }
}

/// Runs the core. `snapshot` is the collector's buffer (schema/snapshot.json), `options` the
/// core run options as JSON (glance_a11y::RunOptions). Returns the raw results JSON.
#[wasm_bindgen]
pub fn run(snapshot: &[u8], options: &str, host: &JsHost) -> Result<String, JsError> {
    let snap = Snapshot::from_bytes(snapshot).map_err(|e| JsError::new(&e.to_string()))?;
    let options = RunOptions::from_json(options).map_err(|e| JsError::new(&e.message))?;
    let mut host = WasmHost(host);
    let out = glance_a11y::run(&snap, &mut host, &options).map_err(|e| JsError::new(&e.message))?;
    out.to_json().map_err(|e| JsError::new(&e.message))
}
