//! Line-iterator encode (TypeScript `encodeLines` parity).

use serde::Serialize;

use crate::{
    encode::encode,
    types::{EncodeOptions, ToonResult},
};

/// Iterator yielding TOON output one line at a time.
///
/// Owns the encoded `String` and yields each `\n`-separated segment as an
/// owned `String` on demand — no intermediate `Vec<String>` buffer.
pub struct EncodeLinesIter {
    encoded: String,
    pos: usize,
    finished: bool,
}

impl Iterator for EncodeLinesIter {
    type Item = String;

    fn next(&mut self) -> Option<String> {
        if self.finished {
            return None;
        }
        let rest = &self.encoded[self.pos..];
        match rest.find('\n') {
            Some(nl) => {
                let line = rest[..nl].to_owned();
                self.pos += nl + 1;
                Some(line)
            }
            None => {
                self.finished = true;
                Some(rest.to_owned())
            }
        }
    }
}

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
) -> ToonResult<EncodeLinesIter> {
    let encoded = encode(value, options)?;
    Ok(EncodeLinesIter {
        encoded,
        pos: 0,
        finished: false,
    })
}

/// Encode with default options and yield one line at a time.
pub fn encode_lines_default<T: Serialize>(value: &T) -> ToonResult<EncodeLinesIter> {
    encode_lines(value, &EncodeOptions::default())
}
