use bumpalo::boxed::Box as BumpBox;
use bumpalo::Bump;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: u32,
    pub end: u32,
}

impl Span {
    pub fn new(start: u32, end: u32) -> Self {
        Self { start, end }
    }

    pub fn extract<'a>(&self, source: &'a str) -> &'a str {
        &source[self.start as usize..self.end as usize]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quote {
    Double,
    Single,
}

#[derive(Debug, Clone)]
pub struct Comment<'a> {
    pub content: &'a str,
    pub is_line_comment: bool,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct Annotation<'a> {
    pub name: &'a str,
    pub value: Option<&'a str>,
    pub span: Span,
}

#[derive(Debug)]
pub enum Value<'a> {
    Object(BumpBox<'a, Object<'a>>),
    Array(BumpBox<'a, Array<'a>>),
    String {
        value: &'a str,
        quote: Quote,
        span: Span,
    },
    Number {
        raw: &'a str,
        span: Span,
    },
    Bool {
        value: bool,
        span: Span,
    },
    Null {
        span: Span,
    },
    Infinity {
        negative: bool,
        span: Span,
    },
    NaN {
        span: Span,
    },
}

impl<'a> Value<'a> {
    pub fn span(&self) -> Span {
        match self {
            Value::Object(obj) => obj.span,
            Value::Array(arr) => arr.span,
            Value::String { span, .. }
            | Value::Number { span, .. }
            | Value::Bool { span, .. }
            | Value::Null { span }
            | Value::Infinity { span, .. }
            | Value::NaN { span } => *span,
        }
    }
}

#[derive(Debug)]
pub struct Object<'a> {
    pub properties: bumpalo::collections::Vec<'a, Property<'a>>,
    pub leading_comments: bumpalo::collections::Vec<'a, Comment<'a>>,
    pub trailing_comments: bumpalo::collections::Vec<'a, Comment<'a>>,
    pub annotations: bumpalo::collections::Vec<'a, Annotation<'a>>,
    pub span: Span,
}

impl<'a> Object<'a> {
    pub fn new(bump: &'a Bump, span: Span) -> Self {
        Self {
            properties: bumpalo::collections::Vec::new_in(bump),
            leading_comments: bumpalo::collections::Vec::new_in(bump),
            trailing_comments: bumpalo::collections::Vec::new_in(bump),
            annotations: bumpalo::collections::Vec::new_in(bump),
            span,
        }
    }
}

#[derive(Debug)]
pub struct Property<'a> {
    pub key: PropertyKey<'a>,
    pub value: Value<'a>,
    pub leading_comments: bumpalo::collections::Vec<'a, Comment<'a>>,
    pub trailing_comments: bumpalo::collections::Vec<'a, Comment<'a>>,
    pub span: Span,
}

#[derive(Debug)]
pub enum PropertyKey<'a> {
    String {
        value: &'a str,
        quote: Quote,
        span: Span,
    },
    Identifier {
        value: &'a str,
        span: Span,
    },
}

impl<'a> PropertyKey<'a> {
    pub fn value(&self) -> &'a str {
        match self {
            PropertyKey::String { value, .. } | PropertyKey::Identifier { value, .. } => value,
        }
    }

    pub fn span(&self) -> Span {
        match self {
            PropertyKey::String { span, .. } | PropertyKey::Identifier { span, .. } => *span,
        }
    }
}

#[derive(Debug)]
pub struct Array<'a> {
    pub elements: bumpalo::collections::Vec<'a, ArrayElement<'a>>,
    pub leading_comments: bumpalo::collections::Vec<'a, Comment<'a>>,
    pub trailing_comments: bumpalo::collections::Vec<'a, Comment<'a>>,
    pub annotations: bumpalo::collections::Vec<'a, Annotation<'a>>,
    pub span: Span,
}

impl<'a> Array<'a> {
    pub fn new(bump: &'a Bump, span: Span) -> Self {
        Self {
            elements: bumpalo::collections::Vec::new_in(bump),
            leading_comments: bumpalo::collections::Vec::new_in(bump),
            trailing_comments: bumpalo::collections::Vec::new_in(bump),
            annotations: bumpalo::collections::Vec::new_in(bump),
            span,
        }
    }
}

#[derive(Debug)]
pub struct ArrayElement<'a> {
    pub value: Value<'a>,
    pub leading_comments: bumpalo::collections::Vec<'a, Comment<'a>>,
    pub trailing_comments: bumpalo::collections::Vec<'a, Comment<'a>>,
}

#[derive(Debug)]
pub struct Root<'a> {
    pub value: Value<'a>,
    pub leading_comments: bumpalo::collections::Vec<'a, Comment<'a>>,
    pub trailing_comments: bumpalo::collections::Vec<'a, Comment<'a>>,
}

impl<'a> Root<'a> {
    pub fn new(bump: &'a Bump, value: Value<'a>) -> Self {
        Self {
            value,
            leading_comments: bumpalo::collections::Vec::new_in(bump),
            trailing_comments: bumpalo::collections::Vec::new_in(bump),
        }
    }
}
