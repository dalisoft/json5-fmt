use json5_fmt_core::{check, format, FormatOptions, ParserOptions};
use napi::bindgen_prelude::*;
use napi_derive::napi;

#[napi(object)]
pub struct JsOptions {
    pub parser_mode: Option<String>,
    pub print_width: Option<u32>,
    pub tab_width: Option<u32>,
    pub use_tabs: Option<bool>,
}

impl JsOptions {
    fn to_opts(&self) -> FormatOptions {
        let parser = match self.parser_mode.as_deref() {
            Some("json") => ParserOptions::json(),
            Some("jsonc") => ParserOptions::jsonc(),
            Some("jsona") => ParserOptions::jsona(),
            _ => ParserOptions::json5(),
        };

        let mut opts = FormatOptions {
            parser_options: parser,
            formatter_config: Default::default(),
        };

        if let Some(w) = self.print_width {
            opts.formatter_config.print_width = w as usize;
        }
        if let Some(t) = self.tab_width {
            opts.formatter_config.tab_width = t as usize;
        }
        if let Some(u) = self.use_tabs {
            opts.formatter_config.use_tabs = u;
        }

        opts
    }
}

#[napi]
pub fn format_sync(input: String, opts: Option<JsOptions>) -> Result<String> {
    let o = opts.map(|x| x.to_opts()).unwrap_or_default();
    format(&input, Some(o)).map_err(|e| Error::from_reason(e.to_string()))
}

#[napi]
pub fn check_sync(input: String, opts: Option<JsOptions>) -> Result<bool> {
    let o = opts.map(|x| x.to_opts()).unwrap_or_default();
    check(&input, Some(o)).map_err(|e| Error::from_reason(e.to_string()))
}

#[napi]
pub fn format_json(input: String) -> Result<String> {
    format(&input, Some(FormatOptions::json())).map_err(|e| Error::from_reason(e.to_string()))
}

#[napi]
pub fn format_json5(input: String) -> Result<String> {
    format(&input, Some(FormatOptions::json5())).map_err(|e| Error::from_reason(e.to_string()))
}
