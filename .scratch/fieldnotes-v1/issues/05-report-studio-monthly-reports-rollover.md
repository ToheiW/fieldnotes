# 05: Report Studio — Monthly Reports, `Used ✓`, Rollover & Overwrite Guards

**What to build:** Deliver the complete month-end **Report** drafting and review workspace across `fieldnotes-core`, `fieldnotes-app`, and `fieldnotes-mcp`. The teacher can open the 3-column **Report Studio** to track class completion (`To Do`, `Draft`, `Done`), inspect each **Student**'s monthly **Observations** and **Quotes** with per-**Student** `Used ✓` state, compare against the previous month's **Report**, edit single-narrative prose with live word count and auto-save, mark **Reports** `Done`, and copy final prose for the school template. Meanwhile, `fieldnotes-mcp` exposes coverage + report status, prior **Reports**, late-month unused rollover queries, and overwrite-guarded draft saving.

**Blocked by:** 04: Coverage Radar, Sidebar Filters & Full-Class Search (`⌘F`)

**Status:** resolved

- [x] Schema and `fieldnotes-core` store monthly **Reports** keyed by unique `(student_id, month)` with `status` (`todo`, `draft`, `done`), `draft_text`, `teacher_edited`, and `updated_at`, plus `report_observations` (`report_id`, `observation_id`) tracking `Used ✓` strictly per **Report** (so marking a shared multi-**Student** **Observation** used for Lucas leaves it unused for Mia, and allowing unused late-prior-month **Observations** to attach to the next month's **Report**).
- [x] Only explicit teacher action in **Report Studio** can transition a **Report** to `done` (or reopen `done` to `draft`). Editing a draft in **Report Studio** marks `teacher_edited = true`. `save_report_draft` never sets `done` and returns a structured conflict error when attempting to overwrite a `done` **Report** or a `teacher_edited` `draft` unless explicitly called with `force: true`.
- [x] `list_observations` supports `include_prior_unused` alongside `month` (pulling unused **Observations** from late in the preceding calendar month after that month's finalized **Report** or tail window) and `include_used`, annotating each returned **Observation** with per-**Student** `used_in_report` state.
- [x] **Report Studio** renders a 3-column workspace: (1) left **Class** progress checklist (`X / Y Done` progress bar, student search, `To Do` / `Draft` / `Done` indicators), (2) middle evidence stream for the selected **Student** showing standalone **Observations** and **Quotes** with clickable `Used ✓` toggles, and (3) right single-narrative **Report** editor with live word count, auto-save status, `Compare Prev Month` read-only toggle, `Mark Done ✓` toggle, and one-click `Copy for School Template` clipboard action.
- [x] `fieldnotes-mcp` exposes `list_students_with_coverage(class_id?, month)` (combining **Coverage Radar** counts/threshold status with each **Student**'s **Report** status), `get_previous_report(student_id, month)` (returning prior text, status, and used observation IDs), `save_report_draft(student_id, month, draft_text, used_observation_ids, force?)`, and extended `list_observations`.
- [x] Real in-memory SQLite tests verify per-**Student** `Used ✓` isolation on multi-**Student** **Observations**, late-month rollover queries and linking, `Done` and `teacher_edited` overwrite guards (both rejected without `force` and allowed with `force: true`), pure view-model transitions, and MCP JSON-RPC dispatch; `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` pass cleanly.

## Comments

- Landed on `feat/fieldnotes-v1` at `93fcbf8` (with code-review fixes at `411b50b`).
