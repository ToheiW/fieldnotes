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
            "list_students_with_coverage",
            "create_observation",
            "list_observations",
            "list_inbox_items",
            "create_inbox_item",
            "resolve_inbox_item",
            "group_observations",
            "get_previous_report",
            "save_report_draft",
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

#[test]
fn report_studio_mcp_tools_coverage_rollover_previous_report_and_overwrite_guards() {
    use fieldnotes_core::{ReportStatus, StudentId, YearMonth};

    let mut store = Store::open_in_memory().unwrap();
    let mut server = McpServer::new(Store::open_in_memory().unwrap());

    // Setup class & two students via MCP tools.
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
                { "full_name": "Lucas Park", "short_name": "Lucas", "pronouns": "he/him" },
                { "full_name": "Mia Lin", "short_name": "Mia", "pronouns": "she/her" }
            ]
        }),
    );
    let upserted_payload: Value =
        serde_json::from_str(upserted["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    let students = upserted_payload["students"].as_array().unwrap();
    let lucas_id = students
        .iter()
        .find(|s| s["short_name"] == "Lucas")
        .unwrap()["id"]
        .as_i64()
        .unwrap();
    let mia_id = students.iter().find(|s| s["short_name"] == "Mia").unwrap()["id"]
        .as_i64()
        .unwrap();

    // Create a late-March observation for Lucas and a shared April observation.
    let late_march_resp = call_tool(
        &mut server,
        3,
        "create_observation",
        json!({
            "raw_text": "Tied his shoes without help.",
            "student_ids": [lucas_id],
            "is_milestone": true,
            "observed_at": "2026-03-29T10:00:00Z",
            "tags": ["Self-Help"]
        }),
    );
    let late_march_payload: Value = serde_json::from_str(
        late_march_resp["result"]["content"][0]["text"]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    let late_march_id = late_march_payload["observation"]["id"].as_i64().unwrap();

    let april_resp = call_tool(
        &mut server,
        4,
        "create_observation",
        json!({
            "raw_text": "Built a tall block bridge together.",
            "student_ids": [lucas_id, mia_id],
            "observed_at": "2026-04-08T09:30:00Z",
            "tags": ["Social"]
        }),
    );
    let april_payload: Value =
        serde_json::from_str(april_resp["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    let april_obs_id = april_payload["observation"]["id"].as_i64().unwrap();

    // Save Lucas's March draft so get_previous_report has data when querying April.
    let march_draft = call_tool(
        &mut server,
        5,
        "save_report_draft",
        json!({
            "student_id": lucas_id,
            "month": "2026-03",
            "draft_text": "Lucas had a joyful March.",
            "used_observation_ids": []
        }),
    );
    assert_eq!(march_draft["result"]["isError"], false);

    // get_previous_report for April returns March report.
    let prev_resp = call_tool(
        &mut server,
        6,
        "get_previous_report",
        json!({ "student_id": lucas_id, "month": "2026-04" }),
    );
    assert_eq!(prev_resp["result"]["isError"], false);
    let prev_payload: Value =
        serde_json::from_str(prev_resp["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(prev_payload["previous_month"], "2026-03");
    assert_eq!(
        prev_payload["report"]["draft_text"],
        "Lucas had a joyful March."
    );
    assert_eq!(prev_payload["report"]["status"], "draft");

    // list_observations with include_prior_unused=true pulls late_march_id into April.
    let rollover_resp = call_tool(
        &mut server,
        7,
        "list_observations",
        json!({
            "student_id": lucas_id,
            "month": "2026-04",
            "include_prior_unused": true,
            "include_used": true
        }),
    );
    assert_eq!(rollover_resp["result"]["isError"], false);
    let rollover_payload: Value = serde_json::from_str(
        rollover_resp["result"]["content"][0]["text"]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    let obs_ids: Vec<i64> = rollover_payload["observations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|o| o["id"].as_i64().unwrap())
        .collect();
    assert_eq!(obs_ids, vec![april_obs_id, late_march_id]);

    // save_report_draft for Lucas's April report uses both april_obs_id and late_march_id.
    let april_draft = call_tool(
        &mut server,
        8,
        "save_report_draft",
        json!({
            "student_id": lucas_id,
            "month": "2026-04",
            "draft_text": "Lucas grew in independence and collaboration in April.",
            "used_observation_ids": [april_obs_id, late_march_id]
        }),
    );
    assert_eq!(april_draft["result"]["isError"], false);

    // list_observations with include_used=false excludes used items for Lucas, keeps april_obs_id for Mia.
    let lucas_unused = call_tool(
        &mut server,
        9,
        "list_observations",
        json!({
            "student_id": lucas_id,
            "month": "2026-04",
            "include_prior_unused": true,
            "include_used": false
        }),
    );
    let lucas_unused_payload: Value = serde_json::from_str(
        lucas_unused["result"]["content"][0]["text"]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    assert!(
        lucas_unused_payload["observations"]
            .as_array()
            .unwrap()
            .is_empty()
    );

    let mia_unused = call_tool(
        &mut server,
        10,
        "list_observations",
        json!({
            "student_id": mia_id,
            "month": "2026-04",
            "include_used": false
        }),
    );
    let mia_unused_payload: Value =
        serde_json::from_str(mia_unused["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    let mia_obs = mia_unused_payload["observations"].as_array().unwrap();
    assert_eq!(mia_obs.len(), 1);
    assert_eq!(mia_obs[0]["id"], april_obs_id);
    assert_eq!(mia_obs[0]["used_in_report"], false);

    // list_students_with_coverage returns coverage counts + report status.
    let cov_resp = call_tool(
        &mut server,
        11,
        "list_students_with_coverage",
        json!({ "month": "2026-04" }),
    );
    assert_eq!(cov_resp["result"]["isError"], false);
    let cov_payload: Value =
        serde_json::from_str(cov_resp["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    let cov_students = cov_payload["students"].as_array().unwrap();
    assert_eq!(cov_students.len(), 2);
    let lucas_cov = cov_students
        .iter()
        .find(|s| s["student"]["id"] == lucas_id)
        .unwrap();
    assert_eq!(lucas_cov["observation_count"], 1);
    assert_eq!(lucas_cov["coverage_status"], "low");
    assert_eq!(lucas_cov["report_status"], "draft");

    // Test Done and teacher_edited overwrite guards via a fresh Store-backed server.
    let cls = store
        .create_class(&fieldnotes_core::CreateClass {
            name: "N2".to_owned(),
            academic_year: "2026-27".to_owned(),
        })
        .unwrap();
    let stu = store
        .create_student(&fieldnotes_core::CreateStudent {
            class_id: cls.id,
            full_name: "Noah Kim".to_owned(),
            short_name: "Noah".to_owned(),
            nickname: None,
            pronouns: "he/him".to_owned(),
            avatar_color: "sage".to_owned(),
        })
        .unwrap();
    store
        .save_teacher_report_draft(stu.id, YearMonth::new(2026, 4).unwrap(), "Teacher prose.")
        .unwrap();
    store
        .set_report_status(
            StudentId::new(stu.id.get()),
            YearMonth::new(2026, 4).unwrap(),
            ReportStatus::Done,
        )
        .unwrap();

    let mut guarded_server = McpServer::new(store);
    let conflict = call_tool(
        &mut guarded_server,
        12,
        "save_report_draft",
        json!({
            "student_id": stu.id.get(),
            "month": "2026-04",
            "draft_text": "Attempted overwrite",
            "used_observation_ids": []
        }),
    );
    assert_eq!(conflict["result"]["isError"], true);
    let conflict_payload: Value =
        serde_json::from_str(conflict["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(
        conflict_payload["details"]["code"],
        "report_overwrite_conflict"
    );
    assert_eq!(conflict_payload["details"]["force_required"], true);
    assert_eq!(conflict_payload["details"]["status"], "done");

    let forced = call_tool(
        &mut guarded_server,
        13,
        "save_report_draft",
        json!({
            "student_id": stu.id.get(),
            "month": "2026-04",
            "draft_text": "Forced draft overwrite",
            "used_observation_ids": [],
            "force": true
        }),
    );
    assert_eq!(forced["result"]["isError"], false);
    let forced_payload: Value =
        serde_json::from_str(forced["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(forced_payload["report"]["status"], "draft");
    assert_eq!(
        forced_payload["report"]["draft_text"],
        "Forced draft overwrite"
    );
}

#[test]
fn collation_group_observations_list_metadata_and_override_guards_via_mcp() {
    use fieldnotes_core::{
        CollationGroupType, CreateClass, CreateObservation, CreateStudent, GroupObservations,
        YearMonth,
    };

    let mut store = Store::open_in_memory().unwrap();
    let n2 = store
        .create_class(&CreateClass {
            name: "N2".to_owned(),
            academic_year: "2026-27".to_owned(),
        })
        .unwrap();
    let lucas = store
        .create_student(&CreateStudent {
            class_id: n2.id,
            full_name: "Lucas Chen".to_owned(),
            short_name: "Lucas".to_owned(),
            nickname: None,
            pronouns: "he/him".to_owned(),
            avatar_color: "sky".to_owned(),
        })
        .unwrap();
    let mia = store
        .create_student(&CreateStudent {
            class_id: n2.id,
            full_name: "Mia Lin".to_owned(),
            short_name: "Mia".to_owned(),
            nickname: None,
            pronouns: "she/her".to_owned(),
            avatar_color: "sage".to_owned(),
        })
        .unwrap();
    let april = YearMonth::new(2026, 4).unwrap();

    let shared_obs = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Lucas and Mia stacked wooden blocks together.".to_owned(),
            student_ids: vec![lucas.id, mia.id],
            is_quote: false,
            is_milestone: false,
            starred: false,
            context_text: None,
            observed_at: Some("2026-04-03T09:00:00Z".to_owned()),
            tags: vec!["Social".to_owned()],
        })
        .unwrap();
    let lucas_obs_2 = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Lucas explained his block tower plan to a friend.".to_owned(),
            student_ids: vec![lucas.id],
            is_quote: false,
            is_milestone: true,
            starred: false,
            context_text: None,
            observed_at: Some("2026-04-14T10:00:00Z".to_owned()),
            tags: vec!["Social".to_owned()],
        })
        .unwrap();
    let lucas_obs_3 = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Lucas stacked blocks with Mia.".to_owned(),
            student_ids: vec![lucas.id],
            is_quote: false,
            is_milestone: false,
            starred: false,
            context_text: None,
            observed_at: Some("2026-04-03T09:05:00Z".to_owned()),
            tags: vec![],
        })
        .unwrap();

    // Seed a teacher-edited progression on lucas_obs_2 so we can test conflict guards via MCP.
    let edited_prog = store
        .group_observations(&GroupObservations {
            student_id: lucas.id,
            month: april,
            group_type: CollationGroupType::Progression,
            observation_ids: vec![lucas_obs_2.id],
            summary_text: Some("Initial".to_owned()),
            force: false,
        })
        .unwrap();
    store
        .update_progression_summary(edited_prog.id, Some("Teacher-locked summary."))
        .unwrap();

    let mut server = McpServer::new(store);

    // 1. Fold shared_obs and lucas_obs_3 into a Duplicate Cluster for Lucas via MCP.
    let dup_resp = call_tool(
        &mut server,
        1,
        "group_observations",
        json!({
            "student_id": lucas.id.get(),
            "month": "2026-04",
            "group_type": "duplicate_cluster",
            "observation_ids": [shared_obs.id.get(), lucas_obs_3.id.get()]
        }),
    );
    assert_eq!(dup_resp["result"]["isError"], false);
    let dup_payload: Value =
        serde_json::from_str(dup_resp["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(dup_payload["group"]["group_type"], "duplicate_cluster");
    assert_eq!(
        dup_payload["group"]["observation_ids"],
        json!([shared_obs.id.get(), lucas_obs_3.id.get()])
    );

    // 2. list_observations for Lucas defaults to include_duplicates: false -> excludes folded duplicates,
    //    and returns per-Student collation_group metadata on lucas_obs_2.
    let lucas_obs_resp = call_tool(
        &mut server,
        2,
        "list_observations",
        json!({
            "student_id": lucas.id.get(),
            "month": "2026-04"
        }),
    );
    assert_eq!(lucas_obs_resp["result"]["isError"], false);
    let lucas_obs_payload: Value = serde_json::from_str(
        lucas_obs_resp["result"]["content"][0]["text"]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    let lucas_list = lucas_obs_payload["observations"].as_array().unwrap();
    assert_eq!(lucas_list.len(), 1);
    assert_eq!(lucas_list[0]["id"], lucas_obs_2.id.get());
    assert_eq!(
        lucas_list[0]["collation_group"]["group_type"],
        "progression"
    );
    assert_eq!(
        lucas_list[0]["collation_group"]["summary_text"],
        "Teacher-locked summary."
    );
    assert_eq!(lucas_list[0]["collation_group"]["teacher_edited"], true);

    // 3. list_observations with include_duplicates: true returns all 3 observations for Lucas.
    let lucas_all_resp = call_tool(
        &mut server,
        3,
        "list_observations",
        json!({
            "student_id": lucas.id.get(),
            "month": "2026-04",
            "include_duplicates": true
        }),
    );
    let lucas_all_payload: Value = serde_json::from_str(
        lucas_all_resp["result"]["content"][0]["text"]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        lucas_all_payload["observations"].as_array().unwrap().len(),
        3
    );

    // 4. Multi-Student isolation: Mia still sees shared_obs with include_duplicates: false
    //    and list_students_with_coverage counts 1 for Mia and 1 for Lucas.
    let mia_obs_resp = call_tool(
        &mut server,
        4,
        "list_observations",
        json!({
            "student_id": mia.id.get(),
            "month": "2026-04",
            "include_duplicates": false
        }),
    );
    let mia_obs_payload: Value = serde_json::from_str(
        mia_obs_resp["result"]["content"][0]["text"]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    let mia_list = mia_obs_payload["observations"].as_array().unwrap();
    assert_eq!(mia_list.len(), 1);
    assert_eq!(mia_list[0]["id"], shared_obs.id.get());
    assert!(mia_list[0]["collation_group"].is_null());

    let cov_resp = call_tool(
        &mut server,
        5,
        "list_students_with_coverage",
        json!({ "month": "2026-04" }),
    );
    let cov_payload: Value =
        serde_json::from_str(cov_resp["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    let students = cov_payload["students"].as_array().unwrap();
    let lucas_cov = students
        .iter()
        .find(|s| s["student"]["id"] == lucas.id.get())
        .unwrap();
    let mia_cov = students
        .iter()
        .find(|s| s["student"]["id"] == mia.id.get())
        .unwrap();
    assert_eq!(lucas_cov["observation_count"], 1);
    assert_eq!(mia_cov["observation_count"], 1);

    // 5. Attempting to overwrite teacher_edited progression without force returns structured conflict.
    let conflict_resp = call_tool(
        &mut server,
        6,
        "group_observations",
        json!({
            "student_id": lucas.id.get(),
            "month": "2026-04",
            "group_type": "progression",
            "observation_ids": [lucas_obs_2.id.get(), shared_obs.id.get()],
            "summary_text": "Overwrite attempt"
        }),
    );
    assert_eq!(conflict_resp["result"]["isError"], true);
    let conflict_payload: Value = serde_json::from_str(
        conflict_resp["result"]["content"][0]["text"]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(conflict_payload["details"]["code"], "collation_conflict");
    assert_eq!(conflict_payload["details"]["force_required"], true);

    // 6. Passing force: true succeeds.
    let forced_resp = call_tool(
        &mut server,
        7,
        "group_observations",
        json!({
            "student_id": lucas.id.get(),
            "month": "2026-04",
            "group_type": "progression",
            "observation_ids": [lucas_obs_2.id.get(), shared_obs.id.get()],
            "summary_text": "Forced progression",
            "force": true
        }),
    );
    assert_eq!(forced_resp["result"]["isError"], false);
    let forced_payload: Value = serde_json::from_str(
        forced_resp["result"]["content"][0]["text"]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        forced_payload["group"]["summary_text"],
        "Forced progression"
    );
    assert_eq!(forced_payload["group"]["teacher_edited"], false);
}

#[test]
fn mcp_rejects_unknown_fields_and_preserves_omitted_nickname_on_upsert() {
    let store = Store::open_in_memory().unwrap();
    let mut server = McpServer::new(store);

    // Unknown field on list_classes returns JSON-RPC ERR_INVALID_PARAMS (-32602).
    let bad_resp = call_tool(
        &mut server,
        1,
        "list_classes",
        json!({ "include_archved": true }),
    );
    assert_eq!(bad_resp["error"]["code"], -32602);

    let _ = call_tool(
        &mut server,
        2,
        "create_class",
        json!({ "name": "N2", "academic_year": "2026" }),
    );

    // Create student with nickname "Lu".
    let created = call_tool(
        &mut server,
        3,
        "upsert_students",
        json!({
            "students": [
                { "full_name": "Lucas Tan", "short_name": "Lucas", "nickname": "Lu" }
            ]
        }),
    );
    let created_payload: Value =
        serde_json::from_str(created["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(created_payload["students"][0]["nickname"], "Lu");

    // Upsert omitting `nickname` preserves "Lu".
    let preserved = call_tool(
        &mut server,
        4,
        "upsert_students",
        json!({
            "students": [
                { "full_name": "Lucas Tan", "short_name": "Lucas", "pronouns": "he/him" }
            ]
        }),
    );
    let preserved_payload: Value =
        serde_json::from_str(preserved["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(preserved_payload["students"][0]["nickname"], "Lu");

    // Upsert with explicit `"nickname": null` clears it.
    let cleared = call_tool(
        &mut server,
        5,
        "upsert_students",
        json!({
            "students": [
                { "full_name": "Lucas Tan", "short_name": "Lucas", "nickname": null }
            ]
        }),
    );
    let cleared_payload: Value =
        serde_json::from_str(cleared["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(cleared_payload["students"][0]["nickname"].is_null());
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
