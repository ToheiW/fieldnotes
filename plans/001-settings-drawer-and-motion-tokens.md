# 001 — Slide-in Settings side drawer & shared motion tokens

- **Status**: DONE
- **Commit**: 479b3ae
- **Severity**: HIGH
- **Category**: Missed opportunities / Cohesion & tokens / Accessibility
- **Estimated scope**: 5 files (new motion state helper, theme tokens, `AppShell` frame driver, `settings_sheet/mod.rs`, unit tests)

## Problem

The Settings side drawer covers 540px on the right edge of the window plus a full-window dark scrim, yet it teleports onto the screen in one frame when opened and vanishes abruptly when closed. There is no spatial cue connecting it to the right edge of the window, and no shared motion token or interruptible animation primitive exists anywhere in `fieldnotes-app`.

`crates/fieldnotes-app/src/views/app_shell/shell.rs:608-610` — current:

```rust
            .when(self.state.settings_open, |this| {
                this.child(render_settings_sheet(self, cx))
            })
```

`crates/fieldnotes-app/src/views/settings_sheet/mod.rs:22-45` — current:

```rust
pub fn render_settings_sheet(shell: &AppShell, cx: &mut Context<AppShell>) -> impl IntoElement {
    let tab = shell.state.settings_tab;

    div()
        .id("settings-sheet-scrim")
        .absolute()
        .inset_0()
        .bg(Palette::overlay_scrim())
        .flex()
        .justify_end()
        .on_click(cx.listener(|this, _, _, cx| {
            this.state.close_settings();
            cx.notify();
        }))
        .child(
            v_flex()
                .w(px(540.0))
                .h_full()
                .bg(Palette::surface())
                .border_l_1()
                .border_color(Palette::border())
                .shadow_lg()
                // Stop clicks inside the drawer from reaching the scrim dismiss handler.
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
```

## Target

1. Centralize all motion curves and durations in `crates/fieldnotes-app/src/theme.rs` using exact values from Emil Kowalski's design system:
   - `EASE_OUT`: `cubic-bezier(0.23, 1.0, 0.32, 1.0)`
   - `EASE_IN_OUT`: `cubic-bezier(0.77, 0.0, 0.175, 1.0)`
   - `EASE_DRAWER`: `cubic-bezier(0.32, 0.72, 0.0, 1.0)`
   - Durations:
     - `PRESS_MS = 120` (reduced motion: `100`)
     - `DROPDOWN_MS = 180` (reduced motion: `140`)
     - `ACCORDION_MS = 200` (reduced motion: `140`)
     - `PANEL_MS = 220` (reduced motion: `150`)
     - `DRAWER_ENTER_MS = 280` (reduced motion: `180`)
     - `DRAWER_EXIT_MS = 220` (reduced motion: `160`)
     - `SCRIM_FADE_MS = 200` (reduced motion: `160`)
     - `PROGRESS_MS = 260` (reduced motion: `160`)
     - `COMPLETION_PULSE_MS = 360`
2. Add a pure-Rust, GPUI-independent interruptible animation module `crates/fieldnotes-app/src/state/motion.rs` providing:
   - `EasingCurve` (`EaseOut`, `EaseInOut`, `EaseDrawer`, `Linear`) with an exact cubic-bezier solver (`sample(t: f32) -> f32`, clamped to `0.0..=1.0`, no panics).
   - `AnimatedFloat` tracking `from: f32`, `to: f32`, `started_at: Option<Instant>`, `duration: Duration`, `curve: EasingCurve`, with `settled(value)`, `value_at(now) -> f32`, `is_active(now) -> bool`, and interruptible `retarget(target, duration, curve, now)` (which captures `self.value_at(now)` as the new `from`, so closing mid-open reverses smoothly from the current position instead of jumping).
   - `MotionState` held on `AppState` (or `AppShell`, with pure logic in `state/motion.rs`), holding `reduced_motion: bool` and `settings_drawer: AnimatedFloat` + `settings_scrim: AnimatedFloat`.
