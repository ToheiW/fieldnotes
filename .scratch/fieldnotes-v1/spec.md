# FieldNotes v1 — Classroom Observation Journal & MCP Report Studio

Status: ready-for-agent

## Problem Statement

An early-years classroom teacher captures dozens of fleeting, unstructured moments every week — verbatim **Quotes**, developmental **Milestones**, self-help breakthroughs, and shared social play across 15–20 young **Students**. Because the teacher is on their feet during class, capturing observations with more than a few seconds of friction causes moments to be forgotten, quiet **Students** to be under-observed, and rough phone/voice dumps to pile up unprocessed.

At the end of every calendar month, turning those scattered raw notes into polished, non-repetitive monthly **Reports** for every **Student** is slow and error-prone: near-duplicate notes clutter the timeline, multi-week growth progressions are scattered across separate dates, multi-**Student** observations are hard to track per child, late-month moments captured after a prior **Report** was finalized get lost, and repeating a **Quote** or phrasing from last month undermines report quality.

## Solution

FieldNotes v1 is a strictly single-teacher, local-first macOS desktop application paired with a headless local MCP server sharing the same SQLite WAL database. It separates classroom documentation into two focused modes:

1. **Daily Log (5-second daily capture & triage):** Fast in-app quick capture (`⌘K`) with `@Student` and `#tag` autocomplete, clean prose extraction, **Quote** and **Milestone** markers, optional backdating, a dedicated **Unsorted** inbox for raw **Inbox Items** (student-less fragments, pasted dumps, or MCP-ingested transcripts), full-**Class** search (`⌘F`), and a **Coverage Radar** sidebar that keeps under-observed **Students** visible before report week.
2. **Report Studio (month-end synthesis via external MCP):** An external AI client connects to `fieldnotes-mcp` (optionally alongside sibling MCP servers such as Lesson Vault and Photo Manager) to collate a **Student**'s **Observations** into per-**Student** **Progressions** and **Duplicate Clusters**, inspect the previous month's **Report**, and write monthly **Report** drafts back to SQLite. The desktop app automatically live-reloads those updates, lets the teacher review collated evidence, make protected manual overrides, compare against the prior month, edit and mark **Reports** `Done`, and copy final prose cleanly into the school's reporting template.

## User Stories

### Classes, Rosters & Configuration

1. As a teacher, I want to create a **Class** scoped to an academic year (for example, `N2 · 2026–27`), so that each school year starts clean without losing historical rosters or **Reports**.
2. As a teacher, I want to maintain multiple **Classes** and switch between active **Classes** and calendar months from the top bar, so that I can manage more than one group or review past months easily.
3. As a teacher, I want to archive a **Class** at the end of the academic year, so that completed cohorts stay out of my daily switcher while remaining preserved for reference.
4. As a teacher, I want to add, edit, and deactivate **Students** within a **Class** through an in-app Settings/Roster sheet, so that mid-year arrivals and departures stay accurate without deleting historical **Observations**.
5. As a teacher, I want to store each **Student**'s full name, class-unique short name (for `@mentions`), optional nickname, avatar color, and pronouns (`he/him`, `she/her`, `they/them`, or custom), so that two children with the same first name are disambiguated and MCP drafts never guess pronouns incorrectly.
6. As a teacher, I want to bulk-create a **Class** and upsert an entire **Student** roster through MCP tools, so that I can paste my class list into an AI assistant at the start of the year instead of typing 16+ **Students** by hand.
7. As a teacher, I want starter **Domain Tags** (`Self-Help`, `Social`, `Inquiry`, `Language`, `Motor`, `Numeracy`) pre-seeded on first launch and editable in Settings, so that FieldNotes is immediately usable while remaining adaptable to my classroom's vocabulary.
8. As a teacher, I want to configure the **Coverage Radar** monthly target threshold (defaulting to 3) in Settings, so that low-coverage warnings match my school's reporting expectations.

### Daily Capture & Unsorted Inbox

