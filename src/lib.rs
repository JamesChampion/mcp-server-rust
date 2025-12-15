//! # MCP Server Library
//!
//! A Rust library for building MCP (Model Context Protocol) servers that expose tools
//! to AI assistants like Claude.
//!
//! ## Quick Start
//!
//! ```rust,no_run
//! use anyhow::Result;
//! use async_trait::async_trait;
//! use mcp_server::{McpServer, Tool};
//! use serde_json::{json, Value};
//!
//! // Define a tool
//! struct EchoTool;
//!
//! #[async_trait]
//! impl Tool for EchoTool {
//!     fn name(&self) -> &str {
//!         "echo"
//!     }
//!
//!     fn description(&self) -> &str {
//!         "Echo back the provided message"
//!     }
//!
//!     fn input_schema(&self) -> Value {
//!         json!({
//!             "type": "object",
//!             "properties": {
//!                 "message": {
//!                     "type": "string",
//!                     "description": "The message to echo"
//!                 }
//!             },
//!             "required": ["message"]
//!         })
//!     }
//!
//!     async fn call(&self, args: Value) -> Result<String> {
//!         let message = args["message"]
//!             .as_str()
//!             .ok_or_else(|| anyhow::anyhow!("Missing message"))?;
//!         Ok(format!("Echo: {}", message))
//!     }
//! }
//!
//! #[tokio::main]
//! async fn main() -> Result<()> {
//!     // Build and run the server
//!     McpServer::builder("echo-server", "0.1.0")
//!         .tool(EchoTool)
//!         .build()
//!         .run_stdio()
//!         .await
//! }
//! ```
//!
//! ## Features
//!
//! - **Simple API**: Builder pattern for easy server configuration
//! - **Type-safe**: Leverages Rust's type system for correctness
//! - **Async**: Built on Tokio for efficient I/O
//! - **Stdio Transport**: Standard input/output communication for MCP protocol
//! - **Tool Registry**: Automatic tool discovery and management
//!
//! ## Architecture
//!
//! The library is organized into several modules:
//!
//! - [`protocol`]: JSON-RPC 2.0 and MCP protocol types
//! - [`server`]: MCP server implementation with builder pattern
//! - [`tools`]: Tool trait and registry for managing tools
//! - [`transport`]: Stdio transport for JSON-RPC communication
//! - [`dsl`]: DSL response formatting utilities

pub mod dsl;
pub mod protocol;
pub mod server;
pub mod tools;
pub mod transport;

pub use dsl::{
    DslBuilder, DslResponse, DslSection, ErrorResponse, FileInfo, FilesResponse, MatchInfo,
    MatchesResponse, MetaResponse, Priority, SymbolInfo, SymbolsResponse,
};
pub use protocol::{JsonRpcError, JsonRpcRequest, JsonRpcResponse};
pub use server::{McpServer, McpServerBuilder};
pub use tools::{Tool, ToolInfo, ToolRegistry};
pub use transport::StdioTransport;