3. Detect macOS Reduce Motion preference (`defaults read com.apple.universalaccess reduceMotion`) once on the background executor during `AppShell::new` (never blocking GPUI's render thread; default `false` on any error or non-macOS platform).
4. Drive active animations in `AppShell::render` by scheduling the next frame whenever any `AnimatedFloat` is active (using GPUI's window animation frame callback `window.on_next_frame(...)` or `window.request_animation_frame()` — verify exact method signature in `gpui-kit` 0.11).
5. Settings drawer motion:
   - Keep the Settings overlay mounted while `self.state.settings_open || drawer_progress > 0.001 || scrim_progress > 0.001`.
   - **Normal motion:**
     - Drawer slides from off-screen right (`margin_right = px(-540.0 * (1.0 - p))` inside an `overflow_hidden()` scrim container) to `0px` over `280ms` `EaseDrawer` on open, and reverses to `-540px` over `220ms` `EaseDrawer` on close.
     - Scrim opacity fades `0.0 → 1.0` (alpha `0.0 → 0.25`) over `200ms` `EaseOut` on open and `1.0 → 0.0` over `200ms` `EaseOut` on close.
   - **Reduced motion:**
     - Drop horizontal translation completely (`margin_right = px(0.0)`), fade drawer + scrim `opacity` smoothly over `180ms` open / `160ms` close (`EaseOut`).
   - While closing (`!settings_open`), clicks on the scrim/drawer do not re-trigger close or block workspace actions unexpectedly.

## Repo conventions to follow

- Tokens live in `crates/fieldnotes-app/src/theme.rs` (like `Palette`, `Spacing`, `Radius`, `FontSize`). Add `MotionDuration` and `EasingCurve` tokens there (or re-export from `theme.rs`).
- Pure view-model/state logic lives under `crates/fieldnotes-app/src/state/` (exemplar: `crates/fieldnotes-app/src/state/filters.rs`) so unit tests run without needing a GPUI window.
- Follow `docs/agents/coding-standards.md`: zero `.unwrap()` / `.expect()` / `panic!()` in production code; keep render thread free of blocking I/O; keep files focused and small.

## Steps

1. In `crates/fieldnotes-app/src/theme.rs`, add `MotionDuration` constants (`PRESS_MS`, `DROPDOWN_MS`, `ACCORDION_MS`, `PANEL_MS`, `DRAWER_ENTER_MS`, `DRAWER_EXIT_MS`, `SCRIM_FADE_MS`, `PROGRESS_MS`, `COMPLETION_PULSE_MS`, and their reduced-motion counterparts) plus `CubicBezier` constants (`EASE_OUT = (0.23, 1.0, 0.32, 1.0)`, `EASE_IN_OUT = (0.77, 0.0, 0.175, 1.0)`, `EASE_DRAWER = (0.32, 0.72, 0.0, 1.0)`).
2. Create `crates/fieldnotes-app/src/state/motion.rs` and export it in `crates/fieldnotes-app/src/state/mod.rs`:
   - Implement `EasingCurve::sample(t: f32) -> f32` using exact cubic-bezier evaluation (1D solver for `x(u) = t`, then evaluate `y(u)`, clamping `t` to `0.0..=1.0`).
   - Implement `AnimatedFloat` with `settled(f32)`, `value_at(Instant)`, `is_active(Instant)`, `retarget(target, duration, curve, now)`, and `snap(value)`.
   - Implement `MotionState` with `reduced_motion: bool`, `settings_drawer: AnimatedFloat`, `settings_scrim: AnimatedFloat`, `sync_settings_open(open: bool, now: Instant)`, `is_any_active(now: Instant) -> bool`, and `settings_visible(open: bool, now: Instant) -> bool`.
   - Add thorough unit tests in `motion.rs` verifying cubic-bezier boundary/monotonicity values, interruptible mid-flight retargeting, completion settling, and reduced-motion timing.
3. Wire `motion: MotionState` into `AppShell` (or `AppState` — keeping `Instant::now()` out of deterministic core tests by passing `now: Instant` from `AppShell` or initializing cleanly on `AppShell`):
   - In `AppShell::new`, spawn a one-shot background task on `cx.background_executor()` that checks macOS Reduce Motion (`defaults read com.apple.universalaccess reduceMotion` on `cfg(target_os = "macos")`) and sets `motion.reduced_motion` via `weak.update(...)`.
   - Call `self.motion.sync_settings_open(self.state.settings_open, now)` whenever `render` runs (idempotent: only retargets when desired target differs from `settings_drawer.target()`), and if `self.motion.is_any_active(now)` schedule the next render frame via GPUI's animation frame hook (`window.request_animation_frame()` + `cx.notify()` or `window.on_next_frame`).
   - Update `crates/fieldnotes-app/src/views/app_shell/shell.rs:608-610` to mount `render_settings_sheet(self, drawer_progress, scrim_progress, reduced_motion, cx)` whenever `self.motion.settings_visible(self.state.settings_open, now)`.
4. Update `crates/fieldnotes-app/src/views/settings_sheet/mod.rs:22-79`:
   - Accept `(drawer_progress: f32, scrim_progress: f32, reduced_motion: bool)`.
   - Scale scrim alpha smoothly (`gpui_kit::hsla(0.0, 0.0, 0.1, 0.25 * scrim_progress)`).
   - Add `.overflow_hidden()` on the outer scrim container.
   - When `reduced_motion` is `false`: apply `.mr(px(-540.0 * (1.0 - drawer_progress)))` on the 540px drawer `v_flex()`.
   - When `reduced_motion` is `true`: keep `.mr(px(0.0))` and apply `.opacity(drawer_progress)` on the drawer `v_flex()`.
5. Run all formatting, lint, and test checks.

## Boundaries

- Do NOT animate `QuickCapture` (`⌘K`), `Class` switcher dropdown, `Compare Prev Month`, `Class Progress` bar, `Duplicate Clusters`, or pills in this plan (those are separate plans).
- Do NOT add any new crates to `Cargo.toml`.
- Do NOT use `.unwrap()`, `.expect()`, or `unsafe`.
- Do NOT run blocking filesystem/process commands on GPUI's render thread.

## Verification

- **Mechanical**:
  1. `cargo fmt --check` — passes with 0 diffs.
  2. `cargo clippy --workspace --all-targets -- -D warnings` — passes with 0 warnings.
  3. `cargo test --workspace` — all existing tests plus new `motion.rs` unit tests pass.
- **Feel check**: launch `cargo run -p fieldnotes-app`, click **Settings** and dismiss via scrim click, `×`, and `Esc`:
  - Drawer glides smoothly from the right edge (`280ms`) and retreats back to the right edge (`220ms`) with soft-close braking.
  - Dimmed backdrop fades in/out evenly without flashing.
  - Clicking **Settings** and pressing `Esc` rapidly mid-slide reverses smoothly from the drawer's current position (never snaps or restarts from 0).
  - With macOS **System Settings → Accessibility → Display → Reduce Motion** enabled, the drawer fades cleanly in place with zero horizontal sliding.
- **Done when**: Mechanical checks pass cleanly, Settings drawer slides and interrupts smoothly with reduced-motion fallback, and shared motion tokens/primitives are ready for Plans 002–006.
