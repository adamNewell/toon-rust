use std::sync::Arc;

use serde_json::{json, Value};
use toon_format::{
    decode_from_lines, decode_stream_sync, encode, encode_default, encode_lines_default,
    DecodeOptions, EncodeOptions, JsonStreamEvent, PathSegment, ReplacerOutput,
};

#[test]
fn full_ts_parity_smoke() {
    // 1. encode + encode_lines agree
    let value = json!({
        "team": "rust",
        "members": [
            {"id": 1, "name": "Alice", "role": "admin"},
            {"id": 2, "name": "Bob", "role": "dev"}
        ]
    });
    let s = encode_default(&value).unwrap();
    let lines: Vec<String> = encode_lines_default(&value).unwrap().collect();
    assert_eq!(lines.join("\n"), s);

    // 2. replacer removes a field and reshapes another
    let replacer = Arc::new(
        |key: &str, v: &toon_format::JsonValue, _path: &[PathSegment]| {
            if key == "role" {
                ReplacerOutput::Omit
            } else if key == "name" {
                if let toon_format::JsonValue::String(name) = v {
                    ReplacerOutput::Replace(Value::String(name.to_uppercase()))
                } else {
                    ReplacerOutput::Keep
                }
            } else {
                ReplacerOutput::Keep
            }
        },
    );
    let opts = EncodeOptions::new().with_replacer(replacer);
    let encoded = encode(&value, &opts).unwrap();
    assert!(!encoded.contains("role"));
    assert!(encoded.contains("ALICE"));
    assert!(encoded.contains("BOB"));

    // 3. decode_from_lines round-trips
    let round_trip_lines: Vec<String> = s.split('\n').map(str::to_string).collect();
    let decoded: Value =
        decode_from_lines(round_trip_lines.iter().cloned(), &DecodeOptions::default()).unwrap();
    assert_eq!(decoded, value);

    // 4. decode_stream_sync emits expected sequence shape
    let events: Vec<JsonStreamEvent> =
        decode_stream_sync(round_trip_lines.iter().cloned(), &DecodeOptions::default())
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
    assert!(matches!(events.first(), Some(JsonStreamEvent::StartObject)));
    assert!(matches!(events.last(), Some(JsonStreamEvent::EndObject)));
    let start_array = events
        .iter()
        .find(|e| matches!(e, JsonStreamEvent::StartArray { .. }))
        .expect("should emit StartArray");
    if let JsonStreamEvent::StartArray { length } = start_array {
        assert_eq!(*length, 2);
    }
}
