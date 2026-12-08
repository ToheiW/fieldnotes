use fieldnotes_core::{ClassId, DomainTagId, StudentId};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::Input;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{Icon, IconName, Sizable, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::state::SettingsTab;
use crate::theme::{
    AVATAR_COLOR_TOKENS, FontSize, Palette, Radius, Spacing, TAG_COLOR_TOKENS, semantic_pill_colors,
};
use crate::views::app_shell::AppShell;

pub fn render_settings_sheet(shell: &AppShell, cx: &mut Context<AppShell>) -> impl IntoElement {
    let tab = shell.state.settings_tab;

    div()
        .id("settings-sheet-scrim")
        .absolute()
        .inset_0()
        .bg(Palette::overlay_scrim())
        .flex()
        .justify_end()
        .child(
            v_flex()
                .w(px(540.0))
                .h_full()
                .bg(Palette::surface())
                .border_l_1()
                .border_color(Palette::border())
                .shadow_lg()
                .child(render_sheet_header(cx))
                .child(render_sheet_tabs(tab, cx))
                .when_some(shell.state.status_error.clone(), |this, err| {
                    this.child(
                        div()
                            .mx(Spacing::LG)
                            .mt(Spacing::SM)
                            .px(Spacing::MD)
                            .py(Spacing::SM)
                            .rounded(Radius::SM)
                            .bg(Palette::danger_soft())
                            .text_color(Palette::danger())
                            .text_size(FontSize::SM)
                            .child(err),
                    )
                })
                .child(
                    v_flex()
                        .id("settings-sheet-body")
                        .flex_1()
                        .overflow_y_scrollbar()
                        .p(Spacing::LG)
                        .gap(Spacing::LG)
                        .child(match tab {
                            SettingsTab::Classes => {
                                render_classes_tab(shell, cx).into_any_element()
                            }
                            SettingsTab::Students => {
                                render_students_tab(shell, cx).into_any_element()
                            }
                            SettingsTab::DomainTags => {
                                render_domain_tags_tab(shell, cx).into_any_element()
                            }
                            SettingsTab::Preferences => {
                                render_preferences_tab(shell, cx).into_any_element()
                            }
                        }),
                ),
        )
}

fn render_sheet_header(cx: &mut Context<AppShell>) -> impl IntoElement {
    h_flex()
        .w_full()
        .px(Spacing::LG)
        .py(Spacing::MD)
        .justify_between()
        .items_center()
        .border_b_1()
        .border_color(Palette::border())
        .child(
            div()
                .text_size(FontSize::LG)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(Palette::text_primary())
                .child("Class & Roster Settings"),
        )
        .child(
            Button::new("close-settings-btn")
                .ghost()
                .small()
                .icon(Icon::new(IconName::Close).small())
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.close_settings();
                    cx.notify();
                })),
        )
}

fn render_sheet_tabs(active: SettingsTab, cx: &mut Context<AppShell>) -> impl IntoElement {
    let tabs = [
        ("tab-classes", "Classes", SettingsTab::Classes),
        ("tab-students", "Students", SettingsTab::Students),
        ("tab-tags", "Domain Tags", SettingsTab::DomainTags),
        ("tab-prefs", "Coverage Radar", SettingsTab::Preferences),
    ];

    h_flex()
        .w_full()
        .px(Spacing::LG)
        .pt(Spacing::SM)
        .gap(Spacing::SM)
        .border_b_1()
        .border_color(Palette::border())
        .children(tabs.into_iter().map(|(id, label, target)| {
            let is_active = active == target;
            div()
                .id(id)
                .pb(Spacing::SM)
                .px(Spacing::XS)
                .cursor_pointer()
                .text_size(FontSize::SM)
                .font_weight(if is_active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .text_color(if is_active {
                    Palette::accent()
                } else {
                    Palette::text_secondary()
                })
                .border_b_2()
                .border_color(if is_active {
                    Palette::accent()
                } else {
                    gpui_kit::transparent_black()
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.state.set_settings_tab(target);
                    cx.notify();
                }))
                .child(label)
        }))
}

