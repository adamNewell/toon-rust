//! Line-iterator encode (TypeScript `encodeLines` parity).

use serde::Serialize;

use crate::{
    encode::encode,
    types::{EncodeOptions, ToonResult},
};

/// Encode a value to TOON format and yield one line at a time (no trailing newlines).
///
/// Joining the iterator with `"\n"` produces exactly the output of [`encode`].
/// This matches the semantics of the TypeScript `encodeLines` primitive.
///
/// # Examples
///
/// ```
/// use toon_format::{encode_lines_default, encode_default};
/// use serde_json::json;
///
/// let value = json!({"name": "Alice", "age": 30});
/// let lines: Vec<String> = encode_lines_default(&value).unwrap().collect();
/// assert_eq!(lines.join("\n"), encode_default(&value).unwrap());
/// ```
pub fn encode_lines<T: Serialize>(
    value: &T,
    options: &EncodeOptions,
) -> ToonResult<impl Iterator<Item = String>> {
    let encoded = encode(value, options)?;
    Ok(encoded.split('\n').map(str::to_owned).collect::<Vec<_>>().into_iter())
}

/// Encode with default options and yield one line at a time.
pub fn encode_lines_default<T: Serialize>(
    value: &T,
) -> ToonResult<impl Iterator<Item = String>> {
    encode_lines(value, &EncodeOptions::default())
}
