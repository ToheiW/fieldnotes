use fieldnotes_core::{
    ClassId, CoreError, CreateClass, CreateInboxItem, CreateObservation, InboxItemId,
    InboxItemSource, ObservationFilter, Store, StudentId, UpsertStudent, YearMonth,
};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::protocol::{ERR_INVALID_PARAMS, tool_result_err, tool_result_ok};

pub fn tool_definitions() -> Value {
    json!([
        {
            "name": "list_classes",
            "description": "List academic-year Classes in FieldNotes.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "include_archived": {
                        "type": "boolean",
                        "description": "When true, include archived Classes in addition to active Classes."
                    }
                },
                "additionalProperties": false
            }
        },
        {
            "name": "create_class",
            "description": "Create a new academic-year Class (for example, name 'N2', academic_year '2026-27').",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "name": {
                        "type": "string",
                        "description": "Display name of the Class."
                    },
                    "academic_year": {
                        "type": "string",
                        "description": "Academic year label (for example, '2026-27')."
                    }
                },
                "required": ["name", "academic_year"],
                "additionalProperties": false
            }
        },
        {
            "name": "upsert_students",
            "description": "Create or update Students in a Class matched by case-insensitive short_name. When class_id is omitted, resolves the sole active Class.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "class_id": {
                        "type": "integer",
                        "description": "Optional Class ID. Omit when exactly one active Class exists."
                    },
                    "students": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "full_name": { "type": "string" },
                                "short_name": { "type": "string" },
                                "nickname": { "type": ["string", "null"] },
                                "pronouns": { "type": "string" },
                                "avatar_color": { "type": "string" },
                                "active": { "type": "boolean" }
                            },
                            "required": ["full_name", "short_name"],
                            "additionalProperties": false
                        }
                    }
                },
                "required": ["students"],
                "additionalProperties": false
            }
        },
        {
            "name": "create_observation",
            "description": "Create an Observation linked to one or more Students in a Class. Auto-creates missing Domain Tags and rejects zero-Student Observations.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "class_id": {
                        "type": "integer",
                        "description": "Optional Class ID. Omit when exactly one active Class exists."
                    },
                    "raw_text": {
                        "type": "string",
                        "description": "Observation prose text."
                    },
                    "student_ids": {
                        "type": "array",
                        "items": { "type": "integer" },
                        "minItems": 1,
                        "description": "One or more Student IDs belonging to the Class."
                    },
                    "is_quote": {
                        "type": "boolean",
                        "description": "True when the Observation is a verbatim Quote."
                    },
                    "is_milestone": {
                        "type": "boolean",
                        "description": "True when the Observation marks a developmental Milestone."
                    },
                    "starred": {
                        "type": "boolean",
                        "description": "True when bookmarked as Starred."
                    },
                    "context_text": {
                        "type": ["string", "null"],
                        "description": "Optional brief context or location (for example, 'Block Corner')."
                    },
                    "observed_at": {
                        "type": ["string", "null"],
                        "description": "Optional UTC RFC 3339 timestamp; defaults to now."
                    },
                    "tags": {
                        "type": "array",
                        "items": { "type": "string" },
                        "description": "Optional Domain Tag names (unknown tags are created automatically)."
                    }
                },
                "required": ["raw_text", "student_ids"],
                "additionalProperties": false
            }
        },
        {
            "name": "list_observations",
            "description": "List Observations for a Class with optional filters for Student, reporting month (YYYY-MM), since/until date bounds, and starred_only.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "class_id": {
                        "type": "integer",
                        "description": "Optional Class ID. Omit when exactly one active Class exists."
                    },
                    "student_id": {
                        "type": "integer",
                        "description": "Optional Student ID filter."
                    },
                    "month": {
                        "type": "string",
                        "description": "Optional reporting month in YYYY-MM format."
                    },
                    "since": {
                        "type": "string",
                        "description": "Optional inclusive lower bound (RFC 3339 timestamp or YYYY-MM-DD)."
                    },
                    "until": {
                        "type": "string",
                        "description": "Optional inclusive upper bound (RFC 3339 timestamp or YYYY-MM-DD)."
                    },
                    "starred_only": {
                        "type": "boolean",
                        "description": "When true, return only Starred Observations."
                    }
                },
                "additionalProperties": false
            }
        },
        {
            "name": "list_inbox_items",
            "description": "List Unsorted Inbox Items for a Class. By default returns only unresolved items.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "class_id": {
                        "type": "integer",
                        "description": "Optional Class ID. Omit when exactly one active Class exists."
                    },
                    "include_resolved": {
                        "type": "boolean",
                        "description": "When true, include already-resolved Inbox Items."
                    }
                },
                "additionalProperties": false
            }
        },
        {
            "name": "create_inbox_item",
            "description": "Create an Unsorted Inbox Item (source = 'mcp') for raw untriaged classroom text or voice transcripts.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "class_id": {
                        "type": "integer",
                        "description": "Optional Class ID. Omit when exactly one active Class exists."
                    },
                    "raw_text": {
                        "type": "string",
                        "description": "Raw untriaged note or transcript text."
                    },
                    "captured_at": {
                        "type": ["string", "null"],
                        "description": "Optional UTC RFC 3339 timestamp; defaults to now."
                    }
                },
                "required": ["raw_text"],
                "additionalProperties": false
            }
        },
        {
            "name": "resolve_inbox_item",
            "description": "Mark an Unsorted Inbox Item as resolved (for example, after splitting it into Observations via create_observation).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "inbox_item_id": {
                        "type": "integer",
                        "description": "ID of the Inbox Item to mark resolved."
                    }
                },
                "required": ["inbox_item_id"],
                "additionalProperties": false
            }
        }
    ])
}

