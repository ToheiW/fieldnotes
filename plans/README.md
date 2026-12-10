# FieldNotes Animation Improvement Plans

Self-contained implementation plans produced by `improve-animations` for the six opportunities that passed the `find-animation-opportunities` gate.

## Plans

| # | Plan | Severity | Status | Depends on |
| --- | --- | --- | --- | --- |
| 001 | [001-settings-drawer-and-motion-tokens.md](001-settings-drawer-and-motion-tokens.md) — Slide-in Settings side drawer & shared motion tokens | HIGH | DONE | — |
| 002 | [002-compare-prev-month-reveal.md](002-compare-prev-month-reveal.md) — Smooth reveal for Report Studio "Compare Prev Month" panel | MEDIUM | DONE | 001 |
| 003 | [003-class-progress-bar-and-completion.md](003-class-progress-bar-and-completion.md) — Smooth Class Progress bar glide & 100% completion highlight | MEDIUM | DONE | 001 |
| 004 | [004-class-switcher-dropdown.md](004-class-switcher-dropdown.md) — Trigger-anchored Class switcher dropdown & chevron motion | MEDIUM | DONE | 001 |
| 005 | [005-duplicate-cluster-unfold.md](005-duplicate-cluster-unfold.md) — Smooth unfold for folded Duplicate Clusters in Report Studio | MEDIUM | DONE | 001 |
| 006 | [006-pill-press-feedback.md](006-pill-press-feedback.md) — Subtle press feedback on custom interactive pills | LOW | DONE | 001 |

## Recommended Execution Order

Execute **001 first** — it establishes the shared cubic-bezier/duration tokens in `crates/fieldnotes-app/src/theme.rs`, the interruptible pure-Rust `AnimatedFloat` / `MotionState` module in `crates/fieldnotes-app/src/state/motion.rs`, macOS Reduce Motion detection, and the GPUI frame loop hook in `AppShell::render`.

Plans **002 → 003 → 004 → 005 → 006** each build directly on Plan 001 and should be executed sequentially (each in a fresh context) so edits to `state/motion.rs` and `views/app_shell/shell.rs` integrate cleanly with full test verification after every step.

## Explicitly Excluded (Do Not Animate)

- `⌘K` Quick Note modal & `@Student`/`#tag` autocomplete (keyboard-initiated, 100+/day)
- Daily Log card feed on search (`⌘F`), filter, or month switch (high frequency + reading surface)
- Mode switcher (`Daily Log` / `Report Studio`) and Report Studio roster selection (rapid core navigation)
- Coverage Radar rows and status dots (live data meant to be scanned)
- Inline Delete / Dismiss confirmations (already guarded by explicit two-click confirmation)
