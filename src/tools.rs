use anyhow::Result;
use async_trait::async_trait;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;

// Re-export ToolInfo from protocol module
pub use crate::protocol::ToolInfo;

/// Trait for implementing MCP tools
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

/// Registry for managing MCP tools
#[derive(Default)]
pub struct ToolRegistry {
    tools: HashMap<String, Arc<dyn Tool>>,
}

impl ToolRegistry {
    /// Create a new tool registry
    pub fn new() -> Self {
        Self {
            tools: HashMap::new(),
        }
    }

    /// Register a tool
    pub fn register<T: Tool + 'static>(&mut self, tool: T) {
        let name = tool.name().to_string();
        self.tools.insert(name, Arc::new(tool));
    }

    /// Get a tool by name
    pub fn get(&self, name: &str) -> Option<&Arc<dyn Tool>> {
        self.tools.get(name)
    }

    /// List all registered tools
    pub fn list(&self) -> Vec<ToolInfo> {
        self.tools
            .values()
            .map(|tool| ToolInfo {
                name: tool.name().to_string(),
                description: tool.description().to_string(),
                input_schema: tool.input_schema(),
            })
            .collect()
    }

    /// Get the number of registered tools
    pub fn count(&self) -> usize {
        self.tools.len()
    }

    /// Iterate over all registered tools
    pub fn iter(&self) -> impl Iterator<Item = (&String, &Arc<dyn Tool>)> {
        self.tools.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestTool {
        name: String,
        description: String,
    }

    #[async_trait]
    impl Tool for TestTool {
        fn name(&self) -> &str {
            &self.name
        }

        fn description(&self) -> &str {
            &self.description
        }

        fn input_schema(&self) -> Value {
            serde_json::json!({
                "type": "object",
                "properties": {
                    "message": {
                        "type": "string"
                    }
                }
            })
        }

        async fn call(&self, args: Value) -> Result<String> {
            let message = args["message"].as_str().unwrap_or("default");
            Ok(format!("Echo: {}", message))
        }
    }

    #[test]
    fn test_registry_new() {
        let registry = ToolRegistry::new();
        assert_eq!(registry.count(), 0);
    }

    #[test]
    fn test_registry_register() {
        let mut registry = ToolRegistry::new();
        let tool = TestTool {
            name: "test_tool".to_string(),
            description: "A test tool".to_string(),
        };
        registry.register(tool);
        assert_eq!(registry.count(), 1);
    }

    #[test]
    fn test_registry_get() {
        let mut registry = ToolRegistry::new();
        let tool = TestTool {
            name: "test_tool".to_string(),
            description: "A test tool".to_string(),
        };
        registry.register(tool);

        let retrieved = registry.get("test_tool");
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().name(), "test_tool");
    }

    #[test]
    fn test_registry_list() {
        let mut registry = ToolRegistry::new();

        let tool1 = TestTool {
            name: "tool1".to_string(),
            description: "First tool".to_string(),
        };
        let tool2 = TestTool {
            name: "tool2".to_string(),
            description: "Second tool".to_string(),
        };

        registry.register(tool1);
        registry.register(tool2);

        let list = registry.list();
        assert_eq!(list.len(), 2);
    }

    #[tokio::test]
    async fn test_tool_call() {
        let tool = TestTool {
            name: "echo".to_string(),
            description: "Echo tool".to_string(),
        };

        let args = serde_json::json!({
            "message": "Hello, World!"
        });

        let result = tool.call(args).await.unwrap();
        assert_eq!(result, "Echo: Hello, World!");
    }

    #[test]
    fn test_tool_can_edit_default() {
        let tool = TestTool {
            name: "test".to_string(),
            description: "Test".to_string(),
        };
        assert!(!tool.can_edit());
    }
}
