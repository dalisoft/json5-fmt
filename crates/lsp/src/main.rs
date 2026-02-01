use json5_fmt_core::{format, FormatOptions};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use tower_lsp::jsonrpc::Result;
use tower_lsp::lsp_types::*;
use tower_lsp::{Client, LanguageServer, LspService, Server};

#[derive(Debug, Deserialize, Serialize)]
struct Json5FmtConfig {
    #[serde(default)]
    enable: bool,
}

impl Default for Json5FmtConfig {
    fn default() -> Self {
        Self { enable: true }
    }
}

struct Json5FmtLsp {
    client: Client,
    #[allow(dead_code)]
    config: tokio::sync::RwLock<Json5FmtConfig>,
    document_map: tokio::sync::RwLock<HashMap<Url, String>>,
    workspace_configs: tokio::sync::RwLock<HashMap<PathBuf, FormatOptions>>,
}

impl Json5FmtLsp {
    fn new(client: Client) -> Self {
        Self {
            client,
            config: tokio::sync::RwLock::new(Json5FmtConfig::default()),
            document_map: tokio::sync::RwLock::new(HashMap::new()),
            workspace_configs: tokio::sync::RwLock::new(HashMap::new()),
        }
    }

    async fn format_document(&self, uri: &Url) -> Result<Option<Vec<TextEdit>>> {
        let document_map = self.document_map.read().await;
        let text = match document_map.get(uri) {
            Some(text) => text,
            None => {
                self.client
                    .log_message(MessageType::ERROR, "Document not found")
                    .await;
                return Ok(None);
            }
        };

        // Detect format from file extension with config caching
        let path = uri.to_file_path().ok();
        let opts = match path.as_ref() {
            Some(p) => {
                // Check cache first
                let workspace_configs = self.workspace_configs.read().await;
                if let Some(cached_opts) = workspace_configs.get(p) {
                    cached_opts.clone()
                } else {
                    // Load from file and cache
                    drop(workspace_configs);
                    let opts = FormatOptions::from_path(p);
                    let mut workspace_configs = self.workspace_configs.write().await;
                    workspace_configs.insert(p.clone(), opts.clone());
                    opts
                }
            }
            None => FormatOptions::default(),
        };

        // Format the document
        let formatted = format(text, Some(opts)).map_err(|e| e.to_string());

        match formatted {
            Ok(formatted) => {
                if formatted == *text {
                    // Already formatted
                    Ok(None)
                } else {
                    // Calculate text edit to replace entire document
                    let line_count = text.lines().count() as u32;
                    let last_line = text.lines().last().unwrap_or("");
                    let last_char = last_line.chars().count() as u32;

                    Ok(Some(vec![TextEdit {
                        range: Range {
                            start: Position {
                                line: 0,
                                character: 0,
                            },
                            end: Position {
                                line: line_count.saturating_sub(1),
                                character: last_char,
                            },
                        },
                        new_text: formatted,
                    }]))
                }
            }
            Err(e) => {
                self.client
                    .log_message(MessageType::ERROR, format!("Formatting error: {}", e))
                    .await;
                Ok(None)
            }
        }
    }
}

#[tower_lsp::async_trait]
impl LanguageServer for Json5FmtLsp {
    async fn initialize(&self, _: InitializeParams) -> Result<InitializeResult> {
        Ok(InitializeResult {
            server_info: Some(ServerInfo {
                name: "json5-fmt-lsp".to_string(),
                version: Some(env!("CARGO_PKG_VERSION").to_string()),
            }),
            capabilities: ServerCapabilities {
                text_document_sync: Some(TextDocumentSyncCapability::Kind(
                    TextDocumentSyncKind::INCREMENTAL,
                )),
                document_formatting_provider: Some(OneOf::Left(true)),
                document_range_formatting_provider: Some(OneOf::Left(true)),
                ..Default::default()
            },
        })
    }

    async fn initialized(&self, _: InitializedParams) {
        self.client
            .log_message(MessageType::INFO, "json5-fmt LSP server initialized")
            .await;
    }

    async fn shutdown(&self) -> Result<()> {
        Ok(())
    }

    async fn did_open(&self, params: DidOpenTextDocumentParams) {
        let uri = params.text_document.uri;
        let text = params.text_document.text;

        self.client
            .log_message(MessageType::INFO, format!("Document opened: {}", uri))
            .await;

        let mut document_map = self.document_map.write().await;
        document_map.insert(uri, text);
    }

