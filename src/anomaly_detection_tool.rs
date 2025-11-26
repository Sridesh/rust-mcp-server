use rust_mcp_sdk::macros::{JsonSchema, mcp_tool};
use rust_mcp_sdk::schema::{CallToolResult, TextContent, schema_utils::CallToolError};
use serde_json::json;
use std::sync::Arc;
use tokio::task;

#[mcp_tool(
    name = "anomaly_dbscan",
    description = "Run adaptive DBSCAN on a CSV time-series and return outlier indices"
)]
#[derive(Debug, ::serde::Deserialize, ::serde::Serialize, JsonSchema)]
pub struct AnomalyTool {
    pub dataset_path: String,
    pub target_column: String,
    pub window_size: usize,
}

impl AnomalyTool {
    pub fn call_tool(&self) -> Result<CallToolResult, CallToolError> {
        // Move values to owned types for moving into closure
        let path = self.dataset_path.clone();
        let col = self.target_column.clone();
        let roll_k = self.window_size;

        // Run blocking work on tokio blocking threadpool so the async runtime isn't blocked
        let res = task::block_in_place(|| {
            // If the DBSCAN function is in your project: crate::models::dbscan_model::run_dbscan_point_features
            crate::models::dbscan_model::run_dbscan_point_features(&path, &col, roll_k)
                .map_err(|e| CallToolError::new(format!("dbscan error: {}", e)))
        });

        // Map result to CallToolResult (JSON array string)
        match res {
            Ok(outliers) => {
                let json_out =
                    serde_json::to_string(&outliers).unwrap_or_else(|_| "[]".to_string());
                Ok(CallToolResult::text_content(vec![TextContent::from(
                    json_out,
                )]))
            }
            Err(e) => Err(e),
        }
    }
}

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

tool_box!(AllTools, [SayHelloTool, AnomalyTool]);
