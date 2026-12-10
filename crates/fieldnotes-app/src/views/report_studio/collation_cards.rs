use fieldnotes_core::{GroupId, Observation, YearMonth};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::Input;
use gpui_kit::component::{Sizable, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::state::{CollatedGroupView, format_local_date_time_label};
use crate::theme::{FontSize, Palette, Radius, Spacing};
use crate::views::app_shell::AppShell;
use crate::views::components::{domain_tag_pills, evidence_metadata_row};
use crate::views::report_studio::evidence_column::render_used_toggle_pill;

const DUPLICATE_CLUSTER_ESTIMATED_ROW_HEIGHT: f32 = 120.0;
const DUPLICATE_CLUSTER_VISIBLE_EPSILON: f32 = 0.001;
const DUPLICATE_CLUSTER_SETTLED_EPSILON: f32 = 0.999;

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
    let reduced_motion = shell.motion.reduced_motion;
    let group_for_edit = group.clone();

    v_flex()
        .w_full()
        .p(Spacing::MD)
        .gap(Spacing::SM)
        .rounded(Radius::MD)
        .bg(Palette::canvas())
        .border_1()
        .border_color(Palette::border_strong())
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
                                .bg(Palette::accent_soft())
                                .text_size(FontSize::XS)
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(Palette::accent())
                                .child("Progression"),
                        )
                        .child(
                            div()
                                .text_size(FontSize::XS)
                                .text_color(Palette::text_secondary())
                                .child(if obs_count == 1 {
                                    "1 observation".to_owned()
                                } else {
                                    format!("{obs_count} observations")
                                }),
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
                .line_height(relative(1.5))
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
        .child(
            v_flex()
                .w_full()
                .gap(Spacing::SM)
                .children(view.observations.into_iter().map(|obs| {
                    render_progression_member(
                        obs,
                        group_id,
                        active_month,
                        local_offset,
                        reduced_motion,
                        cx,
                    )
                })),
        )
        .into_any_element()
}

fn render_progression_member(
    obs: Observation,
    group_id: GroupId,
    active_month: YearMonth,
    local_offset: time::UtcOffset,
    reduced_motion: bool,
    cx: &mut Context<AppShell>,
) -> AnyElement {
    let obs_id = obs.id;
    let is_used = obs.used_in_report;

    div()
        .w_full()
        .pt(Spacing::SM)
        .border_t_1()
        .border_color(Palette::border())
        .child(
            v_flex()
                .w_full()
                .gap(Spacing::XS)
                .when(obs.is_quote, |el| {
                    el.p(Spacing::SM)
                        .rounded(Radius::SM)
                        .bg(Palette::quote_bg())
                })
                .child(
                    h_flex()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .gap(Spacing::SM)
                        .child(evidence_metadata_row(&obs, active_month, local_offset))
                        .child(
                            h_flex()
                                .flex_shrink_0()
                                .gap(Spacing::XS)
                                .items_center()
                                .child(render_used_toggle_pill(
                                    SharedString::from(format!(
                                        "prog-toggle-used-{group_id}-{obs_id}"
                                    )),
                                    obs_id,
                                    is_used,
                                    reduced_motion,
                                    cx,
                                ))
                                .child(
                                    Button::new(SharedString::from(format!(
                                        "prog-remove-{group_id}-{obs_id}"
                                    )))
                                    .xsmall()
                                    .ghost()
                                    .label("Remove")
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.remove_observation_from_collation_group(
                                            group_id, obs_id, cx,
                                        );
                                    })),
                                ),
                        ),
                )
                .child(
                    div()
                        .text_size(FontSize::SM)
                        .line_height(relative(1.5))
                        .text_color(Palette::text_primary())
                        .child(obs.raw_text),
                )
                .when(!obs.domain_tags.is_empty(), |row| {
                    row.child(domain_tag_pills(&obs.domain_tags))
                }),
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
    let progress = shell
        .motion
        .duplicate_cluster_progress(group_id, expanded, shell.motion_frame_now)
        .clamp(0.0, 1.0);
    let reduced_motion = shell.motion.reduced_motion;
    let show_body = expanded || progress > DUPLICATE_CLUSTER_VISIBLE_EPSILON;
    let count = view.observations.len();
    let animated_max_h = (count.max(1) as f32 * DUPLICATE_CLUSTER_ESTIMATED_ROW_HEIGHT) * progress;
    let label = if count == 1 {
        "1 folded duplicate".to_owned()
    } else {
        format!("{count} folded duplicates")
    };

    v_flex()
        .w_full()
        .p(Spacing::SM)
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
        .when(show_body, |el| {
            // Clip vertically only while unfolding/collapsing; release `max_h` once settled
            // open (or under reduced motion) so arbitrarily tall observations never clip.
            el.child(
                div()
                    .w_full()
                    .opacity(progress)
                    .when(
                        !reduced_motion && progress < DUPLICATE_CLUSTER_SETTLED_EPSILON,
                        |wrap| wrap.overflow_hidden().max_h(px(animated_max_h)),
                    )
                    .child(v_flex().w_full().pt(Spacing::SM).gap(Spacing::SM).children(
                        view.observations.into_iter().map(|obs| {
                            render_duplicate_cluster_member(
                                obs,
                                group_id,
                                expanded,
                                local_offset,
                                cx,
                            )
                        }),
                    )),
            )
        })
        .into_any_element()
}

fn render_duplicate_cluster_member(
    obs: Observation,
    group_id: GroupId,
    interactive: bool,
    local_offset: time::UtcOffset,
    cx: &mut Context<AppShell>,
) -> AnyElement {
    let obs_id = obs.id;
    let timestamp_label = format_local_date_time_label(&obs.observed_at, local_offset);

    v_flex()
        .w_full()
        .pt(Spacing::SM)
        .gap(Spacing::XS)
        .border_t_1()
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
                        .child(timestamp_label),
                )
                .child(
                    Button::new(SharedString::from(format!(
                        "unfold-dup-{group_id}-{obs_id}"
                    )))
                    .xsmall()
                    .ghost()
                    .label("Un-fold")
                    .when(interactive, |btn| {
                        btn.on_click(cx.listener(move |this, _, _, cx| {
                            this.remove_observation_from_collation_group(group_id, obs_id, cx);
                        }))
                    }),
                ),
        )
        .child(
            div()
                .text_size(FontSize::SM)
                .line_height(relative(1.5))
                .text_color(Palette::text_secondary())
                .child(obs.raw_text),
        )
        .into_any_element()
}
