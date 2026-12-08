# 01: Walking Skeleton — Classes, Students, Settings & App Shell

**What to build:** Stand up the pure-Rust three-crate workspace (`fieldnotes-core`, `fieldnotes-app` on `gpui-kit`, and `fieldnotes-mcp` over `stdio`) and deliver the complete first vertical slice for **Class**, **Student**, **Domain Tag**, and Settings management. A teacher can launch the native macOS window, create and archive academic-year **Classes**, switch the active **Class** and calendar month from the top bar, toggle between the **Daily Log** and **Report Studio** modes, manage **Students** (with class-unique short names, optional nicknames, pronouns, avatar colors, and active/inactive state), edit starter **Domain Tags**, configure the **Coverage Radar** monthly target, or bulk-import a **Class** roster through `fieldnotes-mcp` against the same local SQLite WAL database.

**Blocked by:** None (can start immediately)

**Status:** resolved

- [x] Workspace builds as three crates (`fieldnotes-core`, `fieldnotes-app`, `fieldnotes-mcp`) with workspace lints denying `unwrap_used` and `expect_used` outside tests, `thiserror` in `fieldnotes-core`, `anyhow` at binary edges, strong newtype IDs (`ClassId`, `StudentId`, `DomainTagId`, etc.), and a validated `YearMonth` type.
- [x] `fieldnotes-core` runs strictly synchronously with forward-only embedded SQLite migrations applied atomically on database open, mandatory WAL/FK/`busy_timeout`/`synchronous` pragmas, `BEGIN IMMEDIATE` write transactions, UTC RFC 3339 timestamps, and default macOS Application Support storage overridable via `FIELDNOTES_DB_PATH`.
- [x] Initial migration pre-seeds editable starter **Domain Tags** (`Self-Help`, `Social`, `Inquiry`, `Language`, `Motor`, `Numeracy`) and default **Coverage Radar** target (`3`).
- [x] Teacher can create, switch, and archive academic-year **Classes**, add/edit/deactivate **Students** (enforcing case-insensitive unique `short_name` per **Class** and storing `full_name`, optional `nickname`, `pronouns`, and `avatar_color`), manage **Domain Tags**, and adjust the **Coverage Radar** threshold in an in-app Settings/Roster sheet.
- [x] `fieldnotes-app` uses `gpui-kit` with centralized warm minimalist theme tokens, a top bar containing the **Class** and month switcher, two-mode toggle (`Daily Log`, `Report Studio`), and Settings trigger (with no cloud-sync or teacher profile chrome), routing all SQLite work through a dedicated `flume` DB actor thread off GPUI's render thread.
- [x] `fieldnotes-mcp` serves `list_classes`, `create_class`, and `upsert_students` over `stdio` JSON-RPC (with sole-active-**Class** default resolution and a clear error when zero or multiple active **Classes** exist) while keeping `stdout` strictly free of non-protocol logs.
- [x] Real in-memory SQLite tests verify migrations, **Class**/**Student**/**Domain Tag**/settings operations, pure view-model state transitions, and MCP JSON-RPC dispatch for all three tools; `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` pass cleanly.

## Comments

- Landed on `feat/fieldnotes-v1` at `5fe281e` (with code-review fixes at `411b50b`).