9. As a teacher, I want to open an in-app quick-capture modal with `⌘K` from anywhere in FieldNotes, so that I can log an **Observation** in under five seconds without leaving my keyboard.
10. As a teacher, I want inline `@Student` autocomplete matching `short_name` and `nickname` inside quick capture, so that I can attach one or multiple **Students** to an **Observation** without manual menus.
11. As a teacher, I want quick-tap **Student** avatar chips inside quick capture, so that I can also attach **Students** with a single click when using the mouse.
12. As a teacher, I want inline `#tag` autocomplete that automatically creates unknown **Domain Tags** on save, so that capturing a new theme never forces me into a settings screen.
13. As a teacher, I want quick capture to strip `#tags` and leading-only `@mentions` into structured pills while keeping mid-sentence `@mentions` as readable plain names in the stored text, so that saved **Observations** read like clean prose.
14. As a teacher, I want to mark an **Observation** as a verbatim **Quote** and/or toggle a **Milestone** flag and **Starred** bookmark during capture, so that spoken quotes, breakthroughs, and must-include report moments are distinct from **Domain Tags**.
15. As a teacher, I want to optionally attach brief context or location text to an **Observation**, so that I can capture where a **Quote** or moment happened when it adds meaning without making it mandatory.
16. As a teacher, I want `observed_at` to default to now with a quick `Today / Yesterday / Custom date` backdating control, so that I can log morning or previous-day moments accurately after school.
17. As a teacher, I want saving a quick-capture entry with zero **Students** attached to automatically create an **Inbox Item** in **Unsorted**, so that a rushed thought is never blocked by validation or lost.
18. As a teacher, I want to paste a raw multi-moment text dump (such as phone notes, WeChat messages, or a voice transcript) into **Unsorted** as an **Inbox Item**, so that I can offload rough captures after class and triage them later.
19. As a teacher, I want to triage an **Inbox Item** inside **Unsorted** by converting it into one or more **Observations** (assigning **Students**, **Domain Tags**, **Quote**/**Milestone** flags, and date) or dismissing it, so that every **Observation** in the Daily Log is clean and linked to at least one **Student**.
20. As a teacher, I want my AI client to list, ingest, and resolve **Inbox Items** into structured **Observations** via MCP, so that messy voice transcripts can be split and tagged automatically.

### Daily Log, Search & Coverage Radar

21. As a teacher, I want to view the Daily Log as a chronological stream of **Observations** grouped by date (`Today`, `Yesterday`, and calendar dates) for the selected **Class** and month, so that I can review the week at a glance.
22. As a teacher, I want multi-**Student** **Observations** to render as a single card displaying all linked **Students** together, so that shared social moments stay intact rather than being duplicated across cards.
23. As a teacher, I want verbatim **Quotes** to have a distinct warm-tinted card treatment and **Milestones**, **Domain Tags**, and **Starred** bookmarks to be clearly visible on each card, so that standout moments jump off the page when scanning.
24. As a teacher, I want to inline-edit, star/unstar, or delete an **Observation** directly from the Daily Log, so that typos or wrong student tags are effortless to fix.
25. As a teacher, I want sidebar filters for `All Observations`, `Unsorted` (with live unread count badge), and `Starred`, plus **Domain Tag** and **Student** filters, so that I can focus on exactly what I need.
26. As a teacher, I want a **Coverage Radar** in the Daily Log sidebar listing every active **Student** with their monthly non-duplicate **Observation** count, status indicator (`0` muted/red, below target warm amber, at/above target green), and sorted lowest-count first (tie-broken alphabetically), so that quiet **Students** float to the top before report week.
27. As a teacher, I want clicking a **Student** in **Coverage Radar** to filter the Daily Log feed to that **Student**, so that I can quickly inspect what I have already logged for them.
28. As a teacher, I want `⌘F` Search to query **Observations** across the entire active **Class** across all months (matching text, context, **Student** names, and **Domain Tags**), so that I can locate past moments regardless of which month is currently selected.

### Monthly MCP Collation & Report Studio

29. As a teacher, I want a two-mode top bar switching cleanly between **Daily Log** and **Report Studio**, so that capture and report writing have focused workspaces without redundant tabs.
30. As a teacher, I want the left column of **Report Studio** to show every active **Student** in the selected **Class** with a monthly completion bar (`X / Y Done`), search filter, and per-**Student** **Report** status (`To Do`, `Draft`, `Done`), so that I always know how much of the class remains.
31. As a teacher, I want `fieldnotes-mcp` to expose coverage counts, **Observations**, **Starred** flags, **Quotes**, **Milestones**, **Domain Tags**, and prior **Reports** for a **Class** and month, so that my external AI client can collate notes and draft monthly **Reports** using whatever school template I instruct it to follow.
32. As a teacher, I want `list_observations` in `fieldnotes-mcp` to support an optional `include_prior_unused` window and date range filters, so that unused **Observations** logged late in the previous month after that month's **Report** was finalized can still be pulled into the new month's **Report**.
33. As a teacher, I want `fieldnotes-mcp` to record **Progressions** (chronological related **Observations** + summary text) and **Duplicate Clusters** (folded near-duplicates) strictly scoped per `(Student, Month)`, so that folding or grouping a shared **Observation** for one **Student** never hides or alters it for another **Student**.
34. As a teacher, I want the middle column of **Report Studio** to display the selected **Student**'s **Progressions**, expandable muted **Duplicate Clusters**, and standalone **Observations** / **Quotes** with `Used ✓` badges, so that I can verify every piece of evidence behind a draft without losing raw history.
35. As a teacher, I want lightweight manual override controls in **Report Studio** (un-folding a duplicate, removing an **Observation** from a **Progression**, editing a **Progression** summary, and toggling `Used ✓` on an **Observation**), so that I can fix an AI grouping mistake in seconds without reopening an AI chat.
36. As a teacher, I want any **Progression** or **Duplicate Cluster** I manually edit or un-fold to be flagged as teacher-edited so subsequent MCP re-collations preserve my overrides unless explicitly forced, so that re-running collation later in the week never undoes my fixes.
37. As a teacher, I want `Used ✓` status to be tracked per **Report** (and therefore per **Student**), so that using a shared **Observation** in Lucas's **Report** leaves it available and unused for Mia's **Report**, while preventing a **Quote** from being repeated in the same **Student**'s future **Reports**.
38. As a teacher, I want the right column of **Report Studio** to provide a clean single-narrative **Report** editor with live word count, auto-save status, a `Compare Prev Month` toggle showing last month's **Report** read-only, a `Mark Done ✓` toggle, and a one-click `Copy for School Template` button, so that I can polish, verify tone, and paste directly into the school system.
39. As a teacher, I want only explicit teacher action in **Report Studio** to mark a **Report** `Done`, and I want `save_report_draft` in `fieldnotes-mcp` to refuse overwriting a `Done` **Report** or a teacher-edited `Draft` unless called with `force: true`, so that batch-drafting the rest of the class can never silently clobber my finished edits.
40. As a teacher, I want **Report Studio** (and **Daily Log**) to automatically live-reload when `fieldnotes-mcp` commits to SQLite while the desktop app is open — plus a manual refresh action on the `MCP Synced` badge — without ever overwriting unsaved prose I am currently typing (showing a non-clobbering "Updated externally — Reload / Keep mine" banner if the open draft changed on disk), so that running the AI client side-by-side feels seamless and safe.

## Implementation Decisions

### Workspace & Crate Architecture

- **Pure Rust three-crate Cargo workspace** (`fieldnotes-core`, `fieldnotes-app`, `fieldnotes-mcp`) with zero TypeScript, WebView, or Node runtime.
- **`fieldnotes-core`** is strictly synchronous (no async runtime, no UI dependencies, no MCP protocol dependencies) and owns all domain types, invariants, SQLite schema/migrations, repository operations, and the quick-capture `@mention` / `#tag` parser.
- **`fieldnotes-app`** is the native macOS desktop app built on `gpui-kit` (Longbridge's umbrella crate bundling `gpui`, `gpui-base`, `gpui-component`, and `gpui-kit-assets`). All database reads and writes execute off the GPUI render thread through a dedicated closure-based `rusqlite` + `flume` actor thread. Palette, typography, and spacing tokens live in a centralized theme module. Views are decomposed into small, focused modules with pure view-model / state-transition logic separated from GPUI rendering.
- **`fieldnotes-mcp`** is a headless `stdio` MCP server acting as a thin adapter over `fieldnotes-core` with zero raw SQL or duplicated domain logic. Standard output is reserved exclusively for MCP JSON-RPC frames; all logging goes to standard error.
- **External AI & Cross-App Boundary (ADR-0001):** Zero LLM API calls, keys, or foreign-app database/media links exist in FieldNotes. Cross-app context from Lesson Vault and Photo Manager is orchestrated externally by the user's AI client across sibling MCP servers.

### Domain Types, Errors & Rust Standards

- **Typed IDs & Value Objects:** All SQLite `INTEGER PRIMARY KEY` (`i64`) identifiers are wrapped in dedicated Rust newtypes (`ClassId`, `StudentId`, `ObservationId`, `InboxItemId`, `ReportId`, `DomainTagId`, `GroupId`). Reporting months use a validated `YearMonth` (`YYYY-MM`) value type. All Rust types, SQLite tables, and MCP schemas adhere strictly to `GLOSSARY.md` vocabulary.
- **Error Handling & Safety:** `fieldnotes-core` returns structured `thiserror` errors (including explicit conflict/guard error variants for protected `Done` **Reports**, teacher-edited `Draft`s, and teacher-edited collation groups); binary crates use `anyhow` at process boundaries. Workspace Clippy denies `unwrap_used` and `expect_used` outside tests, and all code must pass `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.

### SQLite Storage, Schema & Concurrency

- **Database Location:** Defaults to macOS Application Support (`FieldNotes/fieldnotes.db`), overridable via the `FIELDNOTES_DB_PATH` environment variable for `fieldnotes-mcp`, development, and testing.
- **Connection Pragmas & Transactions:** Every connection enables `foreign_keys = ON`, `journal_mode = WAL`, `busy_timeout = 5000`, and `synchronous = NORMAL`. All multi-step write operations run inside `BEGIN IMMEDIATE` transactions to prevent WAL read-to-write lock upgrade failures under concurrent desktop + MCP access.
- **Forward-Only Migrations:** Numbered SQL migrations embedded in `fieldnotes-core` run transactionally on database open and seed starter **Domain Tags** on initial creation. Queries use parameterized bindings, explicit column lists, and UTC RFC 3339 `TEXT` timestamps (formatted to local time in the UI).
- **Core Schema Entities & Invariants:**
  - **Classes:** `id`, `name`, `academic_year`, `archived`, `created_at`, `updated_at`.
  - **App Settings:** single-row or key-value table storing configurable settings such as the **Coverage Radar** monthly target (default `3`).
  - **Students:** `id`, `class_id` (FK), `full_name`, `short_name` (unique within `class_id`, case-insensitive), `nickname`, `pronouns`, `avatar_color`, `active`, `created_at`, `updated_at`.
  - **Observations:** `id`, `class_id` (FK), `raw_text`, `is_quote` (boolean), `is_milestone` (boolean), `context_text` (optional brief context/location), `observed_at` (UTC RFC 3339), `starred` (boolean), `created_at`, `updated_at`. Every **Observation** must link to at least one **Student** via `observation_students` (`observation_id`, `student_id`) — enforced in the `fieldnotes-core` write boundary.
  - **Inbox Items:** `id`, `class_id` (FK), `raw_text`, `source` (`quick_capture`, `manual_paste`, `mcp`), `captured_at`, `resolved_at` (nullable; `NULL` = active in **Unsorted**).
  - **Domain Tags & Links:** `domain_tags` (`id`, `name` unique case-insensitive, `color_token`) and `observation_domain_tags` (`observation_id`, `domain_tag_id`).
  - **Collation Groups (`collation_groups` & `collation_group_observations`):** `collation_groups` holds `id`, `student_id`, `month` (`YYYY-MM`), `group_type` (`progression` | `duplicate_cluster`), `summary_text`, `teacher_edited` (boolean), `created_at`, `updated_at`. `collation_group_observations` links `(group_id, observation_id, student_id, month)` with a uniqueness constraint on `(student_id, month, observation_id)` guaranteeing each **Observation** belongs to at most one **Progression** or **Duplicate Cluster** per `(Student, Month)`. Teacher un-folds can either mark a group `teacher_edited` or record a per-`(student_id, month, observation_id)` un-folded override marker so MCP re-collations respect un-folded notes unless `force: true` is passed.
  - **Reports & Used Links:** `reports` holds `id`, `student_id`, `month` (`YYYY-MM`, unique per `(student_id, month)`), `status` (`todo` | `draft` | `done`), `draft_text`, `teacher_edited` (boolean), `updated_at`. `report_observations` (`report_id`, `observation_id`) tracks `Used ✓` per **Report** (and thus per **Student**), permitting unused late-prior-month **Observations** to be attached to the next month's **Report**.

### Quick-Capture Parser Contract

- Pure synchronous parser inside `fieldnotes-core` accepting raw input plus the active **Class**'s **Students** list.
- Resolves `@mention` tokens against `short_name` and `nickname` (case-insensitive, supporting multi-word/punctuated short names inserted by autocomplete such as `@"Leo C."` or unambiguous prefix matches) and `#tag` tokens into normalized **Domain Tag** names.
- Strips all `#tag` tokens and leading-only `@mention` prefixes (including connectors like `&` / `,` between leading mentions) from the stored prose while replacing mid-sentence `@mention` tokens with the **Student**'s plain display name so natural grammar is preserved.
- If zero **Students** are resolved (neither via `@mention` nor quick-tap chips), saving routes the raw input to `create_inbox_item` (`source = quick_capture`) instead of creating an orphan **Observation**.

### Live Reload & Conflict Handling in `fieldnotes-app`

- A lightweight debounced filesystem watcher monitors the SQLite database directory/WAL file and triggers a `PRAGMA data_version` check on the DB actor thread.
- When `data_version` advances due to an external `fieldnotes-mcp` commit, the app reloads affected views (Daily Log, Unsorted count, Coverage Radar, Report Studio progress checklist, collated evidence, and unopened drafts).
- If the currently open **Report** draft has unsaved local edits in the editor buffer and its database row changed externally, the editor retains the teacher's buffer and surfaces a non-blocking banner (`Updated externally — Reload / Keep mine`).
- Clicking the `MCP Synced` pill in **Report Studio** triggers an immediate manual refresh through the same reload path.

### MCP Server Tool Surface (`fieldnotes-mcp`)

All class-scoped tools accept an optional `class_id`; when omitted, the server resolves the sole active non-archived **Class** and returns a structured error listing available active **Classes** if zero or multiple exist.

- **Class & Roster Tools:**
  - `list_classes(include_archived?)`
  - `create_class(name, academic_year)`
  - `upsert_students(class_id?, students[])` — creates or updates **Students** by class-unique `short_name` (including `full_name`, `nickname`, `pronouns`, `avatar_color`, `active`).
- **Coverage & Observation Tools:**
  - `list_students_with_coverage(class_id?, month)` — returns active **Students** with non-duplicate monthly **Observation** counts, Coverage Radar threshold status, and **Report** status (`todo`/`draft`/`done`).
  - `list_observations(class_id?, student_id?, month?, since?, until?, include_prior_unused?, include_used?, include_duplicates?, starred_only?)` — returns **Observations** with linked **Students**, **Domain Tags**, `is_quote`, `is_milestone`, `starred`, `context_text`, and per-**Student** `used_in_report` / group metadata. When `include_prior_unused` is true alongside `month`, also includes unused **Observations** from the preceding calendar month captured after that prior month's finalized **Report** (or within the tail of the prior month).
  - `create_observation(class_id?, raw_text, student_ids, is_quote?, is_milestone?, tags?, context_text?, observed_at?, starred?)` — auto-creates missing **Domain Tags**, requires ≥1 `student_id`.
- **Inbox Tools:**
  - `list_inbox_items(class_id?, include_resolved?)`
  - `create_inbox_item(class_id?, raw_text, captured_at?)`
  - `resolve_inbox_item(inbox_item_id)` — marks an **Inbox Item** resolved after splitting/converting it into **Observations**.
- **Collation & Report Tools:**
  - `group_observations(student_id, month, group_type, observation_ids, summary_text?, force?)` — creates or replaces a **Progression** or **Duplicate Cluster** for `(student_id, month)`. Enforces at-most-one group per `(student_id, month, observation_id)` and refuses to modify teacher-edited groups or un-folded overrides unless `force: true`.
  - `get_previous_report(student_id, month)` — returns the prior calendar month's **Report** text, status, and referenced `used_observation_ids`.
  - `save_report_draft(student_id, month, draft_text, used_observation_ids, force?)` — writes/updates a `Draft` **Report** and replaces its `report_observations` `Used ✓` links. Never sets status to `done`, and refuses to overwrite a `done` **Report** or a `teacher_edited` `Draft` unless `force: true`.

### UI Structure & Visual Direction

- **Two Top-Level Views:** Top bar contains the **Class** & month selector, a two-segment mode switcher (`Daily Log`, `Report Studio`), full-**Class** search (`⌘F`), `+ Quick Note (⌘K)`, and Settings/Roster trigger. No cloud-sync indicators or teacher profile chrome.
- **Daily Log:** Left sidebar holds quick filters (`All Observations`, `Unsorted (N)`, `Starred`) and **Coverage Radar** (sorted lowest count first, tie-broken alphabetically, counting non-duplicate monthly **Observations** against the configurable target). Main pane renders date-grouped **Observation** cards (warm-tinted **Quote** cards, multi-**Student** avatars, **Milestone** and **Domain Tag** pills, inline edit/star/delete) or the **Unsorted** **Inbox Item** triage queue with a quick paste-dump form.
- **Report Studio:** Three-column split: (1) Class progress checklist with completion bar and `To Do` / `Draft` / `Done` indicators, (2) Selected **Student**'s collated evidence (**Progressions**, expandable **Duplicate Clusters**, standalone **Observations** & **Quotes** with `Used ✓` and manual override controls, plus `MCP Synced` manual refresh pill), (3) Single-narrative **Report** editor with `Compare Prev Month` split/panel toggle, live word count, auto-save indicator, `Mark Done ✓` toggle, external-update conflict banner, and `Copy for School Template` button.
- **Visual Direction:** Calm, warm minimalist macOS palette — warm off-white canvas, crisp white cards, subtle 1px neutral borders, charcoal primary text, muted stone metadata, soft pastel **Student** initial avatars, semantic **Domain Tag** pills, warm cream **Quote** cards, and green/amber/muted **Coverage Radar** status dots.

## Testing Decisions

### What Makes a Good Test

- Tests assert **external behavior and domain invariants** through high-level crate boundaries, never internal helper functions or private SQL strings.
- Zero mocked database traits: every persistence and MCP test runs against a real migrated SQLite database (`Connection::open_in_memory()`, or a temporary WAL-mode SQLite file when testing concurrent two-connection reload behavior).
- Tests explicitly cover failure and guard paths (overwrite rejections, multi-**Student** isolation, empty-student capture routing, invalid `YearMonth`, ambiguous active **Classes**), not just happy paths.

### Testing Seams (One High-Level Seam Per Crate)

1. **`fieldnotes-core` Store / Service Seam (real in-memory SQLite + pure parser entry point):**
   - Forward-only migrations idempotency and starter **Domain Tag** seeding.
   - **Class** & **Student** lifecycle (`short_name` uniqueness per **Class**, `active` archiving preserving historical **Observations**, pronouns storage).
   - **Observation** CRUD, multi-**Student** linking invariant (rejecting 0-student **Observations**), full-**Class** search across all months, `Starred` vs **Milestone** independence, and auto-creation of **Domain Tags**.
   - Quick-capture parser behavior (`@mention` resolution, leading vs mid-sentence mention text extraction, `#tag` stripping, zero-student routing to **Inbox Item**).
   - **Inbox Item** capture, listing, conversion into 1..N **Observations**, and resolution.
   - **Coverage Radar** non-duplicate monthly counts, configurable threshold statuses, and lowest-first alphabetical tie-break sorting.
   - Per-**Student** isolation of **Progressions**, **Duplicate Clusters**, and `Used ✓` on shared multi-**Student** **Observations**; at-most-one group per `(Student, Month, Observation)`; teacher-edited / un-folded override protection on re-collation.
   - Late-month rollover queries (`include_prior_unused`) and attaching a late-prior-month **Observation** to the following month's **Report**.
   - **Report** status transitions (`To Do` → `Draft` → `Done`) and `force: true` overwrite guards for `Done` and `teacher_edited` drafts.
2. **`fieldnotes-mcp` JSON-RPC Tool Dispatch Seam (real in-memory SQLite):**
   - End-to-end JSON-RPC tool invocations covering every exposed tool, schema serialization/deserialization, automatic sole-active-**Class** resolution vs multi-active-**Class** ambiguity error, `force: true` overwrite guard error responses, multi-**Student** isolation, and rollover queries.
3. **`fieldnotes-app` Pure View-Model & DB Actor Seam (real temporary WAL SQLite file):**
   - Pure view-model unit tests covering mode switching, **Coverage Radar** selection filtering, quick-capture modal submission/backdating, **Unsorted** triage state transitions, manual collation override state, and active-draft external-update conflict banner state (`Reload` vs `Keep mine`).
   - Integration tests against a real temporary WAL-mode SQLite file simulating concurrent writes from a second connection (standing in for `fieldnotes-mcp`) to verify `flume` DB actor round-trips, `BEGIN IMMEDIATE` contention safety, and `PRAGMA data_version` change detection.

### Prior Art

This is a greenfield repository with no existing Rust tests yet. The in-memory SQLite test harness in `fieldnotes-core`, the JSON-RPC dispatcher test suite in `fieldnotes-mcp`, and the WAL concurrency actor tests in `fieldnotes-app` will establish the repo's testing patterns and must satisfy `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.

## Out of Scope

- **Phase 2 Capture Features (explicitly deferred):** System-wide macOS floating quick-capture popover (`⌘⇧N` `NSPanel`) and automatic filesystem watcher for dropped voice memos or text files.
- **Direct Cross-App Integration:** Storing or rendering Lesson Vault unit links or Photo Manager thumbnails inside FieldNotes' database or UI (handled via external MCP orchestration in v1).
- **Embedded AI / LLM Calls:** Built-in API keys, prompt templates, or in-app "Generate Report" buttons.
- **Multi-User & Sync:** Cloud sync, teacher accounts, authentication, or multi-device conflict resolution.
- **Advanced Reporting Formats:** Fixed multi-section school report templates, PDF/DOCX export, or term/semester rollup reports.
- **Cross-Year Student Continuity:** Linking a **Student** identity across multiple academic-year **Classes**.
- **GUI Snapshot / Screenshot Testing:** Automated visual regression tests for GPUI rendering in v1.

## Further Notes

- **Authoritative Project Docs:** Implementations and reviews must follow `GLOSSARY.md` (canonical terms), `docs/adr/0001-external-mcp-synthesis.md` (external MCP & cross-app boundary), and `docs/agents/coding-standards.md` (Rust, SQLite, GPUI, MCP, module layout, and testing standards).
- **Phase 2 Forward-Compatibility:** Keeping **Inbox Item** as a first-class entity with a `source` field and keeping the quick-capture view decoupled from the main window shell ensures Phase 2's global `⌘⇧N` floating panel and folder watcher can plug directly into `fieldnotes-core` without schema rewrites.
- **Visual Reference:** The mockups in `images/` illustrate the target calm, warm aesthetic and three-column **Report Studio** layout, with the spec's settled simplifications taking precedence (two top-level tabs, no cloud sync/profile chrome, no cross-app context card in v1, and separated structural kind vs **Domain Tags**).
