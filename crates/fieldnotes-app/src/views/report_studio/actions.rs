use std::time::Duration;

use fieldnotes_core::{CollationGroup, GroupId, ObservationId, ReportStatus, StudentId};
use gpui_kit::*;

use crate::db_actor::{
    DraftSaveOutcome, load_report_studio_student, load_workspace_snapshot,
    save_teacher_report_draft_checked,
};
use crate::views::app_shell::AppShell;

impl AppShell {
    pub fn on_report_studio_search_changed(&mut self, cx: &mut Context<Self>) {
        let query = self.report_studio_search_input.read(cx).value().to_string();
        self.state.report_studio.set_student_search(query);
        cx.notify();
    }

    pub fn on_report_editor_changed(&mut self, cx: &mut Context<Self>) {
        if self.syncing_report_editor {
            return;
        }
        let next_text = self.report_editor_input.read(cx).value().to_string();
        if next_text == self.state.report_studio.draft_text {
            return;
        }
        self.state.report_studio.on_draft_text_changed(next_text);
        self.schedule_report_autosave(cx);
        cx.notify();
    }

    pub fn select_report_studio_student(
        &mut self,
        student_id: StudentId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.state.report_studio.selected_student_id == Some(student_id) {
            return;
        }
        if self.state.report_studio.is_dirty() {
            self.flush_report_draft_now(cx);
        }
        self.state.select_report_student(student_id);
        let initial_text = self.state.report_studio.draft_text.clone();
        self.sync_report_editor_value(initial_text, window, cx);
        self.load_selected_report_student_data(cx);
        cx.notify();
    }

