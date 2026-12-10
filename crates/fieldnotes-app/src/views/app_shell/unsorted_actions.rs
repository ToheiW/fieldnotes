use fieldnotes_core::{CreateInboxItem, InboxItem, InboxItemId, InboxItemSource};
use gpui_kit::*;
use time::OffsetDateTime;

use crate::db_actor::load_workspace_snapshot;
use crate::views::app_shell::AppShell;

impl AppShell {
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
        let active_students = self.state.active_students_owned();
        let (inbox_item_id, payloads) = {
            let Some(triage) = self.state.triaging_inbox.as_mut() else {
                return;
            };
            match triage.build_observations(class_id, &active_students, now_local) {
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

        cx.spawn(async move |weak, cx| {
            if let Ok(result) = reply_rx.recv_async().await {
                let _ = weak.update(cx, |this, cx| {
                    match result {
                        Ok(snapshot) => {
                            this.state.cancel_triage_inbox_item();
                            this.apply_workspace_snapshot(snapshot, cx);
                        }
                        Err(err) => {
                            let message = err.to_string();
                            if let Some(triage) = this.state.triaging_inbox.as_mut() {
                                triage.set_error(message);
                            } else {
                                this.state.set_error(message);
                            }
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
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
        cx.spawn(async move |weak, cx| {
            if let Ok(result) = reply_rx.recv_async().await {
                let _ = weak.update(cx, |this, cx| {
                    match result {
                        Ok(snapshot) => {
                            if this.state.confirming_dismiss_inbox_id == Some(id) {
                                this.state.cancel_dismiss_inbox_item();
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

    fn sync_active_triage_inputs_to_state(&mut self, cx: &Context<Self>) {
        let raw_text = self.triage_text_input.read(cx).value().to_string();
        let context_text = self.triage_context_input.read(cx).value().to_string();
        let custom_date = self.triage_custom_date_input.read(cx).value().to_string();
        if let Some(triage) = self.state.triaging_inbox.as_mut()
            && let Some(draft) = triage.active_draft_mut()
        {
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
            .and_then(|t| t.active_draft().cloned())
        else {
            return;
        };
        self.triage_text_input.update(cx, |i, cx| {
            i.set_value(draft.raw_text, window, cx);
            i.focus(window, cx);
        });
        self.triage_context_input
            .update(cx, |i, cx| i.set_value(draft.context_text, window, cx));
        self.triage_custom_date_input
            .update(cx, |i, cx| i.set_value(draft.custom_date, window, cx));
    }
}
