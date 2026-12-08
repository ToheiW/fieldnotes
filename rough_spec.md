# FieldNotes — Rough Design Spec

> **Purpose:** Seed document for Antigravity planning and specification. Local-first macOS desktop app for quickly logging daily early-years classroom observations (quotes, milestones, self-help, social moments) and collating them at month-end via MCP to filter duplicates, merge progressions, and draft student reports.

## 1. Context & Ecosystem Fit

FieldNotes is the third personal desktop app in a local-first teaching suite:

| App | Role |
| :--- | :--- |
| **Lesson Vault** | What was taught (lesson resources, themes, IB inquiry units, weekly timetable) |
| **Photo Manager** | What happened visually (classroom photos tagged by student and date) |
| **FieldNotes (This App)** | What each child said and did (daily observations, quotes, milestones, monthly report drafts) |

The app is designed around two distinct modes:
1. **Daily Capture (5-second friction):** Jotting down raw fragments during or right after class without worrying about grammar, formatting, or duplicates.
2. **Monthly Synthesis (MCP-powered):** Using a headless local MCP server at month-end to deduplicate notes, collapse related observations into growth arcs, track what has already been reported, and draft polished monthly reports.

## 2. Tech Stack & Architecture

Pure Rust stack — **no TypeScript, no WebView, no Node runtime**.

- **UI Framework:** Rust + **GPUI** + **gpuikit** for a native, GPU-accelerated macOS desktop UI.
- **Database:** Local-first **SQLite** via `rusqlite` with `WAL` mode and `busy_timeout` enabled so the GPUI desktop app and the headless MCP server can safely access the same database concurrently.
- **DB Concurrency Model:** Dedicated closure-based `rusqlite` + `flume` actor thread inside the desktop app so all SQLite reads/writes run off GPUI's main render thread.
- **Cargo Workspace Structure:**
  - `crates/fieldnotes-core`: Domain models, SQLite schema/migrations, repository queries, and the `@mention` / `#tag` quick-capture parser. All DB tests run in-memory (`Connection::open_in_memory()`).
  - `crates/fieldnotes-app`: GPUI + `gpuikit` macOS desktop application.
  - `crates/fieldnotes-mcp`: Headless Rust MCP server communicating over `stdio`, sharing `fieldnotes-core` directly against the same SQLite WAL database.

## 3. Core Views & User Flows

