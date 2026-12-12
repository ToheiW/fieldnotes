<p align="center">
  <img src="assets/AppIcon.png" alt="FieldNotes icon" width="96" height="96" />
</p>

<h1 align="center">FieldNotes</h1>

<p align="center">
  <strong>A fast, local-first macOS classroom observation journal and monthly Report Studio for early-years teachers.</strong>
</p>

<p align="center">
  Capture classroom moments in seconds · Catch quiet students early · Draft non-repetitive monthly reports with your own AI client via MCP
</p>

![FieldNotes Daily Log and Coverage Radar](docs/screenshots/daily-log.png)

---

## Why FieldNotes?

During a busy school day you only have a few seconds to jot down a breakthrough, a funny quote, or a quiet social moment—and at month-end every student deserves a fresh, accurate narrative report backed by real classroom evidence.

FieldNotes is built around a calm, local-first workflow:

- **5-second keyboard capture (`⌘K`)** — Type `@Student` and `#tag` inline with autocomplete, or tap quick chips. Flag verbatim **Quotes**, developmental **Milestones**, or **Starred** moments, add optional location context, or backdate to yesterday.
- **Coverage Radar** — Always-visible sidebar sorted lowest-count first against your monthly target (e.g., `3/mo`), so quieter students stand out weeks before report week.
- **Zero-friction Unsorted queue** — Drop hasty fragments, pasted phone notes, or voice transcripts without assigning students yet, then triage them into clean **Observations** when you have a quiet minute.
- **Report Studio** — Review each student's monthly evidence side by side with their narrative **Report**, compare against the previous month to avoid repetition, track which notes have been `Used ✓`, and copy finished text straight into your school's reporting system.
- **Bring Your Own AI via MCP** — Includes a headless `fieldnotes-mcp` server over the same local SQLite database. Connect Claude Desktop, Cursor, or any MCP-compatible AI client to help triage **Unsorted** notes, group **Progressions** and **Duplicate Clusters**, and draft monthly **Reports**. Live changes appear instantly in the app (`● MCP Synced`) without ever overwriting your manual edits or finalized `Done` reports.
- **100% local & private** — Native Rust + GPUI desktop app backed by a single SQLite file on your Mac. No accounts, no cloud sync, no embedded API keys, and no vendor lock-in.

---

## Tour

### Quick Note (`⌘K`)

Press `⌘K` from anywhere in the app to log an observation without lifting your hands from the keyboard. Leading `@Student` mentions and `#DomainTag` tokens are parsed automatically; notes saved without a student route safely to **Unsorted**.

![Quick Note Capture](docs/screenshots/quick-capture.png)

### Unsorted Triage

Paste rough phone notes, WeChat snippets, or voice-memo transcripts—or send them in via MCP—and convert them into structured **Observations** linked to one or more students when you're ready.

![Unsorted Triage Queue](docs/screenshots/unsorted.png)

### Report Studio

Work through your class month by month in a focused three-column studio:

1. **Class Progress Roster** — See every student's note count and report status (`To Do`, `Draft`, `Done`).
2. **Evidence Stream** — Inspect chronological **Progressions**, collapsed **Duplicate Clusters**, verbatim **Quotes**, and per-student `Used ✓` tracking (shared multi-student observations stay independently tracked per child).
3. **Narrative Editor** — Refine your draft with live word count, check **Compare Prev Month** to avoid repeating stories or quotes, click **Mark Done**, and hit **Copy for School Template**.

![Report Studio](docs/screenshots/report-studio.png)

---

## Installation (macOS)

### Prerequisites

