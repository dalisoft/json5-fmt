use crate::ast::{Quote, Span};
use crate::error::{ParseError, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    // Structural
    LeftBrace,    // {
    RightBrace,   // }
    LeftBracket,  // [
    RightBracket, // ]
    Colon,        // :
    Comma,        // ,

    // Literals
    String,
    Number,
    True,
    False,
    Null,
    Infinity,
    NaN,

    // JSON5 specific
    Identifier, // unquoted key

    // Comments
    LineComment,
    BlockComment,

    // JSONA specific
    Annotation, // @name or @name(value)

    Eof,
}

#[derive(Debug, Clone, Copy)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
    pub quote: Option<Quote>, // For strings
    pub negative: bool,       // For Infinity
}

impl Token {
    pub fn new(kind: TokenKind, span: Span) -> Self {
        Self {
            kind,
            span,
            quote: None,
            negative: false,
        }
    }

    pub fn with_quote(mut self, quote: Quote) -> Self {
        self.quote = Some(quote);
        self
    }

    pub fn with_negative(mut self, negative: bool) -> Self {
        self.negative = negative;
        self
    }
}

pub struct Lexer<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            bytes: source.as_bytes(),
            pos: 0,
        }
    }

    #[inline(always)]
    fn current(&self) -> Option<u8> {
        // Safe: bounds checking is done at higher level
        if self.pos < self.bytes.len() {
            Some(unsafe { *self.bytes.get_unchecked(self.pos) })
        } else {
            None
        }
    }

    #[inline(always)]
    fn peek(&self, offset: usize) -> Option<u8> {
        let idx = self.pos + offset;
        if idx < self.bytes.len() {
            Some(unsafe { *self.bytes.get_unchecked(idx) })
        } else {
            None
        }
    }

    #[inline(always)]
    fn advance(&mut self) -> Option<u8> {
        if self.pos < self.bytes.len() {
            let ch = unsafe { *self.bytes.get_unchecked(self.pos) };
            self.pos += 1;
            Some(ch)
        } else {
            None
        }
    }

    #[inline(always)]
    fn skip_whitespace(&mut self) {
        // Fast path: skip whitespace in bulk using SIMD-friendly loop
        let rest = &self.bytes[self.pos..];
        let mut idx = 0;

        // Process in chunks of 8 for better pipelining
        while idx + 8 <= rest.len() {
            let chunk = &rest[idx..idx + 8];
            let mut all_ws = true;

            for &b in chunk {
                if !matches!(b, b' ' | b'\t' | b'\r' | b'\n') {
                    all_ws = false;
                    break;
                }
            }

            if all_ws {
                idx += 8;
            } else {
                break;
            }
        }

        // Handle remainder
        while idx < rest.len() {
            match rest[idx] {
                b' ' | b'\t' | b'\r' | b'\n' => idx += 1,
                _ => break,
            }
        }

        self.pos += idx;
    }

    pub fn next_token(&mut self) -> Result<Token> {
        self.skip_whitespace();

        let start = self.pos as u32;

        match self.current() {
            None => Ok(Token::new(TokenKind::Eof, Span::new(start, start))),
            Some(b'{') => {
                self.advance();
                Ok(Token::new(
                    TokenKind::LeftBrace,
                    Span::new(start, self.pos as u32),
                ))
            }
            Some(b'}') => {
                self.advance();
                Ok(Token::new(
                    TokenKind::RightBrace,
                    Span::new(start, self.pos as u32),
                ))
            }
            Some(b'[') => {
                self.advance();
                Ok(Token::new(
                    TokenKind::LeftBracket,
                    Span::new(start, self.pos as u32),
                ))
            }
            Some(b']') => {
                self.advance();
                Ok(Token::new(
                    TokenKind::RightBracket,
                    Span::new(start, self.pos as u32),
                ))
            }
            Some(b':') => {
                self.advance();
                Ok(Token::new(
                    TokenKind::Colon,
                    Span::new(start, self.pos as u32),
                ))
            }
            Some(b',') => {
                self.advance();
                Ok(Token::new(
                    TokenKind::Comma,
                    Span::new(start, self.pos as u32),
                ))
            }
            Some(b'"') => self.scan_string(Quote::Double),
            Some(b'\'') => self.scan_string(Quote::Single),
            Some(b'/') if self.peek(1) == Some(b'/') => self.scan_line_comment(),
            Some(b'/') if self.peek(1) == Some(b'*') => self.scan_block_comment(),
            Some(b'@') => self.scan_annotation(),
            Some(b'-') => self.scan_number_or_infinity(),
            Some(b'+') => self.scan_number_or_infinity(),
            Some(ch) if ch.is_ascii_digit() => self.scan_number(),
            Some(ch) if is_identifier_start(ch) => self.scan_identifier(),
            Some(ch) => Err(ParseError::UnexpectedToken(
                start,
                format!("unexpected character '{}'", ch as char),
            )),
        }
    }

    fn scan_string(&mut self, quote: Quote) -> Result<Token> {
        use memchr::memchr3;

        let start = self.pos as u32;
        let quote_char = if quote == Quote::Double { b'"' } else { b'\'' };

        self.advance(); // consume opening quote

        loop {
            let rest = &self.bytes[self.pos..];

            // Use SIMD to find quote, backslash, or newline
            match memchr3(quote_char, b'\\', b'\n', rest) {
                Some(idx) => {
                    self.pos += idx;
                    match self.current() {
                        Some(ch) if ch == quote_char => {
                            self.advance();
                            return Ok(Token::new(
                                TokenKind::String,
                                Span::new(start, self.pos as u32),
                            )
                            .with_quote(quote));
                        }
                        Some(b'\\') => {
                            self.advance();
                            if self.current().is_none() {
                                return Err(ParseError::InvalidString(
                                    start,
                                    "unterminated string escape".to_string(),
                                ));
                            }
                            self.advance();
                        }
                        Some(b'\n') | Some(b'\r') => {
                            return Err(ParseError::InvalidString(
                                start,
                                "unescaped newline in string".to_string(),
                            ))
                        }
                        _ => unreachable!(),
                    }
                }
                None => {
                    return Err(ParseError::InvalidString(
                        start,
                        "unterminated string".to_string(),
                    ))
                }
            }
        }
    }

    fn scan_line_comment(&mut self) -> Result<Token> {
        use memchr::memchr2;

        let start = self.pos as u32;
        self.pos += 2; // skip //

        let rest = &self.bytes[self.pos..];

        // Use SIMD to find newline
        if let Some(idx) = memchr2(b'\n', b'\r', rest) {
            self.pos += idx;
        } else {
            // No newline found, go to EOF
            self.pos = self.bytes.len();
        }

        Ok(Token::new(
            TokenKind::LineComment,
            Span::new(start, self.pos as u32),
        ))
    }

    fn scan_block_comment(&mut self) -> Result<Token> {
        use memchr::memchr;

        let start = self.pos as u32;
        self.pos += 2; // skip /*

        loop {
            let rest = &self.bytes[self.pos..];

            // Use SIMD to find potential comment end (*)
            match memchr(b'*', rest) {
                Some(idx) => {
                    self.pos += idx;
                    if self.peek(1) == Some(b'/') {
                        self.advance();
                        self.advance();
                        break;
                    }
                    self.advance(); // Skip this * and continue
                }
                None => {
                    return Err(ParseError::InvalidString(
                        start,
                        "unterminated block comment".to_string(),
                    ))
                }
            }
        }

        Ok(Token::new(
            TokenKind::BlockComment,
            Span::new(start, self.pos as u32),
        ))
    }

    fn scan_annotation(&mut self) -> Result<Token> {
        let start = self.pos as u32;
        self.advance(); // @

        // Scan identifier
        while let Some(ch) = self.current() {
            if is_identifier_part(ch) {
                self.advance();
            } else {
                break;
            }
        }

        // Check for optional (value)
        if self.current() == Some(b'(') {
            self.advance();
            let mut depth = 1;
            while let Some(ch) = self.current() {
                match ch {
                    b'(' => depth += 1,
                    b')' => {
                        depth -= 1;
                        if depth == 0 {
                            self.advance();
                            break;
                        }
                    }
                    _ => {}
                }
                self.advance();
            }
        }

        Ok(Token::new(
            TokenKind::Annotation,
            Span::new(start, self.pos as u32),
        ))
    }

    fn scan_number_or_infinity(&mut self) -> Result<Token> {
        let start = self.pos as u32;
        let negative = self.current() == Some(b'-');

        if negative || self.current() == Some(b'+') {
            self.advance();
        }

        // Check for Infinity
        if self.current() == Some(b'I') {
            self.scan_keyword(b"Infinity", TokenKind::Infinity)?;
            return Ok(
                Token::new(TokenKind::Infinity, Span::new(start, self.pos as u32))
                    .with_negative(negative),
            );
        }

        self.pos = start as usize;
        self.scan_number()
    }

    fn scan_number(&mut self) -> Result<Token> {
        let start = self.pos as u32;

        // Handle sign
        if matches!(self.current(), Some(b'-' | b'+')) {
            self.pos += 1;
        }

        // Handle hex numbers (0x...) - fast path
        if self.current() == Some(b'0') && matches!(self.peek(1), Some(b'x' | b'X')) {
            self.pos += 2;

            // Fast scan for hex digits using SIMD-friendly loop
            let rest = &self.bytes[self.pos..];
            let mut idx = 0;

            // Process hex digits in chunks
            while idx < rest.len() && rest[idx].is_ascii_hexdigit() {
                idx += 1;
            }

            self.pos += idx;
            return Ok(Token::new(
                TokenKind::Number,
                Span::new(start, self.pos as u32),
            ));
        }

        // Integer part - fast scan
        let rest = &self.bytes[self.pos..];
        let mut idx = 0;
        while idx < rest.len() && rest[idx].is_ascii_digit() {
            idx += 1;
        }
        self.pos += idx;

        // Decimal part
        if self.current() == Some(b'.') {
            self.pos += 1;
            let rest = &self.bytes[self.pos..];
            let mut idx = 0;
            while idx < rest.len() && rest[idx].is_ascii_digit() {
                idx += 1;
            }
            self.pos += idx;
        }

        // Exponent part
        if matches!(self.current(), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.current(), Some(b'-' | b'+')) {
                self.pos += 1;
            }
            let rest = &self.bytes[self.pos..];
            let mut idx = 0;
            while idx < rest.len() && rest[idx].is_ascii_digit() {
                idx += 1;
            }
            self.pos += idx;
        }

        Ok(Token::new(
            TokenKind::Number,
            Span::new(start, self.pos as u32),
        ))
    }

    fn scan_keyword(&mut self, keyword: &[u8], kind: TokenKind) -> Result<Token> {
        let start = self.pos as u32;
        let keyword_len = keyword.len();

        // Fast path: check if we have enough bytes
        if self.pos + keyword_len > self.bytes.len() {
            return Err(ParseError::UnexpectedToken(
                start,
                format!("expected keyword {:?}", std::str::from_utf8(keyword)),
            ));
        }

        // Fast comparison using slice equality
        if &self.bytes[self.pos..self.pos + keyword_len] == keyword {
            self.pos += keyword_len;

            // Ensure the keyword is not followed by identifier characters
            if let Some(ch) = self.current() {
                if is_identifier_part(ch) {
                    return Err(ParseError::UnexpectedToken(
                        start,
                        format!("expected keyword {:?}", std::str::from_utf8(keyword)),
                    ));
                }
            }

            Ok(Token::new(kind, Span::new(start, self.pos as u32)))
        } else {
            Err(ParseError::UnexpectedToken(
                start,
                format!("expected keyword {:?}", std::str::from_utf8(keyword)),
            ))
        }
    }

    fn scan_identifier(&mut self) -> Result<Token> {
        let start = self.pos as u32;

        // Fast scan using direct byte array access
        let rest = &self.bytes[self.pos..];
        let mut idx = 0;

        while idx < rest.len() && is_identifier_part(rest[idx]) {
            idx += 1;
        }

        self.pos += idx;

        let span = Span::new(start, self.pos as u32);
        let bytes = &self.bytes[start as usize..self.pos];

        let kind = match bytes {
            b"true" => TokenKind::True,
            b"false" => TokenKind::False,
            b"null" => TokenKind::Null,
            b"NaN" => TokenKind::NaN,
            b"Infinity" => TokenKind::Infinity,
            _ => TokenKind::Identifier,
        };

        Ok(Token::new(kind, span))
    }
}

