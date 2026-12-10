# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

A single early-years classroom teacher (the project author) documenting a class of ~15–20 young **Students** per academic year. FieldNotes is strictly a personal tool for the author's own classroom — not a distributed, multi-tenant, or public product.

- **Situation:** On their feet during the school day with only seconds between classroom moments, followed by focused month-end report writing when every child needs a fresh, accurate narrative summary.
- **Core jobs:**
  1. Log fleeting daily observations (**Quotes**, **Milestones**, self-help breakthroughs, social moments) in under five seconds without worrying about formatting or duplicates, and catch under-observed **Students** early via **Coverage Radar**.
  2. Triage rough post-class fragments, phone notes, and voice transcripts in **Unsorted** into clean **Observations** linked to one or more **Students**.
  3. At month-end, use an external AI client over MCP to collate each **Student**'s notes into **Progressions** and **Duplicate Clusters**, draft non-repetitive monthly **Reports**, verify and manually refine the evidence and prose in **Report Studio**, and copy final text into the school's reporting system.

## Product Purpose

FieldNotes turns scattered daily classroom notes into trustworthy, non-repetitive monthly **Reports** without adding friction during class or hiding raw observation history.

Success means:
- Logging a moment takes seconds from the keyboard (`⌘K`) and never blocks a rushed note (zero-student captures route safely to **Unsorted**).
- Quiet **Students** surface automatically before report week so no child reaches month-end with sparse evidence.
- Raw **Observations** and verbatim **Quotes** are never silently deleted or repeated across months for the same **Student**, while shared multi-**Student** moments remain independently tracked per child.
- External AI collation and drafting accelerate report week without ever clobbering teacher-edited drafts, `Done` **Reports**, or manual collation overrides.

## Positioning

Local-first, single-teacher classroom documentation built around **decoupled external MCP synthesis over a shared SQLite WAL database** (`docs/adr/0001-external-mcp-synthesis.md`). Unlike SaaS classroom portfolios or apps with embedded LLM pipelines, FieldNotes keeps zero cloud sync, zero API keys, and zero prompt/template lock-in inside the desktop app—letting the teacher orchestrate report drafting in any AI client alongside sibling local MCP servers (**Lesson Vault** for curriculum/units and **Photo Manager** for tagged classroom photos) while retaining full ownership of raw evidence and edits.

## Operating Context

- **Runtime environment:** Native macOS desktop application (`fieldnotes-app`, built in Rust with `gpui-kit`) running locally alongside a headless `stdio` MCP server (`fieldnotes-mcp`), both sharing one local SQLite database (`~/Library/Application Support/FieldNotes/fieldnotes.db`, overridable via `FIELDNOTES_DB_PATH`). Note: `## Platform` uses `web` only because Impeccable's schema enum (`web`/`ios`/`android`/`adaptive`) has no macOS desktop value and mobile iOS/Android guidelines do not apply.
- **Suite context:** Third personal desktop app in a local-first teaching suite alongside **Lesson Vault** (what was taught) and **Photo Manager** (what happened visually). Cross-app links stay strictly outside FieldNotes' database and UI in v1.
- **Workflows & rituals:**
  - *Daily Log:* Keyboard-first capture (`⌘K` with `@Student` / `#tag` inline parsing and quick-tap student chips), optional backdating, **Unsorted** paste/triage queue, full-**Class** search (`⌘F`), and **Coverage Radar** sidebar sorted lowest-count first.
  - *Report Studio:* Side-by-side workflow where an external AI client writes **Progressions**, **Duplicate Clusters**, and `Draft` **Reports** via `fieldnotes-mcp`; the desktop app live-reloads via filesystem watch + `PRAGMA data_version` (with a non-clobbering conflict banner if the active buffer is dirty), supports prior-month comparison, manual overrides, `Mark Done ✓`, and one-click copy for the school template.

## Capabilities and Constraints

- **Pure Rust workspace:** `fieldnotes-core` (synchronous domain, SQLite migrations/queries, `@mention`/`#tag` parser), `fieldnotes-app` (`gpui-kit` desktop app with dedicated `flume` + `rusqlite` actor thread off the render thread), and `fieldnotes-mcp` (thin `stdio` MCP adapter; `stdout` strictly JSON-RPC). No TypeScript, WebView, or Node runtime.
- **Strict domain vocabulary:** All UI labels, Rust types, SQLite schemas, and MCP tools must follow `GLOSSARY.md` (**Class**, **Student**, **Observation**, **Inbox Item**, **Quote**, **Milestone**, **Domain Tag**, **Report**, **Progression**, **Duplicate Cluster**, **Coverage Radar**).
- **Non-negotiable invariants:**
  - Every **Observation** links to at least one **Student**; zero-student captures route to **Inbox Items** in **Unsorted**.
  - Per-**Student** isolation for `Used ✓`, **Progressions**, and **Duplicate Clusters** on shared multi-**Student** **Observations**.
  - Only explicit teacher action marks a **Report** `Done`; MCP writes refuse to overwrite `Done` **Reports**, teacher-edited `Draft`s, or teacher-edited/un-folded collation groups unless `force: true`.
  - No embedded LLM calls, no in-app "Generate" button, no cloud-sync or multi-user profile chrome, and no direct foreign-app database/media links in v1.
- **Deliberately deferred / open:** Global macOS hotkey / floating `NSPanel` outside the app window, automated watch-folder ingestion for voice memos/mobile dumps, and in-app cross-app media references remain deferred beyond v1.

## Brand Commitments

- **Product name:** **FieldNotes**.
- **Voice & terminology:** Calm, concise, classroom-grounded teacher language anchored to `GLOSSARY.md` canonical terms; avoid school-admin jargon or generic note-app synonyms listed under *Avoid* in `GLOSSARY.md`.
- **No public marketing or multi-user chrome:** No onboarding funnels, sign-in prompts, sync badges for cloud accounts, or public-product claims.

## Evidence on Hand

- `GLOSSARY.md` — Canonical domain vocabulary and terms to avoid.
- `docs/adr/0001-external-mcp-synthesis.md` — Accepted architecture decision keeping AI synthesis and cross-app orchestration outside the desktop app via MCP.
- `.scratch/fieldnotes-v1/spec.md` & `rough_spec.md` — Detailed v1 user stories, data invariants, and workflow specification.
- `images/UI1.jpeg`, `images/UI2.jpeg`, `images/UI3.jpeg` — Non-binding early UI explorations (workflow and structure from the spec are authoritative; mockup details are not binding).
- Working Rust v1 implementation across `crates/fieldnotes-core`, `crates/fieldnotes-app`, and `crates/fieldnotes-mcp`.
- **Absences not to fabricate:** No external customer testimonials, school district endorsements, public benchmarks, pricing, or live classroom data/photos in the repo.

## Product Principles

1. **Five-second capture over forced structure:** Never block a hurried classroom moment behind required fields; parse inline syntax cleanly and route student-less fragments to **Unsorted**.
2. **Surface the quiet child early:** Keep monthly observation coverage visible and sorted lowest-first so gaps are caught weeks before reports are due.
3. **Preserve raw history, isolate per child:** Collation folds and groups evidence per `(Student, Month)` without deleting underlying **Observations** or affecting other **Students** in shared moments.
4. **Teacher authority over AI convenience:** External MCP tools prepare drafts and groupings, never silently clobber teacher edits, never finalize a **Report** as `Done`, and never trap the workflow inside one model or template.
5. **Local-first simplicity:** Keep the desktop app fast, self-contained in Rust + SQLite, and free of cloud, multi-user, or foreign-app coupling.
