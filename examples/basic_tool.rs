use anyhow::Result;
use async_trait::async_trait;
use mcp_server::{Tool, ToolRegistry};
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
                    "description": "The message to echo back"
                }
            },
            "required": ["message"]
        })
    }

    async fn call(&self, args: Value) -> Result<String> {
        let message = args["message"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("Missing 'message' field"))?;
        Ok(format!("Echo: {}", message))
    }
}

struct UppercaseTool;

#[async_trait]
impl Tool for UppercaseTool {
    fn name(&self) -> &str {
        "uppercase"
    }

    fn description(&self) -> &str {
        "Convert text to uppercase"
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "text": {
                    "type": "string",
                    "description": "The text to convert"
                }
            },
            "required": ["text"]
        })
    }

    async fn call(&self, args: Value) -> Result<String> {
        let text = args["text"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("Missing 'text' field"))?;
        Ok(text.to_uppercase())
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    // Create a new tool registry
    let mut registry = ToolRegistry::new();

    // Register tools
    registry.register(EchoTool);
    registry.register(UppercaseTool);

    println!("Registered {} tools:", registry.count());
    for info in registry.list() {
        println!("  - {}: {}", info.name, info.description);
    }

    // Use a tool
    if let Some(tool) = registry.get("echo") {
        let args = json!({
            "message": "Hello, MCP!"
        });
        let result = tool.call(args).await?;
        println!("\nEcho result: {}", result);
    }

    if let Some(tool) = registry.get("uppercase") {
        let args = json!({
            "text": "convert me to uppercase"
        });
        let result = tool.call(args).await?;
        println!("Uppercase result: {}", result);
    }

    Ok(())
}
