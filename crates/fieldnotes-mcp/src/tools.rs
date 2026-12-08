use fieldnotes_core::{ClassId, CoreError, CreateClass, Store, UpsertStudent};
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
