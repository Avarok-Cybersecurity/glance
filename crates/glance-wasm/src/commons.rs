//! `axe.commons` members that need the core's facts (docs/spec/api-utils.md). Each answers for
//! one snapshot row. They wait on the facts module (glance_a11y::facts) and fail fast with a
//! clear message until it lands; the JS wrappers are in js/src/commons/.

use wasm_bindgen::prelude::*;

use crate::JsHost;

fn not_yet(member: &str) -> JsError {
    JsError::new(&format!(
        "glance: axe.commons.{member} is not available yet"
    ))
}

#[wasm_bindgen(js_name = commonsImplicitRole)]
pub fn commons_implicit_role(
    _snapshot: &[u8],
    _host: &JsHost,
    _row: u32,
) -> Result<Option<String>, JsError> {
    Err(not_yet("aria.implicitRole"))
}

#[wasm_bindgen(js_name = commonsAriaLabel)]
pub fn commons_aria_label(
    _snapshot: &[u8],
    _host: &JsHost,
    _row: u32,
) -> Result<Option<String>, JsError> {
    Err(not_yet("aria.label"))
}

#[wasm_bindgen(js_name = commonsRoleType)]
pub fn commons_role_type(
    _snapshot: &[u8],
    _host: &JsHost,
    _row: u32,
) -> Result<Option<String>, JsError> {
    Err(not_yet("aria.getRoleType"))
}

#[wasm_bindgen(js_name = commonsIsFocusable)]
pub fn commons_is_focusable(_snapshot: &[u8], _host: &JsHost, _row: u32) -> Result<bool, JsError> {
    Err(not_yet("dom.isFocusable"))
}

#[wasm_bindgen(js_name = commonsIsNativelyFocusable)]
pub fn commons_is_natively_focusable(
    _snapshot: &[u8],
    _host: &JsHost,
    _row: u32,
) -> Result<bool, JsError> {
    Err(not_yet("dom.isNativelyFocusable"))
}

#[wasm_bindgen(js_name = commonsIsVisible)]
pub fn commons_is_visible(
    _snapshot: &[u8],
    _host: &JsHost,
    _row: u32,
    _screen_reader: bool,
) -> Result<bool, JsError> {
    Err(not_yet("dom.isVisible"))
}

#[wasm_bindgen(js_name = commonsAccessibleText)]
pub fn commons_accessible_text(
    _snapshot: &[u8],
    _host: &JsHost,
    _row: u32,
    _options: &str,
) -> Result<String, JsError> {
    Err(not_yet("text.accessibleText"))
}

/// `aria.getRoleType` for a role name: a pure lookup in the role tables, no tree needed.
#[wasm_bindgen(js_name = roleTypeOf)]
pub fn role_type_of(role: &str) -> Option<String> {
    glance_a11y::aria::role_type(role.trim()).map(|t| String::from(t.as_str()))
}
