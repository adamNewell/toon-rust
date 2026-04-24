//! Streaming event-based decode (TypeScript `decodeStreamSync` parity).

use serde_json::{Map, Number as SerdeNumber, Value as SerdeValue};

use crate::{
    decode::decode,
    types::{DecodeOptions, ToonError, ToonResult},
};

/// A single event emitted by a streaming decode.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum JsonStreamEvent {
    StartObject,
    EndObject,
    StartArray { length: usize },
    EndArray,
    Key { key: String, was_quoted: bool },
    Primitive(JsonStreamPrimitive),
}

/// A scalar leaf value produced by [`JsonStreamEvent::Primitive`].
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum JsonStreamPrimitive {
    Null,
    Bool(bool),
    Number(SerdeNumber),
    String(String),
}

/// Decode an iterable of TOON lines into an iterator of streaming events.
///
/// The iterator yields `Result<JsonStreamEvent, ToonError>`; a parse failure
/// surfaces as a single `Err` item at the start of the iterator, so callers
/// that only partially consume it may miss the error. Prefer
/// `.collect::<Result<Vec<_>, _>>()` or `for event in ... { let event = event?; ... }`.
///
/// The event stream is materialized eagerly from the fully-decoded value tree,
/// so memory use is proportional to document size. `Key::was_quoted` is always
/// `false` pending a scanner refactor; no async variant exists yet.
///
/// # Errors
///
/// The outer [`ToonResult`] is currently always `Ok`. Any decode error is
/// surfaced as a single `Err` item from the returned iterator.
pub fn decode_stream_sync<I>(
    lines: I,
    options: &DecodeOptions,
) -> ToonResult<std::vec::IntoIter<Result<JsonStreamEvent, ToonError>>>
where
    I: IntoIterator<Item = String>,
{
    let joined = join_lines(lines);
    let mut events: Vec<Result<JsonStreamEvent, ToonError>> = Vec::new();
    match decode::<SerdeValue>(&joined, options) {
        Ok(value) => emit_events(&value, &mut events),
        Err(e) => events.push(Err(e)),
    }
    Ok(events.into_iter())
}

/// Convenience: decode an iterable of TOON lines into a `serde_json::Value`
/// (or any `DeserializeOwned` type). Mirrors TypeScript `decodeFromLines`.
///
/// # Errors
///
/// Returns any error [`decode`] would return for the concatenated input
/// (parse errors, type mismatches, invalid structure).
pub fn decode_from_lines<T, I>(lines: I, options: &DecodeOptions) -> ToonResult<T>
where
    T: serde::de::DeserializeOwned,
    I: IntoIterator<Item = String>,
{
    decode(&join_lines(lines), options)
}

fn join_lines<I: IntoIterator<Item = String>>(lines: I) -> String {
    let mut out = String::new();
    for (i, line) in lines.into_iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        out.push_str(&line);
    }
    out
}

fn emit_events(value: &SerdeValue, out: &mut Vec<Result<JsonStreamEvent, ToonError>>) {
    match value {
        SerdeValue::Object(map) => emit_object(map, out),
        SerdeValue::Array(arr) => emit_array(arr, out),
        SerdeValue::Null => out.push(Ok(JsonStreamEvent::Primitive(JsonStreamPrimitive::Null))),
        SerdeValue::Bool(b) => out.push(Ok(JsonStreamEvent::Primitive(JsonStreamPrimitive::Bool(*b)))),
        SerdeValue::Number(n) => out.push(Ok(JsonStreamEvent::Primitive(JsonStreamPrimitive::Number(n.clone())))),
        SerdeValue::String(s) => out.push(Ok(JsonStreamEvent::Primitive(JsonStreamPrimitive::String(s.clone())))),
    }
}

fn emit_object(map: &Map<String, SerdeValue>, out: &mut Vec<Result<JsonStreamEvent, ToonError>>) {
    out.push(Ok(JsonStreamEvent::StartObject));
    for (key, value) in map {
        out.push(Ok(JsonStreamEvent::Key {
            key: key.clone(),
            was_quoted: false,
        }));
        emit_events(value, out);
    }
    out.push(Ok(JsonStreamEvent::EndObject));
}

fn emit_array(arr: &[SerdeValue], out: &mut Vec<Result<JsonStreamEvent, ToonError>>) {
    out.push(Ok(JsonStreamEvent::StartArray { length: arr.len() }));
    for v in arr {
        emit_events(v, out);
    }
    out.push(Ok(JsonStreamEvent::EndArray));
}
