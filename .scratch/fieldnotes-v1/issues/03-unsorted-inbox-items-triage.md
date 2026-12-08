# 03: Unsorted Inbox Items & Triage Flow

**What to build:** Deliver the dedicated **Unsorted** capture and triage loop for raw, unprocessed classroom notes across `fieldnotes-core`, `fieldnotes-app`, and `fieldnotes-mcp`. When a teacher saves a `⌘K` quick-capture entry without tagging any **Student**, or pastes a messy multi-moment phone/WeChat/voice transcript dump into **Unsorted**, it is saved as an **Inbox Item** rather than polluting the **Daily Log**. Teachers (or an external AI client via MCP) can triage each **Inbox Item** into one or more clean **Observations** or dismiss it while watching the sidebar **Unsorted** badge update live.

**Blocked by:** 02: Quick Capture (`⌘K`), Observations & Daily Log Feed

**Status:** resolved

- [x] Schema and `fieldnotes-core` model **Inbox Item** separately from **Observation** with `class_id`, `raw_text`, `source` (`quick_capture`, `manual_paste`, `mcp`), `captured_at`, and nullable `resolved_at`, ensuring **Inbox Items** never appear in the **Daily Log** feed or **Coverage Radar** counts.
- [x] Saving a `⌘K` quick-capture entry with zero **Students** attached automatically routes the raw text into **Unsorted** as an **Inbox Item** (`source = quick_capture`) instead of failing validation or creating an orphan **Observation**.
- [x] The **Daily Log** sidebar shows an `Unsorted` view with a live unresolved count badge; opening it displays active **Inbox Items** plus a quick paste-dump form (`source = manual_paste`) for dropping rough multi-moment text.
- [x] Inside **Unsorted**, the teacher can triage an **Inbox Item** by converting or splitting it into one or more **Observations** (assigning **Students**, **Domain Tags**, **Quote**/**Milestone**/**Starred** flags, context, and date) or dismissing/resolving it, atomically marking the **Inbox Item** resolved when completed.
- [x] `fieldnotes-mcp` exposes `list_inbox_items(class_id?, include_resolved?)`, `create_inbox_item(class_id?, raw_text, captured_at?)`, and `resolve_inbox_item(inbox_item_id)` so an external AI client can ingest transcripts and resolve items after splitting them via `create_observation`.
- [x] Real in-memory SQLite tests cover zero-**Student** quick-capture routing, **Inbox Item** creation, multi-**Observation** triage/resolution, view-model transitions, and MCP JSON-RPC dispatch; `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` pass cleanly.

## Comments

- Landed on `feat/fieldnotes-v1` at `cbe791a` (with code-review fixes at `411b50b`).