### View 1: Daily Log & Coverage Radar
- **Top Bar:** Class & month selector (e.g., `N2 Class · Dec 2026`), segmented view tabs (`Daily Log`, `Collation`, `Reports`), search bar, and a prominent `+ Quick Note (⌘K)` trigger.
- **Left Sidebar:**
  - Quick filters: `Class Overview`, `Observations`, `Unsorted` (voice/inbox queue), `Starred`.
  - **Coverage Radar:** Compact roster of the class (~15–20 students) with pastel initial avatars, monthly note counts, and status dots (green for well-covered, warm amber for students with few notes so quiet kids aren't missed before report week).
- **Main Feed:** Chronological observation stream grouped by date (`Today`, `Yesterday`, etc.).
  - Supports multi-student cards (`Lucas & Mia`) for shared/social moments.
  - Distinct warm-tinted card treatment for verbatim **Quotes** (`"Look teacher, the caterpillar is wearing a fuzzy coat!"`).
  - Colored domain/type pills (`Self-Help`, `Quote`, `Social`, `Milestone`, `Inquiry`).

### View 2: Quick-Capture Popover
- **Trigger:** Keyboard shortcut (`⌘K` in-app, ideally global `⌘⇧N` popover) opening a Spotlight/Raycast-style floating card.
- **Inline Syntax Parsing:** Typing `@Leo @Mia shared the magnifying glasses during leaf hunt #inquiry #social` parses `@mentions` into student pills (attaching one observation to multiple students) and `#tags` into domain pills.
- **Fast Tap Controls:**
  - Single-row Note Type chips (`Quote`, `Milestone`, `Self-Help`, `Social`, `Inquiry`).
  - Quick-tap student avatar chips to attach kids without typing.
  - Keyboard-first footer hints (`↵ Save Note`, `⌘⇧V Voice Inbox`, `Tab Add Tag`, `Esc Close`).
- **Voice / Mobile Inbox (Secondary Capture Path):** A lightweight drop/watch folder or inbox queue (`Unsorted`) for triaging rough notes or transcribed voice memos captured while on your feet during class.

### View 3: Monthly MCP Collation & Report Studio
Three-column split workspace for report week:
1. **Left Column — Class Progress Checklist:** Student list with completion counter (e.g., `11 / 16 Done`) and per-student status indicators (`Done ✓`, `Draft ●`, `To Do ○`).
2. **Middle Column — MCP Collated Notes (Selected Student):**
   - `MCP Synced` status badge.
   - **Progression Merged Cards:** Related notes across the month collapsed into a single growth arc (e.g., *Dec 2: needed help with left shoe* → *Dec 11: put shoes on faster* → *Dec 19: put both shoes on independently*) with a concise summary.
   - **Filtered Duplicates Row:** Expandable muted row showing exact/near-duplicate notes folded away by MCP so raw history is never silently destroyed.
   - **Quote Cards with `Used ✓` State:** Marks quotes/milestones already included in a finalized report so MCP never repeats them in future months.
   - **Cross-App Context Footer (Optional/Phase 2):** Surfaces matching Lesson Vault units and Photo Manager thumbnails for that student and month.
3. **Right Column — Monthly Report Draft:**
   - Clean text editor for the student's monthly blurb, word count, and save status.
   - `Compare Prev Month` toggle to check tone and avoid repeating phrasing from last month.
   - One-click **Copy for School Template** button for pasting into the school's reporting system or parent updates.

## 4. Data Model Outline (SQLite)

| Table | Key Columns & Purpose |
| :--- | :--- |
| `students` | `id`, `name`, `nickname`, `class_name`, `avatar_color`, `active` |
| `observations` | `id`, `raw_text`, `kind` (`quote`, `milestone`, `self_help`, `social`, `inquiry`, `general`), `observed_at`, `location_context`, `status` (`raw`, `triaged`, `archived_duplicate`), `starred` |
| `observation_students` | Many-to-many junction table (`observation_id`, `student_id`) for multi-child moments |
| `tags` & `observation_tags` | Reusable domain/theme tags (`#self-help`, `#inquiry`, etc.) |
| `observation_groups` | Stores MCP-generated progression merges and duplicate clusters (`id`, `student_id`, `month`, `group_type` [`progression`, `duplicate`], `summary_text`) linked to child `observation_id`s |
| `monthly_reports` | `id`, `student_id`, `month` (`YYYY-MM`), `status` (`todo`, `draft`, `done`), `draft_text`, `updated_at` |
| `report_observations` | Junction table (`report_id`, `observation_id`) tracking which notes/quotes are marked `used_in_report` |

## 5. MCP Server Tool Surface (`fieldnotes-mcp`)

The headless MCP server exposes focused tools so an AI assistant can run the end-of-month collation workflow without duplicating AI logic inside the GPUI app:

- `list_students_with_coverage(month)` — Returns all active students with observation counts and report status (`todo`/`draft`/`done`) to flag coverage gaps.
- `list_observations(student_id?, month, include_used?, include_duplicates?)` — Fetches raw observations, tags, and timestamps for a student or the whole class.
- `create_observation(raw_text, student_ids, kind, tags?, observed_at?)` — Allows ingesting/triaging notes via MCP (e.g., from voice transcripts or inbox batches).
- `group_observations(student_id, month, group_type, observation_ids, summary_text)` — Records a progression arc or marks near-duplicate notes as folded/archived without hard-deleting raw data.
- `get_previous_report(student_id, month)` — Retrieves the prior month's finalized blurb and previously used observation IDs to preserve tone and prevent repetition.
- `save_report_draft(student_id, month, draft_text, used_observation_ids, status?)` — Writes the drafted report back to SQLite and marks referenced observations as `Used ✓` so they appear immediately in the GPUI Report Studio.

## 6. Visual Direction

- **Aesthetic:** Calm, warm minimalist macOS desktop app (inspired by Things 3 and Linear).
- **Palette:** Warm off-white canvas (`#F9F8F6`), crisp white cards (`#FFFFFF`), subtle 1px neutral borders, charcoal primary text, muted stone metadata.
- **Accents:** Soft pastel student initial badges, semantic domain pills (sage, sky, amber, lavender, coral), warm cream tint for Quote cards, and green/amber Coverage Radar dots.
- **Typography:** Clean native macOS sans-serif hierarchy with generous padding and clear visual separation between raw capture, collated evidence, and final prose.

## 7. Open Questions to Resolve in Spec

1. **Global Hotkey vs. In-App Modal (MVP):** Should `⌘K` start as an in-app quick-capture overlay in GPUI first, with a macOS global hotkey / floating NSPanel added in Phase 2?
2. **Voice/Mobile Ingestion:** How should on-your-feet notes enter the `Unsorted` inbox (e.g., watching a local folder of iOS Voice Memos / WeChat text dumps, or manual paste for v1)?
3. **Cross-App Context:** Keep Lesson Vault and Photo Manager links strictly read-only via MCP orchestration during report drafting, or store lightweight external references in FieldNotes' SQLite DB?
4. **Report Format:** Are monthly reports a single paragraph per child, or structured into fixed sections (e.g., Social-Emotional, Self-Help, Inquiry, Quote of the Month) for the school template?
