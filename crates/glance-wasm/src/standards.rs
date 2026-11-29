//! `axe.utils.getStandards()` (docs/spec/api-utils.md): glance's own ARIA and colour tables
//! (glance_a11y::aria, glance_a11y::css) as JSON, in glance's own shape.

use glance_a11y::aria::{ATTRS, AttrValueType, RoleKind, all_roles, prohibited_attrs};
use glance_a11y::css::NAMED_COLORS;
use serde_json::{Map, Value, json};
use wasm_bindgen::prelude::*;

fn attr_type(t: AttrValueType) -> Value {
    match t {
        AttrValueType::Boolean => json!({ "type": "boolean" }),
        AttrValueType::Token(v) => json!({ "type": "nmtoken", "values": v }),
        AttrValueType::Tokens(v) => json!({ "type": "mntokens", "values": v }),
        AttrValueType::IdRef => json!({ "type": "idref" }),
        AttrValueType::IdRefs => json!({ "type": "idrefs" }),
        AttrValueType::String => json!({ "type": "string" }),
        AttrValueType::Decimal => json!({ "type": "decimal" }),
        AttrValueType::Int { min } => json!({ "type": "int", "minValue": min }),
    }
}

fn aria_attrs() -> Value {
    let mut out = Map::new();
    for a in ATTRS {
        let mut v = attr_type(a.value_type);
        if let Value::Object(m) = &mut v {
            m.insert("global".into(), a.global.into());
            m.insert("allowEmpty".into(), a.allow_empty.into());
            m.insert("deprecated".into(), a.deprecated.into());
        }
        out.insert(a.name.into(), v);
    }
    Value::Object(out)
}

fn aria_roles() -> Value {
    let mut out = Map::new();
    for r in all_roles() {
        out.insert(
            r.name.into(),
            json!({
                "type": r.role_type.as_str(),
                "abstract": r.kind == RoleKind::Abstract,
                "allowedAttrs": r.supported_attrs,
                "prohibitedAttrs": prohibited_attrs(r.name),
                "nameFromContent": r.name_from_content(),
                "childrenPresentational": r.presentational_children(),
                "deprecated": r.deprecated(),
            }),
        );
    }
    Value::Object(out)
}

fn css_colors() -> Value {
    let mut out = Map::new();
    for (name, rgb) in NAMED_COLORS {
        let [_, r, g, b] = rgb.to_be_bytes();
        out.insert((*name).into(), json!([r, g, b, 1]));
    }
    Value::Object(out)
}

/// The standards tables as JSON: `ariaAttrs`, `ariaRoles`, `htmlElms` (empty: glance keeps
/// element rules as code, not as a table) and `cssColors` (`[r, g, b, 1]`).
#[wasm_bindgen]
pub fn standards() -> String {
    json!({
        "ariaAttrs": aria_attrs(),
        "ariaRoles": aria_roles(),
        "htmlElms": {},
        "cssColors": css_colors(),
    })
    .to_string()
}
