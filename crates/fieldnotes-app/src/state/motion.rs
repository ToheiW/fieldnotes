use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use fieldnotes_core::{ClassId, GroupId, StudentId, YearMonth};

use crate::theme::{CubicBezier, MotionDuration};

const VISIBILITY_EPSILON: f32 = 0.001;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EasingCurve {
    EaseOut,
    EaseInOut,
    EaseDrawer,
    Linear,
}

impl EasingCurve {
    /// Evaluates the easing curve at normalized progress `t` (clamped to `0.0..=1.0`).
    #[must_use]
    pub fn sample(self, t: f32) -> f32 {
        if !t.is_finite() || t <= 0.0 {
            return 0.0;
        }
        if t >= 1.0 {
            return 1.0;
        }
        match self {
            Self::Linear => t,
            Self::EaseOut => sample_cubic_bezier(CubicBezier::EASE_OUT, t),
            Self::EaseInOut => sample_cubic_bezier(CubicBezier::EASE_IN_OUT, t),
            Self::EaseDrawer => sample_cubic_bezier(CubicBezier::EASE_DRAWER, t),
        }
    }
}

/// Solves `B_x(u) = t` for `u in [0, 1]` using Newton-Raphson with bisection fallback,
/// then returns `B_y(u)`.
fn sample_cubic_bezier((x1, y1, x2, y2): (f32, f32, f32, f32), t: f32) -> f32 {
    let target_x = f64::from(t);
    let cx = 3.0 * f64::from(x1);
    let bx = 3.0 * (f64::from(x2) - f64::from(x1)) - cx;
    let ax = 1.0 - cx - bx;

    let cy = 3.0 * f64::from(y1);
    let by = 3.0 * (f64::from(y2) - f64::from(y1)) - cy;
    let ay = 1.0 - cy - by;

    let eval_x = |u: f64| ((ax * u + bx) * u + cx) * u;
    let eval_dx = |u: f64| (3.0 * ax * u + 2.0 * bx) * u + cx;
    let eval_y = |u: f64| ((ay * u + by) * u + cy) * u;

    const EPSILON: f64 = 1e-6;
    let mut u = target_x;
    let mut converged = false;

    for _ in 0..8 {
        let err = eval_x(u) - target_x;
        if err.abs() < EPSILON {
            converged = true;
            break;
        }
        let slope = eval_dx(u);
        if slope.abs() < EPSILON {
            break;
        }
        let next = u - err / slope;
        if !(0.0..=1.0).contains(&next) {
            break;
        }
        u = next;
    }

    if !converged {
        let mut lo = 0.0;
        let mut hi = 1.0;
        u = target_x;
        for _ in 0..24 {
            let x = eval_x(u);
            if (x - target_x).abs() < EPSILON {
                break;
            }
            if x < target_x {
                lo = u;
            } else {
                hi = u;
            }
            u = 0.5 * (lo + hi);
        }
    }

    (eval_y(u) as f32).clamp(0.0, 1.0)
}

/// Interruptible scalar transition evaluated purely from timestamps so it can be
/// unit-tested deterministically without a GPUI window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimatedFloat {
    from: f32,
    to: f32,
    started_at: Option<Instant>,
    duration: Duration,
    curve: EasingCurve,
}

impl AnimatedFloat {
    #[must_use]
    pub fn settled(value: f32) -> Self {
        Self {
            from: value,
            to: value,
            started_at: None,
            duration: Duration::ZERO,
            curve: EasingCurve::Linear,
        }
    }

    #[must_use]
    pub fn target(&self) -> f32 {
        self.to
    }

    #[must_use]
    pub fn value_at(&self, now: Instant) -> f32 {
        let Some(started_at) = self.started_at else {
            return self.to;
        };
        if self.duration.is_zero() {
            return self.to;
        }
        let elapsed = now.saturating_duration_since(started_at);
        if elapsed >= self.duration {
            return self.to;
        }
        let raw_t = (elapsed.as_secs_f64() / self.duration.as_secs_f64()) as f32;
        let eased = self.curve.sample(raw_t);
        self.from + (self.to - self.from) * eased
    }

    #[must_use]
    pub fn is_active(&self, now: Instant) -> bool {
        let Some(started_at) = self.started_at else {
            return false;
        };
        if self.duration.is_zero() || (self.to - self.from).abs() <= f32::EPSILON {
            return false;
        }
        now.saturating_duration_since(started_at) < self.duration
    }

    /// Starts a new transition from the current interpolated value so mid-flight
    /// reversals never snap or restart from the previous endpoint.
    pub fn retarget(&mut self, target: f32, duration: Duration, curve: EasingCurve, now: Instant) {
        let current = self.value_at(now);
        if duration.is_zero() || (target - current).abs() <= f32::EPSILON {
            self.snap(target);
            return;
        }
        self.from = current;
        self.to = target;
        self.started_at = Some(now);
        self.duration = duration;
        self.curve = curve;
    }

    pub fn snap(&mut self, value: f32) {
        self.from = value;
        self.to = value;
        self.started_at = None;
        self.duration = Duration::ZERO;
        self.curve = EasingCurve::Linear;
    }
}

/// Pure motion state for animated UI surfaces in `fieldnotes-app`.
#[derive(Debug, Clone)]
pub struct MotionState {
    pub reduced_motion: bool,
    pub settings_drawer: AnimatedFloat,
    pub settings_scrim: AnimatedFloat,
    pub class_menu: AnimatedFloat,
    pub compare_prev_panel: AnimatedFloat,
    pub progress_context: Option<(Option<ClassId>, YearMonth)>,
    pub progress_bar: AnimatedFloat,
    pub last_done_complete: bool,
    pub completion_pulse: AnimatedFloat,
    pub duplicate_clusters: HashMap<GroupId, AnimatedFloat>,
    pub duplicate_cluster_context: Option<(Option<StudentId>, YearMonth)>,
}

impl Default for MotionState {
    fn default() -> Self {
        Self::new(false)
    }
}

impl MotionState {
    #[must_use]
    pub fn new(reduced_motion: bool) -> Self {
        Self {
            reduced_motion,
            settings_drawer: AnimatedFloat::settled(0.0),
            settings_scrim: AnimatedFloat::settled(0.0),
            class_menu: AnimatedFloat::settled(0.0),
            compare_prev_panel: AnimatedFloat::settled(0.0),
            progress_context: None,
            progress_bar: AnimatedFloat::settled(0.0),
            last_done_complete: false,
            completion_pulse: AnimatedFloat::settled(0.0),
            duplicate_clusters: HashMap::new(),
            duplicate_cluster_context: None,
        }
    }

