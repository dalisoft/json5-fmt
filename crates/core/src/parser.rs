use crate::ast::*;
use crate::error::{ParseError, Result};
use crate::lexer::{Lexer, Token, TokenKind};
use bumpalo::boxed::Box as BumpBox;
use bumpalo::Bump;

#[derive(Debug, Clone, Default)]
pub struct ParserOptions {
    pub allow_comments: bool,
    pub allow_trailing_commas: bool,
    pub allow_unquoted_keys: bool,
    pub allow_single_quotes: bool,
    pub allow_hex_numbers: bool,
    pub allow_infinity_nan: bool,
    pub allow_annotations: bool,
}

impl ParserOptions {
    pub fn json() -> Self {
        Self::default() // All false
    }

    pub fn jsonc() -> Self {
        Self {
            allow_comments: true,
            ..Self::default()
        }
    }

    pub fn json5() -> Self {
        Self {
            allow_comments: true,
            allow_trailing_commas: true,
            allow_unquoted_keys: true,
            allow_single_quotes: true,
            allow_hex_numbers: true,
            allow_infinity_nan: true,
            ..Self::default()
        }
    }

    pub fn jsona() -> Self {
        Self {
            allow_annotations: true,
            ..Self::json5()
        }
    }

    pub fn detect_from_extension(path: &str) -> Self {
        match path {
            p if p.ends_with(".json") => Self::json(),
            p if p.ends_with(".jsonc") => Self::jsonc(),
            p if p.ends_with(".jsona") => Self::jsona(),
            _ => Self::json5(),
        }
    }
}

pub struct Parser<'a> {
    lexer: Lexer<'a>,
    source: &'a str,
    bump: &'a Bump,
    options: ParserOptions,
    current_token: Token,
}

impl<'a> Parser<'a> {
    pub fn new(source: &'a str, bump: &'a Bump, options: ParserOptions) -> Result<Self> {
        let mut lexer = Lexer::new(source);
        let current_token = lexer.next_token()?;

        Ok(Self {
            lexer,
            source,
            bump,
            options,
            current_token,
        })
    }

    pub fn parse(mut self) -> Result<Root<'a>> {
        let leading_comments = self.collect_comments()?;
        let value = self.parse_value()?;
        let trailing_comments = self.collect_comments()?;

        let mut root = Root::new(self.bump, value);
        root.leading_comments = leading_comments;
        root.trailing_comments = trailing_comments;

