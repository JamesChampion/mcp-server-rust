use anyhow::{Context, Result};
use serde_json::Value;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader, Stdin, Stdout};

use crate::protocol::{JsonRpcError, JsonRpcRequest, JsonRpcResponse};

/// Transport for stdio-based JSON-RPC communication
pub struct StdioTransport {
    stdin: BufReader<Stdin>,
    stdout: Stdout,
}

impl StdioTransport {
    /// Create a new stdio transport
    pub fn new() -> Self {
        Self {
            stdin: BufReader::new(tokio::io::stdin()),
            stdout: tokio::io::stdout(),
        }
    }

    /// Read a JSON-RPC message from stdin
    ///
    /// Messages can be either:
    /// 1. Content-Length header followed by JSON body
    /// 2. Raw JSON (for testing/simple cases)
    pub async fn read_message(&mut self) -> Result<JsonRpcRequest> {
        let mut headers = Vec::new();
        let mut line = String::new();

        // Try to read headers
        loop {
            line.clear();
            let bytes_read = self
                .stdin
                .read_line(&mut line)
                .await
                .context("Failed to read from stdin")?;

            if bytes_read == 0 {
                anyhow::bail!("EOF reached");
            }

            let trimmed = line.trim();

            // Empty line separates headers from body
            if trimmed.is_empty() {
                break;
            }

            // If this looks like JSON, it's a raw JSON message
            if trimmed.starts_with('{') {
                let request: JsonRpcRequest =
                    serde_json::from_str(trimmed).context("Failed to parse JSON-RPC request")?;
                return Ok(request);
            }

            headers.push(trimmed.to_string());
        }

        // Parse Content-Length header
        let content_length = headers
            .iter()
            .find_map(|h| {
                if h.to_lowercase().starts_with("content-length:") {
                    h.split(':').nth(1)?.trim().parse::<usize>().ok()
                } else {
                    None
                }
            })
            .context("Content-Length header not found")?;

        // Read the JSON body
        let mut body = vec![0u8; content_length];
        self.stdin
            .read_exact(&mut body)
            .await
            .context("Failed to read message body")?;

        let request: JsonRpcRequest =
            serde_json::from_slice(&body).context("Failed to parse JSON-RPC request")?;

        Ok(request)
    }

    /// Write a JSON-RPC response to stdout
    /// MCP stdio transport uses newline-delimited JSON (NOT Content-Length headers)
    pub async fn write_message(&mut self, response: &JsonRpcResponse) -> Result<()> {
        let json = serde_json::to_string(response).context("Failed to serialize response")?;

        tracing::debug!("Writing response: {}", json);

        // MCP uses newline-delimited JSON for stdio transport
        self.stdout
            .write_all(json.as_bytes())
            .await
            .context("Failed to write JSON")?;

        // Newline delimiter
        self.stdout
            .write_all(b"\n")
            .await
            .context("Failed to write newline")?;

        self.stdout
            .flush()
            .await
            .context("Failed to flush stdout")?;

        tracing::debug!("Response written and flushed");

        Ok(())
    }

    /// Write an error response
    pub async fn write_error(
        &mut self,
        id: Option<Value>,
        code: i32,
        message: String,
    ) -> Result<()> {
        let response = JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            id,
            result: None,
            error: Some(JsonRpcError {
                code,
                message,
                data: None,
            }),
        };
        self.write_message(&response).await
    }

    /// Write a success response
    pub async fn write_result(&mut self, id: Option<Value>, result: Value) -> Result<()> {
        let response = JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            id,
            result: Some(result),
            error: None,
        };
        self.write_message(&response).await
    }
}

impl Default for StdioTransport {
    fn default() -> Self {
        Self::new()
    }
}
