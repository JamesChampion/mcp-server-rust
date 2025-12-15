//! MCP server implementation with builder pattern

use anyhow::{Context, Result};
use tracing::{debug, error, info};

use crate::protocol::{
    CallToolRequest, CallToolResult, InitializeParams, InitializeResult, JsonRpcRequest,
    ListToolsResult, ServerCapabilities, ServerInfo, ToolContent, ToolsCapability,
};
use crate::tools::{Tool, ToolRegistry};
use crate::transport::StdioTransport;

/// MCP server builder for configuring and creating an MCP server
pub struct McpServerBuilder {
    name: String,
    version: String,
    registry: ToolRegistry,
}

impl McpServerBuilder {
    /// Create a new server builder with required metadata
    pub fn new(name: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            version: version.into(),
            registry: ToolRegistry::new(),
        }
    }

    /// Register a tool with the server
    pub fn tool<T: Tool + 'static>(mut self, tool: T) -> Self {
        self.registry.register(tool);
        self
    }

    /// Build the MCP server
    pub fn build(self) -> McpServer {
        McpServer {
            name: self.name,
            version: self.version,
            registry: self.registry,
        }
    }
}

/// MCP server that handles JSON-RPC protocol and tool execution
pub struct McpServer {
    name: String,
    version: String,
    registry: ToolRegistry,
}

impl McpServer {
    /// Create a new server builder
    pub fn builder(name: impl Into<String>, version: impl Into<String>) -> McpServerBuilder {
        McpServerBuilder::new(name, version)
    }

    /// Run the server with stdio transport
    pub async fn run_stdio(self) -> Result<()> {
        info!("Starting MCP server: {} v{}", self.name, self.version);
        info!("Registered {} tools", self.registry.count());

        let mut transport = StdioTransport::new();

        loop {
            match transport.read_message().await {
                Ok(request) => {
                    debug!("Received request: {:?}", request);

                    if let Err(e) = self.handle_request(&request, &mut transport).await {
                        error!("Error handling request: {}", e);
                        let _ = transport
                            .write_error(request.id.clone(), -32603, e.to_string())
                            .await;
                    }
                }
                Err(e) => {
                    if e.to_string().contains("EOF") {
                        info!("Client disconnected");
                        break;
                    }
                    error!("Error reading message: {}", e);
                    break;
                }
            }
        }

        Ok(())
    }

    /// Handle a JSON-RPC request
    async fn handle_request(
        &self,
        request: &JsonRpcRequest,
        transport: &mut StdioTransport,
    ) -> Result<()> {
        match request.method.as_str() {
            "initialize" => self.handle_initialize(request, transport).await,
            "tools/list" => self.handle_list_tools(request, transport).await,
            "tools/call" => self.handle_call_tool(request, transport).await,
            method => {
                transport
                    .write_error(
                        request.id.clone(),
                        -32601,
                        format!("Method not found: {}", method),
                    )
                    .await?;
                Ok(())
            }
        }
    }

    /// Handle initialize request
    async fn handle_initialize(
        &self,
        request: &JsonRpcRequest,
        transport: &mut StdioTransport,
    ) -> Result<()> {
        let params: InitializeParams = if let Some(ref p) = request.params {
            serde_json::from_value(p.clone()).context("Invalid initialize params")?
        } else {
            return Err(anyhow::anyhow!("Missing initialize params"));
        };

        if let Some(ref client_info) = params.client_info {
            info!(
                "Client: {} {}",
                client_info.name,
                client_info.version.as_deref().unwrap_or("unknown")
            );
        }

        let result = InitializeResult {
            protocol_version: "2024-11-05".to_string(),
            capabilities: ServerCapabilities {
                tools: ToolsCapability {
                    list_changed: Some(false),
                },
            },
            server_info: ServerInfo {
                name: self.name.clone(),
                version: self.version.clone(),
            },
        };

        let result_value = serde_json::to_value(result).context("Failed to serialize result")?;
        transport
            .write_result(request.id.clone(), result_value)
            .await
    }

    /// Handle tools/list request
    async fn handle_list_tools(
        &self,
        request: &JsonRpcRequest,
        transport: &mut StdioTransport,
    ) -> Result<()> {
        let tools = self.registry.list();
        let result = ListToolsResult { tools };
        let result_value = serde_json::to_value(result).context("Failed to serialize result")?;
        transport
            .write_result(request.id.clone(), result_value)
            .await
    }

    /// Handle tools/call request
    async fn handle_call_tool(
        &self,
        request: &JsonRpcRequest,
        transport: &mut StdioTransport,
    ) -> Result<()> {
        let params: CallToolRequest = if let Some(ref p) = request.params {
            serde_json::from_value(p.clone()).context("Invalid call tool params")?
        } else {
            return Err(anyhow::anyhow!("Missing call tool params"));
        };

        debug!(
            "Calling tool: {} with args: {:?}",
            params.name, params.arguments
        );

        let tool = self
            .registry
            .get(&params.name)
            .ok_or_else(|| anyhow::anyhow!("Tool not found: {}", params.name))?;

        match tool.call(params.arguments).await {
            Ok(text) => {
                let result = CallToolResult {
                    content: vec![ToolContent {
                        content_type: "text".to_string(),
                        text,
                    }],
                    is_error: None,
                };
                let result_value =
                    serde_json::to_value(result).context("Failed to serialize result")?;
                transport
                    .write_result(request.id.clone(), result_value)
                    .await
            }
            Err(e) => {
                error!("Tool execution failed: {}", e);
                let result = CallToolResult {
                    content: vec![ToolContent {
                        content_type: "text".to_string(),
                        text: format!("Error: {}", e),
                    }],
                    is_error: Some(true),
                };
                let result_value =
                    serde_json::to_value(result).context("Failed to serialize result")?;
                transport
                    .write_result(request.id.clone(), result_value)
                    .await
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tools::Tool;
    use async_trait::async_trait;
    use serde_json::{json, Value};

    struct TestTool;

    #[async_trait]
    impl Tool for TestTool {
        fn name(&self) -> &str {
            "test"
        }

        fn description(&self) -> &str {
            "A test tool"
        }

        fn input_schema(&self) -> Value {
            json!({
                "type": "object",
                "properties": {
                    "message": {"type": "string"}
                }
            })
        }

        async fn call(&self, args: Value) -> Result<String> {
            Ok(format!(
                "Test: {}",
                args["message"].as_str().unwrap_or("default")
            ))
        }
    }

    #[test]
    fn test_server_builder() {
        let server = McpServer::builder("test-server", "1.0.0")
            .tool(TestTool)
            .build();

        assert_eq!(server.name, "test-server");
        assert_eq!(server.version, "1.0.0");
        assert_eq!(server.registry.count(), 1);
    }

    #[test]
    fn test_server_builder_multiple_tools() {
        let server = McpServer::builder("test-server", "1.0.0")
            .tool(TestTool)
            .tool(TestTool)
            .build();

        // Second registration overwrites the first (same name)
        assert_eq!(server.registry.count(), 1);
    }
}
