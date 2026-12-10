use fieldnotes_core::{Student, apply_student_completion, apply_tag_completion};
use gpui_kit::*;
use time::OffsetDateTime;

use crate::db_actor::load_workspace_snapshot;
use crate::state::{AutocompleteSuggestions, QuickCaptureSubmission, autocomplete_candidates};
use crate::views::app_shell::AppShell;

impl AppShell {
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
        self.quick_capture_text_input
            .update(cx, |i, cx| i.focus(window, cx));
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
        self.state.quick_capture.reset_autocomplete_index();
        self.state.quick_capture.clear_error();
        self.quick_capture_text_input.update(cx, |i, cx| {
            i.set_value(next, window, cx);
            i.focus(window, cx);
        });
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
        self.state.quick_capture.reset_autocomplete_index();
        self.state.quick_capture.clear_error();
        self.quick_capture_text_input.update(cx, |i, cx| {
            i.set_value(next, window, cx);
            i.focus(window, cx);
        });
        cx.notify();
    }

    /// Accepts the currently highlighted `@Student` or `#tag` autocomplete candidate,
    /// returning `true` if a candidate was applied.
    pub fn accept_quick_capture_autocomplete(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let raw_input = self.quick_capture_text_input.read(cx).value().to_string();
        let active_students = self.state.active_students_owned();
        let suggestions =
            autocomplete_candidates(&raw_input, &active_students, &self.state.domain_tags);
        let idx = self.state.quick_capture.autocomplete_index;

        match suggestions {
            AutocompleteSuggestions::None => false,
            AutocompleteSuggestions::Students(students) => {
                if let Some(student) = students.get(idx).or_else(|| students.first()) {
                    self.apply_quick_capture_student_autocomplete(student, window, cx);
                    true
                } else {
                    false
                }
            }
            AutocompleteSuggestions::Tags(tags) => {
                if let Some(tag) = tags.get(idx).or_else(|| tags.first()) {
                    self.apply_quick_capture_tag_autocomplete(&tag.name, window, cx);
                    true
                } else {
                    false
                }
            }
        }
    }

    pub(crate) fn on_quick_capture_enter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.state.quick_capture.open {
            return;
        }
        if !self.accept_quick_capture_autocomplete(window, cx) {
            self.submit_quick_capture(window, cx);
        }
    }

    pub fn handle_quick_capture_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.state.quick_capture.open {
            return;
        }
        let key = event.keystroke.key.as_str();
        if key == "enter" && event.keystroke.modifiers.platform {
            self.submit_quick_capture(window, cx);
            cx.stop_propagation();
            return;
        }

        let raw_input = self.quick_capture_text_input.read(cx).value().to_string();
        let active_students = self.state.active_students_owned();
        let suggestions =
            autocomplete_candidates(&raw_input, &active_students, &self.state.domain_tags);
        let count = suggestions.len();
        if count == 0 {
            return;
        }

        match key {
            "down" => {
                self.state.quick_capture.move_autocomplete_next(count);
                cx.stop_propagation();
                cx.notify();
            }
            "up" => {
                self.state.quick_capture.move_autocomplete_prev(count);
                cx.stop_propagation();
                cx.notify();
            }
            "tab" if self.accept_quick_capture_autocomplete(window, cx) => {
                cx.stop_propagation();
            }
            _ => {}
        }
    }

    pub fn submit_quick_capture(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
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
        let active_students = self.state.active_students_owned();

        let submission = match self.state.quick_capture.build_submission(
            class_id,
            &raw_input,
            &context_input,
            &custom_date_input,
            &active_students,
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

        cx.spawn(async move |weak, cx| {
            if let Ok(result) = reply_rx.recv_async().await {
                let _ = weak.update(cx, |this, cx| {
                    match result {
                        Ok(snapshot) => {
                            this.state.close_quick_capture();
                            this.pending_clear_quick_capture = true;
                            this.apply_workspace_snapshot(snapshot, cx);
                        }
                        Err(err) => this.state.quick_capture.set_error(err.to_string()),
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }
}
