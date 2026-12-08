//! Stdio MCP server adapter over `fieldnotes-core`.

pub mod protocol;
pub mod tools;

use std::io::{BufRead, Write};

use fieldnotes_core::Store;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::protocol::{
    ERR_INTERNAL, ERR_INVALID_PARAMS, ERR_METHOD_NOT_FOUND, ERR_PARSE, JsonRpcRequest,
    JsonRpcResponse, negotiate_protocol_version,
};
use crate::tools::{ToolDispatchOutcome, dispatch_tool, tool_definitions};

pub struct McpServer {
    store: Store,
}

#[derive(Debug, Deserialize)]
struct ToolCallParams {
    name: String,
    #[serde(default)]
    arguments: Value,
}

impl McpServer {
    #[must_use]
    pub fn new(store: Store) -> Self {
        Self { store }
    }

    /// Processes one NDJSON line. Returns `None` for notifications or blank lines.
    pub fn handle_line(&mut self, line: &str) -> Option<String> {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            return None;
        }

        let request: JsonRpcRequest = match serde_json::from_str(trimmed) {
            Ok(req) => req,
            Err(err) => {
                let resp = JsonRpcResponse::err(
                    Value::Null,
                    ERR_PARSE,
                    format!("parse error: {err}"),
                    None,
                );
                return Some(serialize_response(&resp));
            }
        };

        // Notifications omit `id` and must never receive a response.
        let id = request.id?;

        let response = match request.method.as_str() {
            "initialize" => {
                let protocol_version = negotiate_protocol_version(&request.params);
                JsonRpcResponse::ok(
                    id,
                    json!({
                        "protocolVersion": protocol_version,
                        "capabilities": { "tools": {} },
                        "serverInfo": {
                            "name": "fieldnotes-mcp",
                            "version": env!("CARGO_PKG_VERSION")
                        }
                    }),
                )
            }
            "ping" => JsonRpcResponse::ok(id, json!({})),
            "tools/list" => JsonRpcResponse::ok(id, json!({ "tools": tool_definitions() })),
            "tools/call" => match serde_json::from_value::<ToolCallParams>(request.params) {
                Ok(params) => {
                    match dispatch_tool(&mut self.store, &params.name, params.arguments) {
                        ToolDispatchOutcome::Result(result) => JsonRpcResponse::ok(id, result),
                        ToolDispatchOutcome::ProtocolError { code, message } => {
                            JsonRpcResponse::err(id, code, message, None)
                        }
                    }
                }
                Err(err) => JsonRpcResponse::err(
                    id,
                    ERR_INVALID_PARAMS,
                    format!("invalid tools/call params: {err}"),
                    None,
                ),
            },
            other => JsonRpcResponse::err(
                id,
                ERR_METHOD_NOT_FOUND,
                format!("method not found: {other}"),
                None,
            ),
        };

        Some(serialize_response(&response))
    }
}

/// Runs the synchronous NDJSON stdio loop until EOF, flushing after every written frame.
pub fn serve_io<R: BufRead, W: Write>(
    server: &mut McpServer,
    reader: R,
    writer: &mut W,
) -> std::io::Result<()> {
    for line_result in reader.lines() {
        let line = line_result?;
        if let Some(reply) = server.handle_line(&line) {
            writeln!(writer, "{reply}")?;
            writer.flush()?;
        }
    }
    Ok(())
}

fn serialize_response(resp: &JsonRpcResponse) -> String {
    serde_json::to_string(resp).unwrap_or_else(|err| {
        json!({
            "jsonrpc": "2.0",
            "id": Value::Null,
            "error": {
                "code": ERR_INTERNAL,
                "message": format!("response serialization failed: {err}")
            }
        })
        .to_string()
    })
}
