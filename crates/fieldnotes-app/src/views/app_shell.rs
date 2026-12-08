use fieldnotes_core::{
    ClassId, CreateClass, CreateStudent, DomainTag, DomainTagId, Student, StudentId, UpdateStudent,
    YearMonth,
};
use gpui_kit::component::input::InputState;
use gpui_kit::component::v_flex;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::db_actor::{DbActor, load_workspace_snapshot};
use crate::state::{AppState, SettingsTab};
use crate::theme::Palette;
use crate::views::settings_sheet::render_settings_sheet;
use crate::views::top_bar::render_top_bar;
use crate::views::workspace::render_workspace;

pub struct AppShell {
    pub state: AppState,
    db: DbActor,
    pub class_name_input: Entity<InputState>,
    pub class_year_input: Entity<InputState>,
    pub student_full_name_input: Entity<InputState>,
    pub student_short_name_input: Entity<InputState>,
    pub student_nickname_input: Entity<InputState>,
    pub student_pronouns_input: Entity<InputState>,
    pub student_avatar_color: String,
    pub tag_name_input: Entity<InputState>,
    pub tag_color_token: String,
}

impl AppShell {
    pub fn new(
        db: DbActor,
        initial_month: YearMonth,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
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

        let shell = Self {
            state: AppState::new(initial_month),
            db,
            class_name_input,
            class_year_input,
            student_full_name_input,
            student_short_name_input,
            student_nickname_input,
            student_pronouns_input,
            student_avatar_color: "sage".to_owned(),
            tag_name_input,
            tag_color_token: "sage".to_owned(),
        };
        shell.reload_workspace(None, cx);
        shell
    }

    pub fn reload_workspace(&self, preferred_class_id: Option<ClassId>, cx: &mut Context<Self>) {
        let target_class = preferred_class_id.or(self.state.active_class_id);
        let reply_rx = self
            .db
            .execute(move |store| load_workspace_snapshot(store, target_class));
        cx.spawn(async move |weak, cx| {
            if let Ok(result) = reply_rx.recv_async().await {
                let _ = weak.update(cx, |this, cx| {
                    match result {
                        Ok(snapshot) => this.state.apply_snapshot(snapshot),
                        Err(err) => this.state.set_error(err.to_string()),
                    }
                    cx.notify();
                });
            }
        })
        .detach();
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
        let reply_rx = self.db.execute(move |store| {
            let created = store.create_class(&CreateClass {
                name,
                academic_year,
            })?;
            load_workspace_snapshot(store, Some(created.id))
        });

        self.class_name_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.class_year_input
            .update(cx, |input, cx| input.set_value("", window, cx));

        self.apply_snapshot_reply(reply_rx, cx);
    }

    pub fn toggle_archive_class(&mut self, id: ClassId, archived: bool, cx: &mut Context<Self>) {
        let preferred = self.state.active_class_id;
        let reply_rx = self.db.execute(move |store| {
            store.set_class_archived(id, archived)?;
            load_workspace_snapshot(store, preferred)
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
            load_workspace_snapshot(store, Some(class_id))
        });

        self.reset_student_form(window, cx);
        self.apply_snapshot_reply(reply_rx, cx);
    }

    pub fn toggle_student_active(&mut self, id: StudentId, active: bool, cx: &mut Context<Self>) {
        let preferred = self.state.active_class_id;
        let reply_rx = self.db.execute(move |store| {
            store.set_student_active(id, active)?;
            load_workspace_snapshot(store, preferred)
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

        let reply_rx = self.db.execute(move |store| {
            if let Some(id) = editing_id {
                store.update_domain_tag(id, &name, &color)?;
            } else {
                store.create_domain_tag(&name, &color)?;
            }
            load_workspace_snapshot(store, preferred)
        });

        self.reset_tag_form(window, cx);
        self.apply_snapshot_reply(reply_rx, cx);
    }

    pub fn delete_tag(&mut self, id: DomainTagId, cx: &mut Context<Self>) {
        let preferred = self.state.active_class_id;
        let reply_rx = self.db.execute(move |store| {
            store.delete_domain_tag(id)?;
            load_workspace_snapshot(store, preferred)
        });
        self.apply_snapshot_reply(reply_rx, cx);
    }

    pub fn update_coverage_target(&mut self, target: u32, cx: &mut Context<Self>) {
        let preferred = self.state.active_class_id;
        let reply_rx = self.db.execute(move |store| {
            store.set_coverage_radar_target(target)?;
            load_workspace_snapshot(store, preferred)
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
                        Ok(snapshot) => this.state.apply_snapshot(snapshot),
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
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .relative()
            .size_full()
            .bg(Palette::canvas())
            .text_color(Palette::text_primary())
            .child(render_top_bar(self, cx))
            .child(render_workspace(self, cx))
            .when(self.state.settings_open, |this| {
                this.child(render_settings_sheet(self, cx))
            })
    }
}