// Lookup tables for fast character classification
#[inline(always)]
fn is_identifier_start(ch: u8) -> bool {
    // Fast path using bit manipulation
    matches!(ch, b'a'..=b'z' | b'A'..=b'Z' | b'_' | b'$')
}

#[inline(always)]
fn is_identifier_part(ch: u8) -> bool {
    // Fast path using bit manipulation
    matches!(ch, b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'_' | b'$')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_tokens() {
        let mut lexer = Lexer::new("{}[],:\"hello\"");
        assert_eq!(lexer.next_token().unwrap().kind, TokenKind::LeftBrace);
        assert_eq!(lexer.next_token().unwrap().kind, TokenKind::RightBrace);
        assert_eq!(lexer.next_token().unwrap().kind, TokenKind::LeftBracket);
        assert_eq!(lexer.next_token().unwrap().kind, TokenKind::RightBracket);
        assert_eq!(lexer.next_token().unwrap().kind, TokenKind::Comma);
        assert_eq!(lexer.next_token().unwrap().kind, TokenKind::Colon);
        assert_eq!(lexer.next_token().unwrap().kind, TokenKind::String);
    }

    #[test]
    fn test_numbers() {
        let mut lexer = Lexer::new("123 -456 3.14 -0.5 1e10 0xFF");
        assert_eq!(lexer.next_token().unwrap().kind, TokenKind::Number);
        assert_eq!(lexer.next_token().unwrap().kind, TokenKind::Number);
        assert_eq!(lexer.next_token().unwrap().kind, TokenKind::Number);
        assert_eq!(lexer.next_token().unwrap().kind, TokenKind::Number);
        assert_eq!(lexer.next_token().unwrap().kind, TokenKind::Number);
        assert_eq!(lexer.next_token().unwrap().kind, TokenKind::Number);
    }

    #[test]
    fn test_keywords() {
        let mut lexer = Lexer::new("true false null Infinity NaN");
        assert_eq!(lexer.next_token().unwrap().kind, TokenKind::True);
        assert_eq!(lexer.next_token().unwrap().kind, TokenKind::False);
        assert_eq!(lexer.next_token().unwrap().kind, TokenKind::Null);
        assert_eq!(lexer.next_token().unwrap().kind, TokenKind::Infinity);
        assert_eq!(lexer.next_token().unwrap().kind, TokenKind::NaN);
    }

    #[test]
    fn test_comments() {
        let mut lexer = Lexer::new("// line comment\n/* block comment */");
        assert_eq!(lexer.next_token().unwrap().kind, TokenKind::LineComment);
        assert_eq!(lexer.next_token().unwrap().kind, TokenKind::BlockComment);
    }

    #[test]
    fn test_keyword_like_identifiers() {
        let mut lexer = Lexer::new("truex falsey nullish Infinityy NaNx");
        assert_eq!(lexer.next_token().unwrap().kind, TokenKind::Identifier);
        assert_eq!(lexer.next_token().unwrap().kind, TokenKind::Identifier);
        assert_eq!(lexer.next_token().unwrap().kind, TokenKind::Identifier);
        assert_eq!(lexer.next_token().unwrap().kind, TokenKind::Identifier);
        assert_eq!(lexer.next_token().unwrap().kind, TokenKind::Identifier);
    }
}
