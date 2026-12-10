# 006 — Subtle press feedback on custom interactive pills

- **Status**: DONE
- **Commit**: 479b3ae
- **Severity**: LOW
- **Category**: Physicality & origin / Feedback / Cohesion & tokens
- **Estimated scope**: 4 files (`theme.rs`, `views/components/pills.rs`, `views/report_studio/evidence_column.rs`, `views/observation_card.rs`)
- **Depends on**: Plan 001 (shared motion/color tokens)

## Problem

Standard `gpui_kit::Button` controls provide visual press feedback, but FieldNotes' custom clickable `div` pills — `toggle_pill` (**Quote**, **Milestone**, **Starred**, **Compare Prev Month**), `render_used_toggle_pill` (**Mark Used** / **Used**), and the observation card **Star** toggle (`obs-star-*`) — only define `.hover(...)` styles and have zero `.active(...)` press-down response. Clicking them feels flat compared to native buttons.

`crates/fieldnotes-app/src/views/components/pills.rs:19-48` — current:

```rust
    let mut el = div()
        .id(id)
        .px(Spacing::MD)
        .py(Spacing::XS)
        .rounded(Radius::PILL)
        .cursor_pointer()
        .text_size(FontSize::XS)
        .font_weight(FontWeight::MEDIUM)
        .border_1()
        .on_click(on_click);

    if active {
        el = el
            .bg(Palette::accent_soft())
            .text_color(Palette::accent())
            .border_color(Palette::accent())
            .hover(|s| {
                s.border_color(Palette::accent_hover())
                    .text_color(Palette::accent_hover())
            });
    } else {
        el = el
            .bg(Palette::surface())
            .text_color(Palette::text_secondary())
            .border_color(Palette::border())
            .hover(|s| {
                s.bg(Palette::surface_hover())
                    .border_color(Palette::border_strong())
            });
    }
```

`crates/fieldnotes-app/src/views/report_studio/evidence_column.rs:219-261` — current:

```rust
    let mut pill = h_flex()
        .id(id)
        .flex_shrink_0()
        .items_center()
        .gap(Spacing::XS)
        .px(Spacing::SM)
        .py(px(2.0))
        .rounded(Radius::PILL)
        .border_1()
        .cursor_pointer()
        ...
```

`crates/fieldnotes-app/src/views/observation_card.rs:189-203` — current:

```rust
                            h_flex()
                                .id(SharedString::from(format!("obs-star-{obs_id}")))
                                .px(Spacing::SM)
                                .py(px(3.0))
                                .gap(Spacing::XS)
                                .items_center()
                                .rounded(Radius::SM)
                                .cursor_pointer()
                                .hover(|s| s.bg(Palette::surface_hover()))
```

## Target

Because these pills are clicked tens of times per day, press feedback must stay **fast and near-imperceptible** (within the `100–160ms` press feedback budget, target `120ms` `EASE_OUT` / instant `.active(...)` tactile press in GPUI):

1. Add a semantic pressed-surface color pair to `Palette` in `crates/fieldnotes-app/src/theme.rs`:
   - `Palette::surface_active()` (slightly deeper warm tone than `surface_hover`, e.g., `rgb(0xE3DDD3)`)
   - `Palette::accent_soft_active()` (slightly deeper sage tint than `accent_soft`, e.g., `rgb(0xDCE8E0)`)
2. Apply crisp `.active(...)` press-down feedback on all three custom pill components (plus `date_choice_picker` buttons in `pills.rs` so all shared pill controls feel cohesive):
   - **Normal motion:** On mouse-down (`.active(|s| ...)`), subtly deepen the fill (`surface_active()` or `accent_soft_active()`), slightly drop opacity (`opacity(0.88)`), and nudge downward by `1px` (`top(px(1.0))` on a `.relative()` element — matching GPUI's native layout capabilities where CSS `transform: scale(0.97)` is not a built-in `div` style property, without causing any sibling layout shift!).
   - **Reduced motion:** Keep the color/opacity press feedback (`surface_active()` / `accent_soft_active()`, `opacity(0.9)`), omit the `1px` vertical nudge so nothing moves spatially.
3. Keep all feedback strictly local to the clicked pill — never shift neighboring pills or reflow text.

## Repo conventions to follow

- Centralize new surface press colors in `Palette` (`crates/fieldnotes-app/src/theme.rs`) — zero raw hex literals in view files.
- Keep `pills.rs` reusable across Quick Capture, Inline Edit, Triage Panel, and Report Studio.
- Follow `docs/agents/coding-standards.md`: zero `.unwrap()`/`.expect()`, clippy clean.

## Steps

1. In `crates/fieldnotes-app/src/theme.rs`:
   - Add `Palette::surface_active() -> Hsla` (`rgb(0xE3DDD3).into()`) and `Palette::accent_soft_active() -> Hsla` (`rgb(0xDCE8E0).into()`).
2. In `crates/fieldnotes-app/src/views/components/pills.rs`:
   - Add a small helper (e.g., `pill_press_style` or pass `reduced_motion: bool` — or keep `.active(...)` concise and consistent across `toggle_pill` and `date_choice_picker`) that sets `.relative()` and applies `.active(|s| ...)` with `Palette::accent_soft_active()` / `Palette::surface_active()`, `opacity(0.88)`, and when `!reduced_motion` a `top(px(1.0))` micro-press offset (zero layout shift on siblings because `relative` + `top` only shifts paint position).
   - Update callers of `toggle_pill` and `date_choice_picker` (or read `reduced_motion` cleanly if passed) — check all call sites via `grep` so none are missed.
3. In `crates/fieldnotes-app/src/views/report_studio/evidence_column.rs:213-263` (`render_used_toggle_pill`):
   - Add `.relative()` and matching `.active(...)` press feedback (`accent_soft_active()` when used, `surface_active()` when unmarked, `opacity(0.88)`, `top(px(1.0))` unless `reduced_motion`).
4. In `crates/fieldnotes-app/src/views/observation_card.rs:189-214` (`obs-star-*`):
   - Add `.relative()` and matching `.active(...)` press feedback (`surface_active()`, `opacity(0.88)`, `top(px(1.0))` unless `reduced_motion`).
5. Run formatting, clippy, and workspace tests.

## Boundaries

- Do NOT animate hover states on Coverage Radar rows, Daily Log cards, or Report Studio roster rows.
- Do NOT change `gpui_kit::Button` internals or add bounce/overshoot to pills.
- Do NOT cause any horizontal or vertical layout shift in surrounding elements on click.
- Do NOT add new dependencies.

## Verification

- **Mechanical**:
  1. `cargo fmt --check`
  2. `cargo clippy --workspace --all-targets -- -D warnings`
  3. `cargo test --workspace`
- **Feel check**: click and hold (then release) **Quote**, **Milestone**, **Starred**, **Compare Prev Month**, **Mark Used**, and **Star**:
  - Each pill gives an immediate, crisp tactile press response while held down and snaps cleanly back on release.
  - Neighboring pills never wiggle or shift by even 1 pixel.
  - Under Reduce Motion, the pill still confirms the click via color/opacity dip without shifting position.
- **Done when**: Mechanical checks pass and all custom pills share cohesive, subtle tactile press feedback.
