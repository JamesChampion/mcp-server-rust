//! Echo Server Example
//!
//! A complete working example of an MCP server that implements an echo tool.
//!
//! The echo tool takes a message and returns it prefixed with "Echo: ".
//!
//! ## Running
//!
//! ```bash
//! cargo run --example echo_server
//! ```
//!
//! ## Testing with JSON-RPC
//!
//! You can test the server by sending JSON-RPC messages via stdin.
//!
//! ### Initialize the server
//! ```json
//! {"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"test-client","version":"1.0.0"}}}
//! ```
//!
//! ### List available tools
//! ```json
//! {"jsonrpc":"2.0","id":2,"method":"tools/list"}
//! ```
//!
//! ### Call the echo tool
//! ```json
//! {"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"echo","arguments":{"message":"Hello, MCP!"}}}
//! ```

use anyhow::Result;
use async_trait::async_trait;
use mcp_server::{McpServer, Tool};
use serde_json::{json, Value};

/// Echo tool that returns the input message prefixed with "Echo: "
struct EchoTool;

#[async_trait]
impl Tool for EchoTool {
    fn name(&self) -> &str {
        "echo"
    }

    fn description(&self) -> &str {
        "Echo back the provided message with an 'Echo: ' prefix"
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "message": {
                    "type": "string",
                    "description": "The message to echo back"
                }
            },
            "required": ["message"]
        })
    }

    async fn call(&self, args: Value) -> Result<String> {
        let message = args["message"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'message' field"))?;

        Ok(format!("Echo: {}", message))
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing for debugging
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    // Build and run the MCP server
    McpServer::builder("echo-server", "0.1.0")
        .tool(EchoTool)
        .build()
        .run_stdio()
        .await
}
