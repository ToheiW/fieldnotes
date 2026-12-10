# 004 — Trigger-anchored Class switcher dropdown & chevron motion

- **Status**: DONE
- **Commit**: 479b3ae
- **Severity**: MEDIUM
- **Category**: Physicality & origin / Missed opportunities / Accessibility
- **Estimated scope**: 3 files (`state/motion.rs`, `views/app_shell/shell.rs`, `views/top_bar.rs`)
- **Depends on**: Plan 001 (shared motion tokens & `AnimatedFloat` / `MotionState`)

## Problem

Clicking the Class switcher button in the top bar pops the dropdown menu directly onto the screen with no spatial connection to the trigger button above it, and the `ChevronDown` icon inside the trigger stays pointing downward even while the menu is open.

`crates/fieldnotes-app/src/views/app_shell/shell.rs:605-607` — current:

```rust
            .when(self.state.class_menu_open, |this| {
                this.child(render_class_switcher_menu(self, cx))
            })
```

`crates/fieldnotes-app/src/views/top_bar.rs:219-223` — current:

```rust
        .child(
            Icon::new(IconName::ChevronDown)
                .xsmall()
                .text_color(Palette::text_muted()),
        )
```

`crates/fieldnotes-app/src/views/top_bar.rs:248-263` — current:

```rust
            v_flex()
                .id("class-switcher-menu")
                .absolute()
                .top(px(50.0))
                .left(px(112.0))
                .w(px(240.0))
                .p(Spacing::XS)
                .gap(px(2.0))
                .rounded(Radius::MD)
                .bg(Palette::surface())
                .border_1()
                .border_color(Palette::border_strong())
                .shadow_lg()
```

## Target

1. **Dropdown menu entrance/exit (Spatial consistency, Occasional):**
   - Keep `render_class_switcher_menu` mounted while `class_menu_open || progress > 0.001`.
   - **Normal motion:** Over `180ms` using `EASE_OUT` (`cubic-bezier(0.23, 1.0, 0.32, 1.0)`), animate from top-left origin:
     - `opacity: 0.0 → 1.0`
     - vertical drop from trigger: `.top(px(50.0 - 6.0 * (1.0 - progress)))` (`44px → 50px`)
     - subtle width/scale expansion if supported cleanly without jitter, or keep crisp `opacity` + `6px` vertical drop from the trigger edge (never `scale(0)` and never wobbling text layout).
   - **Exit:** Smoothly reverses (`180ms` `EASE_OUT` back up `6px` and `opacity → 0.0`) when clicking outside, pressing `Esc`, or picking a Class.
   - **Reduced motion:** Fade `opacity` over `140ms` `EASE_OUT` at fixed `.top(px(50.0))` (no vertical travel).
2. **Trigger chevron state cue:**
   - Rotate `IconName::ChevronDown` smoothly `0° → 180°` (i.e. `Transformation::rotate(radians(std::f32::consts::PI * progress))` if `Icon` supports `.rotate(...)` or `Transformation` in `gpui-kit` 0.11; if `Icon` does not support arbitrary rotation in `gpui-kit` 0.11, swap to `IconName::ChevronUp` when `progress >= 0.5` — verify exact `gpui-kit` `Icon` API during execution).
   - **Reduced motion:** Instant flip (`ChevronUp` when open, `ChevronDown` when closed).

## Repo conventions to follow

- Reuse `MotionDuration::DROPDOWN_MS` (`180ms`), `MotionDuration::DROPDOWN_REDUCED_MS` (`140ms`), `EasingCurve::EaseOut`, and `AnimatedFloat` from Plan 001.
- Keep `state/motion.rs` pure and unit-tested.

## Steps

1. In `crates/fieldnotes-app/src/state/motion.rs`:
   - Add `class_menu: AnimatedFloat` (initialized `settled(0.0)`) to `MotionState`.
   - Add `sync_class_menu(&mut self, open: bool, now: Instant)` retargeting to `1.0` / `0.0` over `DROPDOWN_MS` (`DROPDOWN_REDUCED_MS` when `reduced_motion`) with `EasingCurve::EaseOut`.
   - Include `class_menu` in `MotionState::is_any_active(now)`.
   - Add `class_menu_progress(&self, now: Instant) -> f32` and `class_menu_visible(&self, open: bool, now: Instant) -> bool`.
   - Add unit tests for open, close, and mid-flight interruption.
2. In `crates/fieldnotes-app/src/views/app_shell/shell.rs`:
   - Sync `self.motion.sync_class_menu(self.state.class_menu_open, now)` in `AppShell::render`.
   - Mount `render_class_switcher_menu` while `self.motion.class_menu_visible(self.state.class_menu_open, now)`.
3. In `crates/fieldnotes-app/src/views/top_bar.rs`:
   - In `render_class_switcher_trigger`, read `class_menu_progress` and `reduced_motion` to smoothly rotate `ChevronDown` `0..PI` (using `gpui_kit::Transformation::rotate` if supported on `Icon`/SVG, or flipping cleanly to `IconName::ChevronUp` at `>= 0.5` if not).
   - In `render_class_switcher_menu`, apply `.opacity(progress)` and `.top(px(if reduced_motion { 50.0 } else { 50.0 - 6.0 * (1.0 - progress) }))` on `#class-switcher-menu`.
   - Only attach the dismiss click handler on the backdrop when `shell.state.class_menu_open` is true so closing cannot fight itself.
4. Run formatting, clippy, and workspace tests.

## Boundaries

- Do NOT animate the Daily Log / Report Studio mode switcher or Month switcher buttons in `top_bar.rs`.
- Do NOT animate `QuickCapture` (`⌘K`).
- Do NOT add new dependencies.

## Verification

- **Mechanical**:
  1. `cargo fmt --check`
  2. `cargo clippy --workspace --all-targets -- -D warnings`
  3. `cargo test --workspace`
- **Feel check**: click the active Class button in the top-left bar:
  - Menu gently drops down `6px` from right underneath the Class button while fading in (`180ms`), and lifts back up when dismissed.
  - The chevron points upward while open and downward when closed.
  - Clicking rapidly on the Class button reverses cleanly mid-motion without flickering.
  - Under Reduce Motion, the menu fades in place (`140ms`) with no drop movement.
- **Done when**: Mechanical checks pass and the Class switcher dropdown feels anchored to its trigger button.