#[derive(Debug, Deserialize, Default)]
struct ListClassesArgs {
    #[serde(default)]
    include_archived: bool,
}

#[derive(Debug, Deserialize)]
struct CreateClassArgs {
    name: String,
    academic_year: String,
}

#[derive(Debug, Deserialize)]
struct UpsertStudentsArgs {
    class_id: Option<ClassId>,
    students: Vec<UpsertStudent>,
}

#[derive(Debug, Deserialize)]
struct CreateObservationArgs {
    class_id: Option<ClassId>,
    raw_text: String,
    student_ids: Vec<StudentId>,
    #[serde(default)]
    is_quote: bool,
    #[serde(default)]
    is_milestone: bool,
    #[serde(default)]
    starred: bool,
    context_text: Option<String>,
    observed_at: Option<String>,
    #[serde(default)]
    tags: Vec<String>,
}

#[derive(Debug, Deserialize, Default)]
struct ListObservationsArgs {
    class_id: Option<ClassId>,
    student_id: Option<StudentId>,
    month: Option<YearMonth>,
    since: Option<String>,
    until: Option<String>,
    #[serde(default)]
    starred_only: bool,
}

#[derive(Debug, Deserialize, Default)]
struct ListInboxItemsArgs {
    class_id: Option<ClassId>,
    #[serde(default)]
    include_resolved: bool,
}

