mod delimiter;
mod errors;
mod folding;
mod options;
mod value;

pub use delimiter::Delimiter;
pub use errors::{
    ErrorContext,
    ToonError,
    ToonResult,
};
pub use folding::{
    is_identifier_segment,
    KeyFoldingMode,
    PathExpansionMode,
};
pub use options::{
    DecodeOptions,
    EncodeOptions,
    Indent,
};
pub use value::{
    IntoJsonValue,
    JsonValue,
    Number,
};

pub use crate::decode::events::{JsonStreamEvent, JsonStreamPrimitive};
pub use crate::encode::replacer::{EncodeReplacer, PathSegment, ReplacerOutput};