    /// Idempotently synchronizes the Settings drawer and scrim animations with `open`.
    pub fn sync_settings_open(&mut self, open: bool, now: Instant) {
        let target = if open { 1.0 } else { 0.0 };

        if (self.settings_drawer.target() - target).abs() > f32::EPSILON {
            let (duration_ms, curve) = match (open, self.reduced_motion) {
                (true, false) => (MotionDuration::DRAWER_ENTER_MS, EasingCurve::EaseDrawer),
                (false, false) => (MotionDuration::DRAWER_EXIT_MS, EasingCurve::EaseDrawer),
                (true, true) => (
                    MotionDuration::DRAWER_ENTER_REDUCED_MS,
                    EasingCurve::EaseOut,
                ),
                (false, true) => (MotionDuration::DRAWER_EXIT_REDUCED_MS, EasingCurve::EaseOut),
            };
            self.settings_drawer
                .retarget(target, Duration::from_millis(duration_ms), curve, now);
        }

        if (self.settings_scrim.target() - target).abs() > f32::EPSILON {
            let duration_ms = if self.reduced_motion {
                MotionDuration::SCRIM_FADE_REDUCED_MS
            } else {
                MotionDuration::SCRIM_FADE_MS
            };
            self.settings_scrim.retarget(
                target,
                Duration::from_millis(duration_ms),
                EasingCurve::EaseOut,
                now,
            );
        }
    }

    #[must_use]
    pub fn settings_drawer_progress(&self, now: Instant) -> f32 {
        self.settings_drawer.value_at(now)
    }

    #[must_use]
    pub fn settings_scrim_progress(&self, now: Instant) -> f32 {
        self.settings_scrim.value_at(now)
    }

    #[must_use]
    pub fn settings_visible(&self, open: bool, now: Instant) -> bool {
        open || self.settings_drawer.value_at(now) > VISIBILITY_EPSILON
            || self.settings_scrim.value_at(now) > VISIBILITY_EPSILON
    }

    /// Idempotently synchronizes the top-bar Class switcher dropdown animation with `open`.
    pub fn sync_class_menu(&mut self, open: bool, now: Instant) {
        let target = if open { 1.0 } else { 0.0 };
        if (self.class_menu.target() - target).abs() > f32::EPSILON {
            let duration_ms = if self.reduced_motion {
                MotionDuration::DROPDOWN_REDUCED_MS
            } else {
                MotionDuration::DROPDOWN_MS
            };
            self.class_menu.retarget(
                target,
                Duration::from_millis(duration_ms),
                EasingCurve::EaseOut,
                now,
            );
        }
    }

    #[must_use]
    pub fn class_menu_progress(&self, now: Instant) -> f32 {
        self.class_menu.value_at(now)
    }

    #[must_use]
    pub fn class_menu_visible(&self, open: bool, now: Instant) -> bool {
        open || self.class_menu.value_at(now) > VISIBILITY_EPSILON
    }

    /// Idempotently synchronizes the Report Studio "Compare Prev Month" panel animation with `open`.
    pub fn sync_compare_prev_month(&mut self, open: bool, now: Instant) {
        let target = if open { 1.0 } else { 0.0 };
        if (self.compare_prev_panel.target() - target).abs() > f32::EPSILON {
            let duration_ms = if self.reduced_motion {
                MotionDuration::PANEL_REDUCED_MS
            } else {
                MotionDuration::PANEL_MS
            };
            self.compare_prev_panel.retarget(
                target,
                Duration::from_millis(duration_ms),
                EasingCurve::EaseOut,
                now,
            );
        }
    }

    #[must_use]
    pub fn compare_prev_progress(&self, now: Instant) -> f32 {
        self.compare_prev_panel.value_at(now)
    }

    #[must_use]
    pub fn compare_prev_visible(&self, open: bool, now: Instant) -> bool {
        open || self.compare_prev_panel.value_at(now) > VISIBILITY_EPSILON
    }

    /// Synchronizes the Report Studio Class Progress bar and 100% completion pulse.
    ///
    /// Snaps without animation before initial load finishes or when `(class_id, month)`
    /// changes so switching months or classes never drains backwards or replays the
    /// completion highlight on an already-finished historical month.
    pub fn sync_report_progress(
        &mut self,
        class_id: Option<ClassId>,
        month: YearMonth,
        done: usize,
        total: usize,
        initial_loaded: bool,
        now: Instant,
    ) {
        let ratio = if total == 0 {
            0.0
        } else {
            (done as f32 / total as f32).clamp(0.0, 1.0)
        };
        let is_complete = total > 0 && done == total;
        let context = Some((class_id, month));

        if !initial_loaded {
            self.progress_bar.snap(ratio);
            self.completion_pulse.snap(0.0);
            self.progress_context = None;
            self.last_done_complete = is_complete;
            return;
        }

        if self.progress_context != context {
            self.progress_bar.snap(ratio);
            self.completion_pulse.snap(0.0);
            self.progress_context = context;
            self.last_done_complete = is_complete;
            return;
        }

        if (self.progress_bar.target() - ratio).abs() > f32::EPSILON {
            let duration_ms = if self.reduced_motion {
                MotionDuration::PROGRESS_REDUCED_MS
            } else {
                MotionDuration::PROGRESS_MS
            };
            self.progress_bar.retarget(
                ratio,
                Duration::from_millis(duration_ms),
                EasingCurve::EaseOut,
                now,
            );
        }

        if !is_complete {
            self.completion_pulse.snap(0.0);
        } else if !self.last_done_complete && !self.reduced_motion {
            // Reset to 0.0 before retargeting so a second completion after reopening a draft
            // replays the full 0 -> 1 -> 0 bell curve instead of no-oping at 1.0.
            self.completion_pulse.snap(0.0);
            self.completion_pulse.retarget(
                1.0,
                Duration::from_millis(MotionDuration::COMPLETION_PULSE_MS),
                EasingCurve::EaseInOut,
                now,
            );
        }

        self.last_done_complete = is_complete;
    }

    #[must_use]
    pub fn report_progress_ratio(&self, now: Instant) -> f32 {
        self.progress_bar.value_at(now).clamp(0.0, 1.0)
    }

    /// Evaluates a smooth bell curve (`sin(p * PI)`) so the 100% highlight blooms `0 -> 1 -> 0`
    /// and settles cleanly at `0.0` once finished.
    #[must_use]
    pub fn completion_pulse_intensity(&self, now: Instant) -> f32 {
        if !self.completion_pulse.is_active(now) {
            return 0.0;
        }
        let progress = self.completion_pulse.value_at(now).clamp(0.0, 1.0);
        (progress * std::f32::consts::PI).sin().clamp(0.0, 1.0)
    }