#[derive(Debug, Deserialize)]
struct CreateInboxItemArgs {
    class_id: Option<ClassId>,
    raw_text: String,
    captured_at: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ResolveInboxItemArgs {
    inbox_item_id: InboxItemId,
}

pub enum ToolDispatchOutcome {
    Result(Value),
    ProtocolError { code: i64, message: String },
}

pub fn dispatch_tool(store: &mut Store, name: &str, arguments: Value) -> ToolDispatchOutcome {
    let args = if arguments.is_null() {
        json!({})
    } else {
        arguments
    };

    match name {
        "list_classes" => match serde_json::from_value::<ListClassesArgs>(args) {
            Ok(parsed) => match store.list_classes(parsed.include_archived) {
                Ok(classes) => ToolDispatchOutcome::Result(tool_result_ok(&json!({
                    "classes": classes
                }))),
                Err(err) => ToolDispatchOutcome::Result(core_error_to_tool_result(&err)),
            },
            Err(err) => ToolDispatchOutcome::ProtocolError {
                code: ERR_INVALID_PARAMS,
                message: format!("invalid arguments for list_classes: {err}"),
            },
        },
        "create_class" => match serde_json::from_value::<CreateClassArgs>(args) {
            Ok(parsed) => {
                let input = CreateClass {
                    name: parsed.name,
                    academic_year: parsed.academic_year,
                };
                match store.create_class(&input) {
                    Ok(class) => ToolDispatchOutcome::Result(tool_result_ok(&json!({
                        "class": class
                    }))),
                    Err(err) => ToolDispatchOutcome::Result(core_error_to_tool_result(&err)),
                }
            }
            Err(err) => ToolDispatchOutcome::ProtocolError {
                code: ERR_INVALID_PARAMS,
                message: format!("invalid arguments for create_class: {err}"),
            },
        },
        "upsert_students" => match serde_json::from_value::<UpsertStudentsArgs>(args) {
            Ok(parsed) => match store.resolve_class_id(parsed.class_id) {
                Ok(class_id) => match store.upsert_students(class_id, &parsed.students) {
                    Ok(students) => ToolDispatchOutcome::Result(tool_result_ok(&json!({
                        "class_id": class_id,
                        "students": students
                    }))),
                    Err(err) => ToolDispatchOutcome::Result(core_error_to_tool_result(&err)),
                },
                Err(err) => ToolDispatchOutcome::Result(core_error_to_tool_result(&err)),
            },
            Err(err) => ToolDispatchOutcome::ProtocolError {
                code: ERR_INVALID_PARAMS,
                message: format!("invalid arguments for upsert_students: {err}"),
            },
        },
        "create_observation" => match serde_json::from_value::<CreateObservationArgs>(args) {
            Ok(parsed) => match store.resolve_class_id(parsed.class_id) {
                Ok(class_id) => {
                    let input = CreateObservation {
                        class_id,
                        raw_text: parsed.raw_text,
                        student_ids: parsed.student_ids,
                        is_quote: parsed.is_quote,
                        is_milestone: parsed.is_milestone,
                        starred: parsed.starred,
                        context_text: parsed.context_text,
                        observed_at: parsed.observed_at,
                        tags: parsed.tags,
                    };
                    match store.create_observation(&input) {
                        Ok(observation) => ToolDispatchOutcome::Result(tool_result_ok(&json!({
                            "observation": observation
                        }))),
                        Err(err) => ToolDispatchOutcome::Result(core_error_to_tool_result(&err)),
                    }
                }
                Err(err) => ToolDispatchOutcome::Result(core_error_to_tool_result(&err)),
            },
            Err(err) => ToolDispatchOutcome::ProtocolError {
                code: ERR_INVALID_PARAMS,
                message: format!("invalid arguments for create_observation: {err}"),
            },
        },
        "list_observations" => match serde_json::from_value::<ListObservationsArgs>(args) {
            Ok(parsed) => match store.resolve_class_id(parsed.class_id) {
                Ok(class_id) => {
                    let filter = ObservationFilter {
                        class_id,
                        student_id: parsed.student_id,
                        month: parsed.month,
                        since: parsed.since,
                        until: parsed.until,
                        starred_only: parsed.starred_only,
                        ..Default::default()
                    };
                    match store.list_observations(&filter) {
                        Ok(observations) => ToolDispatchOutcome::Result(tool_result_ok(&json!({
                            "class_id": class_id,
                            "observations": observations
                        }))),
                        Err(err) => ToolDispatchOutcome::Result(core_error_to_tool_result(&err)),
                    }
                }
                Err(err) => ToolDispatchOutcome::Result(core_error_to_tool_result(&err)),
            },
            Err(err) => ToolDispatchOutcome::ProtocolError {
                code: ERR_INVALID_PARAMS,
                message: format!("invalid arguments for list_observations: {err}"),
            },
        },
        "list_inbox_items" => match serde_json::from_value::<ListInboxItemsArgs>(args) {
            Ok(parsed) => match store.resolve_class_id(parsed.class_id) {
                Ok(class_id) => match store.list_inbox_items(class_id, parsed.include_resolved) {
                    Ok(inbox_items) => ToolDispatchOutcome::Result(tool_result_ok(&json!({
                        "class_id": class_id,
                        "inbox_items": inbox_items
                    }))),
                    Err(err) => ToolDispatchOutcome::Result(core_error_to_tool_result(&err)),
                },
                Err(err) => ToolDispatchOutcome::Result(core_error_to_tool_result(&err)),
            },
            Err(err) => ToolDispatchOutcome::ProtocolError {
                code: ERR_INVALID_PARAMS,
                message: format!("invalid arguments for list_inbox_items: {err}"),
            },
        },
        "create_inbox_item" => match serde_json::from_value::<CreateInboxItemArgs>(args) {
            Ok(parsed) => match store.resolve_class_id(parsed.class_id) {
                Ok(class_id) => {
                    let input = CreateInboxItem {
                        class_id,
                        raw_text: parsed.raw_text,
                        source: InboxItemSource::Mcp,
                        captured_at: parsed.captured_at,
                    };
                    match store.create_inbox_item(&input) {
                        Ok(inbox_item) => ToolDispatchOutcome::Result(tool_result_ok(&json!({
                            "inbox_item": inbox_item
                        }))),
                        Err(err) => ToolDispatchOutcome::Result(core_error_to_tool_result(&err)),
                    }
                }
                Err(err) => ToolDispatchOutcome::Result(core_error_to_tool_result(&err)),
            },
            Err(err) => ToolDispatchOutcome::ProtocolError {
                code: ERR_INVALID_PARAMS,
                message: format!("invalid arguments for create_inbox_item: {err}"),
            },
        },
        "resolve_inbox_item" => match serde_json::from_value::<ResolveInboxItemArgs>(args) {
            Ok(parsed) => match store.resolve_inbox_item(parsed.inbox_item_id) {
                Ok(inbox_item) => ToolDispatchOutcome::Result(tool_result_ok(&json!({
                    "inbox_item": inbox_item
                }))),
                Err(err) => ToolDispatchOutcome::Result(core_error_to_tool_result(&err)),
            },
            Err(err) => ToolDispatchOutcome::ProtocolError {
                code: ERR_INVALID_PARAMS,
                message: format!("invalid arguments for resolve_inbox_item: {err}"),
            },
        },
        unknown => ToolDispatchOutcome::ProtocolError {
            code: ERR_INVALID_PARAMS,
            message: format!("unknown tool: {unknown}"),
        },
    }
}

fn core_error_to_tool_result(err: &CoreError) -> Value {
    match err {
        CoreError::AmbiguousActiveClass(classes) => {
            let summary: Vec<Value> = classes
                .iter()
                .map(|c| {
                    json!({
                        "id": c.id,
                        "name": c.name,
                        "academic_year": c.academic_year,
                    })
                })
                .collect();
            tool_result_err(&err.to_string(), Some(json!({ "active_classes": summary })))
        }
        other => tool_result_err(&other.to_string(), None),
    }
}
