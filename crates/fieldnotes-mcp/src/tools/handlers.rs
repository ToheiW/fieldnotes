use fieldnotes_core::{
    ClassId, CollationGroupType, CoreError, CreateClass, CreateInboxItem, CreateObservation,
    GroupObservations, InboxItemId, InboxItemSource, ObservationFilter, ObservationId,
    SaveReportDraft, Store, StudentId, UpsertStudent, YearMonth,
};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer};
use serde_json::{Value, json};

use crate::protocol::{ERR_INVALID_PARAMS, tool_result_ok};
use crate::tools::{ToolDispatchOutcome, core_error_to_tool_result};

fn default_true() -> bool {
    true
}

/// Deserializes a JSON field where omission -> `None`, explicit `null` -> `Some(None)`,
/// and a string value -> `Some(Some(value))`.
fn deserialize_optional_nullable<'de, D>(
    deserializer: D,
) -> Result<Option<Option<String>>, D::Error>
where
    D: Deserializer<'de>,
{
    Option::<String>::deserialize(deserializer).map(Some)
}

#[derive(Debug, Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct ListClassesArgs {
    #[serde(default)]
    include_archived: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CreateClassArgs {
    name: String,
    academic_year: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct UpsertStudentItem {
    full_name: String,
    short_name: String,
    #[serde(default, deserialize_with = "deserialize_optional_nullable")]
    nickname: Option<Option<String>>,
    pronouns: Option<String>,
    avatar_color: Option<String>,
    active: Option<bool>,
}

impl From<UpsertStudentItem> for UpsertStudent {
    fn from(item: UpsertStudentItem) -> Self {
        Self {
            full_name: item.full_name,
            short_name: item.short_name,
            nickname: item.nickname,
            pronouns: item.pronouns,
            avatar_color: item.avatar_color,
            active: item.active,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct UpsertStudentsArgs {
    class_id: Option<ClassId>,
    students: Vec<UpsertStudentItem>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ListStudentsWithCoverageArgs {
    class_id: Option<ClassId>,
    month: YearMonth,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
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
#[serde(deny_unknown_fields)]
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
#[serde(deny_unknown_fields)]
struct ListInboxItemsArgs {
    class_id: Option<ClassId>,
    #[serde(default)]
    include_resolved: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CreateInboxItemArgs {
    class_id: Option<ClassId>,
    raw_text: String,
    captured_at: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ResolveInboxItemArgs {
    inbox_item_id: InboxItemId,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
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
#[serde(deny_unknown_fields)]
struct GetPreviousReportArgs {
    student_id: StudentId,
    month: YearMonth,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SaveReportDraftArgs {
    student_id: StudentId,
    month: YearMonth,
    draft_text: String,
    used_observation_ids: Vec<ObservationId>,
    #[serde(default)]
    force: bool,
}

fn run_tool<A, F>(tool_name: &str, args: Value, action: F) -> ToolDispatchOutcome
where
    A: DeserializeOwned,
    F: FnOnce(A) -> Result<Value, CoreError>,
{
    match serde_json::from_value::<A>(args) {
        Ok(parsed) => match action(parsed) {
            Ok(payload) => ToolDispatchOutcome::Result(tool_result_ok(&payload)),
            Err(err) => ToolDispatchOutcome::Result(core_error_to_tool_result(&err)),
        },
        Err(err) => ToolDispatchOutcome::ProtocolError {
            code: ERR_INVALID_PARAMS,
            message: format!("invalid arguments for {tool_name}: {err}"),
        },
    }
}

pub fn list_classes(store: &Store, args: Value) -> ToolDispatchOutcome {
    run_tool::<ListClassesArgs, _>("list_classes", args, |parsed| {
        let classes = store.list_classes(parsed.include_archived)?;
        Ok(json!({ "classes": classes }))
    })
}

pub fn create_class(store: &mut Store, args: Value) -> ToolDispatchOutcome {
    run_tool::<CreateClassArgs, _>("create_class", args, |parsed| {
        let class = store.create_class(&CreateClass {
            name: parsed.name,
            academic_year: parsed.academic_year,
        })?;
        Ok(json!({ "class": class }))
    })
}

pub fn upsert_students(store: &mut Store, args: Value) -> ToolDispatchOutcome {
    run_tool::<UpsertStudentsArgs, _>("upsert_students", args, |parsed| {
        let class_id = store.resolve_class_id(parsed.class_id)?;
        let inputs: Vec<UpsertStudent> = parsed.students.into_iter().map(Into::into).collect();
        let students = store.upsert_students(class_id, &inputs)?;
        Ok(json!({ "class_id": class_id, "students": students }))
    })
}

pub fn list_students_with_coverage(store: &Store, args: Value) -> ToolDispatchOutcome {
    run_tool::<ListStudentsWithCoverageArgs, _>("list_students_with_coverage", args, |parsed| {
        let class_id = store.resolve_class_id(parsed.class_id)?;
        let students = store.list_students_with_coverage(class_id, parsed.month)?;
        Ok(json!({
            "class_id": class_id,
            "month": parsed.month,
            "students": students
        }))
    })
}

pub fn create_observation(store: &mut Store, args: Value) -> ToolDispatchOutcome {
    run_tool::<CreateObservationArgs, _>("create_observation", args, |parsed| {
        let class_id = store.resolve_class_id(parsed.class_id)?;
        let observation = store.create_observation(&CreateObservation {
            class_id,
            raw_text: parsed.raw_text,
            student_ids: parsed.student_ids,
            is_quote: parsed.is_quote,
            is_milestone: parsed.is_milestone,
            starred: parsed.starred,
            context_text: parsed.context_text,
            observed_at: parsed.observed_at,
            tags: parsed.tags,
        })?;
        Ok(json!({ "observation": observation }))
    })
}

pub fn list_observations(store: &Store, args: Value) -> ToolDispatchOutcome {
    run_tool::<ListObservationsArgs, _>("list_observations", args, |parsed| {
        let class_id = store.resolve_class_id(parsed.class_id)?;
        let observations = store.list_observations(&ObservationFilter {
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
        })?;
        Ok(json!({
            "class_id": class_id,
            "observations": observations
        }))
    })
}

pub fn list_inbox_items(store: &Store, args: Value) -> ToolDispatchOutcome {
    run_tool::<ListInboxItemsArgs, _>("list_inbox_items", args, |parsed| {
        let class_id = store.resolve_class_id(parsed.class_id)?;
        let inbox_items = store.list_inbox_items(class_id, parsed.include_resolved)?;
        Ok(json!({
            "class_id": class_id,
            "inbox_items": inbox_items
        }))
    })
}

pub fn create_inbox_item(store: &mut Store, args: Value) -> ToolDispatchOutcome {
    run_tool::<CreateInboxItemArgs, _>("create_inbox_item", args, |parsed| {
        let class_id = store.resolve_class_id(parsed.class_id)?;
        let inbox_item = store.create_inbox_item(&CreateInboxItem {
            class_id,
            raw_text: parsed.raw_text,
            source: InboxItemSource::Mcp,
            captured_at: parsed.captured_at,
        })?;
        Ok(json!({ "inbox_item": inbox_item }))
    })
}

pub fn resolve_inbox_item(store: &mut Store, args: Value) -> ToolDispatchOutcome {
    run_tool::<ResolveInboxItemArgs, _>("resolve_inbox_item", args, |parsed| {
        let inbox_item = store.resolve_inbox_item(parsed.inbox_item_id)?;
        Ok(json!({ "inbox_item": inbox_item }))
    })
}

pub fn group_observations(store: &mut Store, args: Value) -> ToolDispatchOutcome {
    run_tool::<GroupObservationsArgs, _>("group_observations", args, |parsed| {
        let group = store.group_observations(&GroupObservations {
            student_id: parsed.student_id,
            month: parsed.month,
            group_type: parsed.group_type,
            observation_ids: parsed.observation_ids,
            summary_text: parsed.summary_text,
            force: parsed.force,
        })?;
        Ok(json!({ "group": group }))
    })
}

pub fn get_previous_report(store: &Store, args: Value) -> ToolDispatchOutcome {
    run_tool::<GetPreviousReportArgs, _>("get_previous_report", args, |parsed| {
        let report = store.get_previous_report(parsed.student_id, parsed.month)?;
        Ok(json!({
            "student_id": parsed.student_id,
            "month": parsed.month,
            "previous_month": parsed.month.prev(),
            "report": report
        }))
    })
}

pub fn save_report_draft(store: &mut Store, args: Value) -> ToolDispatchOutcome {
    run_tool::<SaveReportDraftArgs, _>("save_report_draft", args, |parsed| {
        let report = store.save_report_draft(&SaveReportDraft {
            student_id: parsed.student_id,
            month: parsed.month,
            draft_text: parsed.draft_text,
            used_observation_ids: parsed.used_observation_ids,
            force: parsed.force,
        })?;
        Ok(json!({ "report": report }))
    })
}
