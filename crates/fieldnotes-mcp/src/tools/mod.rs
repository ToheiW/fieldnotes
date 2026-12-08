mod definitions;
mod handlers;

use fieldnotes_core::{CoreError, Store};
use serde_json::{Value, json};

pub use definitions::tool_definitions;

use crate::protocol::{ERR_INVALID_PARAMS, tool_result_err};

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
        "list_classes" => handlers::list_classes(store, args),
        "create_class" => handlers::create_class(store, args),
        "upsert_students" => handlers::upsert_students(store, args),
        "list_students_with_coverage" => handlers::list_students_with_coverage(store, args),
        "create_observation" => handlers::create_observation(store, args),
        "list_observations" => handlers::list_observations(store, args),
        "list_inbox_items" => handlers::list_inbox_items(store, args),
        "create_inbox_item" => handlers::create_inbox_item(store, args),
        "resolve_inbox_item" => handlers::resolve_inbox_item(store, args),
        "group_observations" => handlers::group_observations(store, args),
        "get_previous_report" => handlers::get_previous_report(store, args),
        "save_report_draft" => handlers::save_report_draft(store, args),
        unknown => ToolDispatchOutcome::ProtocolError {
            code: ERR_INVALID_PARAMS,
            message: format!("unknown tool: {unknown}"),
        },
    }
}

pub(crate) fn core_error_to_tool_result(err: &CoreError) -> Value {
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
        CoreError::ReportOverwriteConflict {
            report_id,
            student_id,
            month,
            status,
            teacher_edited,
            reason,
        } => tool_result_err(
            &err.to_string(),
            Some(json!({
                "code": "report_overwrite_conflict",
                "report_id": report_id,
                "student_id": student_id,
                "month": month,
                "status": status,
                "teacher_edited": teacher_edited,
                "reason": reason,
                "force_required": true,
            })),
        ),
        CoreError::CollationConflict {
            student_id,
            month,
            group_id,
            observation_ids,
            reason,
        } => tool_result_err(
            &err.to_string(),
            Some(json!({
                "code": "collation_conflict",
                "student_id": student_id,
                "month": month,
                "group_id": group_id,
                "observation_ids": observation_ids,
                "reason": reason,
                "force_required": true,
            })),
        ),
        other => tool_result_err(&other.to_string(), None),
    }
}
