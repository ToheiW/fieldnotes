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
        vec![
            "list_classes",
            "create_class",
            "upsert_students",
            "create_observation",
            "list_observations",
            "list_inbox_items",
            "create_inbox_item",
            "resolve_inbox_item",
        ]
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

#[test]
fn observation_tools_create_auto_tags_enforce_students_and_filter_lists() {
    let mut server = McpServer::new(Store::open_in_memory().unwrap());

    // Set up sole active Class + two Students.
    call_tool(
        &mut server,
        1,
        "create_class",
        json!({ "name": "N2", "academic_year": "2026-27" }),
    );
    let upserted = call_tool(
        &mut server,
        2,
        "upsert_students",
        json!({
            "students": [
                { "full_name": "Leo Chen", "short_name": "Leo C.", "pronouns": "he/him" },
                { "full_name": "Mia Lin", "short_name": "Mia", "pronouns": "she/her" }
            ]
        }),
    );
    let upsert_payload: Value =
        serde_json::from_str(upserted["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    let leo_id = upsert_payload["students"][0]["id"].as_i64().unwrap();
    let mia_id = upsert_payload["students"][1]["id"].as_i64().unwrap();

    // Zero students -> tool error (isError: true).
    let zero_err = call_tool(
        &mut server,
        3,
        "create_observation",
        json!({
            "raw_text": "No students attached",
            "student_ids": []
        }),
    );
    assert_eq!(zero_err["result"]["isError"], true);

    // Create multi-student milestone observation with auto-created tag.
    let obs1 = call_tool(
        &mut server,
        4,
        "create_observation",
        json!({
            "raw_text": "Poured water carefully between cups without spilling.",
            "student_ids": [leo_id, mia_id],
            "is_milestone": true,
            "starred": true,
            "context_text": "Sensory table",
            "observed_at": "2026-04-14T10:00:00Z",
            "tags": ["Self-Help", "Sensory"]
        }),
    );
    assert_eq!(obs1["result"]["isError"], false);
    let obs1_payload: Value =
        serde_json::from_str(obs1["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(
        obs1_payload["observation"]["students"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(obs1_payload["observation"]["is_milestone"], true);
    assert_eq!(obs1_payload["observation"]["starred"], true);
    assert_eq!(obs1_payload["observation"]["is_quote"], false);
    let tag_names: Vec<&str> = obs1_payload["observation"]["domain_tags"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert_eq!(tag_names, vec!["Self-Help", "Sensory"]);

    // Create a March quote for Mia only (not starred).
    let obs2 = call_tool(
        &mut server,
        5,
        "create_observation",
        json!({
            "raw_text": "\"The clouds are racing!\"",
            "student_ids": [mia_id],
            "is_quote": true,
            "observed_at": "2026-03-29T09:15:00Z",
            "tags": ["Language"]
        }),
    );
    assert_eq!(obs2["result"]["isError"], false);

    // list_observations by month = 2026-04.
    let april = call_tool(
        &mut server,
        6,
        "list_observations",
        json!({ "month": "2026-04" }),
    );
    assert_eq!(april["result"]["isError"], false);
    let april_payload: Value =
        serde_json::from_str(april["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(april_payload["observations"].as_array().unwrap().len(), 1);

    // list_observations by student_id = mia_id across all months.
    let mia_all = call_tool(
        &mut server,
        7,
        "list_observations",
        json!({ "student_id": mia_id }),
    );
    let mia_payload: Value =
        serde_json::from_str(mia_all["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(mia_payload["observations"].as_array().unwrap().len(), 2);

    // list_observations with since/until + starred_only.
    let filtered = call_tool(
        &mut server,
        8,
        "list_observations",
        json!({
            "since": "2026-03-01",
            "until": "2026-04-30",
            "starred_only": true
        }),
    );
    let filtered_payload: Value =
        serde_json::from_str(filtered["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(
        filtered_payload["observations"].as_array().unwrap().len(),
        1
    );
    assert_eq!(filtered_payload["observations"][0]["starred"], true);
}

#[test]
fn inbox_item_tools_ingest_list_split_and_resolve() {
    let mut server = McpServer::new(Store::open_in_memory().unwrap());

    // Create sole active class + student.
    let created = call_tool(
        &mut server,
        1,
        "create_class",
        json!({ "name": "N2", "academic_year": "2026-27" }),
    );
    assert_eq!(created["result"]["isError"], false);

    let upserted = call_tool(
        &mut server,
        2,
        "upsert_students",
        json!({
            "students": [{ "full_name": "Mia Lin", "short_name": "Mia" }]
        }),
    );
    let upsert_payload: Value =
        serde_json::from_str(upserted["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    let mia_id = upsert_payload["students"][0]["id"].as_i64().unwrap();

    // create_inbox_item with sole active class resolution and explicit captured_at.
    let created_item = call_tool(
        &mut server,
        3,
        "create_inbox_item",
        json!({
            "raw_text": "Voice transcript: Mia helped tidy the blocks after snack.",
            "captured_at": "2026-04-12T10:15:00Z"
        }),
    );
    assert_eq!(created_item["result"]["isError"], false);
    let item_payload: Value = serde_json::from_str(
        created_item["result"]["content"][0]["text"]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    let inbox_item_id = item_payload["inbox_item"]["id"].as_i64().unwrap();
    assert_eq!(item_payload["inbox_item"]["source"], "mcp");
    assert!(item_payload["inbox_item"]["resolved_at"].is_null());

    // list_inbox_items returns the unresolved item.
    let listed = call_tool(&mut server, 4, "list_inbox_items", json!({}));
    assert_eq!(listed["result"]["isError"], false);
    let list_payload: Value =
        serde_json::from_str(listed["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(list_payload["inbox_items"].as_array().unwrap().len(), 1);

    // Split via create_observation, then resolve_inbox_item.
    let obs = call_tool(
        &mut server,
        5,
        "create_observation",
        json!({
            "raw_text": "Mia helped tidy the blocks after snack.",
            "student_ids": [mia_id],
            "tags": ["Self-Help"]
        }),
    );
    assert_eq!(obs["result"]["isError"], false);

    let resolved = call_tool(
        &mut server,
        6,
        "resolve_inbox_item",
        json!({ "inbox_item_id": inbox_item_id }),
    );
    assert_eq!(resolved["result"]["isError"], false);
    let resolved_payload: Value =
        serde_json::from_str(resolved["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(resolved_payload["inbox_item"]["resolved_at"].is_string());

    // Unresolved list is now empty; include_resolved=true still returns it.
    let active_after = call_tool(&mut server, 7, "list_inbox_items", json!({}));
    let active_payload: Value = serde_json::from_str(
        active_after["result"]["content"][0]["text"]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    assert!(active_payload["inbox_items"].as_array().unwrap().is_empty());

    let all_after = call_tool(
        &mut server,
        8,
        "list_inbox_items",
        json!({ "include_resolved": true }),
    );
    let all_payload: Value =
        serde_json::from_str(all_after["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(all_payload["inbox_items"].as_array().unwrap().len(), 1);

    // Resolving a non-existent inbox_item_id returns tool isError: true.
    let missing = call_tool(
        &mut server,
        9,
        "resolve_inbox_item",
        json!({ "inbox_item_id": 99999 }),
    );
    assert_eq!(missing["result"]["isError"], true);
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
