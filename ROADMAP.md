# FieldNotes Roadmap

Post-v1 roadmap for **FieldNotes**, preserving the core local-first, single-teacher, external-MCP architecture ([ADR-0001](docs/adr/0001-external-mcp-synthesis.md)) and canonical domain vocabulary ([GLOSSARY.md](GLOSSARY.md)).

When a roadmap item is ready to be designed and implemented, promote it into `.scratch/<feature-slug>/spec.md` and `.scratch/<feature-slug>/issues/` per [docs/agents/issue-tracker.md](docs/agents/issue-tracker.md).

---

## High Priority

### 1. Phone-to-`Unsorted` Watch Folder (Zero-Cloud Bridge)
- **Status:** `needs-triage`
- **Goal:** Enable on-your-feet mobile/hallway capture without adding cloud sync to FieldNotes.
- **Scope:**
  - Watch a configurable local directory (e.g., an iCloud Drive folder fed by an iOS Shortcut or voice-memo transcription workflow).
  - Automatically ingest dropped `.txt` / `.md` files as **Inbox Items** (`source = watch_folder`) in **Unsorted** for manual or MCP triage.
  - Safely move or archive processed files so they are never ingested twice.

### 2. Semester Reports
- **Status:** `needs-info`
- **Goal:** Support semester reporting alongside monthly **Reports**.
- **Scope:** *Intentionally left open* — format, workflow, and implementation approach TBD pending school-specific requirements.

---

## Planned

### Capture & Daily Log

#### 3. Global macOS Quick-Capture (`⌘⇧N` / Menu Bar)
- **Status:** `needs-triage`
- **Goal:** Capture an **Observation** or **Inbox Item** in under five seconds from any macOS app without switching windows.
- **Scope:**
  - System-wide hotkey (`⌘⇧N`) and/or lightweight menu bar trigger opening a floating quick-capture panel backed by the same `fieldnotes-core` parser and store.

#### 4. Rapid-Fire Capture Ergonomics
- **Status:** `needs-triage`
- **Goal:** Reduce friction during multi-moment logging bursts (e.g., right after recess or center time).
- **Scope:**
  - `⌘⇧Enter` for **Save & Add Another** (keeps quick capture open and resets for the next note).
  - **Smart Quote auto-detection:** Automatically toggle the **Quote** flag when captured prose is wrapped in quotation marks (still manually overridable).
  - **Coverage Radar context pre-fill:** Opening `+ Quick Note` while filtered to a specific **Student** pre-selects that **Student**.

---

### Student Context

#### 5. Student "Watch For" Focus Note
- **Status:** `needs-triage`
- **Goal:** Keep individualized classroom focus areas top of mind during daily logging and monthly report drafting.
- **Scope:**
  - Optional private focus note per **Student** (e.g., developmental goals or things to watch for in class).
  - Surfaced subtly in **Daily Log** / **Report Studio** when that **Student** is selected.
  - Returned by `list_students_with_coverage` in `fieldnotes-mcp` so external AI clients can track progress against each **Student**'s focus areas.

---

### Report Studio & `fieldnotes-mcp`

#### 6. `fieldnotes-mcp` Tool Additions
- **Status:** `needs-triage`
- **Goal:** Close small gaps in the MCP tool surface used during triage, collation, and drafting.
- **Scope:**
  - `list_domain_tags` — expose existing **Domain Tags** so AI clients reuse canonical classroom vocabulary instead of creating near-duplicates.
  - `get_report_history(student_id, limit?)` — fetch multiple prior months' **Reports** (beyond `month - 1`) to avoid repeating phrasing or **Quotes** across a term.
  - `update_observation` — allow fixing typos, adding **Domain Tags**, or toggling **Milestone** / **Quote** flags during AI-assisted triage.

#### 7. Built-in MCP Prompts (`prompts/list`)
- **Status:** `needs-triage`
- **Goal:** Make recurring MCP workflows one-command repeatable across AI clients without re-pasting instructions every month.
- **Scope:**
  - Expose curated MCP prompt templates from `fieldnotes-mcp` (e.g., `triage-unsorted`, `collate-month`, `draft-remaining-reports`, `prep-parent-conference`).

#### 8. Report Studio Polish
- **Status:** `needs-triage`
- **Goal:** Speed up month-end review and reduce copy-paste friction into the school's reporting system.
- **Scope:**
  - **Configurable word/character target range:** Optional min/max target in Preferences shown subtly next to the live word count in **Report Studio**.
  - **Fast review keyboard flow:** Step between **Students** with `⌘↑` / `⌘↓`, plus a quick jump to the next unfinished **Student** after clicking `Mark Done ✓`.
  - **Any-month comparison:** Extend `Compare Prev Month` to pick any earlier month in the active **Class**.
