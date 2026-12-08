use fieldnotes_core::{
    ClassId, CreateClass, CreateInboxItem, CreateStudent, DomainTag, DomainTagId, InboxItem,
    InboxItemId, InboxItemSource, Observation, ObservationId, Student, StudentId,
    UpdateObservation, UpdateStudent, YearMonth, apply_student_completion, apply_tag_completion,
};
use gpui_kit::component::input::{InputEvent, InputState, TextareaState};
use gpui_kit::component::v_flex;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use time::{OffsetDateTime, UtcOffset};

use crate::db_actor::{DbActor, load_workspace_snapshot};
use crate::state::{AppMode, AppState, DailyLogSection, QuickCaptureSubmission, SettingsTab};
use crate::theme::Palette;
use crate::views::quick_capture::render_quick_capture_modal;
use crate::views::settings_sheet::render_settings_sheet;
use crate::views::top_bar::render_top_bar;
use crate::views::workspace::render_workspace;
use crate::watcher::{DEFAULT_WATCH_DEBOUNCE, DbWatcher};

actions!(fieldnotes, [OpenQuickCapture, FocusSearch, CloseOverlay]);

pub struct AppShell {
    pub state: AppState,
    pub local_offset: UtcOffset,
    pub(crate) db: DbActor,
    focus_handle: FocusHandle,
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
    pub(crate) report_autosave_generation: u64,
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
        let search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Search class... (⌘F)"));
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

        cx.subscribe(
            &quick_capture_text_input,
            |_this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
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

        let db_watcher = db.db_path().and_then(|path| {
            match DbWatcher::start(path, db.clone(), DEFAULT_WATCH_DEBOUNCE) {
                Ok(watcher) => Some(watcher),
                Err(err) => {
                    eprintln!("failed to start FieldNotes database watcher: {err}");
                    None
                }
            }
        });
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
            report_autosave_generation: 0,
            _db_watcher: db_watcher,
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

    /// Unified live-reload and manual `MCP Synced` refresh path. Reloads Daily Log,
    /// Unsorted count, Coverage Radar, Report Studio progress checklist, collated
    /// Progressions/Duplicate Clusters, active search, and clean/unopened Report drafts
    /// without clobbering unsaved local edits in the open Report editor.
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
                            if this.state.apply_snapshot(snapshot) {
                                this.pending_editor_sync = true;
                            }
                            if this.state.search.is_active() {
                                this.refresh_search(cx);
                            }
                            if this.state.report_studio.selected_student_id.is_some() {
                                this.load_selected_report_student_data(cx);
                            }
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

    pub fn prev_month(&mut self, cx: &mut Context<Self>) {
        self.state.prev_month();
        self.pending_editor_sync = true;
        self.reload_workspace(self.state.active_class_id, cx);
        cx.notify();
    }

    pub fn next_month(&mut self, cx: &mut Context<Self>) {
        self.state.next_month();
        self.pending_editor_sync = true;
        self.reload_workspace(self.state.active_class_id, cx);
        cx.notify();
    }

    pub fn open_quick_capture_modal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.open_quick_capture();
        self.quick_capture_text_input
            .update(cx, |i, cx| i.set_value("", window, cx));
        self.quick_capture_context_input
            .update(cx, |i, cx| i.set_value("", window, cx));
        let today_iso = OffsetDateTime::now_utc()
            .to_offset(self.local_offset)
            .date()
            .to_string();
        self.quick_capture_custom_date_input
            .update(cx, |i, cx| i.set_value(today_iso, window, cx));
        cx.notify();
    }

    pub fn apply_quick_capture_student_autocomplete(
        &mut self,
        student: &Student,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let current = self.quick_capture_text_input.read(cx).value().to_string();
        let next = apply_student_completion(&current, student);
        self.quick_capture_text_input
            .update(cx, |i, cx| i.set_value(next, window, cx));
        cx.notify();
    }

    pub fn apply_quick_capture_tag_autocomplete(
        &mut self,
        tag_name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let current = self.quick_capture_text_input.read(cx).value().to_string();
        let next = apply_tag_completion(&current, tag_name);
        self.quick_capture_text_input
            .update(cx, |i, cx| i.set_value(next, window, cx));
        cx.notify();
    }

