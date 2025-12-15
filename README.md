# mcp-server

A Rust library for building MCP (Model Context Protocol) servers that expose tools to AI assistants like Claude.

[![Crates.io](https://img.shields.io/crates/v/mcp-server.svg)](https://crates.io/crates/mcp-server)
[![Docs.rs](https://docs.rs/mcp-server/badge.svg)](https://docs.rs/mcp-server/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

## Overview

`mcp-server` provides a simple, ergonomic API for building MCP servers in Rust. It handles JSON-RPC 2.0 protocol details, stdio transport, and tool registry management so you can focus on implementing your tools.

Perfect for integrating Rust services with Claude Desktop, VS Code MCP extensions, and custom MCP clients.

## Features

- **Simple Builder API**: Fluent interface for server configuration
- **Async-first**: Built on Tokio for efficient I/O and concurrent tool execution
- **Type-safe**: Leverages Rust's type system for correctness and ergonomics
- **Stdio Transport**: Standard input/output JSON-RPC communication for seamless integration
- **Tool Registry**: Automatic discovery, validation, and management of tools
- **Full MCP Support**: Implements initialize, tools/list, and tools/call methods
- **Production-ready**: Proper error handling, logging, and protocol compliance

## Quick Start

Add to `Cargo.toml`:

```toml
[dependencies]
mcp-server = "0.1"
tokio = { version = "1", features = ["full"] }
async-trait = "0.1"
serde_json = "1"
anyhow = "1"
```

Create a simple tool:

```rust
use anyhow::Result;
use async_trait::async_trait;
use mcp_server::{McpServer, Tool};
use serde_json::{json, Value};

struct EchoTool;

#[async_trait]
impl Tool for EchoTool {
    fn name(&self) -> &str {
        "echo"
    }

    fn description(&self) -> &str {
        "Echo back the provided message"
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "message": {
                    "type": "string",
                    "description": "The message to echo"
                }
            },
            "required": ["message"]
        })
    }

    async fn call(&self, args: Value) -> Result<String> {
        let message = args["message"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("Missing message"))?;
        Ok(format!("Echo: {}", message))
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    McpServer::builder("my-server", "0.1.0")
        .tool(EchoTool)
        .build()
        .run_stdio()
        .await
}
```

Run it:

```bash
cargo run
```

Test with a JSON-RPC message:

```json
{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"echo","arguments":{"message":"Hello!"}}}
```

## API Reference

### McpServer

Main server struct for handling MCP protocol and tool execution.

```rust
pub struct McpServer;

impl McpServer {
    /// Create a new server builder
    pub fn builder(name: impl Into<String>, version: impl Into<String>) -> McpServerBuilder;

    /// Run the server with stdio transport
    pub async fn run_stdio(self) -> Result<()>;
}
```

### McpServerBuilder

Builder pattern for configuring and creating an MCP server.

```rust
pub struct McpServerBuilder;

impl McpServerBuilder {
    /// Create a new builder with server metadata
    pub fn new(name: impl Into<String>, version: impl Into<String>) -> Self;

    /// Register a tool with the server
    pub fn tool<T: Tool + 'static>(self, tool: T) -> Self;

    /// Build the configured server
    pub fn build(self) -> McpServer;
}
```

### Tool Trait

Implement this trait to create custom tools.

```rust
#[async_trait]
pub trait Tool: Send + Sync {
    /// Get the tool name
    fn name(&self) -> &str;

    /// Get the tool description
    fn description(&self) -> &str;

    /// Get the JSON Schema for input validation
    fn input_schema(&self) -> Value;

    /// Execute the tool with given arguments
    async fn call(&self, args: Value) -> Result<String>;

    /// Whether this tool can modify state (vs read-only)
    fn can_edit(&self) -> bool {
        false
    }
}
```

### ToolRegistry

Manages the collection of registered tools.

```rust
pub struct ToolRegistry;

impl ToolRegistry {
    /// Create a new tool registry
    pub fn new() -> Self;

    /// Register a tool
    pub fn register<T: Tool + 'static>(&mut self, tool: T);

    /// Get a tool by name
    pub fn get(&self, name: &str) -> Option<&Arc<dyn Tool>>;

    /// List all registered tools
    pub fn list(&self) -> Vec<ToolInfo>;

    /// Get the number of registered tools
    pub fn count(&self) -> usize;
}
```

### Protocol Types

```rust
/// JSON-RPC 2.0 request
pub struct JsonRpcRequest {
    pub jsonrpc: String,
    pub id: Option<Value>,
    pub method: String,
    pub params: Option<Value>,
}

/// JSON-RPC 2.0 response
pub struct JsonRpcResponse {
    pub jsonrpc: String,
    pub id: Option<Value>,
    pub result: Option<Value>,
    pub error: Option<JsonRpcError>,
}

/// Tool information for listing
pub struct ToolInfo {
    pub name: String,
    pub description: String,
    pub input_schema: Value,
}
```

## Examples

### Echo Server

Complete working example in `examples/echo_server.rs`:

```bash
cargo run --example echo_server
```

### Basic Tool

Minimal example showing tool implementation in `examples/basic_tool.rs`:

```bash
cargo run --example basic_tool
```

## MCP Protocol

The server implements MCP protocol version `2024-11-05` with three core methods:

### initialize

Handshake with capability negotiation.

**Request:**
```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "initialize",
  "params": {
    "protocolVersion": "2024-11-05",
    "clientInfo": {
      "name": "my-client",
      "version": "1.0.0"
    },
    "capabilities": {}
  }
}
```

**Response:**
```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "result": {
    "protocolVersion": "2024-11-05",
    "capabilities": {
      "tools": {
        "listChanged": false
      }
    },
    "serverInfo": {
      "name": "my-server",
      "version": "0.1.0"
    }
  }
}
```

### tools/list

List all available tools.

**Request:**
```json
{
  "jsonrpc": "2.0",
  "id": 2,
  "method": "tools/list"
}
```

**Response:**
```json
{
  "jsonrpc": "2.0",
  "id": 2,
  "result": {
    "tools": [
      {
        "name": "echo",
        "description": "Echo back the provided message",
        "inputSchema": {
          "type": "object",
          "properties": {
            "message": {
              "type": "string"
            }
          }
        }
      }
    ]
  }
}
```

### tools/call

Execute a tool with arguments.

**Request:**
```json
{
  "jsonrpc": "2.0",
  "id": 3,
  "method": "tools/call",
  "params": {
    "name": "echo",
    "arguments": {
      "message": "Hello, MCP!"
    }
  }
}
```

**Response:**
```json
{
  "jsonrpc": "2.0",
  "id": 3,
  "result": {
    "content": [
      {
        "type": "text",
        "text": "Echo: Hello, MCP!"
      }
    ]
  }
}
```

## Transport

The server communicates via stdio using the JSON-RPC 2.0 protocol. It supports both:

- **Content-Length headers** (preferred for production): Follows LSP specification with `Content-Length: <bytes>` header followed by blank line and JSON body
- **Raw JSON** (simple cases): Single-line JSON messages for easy testing

## Configuration

Configure logging via `RUST_LOG` environment variable:

```bash
# Error level (default)
./server

# Info level
RUST_LOG=info ./server

# Debug level with module filtering
RUST_LOG=debug,tokio=info ./server
```

## Architecture

```
mcp-server/
├── src/
│   ├── lib.rs              # Public API and module exports
│   ├── protocol.rs         # MCP and JSON-RPC 2.0 types
│   ├── server.rs           # McpServer and builder implementation
│   ├── tools.rs            # Tool trait and registry
│   └── transport.rs        # Stdio JSON-RPC transport
├── examples/
│   ├── echo_server.rs      # Echo tool example
│   └── basic_tool.rs       # Minimal tool example
└── tests/
    └── integration.rs      # Integration tests
```

## Dependencies

| Crate | Purpose |
|-------|---------|
| `tokio` | Async runtime and I/O |
| `serde` / `serde_json` | JSON serialization and protocol types |
| `anyhow` | Error handling |
| `async-trait` | Async trait support |
| `tracing` | Structured logging |

## Integration

### Claude Desktop

Add to `~/Library/Application Support/Claude/claude_desktop_config.json` (macOS):

```json
{
  "mcpServers": {
    "myserver": {
      "command": "/path/to/my-server-binary",
      "env": {
        "RUST_LOG": "info"
      }
    }
  }
}
```

### VS Code MCP Extension

Configure in `.vscode/extensions.json` or extension settings:

```json
{
  "mcp.servers": {
    "myserver": {
      "command": "/path/to/my-server-binary",
      "args": [],
      "env": {
        "RUST_LOG": "info"
      }
    }
  }
}
```

### Custom Clients

Any JSON-RPC 2.0 client can interact with the server via stdio:

```bash
# Start server in background
./my-server &
server_pid=$!

# Send JSON-RPC request
echo '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"client","version":"1.0.0"}}}' | ./my-server

# Kill server
kill $server_pid
```

## Building

```bash
cargo build --release
```

Binary will be at `target/release/my-server` (replace with your package name).

## License

MIT

## Contributing

Contributions welcome! Please ensure:

- Code follows Rust style guidelines
- All tests pass: `cargo test`
- Documentation is updated
- Examples demonstrate new features
