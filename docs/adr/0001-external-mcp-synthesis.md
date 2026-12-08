---
status: accepted
---

# External MCP Synthesis and Decoupled Cross-App Architecture over Shared SQLite WAL

FieldNotes is a local-first desktop app in a three-app teaching suite alongside Lesson Vault and Photo Manager. We decided to keep all AI synthesis (collating **Observations** into **Progressions** and **Duplicate Clusters**, and drafting monthly **Reports**) and cross-app context strictly outside the desktop app inside an external AI client talking to a headless `fieldnotes-mcp` server over a shared SQLite WAL database, rather than embedding LLM calls, an IPC daemon, or foreign-app schemas inside FieldNotes.

## Considered Options

- **Embedded LLM calls inside the GPUI app**: Enables one-click drafting inside Report Studio, but couples the Rust binary to model providers, API keys, and prompt/template maintenance, and cannot easily pull context from Lesson Vault or Photo Manager.
- **Direct cross-app database or media links**: Lets Report Studio display Lesson Vault units and Photo Manager thumbnails natively, but couples schemas and file lifecycles across three independent apps.

## Consequences

- Report Studio intentionally has no in-app "Generate" button and no Lesson Vault / Photo Manager media cards in v1; the teacher orchestrates drafting from their AI client using whichever template and sibling MCP servers they choose.
- Because `fieldnotes-app` and `fieldnotes-mcp` access the same SQLite database concurrently in WAL mode, the desktop app watches for external commits (`PRAGMA data_version`) without clobbering active typing, and MCP write tools guard teacher-edited drafts, `Done` **Reports**, and teacher-edited groups behind an explicit `force` flag.
