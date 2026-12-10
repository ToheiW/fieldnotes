use fieldnotes_core::Observation;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::Input;
use gpui_kit::component::{Disableable, Icon, IconName, Sizable, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::state::{DailyLogSection, format_local_time_label};
use crate::theme::{FontSize, Palette, Radius, Spacing, semantic_pill_colors};
use crate::views::app_shell::AppShell;
use crate::views::components::{pill_press_style, toggle_pill};

pub fn render_observation_card(
    shell: &AppShell,
    obs: &Observation,
    cx: &mut Context<AppShell>,
) -> impl IntoElement {
    let is_editing = shell
        .state
        .editing_observation
        .as_ref()
        .is_some_and(|e| e.observation_id == obs.id);

    if is_editing {
        return render_inline_edit_card(shell, obs, cx).into_any_element();
    }

    let obs_id = obs.id;
    let next_starred = !obs.starred;
    let reduced_motion = shell.motion.reduced_motion;
    let is_confirming_delete = shell.state.confirming_delete_observation_id == Some(obs_id);
    let filtered_student_id = shell.state.daily_log_filter.selected_student_id;
    let filtered_tag_ids = &shell.state.daily_log_filter.selected_tag_ids;
    let obs_for_edit = obs.clone();
    let time_label = format_local_time_label(&obs.observed_at, shell.local_offset);
    let body_text = if obs.is_quote {
        format_quote_display(&obs.raw_text)
    } else {
        obs.raw_text.clone()
    };

    let (card_bg, card_border) = if obs.is_quote {
        (Palette::quote_bg(), Palette::quote_border())
    } else {
        (Palette::surface(), Palette::border())
    };

    v_flex()
        .id(SharedString::from(format!("obs-card-{obs_id}")))
        .w_full()
        .p(Spacing::LG)
        .gap(Spacing::SM)
        .rounded(Radius::LG)
        .bg(card_bg)
        .border_1()
        .border_color(card_border)
        .child(
            // Header: Student avatars/names + metadata + inline actions
            h_flex()
                .w_full()
                .justify_between()
                .items_center()
                .gap(Spacing::SM)
                .child(
                    h_flex()
                        .flex_wrap()
                        .gap(Spacing::XS)
                        .items_center()
                        .children(obs.students.iter().map(|student| {
                            let student_id = student.id;
                            let is_filtered = filtered_student_id == Some(student_id);
                            let (bg, fg) = semantic_pill_colors(&student.avatar_color);
                            let initial = student
                                .short_name
                                .chars()
                                .next()
                                .unwrap_or('?')
                                .to_uppercase()
                                .to_string();
                            h_flex()
                                .id(SharedString::from(format!(
                                    "obs-{obs_id}-student-{student_id}"
                                )))
                                .gap(px(5.0))
                                .items_center()
                                .pr(Spacing::SM)
                                .pl(px(3.0))
                                .py(px(2.0))
                                .rounded(Radius::PILL)
                                .cursor_pointer()
                                .bg(bg)
                                .border_1()
                                .border_color(if is_filtered {
                                    fg
                                } else {
                                    Palette::transparent()
                                })
                                .hover(move |s| s.border_color(fg))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.state
                                        .set_daily_log_section(DailyLogSection::AllObservations);
                                    this.state.daily_log_filter.toggle_student(student_id);
                                    if this.state.search.is_active() {
                                        this.clear_search(window, cx);
                                    } else {
                                        cx.notify();
                                    }
                                }))
                                .child(
                                    div()
                                        .w(px(20.0))
                                        .h(px(20.0))
                                        .rounded(Radius::PILL)
                                        .bg(Palette::surface())
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .text_size(FontSize::XS)
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(fg)
                                        .child(initial),
                                )
                                .child(
                                    div()
                                        .text_size(FontSize::XS)
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(fg)
                                        .child(student.short_name.clone()),
                                )
                        }))
                        .child(
                            div()
                                .pl(Spacing::XS)
                                .text_size(FontSize::XS)
                                .text_color(Palette::text_muted())
                                .child(time_label),
                        )
                        .when_some(obs.context_text.clone(), |this, ctx_text| {
                            this.child(
                                div()
                                    .text_size(FontSize::XS)
                                    .text_color(Palette::text_muted())
                                    .child(format!("· {ctx_text}")),
                            )
                        }),
                )
                .child(if is_confirming_delete {
                    h_flex()
                        .flex_shrink_0()
                        .gap(Spacing::XS)
                        .items_center()
                        .child(
                            div()
                                .text_size(FontSize::XS)
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(Palette::danger())
                                .child("Delete?"),
                        )
                        .child(
                            Button::new(SharedString::from(format!("obs-del-confirm-{obs_id}")))
                                .danger()
                                .xsmall()
                                .label("Confirm")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.delete_observation(obs_id, cx);
                                })),
                        )
                        .child(
                            Button::new(SharedString::from(format!("obs-del-cancel-{obs_id}")))
                                .ghost()
                                .xsmall()
                                .label("Cancel")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.state.cancel_delete_observation();
                                    cx.notify();
                                })),
                        )
                        .into_any_element()
                } else {
                    let star_color = if obs.starred {
                        Palette::star_active()
                    } else {
                        Palette::text_muted()
                    };
                    h_flex()
                        .flex_shrink_0()
                        .gap(Spacing::XS)
                        .items_center()
                        .child(
                            h_flex()
                                .id(SharedString::from(format!("obs-star-{obs_id}")))
                                .relative()
                                .px(Spacing::SM)
                                .py(px(3.0))
                                .gap(Spacing::XS)
                                .items_center()
                                .rounded(Radius::SM)
                                .cursor_pointer()
                                .hover(|s| s.bg(Palette::surface_hover()))
                                .active(move |s| {
                                    pill_press_style(s, Palette::surface_active(), reduced_motion)
                                })
                                .text_size(FontSize::XS)
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(star_color)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.toggle_observation_starred(obs_id, next_starred, cx);
                                }))
                                .child(
                                    Icon::new(if obs.starred {
                                        IconName::StarFill
                                    } else {
                                        IconName::Star
                                    })
                                    .xsmall()
                                    .text_color(star_color),
                                )
                                .child(if obs.starred { "Starred" } else { "Star" }),
                        )
                        .child(
                            Button::new(SharedString::from(format!("obs-edit-{obs_id}")))
                                .ghost()
                                .xsmall()
                                .label("Edit")
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.begin_edit_observation(&obs_for_edit, window, cx);
                                })),
                        )
                        .child(
                            Button::new(SharedString::from(format!("obs-del-{obs_id}")))
                                .ghost()
                                .xsmall()
                                .label("Delete")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.state.request_delete_observation(obs_id);
                                    cx.notify();
                                })),
                        )
                        .into_any_element()
                }),
        )
        .child(
            // Body prose (warm card tint + italic quotation treatment for Quotes)
            div()
                .w_full()
                .text_size(FontSize::BASE)
                .line_height(relative(1.5))
                .text_color(Palette::text_primary())
                .when(obs.is_quote, |this| this.italic())
                .child(body_text),
        )
        .when(
            obs.is_quote || obs.is_milestone || !obs.domain_tags.is_empty(),
            |this| {
                this.child(
                    h_flex()
                        .flex_wrap()
                        .gap(Spacing::XS)
                        .pt(px(2.0))
                        .when(obs.is_quote, |row| {
                            row.child(
                                div()
                                    .px(Spacing::SM)
                                    .py(px(2.0))
                                    .rounded(Radius::PILL)
                                    .bg(Palette::surface())
                                    .border_1()
                                    .border_color(Palette::quote_border())
                                    .text_size(FontSize::XS)
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(Palette::text_secondary())
                                    .child("Quote"),
                            )
                        })
                        .when(obs.is_milestone, |row| {
                            row.child(
                                div()
                                    .px(Spacing::SM)
                                    .py(px(2.0))
                                    .rounded(Radius::PILL)
                                    .bg(Palette::milestone_bg())
                                    .text_size(FontSize::XS)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(Palette::milestone_fg())
                                    .child("Milestone"),
                            )
                        })
                        .children(obs.domain_tags.iter().map(|tag| {
                            let tag_id = tag.id;
                            let is_filtered = filtered_tag_ids.contains(&tag_id);
                            let (bg, fg) = semantic_pill_colors(&tag.color_token);
                            div()
                                .id(SharedString::from(format!("obs-{obs_id}-tag-{tag_id}")))
                                .px(Spacing::SM)
                                .py(px(2.0))
                                .rounded(Radius::PILL)
                                .cursor_pointer()
                                .bg(bg)
                                .text_color(fg)
                                .border_1()
                                .border_color(if is_filtered {
                                    fg
                                } else {
                                    Palette::transparent()
                                })
                                .hover(move |s| s.border_color(fg))
                                .text_size(FontSize::XS)
                                .font_weight(FontWeight::MEDIUM)
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.state
                                        .set_daily_log_section(DailyLogSection::AllObservations);
                                    this.state.daily_log_filter.toggle_tag(tag_id);
                                    if this.state.search.is_active() {
                                        this.clear_search(window, cx);
                                    } else {
                                        cx.notify();
                                    }
                                }))
                                .child(format!("#{}", tag.name))
                        })),
                )
            },
        )
        .into_any_element()
}

