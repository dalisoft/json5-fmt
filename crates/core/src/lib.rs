pub mod ast;
pub mod config;
pub mod error;
pub mod formatter;
pub mod lexer;
pub mod parser;

use bumpalo::Bump;
use config::FormatterConfig;
use error::Result;
use formatter::{CheckOutput, Formatter, Output};
use std::path::Path;

// Re-export commonly used types
pub use config::OutputFormat;
pub use parser::ParserOptions;

/// Format JSON/JSON5/JSONC/JSONA source code
pub fn format(source: &str, options: Option<FormatOptions>) -> Result<String> {
    let opts = options.unwrap_or_default();

    // Create arena allocator
    let bump = Bump::new();

    // Parse source
    let parser = parser::Parser::new(source, &bump, opts.parser_options)?;
    let root = parser.parse()?;

    // Format
    let formatter = Formatter::new(source.len(), opts.formatter_config);
    Ok(formatter.format(&root))
}

/// Format JSON/JSON5/JSONC/JSONA source code into a custom output sink.
pub fn format_with_output<O: Output>(
    source: &str,
    options: Option<FormatOptions>,
    output: O,
) -> Result<O> {
    let opts = options.unwrap_or_default();

    let bump = Bump::new();

    let parser = parser::Parser::new(source, &bump, opts.parser_options)?;
    let root = parser.parse()?;

    let formatter = Formatter::with_output(output, opts.formatter_config);
    Ok(formatter.finish(&root))
}

/// Check if source is already formatted correctly
pub fn check(source: &str, options: Option<FormatOptions>) -> Result<bool> {
    let opts = options.unwrap_or_default();

    let bump = Bump::new();

    let parser = parser::Parser::new(source, &bump, opts.parser_options)?;
    let root = parser.parse()?;

    let checker = Formatter::<CheckOutput<'_>>::new_check(source, opts.formatter_config);
    Ok(checker.check(&root))
}

/// Options for formatting
#[derive(Debug, Clone)]
pub struct FormatOptions {
    pub parser_options: ParserOptions,
    pub formatter_config: FormatterConfig,
}

impl Default for FormatOptions {
    fn default() -> Self {
        Self {
            parser_options: ParserOptions::json5(),
            formatter_config: FormatterConfig::default(),
        }
    }
}

impl FormatOptions {
    /// Create options from file path (auto-detect format)
    pub fn from_path(path: &Path) -> Self {
        let parser_options = ParserOptions::detect_from_extension(path.to_str().unwrap_or(""));

        let formatter_config = FormatterConfig::from_file(path.parent().unwrap_or(Path::new(".")));

        Self {
            parser_options,
            formatter_config,
        }
    }

    /// Create options for strict JSON
    pub fn json() -> Self {
        Self {
            parser_options: ParserOptions::json(),
            formatter_config: FormatterConfig::default(),
        }
    }

    /// Create options for JSONC (JSON with Comments)
    pub fn jsonc() -> Self {
        Self {
            parser_options: ParserOptions::jsonc(),
            formatter_config: FormatterConfig::default(),
        }
    }

    /// Create options for JSON5
    pub fn json5() -> Self {
        Self {
            parser_options: ParserOptions::json5(),
            formatter_config: FormatterConfig::default(),
        }
    }

    /// Create options for JSONA (JSON5 + Annotations)
    pub fn jsona() -> Self {
        Self {
            parser_options: ParserOptions::jsona(),
            formatter_config: FormatterConfig::default(),
        }
    }

    /// Set formatter configuration
    pub fn with_config(mut self, config: FormatterConfig) -> Self {
        self.formatter_config = config;
        self
    }

    /// Set print width
    pub fn with_print_width(mut self, width: usize) -> Self {
        self.formatter_config.print_width = width;
        self
    }

    /// Set tab width
    pub fn with_tab_width(mut self, width: usize) -> Self {
        self.formatter_config.tab_width = width;
        self
    }

    /// Set whether to use tabs
    pub fn with_use_tabs(mut self, use_tabs: bool) -> Self {
        self.formatter_config.use_tabs = use_tabs;
        self
    }

    /// Set trailing comma option
    pub fn with_trailing_comma(mut self, trailing_comma: config::TrailingComma) -> Self {
        self.formatter_config.trailing_comma = trailing_comma;
        self
    }

    /// Set output format
    pub fn with_output_format(mut self, output_format: config::OutputFormat) -> Self {
        self.formatter_config.output_format = output_format;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_json() {
        let input = r#"{"name":"test","value":123}"#;
        let result = format(input, Some(FormatOptions::json())).unwrap();
        assert!(result.contains("\"name\""));
        assert!(result.contains("\"test\""));
    }

    #[test]
    fn test_format_json5() {
        let input = r#"{name:'test',value:123,}"#;
        let result = format(input, Some(FormatOptions::json5())).unwrap();
        assert!(result.contains("name"));
        assert!(result.contains("'test'"));
    }

    #[test]
    fn test_check_formatted() {
        let input = r#"{
  "name": "test"
}
"#;
        let formatted = format(input, Some(FormatOptions::json())).unwrap();
        let is_formatted = check(&formatted, Some(FormatOptions::json())).unwrap();
        assert!(is_formatted);
    }

    #[test]
    fn test_format_with_comments() {
        let input = r#"{
  // This is a comment
  "name": "test"
}
"#;
        let result = format(input, Some(FormatOptions::jsonc())).unwrap();
        assert!(result.contains("comment"));
        assert!(result.contains("name"));
    }

    #[test]
    fn test_format_array() {
        let input = r#"[1,2,3,4,5]"#;
        let result = format(input, Some(FormatOptions::json())).unwrap();
        assert!(result.contains("1"));
        assert!(result.contains("5"));
    }
}
