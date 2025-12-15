# MCP Server Implementation

## Overview

This project implements a complete MCP (Model Context Protocol) server library in Rust with the following components:

## Components

### 1. McpServer
- Main server struct that manages tools and handles requests
- Fields:
  - `name`: Server name
  - `version`: Server version  
  - `registry`: ToolRegistry for managing tools

### 2. McpServerBuilder
- Builder pattern for constructing servers
- API:
  - `new(name, version)` - Create builder with required metadata
  - `tool<T>(tool)` - Register a tool
  - `build()` - Build the server

### 3. run_stdio() Main Loop
The server's main loop implements the following flow:

1. Create StdioTransport
2. Loop:
   - Read message from stdin
   - Handle EOF gracefully (break loop)
   - Dispatch to handler methods:
     - `initialize` → handle_initialize()
     - `tools/list` → handle_list_tools()
     - `tools/call` → handle_call_tool()
     - Unknown methods → return error
   - If request has id, send response
   - If notification (no id), skip response per JSON-RPC spec
   - Handle errors and write error responses

### 4. Handler Methods

#### handle_initialize(request, transport)
- Parses InitializeParams
- Logs client info
- Returns InitializeResult with:
  - protocol_version: "2024-11-05"
  - capabilities: ServerCapabilities with tools support
  - server_info: name and version

#### handle_list_tools(request, transport)
- Returns list of all registered tools
- Each tool includes name, description, and inputSchema

#### handle_call_tool(request, transport)
- Parses CallToolRequest
- Looks up tool by name
- Calls tool with arguments
- Returns CallToolResult with:
  - On success: content with tool output text
  - On error: content with error message and is_error=true

## Dependencies

- tokio: Async runtime with io-std, io-util, sync, macros
- serde/serde_json: Serialization
- anyhow: Error handling
- async-trait: Async trait support
- tracing: Logging

## Usage Example

```rust
use anyhow::Result;
use async_trait::async_trait;
use mcp_server::{McpServer, Tool};
use serde_json::{json, Value};

struct EchoTool;

#[async_trait]
impl Tool for EchoTool {
    fn name(&self) -> &str { "echo" }
    fn description(&self) -> &str { "Echo messages" }
    fn input_schema(&self) -> Value {
        json!({"type": "object", "properties": {"message": {"type": "string"}}})
    }
    async fn call(&self, args: Value) -> Result<String> {
        Ok(format!("Echo: {}", args["message"].as_str().unwrap_or("")))
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    McpServer::builder("echo-server", "1.0.0")
        .tool(EchoTool)
        .build()
        .run_stdio()
        .await
}
```

## Testing

All tests pass:
- Protocol types serialization/deserialization
- Server builder pattern
- Tool registry management
- Request handling logic

## Build

```bash
cargo build --release
cargo test
cargo clippy
```

All builds are clean with no warnings.
