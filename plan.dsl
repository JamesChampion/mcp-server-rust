#!dsl/v1
@project:{
  name:mcp-server
  path:~/mcp-server-rust
  scope:pure infrastructure|no built-in tools
  reference:/home/james/repos/serena-rust/serena-mcp/src/server/*
}

@arch:{
  src/lib.rs=>public API(McpServer,Tool,ToolRegistry)
  src/transport.rs=>StdioTransport(newline-delimited JSON)
  src/protocol.rs=>JSON-RPC types|MCP structs|handler
  src/server.rs=>McpServer+McpServerBuilder
  src/tools.rs=>Tool trait+ToolRegistry
  examples/echo_server.rs=>working example
}

@deps:{
  tokio:{version:1|features:[io-std,io-util,sync,macros,rt-multi-thread]}
  serde:{version:1|features:[derive]}
  serde_json:1
  anyhow:1
  async-trait:0.1
  tracing:0.1
}

@protocol!!!:{
  transport:newline-delimited JSON({json}\n)|NOT Content-Length headers
  version:"2024-11-05"
  methods:{
    initialize=>handshake(protocolVersion,capabilities,serverInfo)
    tools/list=>return registered tools
    tools/call=>execute tool by name
    notifications/initialized=>no response(JSON-RPC notification)
  }
  notifications:messages without id=>no response per JSON-RPC spec
}

@tool_trait:{
  fn name()->str
  fn description()->str
  fn input_schema()->Value(JSON Schema)
  async fn call(args:Value)->Result<String>
  fn can_edit()->bool{default:false}
  requirements:Send+Sync
}

@phases:{
  1=>project setup(cargo init --lib|add deps|create module structure)
  2=>transport.rs(StdioTransport|read_message|write_message)
  3=>protocol.rs(JsonRpc*|InitializeParams|ToolInfo|CallToolRequest)
  4=>tools.rs(Tool trait|ToolRegistry)
  5=>server.rs(McpServer|McpServerBuilder|run_stdio loop)
  6=>examples/echo_server.rs(complete working example)
  7=>README.md(usage docs)
}

@api_target:{
  ```rust
  let server = McpServer::builder()
      .name("my-server")
      .version("0.1.0")
      .tool(MyTool::new())
      .build();
  server.run_stdio().await?;
  ```
}

@critical:{
  output:newline-delimited({json}\n)|NOT Content-Length
  input:support both Content-Length AND raw JSON
  notifications:no response for messages without id
  optional_fields:use #[serde(default)] for clientInfo,protocolVersion,roots
}