    pub fn submit_quick_capture(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(class_id) = self.state.active_class_id else {
            self.state
                .quick_capture
                .set_error("Create or select an active Class first");
            cx.notify();
            return;
        };
        let raw_input = self.quick_capture_text_input.read(cx).value().to_string();
        let context_input = self
            .quick_capture_context_input
            .read(cx)
            .value()
            .to_string();
        let custom_date_input = self
            .quick_capture_custom_date_input
            .read(cx)
            .value()
            .to_string();
        let now_local = OffsetDateTime::now_utc().to_offset(self.local_offset);

        let submission = match self.state.quick_capture.build_submission(
            class_id,
            &raw_input,
            &context_input,
            &custom_date_input,
            &self.state.students,
            now_local,
        ) {
            Ok(s) => s,
            Err(err) => {
                self.state.quick_capture.set_error(err.to_string());
                cx.notify();
                return;
            }
        };

        let month = self.state.active_month;
        let reply_rx = self.db.execute(move |store| {
            match submission {
                QuickCaptureSubmission::Observation(obs) => {
                    store.create_observation(&obs)?;
                }
                QuickCaptureSubmission::InboxItem(item) => {
                    store.create_inbox_item(&item)?;
                }
            }
            load_workspace_snapshot(store, Some(class_id), month)
        });

        self.state.close_quick_capture();
        self.quick_capture_text_input
            .update(cx, |i, cx| i.set_value("", window, cx));
        self.quick_capture_context_input
            .update(cx, |i, cx| i.set_value("", window, cx));
        self.apply_snapshot_reply(reply_rx, cx);
    }

    pub fn toggle_observation_starred(
        &mut self,
        id: ObservationId,
        starred: bool,
        cx: &mut Context<Self>,
    ) {
        let preferred = self.state.active_class_id;
        let month = self.state.active_month;
        let reply_rx = self.db.execute(move |store| {
            store.set_observation_starred(id, starred)?;
            load_workspace_snapshot(store, preferred, month)
        });
        self.apply_snapshot_reply(reply_rx, cx);
    }

    pub fn begin_edit_observation(
        &mut self,
        obs: &Observation,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.begin_edit_observation(obs);
        self.edit_obs_text_input
            .update(cx, |i, cx| i.set_value(obs.raw_text.clone(), window, cx));
        self.edit_obs_context_input.update(cx, |i, cx| {
            i.set_value(obs.context_text.clone().unwrap_or_default(), window, cx)
        });
        cx.notify();
    }

    pub fn submit_edit_observation(&mut self, cx: &mut Context<Self>) {
        let Some(edit_state) = self.state.editing_observation.clone() else {
            return;
        };
        let raw_text = self.edit_obs_text_input.read(cx).value().to_string();
        let raw_ctx = self.edit_obs_context_input.read(cx).value().to_string();
        let context_text = if raw_ctx.trim().is_empty() {
            None
        } else {
            Some(raw_ctx)
        };
        let preferred = self.state.active_class_id;
        let month = self.state.active_month;
        let obs_id = edit_state.observation_id;
        let update = UpdateObservation {
            raw_text,
            student_ids: edit_state.student_ids,
            is_quote: edit_state.is_quote,
            is_milestone: edit_state.is_milestone,
            starred: edit_state.starred,
            context_text,
            observed_at: Some(edit_state.observed_at),
            tags: edit_state.tags,
        };

        let reply_rx = self.db.execute(move |store| {
            store.update_observation(obs_id, &update)?;
            load_workspace_snapshot(store, preferred, month)
        });
        self.state.cancel_edit_observation();
        self.apply_snapshot_reply(reply_rx, cx);
    }

    pub fn delete_observation(&mut self, id: ObservationId, cx: &mut Context<Self>) {
        let preferred = self.state.active_class_id;
        let month = self.state.active_month;
        let reply_rx = self.db.execute(move |store| {
            store.delete_observation(id)?;
            load_workspace_snapshot(store, preferred, month)
        });
        if self
            .state
            .editing_observation
            .as_ref()
            .is_some_and(|e| e.observation_id == id)
        {
            self.state.cancel_edit_observation();
        }
        self.apply_snapshot_reply(reply_rx, cx);
    }

