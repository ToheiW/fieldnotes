use fieldnotes_core::{GroupId, Observation, YearMonth};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::Input;
use gpui_kit::component::{Sizable, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::state::{CollatedGroupView, format_local_time_label};
use crate::theme::{FontSize, Palette, Radius, Spacing, semantic_pill_colors};
use crate::views::app_shell::AppShell;

pub fn render_progression_card(
    shell: &AppShell,
    view: CollatedGroupView,
    active_month: YearMonth,
    local_offset: time::UtcOffset,
    cx: &mut Context<AppShell>,
) -> AnyElement {
    let group = view.group;
    let group_id = group.id;
    let is_editing = shell
        .state
        .report_studio
        .editing_progression_summary
        .as_ref()
        .is_some_and(|e| e.group_id == group_id);
    let summary_text = group.summary_text.clone();
    let teacher_edited = group.teacher_edited;
    let obs_count = view.observations.len();
    let group_for_edit = group.clone();

    v_flex()
        .w_full()
        .p(Spacing::MD)
        .gap(Spacing::SM)
        .rounded(Radius::MD)
        .bg(Palette::accent_soft())
        .border_1()
        .border_color(Palette::accent())
        .child(
            h_flex()
                .w_full()
                .justify_between()
                .items_center()
                .child(
                    h_flex()
                        .gap(Spacing::XS)
                        .items_center()
                        .child(
                            div()
                                .px(px(6.0))
                                .py(px(1.0))
                                .rounded(Radius::PILL)
                                .bg(Palette::accent())
                                .text_size(FontSize::XS)
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(Palette::surface())
                                .child("Progression"),
                        )
                        .child(
                            div()
                                .text_size(FontSize::XS)
                                .text_color(Palette::text_secondary())
                                .child(format!("{obs_count} observations")),
                        )
                        .child(if teacher_edited {
                            div()
                                .px(px(6.0))
                                .py(px(1.0))
                                .rounded(Radius::PILL)
                                .bg(Palette::surface())
                                .text_size(FontSize::XS)
                                .text_color(Palette::text_secondary())
                                .child("Edited")
                                .into_any_element()
                        } else {
                            div().into_any_element()
                        }),
                )
                .child(if is_editing {
                    h_flex()
                        .gap(Spacing::XS)
                        .child(
                            Button::new(SharedString::from(format!(
                                "save-prog-summary-{group_id}"
                            )))
                            .xsmall()
                            .primary()
                            .label("Save")
                            .on_click(cx.listener(
                                |this, _, _, cx| {
                                    this.submit_edit_progression_summary(cx);
                                },
                            )),
                        )
                        .child(
                            Button::new(SharedString::from(format!(
                                "cancel-prog-summary-{group_id}"
                            )))
                            .xsmall()
                            .ghost()
                            .label("Cancel")
                            .on_click(cx.listener(
                                |this, _, _, cx| {
                                    this.cancel_edit_progression_summary(cx);
                                },
                            )),
                        )
                        .into_any_element()
                } else {
                    Button::new(SharedString::from(format!("edit-prog-summary-{group_id}")))
                        .xsmall()
                        .ghost()
                        .label("Edit summary")
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.begin_edit_progression_summary(&group_for_edit, window, cx);
                        }))
                        .into_any_element()
                }),
        )
        .child(if is_editing {
            Input::new(&shell.progression_summary_input).into_any_element()
        } else if let Some(summary) = summary_text {
            div()
                .text_size(FontSize::SM)
                .font_weight(FontWeight::MEDIUM)
                .text_color(Palette::text_primary())
                .child(summary)
                .into_any_element()
        } else {
            div()
                .text_size(FontSize::XS)
                .text_color(Palette::text_muted())
                .child("No summary yet.")
                .into_any_element()
        })
        .child(v_flex().w_full().gap(Spacing::XS).children(
            view.observations.into_iter().map(|obs| {
                render_progression_member(obs, group_id, active_month, local_offset, cx)
            }),
        ))
        .into_any_element()
}