    /// Synchronizes per-cluster unfold/collapse animations for Report Studio Duplicate Clusters.
    ///
    /// Snaps without animation when `(student_id, month)` changes so switching students or months
    /// never replays stale collapse/expand transitions.
    pub fn sync_duplicate_clusters(
        &mut self,
        student_id: Option<StudentId>,
        month: YearMonth,
        expanded_ids: &HashSet<GroupId>,
        visible_cluster_ids: &[GroupId],
        now: Instant,
    ) {
        let context = Some((student_id, month));
        if self.duplicate_cluster_context != context {
            self.duplicate_clusters.clear();
            for &group_id in visible_cluster_ids {
                if expanded_ids.contains(&group_id) {
                    self.duplicate_clusters
                        .insert(group_id, AnimatedFloat::settled(1.0));
                }
            }
            self.duplicate_cluster_context = context;
            return;
        }

        let duration = Duration::from_millis(if self.reduced_motion {
            MotionDuration::ACCORDION_REDUCED_MS
        } else {
            MotionDuration::ACCORDION_MS
        });

        for &group_id in visible_cluster_ids {
            let is_expanded = expanded_ids.contains(&group_id);
            let target = if is_expanded { 1.0 } else { 0.0 };

            if is_expanded {
                let anim = self
                    .duplicate_clusters
                    .entry(group_id)
                    .or_insert_with(|| AnimatedFloat::settled(0.0));
                if (anim.target() - target).abs() > f32::EPSILON {
                    anim.retarget(target, duration, EasingCurve::EaseOut, now);
                }
            } else if let Some(anim) = self.duplicate_clusters.get_mut(&group_id)
                && (anim.target() - target).abs() > f32::EPSILON
            {
                anim.retarget(target, duration, EasingCurve::EaseOut, now);
            }
        }

        self.duplicate_clusters.retain(|group_id, anim| {
            if !visible_cluster_ids.contains(group_id) {
                return false;
            }
            let is_expanded = expanded_ids.contains(group_id);
            !(!is_expanded && !anim.is_active(now) && anim.value_at(now) <= VISIBILITY_EPSILON)
        });
    }

    #[must_use]
    pub fn duplicate_cluster_progress(
        &self,
        group_id: GroupId,
        expanded: bool,
        now: Instant,
    ) -> f32 {
        if let Some(anim) = self.duplicate_clusters.get(&group_id) {
            anim.value_at(now).clamp(0.0, 1.0)
        } else if expanded {
            1.0
        } else {
            0.0
        }
    }

    #[must_use]
    pub fn is_any_active(&self, now: Instant) -> bool {
        self.settings_drawer.is_active(now)
            || self.settings_scrim.is_active(now)
            || self.class_menu.is_active(now)
            || self.compare_prev_panel.is_active(now)
            || self.progress_bar.is_active(now)
            || self.completion_pulse.is_active(now)
            || self
                .duplicate_clusters
                .values()
                .any(|anim| anim.is_active(now))
    }
}

