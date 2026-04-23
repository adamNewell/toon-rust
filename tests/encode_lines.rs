use serde_json::json;
use toon_format::{encode_default, encode_lines, encode_lines_default};

#[test]
fn encode_lines_joined_equals_encode() {
    let value = json!({
        "users": [
            {"id": 1, "name": "Alice"},
            {"id": 2, "name": "Bob"}
        ],
        "count": 2
    });

    let full = encode_default(&value).unwrap();
    let lines: Vec<String> = encode_lines_default(&value).unwrap().collect();
    assert_eq!(lines.join("\n"), full);
}

#[test]
fn encode_lines_never_contains_newlines() {
    let value = json!({"a": 1, "b": [1, 2, 3], "c": {"d": "hello"}});
    for line in encode_lines_default(&value).unwrap() {
        assert!(!line.contains('\n'), "line must not contain newline: {line:?}");
    }
}

#[test]
fn encode_lines_respects_options() {
    use toon_format::{Delimiter, EncodeOptions};
    let value = json!({"tags": ["a", "b", "c"]});
    let opts = EncodeOptions::new().with_delimiter(Delimiter::Pipe);
    let lines: Vec<String> = encode_lines(&value, &opts).unwrap().collect();
    assert!(lines.iter().any(|l| l.contains('|')));
}

#[test]
fn encode_lines_primitive_root_is_single_line() {
    let lines: Vec<String> = encode_lines_default(&json!(42)).unwrap().collect();
    assert_eq!(lines, vec!["42".to_string()]);
}
