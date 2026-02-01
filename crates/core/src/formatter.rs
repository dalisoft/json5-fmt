use crate::ast::*;
use crate::config::FormatterConfig;

pub trait Output {
    fn push_str(&mut self, s: &str);
    fn push_char(&mut self, ch: char);
    fn reserve(&mut self, additional: usize);
    fn ends_with_newline(&self) -> bool;
}

impl Output for String {
    fn push_str(&mut self, s: &str) {
        self.push_str(s);
    }

    fn push_char(&mut self, ch: char) {
        self.push(ch);
    }

    fn reserve(&mut self, additional: usize) {
        self.reserve(additional);
    }

    fn ends_with_newline(&self) -> bool {
        self.ends_with('\n')
    }
}

fn build_indent_cache(config: &FormatterConfig) -> (Vec<String>, String) {
    let base_indent = config.indent_str();
    let mut indent_cache = Vec::with_capacity(17);
    for level in 0..=16 {
        indent_cache.push(base_indent.repeat(level));
    }
    (indent_cache, base_indent)
}

pub struct CheckOutput<'a> {
    source: &'a [u8],
    pos: usize,
    matched: bool,
    last_newline: bool,
}

impl<'a> CheckOutput<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            source: source.as_bytes(),
            pos: 0,
            matched: true,
            last_newline: false,
        }
    }

    pub fn is_match(&self) -> bool {
        self.matched && self.pos == self.source.len()
    }
}

impl Output for CheckOutput<'_> {
    fn push_str(&mut self, s: &str) {
        if !self.matched {
            return;
        }
        let bytes = s.as_bytes();
        let end = self.pos + bytes.len();
        if end > self.source.len() || &self.source[self.pos..end] != bytes {
            self.matched = false;
            self.last_newline = s.ends_with('\n');
            return;
        }
        self.pos = end;
        self.last_newline = s.ends_with('\n');
    }

    fn push_char(&mut self, ch: char) {
        let mut buf = [0u8; 4];
        let s = ch.encode_utf8(&mut buf);
        self.push_str(s);
    }

    fn reserve(&mut self, _additional: usize) {}

    fn ends_with_newline(&self) -> bool {
        self.last_newline
    }
}

pub struct Formatter<O: Output> {
    config: FormatterConfig,
    output: O,
    indent_level: usize,
    indent_cache: Vec<String>,
    base_indent: String,
}

impl Formatter<String> {
    pub fn new(estimated_size: usize, config: FormatterConfig) -> Self {
        let (indent_cache, base_indent) = build_indent_cache(&config);

        let capacity = (estimated_size * 3).max(512);

        Self {
            config,
            output: String::with_capacity(capacity),
            indent_level: 0,
            indent_cache,
            base_indent,
        }
    }

    pub fn format(mut self, root: &Root<'_>) -> String {
        self.format_root(root);
        self.output
    }
}

impl<'a> Formatter<CheckOutput<'a>> {
    pub fn new_check(source: &'a str, config: FormatterConfig) -> Self {
        let (indent_cache, base_indent) = build_indent_cache(&config);

        Self {
            config,
            output: CheckOutput::new(source),
            indent_level: 0,
            indent_cache,
            base_indent,
        }
    }

    pub fn check(mut self, root: &Root<'_>) -> bool {
        self.format_root(root);
        self.output.is_match()
    }
}

impl<O: Output> Formatter<O> {
    pub fn with_output(output: O, config: FormatterConfig) -> Self {
        let (indent_cache, base_indent) = build_indent_cache(&config);
        Self {
            config,
            output,
            indent_level: 0,
            indent_cache,
            base_indent,
        }
    }

    pub fn finish(mut self, root: &Root<'_>) -> O {
        self.format_root(root);
        self.output
    }

    fn format_root(&mut self, root: &Root<'_>) {
        for comment in &root.leading_comments {
            self.print_comment(comment);
            self.newline();
        }

        self.format_value(&root.value);

        for comment in &root.trailing_comments {
            self.newline();
            self.print_comment(comment);
        }

        if !self.output.ends_with_newline() {
            self.output.push_str(self.config.line_ending());
        }
    }

    fn format_value(&mut self, value: &Value<'_>) {
        match value {
            Value::Object(obj) => self.format_object(obj.as_ref()),
            Value::Array(arr) => self.format_array(arr.as_ref()),
            Value::String { value, quote, .. } => self.format_string(value, *quote),
            Value::Number { raw, .. } => self.output.push_str(raw),
            Value::Bool { value, .. } => {
                self.output.push_str(if *value { "true" } else { "false" });
            }
            Value::Null { .. } => self.output.push_str("null"),
            Value::Infinity { negative, .. } => {
                self.output
                    .push_str(if *negative { "-Infinity" } else { "Infinity" });
            }
            Value::NaN { .. } => self.output.push_str("NaN"),
        }
    }

