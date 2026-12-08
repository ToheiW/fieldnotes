# 02: Quick Capture (`⌘K`), Observations & Daily Log Feed

**What to build:** Deliver the core 5-second daily logging and browsing loop across `fieldnotes-core`, `fieldnotes-app`, and `fieldnotes-mcp`. From anywhere in FieldNotes, the teacher can open an in-app quick-capture modal (`⌘K`), tag one or more **Students** via inline `@mention` autocomplete or quick-tap avatar chips, add or auto-create `#tag` **Domain Tags**, toggle verbatim **Quote**, **Milestone**, and **Starred** markers, attach optional brief context/location, and optionally backdate the moment (`Today`, `Yesterday`, or custom date). Saved **Observations** appear immediately in a date-grouped **Daily Log** stream with multi-**Student** cards, warm-tinted **Quote** styling, and inline edit, star, and delete controls, and can also be created and listed through `fieldnotes-mcp`.

**Blocked by:** 01: Walking Skeleton — Classes, Students, Settings & App Shell

**Status:** resolved

- [x] Schema and `fieldnotes-core` support **Observations** linked to one or more **Students** (rejecting any attempt to create a zero-**Student** **Observation**), storing single raw text body, `is_quote`, `is_milestone`, `starred`, optional `context_text`, UTC `observed_at`, and many-to-many **Domain Tags** (auto-creating unknown tags on save).
- [x] Pure synchronous quick-capture parser in `fieldnotes-core` resolves `@Student` mentions against `short_name` and `nickname` (case-insensitive, including multi-word/punctuated short names) and `#tag` tokens, strips `#tags` and leading-only `@mention` prefixes into structured chips, and converts mid-sentence `@mentions` into plain **Student** names so stored text reads cleanly.
- [x] Pressing `⌘K` (or clicking `+ Quick Note`) in `fieldnotes-app` opens the quick-capture modal with inline `@Student` and `#tag` autocomplete, quick-tap **Student** chips, **Quote** / **Milestone** / **Starred** controls, optional context/location input, and a `Today / Yesterday / Custom date` backdating picker defaulting to now.
- [x] **Daily Log** renders chronological **Observations** for the selected **Class** and month grouped by date (`Today`, `Yesterday`, and calendar dates), displaying multi-**Student** cards once with all linked avatars/names, warm cream styling for **Quotes**, distinct **Milestone** and **Domain Tag** pills, and inline edit, star/unstar, and delete actions.
- [x] `fieldnotes-mcp` exposes `create_observation` (auto-creating missing **Domain Tags** and requiring ≥1 **Student**) and `list_observations` (filtering by optional `class_id`, `student_id`, `month`, `since`/`until`, and `starred_only`, returning linked **Students**, **Domain Tags**, and flags).
- [x] Real in-memory SQLite tests cover **Observation** CRUD, the ≥1 **Student** invariant, **Starred** vs **Milestone** independence, quick-capture parser edge cases, pure view-model transitions, and MCP JSON-RPC dispatch; `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` pass cleanly.

## Comments

- Landed on `feat/fieldnotes-v1` at `ce954ae` (with code-review fixes at `411b50b`).