    async fn did_change(&self, params: DidChangeTextDocumentParams) {
        let uri = params.text_document.uri;

        let mut document_map = self.document_map.write().await;
        let text = document_map.entry(uri.clone()).or_insert_with(String::new);

        for change in params.content_changes {
            if let Some(range) = change.range {
                // Incremental change: apply the edit using UTF-16 positions.
                let line_starts = line_start_indices(text);
                let start = position_to_offset(text, &line_starts, range.start);
                let end = position_to_offset(text, &line_starts, range.end);
                if start <= end && end <= text.len() {
                    text.replace_range(start..end, &change.text);
                }
            } else {
                // Full document sync fallback
                *text = change.text;
            }
        }
    }

    async fn did_close(&self, params: DidCloseTextDocumentParams) {
        let uri = params.text_document.uri;

        self.client
            .log_message(MessageType::INFO, format!("Document closed: {}", uri))
            .await;

        let mut document_map = self.document_map.write().await;
        document_map.remove(&uri);
    }

    async fn formatting(&self, params: DocumentFormattingParams) -> Result<Option<Vec<TextEdit>>> {
        self.client
            .log_message(
                MessageType::INFO,
                format!("Formatting document: {}", params.text_document.uri),
            )
            .await;

        self.format_document(&params.text_document.uri).await
    }

    async fn range_formatting(
        &self,
        params: DocumentRangeFormattingParams,
    ) -> Result<Option<Vec<TextEdit>>> {
        // For now, format the entire document
        // TODO: Implement true range formatting
        self.client
            .log_message(
                MessageType::INFO,
                format!("Range formatting document: {}", params.text_document.uri),
            )
            .await;

        self.format_document(&params.text_document.uri).await
    }
}

#[tokio::main]
async fn main() {
    let stdin = tokio::io::stdin();
    let stdout = tokio::io::stdout();

    let (service, socket) = LspService::new(Json5FmtLsp::new);
    Server::new(stdin, stdout, socket).serve(service).await;
}

fn line_start_indices(text: &str) -> Vec<usize> {
    let mut starts = Vec::with_capacity(text.lines().count().saturating_add(1));
    starts.push(0);
    for (i, b) in text.as_bytes().iter().enumerate() {
        if *b == b'\n' {
            starts.push(i + 1);
        }
    }
    starts
}

fn position_to_offset(text: &str, line_starts: &[usize], pos: Position) -> usize {
    let line = pos.line as usize;
    if line >= line_starts.len() {
        return text.len();
    }
    let line_start = line_starts[line];
    let mut line_end = if line + 1 < line_starts.len() {
        line_starts[line + 1]
    } else {
        text.len()
    };

    // Exclude line terminators from the range used for UTF-16 indexing.
    if line_end > line_start && text.as_bytes()[line_end - 1] == b'\n' {
        line_end -= 1;
        if line_end > line_start && text.as_bytes()[line_end - 1] == b'\r' {
            line_end -= 1;
        }
    }

    let line_text = &text[line_start..line_end];
    let target_units = pos.character as usize;
    let mut utf16_units = 0;
    for (byte_idx, ch) in line_text.char_indices() {
        if utf16_units >= target_units {
            return line_start + byte_idx;
        }
        utf16_units += ch.len_utf16();
    }
    line_start + line_text.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_line_start_indices() {
        let starts = line_start_indices("a\nb\r\nc");
        assert_eq!(starts, vec![0, 2, 5]);
    }

    #[test]
    fn test_position_to_offset_ascii() {
        let text = "abc\ndef";
        let starts = line_start_indices(text);
        assert_eq!(position_to_offset(text, &starts, Position::new(0, 2)), 2);
        assert_eq!(position_to_offset(text, &starts, Position::new(1, 1)), 5);
    }

    #[test]
    fn test_position_to_offset_utf16() {
        let text = "a😀b";
        let starts = line_start_indices(text);
        // UTF-16 positions: a(1), 😀(2), b(1)
        assert_eq!(position_to_offset(text, &starts, Position::new(0, 1)), 1);
        assert_eq!(
            position_to_offset(text, &starts, Position::new(0, 2)),
            "a😀".len()
        );
    }
}
