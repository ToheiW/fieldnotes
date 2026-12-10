use std::time::Instant;

use fieldnotes_core::{ClassId, CollationGroupType, CoreError, YearMonth};
use gpui_kit::component::input::{InputEvent, InputState, TextareaState};
use gpui_kit::component::v_flex;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use time::{OffsetDateTime, UtcOffset};

use crate::db_actor::{DbActor, load_workspace_snapshot};
use crate::state::{
    AppMode, AppState, DailyLogSection, MotionState, ReportStudioStudentData, WorkspaceSnapshot,
    parse_macos_reduce_motion_output,
};
use crate::theme::Palette;
use crate::views::app_shell::{CloseOverlay, FocusSearch, OpenQuickCapture};
use crate::views::quick_capture::render_quick_capture_modal;
use crate::views::settings_sheet::render_settings_sheet;
use crate::views::top_bar::{render_class_switcher_menu, render_top_bar};
use crate::views::workspace::render_workspace;
use crate::watcher::{DEFAULT_WATCH_DEBOUNCE, DbWatcher};

pub struct AppShell {
    pub state: AppState,
    pub local_offset: UtcOffset,
    pub(crate) db: DbActor,
    pub(crate) focus_handle: FocusHandle,
    pub search_input: Entity<InputState>,
    pub class_name_input: Entity<InputState>,
    pub class_year_input: Entity<InputState>,
    pub student_full_name_input: Entity<InputState>,
    pub student_short_name_input: Entity<InputState>,
    pub student_nickname_input: Entity<InputState>,
    pub student_pronouns_input: Entity<InputState>,
    pub student_avatar_color: String,
    pub tag_name_input: Entity<InputState>,
    pub tag_color_token: String,
    pub quick_capture_text_input: Entity<InputState>,
    pub quick_capture_context_input: Entity<InputState>,
    pub quick_capture_custom_date_input: Entity<InputState>,
    pub edit_obs_text_input: Entity<InputState>,
    pub edit_obs_context_input: Entity<InputState>,
    pub unsorted_paste_input: Entity<TextareaState>,
    pub triage_text_input: Entity<InputState>,
    pub triage_context_input: Entity<InputState>,
    pub triage_custom_date_input: Entity<InputState>,
    pub report_studio_search_input: Entity<InputState>,
    pub report_editor_input: Entity<TextareaState>,
    pub progression_summary_input: Entity<InputState>,
    pub(crate) syncing_report_editor: bool,
    pub(crate) pending_editor_sync: bool,
    pub(crate) pending_search_clear: bool,
    pub(crate) pending_clear_quick_capture: bool,
    pub(crate) pending_clear_class_form: bool,
    pub(crate) pending_reset_student_form: bool,
    pub(crate) pending_reset_tag_form: bool,
    pub(crate) pending_progress_snapshot: bool,
    pub(crate) report_autosave_generation: u64,
    pub(crate) motion: MotionState,
    pub(crate) motion_frame_now: Instant,
    _db_watcher: Option<DbWatcher>,
}

