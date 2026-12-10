use fieldnotes_core::{Observation, ObservationId, YearMonth};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{Icon, IconName, Sizable, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::state::McpSyncStatus;
use crate::theme::{FontSize, Palette, Radius, Spacing};
use crate::views::app_shell::AppShell;
use crate::views::components::{domain_tag_pills, evidence_metadata_row, pill_press_style};
use crate::views::report_studio::collation_cards::{
    render_duplicate_cluster_card, render_progression_card,
};

pub fn render_evidence_column(shell: &AppShell, cx: &mut Context<AppShell>) -> impl IntoElement {
    let selected_student = shell.state.selected_report_student().cloned();
    let evidence = shell.state.report_studio.student_evidence.clone();
    let collated = shell.state.report_studio.collated_evidence();
    let active_month = shell.state.active_month;
    let local_offset = shell.local_offset;
    let reduced_motion = shell.motion.reduced_motion;
    let mcp_sync = shell.state.mcp_sync.clone();

    v_flex()
        .flex_1()
        .min_w(px(300.0))
        .h_full()
        .min_h_0()
        .p(Spacing::MD)
        .gap(Spacing::MD)
        .rounded(Radius::LG)
        .bg(Palette::surface())
        .border_1()
        .border_color(Palette::border())
        .child(match selected_student {
            None => v_flex()
                .flex_1()
                .w_full()
                .gap(Spacing::MD)
                .child(
                    h_flex()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .child(
                            div()
                                .text_size(FontSize::SM)
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(Palette::text_primary())
                                .child("Evidence"),
                        )
                        .child(render_mcp_synced_pill(&mcp_sync, cx)),
                )
                .child(
                    v_flex().flex_1().items_center().justify_center().child(
                        div()
                            .text_size(FontSize::SM)
                            .text_color(Palette::text_muted())
                            .child("Select a Student to review monthly Observations & Quotes."),
                    ),
                )
                .into_any_element(),
            Some(student) => {
                let folded_count: usize = collated
                    .duplicate_clusters
                    .iter()
                    .map(|c| c.observations.len())
                    .sum();
                let active_count = evidence.len().saturating_sub(folded_count);
                let used_count = evidence.iter().filter(|o| o.used_in_report).count();
                let subtitle = if folded_count > 0 {
                    format!("{used_count} of {active_count} marked Used · {folded_count} folded")
                } else {
                    format!("{used_count} of {active_count} marked Used")
                };
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .gap(Spacing::MD)
                    .child(
                        h_flex()
                            .w_full()
                            .justify_between()
                            .items_center()
                            .child(
                                v_flex()
                                    .gap(px(2.0))
                                    .child(
                                        div()
                                            .text_size(FontSize::SM)
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(Palette::text_primary())
                                            .child(format!("Evidence · {}", student.full_name)),
                                    )
                                    .child(
                                        div()
                                            .text_size(FontSize::XS)
                                            .text_color(Palette::text_muted())
                                            .child(subtitle),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .gap(Spacing::XS)
                                    .items_center()
                                    .child(if student.pronouns.is_empty() {
                                        div().into_any_element()
                                    } else {
                                        div()
                                            .px(Spacing::SM)
                                            .py(px(2.0))
                                            .rounded(Radius::PILL)
                                            .bg(Palette::surface_subtle())
                                            .text_size(FontSize::XS)
                                            .text_color(Palette::text_secondary())
                                            .child(student.pronouns)
                                            .into_any_element()
                                    })
                                    .child(render_mcp_synced_pill(&mcp_sync, cx)),
                            ),
                    )
                    .child(
                        v_flex()
                            .id("report-studio-evidence-list")
                            .flex_1()
                            .min_h_0()
                            .w_full()
                            .gap(Spacing::SM)
                            .overflow_y_scrollbar()
                            .child(if evidence.is_empty() {
                                div()
                                    .py(Spacing::LG)
                                    .text_size(FontSize::SM)
                                    .text_color(Palette::text_muted())
                                    .child(format!(
                                        "No Observations for {} in {}.",
                                        student.short_name,
                                        active_month.display_label()
                                    ))
                                    .into_any_element()
                            } else {
                                v_flex()
                                    .w_full()
                                    .gap(Spacing::SM)
                                    .children(collated.progressions.into_iter().map(|prog| {
                                        render_progression_card(
                                            shell,
                                            prog,
                                            active_month,
                                            local_offset,
                                            cx,
                                        )
                                    }))
                                    .children(collated.standalone.into_iter().map(|obs| {
                                        render_evidence_card(
                                            obs,
                                            active_month,
                                            local_offset,
                                            reduced_motion,
                                            cx,
                                        )
                                    }))
                                    .children(collated.duplicate_clusters.into_iter().map(
                                        |cluster| {
                                            render_duplicate_cluster_card(
                                                shell,
                                                cluster,
                                                local_offset,
                                                cx,
                                            )
                                        },
                                    ))
                                    .into_any_element()
                            }),
                    )
                    .into_any_element()
            }
        })
}

fn render_mcp_synced_pill(
    sync_status: &McpSyncStatus,
    cx: &mut Context<AppShell>,
) -> impl IntoElement {
    let is_syncing = matches!(sync_status, McpSyncStatus::Syncing);
    let dot_color = if is_syncing {
        Palette::radar_low()
    } else {
        Palette::radar_good()
    };
    let label = sync_status.label();

    Button::new("mcp-synced-pill")
        .xsmall()
        .ghost()
        .child(
            h_flex()
                .gap(px(5.0))
                .items_center()
                .px(px(6.0))
                .py(px(2.0))
                .rounded(Radius::PILL)
                .bg(Palette::accent_soft())
                .child(div().size(px(6.0)).rounded(Radius::PILL).bg(dot_color))
                .child(
                    div()
                        .text_size(FontSize::XS)
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(Palette::accent())
                        .child(label),
                ),
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.reload_for_mcp_sync(cx);
        }))
}