fn format_quote_display(raw_text: &str) -> String {
    let trimmed = raw_text.trim();
    if trimmed.is_empty() {
        return raw_text.to_owned();
    }
    let already_quoted = (trimmed.starts_with('"') && trimmed.ends_with('"'))
        || (trimmed.starts_with('“') && trimmed.ends_with('”'))
        || (trimmed.starts_with('\'') && trimmed.ends_with('\''))
        || (trimmed.starts_with('‘') && trimmed.ends_with('’'));
    if already_quoted {
        raw_text.to_owned()
    } else {
        format!("“{trimmed}”")
    }
}

fn edit_field_label(label: &'static str) -> impl IntoElement {
    div()
        .text_size(FontSize::XS)
        .font_weight(FontWeight::MEDIUM)
        .text_color(Palette::text_secondary())
        .child(label)
}

fn render_inline_edit_card(
    shell: &AppShell,
    obs: &Observation,
    cx: &mut Context<AppShell>,
) -> impl IntoElement {
    let Some(edit_state) = shell.state.editing_observation.as_ref() else {
        return div().into_any_element();
    };
    let selected_students = edit_state.student_ids.clone();
    let no_students_selected = selected_students.is_empty();
    // Preserve inactive students already linked to this historical observation so editing
    // does not hide or accidentally drop them.
    let editable_students: Vec<_> = shell
        .state
        .students
        .iter()
        .filter(|s| s.active || selected_students.contains(&s.id))
        .cloned()
        .collect();
    let domain_tags = shell.state.domain_tags.clone();
    let selected_tags = edit_state.tags.clone();
    let is_quote = edit_state.is_quote;
    let is_milestone = edit_state.is_milestone;
    let starred = edit_state.starred;
    let reduced_motion = shell.motion.reduced_motion;

    v_flex()
        .id(SharedString::from(format!("obs-edit-card-{}", obs.id)))
        .w_full()
        .p(Spacing::LG)
        .gap(Spacing::MD)
        .rounded(Radius::LG)
        .bg(Palette::surface())
        .border_1()
        .border_color(Palette::accent())
        .child(
            div()
                .text_size(FontSize::XS)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(Palette::accent())
                .child("Editing Observation"),
        )
        .child(
            v_flex()
                .w_full()
                .gap(Spacing::XS)
                .child(edit_field_label("Observation"))
                .child(Input::new(&shell.edit_obs_text_input)),
        )
        .child(
            v_flex()
                .w_full()
                .gap(Spacing::XS)
                .child(edit_field_label("Context (optional)"))
                .child(Input::new(&shell.edit_obs_context_input)),
        )
        .child(
            v_flex()
                .w_full()
                .gap(Spacing::XS)
                .child(edit_field_label("Students"))
                .child(h_flex().flex_wrap().gap(Spacing::XS).children(
                    editable_students.iter().map(|student| {
                        let id = student.id;
                        let active = selected_students.contains(&id);
                        let (bg, fg) = semantic_pill_colors(&student.avatar_color);
                        let label = if student.active {
                            student.short_name.clone()
                        } else {
                            format!("{} (inactive)", student.short_name)
                        };
                        let mut el = div()
                            .id(SharedString::from(format!("edit-stu-{}-{id}", obs.id)))
                            .px(Spacing::SM)
                            .py(px(3.0))
                            .rounded(Radius::PILL)
                            .cursor_pointer()
                            .text_size(FontSize::XS)
                            .border_1()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let Some(edit) = this.state.editing_observation.as_mut() {
                                    edit.toggle_student(id);
                                }
                                cx.notify();
                            }));
                        if active {
                            el = el
                                .bg(bg)
                                .text_color(fg)
                                .border_color(Palette::accent())
                                .hover(|s| s.border_color(Palette::accent_hover()));
                        } else {
                            el = el
                                .bg(Palette::surface_subtle())
                                .text_color(Palette::text_secondary())
                                .border_color(Palette::border())
                                .hover(|s| {
                                    s.bg(Palette::surface_hover())
                                        .border_color(Palette::border_strong())
                                });
                        }
                        el.child(label)
                    }),
                ))
                .when(no_students_selected, |this| {
                    this.child(
                        div()
                            .text_size(FontSize::XS)
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(Palette::danger())
                            .child("Select at least one Student"),
                    )
                }),
        )
        .child(
            v_flex()
                .w_full()
                .gap(Spacing::XS)
                .child(edit_field_label("Domain Tags"))
                .child(
                    h_flex()
                        .flex_wrap()
                        .gap(Spacing::XS)
                        .children(domain_tags.iter().map(|tag| {
                            let name = tag.name.clone();
                            let active = selected_tags
                                .iter()
                                .any(|t| t.eq_ignore_ascii_case(&tag.name));
                            let (bg, fg) = semantic_pill_colors(&tag.color_token);
                            let mut el = div()
                                .id(SharedString::from(format!(
                                    "edit-tag-{}-{}",
                                    obs.id, tag.id
                                )))
                                .px(Spacing::SM)
                                .py(px(3.0))
                                .rounded(Radius::PILL)
                                .cursor_pointer()
                                .text_size(FontSize::XS)
                                .border_1()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if let Some(edit) = this.state.editing_observation.as_mut() {
                                        edit.toggle_tag(&name);
                                    }
                                    cx.notify();
                                }));
                            if active {
                                el = el
                                    .bg(bg)
                                    .text_color(fg)
                                    .border_color(Palette::accent())
                                    .hover(|s| s.border_color(Palette::accent_hover()));
                            } else {
                                el = el
                                    .bg(Palette::surface_subtle())
                                    .text_color(Palette::text_secondary())
                                    .border_color(Palette::border())
                                    .hover(|s| {
                                        s.bg(Palette::surface_hover())
                                            .border_color(Palette::border_strong())
                                    });
                            }
                            el.child(format!("#{}", tag.name))
                        })),
                ),
        )
        .child(
            h_flex()
                .w_full()
                .justify_between()
                .items_center()
                .child(
                    h_flex()
                        .gap(Spacing::XS)
                        .child(toggle_pill(
                            "edit-flag-quote",
                            "Quote",
                            is_quote,
                            reduced_motion,
                            cx.listener(|this, _, _, cx| {
                                if let Some(edit) = this.state.editing_observation.as_mut() {
                                    edit.is_quote = !edit.is_quote;
                                }
                                cx.notify();
                            }),
                        ))
                        .child(toggle_pill(
                            "edit-flag-milestone",
                            "Milestone",
                            is_milestone,
                            reduced_motion,
                            cx.listener(|this, _, _, cx| {
                                if let Some(edit) = this.state.editing_observation.as_mut() {
                                    edit.is_milestone = !edit.is_milestone;
                                }
                                cx.notify();
                            }),
                        ))
                        .child(toggle_pill(
                            "edit-flag-starred",
                            "Starred",
                            starred,
                            reduced_motion,
                            cx.listener(|this, _, _, cx| {
                                if let Some(edit) = this.state.editing_observation.as_mut() {
                                    edit.starred = !edit.starred;
                                }
                                cx.notify();
                            }),
                        )),
                )
                .child(
                    h_flex()
                        .gap(Spacing::SM)
                        .child(
                            Button::new("edit-obs-cancel")
                                .ghost()
                                .xsmall()
                                .label("Cancel")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.state.cancel_edit_observation();
                                    cx.notify();
                                })),
                        )
                        .child(
                            Button::new("edit-obs-save")
                                .primary()
                                .xsmall()
                                .disabled(no_students_selected)
                                .label("Save")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.submit_edit_observation(cx);
                                })),
                        ),
                ),
        )
        .into_any_element()
}