fn render_progression_member(
    obs: Observation,
    group_id: GroupId,
    active_month: YearMonth,
    local_offset: time::UtcOffset,
    cx: &mut Context<AppShell>,
) -> AnyElement {
    let obs_id = obs.id;
    let is_used = obs.used_in_report;
    let is_rollover = !obs.observed_at.starts_with(&active_month.to_string());
    let date_prefix = obs.observed_at.get(0..10).unwrap_or("");
    let time_label = format_local_time_label(&obs.observed_at, local_offset);

    v_flex()
        .w_full()
        .p(Spacing::SM)
        .gap(Spacing::XS)
        .rounded(Radius::SM)
        .bg(if obs.is_quote {
            Palette::quote_bg()
        } else {
            Palette::surface()
        })
        .border_1()
        .border_color(if is_used {
            Palette::accent()
        } else {
            Palette::border()
        })
        .child(
            h_flex()
                .w_full()
                .justify_between()
                .items_center()
                .child(
                    h_flex()
                        .gap(Spacing::XS)
                        .items_center()
                        .child(
                            div()
                                .text_size(FontSize::XS)
                                .text_color(Palette::text_muted())
                                .child(format!("{date_prefix} · {time_label}")),
                        )
                        .child(if obs.is_quote {
                            div()
                                .px(px(6.0))
                                .py(px(1.0))
                                .rounded(Radius::PILL)
                                .bg(Palette::quote_border())
                                .text_size(FontSize::XS)
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(Palette::text_primary())
                                .child("Quote")
                                .into_any_element()
                        } else {
                            div().into_any_element()
                        })
                        .child(if obs.is_milestone {
                            div()
                                .px(px(6.0))
                                .py(px(1.0))
                                .rounded(Radius::PILL)
                                .bg(Palette::milestone_bg())
                                .text_size(FontSize::XS)
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(Palette::milestone_fg())
                                .child("Milestone")
                                .into_any_element()
                        } else {
                            div().into_any_element()
                        })
                        .child(if is_rollover {
                            div()
                                .px(px(6.0))
                                .py(px(1.0))
                                .rounded(Radius::PILL)
                                .bg(Palette::surface_subtle())
                                .text_size(FontSize::XS)
                                .text_color(Palette::text_secondary())
                                .child("Prior Month")
                                .into_any_element()
                        } else {
                            div().into_any_element()
                        }),
                )
                .child(
                    h_flex()
                        .gap(Spacing::XS)
                        .items_center()
                        .child(
                            Button::new(SharedString::from(format!(
                                "prog-toggle-used-{group_id}-{obs_id}"
                            )))
                            .xsmall()
                            .when_else(is_used, |btn| btn.primary(), |btn| btn.ghost())
                            .label(if is_used { "Used ✓" } else { "Mark Used" })
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.toggle_report_observation_used(obs_id, !is_used, cx);
                                },
                            )),
                        )
                        .child(
                            Button::new(SharedString::from(format!(
                                "prog-remove-{group_id}-{obs_id}"
                            )))
                            .xsmall()
                            .ghost()
                            .label("Remove")
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.remove_observation_from_collation_group(
                                        group_id, obs_id, cx,
                                    );
                                },
                            )),
                        ),
                ),
        )
        .child(
            div()
                .text_size(FontSize::SM)
                .text_color(Palette::text_primary())
                .child(obs.raw_text),
        )
        .child(
            h_flex()
                .flex_wrap()
                .gap(Spacing::XS)
                .items_center()
                .children(obs.domain_tags.into_iter().map(|tag| {
                    let (tag_bg, tag_fg) = semantic_pill_colors(&tag.color_token);
                    div()
                        .px(px(6.0))
                        .py(px(1.0))
                        .rounded(Radius::PILL)
                        .bg(tag_bg)
                        .text_color(tag_fg)
                        .text_size(FontSize::XS)
                        .child(format!("#{}", tag.name))
                })),
        )
        .into_any_element()
}

pub fn render_duplicate_cluster_card(
    shell: &AppShell,
    view: CollatedGroupView,
    local_offset: time::UtcOffset,
    cx: &mut Context<AppShell>,
) -> AnyElement {
    let group_id = view.group.id;
    let expanded = shell
        .state
        .report_studio
        .is_duplicate_cluster_expanded(group_id);
    let count = view.observations.len();
    let label = if count == 1 {
        "1 folded duplicate".to_owned()
    } else {
        format!("{count} folded duplicates")
    };

    v_flex()
        .w_full()
        .p(Spacing::SM)
        .gap(Spacing::SM)
        .rounded(Radius::MD)
        .bg(Palette::surface_subtle())
        .border_1()
        .border_color(Palette::border())
        .child(
            h_flex()
                .w_full()
                .justify_between()
                .items_center()
                .child(
                    h_flex()
                        .gap(Spacing::XS)
                        .items_center()
                        .child(
                            div()
                                .text_size(FontSize::XS)
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(Palette::text_muted())
                                .child(label),
                        )
                        .child(if view.group.teacher_edited {
                            div()
                                .px(px(6.0))
                                .py(px(1.0))
                                .rounded(Radius::PILL)
                                .bg(Palette::surface())
                                .text_size(FontSize::XS)
                                .text_color(Palette::text_muted())
                                .child("Edited")
                                .into_any_element()
                        } else {
                            div().into_any_element()
                        }),
                )
                .child(
                    Button::new(SharedString::from(format!("toggle-dup-cluster-{group_id}")))
                        .xsmall()
                        .ghost()
                        .label(if expanded { "Hide" } else { "Show" })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.toggle_duplicate_cluster_expanded(group_id, cx);
                        })),
                ),
        )
        .when(expanded, |el| {
            el.child(v_flex().w_full().gap(Spacing::XS).children(
                view.observations.into_iter().map(|obs| {
                    let obs_id = obs.id;
                    let date_prefix = obs.observed_at.get(0..10).unwrap_or("");
                    let time_label = format_local_time_label(&obs.observed_at, local_offset);
                    v_flex()
                        .w_full()
                        .p(Spacing::SM)
                        .gap(Spacing::XS)
                        .rounded(Radius::SM)
                        .bg(Palette::canvas())
                        .border_1()
                        .border_color(Palette::border())
                        .child(
                            h_flex()
                                .w_full()
                                .justify_between()
                                .items_center()
                                .child(
                                    div()
                                        .text_size(FontSize::XS)
                                        .text_color(Palette::text_muted())
                                        .child(format!("{date_prefix} · {time_label}")),
                                )
                                .child(
                                    Button::new(SharedString::from(format!(
                                        "unfold-dup-{group_id}-{obs_id}"
                                    )))
                                    .xsmall()
                                    .ghost()
                                    .label("Un-fold")
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.remove_observation_from_collation_group(
                                            group_id, obs_id, cx,
                                        );
                                    })),
                                ),
                        )
                        .child(
                            div()
                                .text_size(FontSize::SM)
                                .text_color(Palette::text_secondary())
                                .child(obs.raw_text),
                        )
                }),
            ))
        })
        .into_any_element()
}