fn render_classes_tab(shell: &AppShell, cx: &mut Context<AppShell>) -> impl IntoElement {
    let active_id = shell.state.active_class_id;
    let classes = shell.state.classes.clone();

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
                .child(section_label("Create Academic-Year Class"))
                .child(
                    h_flex()
                        .gap(Spacing::SM)
                        .child(div().flex_1().child(Input::new(&shell.class_name_input)))
                        .child(
                            div()
                                .w(px(130.0))
                                .child(Input::new(&shell.class_year_input)),
                        )
                        .child(
                            Button::new("create-class-submit")
                                .primary()
                                .small()
                                .label("Add")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.submit_create_class(window, cx);
                                })),
                        ),
                ),
        )
        .child(
            v_flex()
                .gap(Spacing::SM)
                .child(section_label("Classes"))
                .children(classes.into_iter().map(|class| {
                    let id = class.id;
                    let is_selected = active_id == Some(id);
                    let is_archived = class.archived;
                    h_flex()
                        .w_full()
                        .px(Spacing::MD)
                        .py(Spacing::SM)
                        .rounded(Radius::MD)
                        .bg(if is_selected {
                            Palette::accent_soft()
                        } else {
                            Palette::surface()
                        })
                        .border_1()
                        .border_color(Palette::border())
                        .justify_between()
                        .items_center()
                        .child(
                            v_flex()
                                .child(
                                    div()
                                        .text_size(FontSize::BASE)
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(if is_archived {
                                            Palette::text_muted()
                                        } else {
                                            Palette::text_primary()
                                        })
                                        .child(format!("{} · {}", class.name, class.academic_year)),
                                )
                                .when(is_archived, |this| {
                                    this.child(
                                        div()
                                            .text_size(FontSize::XS)
                                            .text_color(Palette::text_muted())
                                            .child("Archived"),
                                    )
                                }),
                        )
                        .child(
                            h_flex()
                                .gap(Spacing::XS)
                                .when(!is_archived && !is_selected, |this| {
                                    this.child(
                                        Button::new(("switch-class", id.get() as usize))
                                            .ghost()
                                            .xsmall()
                                            .label("Switch")
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.switch_class(id, cx);
                                            })),
                                    )
                                })
                                .child(
                                    Button::new(("archive-class", id.get() as usize))
                                        .ghost()
                                        .xsmall()
                                        .label(if is_archived { "Restore" } else { "Archive" })
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.toggle_archive_class(
                                                ClassId::new(id.get()),
                                                !is_archived,
                                                cx,
                                            );
                                        })),
                                ),
                        )
                })),
        )
}

fn render_students_tab(shell: &AppShell, cx: &mut Context<AppShell>) -> impl IntoElement {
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
                            div()
                                .flex_1()
                                .child(Input::new(&shell.student_full_name_input)),
                        )
                        .child(
                            div()
                                .w(px(140.0))
                                .child(Input::new(&shell.student_short_name_input)),
                        ),
                )
                .child(
                    h_flex()
                        .gap(Spacing::SM)
                        .child(
                            div()
                                .flex_1()
                                .child(Input::new(&shell.student_nickname_input)),
                        )
                        .child(
                            div()
                                .w(px(140.0))
                                .child(Input::new(&shell.student_pronouns_input)),
                        ),
                )
                .child(h_flex().gap(Spacing::XS).items_center().children(
                    AVATAR_COLOR_TOKENS.iter().enumerate().map(|(idx, &token)| {
                        let (bg, fg) = semantic_pill_colors(token);
                        let is_chosen = selected_color == token;
                        div()
                            .id(("student-color", idx))
                            .px(Spacing::SM)
                            .py(px(3.0))
                            .rounded(Radius::PILL)
                            .cursor_pointer()
                            .bg(bg)
                            .text_color(fg)
                            .text_size(FontSize::XS)
                            .border_1()
                            .border_color(if is_chosen {
                                Palette::text_primary()
                            } else {
                                gpui_kit::transparent_black()
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.student_avatar_color = token.to_owned();
                                cx.notify();
                            }))
                            .child(token)
                    }),
                ))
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
                .children(students.into_iter().map(|student| {
                    let id = student.id;
                    let is_active = student.active;
                    let (bg, fg) = semantic_pill_colors(&student.avatar_color);
                    let student_for_edit = student.clone();
                    h_flex()
                        .w_full()
                        .px(Spacing::MD)
                        .py(Spacing::SM)
                        .rounded(Radius::MD)
                        .bg(Palette::surface())
                        .border_1()
                        .border_color(Palette::border())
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
                                        .child(
                                            div()
                                                .text_size(FontSize::XS)
                                                .text_color(Palette::text_muted())
                                                .child(format_student_meta(&student)),
                                        ),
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
                                            this.toggle_student_active(
                                                StudentId::new(id.get()),
                                                !is_active,
                                                cx,
                                            );
                                        })),
                                ),
                        )
                })),
        )
        .into_any_element()
}

