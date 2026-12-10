use fieldnotes_core::{
    ClassId, CreateClass, CreateStudent, DomainTag, DomainTagId, Student, StudentId, UpdateStudent,
};
use gpui_kit::*;

use crate::db_actor::load_workspace_snapshot;
use crate::state::SettingsTab;
use crate::views::app_shell::AppShell;

impl AppShell {
    pub fn open_settings(
        &mut self,
        tab: SettingsTab,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.open_settings(tab);
        cx.notify();
    }

    pub fn submit_create_class(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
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

        cx.spawn(async move |weak, cx| {
            if let Ok(result) = reply_rx.recv_async().await {
                let _ = weak.update(cx, |this, cx| {
                    match result {
                        Ok(snapshot) => {
                            this.pending_clear_class_form = true;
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
        self.state.clear_error();
        self.student_avatar_color = student.avatar_color.clone();
        self.student_full_name_input.update(cx, |i, cx| {
            i.set_value(student.full_name.clone(), window, cx);
            i.focus(window, cx);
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

    pub fn submit_student_form(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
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

        cx.spawn(async move |weak, cx| {
            if let Ok(result) = reply_rx.recv_async().await {
                let _ = weak.update(cx, |this, cx| {
                    match result {
                        Ok(snapshot) => {
                            this.pending_reset_student_form = true;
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
        self.state.cancel_delete_tag();
        self.state.clear_error();
        self.tag_color_token = tag.color_token.clone();
        self.tag_name_input.update(cx, |i, cx| {
            i.set_value(tag.name.clone(), window, cx);
            i.focus(window, cx);
        });
        cx.notify();
    }

    pub fn reset_tag_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.editing_tag_id = None;
        self.tag_color_token = "sage".to_owned();
        self.tag_name_input
            .update(cx, |i, cx| i.set_value("", window, cx));
        cx.notify();
    }

    pub fn submit_tag_form(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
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

        cx.spawn(async move |weak, cx| {
            if let Ok(result) = reply_rx.recv_async().await {
                let _ = weak.update(cx, |this, cx| {
                    match result {
                        Ok(snapshot) => {
                            this.pending_reset_tag_form = true;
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

    pub fn delete_tag(&mut self, id: DomainTagId, cx: &mut Context<Self>) {
        let preferred = self.state.active_class_id;
        let month = self.state.active_month;
        let reply_rx = self.db.execute(move |store| {
            store.delete_domain_tag(id)?;
            load_workspace_snapshot(store, preferred, month)
        });
        cx.spawn(async move |weak, cx| {
            if let Ok(result) = reply_rx.recv_async().await {
                let _ = weak.update(cx, |this, cx| {
                    match result {
                        Ok(snapshot) => {
                            if this.state.confirming_delete_tag_id == Some(id) {
                                this.state.cancel_delete_tag();
                            }
                            if this.state.editing_tag_id == Some(id) {
                                this.pending_reset_tag_form = true;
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

    pub fn update_coverage_target(&mut self, target: u32, cx: &mut Context<Self>) {
        let preferred = self.state.active_class_id;
        let month = self.state.active_month;
        let reply_rx = self.db.execute(move |store| {
            store.set_coverage_radar_target(target)?;
            load_workspace_snapshot(store, preferred, month)
        });
        self.apply_snapshot_reply(reply_rx, cx);
    }
}
