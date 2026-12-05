//! Generated structural contract plus explicit semantic validation boundaries.
use crate::{Document, Style};
use serde::Serialize;
use serde_json::{Value, json};
use std::sync::OnceLock;

/// Cached JSON Schema derived at build time from the actual component declarations.
/// Cross-field, global-ID and host checks remain the responsibility of Document APIs.
/// ```
/// let contract = luma_native::component_contract();
/// assert_eq!(contract["properties"]["version"]["const"], 1);
/// assert!(contract["x-component-kinds"].as_array().unwrap().len() >= 25);
/// ```
pub fn component_contract() -> &'static Value {
    static CONTRACT: OnceLock<Value> = OnceLock::new();
    CONTRACT.get_or_init(|| {
        let mut contract: Value = serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/component-contract.json"))).expect("generated contract");
        let defaults = serde_json::to_value(Style::default()).expect("style serialization");
        for (key, value) in defaults.as_object().expect("style object") {
            contract["$defs"]["Style"]["properties"][key]["default"] = value.clone();
        }
        for variant in contract["$defs"]["Node"]["oneOf"].as_array_mut().expect("node variants") {
            variant["properties"]["style"]["default"] = defaults.clone();
        }
        contract["x-semantic-rules"] = json!([
            "IDs are globally unique and non-whitespace; binding/action/resource names are non-whitespace where required",
            "Dimension min <= max; fixed sizes fit bounds; fill_portion is positive",
            "Slider min < max, step > 0; endpoints and bound values align to step",
            "Tabs have nonempty children and matching nonempty labels; selection is a direct child ID",
            "Tooltip has exactly one child; select/radio options are nonempty and unique",
            "Menu labels/actions have matching nonempty lengths and unique labels",
            "Modal focus targets enabled input/text_area inside, restore_focus outside; no nested modal",
            "Document::parse is final structural/semantic authority; validate_actions and validate_bindings require host state",
            "Assets and DataView are host APIs, not arbitrary file/network capabilities"
        ]);
        contract
    })
}

/// Structured diagnostic. Pointer is canonical JSON location, not a source byte offset.
/// A semantic error not yet field-localized uses the document root pointer (empty string).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ParseDiagnostic {
    pub pointer: String,
    pub node_id: Option<String>,
    pub message: String,
    pub phase: &'static str,
}

impl std::fmt::Display for ParseDiagnostic {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "{} at {}: {}",
            self.phase,
            if self.pointer.is_empty() {
                "/"
            } else {
                &self.pointer
            },
            self.message
        )
    }
}
impl std::error::Error for ParseDiagnostic {}

impl Document {
    /// Parse with field-level structural diagnostics while preserving `parse` behavior.
    /// This developer API performs an extra structural walk; use `parse` on hot paths.
    /// ```
    /// let error = luma_native::Document::parse_detailed(r#"{
    /// "version":1,"title":"UI","root":{"id":"a","type":"input","binding":"name","disabled":"yes"}}
    /// "#).unwrap_err();
    /// assert_eq!(error.pointer, "/root/disabled");
    /// assert_eq!(error.node_id.as_deref(), Some("a"));
    /// ```
    pub fn parse_detailed(source: &str) -> Result<Self, ParseDiagnostic> {
        let value: Value = serde_json::from_str(source).map_err(|error| ParseDiagnostic {
            pointer: String::new(),
            node_id: None,
            message: error.to_string(),
            phase: "syntax",
        })?;
        check(component_contract(), &value, "", None)?;
        Self::parse(source).map_err(|message| ParseDiagnostic {
            pointer: String::new(),
            node_id: None,
            message,
            phase: "semantic",
        })
    }
}
fn pointer(parent: &str, key: &str) -> String {
    format!("{parent}/{}", key.replace('~', "~0").replace('/', "~1"))
}
fn check(
    schema: &Value,
    value: &Value,
    path: &str,
    parent_id: Option<&str>,
) -> Result<(), ParseDiagnostic> {
    let id = value.get("id").and_then(Value::as_str).or(parent_id);
    let fail = |message: String, path: String| ParseDiagnostic {
        pointer: path,
        node_id: id.map(str::to_owned),
        message,
        phase: "structure",
    };
    if let Some(reference) = schema.get("$ref").and_then(Value::as_str) {
        return check(
            component_contract()
                .pointer(reference.trim_start_matches('#'))
                .expect("generated reference"),
            value,
            path,
            id,
        );
    }
    if let Some(variants) = schema
        .get("oneOf")
        .or_else(|| schema.get("anyOf"))
        .and_then(Value::as_array)
    {
        if let Some(tag) = value.get("type") {
            if let Some(variant) = variants
                .iter()
                .find(|v| v.pointer("/properties/type/const") == Some(tag))
            {
                return check(variant, value, path, id);
            }
            return Err(fail("unknown component type".into(), pointer(path, "type")));
        }
        if variants
            .iter()
            .any(|variant| check(variant, value, path, id).is_ok())
        {
            return Ok(());
        }
        return Err(fail(
            "value does not match supported variants".into(),
            path.into(),
        ));
    }
    if let Some(expected) = schema.get("const")
        && value != expected
    {
        return Err(fail(format!("expected {expected}"), path.into()));
    }
    if let Some(ty) = schema.get("type").and_then(Value::as_str) {
        let valid = match ty {
            "object" => value.is_object(),
            "array" => value.is_array(),
            "string" => value.is_string(),
            "boolean" => value.is_boolean(),
            "null" => value.is_null(),
            "integer" => value.is_i64() || value.is_u64(),
            _ => unreachable!("generated type"),
        };
        if !valid {
            return Err(fail(format!("expected {ty}"), path.into()));
        }
    }
    if let Some(number) = value.as_f64()
        && (schema
            .get("minimum")
            .and_then(Value::as_f64)
            .is_some_and(|min| number < min)
            || schema
                .get("maximum")
                .and_then(Value::as_f64)
                .is_some_and(|max| number > max))
    {
        return Err(fail("integer outside supported range".into(), path.into()));
    }
    if let Some(object) = value.as_object() {
        if let Some(required) = schema.get("required").and_then(Value::as_array) {
            for key in required.iter().filter_map(Value::as_str) {
                if !object.contains_key(key) {
                    return Err(fail("missing required field".into(), pointer(path, key)));
                }
            }
        }
        if let Some(properties) = schema.get("properties").and_then(Value::as_object) {
            for (key, value) in object {
                if let Some(property) = properties.get(key) {
                    check(property, value, &pointer(path, key), id)?;
                } else if schema.get("additionalProperties") == Some(&Value::Bool(false)) {
                    return Err(fail("unknown field".into(), pointer(path, key)));
                }
            }
        }
    }
    if let Some(items) = schema.get("items")
        && let Some(values) = value.as_array()
    {
        for (index, value) in values.iter().enumerate() {
            check(items, value, &pointer(path, &index.to_string()), id)?;
        }
    }
    Ok(())
}