fn render_domain_tags_tab(shell: &AppShell, cx: &mut Context<AppShell>) -> impl IntoElement {
    let editing_id = shell.state.editing_tag_id;
    let selected_color = shell.tag_color_token.clone();
    let tags = shell.state.domain_tags.clone();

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
                    "Edit Domain Tag"
                } else {
                    "Add Domain Tag"
                }))
                .child(
                    h_flex()
                        .gap(Spacing::SM)
                        .child(div().flex_1().child(Input::new(&shell.tag_name_input)))
                        .child(
                            Button::new("save-tag-btn")
                                .primary()
                                .small()
                                .label(if editing_id.is_some() { "Save" } else { "Add" })
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.submit_tag_form(window, cx);
                                })),
                        )
                        .when(editing_id.is_some(), |this| {
                            this.child(
                                Button::new("cancel-tag-btn")
                                    .ghost()
                                    .small()
                                    .label("Cancel")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.reset_tag_form(window, cx);
                                    })),
                            )
                        }),
                )
                .child(h_flex().gap(Spacing::XS).children(
                    TAG_COLOR_TOKENS.iter().enumerate().map(|(idx, &token)| {
                        let (bg, fg) = semantic_pill_colors(token);
                        let is_chosen = selected_color == token;
                        div()
                            .id(("tag-color", idx))
                            .px(Spacing::SM)
                            .py(px(3.0))
                            .rounded(Radius::PILL)
                            .cursor_pointer()
                            .bg(bg)
                            .text_color(fg)
                            .text_size(FontSize::XS)
                            .border_1()
                            .border_color(if is_chosen {
                                Palette::text_primary()
                            } else {
                                gpui_kit::transparent_black()
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.tag_color_token = token.to_owned();
                                cx.notify();
                            }))
                            .child(token)
                    }),
                )),
        )
        .child(
            v_flex()
                .gap(Spacing::SM)
                .child(section_label("Domain Tags"))
                .children(tags.into_iter().map(|tag| {
                    let id = tag.id;
                    let (bg, fg) = semantic_pill_colors(&tag.color_token);
                    let tag_for_edit = tag.clone();
                    h_flex()
                        .w_full()
                        .px(Spacing::MD)
                        .py(Spacing::SM)
                        .rounded(Radius::MD)
                        .bg(Palette::surface())
                        .border_1()
                        .border_color(Palette::border())
                        .justify_between()
                        .items_center()
                        .child(
                            div()
                                .px(Spacing::SM)
                                .py(px(3.0))
                                .rounded(Radius::PILL)
                                .bg(bg)
                                .text_color(fg)
                                .text_size(FontSize::SM)
                                .font_weight(FontWeight::MEDIUM)
                                .child(tag.name),
                        )
                        .child(
                            h_flex()
                                .gap(Spacing::XS)
                                .child(
                                    Button::new(("edit-tag", id.get() as usize))
                                        .ghost()
                                        .xsmall()
                                        .label("Edit")
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.begin_edit_tag(&tag_for_edit, window, cx);
                                        })),
                                )
                                .child(
                                    Button::new(("delete-tag", id.get() as usize))
                                        .ghost()
                                        .xsmall()
                                        .label("Delete")
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.delete_tag(DomainTagId::new(id.get()), cx);
                                        })),
                                ),
                        )
                })),
        )
}

fn render_preferences_tab(shell: &AppShell, cx: &mut Context<AppShell>) -> impl IntoElement {
    let target = shell.state.settings.coverage_radar_target;

    v_flex()
        .gap(Spacing::MD)
        .p(Spacing::MD)
        .rounded(Radius::MD)
        .bg(Palette::canvas())
        .border_1()
        .border_color(Palette::border())
        .child(section_label("Coverage Radar Monthly Target"))
        .child(
            div()
                .text_size(FontSize::SM)
                .text_color(Palette::text_secondary())
                .child("Students below this non-duplicate monthly Observation count are highlighted in the Coverage Radar sidebar."),
        )
        .child(
            h_flex()
                .gap(Spacing::MD)
                .items_center()
                .child(
                    Button::new("target-dec-btn")
                        .ghost()
                        .small()
                        .label("−")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if target > 1 {
                                this.update_coverage_target(target - 1, cx);
                            }
                        })),
                )
                .child(
                    div()
                        .px(Spacing::MD)
                        .py(Spacing::XS)
                        .rounded(Radius::SM)
                        .bg(Palette::surface())
                        .border_1()
                        .border_color(Palette::border())
                        .text_size(FontSize::LG)
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(Palette::text_primary())
                        .child(target.to_string()),
                )
                .child(
                    Button::new("target-inc-btn")
                        .ghost()
                        .small()
                        .label("+")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.update_coverage_target(target + 1, cx);
                        })),
                ),
        )
}

fn section_label(text: &str) -> impl IntoElement {
    div()
        .text_size(FontSize::XS)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(Palette::text_muted())
        .child(text.to_owned())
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
