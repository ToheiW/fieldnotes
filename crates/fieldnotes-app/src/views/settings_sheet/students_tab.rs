use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::Input;
use gpui_kit::component::{Disableable, Sizable, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::theme::{AVATAR_COLOR_TOKENS, FontSize, Palette, Radius, Spacing, semantic_pill_colors};
use crate::views::app_shell::AppShell;
use crate::views::components::color_token_picker;

use super::{field_label, section_label};

pub(super) fn render_students_tab(
    shell: &AppShell,
    cx: &mut Context<AppShell>,
) -> impl IntoElement {
    let Some(class) = shell.state.active_class().cloned() else {
        return div()
            .text_size(FontSize::SM)
            .text_color(Palette::text_muted())
            .child("Create or select an active Class first.")
            .into_any_element();
    };

    let editing_id = shell.state.editing_student_id;
    let selected_color = shell.student_avatar_color.clone();
    let students = shell.state.students.clone();
    let full_empty = shell
        .student_full_name_input
        .read(cx)
        .value()
        .trim()
        .is_empty();
    let short_empty = shell
        .student_short_name_input
        .read(cx)
        .value()
        .trim()
        .is_empty();

    v_flex()
        .gap(Spacing::LG)
        .child(
            v_flex()
                .gap(Spacing::SM)
                .p(Spacing::MD)
                .rounded(Radius::MD)
                .bg(Palette::canvas())
                .border_1()
                .border_color(Palette::border())
                .child(section_label(if editing_id.is_some() {
                    "Edit Student"
                } else {
                    "Add Student"
                }))
                .child(
                    h_flex()
                        .gap(Spacing::SM)
                        .child(
                            v_flex()
                                .flex_1()
                                .gap(Spacing::XS)
                                .child(field_label("Full Name"))
                                .child(Input::new(&shell.student_full_name_input)),
                        )
                        .child(
                            v_flex()
                                .w(px(160.0))
                                .gap(Spacing::XS)
                                .child(field_label("Short Name (@mention)"))
                                .child(Input::new(&shell.student_short_name_input)),
                        ),
                )
                .child(
                    h_flex()
                        .gap(Spacing::SM)
                        .child(
                            v_flex()
                                .flex_1()
                                .gap(Spacing::XS)
                                .child(field_label("Nickname (optional)"))
                                .child(Input::new(&shell.student_nickname_input)),
                        )
                        .child(
                            v_flex()
                                .w(px(160.0))
                                .gap(Spacing::XS)
                                .child(field_label("Pronouns"))
                                .child(Input::new(&shell.student_pronouns_input)),
                        ),
                )
                .child(
                    v_flex()
                        .gap(Spacing::XS)
                        .child(field_label("Avatar Color"))
                        .child(color_token_picker(
                            "student-color",
                            AVATAR_COLOR_TOKENS,
                            &selected_color,
                            |this, token| {
                                this.student_avatar_color = token.to_owned();
                            },
                            cx,
                        )),
                )
                .child(
                    h_flex()
                        .gap(Spacing::SM)
                        .child(
                            Button::new("save-student-btn")
                                .primary()
                                .small()
                                .label(if editing_id.is_some() {
                                    "Save Changes"
                                } else {
                                    "Add Student"
                                })
                                .disabled(full_empty || short_empty)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.submit_student_form(window, cx);
                                })),
                        )
                        .when(editing_id.is_some(), |this| {
                            this.child(
                                Button::new("cancel-edit-student-btn")
                                    .ghost()
                                    .small()
                                    .label("Cancel")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.reset_student_form(window, cx);
                                    })),
                            )
                        }),
                ),
        )
        .child(
            v_flex()
                .gap(Spacing::SM)
                .child(section_label(&format!("Roster · {}", class.name)))
                .when(students.is_empty(), |this| {
                    this.child(
                        div()
                            .text_size(FontSize::SM)
                            .text_color(Palette::text_muted())
                            .child("No Students in this Class yet — add your roster above."),
                    )
                })
                .children(students.into_iter().map(|student| {
                    let id = student.id;
                    let is_active = student.active;
                    let is_editing = editing_id == Some(id);
                    let (bg, fg) = semantic_pill_colors(&student.avatar_color);
                    let meta = format_student_meta(&student);
                    let student_for_edit = student.clone();
                    h_flex()
                        .w_full()
                        .px(Spacing::MD)
                        .py(Spacing::SM)
                        .rounded(Radius::MD)
                        .bg(if is_editing {
                            Palette::accent_soft()
                        } else {
                            Palette::surface()
                        })
                        .border_1()
                        .border_color(if is_editing {
                            Palette::accent()
                        } else {
                            Palette::border()
                        })
                        .justify_between()
                        .items_center()
                        .child(
                            h_flex()
                                .gap(Spacing::SM)
                                .items_center()
                                .child(
                                    div()
                                        .px(Spacing::SM)
                                        .py(px(2.0))
                                        .rounded(Radius::PILL)
                                        .bg(bg)
                                        .text_color(fg)
                                        .text_size(FontSize::XS)
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(student.short_name.clone()),
                                )
                                .child(
                                    v_flex()
                                        .child(
                                            div()
                                                .text_size(FontSize::SM)
                                                .text_color(if is_active {
                                                    Palette::text_primary()
                                                } else {
                                                    Palette::text_muted()
                                                })
                                                .child(student.full_name.clone()),
                                        )
                                        .when(!meta.is_empty(), |this| {
                                            this.child(
                                                div()
                                                    .text_size(FontSize::XS)
                                                    .text_color(Palette::text_muted())
                                                    .child(meta),
                                            )
                                        }),
                                ),
                        )
                        .child(
                            h_flex()
                                .gap(Spacing::XS)
                                .child(
                                    Button::new(("edit-student", id.get() as usize))
                                        .ghost()
                                        .xsmall()
                                        .label("Edit")
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.begin_edit_student(&student_for_edit, window, cx);
                                        })),
                                )
                                .child(
                                    Button::new(("toggle-student", id.get() as usize))
                                        .ghost()
                                        .xsmall()
                                        .label(if is_active { "Deactivate" } else { "Activate" })
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.toggle_student_active(id, !is_active, cx);
                                        })),
                                ),
                        )
                })),
        )
        .into_any_element()
}

fn format_student_meta(student: &fieldnotes_core::Student) -> String {
    let mut parts = Vec::new();
    if let Some(nick) = &student.nickname {
        parts.push(format!("aka {nick}"));
    }
    if !student.pronouns.is_empty() {
        parts.push(student.pronouns.clone());
    }
    if !student.active {
        parts.push("inactive".to_owned());
    }
    parts.join(" · ")
}