    pub fn load_selected_report_student_data(&self, cx: &mut Context<Self>) {
        let Some(class_id) = self.state.active_class_id else {
            return;
        };
        let Some(student_id) = self.state.report_studio.selected_student_id else {
            return;
        };
        let month = self.state.active_month;
        let reply_rx = self
            .db
            .execute(move |store| load_report_studio_student(store, class_id, student_id, month));

        cx.spawn(async move |weak, cx| {
            if let Ok(result) = reply_rx.recv_async().await {
                let _ = weak.update(cx, |this, cx| {
                    match result {
                        Ok(data) => {
                            if this.state.apply_report_studio_student_data(data) {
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

    pub fn sync_report_editor_value(
        &mut self,
        value: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.syncing_report_editor = true;
        self.report_editor_input
            .update(cx, |input, cx| input.set_value(value, window, cx));
        self.syncing_report_editor = false;
    }

    pub fn toggle_report_observation_used(
        &mut self,
        observation_id: ObservationId,
        used: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(class_id) = self.state.active_class_id else {
            return;
        };
        let Some(student_id) = self.state.report_studio.selected_student_id else {
            return;
        };
        let month = self.state.active_month;
        let reply_rx = self.db.execute(move |store| {
            let updated_report =
                store.toggle_observation_used(student_id, month, observation_id, used)?;
            let snapshot = load_workspace_snapshot(store, Some(class_id), month)?;
            let student_data = load_report_studio_student(store, class_id, student_id, month)?;
            Ok((updated_report, snapshot, student_data))
        });

        cx.spawn(async move |weak, cx| {
            if let Ok(result) = reply_rx.recv_async().await {
                let _ = weak.update(cx, |this, cx| {
                    match result {
                        Ok((updated_report, snapshot, student_data)) => {
                            this.state
                                .report_studio
                                .acknowledge_disk_metadata(&updated_report);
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

    pub fn set_selected_report_status(&mut self, status: ReportStatus, cx: &mut Context<Self>) {
        let Some(class_id) = self.state.active_class_id else {
            return;
        };
        let Some(student_id) = self.state.report_studio.selected_student_id else {
            return;
        };
        let month = self.state.active_month;
        let dirty_text = if self.state.report_studio.is_dirty() {
            Some(self.state.report_studio.draft_text.clone())
        } else {
            None
        };
        let reply_rx = self.db.execute(move |store| {
            if let Some(text) = dirty_text {
                store.save_teacher_report_draft(student_id, month, &text)?;
            }
            let updated_report = store.set_report_status(student_id, month, status)?;
            let snapshot = load_workspace_snapshot(store, Some(class_id), month)?;
            let student_data = load_report_studio_student(store, class_id, student_id, month)?;
            Ok((updated_report, snapshot, student_data))
        });

        cx.spawn(async move |weak, cx| {
            if let Ok(result) = reply_rx.recv_async().await {
                let _ = weak.update(cx, |this, cx| {
                    match result {
                        Ok((updated_report, snapshot, student_data)) => {
                            this.state.report_studio.mark_saved_report(&updated_report);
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

    pub fn copy_report_for_school_template(&mut self, cx: &mut Context<Self>) {
        let text = self.state.report_studio.draft_text.clone();
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.state.report_studio.mark_copied();
        cx.notify();
    }

    fn schedule_report_autosave(&mut self, cx: &mut Context<Self>) {
        self.report_autosave_generation = self.report_autosave_generation.wrapping_add(1);
        let target_gen = self.report_autosave_generation;
        cx.spawn(async move |weak, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(450))
                .await;
            let _ = weak.update(cx, |this, cx| {
                if this.report_autosave_generation == target_gen
                    && this.state.report_studio.is_dirty()
                    && this.state.report_studio.external_conflict.is_none()
                {
                    this.flush_report_draft_now(cx);
                }
            });
        })
        .detach();
    }

    pub fn flush_report_draft_now(&mut self, cx: &mut Context<Self>) {
        let Some(class_id) = self.state.active_class_id else {
            return;
        };
        let Some(student_id) = self.state.report_studio.selected_student_id else {
            return;
        };
        let month = self.state.active_month;
        let text_to_save = self.state.report_studio.draft_text.clone();
        let expected_disk_text = self.state.report_studio.last_saved_text.clone();
        self.state.report_studio.mark_saving();
        cx.notify();

        let reply_rx = self.db.execute(move |store| {
            let outcome = save_teacher_report_draft_checked(
                store,
                student_id,
                month,
                &text_to_save,
                &expected_disk_text,
            )?;
            let snapshot = load_workspace_snapshot(store, Some(class_id), month)?;
            Ok((outcome, snapshot))
        });

        cx.spawn(async move |weak, cx| {
            if let Ok(result) = reply_rx.recv_async().await {
                let _ = weak.update(cx, |this, cx| {
                    match result {
                        Ok((DraftSaveOutcome::Saved(saved_report), snapshot)) => {
                            if this.state.report_studio.selected_student_id == Some(student_id)
                                && this.state.active_month == month
                            {
                                this.state.report_studio.mark_saved_report(&saved_report);
                            }
                            if this.state.apply_snapshot(snapshot) {
                                this.pending_editor_sync = true;
                            }
                        }
                        Ok((DraftSaveOutcome::Conflict(disk_report), snapshot)) => {
                            if this.state.report_studio.selected_student_id == Some(student_id)
                                && this.state.active_month == month
                            {
                                this.state
                                    .report_studio
                                    .record_external_conflict(&disk_report);
                            }
                            if this.state.apply_snapshot(snapshot) {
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

    pub fn resolve_report_conflict_reload(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(adopted) = self.state.report_studio.resolve_conflict_reload() {
            self.sync_report_editor_value(adopted, window, cx);
            cx.notify();
        }
    }

    pub fn resolve_report_conflict_keep_mine(&mut self, cx: &mut Context<Self>) {
        self.state.report_studio.resolve_conflict_keep_mine();
        if self.state.report_studio.is_dirty() {
            self.schedule_report_autosave(cx);
        }
        cx.notify();
    }

    pub fn toggle_duplicate_cluster_expanded(&mut self, group_id: GroupId, cx: &mut Context<Self>) {
        self.state
            .report_studio
            .toggle_duplicate_cluster_expanded(group_id);
        cx.notify();
    }

    pub fn begin_edit_progression_summary(
        &mut self,
        group: &CollationGroup,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state
            .report_studio
            .begin_edit_progression_summary(group);
        let initial = group.summary_text.clone().unwrap_or_default();
        self.progression_summary_input.update(cx, |input, cx| {
            input.set_value(initial, window, cx);
            input.focus(window, cx);
        });
        cx.notify();
    }

    pub fn cancel_edit_progression_summary(&mut self, cx: &mut Context<Self>) {
        self.state.report_studio.cancel_edit_progression_summary();
        cx.notify();
    }

    pub fn submit_edit_progression_summary(&mut self, cx: &mut Context<Self>) {
        let Some(class_id) = self.state.active_class_id else {
            return;
        };
        let Some(student_id) = self.state.report_studio.selected_student_id else {
            return;
        };
        let Some(editing) = self.state.report_studio.editing_progression_summary.clone() else {
            return;
        };
        let summary_text = self.progression_summary_input.read(cx).value().to_string();
        let month = self.state.active_month;
        let group_id = editing.group_id;

        let reply_rx = self.db.execute(move |store| {
            store.update_progression_summary(group_id, Some(&summary_text))?;
            let snapshot = load_workspace_snapshot(store, Some(class_id), month)?;
            let student_data = load_report_studio_student(store, class_id, student_id, month)?;
            Ok((snapshot, student_data))
        });

        self.state.report_studio.cancel_edit_progression_summary();
        self.apply_report_studio_reply(reply_rx, cx);
    }

    pub fn remove_observation_from_collation_group(
        &mut self,
        group_id: GroupId,
        observation_id: ObservationId,
        cx: &mut Context<Self>,
    ) {
        let Some(class_id) = self.state.active_class_id else {
            return;
        };
        let Some(student_id) = self.state.report_studio.selected_student_id else {
            return;
        };
        let month = self.state.active_month;

        let reply_rx = self.db.execute(move |store| {
            store.remove_observation_from_group(group_id, observation_id)?;
            let snapshot = load_workspace_snapshot(store, Some(class_id), month)?;
            let student_data = load_report_studio_student(store, class_id, student_id, month)?;
            Ok((snapshot, student_data))
        });

        self.apply_report_studio_reply(reply_rx, cx);
    }
}
