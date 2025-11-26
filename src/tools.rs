use rust_mcp_sdk::schema::{CallToolResult, TextContent, schema_utils::CallToolError};
use rust_mcp_sdk::{
    macros::{JsonSchema, mcp_tool},
    tool_box,
};

// say hello tool
#[mcp_tool(
    name = "say_hello",
    description = "Accepts a persons name and says Hello!"
)]
#[derive(Debug, ::serde::Deserialize, ::serde::Serialize, JsonSchema)]
pub struct SayHelloTool {
    name: String, // Name of the person with a "Hello"
}

impl SayHelloTool {
    pub fn call_tool(&self) -> Result<CallToolResult, CallToolError> {
        let hello_message = format!("Hello, {}!", self.name);
        Ok(CallToolResult::text_content(vec![TextContent::from(
            hello_message,
        )]))
    }
}

// say goodbye tool
#[mcp_tool(
    name = "say_goodbye",
    description = "Accepts a persons name and says Goodbye!"
)]
#[derive(Debug, ::serde::Deserialize, ::serde::Serialize, JsonSchema)]
pub struct SayGoodbyeTool {
    name: String, // Name of the person with a to say goodbye
}

impl SayGoodbyeTool {
    pub fn call_tool(&self) -> Result<CallToolResult, CallToolError> {
        let hello_message = format!("Goodbye, {}!", self.name);
        Ok(CallToolResult::text_content(vec![TextContent::from(
            hello_message,
        )]))
    }
}

// greeting tools
// generate an enum names GreetingTools, with SayHelloTool and SayGoodByeTool variants
tool_box!(GreetingTools, [SayHelloTool, SayGoodbyeTool]);
