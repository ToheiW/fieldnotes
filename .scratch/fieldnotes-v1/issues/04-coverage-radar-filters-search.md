# 04: Coverage Radar, Sidebar Filters & Full-Class Search (`⌘F`)

**What to build:** Make it effortless for the teacher to spot quiet, under-observed **Students** and locate any past classroom moment before report week. The **Daily Log** sidebar gains a live **Coverage Radar** listing every active **Student** sorted lowest-coverage first against the configurable monthly target, click-to-filter by **Student**, `All Observations` / `Starred` and **Domain Tag** filters, and full-**Class** search (`⌘F`) spanning all months.

**Blocked by:** 02: Quick Capture (`⌘K`), Observations & Daily Log Feed

**Status:** resolved

- [x] `fieldnotes-core` computes monthly **Coverage Radar** entries for all active **Students** in the selected **Class** and month, classifying each against the configurable target threshold (`0` muted/red, `1..target` warm amber, `>= target` green) and sorting lowest count first with alphabetical tie-breaking.
- [x] **Daily Log** sidebar renders **Coverage Radar** with pastel initial avatars, monthly counts, and status dots; clicking a **Student** filters the **Daily Log** feed to that **Student** (with an obvious clear-filter state).
- [x] **Daily Log** supports sidebar filtering (`All Observations`, `Starred`) combined with **Domain Tag** filter chips so the teacher can isolate bookmarked report moments or specific developmental areas.
- [x] Pressing `⌘F` focuses the top-bar search input and queries **Observations** across the **entire active Class** across all calendar months (matching text, optional context/location, linked **Student** names/nicknames, and **Domain Tags**), displaying matching results with clear date headers and a quick way to clear search.
- [x] Real in-memory SQLite tests verify **Coverage Radar** counts, threshold classification, lowest-first alphabetical sorting (excluding inactive **Students**), combined sidebar/tag filters, full-**Class** cross-month search, and pure view-model filter state; `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` pass cleanly.

## Comments

- Landed on `feat/fieldnotes-v1` at `353d00a` (with code-review fixes at `411b50b`).
