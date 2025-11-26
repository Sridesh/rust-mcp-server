mod anomaly_detection_tool;
mod handler;
mod models;
mod tools;

use std::sync::Arc;

use handler::MyServerHandler;
use rust_mcp_sdk::event_store::InMemoryEventStore;
use rust_mcp_sdk::mcp_server::HyperServerOptions;
use rust_mcp_sdk::schema::{
    Implementation, InitializeResult, LATEST_PROTOCOL_VERSION, ServerCapabilities,
    ServerCapabilitiesTools,
};
use rust_mcp_sdk::{error::SdkResult, mcp_server::hyper_server};

//for stdio
// use rust_mcp_sdk::{McpServer, StdioTransport, TransportOptions, mcp_server::server_runtime};

#[tokio::main]
async fn main() -> SdkResult<()> {
    let server_details = InitializeResult {
        server_info: Implementation {
            name: "Hello World MCP Server".to_string(),
            version: "0.1.0".to_string(),
            title: Some("Hello World MCP Server".to_string()),
        },
        capabilities: ServerCapabilities {
            tools: Some(ServerCapabilitiesTools { list_changed: None }),
            ..Default::default()
        },
        meta: None,
        instructions: None,
        protocol_version: LATEST_PROTOCOL_VERSION.to_string(),
    };

    // let transport = StdioTransport::new(TransportOptions::default())?;

    let handler = MyServerHandler {};

    let options = HyperServerOptions {
        host: "127.0.0.1".to_string(),
        port: 3001,
        sse_support: true,
        event_store: Some(Arc::new(InMemoryEventStore::default())),
        ..Default::default()
    };

    println!("Starting server with SSE support: {}", options.sse_support);
    println!("Server address: {}:{}", options.host, options.port);

    // let server = server_runtime::create_server(server_details, transport, handler); // for stdio
    let server = hyper_server::create_server(server_details, handler, options);

    server.start().await?;
    Ok(())
}