/// Parses stdout from `defaults read com.apple.universalaccess reduceMotion`.
#[must_use]
pub fn parse_macos_reduce_motion_output(stdout: &str) -> bool {
    stdout.trim() == "1"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cubic_bezier_boundaries_clamping_and_monotonicity() {
        let curves = [
            EasingCurve::Linear,
            EasingCurve::EaseOut,
            EasingCurve::EaseInOut,
            EasingCurve::EaseDrawer,
        ];

        for curve in curves {
            assert_eq!(curve.sample(-0.5), 0.0);
            assert_eq!(curve.sample(0.0), 0.0);
            assert_eq!(curve.sample(1.0), 1.0);
            assert_eq!(curve.sample(1.5), 1.0);
            assert_eq!(curve.sample(f32::NAN), 0.0);
            assert_eq!(curve.sample(f32::NEG_INFINITY), 0.0);
            assert_eq!(curve.sample(f32::INFINITY), 0.0);

            let mut prev = 0.0;
            for step in 1..=100 {
                let t = step as f32 / 100.0;
                let y = curve.sample(t);
                assert!(
                    y >= prev - 1e-5,
                    "{curve:?} decreased at t={t}: prev={prev}, y={y}"
                );
                assert!((0.0..=1.0).contains(&y));
                prev = y;
            }
        }

        // Fast-start curves must be ahead of linear at t=0.5.
        assert!(EasingCurve::EaseOut.sample(0.5) > 0.8);
        assert!(EasingCurve::EaseDrawer.sample(0.5) > 0.75);
        // EaseInOut starts slower than linear at t=0.25 and overtakes near the end.
        assert!(EasingCurve::EaseInOut.sample(0.25) < 0.25);
        assert!(EasingCurve::EaseInOut.sample(0.75) > 0.75);
    }

    #[test]
    fn animated_float_settles_and_interpolates() {
        let start = Instant::now();
        let mut anim = AnimatedFloat::settled(0.0);
        assert!(!anim.is_active(start));
        assert_eq!(anim.value_at(start), 0.0);

        anim.retarget(1.0, Duration::from_millis(200), EasingCurve::Linear, start);
        assert!(anim.is_active(start));
        assert_eq!(anim.value_at(start), 0.0);

        let mid = start + Duration::from_millis(100);
        assert!(anim.is_active(mid));
        assert!((anim.value_at(mid) - 0.5).abs() < 1e-4);

        let end = start + Duration::from_millis(200);
        assert!(!anim.is_active(end));
        assert_eq!(anim.value_at(end), 1.0);

        let after = start + Duration::from_millis(500);
        assert!(!anim.is_active(after));
        assert_eq!(anim.value_at(after), 1.0);
    }

    #[test]
    fn animated_float_interruptible_mid_flight_retarget() {
        let t0 = Instant::now();
        let mut anim = AnimatedFloat::settled(0.0);
        anim.retarget(1.0, Duration::from_millis(280), EasingCurve::EaseDrawer, t0);

        let t_mid = t0 + Duration::from_millis(100);
        let mid_value = anim.value_at(t_mid);
        assert!(mid_value > 0.1 && mid_value < 0.99);

        // Reverse mid-open: must start from `mid_value` rather than jumping to 1.0 or 0.0.
        anim.retarget(
            0.0,
            Duration::from_millis(220),
            EasingCurve::EaseDrawer,
            t_mid,
        );
        assert!((anim.value_at(t_mid) - mid_value).abs() < 1e-5);
        assert!(anim.is_active(t_mid));

        let t_retreat = t_mid + Duration::from_millis(110);
        let retreat_value = anim.value_at(t_retreat);
        assert!(retreat_value < mid_value && retreat_value > 0.0);

        let t_done = t_mid + Duration::from_millis(220);
        assert!(!anim.is_active(t_done));
        assert_eq!(anim.value_at(t_done), 0.0);
    }

    #[test]
    fn animated_float_snap_stops_animation_immediately() {
        let t0 = Instant::now();
        let mut anim = AnimatedFloat::settled(0.0);
        anim.retarget(1.0, Duration::from_millis(200), EasingCurve::EaseOut, t0);
        assert!(anim.is_active(t0 + Duration::from_millis(50)));

        anim.snap(0.4);
        assert!(!anim.is_active(t0 + Duration::from_millis(50)));
        assert_eq!(anim.value_at(t0 + Duration::from_millis(50)), 0.4);
        assert_eq!(anim.target(), 0.4);
    }

    #[test]
    fn motion_state_settings_normal_and_interruptible() {
        let t0 = Instant::now();
        let mut motion = MotionState::new(false);

        assert!(!motion.is_any_active(t0));
        assert!(!motion.settings_visible(false, t0));

        // Open settings: drawer takes 280ms, scrim takes 200ms.
        motion.sync_settings_open(true, t0);
        assert!(motion.is_any_active(t0));
        assert!(motion.settings_visible(true, t0));

        // Calling sync repeatedly with the same open state must not restart the animation.
        let t100 = t0 + Duration::from_millis(100);
        let before = motion.settings_drawer_progress(t100);
        motion.sync_settings_open(true, t100);
        let after = motion.settings_drawer_progress(t100);
        assert!((before - after).abs() < 1e-6);

        // At 210ms, scrim has settled (200ms) while drawer is still animating (280ms).
        let t210 = t0 + Duration::from_millis(210);
        assert!(!motion.settings_scrim.is_active(t210));
        assert!(motion.settings_drawer.is_active(t210));
        assert!(motion.is_any_active(t210));

        // At 280ms, both are settled.
        let t280 = t0 + Duration::from_millis(280);
        assert!(!motion.is_any_active(t280));
        assert_eq!(motion.settings_drawer_progress(t280), 1.0);
        assert_eq!(motion.settings_scrim_progress(t280), 1.0);

        // Close settings: drawer stays mounted until exit completes (220ms).
        motion.sync_settings_open(false, t280);
        assert!(motion.is_any_active(t280));
        assert!(motion.settings_visible(false, t280 + Duration::from_millis(100)));

        let t_closed = t280 + Duration::from_millis(220);
        assert!(!motion.is_any_active(t_closed));
        assert!(!motion.settings_visible(false, t_closed));
    }

    #[test]
    fn motion_state_settings_reduced_motion_durations() {
        let t0 = Instant::now();
        let mut motion = MotionState::new(true);

        motion.sync_settings_open(true, t0);
        // Reduced motion drawer enter is 180ms, scrim is 160ms.
        assert!(
            motion
                .settings_scrim
                .is_active(t0 + Duration::from_millis(150))
        );
        assert!(
            !motion
                .settings_scrim
                .is_active(t0 + Duration::from_millis(160))
        );
        assert!(
            motion
                .settings_drawer
                .is_active(t0 + Duration::from_millis(170))
        );
        assert!(
            !motion
                .settings_drawer
                .is_active(t0 + Duration::from_millis(180))
        );

        let t_close = t0 + Duration::from_millis(200);
        motion.sync_settings_open(false, t_close);
        // Reduced motion drawer exit and scrim fade are both 160ms.
        assert!(motion.is_any_active(t_close + Duration::from_millis(150)));
        assert!(!motion.is_any_active(t_close + Duration::from_millis(160)));
        assert!(!motion.settings_visible(false, t_close + Duration::from_millis(160)));
    }

    #[test]
    fn motion_state_compare_prev_month_open_close_and_interruptible() {
        let t0 = Instant::now();
        let mut motion = MotionState::new(false);

        assert!(!motion.is_any_active(t0));
        assert!(!motion.compare_prev_visible(false, t0));
        assert_eq!(motion.compare_prev_progress(t0), 0.0);

        // Open panel: 220ms EaseOut.
        motion.sync_compare_prev_month(true, t0);
        assert!(motion.is_any_active(t0));
        assert!(motion.compare_prev_visible(true, t0));
        assert_eq!(motion.compare_prev_progress(t0), 0.0);

        // Repeated sync with same state must be idempotent.
        let t90 = t0 + Duration::from_millis(90);
        let progress_before = motion.compare_prev_progress(t90);
        assert!(progress_before > 0.1 && progress_before < 1.0);
        motion.sync_compare_prev_month(true, t90);
        assert!((motion.compare_prev_progress(t90) - progress_before).abs() < 1e-6);

        // Mid-flight interruption: close before open finishes.
        motion.sync_compare_prev_month(false, t90);
        assert!(motion.is_any_active(t90));
        assert!(motion.compare_prev_visible(false, t90));
        assert!((motion.compare_prev_progress(t90) - progress_before).abs() < 1e-5);

        // Progress retreats smoothly toward 0.0 without jumping.
        let t150 = t90 + Duration::from_millis(60);
        let retreating = motion.compare_prev_progress(t150);
        assert!(retreating > 0.0 && retreating < progress_before);
        assert!(motion.compare_prev_visible(false, t150));

        // Interrupt again mid-close to reopen from current progress.
        motion.sync_compare_prev_month(true, t150);
        assert!((motion.compare_prev_progress(t150) - retreating).abs() < 1e-5);
        assert!(motion.is_any_active(t150));

        // Reaches 1.0 after 220ms from t150.
        let t_open_done = t150 + Duration::from_millis(MotionDuration::PANEL_MS);
        assert!(!motion.is_any_active(t_open_done));
        assert_eq!(motion.compare_prev_progress(t_open_done), 1.0);
        assert!(motion.compare_prev_visible(true, t_open_done));

        // Full close from settled open state unmounts once settled.
        motion.sync_compare_prev_month(false, t_open_done);
        assert!(motion.is_any_active(t_open_done));
        assert!(motion.compare_prev_visible(false, t_open_done + Duration::from_millis(100)));

        let t_closed = t_open_done + Duration::from_millis(MotionDuration::PANEL_MS);
        assert!(!motion.is_any_active(t_closed));
        assert_eq!(motion.compare_prev_progress(t_closed), 0.0);
        assert!(!motion.compare_prev_visible(false, t_closed));
    }

    #[test]
    fn motion_state_compare_prev_month_reduced_motion_durations() {
        let t0 = Instant::now();
        let mut motion = MotionState::new(true);

        motion.sync_compare_prev_month(true, t0);
        assert!(motion.is_any_active(t0 + Duration::from_millis(140)));
        assert!(
            !motion.is_any_active(t0 + Duration::from_millis(MotionDuration::PANEL_REDUCED_MS))
        );
        assert_eq!(
            motion.compare_prev_progress(
                t0 + Duration::from_millis(MotionDuration::PANEL_REDUCED_MS)
            ),
            1.0
        );

        let t_close = t0 + Duration::from_millis(200);
        motion.sync_compare_prev_month(false, t_close);
        assert!(motion.compare_prev_visible(false, t_close + Duration::from_millis(75)));
        assert!(motion.is_any_active(t_close + Duration::from_millis(140)));
        assert!(
            !motion
                .is_any_active(t_close + Duration::from_millis(MotionDuration::PANEL_REDUCED_MS))
        );
        assert!(!motion.compare_prev_visible(
            false,
            t_close + Duration::from_millis(MotionDuration::PANEL_REDUCED_MS)
        ));
    }

    #[test]
    fn motion_state_report_progress_initial_load_snaps() -> Result<(), fieldnotes_core::CoreError> {
        let t0 = Instant::now();
        let april = YearMonth::new(2026, 4)?;
        let class_a = Some(ClassId(1));
        let mut motion = MotionState::new(false);

        // Pre-load frames snap and stay inactive.
        motion.sync_report_progress(None, april, 0, 0, false, t0);
        assert!(!motion.is_any_active(t0));
        assert_eq!(motion.report_progress_ratio(t0), 0.0);
        assert_eq!(motion.completion_pulse_intensity(t0), 0.0);

        // First loaded frame snaps directly to 100% without animating or pulsing.
        let t1 = t0 + Duration::from_millis(50);
        motion.sync_report_progress(class_a, april, 4, 4, true, t1);
        assert!(!motion.is_any_active(t1));
        assert_eq!(motion.report_progress_ratio(t1), 1.0);
        assert_eq!(motion.completion_pulse_intensity(t1), 0.0);
        assert_eq!(motion.progress_context, Some((class_a, april)));
        assert!(motion.last_done_complete);
        Ok(())
    }

    #[test]
    fn motion_state_report_progress_month_and_class_switch_snap()
    -> Result<(), fieldnotes_core::CoreError> {
        let t0 = Instant::now();
        let march = YearMonth::new(2026, 3)?;
        let april = YearMonth::new(2026, 4)?;
        let class_a = Some(ClassId(1));
        let class_b = Some(ClassId(2));
        let mut motion = MotionState::new(false);

        // Load April at 100% (snaps).
        motion.sync_report_progress(class_a, april, 3, 3, true, t0);
        assert_eq!(motion.report_progress_ratio(t0), 1.0);
        assert!(!motion.is_any_active(t0));

        // Switch to March at 0%: snaps immediately without draining backwards.
        let t1 = t0 + Duration::from_millis(40);
        motion.sync_report_progress(class_a, march, 0, 3, true, t1);
        assert!(!motion.is_any_active(t1));
        assert_eq!(motion.report_progress_ratio(t1), 0.0);
        assert_eq!(motion.completion_pulse_intensity(t1), 0.0);

        // Switch back to already-completed April: snaps to 1.0 with NO completion pulse.
        let t2 = t1 + Duration::from_millis(40);
        motion.sync_report_progress(class_a, april, 3, 3, true, t2);
        assert!(!motion.is_any_active(t2));
        assert_eq!(motion.report_progress_ratio(t2), 1.0);
        assert_eq!(motion.completion_pulse_intensity(t2), 0.0);

        // Switch to another class at 50%: snaps cleanly.
        let t3 = t2 + Duration::from_millis(40);
        motion.sync_report_progress(class_b, april, 2, 4, true, t3);
        assert!(!motion.is_any_active(t3));
        assert!((motion.report_progress_ratio(t3) - 0.5).abs() < 1e-6);
        assert_eq!(motion.completion_pulse_intensity(t3), 0.0);

        // Switch to an empty class (0/0): snaps to 0.0, not complete.
        let t4 = t3 + Duration::from_millis(40);
        motion.sync_report_progress(Some(ClassId(3)), april, 0, 0, true, t4);
        assert!(!motion.is_any_active(t4));
        assert_eq!(motion.report_progress_ratio(t4), 0.0);
        assert!(!motion.last_done_complete);
        Ok(())
    }

    #[test]
    fn motion_state_report_progress_mark_done_and_reopen_retarget_smoothly()
    -> Result<(), fieldnotes_core::CoreError> {
        let t0 = Instant::now();
        let april = YearMonth::new(2026, 4)?;
        let class_a = Some(ClassId(1));
        let mut motion = MotionState::new(false);

        // Initial load at 1/4 done (0.25).
        motion.sync_report_progress(class_a, april, 1, 4, true, t0);
        assert!(!motion.is_any_active(t0));
        assert!((motion.report_progress_ratio(t0) - 0.25).abs() < 1e-6);

        // Mark another student Done -> 2/4 (0.50): glides over 260ms EaseOut.
        let t1 = t0 + Duration::from_millis(20);
        motion.sync_report_progress(class_a, april, 2, 4, true, t1);
        assert!(motion.is_any_active(t1));
        assert!((motion.report_progress_ratio(t1) - 0.25).abs() < 1e-6);

        // Repeated syncs at the same ratio must not restart the animation.
        let t_mid = t1 + Duration::from_millis(90);
        let mid_ratio = motion.report_progress_ratio(t_mid);
        assert!(mid_ratio > 0.26 && mid_ratio < 0.50);
        motion.sync_report_progress(class_a, april, 2, 4, true, t_mid);
        assert!((motion.report_progress_ratio(t_mid) - mid_ratio).abs() < 1e-6);

        // Reopen Draft mid-glide -> 1/4 (0.25): retargets smoothly from `mid_ratio`.
        motion.sync_report_progress(class_a, april, 1, 4, true, t_mid);
        assert!(motion.is_any_active(t_mid));
        assert!((motion.report_progress_ratio(t_mid) - mid_ratio).abs() < 1e-5);

        let t_retreat = t_mid + Duration::from_millis(100);
        let retreat_ratio = motion.report_progress_ratio(t_retreat);
        assert!(retreat_ratio < mid_ratio && retreat_ratio > 0.25);

        // Settles cleanly at 0.25 after PROGRESS_MS (260ms).
        let t_settled = t_mid + Duration::from_millis(MotionDuration::PROGRESS_MS);
        assert!(!motion.is_any_active(t_settled));
        assert!((motion.report_progress_ratio(t_settled) - 0.25).abs() < 1e-6);
        Ok(())
    }

    #[test]
    fn motion_state_report_progress_completion_pulse_triggers_once_and_settles()
    -> Result<(), fieldnotes_core::CoreError> {
        let t0 = Instant::now();
        let april = YearMonth::new(2026, 4)?;
        let class_a = Some(ClassId(1));
        let mut motion = MotionState::new(false);

        // Load at 2/3 done.
        motion.sync_report_progress(class_a, april, 2, 3, true, t0);
        assert_eq!(motion.completion_pulse_intensity(t0), 0.0);

        // Mark final student Done -> 3/3: glides bar and triggers 360ms bell-curve pulse.
        let t1 = t0 + Duration::from_millis(30);
        motion.sync_report_progress(class_a, april, 3, 3, true, t1);
        assert!(motion.progress_bar.is_active(t1));
        assert!(motion.completion_pulse.is_active(t1));
        assert!(motion.is_any_active(t1));
        assert_eq!(motion.completion_pulse_intensity(t1), 0.0);

        // Halfway through 360ms EaseInOut, pulse peaks near 1.0.
        let t_peak = t1 + Duration::from_millis(MotionDuration::COMPLETION_PULSE_MS / 2);
        let peak_intensity = motion.completion_pulse_intensity(t_peak);
        assert!(
            peak_intensity > 0.9,
            "expected peak near 1.0, got {peak_intensity}"
        );

        // Repeated sync while still 3/3 does not restart or loop the pulse.
        motion.sync_report_progress(class_a, april, 3, 3, true, t_peak);
        assert!((motion.completion_pulse_intensity(t_peak) - peak_intensity).abs() < 1e-6);

        // After 260ms progress bar is settled while completion pulse continues until 360ms.
        let t_after_bar = t1 + Duration::from_millis(MotionDuration::PROGRESS_MS);
        assert!(!motion.progress_bar.is_active(t_after_bar));
        assert!(motion.completion_pulse.is_active(t_after_bar));
        assert!(motion.is_any_active(t_after_bar));

        // At 360ms, pulse settles cleanly at 0.0 and never loops.
        let t_done = t1 + Duration::from_millis(MotionDuration::COMPLETION_PULSE_MS);
        assert!(!motion.is_any_active(t_done));
        assert_eq!(motion.completion_pulse_intensity(t_done), 0.0);
        motion.sync_report_progress(class_a, april, 3, 3, true, t_done);
        assert!(!motion.is_any_active(t_done));
        assert_eq!(motion.completion_pulse_intensity(t_done), 0.0);

        // Reopen Draft (< 100%) then Mark Done again replays the single pulse cleanly.
        let t_reopen = t_done + Duration::from_millis(50);
        motion.sync_report_progress(class_a, april, 2, 3, true, t_reopen);
        assert!(!motion.last_done_complete);
        assert_eq!(motion.completion_pulse_intensity(t_reopen), 0.0);

        let t_recomplete = t_reopen + Duration::from_millis(50);
        motion.sync_report_progress(class_a, april, 3, 3, true, t_recomplete);
        assert!(motion.completion_pulse.is_active(t_recomplete));
        assert!(
            motion.completion_pulse_intensity(
                t_recomplete + Duration::from_millis(MotionDuration::COMPLETION_PULSE_MS / 2)
            ) > 0.9
        );
        Ok(())
    }

    #[test]
    fn motion_state_report_progress_reduced_motion_glides_shorter_and_skips_pulse()
    -> Result<(), fieldnotes_core::CoreError> {
        let t0 = Instant::now();
        let april = YearMonth::new(2026, 4)?;
        let class_a = Some(ClassId(1));
        let mut motion = MotionState::new(true);

        motion.sync_report_progress(class_a, april, 2, 3, true, t0);
        assert!(!motion.is_any_active(t0));

        // Transition to 100% under reduced motion: 160ms bar glide, zero completion pulse.
        let t1 = t0 + Duration::from_millis(20);
        motion.sync_report_progress(class_a, april, 3, 3, true, t1);
        assert!(motion.progress_bar.is_active(t1));
        assert!(!motion.completion_pulse.is_active(t1));
        assert_eq!(motion.completion_pulse_intensity(t1), 0.0);
        assert_eq!(
            motion.completion_pulse_intensity(t1 + Duration::from_millis(100)),
            0.0
        );

        assert!(motion.is_any_active(t1 + Duration::from_millis(150)));
        assert!(
            !motion.is_any_active(t1 + Duration::from_millis(MotionDuration::PROGRESS_REDUCED_MS))
        );
        assert_eq!(
            motion.report_progress_ratio(
                t1 + Duration::from_millis(MotionDuration::PROGRESS_REDUCED_MS)
            ),
            1.0
        );
        Ok(())
    }

    #[test]
    fn motion_state_class_menu_open_close_and_interruptible() {
        let t0 = Instant::now();
        let mut motion = MotionState::new(false);

        assert!(!motion.is_any_active(t0));
        assert!(!motion.class_menu_visible(false, t0));
        assert_eq!(motion.class_menu_progress(t0), 0.0);

        // Open menu: 180ms EaseOut.
        motion.sync_class_menu(true, t0);
        assert!(motion.is_any_active(t0));
        assert!(motion.class_menu_visible(true, t0));
        assert_eq!(motion.class_menu_progress(t0), 0.0);

        // Repeated sync with the same state must be idempotent.
        let t70 = t0 + Duration::from_millis(70);
        let progress_before = motion.class_menu_progress(t70);
        assert!(progress_before > 0.1 && progress_before < 1.0);
        motion.sync_class_menu(true, t70);
        assert!((motion.class_menu_progress(t70) - progress_before).abs() < 1e-6);

        // Mid-flight interruption: close before open finishes.
        motion.sync_class_menu(false, t70);
        assert!(motion.is_any_active(t70));
        assert!(motion.class_menu_visible(false, t70));
        assert!((motion.class_menu_progress(t70) - progress_before).abs() < 1e-5);

        // Progress retreats smoothly toward 0.0 without jumping.
        let t120 = t70 + Duration::from_millis(50);
        let retreating = motion.class_menu_progress(t120);
        assert!(retreating > 0.0 && retreating < progress_before);
        assert!(motion.class_menu_visible(false, t120));

        // Interrupt again mid-close to reopen from current progress.
        motion.sync_class_menu(true, t120);
        assert!((motion.class_menu_progress(t120) - retreating).abs() < 1e-5);
        assert!(motion.is_any_active(t120));

        // Reaches 1.0 after 180ms from t120.
        let t_open_done = t120 + Duration::from_millis(MotionDuration::DROPDOWN_MS);
        assert!(!motion.is_any_active(t_open_done));
        assert_eq!(motion.class_menu_progress(t_open_done), 1.0);
        assert!(motion.class_menu_visible(true, t_open_done));

        // Full close from settled open state stays visible while animating out, then unmounts.
        motion.sync_class_menu(false, t_open_done);
        assert!(motion.is_any_active(t_open_done));
        assert!(motion.class_menu_visible(false, t_open_done + Duration::from_millis(80)));

        let t_closed = t_open_done + Duration::from_millis(MotionDuration::DROPDOWN_MS);
        assert!(!motion.is_any_active(t_closed));
        assert_eq!(motion.class_menu_progress(t_closed), 0.0);
        assert!(!motion.class_menu_visible(false, t_closed));
    }

    #[test]
    fn motion_state_class_menu_reduced_motion_durations() {
        let t0 = Instant::now();
        let mut motion = MotionState::new(true);

        motion.sync_class_menu(true, t0);
        assert!(motion.is_any_active(t0 + Duration::from_millis(130)));
        assert!(
            !motion.is_any_active(t0 + Duration::from_millis(MotionDuration::DROPDOWN_REDUCED_MS))
        );
        assert_eq!(
            motion.class_menu_progress(
                t0 + Duration::from_millis(MotionDuration::DROPDOWN_REDUCED_MS)
            ),
            1.0
        );

        let t_close = t0 + Duration::from_millis(200);
        motion.sync_class_menu(false, t_close);
        assert!(motion.class_menu_visible(false, t_close + Duration::from_millis(70)));
        assert!(motion.is_any_active(t_close + Duration::from_millis(130)));
        assert!(
            !motion.is_any_active(
                t_close + Duration::from_millis(MotionDuration::DROPDOWN_REDUCED_MS)
            )
        );
        assert!(!motion.class_menu_visible(
            false,
            t_close + Duration::from_millis(MotionDuration::DROPDOWN_REDUCED_MS)
        ));
    }

    #[test]
    fn motion_state_duplicate_clusters_expand_collapse_interrupt_and_prune()
    -> Result<(), fieldnotes_core::CoreError> {
        let t0 = Instant::now();
        let april = YearMonth::new(2026, 4)?;
        let student = Some(StudentId(1));
        let group_a = GroupId(10);
        let visible = [group_a];
        let mut expanded = HashSet::new();
        let mut motion = MotionState::new(false);

        // Initial context sync with cluster collapsed stays idle and empty.
        motion.sync_duplicate_clusters(student, april, &expanded, &visible, t0);
        assert!(!motion.is_any_active(t0));
        assert!(motion.duplicate_clusters.is_empty());
        assert_eq!(motion.duplicate_cluster_progress(group_a, false, t0), 0.0);

        // Expand cluster: animates 0.0 -> 1.0 over ACCORDION_MS (200ms) EaseOut.
        expanded.insert(group_a);
        let t1 = t0 + Duration::from_millis(10);
        motion.sync_duplicate_clusters(student, april, &expanded, &visible, t1);
        assert!(motion.is_any_active(t1));
        assert_eq!(motion.duplicate_cluster_progress(group_a, true, t1), 0.0);

        // Repeated sync while expanding is idempotent and does not restart the animation.
        let t_mid = t1 + Duration::from_millis(80);
        let mid_progress = motion.duplicate_cluster_progress(group_a, true, t_mid);
        assert!(mid_progress > 0.1 && mid_progress < 1.0);
        motion.sync_duplicate_clusters(student, april, &expanded, &visible, t_mid);
        assert!(
            (motion.duplicate_cluster_progress(group_a, true, t_mid) - mid_progress).abs() < 1e-6
        );

        // Mid-flight interruption: collapse before expansion finishes.
        expanded.remove(&group_a);
        motion.sync_duplicate_clusters(student, april, &expanded, &visible, t_mid);
        assert!(motion.is_any_active(t_mid));
        assert!(
            (motion.duplicate_cluster_progress(group_a, false, t_mid) - mid_progress).abs() < 1e-5
        );

        // Progress retreats smoothly toward 0.0.
        let t_retreat = t_mid + Duration::from_millis(60);
        let retreating = motion.duplicate_cluster_progress(group_a, false, t_retreat);
        assert!(retreating > 0.0 && retreating < mid_progress);

        // Interrupt again mid-collapse to re-expand smoothly from `retreating`.
        expanded.insert(group_a);
        motion.sync_duplicate_clusters(student, april, &expanded, &visible, t_retreat);
        assert!(
            (motion.duplicate_cluster_progress(group_a, true, t_retreat) - retreating).abs() < 1e-5
        );

        // Settles cleanly at 1.0 after ACCORDION_MS.
        let t_open_done = t_retreat + Duration::from_millis(MotionDuration::ACCORDION_MS);
        assert!(!motion.is_any_active(t_open_done));
        assert_eq!(
            motion.duplicate_cluster_progress(group_a, true, t_open_done),
            1.0
        );

        // Full collapse from open state stays active during exit, then prunes once settled at 0.0.
        expanded.remove(&group_a);
        motion.sync_duplicate_clusters(student, april, &expanded, &visible, t_open_done);
        assert!(motion.is_any_active(t_open_done));
        assert!(motion.duplicate_clusters.contains_key(&group_a));

        let t_collapsing = t_open_done + Duration::from_millis(100);
        motion.sync_duplicate_clusters(student, april, &expanded, &visible, t_collapsing);
        assert!(motion.is_any_active(t_collapsing));
        assert!(motion.duplicate_clusters.contains_key(&group_a));
        assert!(motion.duplicate_cluster_progress(group_a, false, t_collapsing) > 0.001);

        let t_closed = t_open_done + Duration::from_millis(MotionDuration::ACCORDION_MS);
        assert!(!motion.is_any_active(t_closed));
        assert_eq!(
            motion.duplicate_cluster_progress(group_a, false, t_closed),
            0.0
        );
        motion.sync_duplicate_clusters(student, april, &expanded, &visible, t_closed);
        assert!(!motion.duplicate_clusters.contains_key(&group_a));
        assert!(!motion.is_any_active(t_closed));
        Ok(())
    }

    #[test]
    fn motion_state_duplicate_clusters_multi_cluster_independence_and_visibility_pruning()
    -> Result<(), fieldnotes_core::CoreError> {
        let t0 = Instant::now();
        let april = YearMonth::new(2026, 4)?;
        let student = Some(StudentId(1));
        let group_a = GroupId(10);
        let group_b = GroupId(20);
        let visible = [group_a, group_b];
        let mut expanded = HashSet::new();
        let mut motion = MotionState::new(false);

        motion.sync_duplicate_clusters(student, april, &expanded, &visible, t0);

        // Start expanding cluster A at t0.
        expanded.insert(group_a);
        motion.sync_duplicate_clusters(student, april, &expanded, &visible, t0);
        assert!(motion.is_any_active(t0));

        // At 100ms, expand cluster B; cluster A must keep progressing undisturbed.
        let t100 = t0 + Duration::from_millis(100);
        let a_before = motion.duplicate_cluster_progress(group_a, true, t100);
        expanded.insert(group_b);
        motion.sync_duplicate_clusters(student, april, &expanded, &visible, t100);
        assert!((motion.duplicate_cluster_progress(group_a, true, t100) - a_before).abs() < 1e-6);
        assert_eq!(motion.duplicate_cluster_progress(group_b, true, t100), 0.0);

        // At 200ms, cluster A is settled at 1.0 while cluster B is still animating.
        let t200 = t0 + Duration::from_millis(MotionDuration::ACCORDION_MS);
        assert_eq!(motion.duplicate_cluster_progress(group_a, true, t200), 1.0);
        let b_mid = motion.duplicate_cluster_progress(group_b, true, t200);
        assert!(b_mid > 0.1 && b_mid < 1.0);
        assert!(motion.is_any_active(t200));

        // Removing cluster B from visible_cluster_ids (e.g. unfolded) prunes it immediately.
        expanded.remove(&group_b);
        motion.sync_duplicate_clusters(student, april, &expanded, &[group_a], t200);
        assert!(!motion.duplicate_clusters.contains_key(&group_b));
        assert!(motion.duplicate_clusters.contains_key(&group_a));
        assert!(!motion.is_any_active(t200));
        Ok(())
    }

    #[test]
    fn motion_state_duplicate_clusters_reduced_motion_duration()
    -> Result<(), fieldnotes_core::CoreError> {
        let t0 = Instant::now();
        let april = YearMonth::new(2026, 4)?;
        let student = Some(StudentId(1));
        let group_a = GroupId(10);
        let visible = [group_a];
        let mut expanded = HashSet::new();
        let mut motion = MotionState::new(true);

        motion.sync_duplicate_clusters(student, april, &expanded, &visible, t0);

        // Expand uses ACCORDION_REDUCED_MS (140ms).
        expanded.insert(group_a);
        motion.sync_duplicate_clusters(student, april, &expanded, &visible, t0);
        assert!(motion.is_any_active(t0 + Duration::from_millis(130)));
        assert!(
            !motion.is_any_active(t0 + Duration::from_millis(MotionDuration::ACCORDION_REDUCED_MS))
        );
        assert_eq!(
            motion.duplicate_cluster_progress(
                group_a,
                true,
                t0 + Duration::from_millis(MotionDuration::ACCORDION_REDUCED_MS)
            ),
            1.0
        );

        // Collapse also uses ACCORDION_REDUCED_MS (140ms).
        let t_close = t0 + Duration::from_millis(200);
        expanded.remove(&group_a);
        motion.sync_duplicate_clusters(student, april, &expanded, &visible, t_close);
        assert!(motion.is_any_active(t_close + Duration::from_millis(130)));
        assert!(
            !motion.is_any_active(
                t_close + Duration::from_millis(MotionDuration::ACCORDION_REDUCED_MS)
            )
        );
        assert_eq!(
            motion.duplicate_cluster_progress(
                group_a,
                false,
                t_close + Duration::from_millis(MotionDuration::ACCORDION_REDUCED_MS)
            ),
            0.0
        );
        Ok(())
    }

    #[test]
    fn motion_state_duplicate_clusters_snaps_on_student_and_month_switch()
    -> Result<(), fieldnotes_core::CoreError> {
        let t0 = Instant::now();
        let march = YearMonth::new(2026, 3)?;
        let april = YearMonth::new(2026, 4)?;
        let student_a = Some(StudentId(1));
        let student_b = Some(StudentId(2));
        let group_a = GroupId(10);
        let group_b = GroupId(20);
        let mut motion = MotionState::new(false);

        // Start animating cluster A for student A in April.
        let mut expanded = HashSet::new();
        motion.sync_duplicate_clusters(student_a, april, &expanded, &[group_a], t0);
        expanded.insert(group_a);
        motion.sync_duplicate_clusters(student_a, april, &expanded, &[group_a], t0);
        assert!(motion.is_any_active(t0));

        // Switch to student B with group_b already expanded: clears stale animation and snaps to 1.0.
        let t_switch = t0 + Duration::from_millis(50);
        let mut expanded_b = HashSet::new();
        expanded_b.insert(group_b);
        motion.sync_duplicate_clusters(student_b, april, &expanded_b, &[group_b], t_switch);
        assert!(!motion.is_any_active(t_switch));
        assert!(!motion.duplicate_clusters.contains_key(&group_a));
        assert_eq!(
            motion.duplicate_cluster_progress(group_b, true, t_switch),
            1.0
        );

        // Start collapsing group_b, then switch month to March: clears and snaps with no active animation.
        expanded_b.remove(&group_b);
        motion.sync_duplicate_clusters(student_b, april, &expanded_b, &[group_b], t_switch);
        assert!(motion.is_any_active(t_switch));

        let t_month = t_switch + Duration::from_millis(40);
        motion.sync_duplicate_clusters(student_b, march, &HashSet::new(), &[group_b], t_month);
        assert!(!motion.is_any_active(t_month));
        assert!(motion.duplicate_clusters.is_empty());
        assert_eq!(
            motion.duplicate_cluster_progress(group_b, false, t_month),
            0.0
        );
        Ok(())
    }

    #[test]
    fn parse_macos_reduce_motion_output_handles_variants() {
        assert!(parse_macos_reduce_motion_output("1\n"));
        assert!(parse_macos_reduce_motion_output(" 1 "));
        assert!(!parse_macos_reduce_motion_output("0\n"));
        assert!(!parse_macos_reduce_motion_output(""));
        assert!(!parse_macos_reduce_motion_output("true\n"));
    }
}