        Ok(root)
    }

    fn advance(&mut self) -> Result<()> {
        self.current_token = self.lexer.next_token()?;
        Ok(())
    }

    fn expect(&mut self, kind: TokenKind) -> Result<Token> {
        if self.current_token.kind == kind {
            let token = self.current_token;
            self.advance()?;
            Ok(token)
        } else {
            Err(ParseError::UnexpectedToken(
                self.current_token.span.start,
                format!("expected {:?}, got {:?}", kind, self.current_token.kind),
            ))
        }
    }

    fn collect_comments(&mut self) -> Result<bumpalo::collections::Vec<'a, Comment<'a>>> {
        let mut comments = bumpalo::collections::Vec::new_in(self.bump);

        while let TokenKind::LineComment | TokenKind::BlockComment = self.current_token.kind {
            if !self.options.allow_comments {
                return Err(ParseError::CommentsNotAllowed(
                    self.current_token.span.start,
                ));
            }

            let is_line = self.current_token.kind == TokenKind::LineComment;
            let span = self.current_token.span;
            let content = span.extract(self.source);

            comments.push(Comment {
                content,
                is_line_comment: is_line,
                span,
            });

            self.advance()?;
        }

        Ok(comments)
    }

    fn collect_annotations(&mut self) -> Result<bumpalo::collections::Vec<'a, Annotation<'a>>> {
        let mut annotations = bumpalo::collections::Vec::new_in(self.bump);

        while self.current_token.kind == TokenKind::Annotation {
            if !self.options.allow_annotations {
                return Err(ParseError::AnnotationNotAllowed(
                    self.current_token.span.start,
                ));
            }

            let span = self.current_token.span;
            let content = span.extract(self.source);

            // Parse @name or @name(value)
            let (name, value) = if let Some(paren_pos) = content.find('(') {
                let name = &content[1..paren_pos]; // Skip @
                let value_part = &content[paren_pos + 1..content.len() - 1]; // Remove ( and )
                (name, Some(value_part))
            } else {
                (&content[1..], None) // Skip @
            };

            annotations.push(Annotation { name, value, span });

            self.advance()?;
        }

        Ok(annotations)
    }

    fn parse_value(&mut self) -> Result<Value<'a>> {
        // Skip any leading comments
        self.collect_comments()?;

        match self.current_token.kind {
            TokenKind::LeftBrace => self.parse_object(),
            TokenKind::LeftBracket => self.parse_array(),
            TokenKind::String => self.parse_string(),
            TokenKind::Number => self.parse_number(),
            TokenKind::True => self.parse_bool(true),
            TokenKind::False => self.parse_bool(false),
            TokenKind::Null => self.parse_null(),
            TokenKind::Infinity => self.parse_infinity(),
            TokenKind::NaN => self.parse_nan(),
            _ => Err(ParseError::UnexpectedToken(
                self.current_token.span.start,
                format!("unexpected token {:?}", self.current_token.kind),
            )),
        }
    }

    fn parse_object(&mut self) -> Result<Value<'a>> {
        let start = self.current_token.span.start;
        self.expect(TokenKind::LeftBrace)?;

        let mut obj = Object::new(self.bump, Span::new(start, start));
        obj.leading_comments = self.collect_comments()?;
        obj.annotations = self.collect_annotations()?;

        if self.current_token.kind == TokenKind::RightBrace {
            obj.span.end = self.current_token.span.end;
            self.advance()?;
            return Ok(Value::Object(BumpBox::new_in(obj, self.bump)));
        }

        loop {
            if self.current_token.kind == TokenKind::RightBrace {
                break;
            }

            let prop_leading = self.collect_comments()?;
            let key = self.parse_property_key()?;
            let key_start = key.span().start;
            self.expect(TokenKind::Colon)?;
            let value = self.parse_value()?;
            let value_end = value.span().end;
            let prop_trailing = self.collect_comments()?;

            obj.properties.push(Property {
                key,
                value,
                leading_comments: prop_leading,
                trailing_comments: prop_trailing,
                span: Span::new(key_start, value_end),
            });

            if !self.handle_comma(TokenKind::RightBrace, "}")? {
                break;
            }
        }

        obj.trailing_comments = self.collect_comments()?;
        obj.span.end = self.current_token.span.end;
        self.expect(TokenKind::RightBrace)?;
        Ok(Value::Object(BumpBox::new_in(obj, self.bump)))
    }

    fn parse_array(&mut self) -> Result<Value<'a>> {
        let start = self.current_token.span.start;
        self.expect(TokenKind::LeftBracket)?;

        let mut arr = Array::new(self.bump, Span::new(start, start));
        arr.leading_comments = self.collect_comments()?;
        arr.annotations = self.collect_annotations()?;

        if self.current_token.kind == TokenKind::RightBracket {
            arr.span.end = self.current_token.span.end;
            self.advance()?;
            return Ok(Value::Array(BumpBox::new_in(arr, self.bump)));
        }

        loop {
            if self.current_token.kind == TokenKind::RightBracket {
                break;
            }

            let elem_leading = self.collect_comments()?;
            let value = self.parse_value()?;
            let elem_trailing = self.collect_comments()?;

            arr.elements.push(ArrayElement {
                value,
                leading_comments: elem_leading,
                trailing_comments: elem_trailing,
            });

            if !self.handle_comma(TokenKind::RightBracket, "]")? {
                break;
            }
        }

        arr.trailing_comments = self.collect_comments()?;
        arr.span.end = self.current_token.span.end;
        self.expect(TokenKind::RightBracket)?;
        Ok(Value::Array(BumpBox::new_in(arr, self.bump)))
    }

    fn handle_comma(&mut self, close: TokenKind, expect: &str) -> Result<bool> {
        if self.current_token.kind == TokenKind::Comma {
            self.advance()?;
            self.collect_comments()?;
            if self.current_token.kind == close {
                if !self.options.allow_trailing_commas {
                    return Err(ParseError::TrailingCommaNotAllowed(
                        self.current_token.span.start,
                    ));
                }
                return Ok(false);
            }
            Ok(true)
        } else if self.current_token.kind == close {
            Ok(false) // At closing token, stop iteration
        } else {
            Err(ParseError::UnexpectedToken(
                self.current_token.span.start,
                format!("expected ',' or '{}'", expect),
            ))
        }
    }

    fn parse_property_key(&mut self) -> Result<PropertyKey<'a>> {
        match self.current_token.kind {
            TokenKind::String => {
                let span = self.current_token.span;
                let quote = self.current_token.quote.unwrap_or(Quote::Double);

                if quote == Quote::Single && !self.options.allow_single_quotes {
                    return Err(ParseError::SingleQuoteNotAllowed(span.start));
                }

                let raw = span.extract(self.source);
                let value = &raw[1..raw.len() - 1];
                self.advance()?;

                Ok(PropertyKey::String { value, quote, span })
            }
            TokenKind::Identifier => {
                if !self.options.allow_unquoted_keys {
                    return Err(ParseError::UnquotedKeyNotAllowed(
                        self.current_token.span.start,
                    ));
                }

                let span = self.current_token.span;
                let value = span.extract(self.source);

                self.advance()?;

                Ok(PropertyKey::Identifier { value, span })
            }
            _ => Err(ParseError::UnexpectedToken(
                self.current_token.span.start,
                "expected property key".to_string(),
            )),
        }
    }

    fn parse_string(&mut self) -> Result<Value<'a>> {
        let span = self.current_token.span;
        let quote = self.current_token.quote.unwrap_or(Quote::Double);

        if quote == Quote::Single && !self.options.allow_single_quotes {
            return Err(ParseError::SingleQuoteNotAllowed(span.start));
        }

        let raw = span.extract(self.source);
        let value = &raw[1..raw.len() - 1];
        self.advance()?;

        Ok(Value::String { value, quote, span })
    }

    fn parse_number(&mut self) -> Result<Value<'a>> {
        let span = self.current_token.span;
        let raw = span.extract(self.source);

        // Check for hex numbers
        if (raw.starts_with("0x") || raw.starts_with("0X")) && !self.options.allow_hex_numbers {
            return Err(ParseError::HexNumberNotAllowed(span.start));
        }

        self.advance()?;

        Ok(Value::Number { raw, span })
    }

    fn parse_bool(&mut self, value: bool) -> Result<Value<'a>> {
        let span = self.current_token.span;
        self.advance()?;
        Ok(Value::Bool { value, span })
    }

    fn parse_null(&mut self) -> Result<Value<'a>> {
        let span = self.current_token.span;
        self.advance()?;
        Ok(Value::Null { span })
    }

    fn parse_infinity(&mut self) -> Result<Value<'a>> {
        if !self.options.allow_infinity_nan {
            return Err(ParseError::InfinityNaNNotAllowed(
                self.current_token.span.start,
            ));
        }

        let span = self.current_token.span;
        let negative = self.current_token.negative;
        self.advance()?;

        Ok(Value::Infinity { negative, span })
    }

    fn parse_nan(&mut self) -> Result<Value<'a>> {
        if !self.options.allow_infinity_nan {
            return Err(ParseError::InfinityNaNNotAllowed(
                self.current_token.span.start,
            ));
        }

        let span = self.current_token.span;
        self.advance()?;

        Ok(Value::NaN { span })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_empty_object() {
        let bump = Bump::new();
        let parser = Parser::new("{}", &bump, ParserOptions::json()).unwrap();
        let root = parser.parse().unwrap();
        assert!(matches!(root.value, Value::Object(_)));
    }

    #[test]
    fn test_parse_simple_object() {
        let bump = Bump::new();
        let parser = Parser::new(r#"{"name": "test"}"#, &bump, ParserOptions::json()).unwrap();
        let root = parser.parse().unwrap();
        if let Value::Object(obj) = root.value {
            assert_eq!(obj.properties.len(), 1);
        } else {
            panic!("Expected object");
        }
    }

    #[test]
    fn test_parse_array() {
        let bump = Bump::new();
        let parser = Parser::new(r#"[1, 2, 3]"#, &bump, ParserOptions::json()).unwrap();
        let root = parser.parse().unwrap();
        if let Value::Array(arr) = root.value {
            assert_eq!(arr.elements.len(), 3);
        } else {
            panic!("Expected array");
        }
    }
}
