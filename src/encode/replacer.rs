//! `EncodeReplacer` callback support — TypeScript parity for the `replacer` option.

use std::sync::Arc;

use indexmap::IndexMap;
use serde_json::Value as SerdeValue;

use crate::{
    types::JsonValue,
    utils::normalize,
};

/// A segment of the path from the root value to the current location.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum PathSegment {
    Key(String),
    Index(usize),
}

/// Return value of an [`EncodeReplacer`] call.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum ReplacerOutput {
    /// Keep the current value unchanged.
    Keep,
    /// Omit this property or array element entirely.
    /// For the root value, `Omit` is treated as [`ReplacerOutput::Keep`].
    Omit,
    /// Replace the current value with a new one (will be normalized and recursed into).
    Replace(SerdeValue),
}

/// Callable replacer signature. See [`crate::EncodeOptions::with_replacer`].
pub type EncodeReplacer =
    dyn Fn(&str, &JsonValue, &[PathSegment]) -> ReplacerOutput + Send + Sync;

/// Apply a replacer to a value, producing a new value with transformations applied.
///
/// Mirrors the behavior of `applyReplacer` in the upstream TypeScript implementation.
pub(crate) fn apply_replacer(root: JsonValue, replacer: &Arc<EncodeReplacer>) -> JsonValue {
    let replaced_root = match replacer("", &root, &[]) {
        ReplacerOutput::Keep | ReplacerOutput::Omit => root,
        ReplacerOutput::Replace(v) => normalize(JsonValue::from(v)),
    };
    transform_children(replaced_root, replacer, &mut Vec::new())
}

fn transform_children(
    value: JsonValue,
    replacer: &Arc<EncodeReplacer>,
    path: &mut Vec<PathSegment>,
) -> JsonValue {
    match value {
        JsonValue::Object(obj) => JsonValue::Object(transform_object(obj, replacer, path)),
        JsonValue::Array(arr) => JsonValue::Array(transform_array(arr, replacer, path)),
        primitive => primitive,
    }
}

fn transform_object(
    obj: IndexMap<String, JsonValue>,
    replacer: &Arc<EncodeReplacer>,
    path: &mut Vec<PathSegment>,
) -> IndexMap<String, JsonValue> {
    let mut out = IndexMap::with_capacity(obj.len());
    for (key, value) in obj {
        path.push(PathSegment::Key(key.clone()));
        if let Some(transformed) = apply_decision(&key, value, replacer, path) {
            out.insert(key, transformed);
        }
        path.pop();
    }
    out
}

fn transform_array(
    arr: Vec<JsonValue>,
    replacer: &Arc<EncodeReplacer>,
    path: &mut Vec<PathSegment>,
) -> Vec<JsonValue> {
    let mut out = Vec::with_capacity(arr.len());
    for (i, value) in arr.into_iter().enumerate() {
        path.push(PathSegment::Index(i));
        let key_str = i.to_string();
        if let Some(transformed) = apply_decision(&key_str, value, replacer, path) {
            out.push(transformed);
        }
        path.pop();
    }
    out
}

fn apply_decision(
    key: &str,
    value: JsonValue,
    replacer: &Arc<EncodeReplacer>,
    path: &mut Vec<PathSegment>,
) -> Option<JsonValue> {
    match replacer(key, &value, path) {
        ReplacerOutput::Omit => None,
        ReplacerOutput::Keep => Some(transform_children(value, replacer, path)),
        ReplacerOutput::Replace(new_value) => {
            let normalized = normalize(JsonValue::from(new_value));
            Some(transform_children(normalized, replacer, path))
        }
    }
}