    fn format_object(&mut self, obj: &Object<'_>) {
        self.print_annotations_comments(&obj.annotations, &obj.leading_comments);
        self.output.push_char('{');

        if obj.properties.is_empty() {
            self.output.push_char('}');
            return;
        }

        let should_break = self.should_break_object(obj);
        self.open_container(should_break);

        let len = obj.properties.len();
        for (i, prop) in obj.properties.iter().enumerate() {
            if should_break {
                self.indent();
            }

            for comment in &prop.leading_comments {
                self.print_comment(comment);
                if should_break {
                    self.newline();
                    self.indent();
                } else {
                    self.output.push_char(' ');
                }
            }

            self.format_property_key(&prop.key);
            self.output.push_str(": ");
            self.format_value(&prop.value);

            for comment in &prop.trailing_comments {
                self.output.push_char(' ');
                self.print_comment(comment);
            }

            let is_last = i == len - 1;
            if !is_last || self.should_add_trailing_comma() {
                self.output.push_char(',');
            }

            if !is_last {
                if should_break {
                    self.newline();
                } else {
                    self.output.push_char(' ');
                }
            }
        }

        self.close_container(should_break, &obj.trailing_comments);
        self.output.push_char('}');
    }

    fn format_array(&mut self, arr: &Array<'_>) {
        self.print_annotations_comments(&arr.annotations, &arr.leading_comments);
        self.output.push_char('[');

        if arr.elements.is_empty() {
            self.output.push_char(']');
            return;
        }

        let should_break = self.should_break_array(arr);
        if should_break {
            self.indent_level += 1;
            self.newline();
        }

        let len = arr.elements.len();
        for (i, elem) in arr.elements.iter().enumerate() {
            if should_break {
                self.indent();
            }

            for comment in &elem.leading_comments {
                self.print_comment(comment);
                if should_break {
                    self.newline();
                    self.indent();
                } else {
                    self.output.push_char(' ');
                }
            }

            self.format_value(&elem.value);

            for comment in &elem.trailing_comments {
                self.output.push_char(' ');
                self.print_comment(comment);
            }

            let is_last = i == len - 1;
            if !is_last || self.should_add_trailing_comma() {
                self.output.push_char(',');
            }

            if !is_last {
                if should_break {
                    self.newline();
                } else {
                    self.output.push_char(' ');
                }
            }
        }

        if should_break {
            self.indent_level -= 1;
            self.newline();
            self.indent();
        }
        for comment in &arr.trailing_comments {
            if should_break {
                self.newline();
                self.indent();
            } else {
                self.output.push_char(' ');
            }
            self.print_comment(comment);
        }
        self.output.push_char(']');
    }

