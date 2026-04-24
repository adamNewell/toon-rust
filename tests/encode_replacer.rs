use std::sync::Arc;

use serde_json::{json, Value};
use toon_format::{
    encode, EncodeOptions, PathSegment, ReplacerOutput,
};

#[test]
fn replacer_omits_password_property() {
    let replacer = Arc::new(
        |key: &str, _value: &toon_format::JsonValue, _path: &[PathSegment]| {
            if key == "password" {
                ReplacerOutput::Omit
            } else {
                ReplacerOutput::Keep
            }
        },
    );

    let opts = EncodeOptions::new().with_replacer(replacer);
    let data = json!({"user": "alice", "password": "hunter2"});

    let encoded = encode(&data, &opts).unwrap();
    assert!(encoded.contains("user: alice"));
    assert!(!encoded.contains("password"));
    assert!(!encoded.contains("hunter2"));
}

#[test]
fn replacer_transforms_numbers_to_strings() {
    let replacer = Arc::new(
        |_key: &str, value: &toon_format::JsonValue, _path: &[PathSegment]| {
            if value.is_number() {
                ReplacerOutput::Replace(Value::String(format!("n={value}")))
            } else {
                ReplacerOutput::Keep
            }
        },
    );

    let opts = EncodeOptions::new().with_replacer(replacer);
    let encoded = encode(&json!({"a": 1, "b": 2}), &opts).unwrap();
    assert!(encoded.contains("a: n=1"));
    assert!(encoded.contains("b: n=2"));
}

#[test]
fn replacer_called_with_string_index_in_arrays() {
    use std::sync::Mutex;
    let seen: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let seen_clone = Arc::clone(&seen);

    let replacer = Arc::new(
        move |key: &str, _value: &toon_format::JsonValue, _path: &[PathSegment]| {
            seen_clone.lock().unwrap().push(key.to_string());
            ReplacerOutput::Keep
        },
    );

    let opts = EncodeOptions::new().with_replacer(replacer);
    encode(&json!({"xs": ["a", "b", "c"]}), &opts).unwrap();

    let keys = seen.lock().unwrap().clone();
    // "" for root, "xs" for property, "0" "1" "2" for array elements
    assert!(keys.contains(&"".to_string()));
    assert!(keys.contains(&"xs".to_string()));
    assert!(keys.contains(&"0".to_string()));
    assert!(keys.contains(&"1".to_string()));
    assert!(keys.contains(&"2".to_string()));
}

#[test]
fn replacer_on_root_keep_when_returning_keep() {
    let replacer = Arc::new(
        |_k: &str, _v: &toon_format::JsonValue, _p: &[PathSegment]| ReplacerOutput::Keep,
    );
    let opts = EncodeOptions::new().with_replacer(replacer);
    let encoded = encode(&json!({"a": 1}), &opts).unwrap();
    assert_eq!(encoded, "a: 1");
}

#[test]
fn replacer_replace_with_null_is_normalized() {
    let replacer = Arc::new(
        |key: &str, _v: &toon_format::JsonValue, _p: &[PathSegment]| {
            if key == "secret" {
                ReplacerOutput::Replace(Value::Null)
            } else {
                ReplacerOutput::Keep
            }
        },
    );
    let opts = EncodeOptions::new().with_replacer(replacer);
    let encoded = encode(&json!({"secret": "shh", "name": "alice"}), &opts).unwrap();
    assert!(encoded.contains("secret: null"));
    assert!(encoded.contains("name: alice"));
    assert!(!encoded.contains("shh"));
}

#[test]
fn replacer_reshapes_array_of_objects_breaks_tabular() {
    // Two uniform objects would normally encode as a tabular array.
    // Dropping a field from only one element makes the shapes non-uniform,
    // which must disable tabular encoding.
    let replacer = Arc::new(
        |_key: &str, value: &toon_format::JsonValue, path: &[PathSegment]| {
            if path.last() == Some(&PathSegment::Key("role".to_string()))
                && matches!(path.first(), Some(PathSegment::Key(k)) if k == "users")
                && path.get(1) == Some(&PathSegment::Index(0))
            {
                ReplacerOutput::Omit
            } else {
                let _ = value;
                ReplacerOutput::Keep
            }
        },
    );
    let opts = EncodeOptions::new().with_replacer(replacer);
    let data = json!({
        "users": [
            {"id": 1, "name": "Alice", "role": "admin"},
            {"id": 2, "name": "Bob",   "role": "user"}
        ]
    });
    let encoded = encode(&data, &opts).unwrap();
    // Tabular header would look like `users[2]{id,name,role}`; the reshape
    // must produce list-item form instead because element 0 lacks `role`.
    assert!(!encoded.contains("{id,name,role}"));
    assert!(encoded.contains("- id: 1"));
    assert!(encoded.contains("- id: 2"));
    assert!(encoded.contains("role: user"));
    assert!(!encoded.contains("role: admin"));
}

#[test]
fn encode_options_partial_eq_reflexive_with_replacer() {
    let replacer = Arc::new(
        |_k: &str, _v: &toon_format::JsonValue, _p: &[PathSegment]| ReplacerOutput::Keep,
    );
    let opts = EncodeOptions::new().with_replacer(replacer);
    // Clone shares the same Arc — must compare equal.
    assert_eq!(opts, opts.clone());
}
