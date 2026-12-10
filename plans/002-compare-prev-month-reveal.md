# 002 — Smooth reveal for Report Studio "Compare Prev Month" panel

- **Status**: DONE
- **Commit**: 479b3ae
- **Severity**: MEDIUM
- **Category**: Missed opportunities / Interruptibility / Accessibility
- **Estimated scope**: 3 files (`state/motion.rs`, `views/app_shell/shell.rs`, `views/report_studio/editor_column.rs`)
- **Depends on**: Plan 001 (shared motion tokens & `AnimatedFloat` / `MotionState`)

## Problem

In Report Studio, clicking the **Compare Prev Month** toggle pill instantly inserts a 160px tall read-only box right above the active report textarea, abruptly shoving the prose the teacher is editing downward. Turning it off snaps the editor back up with zero visual bridge.

`crates/fieldnotes-app/src/views/report_studio/editor_column.rs:136-191` — current:

```rust
                .child(if compare_prev {
                    // Read-only previous month comparison panel
                    v_flex()
                        .id("prev-month-report-panel")
                        .w_full()
                        .max_h(px(160.0))
                        .p(Spacing::MD)
                        .gap(Spacing::XS)
                        .rounded(Radius::MD)
                        .bg(Palette::surface_subtle())
                        .border_1()
                        .border_color(Palette::border())
                        .overflow_y_scrollbar()
                        ...
                        .into_any_element()
                } else {
                    div().into_any_element()
                })
```

## Target

- Animate the **Compare Prev Month** container cleanly in and out using `AnimatedFloat` from Plan 001:
  - **Normal motion:** `height` expands smoothly `0px → 160px` (clipped with `overflow_hidden()`) and `opacity` fades `0.0 → 1.0` over `220ms` using `EASE_OUT` (`cubic-bezier(0.23, 1.0, 0.32, 1.0)`), reversing smoothly on collapse (`220ms` `EASE_OUT`).
  - **Interruptibility:** Clicking **Compare Prev Month** rapidly mid-open or mid-close retargets smoothly from the current animated progress rather than restarting from `0` or `1`.
  - **Reduced motion:** Keep height instant when open (`160px`) and fade `opacity` `0.0 → 1.0` over `150ms` `EASE_OUT` (instant unmount when closed, or quick `150ms` fade-out) so there is no sliding/expanding motion.
  - When fully collapsed (`!compare_prev && progress <= 0.001`), render an empty zero-height placeholder (matching current behavior so no extra gap remains in the `v_flex`). Note: watch `v_flex().gap(Spacing::MD)` — do NOT leave an empty child that adds an extra `12px` gap when collapsed; conditionally attach the child with `.when(visible, ...)` instead of rendering an empty `div()`!

## Repo conventions to follow

- Reuse `MotionDuration::PANEL_MS` (`220ms`), `MotionDuration::PANEL_REDUCED_MS` (`150ms`), `EasingCurve::EaseOut`, and `AnimatedFloat` introduced in Plan 001 (`crates/fieldnotes-app/src/theme.rs` and `crates/fieldnotes-app/src/state/motion.rs`).
- Keep state transitions pure and unit-tested in `crates/fieldnotes-app/src/state/motion.rs`.
- Follow `docs/agents/coding-standards.md`: zero `.unwrap()`/`.expect()`, small focused functions.

## Steps

1. In `crates/fieldnotes-app/src/state/motion.rs`:
   - Add `compare_prev_panel: AnimatedFloat` to `MotionState` (initialized `settled(0.0)`).
   - Add `sync_compare_prev_month(&mut self, open: bool, now: Instant)` which retargets `compare_prev_panel` to `1.0` or `0.0` using `PANEL_MS` (or `PANEL_REDUCED_MS` when `reduced_motion`) and `EasingCurve::EaseOut`.
   - Include `compare_prev_panel` in `MotionState::is_any_active(now)`.
   - Add a helper `compare_prev_progress(&self, now: Instant) -> f32` and `compare_prev_visible(&self, open: bool, now: Instant) -> bool`.
   - Add unit tests for opening, closing, and mid-flight interruption of `compare_prev_panel`.
2. In `crates/fieldnotes-app/src/views/app_shell/shell.rs`:
   - Sync `self.motion.sync_compare_prev_month(self.state.report_studio.compare_prev_month, now)` before rendering (alongside the settings sync in `AppShell::render`).
3. In `crates/fieldnotes-app/src/views/report_studio/editor_column.rs:136-191`:
   - Read the current `compare_prev_progress` and `reduced_motion` from `shell.motion` (using the render timestamp stored/passed for this frame).
   - Replace `.child(if compare_prev { ... } else { div().into_any_element() })` with `.when(visible, |col| col.child(...))` so no ghost gap is inserted when collapsed.
   - Wrap the `prev-month-report-panel` inside an `overflow_hidden()` clip container:
     - Normal motion: `.h(px(160.0 * progress)).opacity(progress)` with the inner panel preserving its scrollable `max_h(px(160.0))` content layout so text doesn't squish horizontally/vertically while revealing.
     - Reduced motion: `.max_h(px(160.0)).opacity(progress)`.
4. Run formatting, clippy, and workspace tests.

## Boundaries

- Do NOT animate switching between Students in Report Studio (that is intentionally instant).
- Do NOT change the external conflict banner or textarea editing/autosave behavior.
- Do NOT add new dependencies.

## Verification

- **Mechanical**:
  1. `cargo fmt --check`
  2. `cargo clippy --workspace --all-targets -- -D warnings`
  3. `cargo test --workspace`
- **Feel check**: open Report Studio, select a Student, click **Compare Prev Month** repeatedly:
  - Panel unrolls cleanly (`220ms`) and pushes the editor down smoothly so your eye tracks the text without losing your place.
  - Clicking **Compare Prev Month** rapidly mid-transition reverses smoothly from its current height without snapping.
  - When closed, there is no leftover vertical gap above the editor.
  - With macOS Reduce Motion on, the panel fades in softly (`150ms`) without sliding height.
- **Done when**: Mechanical checks pass and **Compare Prev Month** reveals/hides smoothly and interruptibly.