- **macOS 13 (Ventura)** or newer
- **Rust toolchain** — install via [rustup.rs](https://rustup.rs)

### Build & Install

```bash
git clone https://github.com/ToheiW/fieldnotes.git
cd fieldnotes
./install.sh
```

The installer builds release binaries and installs:

- **`/Applications/FieldNotes.app`** — native macOS desktop app (launch from Spotlight or `open -a FieldNotes`)
- **`~/.local/bin/fieldnotes-mcp`** — local `stdio` MCP server for AI clients

**Installer options:**

```bash
./install.sh --user        # Install FieldNotes.app into ~/Applications instead of /Applications
./install.sh --uninstall   # Remove FieldNotes.app and fieldnotes-mcp (keeps your database intact)
```

---

## Usage

### 1. Set Up Your Class

1. Launch **FieldNotes** and click **Settings** in the top-right bar.
2. Create an academic-year **Class** (for example, `N2 Butterflies · 2026-27`) and add your **Students** (full name, short name for `@mentions`, optional nickname, pronouns, and avatar color).
3. Optionally customize your **Domain Tags** (pre-seeded with `Self-Help`, `Social`, `Inquiry`, `Language`, `Motor`, `Numeracy`) and monthly **Coverage Radar** target (default `3/mo`).

### 2. Log Daily Observations

- Press **`⌘K`** (or click **+ Quick Note**) to open Quick Note.
- Mention one or more students with `@Name` and attach tags with `#Tag`—for example:
  ```text
  @Maya @Leo #Inquiry "Look! When we put two flat blocks under the ramp, the car goes past the rug!"
  ```
- Toggle **Quote**, **Milestone**, or **Starred**, add an optional location (e.g. `Block Corner`), and press **`⌘Enter`** to save.
- Use the **Coverage Radar** sidebar to filter by student, click any **Domain Tag** pill to filter by theme, or press **`⌘F`** to search across your class.

### 3. Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `⌘K` | Open Quick Note |
| `⌘Enter` | Save Quick Note |
| `Tab` / `Enter` | Accept `@Student` or `#tag` autocomplete |
| `⌘F` | Focus observation search |
| `Esc` | Close active modal or sheet |
| `⌘N` / `⌘W` | New / Close window |
| `⌘Q` | Quit FieldNotes |

### 4. Connect an AI Client (`fieldnotes-mcp`)

FieldNotes intentionally keeps AI drafting outside the desktop app so you can use whichever model, prompt style, and sibling MCP tools you prefer. Add `fieldnotes-mcp` to your MCP client configuration (for example, Claude Desktop or Cursor):

```json
{
  "mcpServers": {
    "fieldnotes": {
      "command": "/Users/<your-username>/.local/bin/fieldnotes-mcp"
    }
  }
}
```

Once connected, you can ask your AI assistant things like:

- *"Check my Coverage Radar for December—who has fewer than 3 observations?"*
- *"Triage my Unsorted notes into clean Observations linked to the right students."*
- *"Review Maya's December observations, group any progressions or near-duplicates, check her November report so we don't repeat anything, and save a draft monthly report."*

**Built-in safety guardrails:**
- `fieldnotes-mcp` **never** marks a report `Done`—only you can finalize a report in Report Studio.
- MCP writes refuse to overwrite `Done` reports, teacher-edited `Draft`s, or manual collation overrides unless you explicitly ask with `force: true`.
- When `fieldnotes-mcp` writes updates while FieldNotes is open, the app live-reloads via SQLite WAL (`PRAGMA data_version`) without clobbering active typing.

<details>
<summary><strong>Available MCP Tools (12)</strong></summary>

| Tool | Purpose |
| :--- | :--- |
| `list_classes` | List active (and optionally archived) academic-year Classes |
| `create_class` | Create a new Class |
| `upsert_students` | Bulk-create or update Students in a Class |
| `list_students_with_coverage` | List active Students with monthly Coverage Radar counts and Report status |
| `create_observation` | Create an Observation linked to one or more Students |
| `list_observations` | Query Observations by Student, month, date range, starred, used, or prior-month rollover |
| `list_inbox_items` | List unresolved (or all) Unsorted Inbox Items |
| `create_inbox_item` | Add raw untriaged text or transcripts to Unsorted |
| `resolve_inbox_item` | Mark an Unsorted Inbox Item as resolved after triage |
| `group_observations` | Create or update a per-Student monthly Progression or Duplicate Cluster |
| `get_previous_report` | Fetch the prior calendar month's Report for a Student to avoid repetition |
| `save_report_draft` | Save a `Draft` monthly Report and mark referenced Observations as `Used ✓` for that Student |

</details>

---

## Data & Backups

All data is stored locally in a single SQLite database (WAL mode):

```text
~/Library/Application Support/FieldNotes/fieldnotes.db
```

- Back up your records at any time by copying that file (while the app is closed, or using `sqlite3 ... ".backup ..."`).
- To use a custom database path (for testing or separate environments), set the `FIELDNOTES_DB_PATH` environment variable for both `fieldnotes-app` and `fieldnotes-mcp`.

---

## Development

FieldNotes is a pure Rust workspace with three crates:

- `crates/fieldnotes-core` — Domain types, SQLite migrations & store, and `@mention`/`#tag` parser
- `crates/fieldnotes-app` — Native macOS desktop UI built with [`gpui-kit`](https://crates.io/crates/gpui-kit)
- `crates/fieldnotes-mcp` — Headless `stdio` JSON-RPC MCP server

```bash
# Run the desktop app in debug mode
cargo run -p fieldnotes-app

# Run the full test suite
cargo test --workspace
```

---

## License

MIT
