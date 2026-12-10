# 005 — Smooth unfold for folded Duplicate Clusters in Report Studio

- **Status**: DONE
- **Commit**: 479b3ae
- **Severity**: MEDIUM
- **Category**: Missed opportunities / Interruptibility / Accessibility
- **Estimated scope**: 3 files (`state/motion.rs`, `views/app_shell/shell.rs`, `views/report_studio/collation_cards.rs`)
- **Depends on**: Plan 001 (shared motion tokens & `AnimatedFloat` / `MotionState`)

## Problem

In Report Studio's Evidence column, folded duplicate observations sit inside a compact card with a **Show** / **Hide** button. Clicking **Show** instantly snaps all folded observations into the middle of the list via `.when(expanded, ...)`, and clicking **Hide** abruptly deletes them from layout with no accordion bridge.

`crates/fieldnotes-app/src/views/report_studio/collation_cards.rs:281-337` — current:

```rust
                .child(
                    Button::new(SharedString::from(format!("toggle-dup-cluster-{group_id}")))
                        .xsmall()
                        .ghost()
                        .label(if expanded { "Hide" } else { "Show" })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.toggle_duplicate_cluster_expanded(group_id, cx);
                        })),
                ),
        )
        .when(expanded, |el| {
            el.child(v_flex().w_full().gap(Spacing::SM).children(
                view.observations.into_iter().map(|obs| {
                    ...
```

## Target

- Track an independent `AnimatedFloat` per `GroupId` in `MotionState` (a `HashMap<GroupId, AnimatedFloat>`, pruned cleanly when changing student/month or when groups settle at `0.0`).
- **Normal motion:** Over `200ms` using `EASE_OUT` (`cubic-bezier(0.23, 1.0, 0.32, 1.0)`), smoothly unfold the cluster's body:
  - Clip the body in an `overflow_hidden()` container whose `max_h` animates `0px → estimated_max_height` (e.g. `px((count as f32 * 110.0).max(96.0) * progress)` while `progress < 0.999`, releasing to unconstrained natural height once `progress >= 0.999` so tall observations are never clipped when fully open!) and `opacity` animates `0.0 → 1.0`.
  - On **Hide**, smoothly reverse back to `0px` and `0.0` over `200ms` `EASE_OUT`, unmounting the body once `progress <= 0.001`.
- **Interruptibility:** Rapidly clicking **Show** / **Hide** on any cluster reverses smoothly from its current progress without affecting any other cluster.
- **Reduced motion:** Fade `opacity` over `140ms` `EASE_OUT` without `max_h` animation.

## Repo conventions to follow

- Reuse `MotionDuration::ACCORDION_MS` (`200ms`), `MotionDuration::ACCORDION_REDUCED_MS` (`140ms`), `EasingCurve::EaseOut`, and `AnimatedFloat` from Plan 001.
- Keep `HashMap<GroupId, AnimatedFloat>` management and pruning inside `crates/fieldnotes-app/src/state/motion.rs` with unit tests.
- Follow `docs/agents/coding-standards.md`: use `GroupId` newtype (never raw `i64`), zero `.unwrap()`/`.expect()`.

## Steps

1. In `crates/fieldnotes-app/src/state/motion.rs`:
   - Add `duplicate_clusters: HashMap<GroupId, AnimatedFloat>` and `duplicate_cluster_context: Option<(Option<StudentId>, YearMonth)>` to `MotionState`.
   - Add `sync_duplicate_clusters(&mut self, student_id: Option<StudentId>, month: YearMonth, expanded_ids: &HashSet<GroupId>, visible_cluster_ids: &[GroupId], now: Instant)`:
     - If `duplicate_cluster_context != Some((student_id, month))`: clear the map, snap any initially expanded clusters to `1.0`, and record the new context (switching students must never replay collapse/expand animations).
     - For each `group_id` in `visible_cluster_ids`: compute `is_expanded = expanded_ids.contains(&group_id)`. If expanded or already present in the map, retarget its `AnimatedFloat` toward `1.0` or `0.0` over `ACCORDION_MS` (`ACCORDION_REDUCED_MS` when `reduced_motion`) with `EasingCurve::EaseOut`.
     - Prune entries not in `visible_cluster_ids` or settled at `0.0` when not expanded (`!is_expanded && !anim.is_active(now) && anim.value_at(now) <= 0.001`).
   - Include `duplicate_clusters.values()` in `MotionState::is_any_active(now)`.
   - Add `duplicate_cluster_progress(&self, group_id: GroupId, expanded: bool, now: Instant) -> f32`.
   - Add unit tests for expanding, collapsing, rapid toggle interruption, multi-cluster independence, pruning, and snapping on student change.
2. In `crates/fieldnotes-app/src/views/app_shell/shell.rs`:
   - Collect visible duplicate cluster `GroupId`s from `self.state.report_studio.collation_groups` (where `group_type == CollationGroupType::DuplicateCluster`) and call `self.motion.sync_duplicate_clusters(...)` in `AppShell::render`.
3. In `crates/fieldnotes-app/src/views/report_studio/collation_cards.rs:225-338`:
   - Read `progress = shell.motion.duplicate_cluster_progress(group_id, expanded, now)` and `reduced_motion = shell.motion.reduced_motion`.
   - Mount the folded observations container while `expanded || progress > 0.001`.
   - Apply `.opacity(progress)` and, when `!reduced_motion && progress < 0.999`, wrap in `.overflow_hidden().max_h(px((count.max(1) as f32 * 120.0) * progress))`; when `progress >= 0.999` (fully settled open) or `reduced_motion`, omit `max_h` so arbitrary-length text never clips.
4. Run formatting, clippy, and workspace tests.

## Boundaries

- Do NOT animate Progression cards or standalone evidence cards entering when switching students.
- Do NOT alter `Un-fold` database behavior or `teacher_edited` protection semantics.
- Do NOT add new dependencies.

## Verification

- **Mechanical**:
  1. `cargo fmt --check`
  2. `cargo clippy --workspace --all-targets -- -D warnings`
  3. `cargo test --workspace`
- **Feel check**: in Report Studio on a student with a Duplicate Cluster, click **Show** and **Hide**:
  - Folded notes unfold smoothly downward (`200ms`) with a soft fade and fold cleanly back up on **Hide**.
  - Long duplicate observations are never cut off once fully open.
  - Rapidly toggling **Show** / **Hide** reverses cleanly mid-motion; switching to another student never plays stale animations.
  - Under Reduce Motion, notes fade in/out cleanly (`140ms`) without height motion.
- **Done when**: Mechanical checks pass and Duplicate Clusters unfold/collapse smoothly without ever clipping long text.
