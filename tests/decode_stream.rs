use serde_json::{json, Value};
use toon_format::{
    decode_from_lines, decode_stream_sync, DecodeOptions, JsonStreamEvent, JsonStreamPrimitive,
};

#[test]
fn stream_simple_object() {
    let lines = vec!["name: Alice".to_string(), "age: 30".to_string()];
    let events: Vec<JsonStreamEvent> = decode_stream_sync(lines.iter().cloned(), &DecodeOptions::default())
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();

    assert_eq!(events[0], JsonStreamEvent::StartObject);
    assert!(matches!(events[1], JsonStreamEvent::Key { ref key, .. } if key == "name"));
    assert!(matches!(
        events[2],
        JsonStreamEvent::Primitive(JsonStreamPrimitive::String(ref s)) if s == "Alice"
    ));
    assert!(matches!(events[3], JsonStreamEvent::Key { ref key, .. } if key == "age"));
    assert!(matches!(
        events[4],
        JsonStreamEvent::Primitive(JsonStreamPrimitive::Number(ref n)) if n.as_i64() == Some(30)
    ));
    assert_eq!(events[5], JsonStreamEvent::EndObject);
}

#[test]
fn stream_array_emits_length() {
    let lines = vec!["tags[3]: a,b,c".to_string()];
    let events: Vec<JsonStreamEvent> = decode_stream_sync(lines.iter().cloned(), &DecodeOptions::default())
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();

    let start = events
        .iter()
        .find(|e| matches!(e, JsonStreamEvent::StartArray { .. }))
        .unwrap();
    match start {
        JsonStreamEvent::StartArray { length } => assert_eq!(*length, 3),
        _ => unreachable!(),
    }
}

#[test]
fn decode_from_lines_roundtrip() {
    let original = json!({"users": [{"id": 1, "name": "Alice"}, {"id": 2, "name": "Bob"}]});
    let encoded = toon_format::encode_default(&original).unwrap();
    let lines: Vec<String> = encoded.split('\n').map(str::to_string).collect();

    let decoded: Value =
        decode_from_lines(lines.iter().cloned(), &DecodeOptions::default()).unwrap();
    assert_eq!(decoded, original);
}

#[test]
fn decode_stream_errors_propagate() {
    // Strict mode with wrong declared length
    let lines = vec!["items[5]: a,b".to_string()];
    let result: Result<Vec<_>, _> =
        decode_stream_sync(lines.iter().cloned(), &DecodeOptions::default())
            .unwrap()
            .collect();
    assert!(result.is_err());
}
