//! Streaming event-based decode (TypeScript `decodeStreamSync` parity).
//!
//! The current implementation walks the fully-decoded value tree after parsing
//! completes. This matches the observable API and semantics of the TS streaming
//! decoder; a follow-up refactor may replace this with a true event-driven
//! parser for memory-bounded streaming.

use serde_json::{Map, Number as SerdeNumber, Value as SerdeValue};

use crate::{
    decode::decode,
    types::{DecodeOptions, ToonError, ToonResult},
};

/// A single event emitted by a streaming decode.
#[derive(Debug, Clone, PartialEq)]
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
pub enum JsonStreamPrimitive {
    Null,
    Bool(bool),
    Number(SerdeNumber),
    String(String),
}

impl From<SerdeValue> for JsonStreamPrimitive {
    fn from(v: SerdeValue) -> Self {
        match v {
            SerdeValue::Null => JsonStreamPrimitive::Null,
            SerdeValue::Bool(b) => JsonStreamPrimitive::Bool(b),
            SerdeValue::Number(n) => JsonStreamPrimitive::Number(n),
            SerdeValue::String(s) => JsonStreamPrimitive::String(s),
            other => panic!("JsonStreamPrimitive::from called on non-primitive: {other:?}"),
        }
    }
}

/// Decode an iterable of TOON lines into an iterator of streaming events.
///
/// The iterator yields `Result<JsonStreamEvent, ToonError>` so parse errors
/// surface at iteration time. The outer `ToonResult` is always `Ok`; any
/// parse failure is deferred as the first `Err` item in the iterator.
///
/// # Known limitations
///
/// See the "Known gaps vs TypeScript" section in `CHANGELOG.md` for the full
/// list. Headlines relevant here:
///
/// - The event stream is materialized eagerly via a walker over the whole
///   decoded value tree, so memory use is proportional to document size.
/// - A parse failure becomes a single `Err` item at the start of the iterator.
///   Callers that only partially consume the iterator may therefore miss a
///   parse error. Prefer `.collect::<Result<Vec<_>, _>>()` or
///   `for event in ... { let event = event?; ... }` to ensure errors surface.
/// - `JsonStreamEvent::Key::was_quoted` is always `false` pending a scanner
///   refactor.
/// - There is no async `decode_stream` variant yet.
pub fn decode_stream_sync<I>(
    lines: I,
    options: &DecodeOptions,
) -> ToonResult<impl Iterator<Item = Result<JsonStreamEvent, ToonError>>>
where
    I: IntoIterator<Item = String>,
{
    let joined = lines.into_iter().collect::<Vec<_>>().join("\n");
    let result: Result<SerdeValue, _> = decode(&joined, options);
    match result {
        Ok(value) => {
            let mut events = Vec::new();
            emit_events(&value, &mut events);
            Ok(events.into_iter().map(Ok).collect::<Vec<_>>().into_iter())
        }
        Err(e) => {
            let events: Vec<Result<JsonStreamEvent, ToonError>> = vec![Err(e)];
            Ok(events.into_iter())
        }
    }
}

/// Convenience: decode an iterable of TOON lines into a `serde_json::Value`
/// (or any `DeserializeOwned` type). Mirrors TypeScript `decodeFromLines`.
pub fn decode_from_lines<T, I>(lines: I, options: &DecodeOptions) -> ToonResult<T>
where
    T: serde::de::DeserializeOwned,
    I: IntoIterator<Item = String>,
{
    let joined = lines.into_iter().collect::<Vec<_>>().join("\n");
    decode(&joined, options)
}

fn emit_events(value: &SerdeValue, out: &mut Vec<JsonStreamEvent>) {
    match value {
        SerdeValue::Object(map) => emit_object(map, out),
        SerdeValue::Array(arr) => emit_array(arr, out),
        primitive => out.push(JsonStreamEvent::Primitive(primitive.clone().into())),
    }
}

// NOTE: `was_quoted` is always `false` in the walker-based implementation.
// A future event-driven parser refactor is needed to preserve the quoted-key
// marker from the scanner (see src/decode/scanner.rs). This matches the TS
// surface but is less informative for path-expansion consumers.
fn emit_object(map: &Map<String, SerdeValue>, out: &mut Vec<JsonStreamEvent>) {
    out.push(JsonStreamEvent::StartObject);
    for (key, value) in map {
        out.push(JsonStreamEvent::Key {
            key: key.clone(),
            was_quoted: false, // TODO(parser refactor): populate from scanner quote metadata
        });
        emit_events(value, out);
    }
    out.push(JsonStreamEvent::EndObject);
}

fn emit_array(arr: &[SerdeValue], out: &mut Vec<JsonStreamEvent>) {
    out.push(JsonStreamEvent::StartArray { length: arr.len() });
    for v in arr {
        emit_events(v, out);
    }
    out.push(JsonStreamEvent::EndArray);
}
