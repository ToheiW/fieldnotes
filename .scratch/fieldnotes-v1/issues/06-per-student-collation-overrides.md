# 06: Per-Student Collation — Progressions, Duplicate Clusters & Manual Overrides

**What to build:** Add MCP-driven collation of **Observations** into per-**Student** **Progressions** and **Duplicate Clusters**, surfaced in **Report Studio** with lightweight manual overrides that stay durable across MCP re-runs. An external AI client can fold near-duplicates and collapse multi-date growth arcs for one **Student** without hiding or mutating shared **Observations** for another **Student**, while the teacher can inspect, expand, edit, or un-fold groups directly in **Report Studio** and see **Coverage Radar** automatically exclude folded duplicates.

**Blocked by:** 05: Report Studio — Monthly Reports, `Used ✓`, Rollover & Overwrite Guards

**Status:** resolved

- [x] Schema and `fieldnotes-core` store **Progressions** and **Duplicate Clusters** scoped strictly to `(student_id, month)` with `group_type` (`progression` | `duplicate_cluster`), `summary_text`, `teacher_edited`, and child links enforcing at-most-one group per `(student_id, month, observation_id)` without mutating the underlying **Observation** for other **Students**.
- [x] `fieldnotes-core` tracks teacher overrides (editing a **Progression** summary, removing an **Observation** from a **Progression**, or un-folding a duplicate out of a **Duplicate Cluster**), and `group_observations` refuses to clobber `teacher_edited` groups or un-folded override markers on re-collation unless explicitly called with `force: true` (while cleanly replacing unlocked MCP groups).
- [x] **Coverage Radar** monthly counts, `list_students_with_coverage`, and `list_observations(include_duplicates: false)` exclude **Observations** folded into a **Duplicate Cluster** for that specific `(Student, Month)`, while preserving them for other linked **Students** and allowing `include_duplicates: true` to inspect them.
- [x] **Report Studio**'s middle column renders **Progressions** (chronological merged cards showing constituent dated **Observations** + summary), expandable muted **Duplicate Clusters** (collapsed by default so raw history is never destroyed), and standalone ungrouped **Observations** / **Quotes**, each with inline manual override controls (edit summary, remove from **Progression**, un-fold duplicate).
- [x] `fieldnotes-mcp` exposes `group_observations(student_id, month, group_type, observation_ids, summary_text?, force?)` and includes per-**Student** group metadata in `list_observations`.
- [x] Real in-memory SQLite tests verify multi-**Student** isolation (folding/grouping for Lucas does not hide or affect Mia's counts or evidence), at-most-one-group enforcement, durable `teacher_edited` and un-fold protection across MCP re-runs, duplicate exclusion in **Coverage Radar**, pure view-model transitions, and MCP JSON-RPC dispatch; `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` pass cleanly.

## Comments

- Landed on `feat/fieldnotes-v1` at `a594c67` (with code-review fixes at `411b50b`).