    pub fn submit_unsorted_paste(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(class_id) = self.state.active_class_id else {
            self.state
                .set_error("Create or select an active Class first");
            cx.notify();
            return;
        };
        let raw_text = self.unsorted_paste_input.read(cx).value().to_string();
        if raw_text.trim().is_empty() {
            return;
        }
        let month = self.state.active_month;
        let reply_rx = self.db.execute(move |store| {
            store.create_inbox_item(&CreateInboxItem {
                class_id,
                raw_text,
                source: InboxItemSource::ManualPaste,
                captured_at: None,
            })?;
            load_workspace_snapshot(store, Some(class_id), month)
        });
        self.unsorted_paste_input
            .update(cx, |i, cx| i.set_value("", window, cx));
        self.apply_snapshot_reply(reply_rx, cx);
    }

    pub fn begin_triage_inbox_item(
        &mut self,
        item: &InboxItem,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let today_iso = OffsetDateTime::now_utc()
            .to_offset(self.local_offset)
            .date()
            .to_string();
        self.state.begin_triage_inbox_item(item, &today_iso);
        self.load_active_triage_draft_into_inputs(window, cx);
        cx.notify();
    }

    pub fn select_triage_draft(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.sync_active_triage_inputs_to_state(cx);
        if let Some(triage) = self.state.triaging_inbox.as_mut() {
            triage.select_draft(index);
        }
        self.load_active_triage_draft_into_inputs(window, cx);
        cx.notify();
    }

    pub fn add_triage_split(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.sync_active_triage_inputs_to_state(cx);
        let today_iso = OffsetDateTime::now_utc()
            .to_offset(self.local_offset)
            .date()
            .to_string();
        if let Some(triage) = self.state.triaging_inbox.as_mut() {
            triage.add_split(&today_iso);
        }
        self.load_active_triage_draft_into_inputs(window, cx);
        cx.notify();
    }

    pub fn remove_triage_split(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.sync_active_triage_inputs_to_state(cx);
        if let Some(triage) = self.state.triaging_inbox.as_mut() {
            triage.remove_split(index);
        }
        self.load_active_triage_draft_into_inputs(window, cx);
        cx.notify();
    }

    pub fn submit_triage_inbox_item(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        let Some(class_id) = self.state.active_class_id else {
            return;
        };
        self.sync_active_triage_inputs_to_state(cx);
        let now_local = OffsetDateTime::now_utc().to_offset(self.local_offset);
        let (inbox_item_id, payloads) = {
            let Some(triage) = self.state.triaging_inbox.as_mut() else {
                return;
            };
            match triage.build_observations(class_id, &self.state.students, now_local) {
                Ok(obs) => (triage.inbox_item_id, obs),
                Err(err) => {
                    triage.set_error(err.to_string());
                    cx.notify();
                    return;
                }
            }
        };

        let month = self.state.active_month;
        let reply_rx = self.db.execute(move |store| {
            store.triage_inbox_item(inbox_item_id, &payloads)?;
            load_workspace_snapshot(store, Some(class_id), month)
        });
        self.state.cancel_triage_inbox_item();
        self.apply_snapshot_reply(reply_rx, cx);
    }

    pub fn dismiss_inbox_item(&mut self, id: InboxItemId, cx: &mut Context<Self>) {
        let preferred = self.state.active_class_id;
        let month = self.state.active_month;
        let reply_rx = self.db.execute(move |store| {
            store.resolve_inbox_item(id)?;
            load_workspace_snapshot(store, preferred, month)
        });
        if self
            .state
            .triaging_inbox
            .as_ref()
            .is_some_and(|t| t.inbox_item_id == id)
        {
            self.state.cancel_triage_inbox_item();
        }
        self.apply_snapshot_reply(reply_rx, cx);
    }

    fn sync_active_triage_inputs_to_state(&mut self, cx: &Context<Self>) {
        let raw_text = self.triage_text_input.read(cx).value().to_string();
        let context_text = self.triage_context_input.read(cx).value().to_string();
        let custom_date = self.triage_custom_date_input.read(cx).value().to_string();
        if let Some(triage) = self.state.triaging_inbox.as_mut() {
            let draft = triage.active_draft_mut();
            draft.raw_text = raw_text;
            draft.context_text = context_text;
            draft.custom_date = custom_date;
        }
    }

    fn load_active_triage_draft_into_inputs(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(draft) = self
            .state
            .triaging_inbox
            .as_ref()
            .map(|t| t.active_draft().clone())
        else {
            return;
        };
        self.triage_text_input
            .update(cx, |i, cx| i.set_value(draft.raw_text, window, cx));
        self.triage_context_input
            .update(cx, |i, cx| i.set_value(draft.context_text, window, cx));
        self.triage_custom_date_input
            .update(cx, |i, cx| i.set_value(draft.custom_date, window, cx));
    }

