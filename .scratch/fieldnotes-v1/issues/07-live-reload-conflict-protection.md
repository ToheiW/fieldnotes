# 07: Live Reload & External-Edit Conflict Protection

**What to build:** Make running `fieldnotes-mcp` side-by-side with an open `fieldnotes-app` window seamless and data-safe. Whenever `fieldnotes-mcp` commits new **Observations**, **Inbox Items**, **Progressions**, **Duplicate Clusters**, or **Report** drafts to the shared SQLite WAL database, the open desktop app automatically detects the commit and refreshes all affected views — with a manual refresh trigger on the `MCP Synced` pill — while never overwriting unsaved prose the teacher is actively typing in **Report Studio**.

**Blocked by:** 03: Unsorted Inbox Items & Triage Flow, 06: Per-Student Collation — Progressions, Duplicate Clusters & Manual Overrides

**Status:** resolved

- [x] `fieldnotes-app` runs a debounced filesystem watcher on the SQLite database directory/WAL file that signals the `flume` DB actor thread to check SQLite's `PRAGMA data_version`, avoiding unnecessary reloads on self-writes or filesystem noise.
- [x] When an external commit advances `PRAGMA data_version`, `fieldnotes-app` automatically reloads **Daily Log**, the **Unsorted** badge count, **Coverage Radar**, **Report Studio**'s progress checklist, collated **Progressions** / **Duplicate Clusters**, and any unopened or clean **Report** drafts.
- [x] Clicking the `MCP Synced` pill in **Report Studio** triggers an immediate manual refresh through the same reload path and updates its synced indicator.
- [x] If the currently open **Report** draft has unsaved local edits in the editor buffer and its database row changed externally, the editor preserves the teacher's buffer and displays a non-blocking `Updated externally — Reload / Keep mine` banner (`Reload` adopts the disk version and clears the dirty flag; `Keep mine` dismisses the banner and persists the teacher's edits on next save).
- [x] Integration tests against a real temporary WAL-mode SQLite file simulate concurrent commits from a second SQLite connection (standing in for `fieldnotes-mcp`) to verify `BEGIN IMMEDIATE` contention handling, `PRAGMA data_version` detection through the `flume` DB actor, and pure view-model state transitions for the `Reload` / `Keep mine` conflict banner; `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` pass cleanly.

## Comments

- Landed on `feat/fieldnotes-v1` at `f71dca3` (with code-review fixes at `411b50b`).
