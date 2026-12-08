use fieldnotes_core::Observation;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::Input;
use gpui_kit::component::{Sizable, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::state::format_local_time_label;
use crate::theme::{FontSize, Palette, Radius, Spacing, semantic_pill_colors};
use crate::views::app_shell::AppShell;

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
    let obs_for_edit = obs.clone();
    let time_label = format_local_time_label(&obs.observed_at, shell.local_offset);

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
                .child(
                    h_flex()
                        .flex_wrap()
                        .gap(Spacing::XS)
                        .items_center()
                        .children(obs.students.iter().map(|student| {
                            let (bg, fg) = semantic_pill_colors(&student.avatar_color);
                            let initial = student
                                .short_name
                                .chars()
                                .next()
                                .unwrap_or('?')
                                .to_uppercase()
                                .to_string();
                            h_flex()
                                .gap(px(5.0))
                                .items_center()
                                .pr(Spacing::SM)
                                .pl(px(3.0))
                                .py(px(2.0))
                                .rounded(Radius::PILL)
                                .bg(bg)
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
                .child(
                    h_flex()
                        .gap(Spacing::XS)
                        .items_center()
                        .child(
                            div()
                                .id(SharedString::from(format!("obs-star-{obs_id}")))
                                .px(Spacing::SM)
                                .py(px(3.0))
                                .rounded(Radius::SM)
                                .cursor_pointer()
                                .text_size(FontSize::XS)
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(if obs.starred {
                                    Palette::star_active()
                                } else {
                                    Palette::text_muted()
                                })
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.toggle_observation_starred(obs_id, next_starred, cx);
                                }))
                                .child(if obs.starred {
                                    "★ Starred"
                                } else {
                                    "☆ Star"
                                }),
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
                                    this.delete_observation(obs_id, cx);
                                })),
                        ),
                ),
        )
        .child(
            // Body prose (distinct warm italic/quote treatment for Quotes)
            div()
                .w_full()
                .text_size(FontSize::BASE)
                .text_color(Palette::text_primary())
                .when(obs.is_quote, |this| {
                    this.pl(Spacing::MD)
                        .border_l_2()
                        .border_color(Palette::quote_border())
                })
                .child(obs.raw_text.clone()),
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
                            let (bg, fg) = semantic_pill_colors(&tag.color_token);
                            div()
                                .px(Spacing::SM)
                                .py(px(2.0))
                                .rounded(Radius::PILL)
                                .bg(bg)
                                .text_color(fg)
                                .text_size(FontSize::XS)
                                .font_weight(FontWeight::MEDIUM)
                                .child(format!("#{}", tag.name))
                        })),
                )
            },
        )
        .into_any_element()
}

fn render_inline_edit_card(
    shell: &AppShell,
    obs: &Observation,
    cx: &mut Context<AppShell>,
) -> impl IntoElement {
    let Some(edit_state) = shell.state.editing_observation.as_ref() else {
        return div().into_any_element();
    };
    let active_students: Vec<_> = shell.state.active_students().into_iter().cloned().collect();
    let domain_tags = shell.state.domain_tags.clone();
    let selected_students = edit_state.student_ids.clone();
    let selected_tags = edit_state.tags.clone();
    let is_quote = edit_state.is_quote;
    let is_milestone = edit_state.is_milestone;
    let starred = edit_state.starred;

    v_flex()
        .id(SharedString::from(format!("obs-edit-card-{}", obs.id)))
        .w_full()
        .p(Spacing::LG)
        .gap(Spacing::SM)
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
        .child(Input::new(&shell.edit_obs_text_input))
        .child(Input::new(&shell.edit_obs_context_input))
        .child(
            h_flex()
                .flex_wrap()
                .gap(Spacing::XS)
                .children(active_students.iter().map(|student| {
                    let id = student.id;
                    let active = selected_students.contains(&id);
                    let (bg, fg) = semantic_pill_colors(&student.avatar_color);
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
                        el = el.bg(bg).text_color(fg).border_color(Palette::accent());
                    } else {
                        el = el
                            .bg(Palette::surface_subtle())
                            .text_color(Palette::text_secondary())
                            .border_color(Palette::border());
                    }
                    el.child(student.short_name.clone())
                })),
        )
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
                        el = el.bg(bg).text_color(fg).border_color(Palette::accent());
                    } else {
                        el = el
                            .bg(Palette::surface_subtle())
                            .text_color(Palette::text_secondary())
                            .border_color(Palette::border());
                    }
                    el.child(format!("#{}", tag.name))
                })),
        )
        .child(
            h_flex()
                .w_full()
                .justify_between()
                .items_center()
                .child(
                    h_flex()
                        .gap(Spacing::XS)
                        .child(edit_flag_pill(
                            "edit-flag-quote",
                            "Quote",
                            is_quote,
                            cx.listener(|this, _, _, cx| {
                                if let Some(edit) = this.state.editing_observation.as_mut() {
                                    edit.is_quote = !edit.is_quote;
                                }
                                cx.notify();
                            }),
                        ))
                        .child(edit_flag_pill(
                            "edit-flag-milestone",
                            "Milestone",
                            is_milestone,
                            cx.listener(|this, _, _, cx| {
                                if let Some(edit) = this.state.editing_observation.as_mut() {
                                    edit.is_milestone = !edit.is_milestone;
                                }
                                cx.notify();
                            }),
                        ))
                        .child(edit_flag_pill(
                            "edit-flag-starred",
                            "Starred",
                            starred,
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
                                .label("Save")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.submit_edit_observation(cx);
                                })),
                        ),
                ),
        )
        .into_any_element()
}

fn edit_flag_pill(
    id: &'static str,
    label: &'static str,
    active: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let mut el = div()
        .id(id)
        .px(Spacing::SM)
        .py(px(3.0))
        .rounded(Radius::PILL)
        .cursor_pointer()
        .text_size(FontSize::XS)
        .border_1()
        .on_click(on_click);

    if active {
        el = el
            .bg(Palette::accent_soft())
            .text_color(Palette::accent())
            .border_color(Palette::accent());
    } else {
        el = el
            .bg(Palette::surface())
            .text_color(Palette::text_secondary())
            .border_color(Palette::border());
    }
    el.child(label)
}