    fn on_open_quick_capture(
        &mut self,
        _: &OpenQuickCapture,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_quick_capture_modal(window, cx);
    }

    fn on_focus_search(&mut self, _: &FocusSearch, window: &mut Window, cx: &mut Context<Self>) {
        self.search_input
            .update(cx, |input, cx| input.focus(window, cx));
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

    fn on_close_overlay(&mut self, _: &CloseOverlay, window: &mut Window, cx: &mut Context<Self>) {
        if self.state.quick_capture.open {
            self.state.close_quick_capture();
            cx.notify();
        } else if self.state.settings_open {
            self.state.close_settings();
            cx.notify();
        } else if self.state.editing_observation.is_some() {
            self.state.cancel_edit_observation();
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

    pub fn open_settings(
        &mut self,
        tab: SettingsTab,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.open_settings(tab);
        cx.notify();
    }

    pub fn cycle_active_class(&mut self, cx: &mut Context<Self>) {
        let active: Vec<ClassId> = self.state.active_classes().iter().map(|c| c.id).collect();
        if active.is_empty() {
            return;
        }
        let next_id = match self.state.active_class_id {
            Some(current) => {
                let idx = active.iter().position(|id| *id == current).unwrap_or(0);
                active[(idx + 1) % active.len()]
            }
            None => active[0],
        };
        self.switch_class(next_id, cx);
    }

    pub fn switch_class(&mut self, class_id: ClassId, cx: &mut Context<Self>) {
        self.state.select_class(class_id);
        self.reload_workspace(Some(class_id), cx);
        cx.notify();
    }

    pub fn submit_create_class(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.class_name_input.read(cx).value().to_string();
        let academic_year = self.class_year_input.read(cx).value().to_string();
        let month = self.state.active_month;
        let reply_rx = self.db.execute(move |store| {
            let created = store.create_class(&CreateClass {
                name,
                academic_year,
            })?;
            load_workspace_snapshot(store, Some(created.id), month)
        });

        self.class_name_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.class_year_input
            .update(cx, |input, cx| input.set_value("", window, cx));

        self.apply_snapshot_reply(reply_rx, cx);
    }

    pub fn toggle_archive_class(&mut self, id: ClassId, archived: bool, cx: &mut Context<Self>) {
        let preferred = self.state.active_class_id;
        let month = self.state.active_month;
        let reply_rx = self.db.execute(move |store| {
            store.set_class_archived(id, archived)?;
            load_workspace_snapshot(store, preferred, month)
        });
        self.apply_snapshot_reply(reply_rx, cx);
    }

    pub fn begin_edit_student(
        &mut self,
        student: &Student,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.editing_student_id = Some(student.id);
        self.student_avatar_color = student.avatar_color.clone();
        self.student_full_name_input.update(cx, |i, cx| {
            i.set_value(student.full_name.clone(), window, cx)
        });
        self.student_short_name_input.update(cx, |i, cx| {
            i.set_value(student.short_name.clone(), window, cx)
        });
        self.student_nickname_input.update(cx, |i, cx| {
            i.set_value(student.nickname.clone().unwrap_or_default(), window, cx)
        });
        self.student_pronouns_input.update(cx, |i, cx| {
            i.set_value(student.pronouns.clone(), window, cx)
        });
        cx.notify();
    }

    pub fn reset_student_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.editing_student_id = None;
        self.student_avatar_color = "sage".to_owned();
        self.student_full_name_input
            .update(cx, |i, cx| i.set_value("", window, cx));
        self.student_short_name_input
            .update(cx, |i, cx| i.set_value("", window, cx));
        self.student_nickname_input
            .update(cx, |i, cx| i.set_value("", window, cx));
        self.student_pronouns_input
            .update(cx, |i, cx| i.set_value("", window, cx));
        cx.notify();
    }

    pub fn submit_student_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(class_id) = self.state.active_class_id else {
            self.state.set_error("Select an active class first");
            cx.notify();
            return;
        };

        let full_name = self.student_full_name_input.read(cx).value().to_string();
        let short_name = self.student_short_name_input.read(cx).value().to_string();
        let raw_nick = self.student_nickname_input.read(cx).value().to_string();
        let nickname = if raw_nick.trim().is_empty() {
            None
        } else {
            Some(raw_nick)
        };
        let pronouns = self.student_pronouns_input.read(cx).value().to_string();
        let avatar_color = self.student_avatar_color.clone();
        let editing_id = self.state.editing_student_id;

        let month = self.state.active_month;
        let reply_rx = self.db.execute(move |store| {
            if let Some(id) = editing_id {
                store.update_student(
                    id,
                    &UpdateStudent {
                        full_name,
                        short_name,
                        nickname,
                        pronouns,
                        avatar_color,
                    },
                )?;
            } else {
                store.create_student(&CreateStudent {
                    class_id,
                    full_name,
                    short_name,
                    nickname,
                    pronouns,
                    avatar_color,
                })?;
            }
            load_workspace_snapshot(store, Some(class_id), month)
        });

        self.reset_student_form(window, cx);
        self.apply_snapshot_reply(reply_rx, cx);
    }

    pub fn toggle_student_active(&mut self, id: StudentId, active: bool, cx: &mut Context<Self>) {
        let preferred = self.state.active_class_id;
        let month = self.state.active_month;
        let reply_rx = self.db.execute(move |store| {
            store.set_student_active(id, active)?;
            load_workspace_snapshot(store, preferred, month)
        });
        self.apply_snapshot_reply(reply_rx, cx);
    }

    pub fn begin_edit_tag(&mut self, tag: &DomainTag, window: &mut Window, cx: &mut Context<Self>) {
        self.state.editing_tag_id = Some(tag.id);
        self.tag_color_token = tag.color_token.clone();
        self.tag_name_input
            .update(cx, |i, cx| i.set_value(tag.name.clone(), window, cx));
        cx.notify();
    }

    pub fn reset_tag_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.editing_tag_id = None;
        self.tag_color_token = "sage".to_owned();
        self.tag_name_input
            .update(cx, |i, cx| i.set_value("", window, cx));
        cx.notify();
    }

