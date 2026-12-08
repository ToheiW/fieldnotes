# Coding Standards

Enforced across `fieldnotes-core`, `fieldnotes-app`, and `fieldnotes-mcp`. Use the canonical terms from `GLOSSARY.md` for all Rust types, database tables, and MCP tool schemas.

## Rust Safety, Errors & Types

- **Typed errors:** Use `thiserror` for domain and database errors in `fieldnotes-core`; use `anyhow` only at binary edges (`fieldnotes-app`, `fieldnotes-mcp`).
- **No panics in production code:** Return `Result` and propagate errors instead of calling `.unwrap()`, `.expect()`, or `panic!()` outside tests. Enforce `clippy::unwrap_used` and `clippy::expect_used` at the workspace level (allowed inside `#[cfg(test)]`).
- **Strong domain types:** Wrap `INTEGER PRIMARY KEY` (`i64`) identifiers in dedicated newtypes (`ClassId`, `StudentId`, `ObservationId`, `InboxItemId`, `ReportId`, `DomainTagId`, `GroupId`). Represent reporting months with a validated `YearMonth` (`YYYY-MM`) type rather than raw `String`s.
- **Comments:** Explain *why* (invariants, SQLite/GPUI constraints, non-obvious trade-offs), never narrate *what* the Rust code already says.

## Crate Boundaries & Module Layout

- **`fieldnotes-core`:** Strictly synchronous (no async runtime, no `gpui-kit`, no MCP protocol crates). Owns all domain types, invariants, SQLite migrations and queries, and the `@mention` / `#tag` quick-capture parser.
- **`fieldnotes-app`:** Routes every database call through the dedicated `flume` + `rusqlite` actor thread; keep GPUI's render thread completely free of blocking DB or filesystem I/O. Centralize palette, spacing, and typography tokens in a single theme module rather than scattering raw hex literals.
- **`fieldnotes-mcp`:** Thin adapter over `fieldnotes-core` with zero raw SQL or duplicated domain logic. Reserve `stdout` exclusively for MCP JSON-RPC frames; send all logging and diagnostics to `stderr`.
- **Small, focused modules:** Prefer small files grouped into clean modules over monolithic files. Keep parent module files (`mod.rs` or `foo.rs`) as thin declarations and re-exports, and split GPUI views into focused sub-components with declarative `render()` methods so no single file balloons past a few hundred lines.

## SQLite & Migrations

- **Forward-only migrations:** Embed numbered SQL files in `fieldnotes-core` (`migrations/0001_*.sql` via `include_str!`) and apply pending migrations atomically on database open.
- **Mandatory pragmas on every connection:** Enable `PRAGMA foreign_keys = ON;`, `PRAGMA journal_mode = WAL;`, `PRAGMA busy_timeout = 5000;`, and `PRAGMA synchronous = NORMAL;`.
- **Write transactions:** Wrap multi-step writes in `BEGIN IMMEDIATE` transactions so concurrent writers (`fieldnotes-app` and `fieldnotes-mcp`) queue cleanly on `busy_timeout` instead of failing on read-to-write lock upgrades.
- **Queries & timestamps:** Use parameterized queries and explicit column lists (`SELECT id, ...` instead of `SELECT *`). Store timestamps as UTC RFC 3339 `TEXT` and format to local time at the UI boundary.

## Testing & Verification

- **Real SQLite in tests:** Test all `fieldnotes-core` migrations, queries, invariants, and `fieldnotes-mcp` handlers against real in-memory SQLite (`Connection::open_in_memory()`) with migrations applied — no mocked DB traits.
- **Invariant coverage:** Maintain explicit regression tests for multi-student isolation (`Used ✓`, **Progressions**, **Duplicate Clusters**), `force: true` overwrite guards on `Done` / teacher-edited **Reports** and groups, late-month rollover queries, `@mention` / `#tag` parsing, and **Inbox Item** triage.
- **UI state tests:** Keep view-model and state-transition logic in `fieldnotes-app` decoupled from GPUI rendering so it can be unit-tested directly.
- **Pre-finish gate:** Every code change must pass all three commands cleanly before completion:
  1. `cargo fmt --check`
  2. `cargo clippy --workspace --all-targets -- -D warnings`
  3. `cargo test --workspace`
