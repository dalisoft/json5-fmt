use std::path::Path;
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq)]
pub enum TrailingComma {
    None,
    Es5,
    All,
}

/// Output format for formatting
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OutputFormat {
    /// Preserve original format (JSON5, JSONC, etc.)
    #[default]
    Preserve,
    /// Convert to strict JSON
    Json,
    /// Convert to JSON5
    Json5,
    /// Convert to JSONC (JSON with comments)
    Jsonc,
}

impl FromStr for OutputFormat {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "preserve" => Ok(OutputFormat::Preserve),
            "json" => Ok(OutputFormat::Json),
            "json5" => Ok(OutputFormat::Json5),
            "jsonc" => Ok(OutputFormat::Jsonc),
            _ => Err(format!(
                "Invalid output format: {}. Valid options: preserve, json, json5, jsonc",
                s
            )),
        }
    }
}

impl std::fmt::Display for OutputFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OutputFormat::Preserve => write!(f, "preserve"),
            OutputFormat::Json => write!(f, "json"),
            OutputFormat::Json5 => write!(f, "json5"),
            OutputFormat::Jsonc => write!(f, "jsonc"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum EndOfLine {
    Lf,
    Crlf,
    Auto,
}

#[derive(Debug, Clone)]
pub struct FormatterConfig {
    pub print_width: usize,
    pub tab_width: usize,
    pub use_tabs: bool,
    pub trailing_comma: TrailingComma,
    pub bracket_spacing: bool,
    pub end_of_line: EndOfLine,
    pub output_format: OutputFormat,
}

impl Default for FormatterConfig {
    fn default() -> Self {
        Self {
            print_width: 80,
            tab_width: 2,
            use_tabs: false,
            trailing_comma: TrailingComma::None,
            bracket_spacing: true,
            end_of_line: EndOfLine::Lf,
            output_format: OutputFormat::Preserve,
        }
    }
}

impl FormatterConfig {
    pub fn from_file(path: &Path) -> Self {
        Self::from_dir(path).unwrap_or_default()
    }

    pub fn from_dir(path: &Path) -> Option<Self> {
        let config_paths = [
            path.join(".prettierrc"),
            path.join(".prettier.json"),
            path.join("prettier.json"),
            path.join(".json5-fmt.json"),
        ];

        for config_path in &config_paths {
            if config_path.exists() {
                if let Ok(content) = std::fs::read_to_string(config_path) {
                    if let Some(config) = Self::parse_config(&content) {
                        return Some(config);
                    }
                }
            }
        }

        None
    }

    pub fn from_explicit_path(path: &Path) -> std::io::Result<Self> {
        let content = std::fs::read_to_string(path)?;
        Ok(Self::parse_config(&content).unwrap_or_default())
    }

    fn parse_config(content: &str) -> Option<Self> {
        // Simple JSON parsing for config
        let mut config = Self::default();

        if let Some(print_width) = Self::extract_number(content, "printWidth") {
            config.print_width = print_width;
        }
        if let Some(tab_width) = Self::extract_number(content, "tabWidth") {
            config.tab_width = tab_width;
        }
        if let Some(use_tabs) = Self::extract_bool(content, "useTabs") {
            config.use_tabs = use_tabs;
        }
        if let Some(bracket_spacing) = Self::extract_bool(content, "bracketSpacing") {
            config.bracket_spacing = bracket_spacing;
        }
        if let Some(trailing_comma) = Self::extract_string(content, "trailingComma") {
            config.trailing_comma = match trailing_comma.as_str() {
                "none" => TrailingComma::None,
                "es5" => TrailingComma::Es5,
                "all" => TrailingComma::All,
                _ => TrailingComma::None,
            };
        }
        if let Some(end_of_line) = Self::extract_string(content, "endOfLine") {
            config.end_of_line = match end_of_line.as_str() {
                "lf" => EndOfLine::Lf,
                "crlf" => EndOfLine::Crlf,
                "auto" => EndOfLine::Auto,
                _ => EndOfLine::Lf,
            };
        }

        Some(config)
    }

    fn extract_number(content: &str, key: &str) -> Option<usize> {
        let pattern = format!("\"{}\"", key);
        if let Some(pos) = content.find(&pattern) {
            let rest = &content[pos + pattern.len()..];
            if let Some(colon_pos) = rest.find(':') {
                let value_start = &rest[colon_pos + 1..];
                let trimmed = value_start.trim_start();
                let num_str: String = trimmed.chars().take_while(|c| c.is_ascii_digit()).collect();
                return num_str.parse().ok();
            }
        }
        None
    }

    fn extract_bool(content: &str, key: &str) -> Option<bool> {
        let pattern = format!("\"{}\"", key);
        if let Some(pos) = content.find(&pattern) {
            let rest = &content[pos + pattern.len()..];
            if let Some(colon_pos) = rest.find(':') {
                let value_start = &rest[colon_pos + 1..];
                let trimmed = value_start.trim_start();
                if trimmed.starts_with("true") {
                    return Some(true);
                } else if trimmed.starts_with("false") {
                    return Some(false);
                }
            }
        }
        None
    }

    fn extract_string(content: &str, key: &str) -> Option<String> {
        let pattern = format!("\"{}\"", key);
        if let Some(pos) = content.find(&pattern) {
            let rest = &content[pos + pattern.len()..];
            if let Some(colon_pos) = rest.find(':') {
                let value_start = &rest[colon_pos + 1..];
                let trimmed = value_start.trim_start();
                if let Some(stripped) = trimmed.strip_prefix('"') {
                    if let Some(end_quote) = stripped.find('"') {
                        return Some(stripped[..end_quote].to_string());
                    }
                }
            }
        }
        None
    }

    pub fn indent_str(&self) -> String {
        if self.use_tabs {
            "\t".to_string()
        } else {
            " ".repeat(self.tab_width)
        }
    }

    pub fn line_ending(&self) -> &str {
        match self.end_of_line {
            EndOfLine::Lf => "\n",
            EndOfLine::Crlf => "\r\n",
            EndOfLine::Auto => {
                #[cfg(target_os = "windows")]
                return "\r\n";
                #[cfg(not(target_os = "windows"))]
                return "\n";
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn make_temp_dir(suffix: &str) -> std::path::PathBuf {
        let base = std::env::temp_dir().join(format!(
            "json5_fmt_config_test_{}_{}",
            suffix,
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        base
    }

    #[test]
    fn loads_prettier_json_config() {
        let dir = make_temp_dir("prettier_json");
        let path = dir.join(".prettier.json");
        fs::write(
            &path,
            r#"{"printWidth":100,"tabWidth":4,"useTabs":true,"bracketSpacing":false,"trailingComma":"all","endOfLine":"crlf"}"#,
        )
        .unwrap();

        let cfg = FormatterConfig::from_file(&dir);
        assert_eq!(cfg.print_width, 100);
        assert_eq!(cfg.tab_width, 4);
        assert!(cfg.use_tabs);
        assert!(!cfg.bracket_spacing);
        assert_eq!(cfg.trailing_comma, TrailingComma::All);
        assert_eq!(cfg.end_of_line, EndOfLine::Crlf);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn loads_json5_fmt_config() {
        let dir = make_temp_dir("json5_fmt");
        let path = dir.join(".json5-fmt.json");
        fs::write(&path, r#"{"printWidth":120,"tabWidth":2}"#).unwrap();

        let cfg = FormatterConfig::from_file(&dir);
        assert_eq!(cfg.print_width, 120);
        assert_eq!(cfg.tab_width, 2);
        assert!(!cfg.use_tabs);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn from_dir_returns_none_when_missing() {
        let dir = make_temp_dir("missing");
        let cfg = FormatterConfig::from_dir(&dir);
        assert!(cfg.is_none());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn loads_explicit_config_path() {
        let dir = make_temp_dir("explicit");
        let path = dir.join("config.json");
        fs::write(&path, r#"{"printWidth":60,"useTabs":true}"#).unwrap();

        let cfg = FormatterConfig::from_explicit_path(&path).unwrap();
        assert_eq!(cfg.print_width, 60);
        assert!(cfg.use_tabs);

        let _ = fs::remove_dir_all(&dir);
    }
}
