# 003 — Smooth Class Progress bar glide & 100% completion highlight

- **Status**: DONE
- **Commit**: 479b3ae
- **Severity**: MEDIUM
- **Category**: Missed opportunities / Purpose & frequency (Delight at Rare tier) / Accessibility
- **Estimated scope**: 3 files (`state/motion.rs`, `views/app_shell/shell.rs`, `views/report_studio/roster_column.rs`)
- **Depends on**: Plan 001 (shared motion tokens & `AnimatedFloat` / `MotionState`)

## Problem

In Report Studio's left roster column, clicking **Mark Done** (or **Reopen Draft**) causes the Class Progress bar (`w(relative(progress_ratio))`) to snap instantaneously to the new width. Furthermore, reaching `100%` (`done_count == total_count && total_count > 0`) — a rare, once-a-month milestone when every student's report is finished — has no visual acknowledgment at all.

`crates/fieldnotes-app/src/views/report_studio/roster_column.rs:53-74` — current:

```rust
                        .child(
                            div()
                                .text_size(FontSize::XS)
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(Palette::accent())
                                .child(format!("{done_count} / {total_count} Done")),
                        ),
                )
                .child(
                    div()
                        .w_full()
                        .h(px(6.0))
                        .rounded(Radius::PILL)
                        .bg(Palette::surface_subtle())
                        .overflow_hidden()
                        .child(
                            div()
                                .h_full()
                                .w(relative(progress_ratio))
                                .rounded(Radius::PILL)
                                .bg(Palette::accent()),
                        ),
                ),
```

## Target

1. **Progress bar fill glide (State indication, Occasional):**
   - Smoothly interpolate the displayed progress ratio (`0.0..=1.0`) toward the new `progress_ratio` over `260ms` with `EASE_OUT` (`cubic-bezier(0.23, 1.0, 0.32, 1.0)`).
   - **Important:** Only animate when `done_count` changes *within the same `(active_class_id, active_month)`* after initial load! Switching months or classes should snap immediately (`snap(ratio)`) so changing from a 100% finished prior month to a 0% new month doesn't awkwardly drain backwards.
   - **Reduced motion:** Keep the smooth fill glide, slightly shorter (`160ms` `EASE_OUT`), since width growth is calm state indication rather than disorienting screen motion.
2. **100% Completion highlight (Delight, Rare — once/month):**
   - Triggered *only* when transitioning from `< 100%` to `100%` (`total_count > 0 && done_count == total_count`) within the same `(class, month)` — never on initial load or when switching to an already-finished historical month.
   - Run a single `360ms` `EASE_IN_OUT` (`cubic-bezier(0.77, 0.0, 0.175, 1.0)`) soft highlight pulse on the `"X / X Done"` pill badge (blending a subtle `accent_soft()` pill background highlight that blooms in and settles cleanly into a calm completed pill state).
   - **Reduced motion:** Skip the pulse; settle directly into the calm completed pill styling.

## Repo conventions to follow

- Use `MotionDuration::PROGRESS_MS` (`260ms`), `MotionDuration::PROGRESS_REDUCED_MS` (`160ms`), `MotionDuration::COMPLETION_PULSE_MS` (`360ms`), `EasingCurve::EaseOut`, `EasingCurve::EaseInOut`, and `AnimatedFloat` from Plan 001.
- Track `(Option<ClassId>, YearMonth)` context cleanly inside `MotionState` so all snap-vs-animate and 100%-transition rules are unit-tested without GPUI.

## Steps

1. In `crates/fieldnotes-app/src/state/motion.rs`:
   - Add fields to `MotionState`:
     - `progress_context: Option<(Option<ClassId>, YearMonth)>`
     - `progress_bar: AnimatedFloat` (initialized `settled(0.0)`)
     - `last_done_complete: bool`
     - `completion_pulse: AnimatedFloat` (initialized `settled(0.0)`)
   - Add `sync_report_progress(&mut self, class_id: Option<ClassId>, month: YearMonth, done: usize, total: usize, initial_loaded: bool, now: Instant)`:
     - Compute `ratio = if total == 0 { 0.0 } else { (done as f32 / total as f32).clamp(0.0, 1.0) }`.
     - Compute `is_complete = total > 0 && done == total`.
     - If `!initial_loaded` or `self.progress_context != Some((class_id, month))`: snap `progress_bar` to `ratio`, snap `completion_pulse` to `0.0`, record `progress_context` and `last_done_complete = is_complete`.
     - Else if `(progress_bar.target() - ratio).abs() > f32::EPSILON`: retarget `progress_bar` to `ratio` over `PROGRESS_MS` (or `PROGRESS_REDUCED_MS` when `reduced_motion`) with `EasingCurve::EaseOut`.
     - If same context AND `!self.last_done_complete && is_complete && !self.reduced_motion`: start `completion_pulse` from `0.0` to `1.0` over `COMPLETION_PULSE_MS` with `EasingCurve::EaseInOut`. Update `last_done_complete = is_complete`.
   - Include `progress_bar` and `completion_pulse` in `MotionState::is_any_active(now)`.
   - Add helpers `report_progress_ratio(&self, now: Instant) -> f32` and `completion_pulse_intensity(&self, now: Instant) -> f32` (returns a bell curve `sin(p * PI)` so intensity rises smoothly `0 → 1 → 0` and rests cleanly at `0` when finished).
   - Add unit tests verifying: initial load snaps, month/class switch snaps, marking a report Done animates smoothly, reopening mid-glide retargets smoothly, reaching 100% triggers pulse once (and not on month switch or reduced motion).
2. In `crates/fieldnotes-app/src/views/app_shell/shell.rs`:
   - Sync `self.motion.sync_report_progress(self.state.active_class_id, self.state.active_month, done, total, self.state.initial_loaded, now)` in `AppShell::render`.
3. In `crates/fieldnotes-app/src/views/report_studio/roster_column.rs:53-74`:
   - Use `let animated_ratio = shell.motion.report_progress_ratio(now);` for `.w(relative(animated_ratio))`.
   - When `total_count > 0 && done_count == total_count`: render the `"{done_count} / {total_count} Done"` badge inside a calm rounded `Palette::accent_soft()` pill, subtly boosting its border/highlight alpha using `completion_pulse_intensity(now)` during the `360ms` celebratory beat.
4. Run formatting, clippy, and workspace tests.

## Boundaries

- Do NOT animate individual student rows in the roster list when filtering or clicking students.
- Do NOT play celebratory animations when switching to an already-completed past month.
- Do NOT add new dependencies.

## Verification

- **Mechanical**:
  1. `cargo fmt --check`
  2. `cargo clippy --workspace --all-targets -- -D warnings`
  3. `cargo test --workspace`
- **Feel check**: in Report Studio, mark a student **Done**, then **Reopen Draft**, then mark the final student **Done**:
  - Progress bar glides smoothly (`260ms`) forward and backward without jumping.
  - Switching months snaps the bar cleanly without animating from the previous month's percentage.
  - Marking the last student **Done** triggers one subtle, calm highlight bloom on the `"X / X Done"` badge that settles cleanly and never loops.
- **Done when**: Mechanical checks pass, progress bar glides smoothly within a month, snaps across months, and celebrates 100% once calmly.
