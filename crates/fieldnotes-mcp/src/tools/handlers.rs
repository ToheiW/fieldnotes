use fieldnotes_core::{
    ClassId, CollationGroupType, CreateClass, CreateInboxItem, CreateObservation,
    GroupObservations, InboxItemId, InboxItemSource, ObservationFilter, ObservationId,
    SaveReportDraft, Store, StudentId, UpsertStudent, YearMonth,
};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::protocol::{ERR_INVALID_PARAMS, tool_result_ok};
use crate::tools::{ToolDispatchOutcome, core_error_to_tool_result};

fn default_true() -> bool {
    true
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
struct ListStudentsWithCoverageArgs {
    class_id: Option<ClassId>,
    month: YearMonth,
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

#[derive(Debug, Deserialize)]
struct ListObservationsArgs {
    class_id: Option<ClassId>,
    student_id: Option<StudentId>,
    month: Option<YearMonth>,
    since: Option<String>,
    until: Option<String>,
    #[serde(default)]
    include_prior_unused: bool,
    #[serde(default = "default_true")]
    include_used: bool,
    #[serde(default)]
    include_duplicates: bool,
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

#[derive(Debug, Deserialize)]
struct GroupObservationsArgs {
    student_id: StudentId,
    month: YearMonth,
    group_type: CollationGroupType,
    observation_ids: Vec<ObservationId>,
    summary_text: Option<String>,
    #[serde(default)]
    force: bool,
}

#[derive(Debug, Deserialize)]
struct GetPreviousReportArgs {
    student_id: StudentId,
    month: YearMonth,
}

#[derive(Debug, Deserialize)]
struct SaveReportDraftArgs {
    student_id: StudentId,
    month: YearMonth,
    draft_text: String,
    used_observation_ids: Vec<ObservationId>,
    #[serde(default)]
    force: bool,
}

pub fn list_classes(store: &Store, args: Value) -> ToolDispatchOutcome {
    match serde_json::from_value::<ListClassesArgs>(args) {
        Ok(parsed) => match store.list_classes(parsed.include_archived) {
            Ok(classes) => ToolDispatchOutcome::Result(tool_result_ok(&json!({
                "classes": classes
            }))),
            Err(err) => ToolDispatchOutcome::Result(core_error_to_tool_result(&err)),
        },
        Err(err) => invalid_params("list_classes", err),
    }
}

pub fn create_class(store: &mut Store, args: Value) -> ToolDispatchOutcome {
    match serde_json::from_value::<CreateClassArgs>(args) {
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
        Err(err) => invalid_params("create_class", err),
    }
}

pub fn upsert_students(store: &mut Store, args: Value) -> ToolDispatchOutcome {
    match serde_json::from_value::<UpsertStudentsArgs>(args) {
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
        Err(err) => invalid_params("upsert_students", err),
    }
}

pub fn list_students_with_coverage(store: &Store, args: Value) -> ToolDispatchOutcome {
    match serde_json::from_value::<ListStudentsWithCoverageArgs>(args) {
        Ok(parsed) => match store.resolve_class_id(parsed.class_id) {
            Ok(class_id) => match store.list_students_with_coverage(class_id, parsed.month) {
                Ok(students) => ToolDispatchOutcome::Result(tool_result_ok(&json!({
                    "class_id": class_id,
                    "month": parsed.month,
                    "students": students
                }))),
                Err(err) => ToolDispatchOutcome::Result(core_error_to_tool_result(&err)),
            },
            Err(err) => ToolDispatchOutcome::Result(core_error_to_tool_result(&err)),
        },
        Err(err) => invalid_params("list_students_with_coverage", err),
    }
}

pub fn create_observation(store: &mut Store, args: Value) -> ToolDispatchOutcome {
    match serde_json::from_value::<CreateObservationArgs>(args) {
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
        Err(err) => invalid_params("create_observation", err),
    }
}

pub fn list_observations(store: &Store, args: Value) -> ToolDispatchOutcome {
    match serde_json::from_value::<ListObservationsArgs>(args) {
        Ok(parsed) => match store.resolve_class_id(parsed.class_id) {
            Ok(class_id) => {
                let filter = ObservationFilter {
                    class_id,
                    student_id: parsed.student_id,
                    month: parsed.month,
                    since: parsed.since,
                    until: parsed.until,
                    include_prior_unused: parsed.include_prior_unused,
                    include_used: parsed.include_used,
                    include_duplicates: parsed.include_duplicates,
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
        Err(err) => invalid_params("list_observations", err),
    }
}

pub fn list_inbox_items(store: &Store, args: Value) -> ToolDispatchOutcome {
    match serde_json::from_value::<ListInboxItemsArgs>(args) {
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
        Err(err) => invalid_params("list_inbox_items", err),
    }
}

pub fn create_inbox_item(store: &mut Store, args: Value) -> ToolDispatchOutcome {
    match serde_json::from_value::<CreateInboxItemArgs>(args) {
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
        Err(err) => invalid_params("create_inbox_item", err),
    }
}

pub fn resolve_inbox_item(store: &mut Store, args: Value) -> ToolDispatchOutcome {
    match serde_json::from_value::<ResolveInboxItemArgs>(args) {
        Ok(parsed) => match store.resolve_inbox_item(parsed.inbox_item_id) {
            Ok(inbox_item) => ToolDispatchOutcome::Result(tool_result_ok(&json!({
                "inbox_item": inbox_item
            }))),
            Err(err) => ToolDispatchOutcome::Result(core_error_to_tool_result(&err)),
        },
        Err(err) => invalid_params("resolve_inbox_item", err),
    }
}

pub fn group_observations(store: &mut Store, args: Value) -> ToolDispatchOutcome {
    match serde_json::from_value::<GroupObservationsArgs>(args) {
        Ok(parsed) => {
            let input = GroupObservations {
                student_id: parsed.student_id,
                month: parsed.month,
                group_type: parsed.group_type,
                observation_ids: parsed.observation_ids,
                summary_text: parsed.summary_text,
                force: parsed.force,
            };
            match store.group_observations(&input) {
                Ok(group) => ToolDispatchOutcome::Result(tool_result_ok(&json!({
                    "group": group
                }))),
                Err(err) => ToolDispatchOutcome::Result(core_error_to_tool_result(&err)),
            }
        }
        Err(err) => invalid_params("group_observations", err),
    }
}

pub fn get_previous_report(store: &Store, args: Value) -> ToolDispatchOutcome {
    match serde_json::from_value::<GetPreviousReportArgs>(args) {
        Ok(parsed) => match store.get_previous_report(parsed.student_id, parsed.month) {
            Ok(report) => ToolDispatchOutcome::Result(tool_result_ok(&json!({
                "student_id": parsed.student_id,
                "month": parsed.month,
                "previous_month": parsed.month.prev(),
                "report": report
            }))),
            Err(err) => ToolDispatchOutcome::Result(core_error_to_tool_result(&err)),
        },
        Err(err) => invalid_params("get_previous_report", err),
    }
}

pub fn save_report_draft(store: &mut Store, args: Value) -> ToolDispatchOutcome {
    match serde_json::from_value::<SaveReportDraftArgs>(args) {
        Ok(parsed) => {
            let input = SaveReportDraft {
                student_id: parsed.student_id,
                month: parsed.month,
                draft_text: parsed.draft_text,
                used_observation_ids: parsed.used_observation_ids,
                force: parsed.force,
            };
            match store.save_report_draft(&input) {
                Ok(report) => ToolDispatchOutcome::Result(tool_result_ok(&json!({
                    "report": report
                }))),
                Err(err) => ToolDispatchOutcome::Result(core_error_to_tool_result(&err)),
            }
        }
        Err(err) => invalid_params("save_report_draft", err),
    }
}

fn invalid_params(tool_name: &str, err: serde_json::Error) -> ToolDispatchOutcome {
    ToolDispatchOutcome::ProtocolError {
        code: ERR_INVALID_PARAMS,
        message: format!("invalid arguments for {tool_name}: {err}"),
    }
}
