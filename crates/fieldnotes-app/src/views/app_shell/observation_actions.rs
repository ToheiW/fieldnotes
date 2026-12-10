use fieldnotes_core::{Observation, ObservationId, UpdateObservation};
use gpui_kit::*;

use crate::db_actor::load_workspace_snapshot;
use crate::views::app_shell::AppShell;

impl AppShell {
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
        self.state.clear_error();
        self.state.begin_edit_observation(obs);
        self.edit_obs_text_input.update(cx, |i, cx| {
            i.set_value(obs.raw_text.clone(), window, cx);
            i.focus(window, cx);
        });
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
        if raw_text.trim().is_empty() {
            self.state.set_error("Observation text cannot be empty");
            cx.notify();
            return;
        }
        if edit_state.student_ids.is_empty() {
            self.state
                .set_error("Observation must link to at least one Student");
            cx.notify();
            return;
        }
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

        cx.spawn(async move |weak, cx| {
            if let Ok(result) = reply_rx.recv_async().await {
                let _ = weak.update(cx, |this, cx| {
                    match result {
                        Ok(snapshot) => {
                            this.state.cancel_edit_observation();
                            this.apply_workspace_snapshot(snapshot, cx);
                        }
                        Err(err) => this.state.set_error(err.to_string()),
                    }
                    cx.notify();
                });
            }
        })
        .detach();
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
        cx.spawn(async move |weak, cx| {
            if let Ok(result) = reply_rx.recv_async().await {
                let _ = weak.update(cx, |this, cx| {
                    match result {
                        Ok(snapshot) => {
                            if this.state.confirming_delete_observation_id == Some(id) {
                                this.state.cancel_delete_observation();
                            }
                            this.apply_workspace_snapshot(snapshot, cx);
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
