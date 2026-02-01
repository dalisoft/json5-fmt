use thiserror::Error;

#[derive(Error, Debug, Clone, PartialEq)]
pub enum ParseError {
    #[error("Unexpected token at position {0}: {1}")]
    UnexpectedToken(u32, String),

    #[error("Unexpected end of input")]
    UnexpectedEof,

    #[error("Invalid number at position {0}: {1}")]
    InvalidNumber(u32, String),

    #[error("Invalid string at position {0}: {1}")]
    InvalidString(u32, String),

    #[error("Invalid escape sequence at position {0}: {1}")]
    InvalidEscape(u32, String),

    #[error("Comments not allowed in strict JSON mode at position {0}")]
    CommentsNotAllowed(u32),

    #[error("Trailing commas not allowed at position {0}")]
    TrailingCommaNotAllowed(u32),

    #[error("Unquoted keys not allowed at position {0}")]
    UnquotedKeyNotAllowed(u32),

    #[error("Single quotes not allowed in strict JSON mode at position {0}")]
    SingleQuoteNotAllowed(u32),

    #[error("Hex numbers not allowed at position {0}")]
    HexNumberNotAllowed(u32),

    #[error("Infinity/NaN not allowed at position {0}")]
    InfinityNaNNotAllowed(u32),

    #[error("Annotations not allowed at position {0}")]
    AnnotationNotAllowed(u32),

    #[error("Duplicate key: {0}")]
    DuplicateKey(String),
}

pub type Result<T> = std::result::Result<T, ParseError>;
