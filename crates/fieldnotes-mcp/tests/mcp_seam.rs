#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::io::Cursor;

use fieldnotes_core::Store;
use fieldnotes_mcp::{McpServer, serve_io};
use serde_json::{Value, json};

#[test]
fn initialize_notifications_ping_and_tools_list() {
    let mut server = McpServer::new(Store::open_in_memory().unwrap());

    let init_resp = server
        .handle_line(
            &json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "initialize",
                "params": { "protocolVersion": "2025-06-18" }
            })
            .to_string(),
        )
        .unwrap();
    let init_val: Value = serde_json::from_str(&init_resp).unwrap();
    assert_eq!(init_val["id"], 1);
    assert_eq!(init_val["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(init_val["result"]["serverInfo"]["name"], "fieldnotes-mcp");

    // Notifications must produce NO response.
    let notif_resp = server.handle_line(
        &json!({
            "jsonrpc": "2.0",
            "method": "notifications/initialized"
        })
        .to_string(),
    );
    assert!(notif_resp.is_none());

    // Ping returns empty object.
    let ping_resp = server
        .handle_line(&json!({ "jsonrpc": "2.0", "id": "p1", "method": "ping" }).to_string())
        .unwrap();
    let ping_val: Value = serde_json::from_str(&ping_resp).unwrap();
    assert_eq!(ping_val["id"], "p1");
    assert_eq!(ping_val["result"], json!({}));

    // tools/list returns all three Ticket 01 tools.
    let list_resp = server
        .handle_line(&json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }).to_string())
        .unwrap();
    let list_val: Value = serde_json::from_str(&list_resp).unwrap();
    let tools = list_val["result"]["tools"].as_array().unwrap();
    let names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(
        names,
        vec!["list_classes", "create_class", "upsert_students"]
    );
}

#[test]
fn class_and_student_tools_with_sole_active_resolution_and_ambiguity_errors() {
    let mut server = McpServer::new(Store::open_in_memory().unwrap());

    // 0 active classes -> upsert_students without class_id returns isError: true.
    let zero_err = call_tool(
        &mut server,
        1,
        "upsert_students",
        json!({
            "students": [{ "full_name": "Mia Lin", "short_name": "Mia" }]
        }),
    );
    assert_eq!(zero_err["result"]["isError"], true);
    let err_text = zero_err["result"]["content"][0]["text"].as_str().unwrap();
    assert!(err_text.contains("no active class"));

    // create_class creates N2.
    let created = call_tool(
        &mut server,
        2,
        "create_class",
        json!({ "name": "N2", "academic_year": "2026-27" }),
    );
    assert_eq!(created["result"]["isError"], false);
    let class_payload: Value =
        serde_json::from_str(created["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    let n2_id = class_payload["class"]["id"].as_i64().unwrap();
    assert_eq!(class_payload["class"]["name"], "N2");

    // Sole active class -> upsert_students resolves N2 automatically.
    let upserted = call_tool(
        &mut server,
        3,
        "upsert_students",
        json!({
            "students": [
                {
                    "full_name": "Leo Chen",
                    "short_name": "Leo C.",
                    "nickname": "Lulu",
                    "pronouns": "he/him",
                    "avatar_color": "sky"
                },
                {
                    "full_name": "Mia Lin",
                    "short_name": "Mia",
                    "pronouns": "she/her"
                }
            ]
        }),
    );
    assert_eq!(upserted["result"]["isError"], false);
    let upsert_payload: Value =
        serde_json::from_str(upserted["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(upsert_payload["class_id"], n2_id);
    assert_eq!(upsert_payload["students"].as_array().unwrap().len(), 2);

    // Create second active class -> upsert_students without class_id returns ambiguity error listing classes.
    let created2 = call_tool(
        &mut server,
        4,
        "create_class",
        json!({ "name": "K1", "academic_year": "2026-27" }),
    );
    let k1_payload: Value =
        serde_json::from_str(created2["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    let k1_id = k1_payload["class"]["id"].as_i64().unwrap();

    let ambig = call_tool(
        &mut server,
        5,
        "upsert_students",
        json!({
            "students": [{ "full_name": "Noah Wu", "short_name": "Noah" }]
        }),
    );
    assert_eq!(ambig["result"]["isError"], true);
    let ambig_text = ambig["result"]["content"][0]["text"].as_str().unwrap();
    assert!(ambig_text.contains("N2"));
    assert!(ambig_text.contains("K1"));

    // Explicit class_id resolves cleanly even with multiple active classes.
    let explicit = call_tool(
        &mut server,
        6,
        "upsert_students",
        json!({
            "class_id": k1_id,
            "students": [{ "full_name": "Noah Wu", "short_name": "Noah" }]
        }),
    );
    assert_eq!(explicit["result"]["isError"], false);

    // list_classes returns both active classes.
    let listed = call_tool(&mut server, 7, "list_classes", json!({}));
    assert_eq!(listed["result"]["isError"], false);
    let list_payload: Value =
        serde_json::from_str(listed["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(list_payload["classes"].as_array().unwrap().len(), 2);
}

#[test]
fn serve_io_emits_strict_ndjson_with_no_extra_stdout_noise() {
    let input = format!(
        "{}\n{}\n{}\n",
        json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" }),
        json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
        "not valid json"
    );
    let mut output = Vec::new();
    let mut server = McpServer::new(Store::open_in_memory().unwrap());
    serve_io(&mut server, Cursor::new(input.as_bytes()), &mut output).unwrap();

    let stdout_str = String::from_utf8(output).unwrap();
    let lines: Vec<&str> = stdout_str.lines().collect();
    assert_eq!(lines.len(), 2);

    let first: Value = serde_json::from_str(lines[0]).unwrap();
    assert_eq!(first["id"], 1);
    assert_eq!(first["result"], json!({}));

    let second: Value = serde_json::from_str(lines[1]).unwrap();
    assert_eq!(second["error"]["code"], -32700);
}

fn call_tool(server: &mut McpServer, id: i64, name: &str, arguments: Value) -> Value {
    let line = json!({
        "jsonrpc": "2.0",
        "id": id,
        "method": "tools/call",
        "params": {
            "name": name,
            "arguments": arguments
        }
    })
    .to_string();
    let raw = server.handle_line(&line).unwrap();
    serde_json::from_str(&raw).unwrap()
}