    pub fn submit_tag_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.tag_name_input.read(cx).value().to_string();
        let color = self.tag_color_token.clone();
        let editing_id = self.state.editing_tag_id;
        let preferred = self.state.active_class_id;

        let month = self.state.active_month;
        let reply_rx = self.db.execute(move |store| {
            if let Some(id) = editing_id {
                store.update_domain_tag(id, &name, &color)?;
            } else {
                store.create_domain_tag(&name, &color)?;
            }
            load_workspace_snapshot(store, preferred, month)
        });

        self.reset_tag_form(window, cx);
        self.apply_snapshot_reply(reply_rx, cx);
    }

    pub fn delete_tag(&mut self, id: DomainTagId, cx: &mut Context<Self>) {
        let preferred = self.state.active_class_id;
        let month = self.state.active_month;
        let reply_rx = self.db.execute(move |store| {
            store.delete_domain_tag(id)?;
            load_workspace_snapshot(store, preferred, month)
        });
        self.apply_snapshot_reply(reply_rx, cx);
    }

    pub fn update_coverage_target(&mut self, target: u32, cx: &mut Context<Self>) {
        let preferred = self.state.active_class_id;
        let month = self.state.active_month;
        let reply_rx = self.db.execute(move |store| {
            store.set_coverage_radar_target(target)?;
            load_workspace_snapshot(store, preferred, month)
        });
        self.apply_snapshot_reply(reply_rx, cx);
    }

    fn apply_snapshot_reply(
        &self,
        reply_rx: flume::Receiver<
            Result<crate::state::WorkspaceSnapshot, fieldnotes_core::CoreError>,
        >,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |weak, cx| {
            if let Ok(result) = reply_rx.recv_async().await {
                let _ = weak.update(cx, |this, cx| {
                    match result {
                        Ok(snapshot) => {
                            if this.state.apply_snapshot(snapshot) {
                                this.pending_editor_sync = true;
                            }
                            if this.state.search.is_active() {
                                this.refresh_search(cx);
                            }
                            if this.state.report_studio.selected_student_id.is_some() {
                                this.load_selected_report_student_data(cx);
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
        if self.pending_editor_sync {
            self.pending_editor_sync = false;
            let text = self.state.report_studio.draft_text.clone();
            self.sync_report_editor_value(text, window, cx);
        }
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
            .when(self.state.settings_open, |this| {
                this.child(render_settings_sheet(self, cx))
            })
            .when(self.state.quick_capture.open, |this| {
                this.child(render_quick_capture_modal(self, cx))
            })
    }
}