pub(super) fn render_used_toggle_pill(
    id: SharedString,
    obs_id: ObservationId,
    is_used: bool,
    reduced_motion: bool,
    cx: &mut Context<AppShell>,
) -> impl IntoElement {
    let pressed_bg = if is_used {
        Palette::accent_soft_active()
    } else {
        Palette::surface_active()
    };
    let mut pill = h_flex()
        .id(id)
        .relative()
        .flex_shrink_0()
        .items_center()
        .gap(Spacing::XS)
        .px(Spacing::SM)
        .py(px(2.0))
        .rounded(Radius::PILL)
        .border_1()
        .cursor_pointer()
        .text_size(FontSize::XS)
        .font_weight(FontWeight::MEDIUM)
        .on_click(cx.listener(move |this, _, _, cx| {
            this.toggle_report_observation_used(obs_id, !is_used, cx);
        }));

    if is_used {
        pill = pill
            .bg(Palette::accent_soft())
            .border_color(Palette::accent())
            .text_color(Palette::accent())
            .hover(|s| {
                s.border_color(Palette::accent_hover())
                    .text_color(Palette::accent_hover())
            })
            .child(
                Icon::new(IconName::Check)
                    .xsmall()
                    .text_color(Palette::accent()),
            )
            .child("Used");
    } else {
        pill = pill
            .bg(Palette::surface())
            .border_color(Palette::border())
            .text_color(Palette::text_secondary())
            .hover(|s| {
                s.bg(Palette::surface_hover())
                    .border_color(Palette::border_strong())
            })
            .child("Mark Used");
    }

    pill.active(move |s| pill_press_style(s, pressed_bg, reduced_motion))
}

fn render_evidence_card(
    obs: Observation,
    active_month: YearMonth,
    local_offset: time::UtcOffset,
    reduced_motion: bool,
    cx: &mut Context<AppShell>,
) -> AnyElement {
    let obs_id = obs.id;
    let is_used = obs.used_in_report;

    let bg = if obs.is_quote {
        Palette::quote_bg()
    } else {
        Palette::canvas()
    };
    let border = if is_used {
        Palette::accent()
    } else if obs.is_quote {
        Palette::quote_border()
    } else {
        Palette::border()
    };

    v_flex()
        .w_full()
        .p(Spacing::MD)
        .gap(Spacing::SM)
        .rounded(Radius::MD)
        .bg(bg)
        .border_1()
        .border_color(border)
        .child(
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
                        .min_w_0()
                        .child(evidence_metadata_row(&obs, active_month, local_offset))
                        .when_some(obs.context_text, |row, ctx| {
                            row.child(
                                div()
                                    .text_size(FontSize::XS)
                                    .text_color(Palette::text_muted())
                                    .child(format!("· {ctx}")),
                            )
                        }),
                )
                .child(render_used_toggle_pill(
                    SharedString::from(format!("toggle-used-{obs_id}")),
                    obs_id,
                    is_used,
                    reduced_motion,
                    cx,
                )),
        )
        .child(
            div()
                .text_size(FontSize::SM)
                .line_height(relative(1.5))
                .text_color(Palette::text_primary())
                .child(obs.raw_text),
        )
        .when(!obs.domain_tags.is_empty(), |card| {
            card.child(domain_tag_pills(&obs.domain_tags))
        })
        .into_any_element()
}