impl AppShell {
    pub fn new(
        db: DbActor,
        initial_month: YearMonth,
        local_offset: UtcOffset,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus_handle = cx.focus_handle();
        // Focus the root shell immediately so global shortcuts (⌘K, ⌘F, Esc) work on launch.
        window.focus(&focus_handle, cx);

        let search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Search observations… (⌘F)"));
        let class_name_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Class (e.g. N2)"));
        let class_year_input = cx.new(|cx| InputState::new(window, cx).placeholder("2026-27"));
        let student_full_name_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Full name"));
        let student_short_name_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Short name (@mention)"));
        let student_nickname_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Nickname (optional)"));
        let student_pronouns_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Pronouns (e.g. she/her)"));
        let tag_name_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Domain Tag name"));
        let quick_capture_text_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("@Mia & @\"Leo C.\" built a tall block bridge #Social")
        });
        let quick_capture_context_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("e.g. Block Corner, Garden walk, Circle time")
        });
        let quick_capture_custom_date_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("YYYY-MM-DD"));
        let edit_obs_text_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Observation text"));
        let edit_obs_context_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Context / location (optional)"));
        let unsorted_paste_input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("Paste phone notes, WeChat snippets, or a voice transcript...")
                .auto_grow(3, 8)
        });
        let triage_text_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Clean observation text (supports @Student and #tag)")
        });
        let triage_context_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Context / location (optional)"));
        let triage_custom_date_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("YYYY-MM-DD"));
        let report_studio_search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Filter students…"));
        let report_editor_input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("Write or refine this Student's monthly narrative Report…")
                .auto_grow(10, 28)
        });
        let progression_summary_input = cx
            .new(|cx| InputState::new(window, cx).placeholder("Brief growth progression summary…"));

        cx.subscribe_in(
            &quick_capture_text_input,
            window,
            |this, _, event: &InputEvent, window, cx| match event {
                InputEvent::Change => {
                    this.state.quick_capture.reset_autocomplete_index();
                    this.state.quick_capture.clear_error();
                    cx.notify();
                }
                InputEvent::PressEnter { .. } => {
                    this.on_quick_capture_enter(window, cx);
                }
                _ => {}
            },
        )
        .detach();

        cx.subscribe(
            &quick_capture_context_input,
            |_this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            },
        )
        .detach();

        cx.subscribe(
            &quick_capture_custom_date_input,
            |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.state.quick_capture.clear_error();
                    cx.notify();
                }
            },
        )
        .detach();

        cx.subscribe(&unsorted_paste_input, |_this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        })
        .detach();

        cx.subscribe(&triage_text_input, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                if let Some(triage) = this.state.triaging_inbox.as_mut() {
                    triage.clear_error();
                }
                cx.notify();
            }
        })
        .detach();

        cx.subscribe(
            &triage_custom_date_input,
            |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    if let Some(triage) = this.state.triaging_inbox.as_mut() {
                        triage.clear_error();
                    }
                    cx.notify();
                }
            },
        )
        .detach();

        cx.subscribe(&search_input, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.on_search_query_changed(cx);
            }
        })
        .detach();

        cx.subscribe(
            &report_studio_search_input,
            |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.on_report_studio_search_changed(cx);
                }
            },
        )
        .detach();

        cx.subscribe(&report_editor_input, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.on_report_editor_changed(cx);
            }
        })
        .detach();

        for input in [
            &class_name_input,
            &class_year_input,
            &student_full_name_input,
            &student_short_name_input,
            &tag_name_input,
        ] {
            cx.subscribe(input, |_this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            })
            .detach();
        }

        // Start filesystem watcher off GPUI's main/render thread to avoid blocking I/O.
        if let Some(db_path) = db.db_path().map(std::path::Path::to_path_buf) {
            let db_for_watcher = db.clone();
            cx.spawn(async move |weak, cx| {
                let watcher_result = cx
                    .background_executor()
                    .spawn(async move {
                        DbWatcher::start(&db_path, db_for_watcher, DEFAULT_WATCH_DEBOUNCE)
                    })
                    .await;
                match watcher_result {
                    Ok(watcher) => {
                        let _ = weak.update(cx, |this, _cx| {
                            this._db_watcher = Some(watcher);
                        });
                    }
                    Err(err) => {
                        eprintln!("failed to start FieldNotes database watcher: {err}");
                    }
                }
            })
            .detach();
        }

        let external_rx = db.subscribe_external_changes();
        cx.spawn(async move |weak, cx| {
            while external_rx.recv_async().await.is_ok() {
                let updated = weak.update(cx, |this, cx| {
                    this.reload_for_mcp_sync(cx);
                });
                if updated.is_err() {
                    break;
                }
            }
        })
        .detach();

        // Check macOS Reduce Motion off GPUI's render thread so launch never blocks on a subprocess.
        cx.spawn(async move |weak, cx| {
            let reduced_motion = cx
                .background_executor()
                .spawn(async move { detect_system_reduce_motion() })
                .await;
            let _ = weak.update(cx, |this, cx| {
                let effective = reduced_motion || cx.reduce_motion();
                if this.motion.reduced_motion != effective {
                    this.motion.reduced_motion = effective;
                    cx.notify();
                }
            });
        })
        .detach();

        let shell = Self {
            state: AppState::new(initial_month),
            local_offset,
            db,
            focus_handle,
            search_input,
            class_name_input,
            class_year_input,
            student_full_name_input,
            student_short_name_input,
            student_nickname_input,
            student_pronouns_input,
            student_avatar_color: "sage".to_owned(),
            tag_name_input,
            tag_color_token: "sage".to_owned(),
            quick_capture_text_input,
            quick_capture_context_input,
            quick_capture_custom_date_input,
            edit_obs_text_input,
            edit_obs_context_input,
            unsorted_paste_input,
            triage_text_input,
            triage_context_input,
            triage_custom_date_input,
            report_studio_search_input,
            report_editor_input,
            progression_summary_input,
            syncing_report_editor: false,
            pending_editor_sync: false,
            pending_search_clear: false,
            pending_clear_quick_capture: false,
            pending_clear_class_form: false,
            pending_reset_student_form: false,
            pending_reset_tag_form: false,
            pending_progress_snapshot: false,
            report_autosave_generation: 0,
            motion: MotionState::new(cx.reduce_motion()),
            motion_frame_now: Instant::now(),
            _db_watcher: None,
        };
        shell.reload_workspace(None, cx);
        shell
    }

    pub fn reload_workspace(&self, preferred_class_id: Option<ClassId>, cx: &mut Context<Self>) {
        let target_class = preferred_class_id.or(self.state.active_class_id);
        let month = self.state.active_month;
        let reply_rx = self
            .db
            .execute(move |store| load_workspace_snapshot(store, target_class, month));
        self.apply_snapshot_reply(reply_rx, cx);
    }

    /// Unified live-reload and manual `MCP Synced` refresh path.
    pub fn reload_for_mcp_sync(&mut self, cx: &mut Context<Self>) {
        self.state.mcp_sync.mark_syncing();
        cx.notify();

        self.db.record_data_version();
        let target_class = self.state.active_class_id;
        let month = self.state.active_month;
        let reply_rx = self
            .db
            .execute(move |store| load_workspace_snapshot(store, target_class, month));

        cx.spawn(async move |weak, cx| {
            if let Ok(result) = reply_rx.recv_async().await {
                let _ = weak.update(cx, |this, cx| {
                    match result {
                        Ok(snapshot) => {
                            this.apply_workspace_snapshot(snapshot, cx);
                            let now_local = OffsetDateTime::now_utc().to_offset(this.local_offset);
                            let synced_label =
                                format!("{:02}:{:02}", now_local.hour(), now_local.minute());
                            this.state.mcp_sync.mark_synced(synced_label);
                        }
                        Err(err) => {
                            this.state.mcp_sync.mark_synced("");
                            this.state.set_error(err.to_string());
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub(crate) fn flush_dirty_report_if_safe(&mut self, cx: &mut Context<Self>) {
        if self.state.report_studio.is_dirty()
            && self.state.report_studio.external_conflict.is_none()
        {
            self.flush_report_draft_now(cx);
        }
    }

    pub fn prev_month(&mut self, cx: &mut Context<Self>) {
        self.flush_dirty_report_if_safe(cx);
        self.state.prev_month();
        self.pending_editor_sync = true;
        self.pending_progress_snapshot = true;
        self.reload_workspace(self.state.active_class_id, cx);
        cx.notify();
    }

    pub fn next_month(&mut self, cx: &mut Context<Self>) {
        self.flush_dirty_report_if_safe(cx);
        self.state.next_month();
        self.pending_editor_sync = true;
        self.pending_progress_snapshot = true;
        self.reload_workspace(self.state.active_class_id, cx);
        cx.notify();
    }

    pub fn jump_to_current_month(&mut self, cx: &mut Context<Self>) {
        if self.state.active_month == self.state.current_month {
            return;
        }
        self.flush_dirty_report_if_safe(cx);
        self.state.jump_to_current_month();
        self.pending_editor_sync = true;
        self.pending_progress_snapshot = true;
        self.reload_workspace(self.state.active_class_id, cx);
        cx.notify();
    }

    pub fn switch_class(&mut self, class_id: ClassId, cx: &mut Context<Self>) {
        self.flush_dirty_report_if_safe(cx);
        self.state.select_class(class_id);
        self.pending_search_clear = true;
        self.pending_editor_sync = true;
        self.pending_progress_snapshot = true;
        self.reload_workspace(Some(class_id), cx);
        cx.notify();
    }

    pub fn on_search_query_changed(&mut self, cx: &mut Context<Self>) {
        let query = self.search_input.read(cx).value().to_string();
        self.state.search.set_query(query);
        if self.state.search.is_active() {
            self.state.set_mode(AppMode::DailyLog);
            self.state
                .set_daily_log_section(DailyLogSection::AllObservations);
            self.refresh_search(cx);
        }
        cx.notify();
    }

    pub fn refresh_search(&self, cx: &mut Context<Self>) {
        let Some(class_id) = self.state.active_class_id else {
            return;
        };
        let query = self.state.search.query.clone();
        if query.trim().is_empty() {
            return;
        }
        let query_for_db = query.clone();
        let reply_rx = self
            .db
            .execute(move |store| store.search_observations(class_id, &query_for_db));

        cx.spawn(async move |weak, cx| {
            if let Ok(result) = reply_rx.recv_async().await {
                let _ = weak.update(cx, |this, cx| {
                    match result {
                        Ok(observations) => this.state.search.apply_results(&query, observations),
                        Err(err) => this.state.set_error(err.to_string()),
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn clear_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.search.clear();
        self.search_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        cx.notify();
    }

    fn on_open_quick_capture(
        &mut self,
        _: &OpenQuickCapture,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.state.active_class().is_some() {
            self.open_quick_capture_modal(window, cx);
        }
    }

    fn on_focus_search(&mut self, _: &FocusSearch, window: &mut Window, cx: &mut Context<Self>) {
        self.search_input
            .update(cx, |input, cx| input.focus(window, cx));
        cx.notify();
    }

    fn on_close_overlay(&mut self, _: &CloseOverlay, window: &mut Window, cx: &mut Context<Self>) {
        if self.state.class_menu_open {
            self.state.close_class_menu();
            cx.notify();
        } else if self.state.quick_capture.open {
            self.state.close_quick_capture();
            cx.notify();
        } else if self.state.settings_open {
            if self.state.confirming_delete_tag_id.is_some() {
                self.state.cancel_delete_tag();
            } else {
                self.state.close_settings();
            }
            cx.notify();
        } else if self.state.editing_observation.is_some() {
            self.state.cancel_edit_observation();
            cx.notify();
        } else if self.state.confirming_delete_observation_id.is_some() {
            self.state.cancel_delete_observation();
            cx.notify();
        } else if self.state.confirming_dismiss_inbox_id.is_some() {
            self.state.cancel_dismiss_inbox_item();
            cx.notify();
        } else if self.state.triaging_inbox.is_some() {
            self.state.cancel_triage_inbox_item();
            cx.notify();
        } else if self
            .state
            .report_studio
            .editing_progression_summary
            .is_some()
        {
            self.state.report_studio.cancel_edit_progression_summary();
            cx.notify();
        } else if self.state.search.is_active() {
            self.clear_search(window, cx);
        }
    }

    pub(crate) fn apply_workspace_snapshot(
        &mut self,
        snapshot: WorkspaceSnapshot,
        cx: &mut Context<Self>,
    ) {
        self.pending_progress_snapshot = false;
        if self.state.apply_snapshot(snapshot) {
            self.pending_editor_sync = true;
        }
        if self.state.search.is_active() {
            self.refresh_search(cx);
        }
        if self.state.report_studio.selected_student_id.is_some() {
            self.load_selected_report_student_data(cx);
        }
    }

    pub(crate) fn apply_snapshot_reply(
        &self,
        reply_rx: flume::Receiver<Result<WorkspaceSnapshot, CoreError>>,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |weak, cx| {
            if let Ok(result) = reply_rx.recv_async().await {
                let _ = weak.update(cx, |this, cx| {
                    match result {
                        Ok(snapshot) => this.apply_workspace_snapshot(snapshot, cx),
                        Err(err) => {
                            this.pending_progress_snapshot = false;
                            this.state.set_error(err.to_string());
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub(crate) fn apply_report_studio_reply(
        &self,
        reply_rx: flume::Receiver<Result<(WorkspaceSnapshot, ReportStudioStudentData), CoreError>>,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |weak, cx| {
            if let Ok(result) = reply_rx.recv_async().await {
                let _ = weak.update(cx, |this, cx| {
                    this.pending_progress_snapshot = false;
                    match result {
                        Ok((snapshot, student_data)) => {
                            if this.state.apply_snapshot(snapshot) {
                                this.pending_editor_sync = true;
                            }
                            if this.state.apply_report_studio_student_data(student_data) {
                                this.pending_editor_sync = true;
                            }
                        }
                        Err(err) => this.state.set_error(err.to_string()),
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }
}

impl Render for AppShell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = Instant::now();
        self.motion_frame_now = now;
        if cx.reduce_motion() {
            self.motion.reduced_motion = true;
        }
        self.motion
            .sync_settings_open(self.state.settings_open, now);
        self.motion.sync_class_menu(self.state.class_menu_open, now);
        self.motion
            .sync_compare_prev_month(self.state.report_studio.compare_prev_month, now);
        let visible_duplicate_clusters: Vec<_> = self
            .state
            .report_studio
            .collation_groups
            .iter()
            .filter(|group| group.group_type == CollationGroupType::DuplicateCluster)
            .map(|group| group.id)
            .collect();
        self.motion.sync_duplicate_clusters(
            self.state.report_studio.selected_student_id,
            self.state.active_month,
            &self.state.report_studio.expanded_duplicate_clusters,
            &visible_duplicate_clusters,
            now,
        );
        let (done_count, total_count) = self.state.report_studio_progress();
        self.motion.sync_report_progress(
            self.state.active_class_id,
            self.state.active_month,
            done_count,
            total_count,
            self.state.initial_loaded && !self.pending_progress_snapshot,
            now,
        );
        if self.motion.is_any_active(now) {
            window.request_animation_frame();
        }

        if self.pending_editor_sync {
            self.pending_editor_sync = false;
            let text = self.state.report_studio.draft_text.clone();
            self.sync_report_editor_value(text, window, cx);
        }
        if self.pending_search_clear {
            self.pending_search_clear = false;
            self.search_input
                .update(cx, |input, cx| input.set_value("", window, cx));
        }
        if self.pending_clear_quick_capture {
            self.pending_clear_quick_capture = false;
            self.quick_capture_text_input
                .update(cx, |i, cx| i.set_value("", window, cx));
            self.quick_capture_context_input
                .update(cx, |i, cx| i.set_value("", window, cx));
        }
        if self.pending_clear_class_form {
            self.pending_clear_class_form = false;
            self.class_name_input
                .update(cx, |input, cx| input.set_value("", window, cx));
            self.class_year_input
                .update(cx, |input, cx| input.set_value("", window, cx));
        }
        if self.pending_reset_student_form {
            self.pending_reset_student_form = false;
            self.reset_student_form(window, cx);
        }
        if self.pending_reset_tag_form {
            self.pending_reset_tag_form = false;
            self.reset_tag_form(window, cx);
        }

        let class_menu_visible = self
            .motion
            .class_menu_visible(self.state.class_menu_open, now);
        let class_menu_progress = self.motion.class_menu_progress(now);
        let settings_visible = self.motion.settings_visible(self.state.settings_open, now);
        let settings_drawer_progress = self.motion.settings_drawer_progress(now);
        let settings_scrim_progress = self.motion.settings_scrim_progress(now);
        let reduced_motion = self.motion.reduced_motion;

        v_flex()
            .key_context("FieldNotes")
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(Self::on_open_quick_capture))
            .on_action(cx.listener(Self::on_focus_search))
            .on_action(cx.listener(Self::on_close_overlay))
            .relative()
            .size_full()
            .bg(Palette::canvas())
            .text_color(Palette::text_primary())
            .child(render_top_bar(self, cx))
            .child(render_workspace(self, cx))
            .when(class_menu_visible, |this| {
                this.child(render_class_switcher_menu(
                    self,
                    class_menu_progress,
                    reduced_motion,
                    cx,
                ))
            })
            .when(settings_visible, |this| {
                this.child(render_settings_sheet(
                    self,
                    settings_drawer_progress,
                    settings_scrim_progress,
                    reduced_motion,
                    cx,
                ))
            })
            .when(self.state.quick_capture.open, |this| {
                this.child(render_quick_capture_modal(self, cx))
            })
    }
}

fn detect_system_reduce_motion() -> bool {
    #[cfg(target_os = "macos")]
    {
        let Ok(output) = std::process::Command::new("defaults")
            .args(["read", "com.apple.universalaccess", "reduceMotion"])
            .output()
        else {
            return false;
        };
        if !output.status.success() {
            return false;
        }
        parse_macos_reduce_motion_output(&String::from_utf8_lossy(&output.stdout))
    }
    #[cfg(not(target_os = "macos"))]
    {
        false
    }
}