    fn print_annotations_comments(
        &mut self,
        annotations: &[Annotation<'_>],
        comments: &[Comment<'_>],
    ) {
        for annotation in annotations {
            self.print_annotation(annotation);
            self.newline();
            self.indent();
        }
        for comment in comments {
            self.print_comment(comment);
            self.newline();
            self.indent();
        }
    }

    fn open_container(&mut self, should_break: bool) {
        if should_break {
            self.indent_level += 1;
            self.newline();
        } else if self.config.bracket_spacing {
            self.output.push_char(' ');
        }
    }

    fn close_container(&mut self, should_break: bool, trailing: &[Comment<'_>]) {
        for comment in trailing {
            if should_break {
                self.newline();
                self.indent();
            } else {
                self.output.push_char(' ');
            }
            self.print_comment(comment);
        }
        if should_break {
            self.indent_level -= 1;
            self.newline();
            self.indent();
        } else if self.config.bracket_spacing {
            self.output.push_char(' ');
        }
    }

    fn format_property_key(&mut self, key: &PropertyKey<'_>) {
        match key {
            PropertyKey::String { value, quote, .. } => self.format_string(value, *quote),
            PropertyKey::Identifier { value, .. } => self.output.push_str(value),
        }
    }

    fn format_string(&mut self, value: &str, quote: Quote) {
        let q = if quote == Quote::Double { '"' } else { '\'' };
        self.output.reserve(value.len() + 2);
        self.output.push_char(q);
        self.output.push_str(value);
        self.output.push_char(q);
    }

    fn print_comment(&mut self, comment: &Comment<'_>) {
        self.output.push_str(comment.content);
    }

    fn print_annotation(&mut self, annotation: &Annotation<'_>) {
        self.output.push_char('@');
        self.output.push_str(annotation.name);
        if let Some(value) = annotation.value {
            self.output.push_char('(');
            self.output.push_str(value);
            self.output.push_char(')');
        }
    }

    fn should_break_object(&self, obj: &Object<'_>) -> bool {
        if obj.properties.is_empty() {
            return false;
        }
        if !obj.leading_comments.is_empty() || !obj.trailing_comments.is_empty() {
            return true;
        }
        for prop in &obj.properties {
            if !prop.leading_comments.is_empty() || !prop.trailing_comments.is_empty() {
                return true;
            }
        }
        self.estimate_object_length(obj)
            > self
                .config
                .print_width
                .saturating_sub(self.indent_level * self.config.tab_width)
    }

    fn should_break_array(&self, arr: &Array<'_>) -> bool {
        if arr.elements.is_empty() {
            return false;
        }
        if !arr.leading_comments.is_empty() || !arr.trailing_comments.is_empty() {
            return true;
        }
        for elem in &arr.elements {
            if !elem.leading_comments.is_empty() || !elem.trailing_comments.is_empty() {
                return true;
            }
            if matches!(elem.value, Value::Object(_) | Value::Array(_)) {
                return true;
            }
        }
        self.estimate_array_length(arr)
            > self
                .config
                .print_width
                .saturating_sub(self.indent_level * self.config.tab_width)
    }

    fn estimate_object_length(&self, obj: &Object<'_>) -> usize {
        let mut len = if self.config.bracket_spacing { 4 } else { 2 };
        for (i, prop) in obj.properties.iter().enumerate() {
            len +=
                self.estimate_key_length(&prop.key) + 2 + self.estimate_value_length(&prop.value);
            if i < obj.properties.len() - 1 {
                len += 2;
            }
        }
        len
    }

    fn estimate_array_length(&self, arr: &Array<'_>) -> usize {
        let mut len = 2;
        for (i, elem) in arr.elements.iter().enumerate() {
            len += self.estimate_value_length(&elem.value);
            if i < arr.elements.len() - 1 {
                len += 2;
            }
        }
        len
    }

    fn estimate_value_length(&self, value: &Value<'_>) -> usize {
        match value {
            Value::Object(obj) => self.estimate_object_length(obj.as_ref()),
            Value::Array(arr) => self.estimate_array_length(arr.as_ref()),
            Value::String { value, .. } => value.len() + 2,
            Value::Number { raw, .. } => raw.len(),
            Value::Bool { value, .. } => {
                if *value {
                    4
                } else {
                    5
                }
            }
            Value::Null { .. } => 4,
            Value::Infinity { negative, .. } => {
                if *negative {
                    9
                } else {
                    8
                }
            }
            Value::NaN { .. } => 3,
        }
    }

    fn estimate_key_length(&self, key: &PropertyKey<'_>) -> usize {
        match key {
            PropertyKey::String { value, .. } => value.len() + 2,
            PropertyKey::Identifier { value, .. } => value.len(),
        }
    }

    fn should_add_trailing_comma(&self) -> bool {
        !matches!(
            self.config.trailing_comma,
            crate::config::TrailingComma::None
        )
    }

    fn indent(&mut self) {
        if let Some(cached_indent) = self.indent_cache.get(self.indent_level) {
            self.output.push_str(cached_indent);
        } else {
            for _ in 0..self.indent_level {
                self.output.push_str(&self.base_indent);
            }
        }
    }

    fn newline(&mut self) {
        self.output.push_str(self.config.line_ending());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::{Parser, ParserOptions};
    use bumpalo::Bump;

    #[test]
    fn test_format_simple_object() {
        let bump = Bump::new();
        let input = r#"{"name":"test"}"#;
        let parser = Parser::new(input, &bump, ParserOptions::json()).unwrap();
        let root = parser.parse().unwrap();
        let output = Formatter::new(input.len(), FormatterConfig::default()).format(&root);
        assert!(output.contains("\"name\""));
        assert!(output.contains("\"test\""));
    }

    #[test]
    fn test_format_array() {
        let bump = Bump::new();
        let input = r#"[1,2,3]"#;
        let parser = Parser::new(input, &bump, ParserOptions::json()).unwrap();
        let root = parser.parse().unwrap();
        let output = Formatter::new(input.len(), FormatterConfig::default()).format(&root);
        assert!(output.contains("1"));
        assert!(output.contains("2"));
        assert!(output.contains("3"));
    }

    #[test]
    fn test_check_output_match() {
        let bump = Bump::new();
        let input = "{\"a\":1}";
        let parser = Parser::new(input, &bump, ParserOptions::json()).unwrap();
        let root = parser.parse().unwrap();
        let formatted = Formatter::new(input.len(), FormatterConfig::default()).format(&root);
        let parser = Parser::new(&formatted, &bump, ParserOptions::json()).unwrap();
        let root = parser.parse().unwrap();
        let checker = Formatter::new_check(&formatted, FormatterConfig::default());
        assert!(checker.check(&root));
    }

    #[test]
    fn test_check_output_mismatch() {
        let bump = Bump::new();
        let input = "{\"a\":1}";
        let parser = Parser::new(input, &bump, ParserOptions::json()).unwrap();
        let root = parser.parse().unwrap();
        let checker = Formatter::new_check(input, FormatterConfig::default());
        assert!(!checker.check(&root));
    }
}
