use fieldnotes_core::{Observation, YearMonth};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{Sizable, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::state::{McpSyncStatus, format_local_time_label};
use crate::theme::{FontSize, Palette, Radius, Spacing, semantic_pill_colors};
use crate::views::app_shell::AppShell;
use crate::views::report_studio::collation_cards::{
    render_duplicate_cluster_card, render_progression_card,
};

pub fn render_evidence_column(shell: &AppShell, cx: &mut Context<AppShell>) -> impl IntoElement {
    let selected_student = shell.state.selected_report_student().cloned();
    let evidence = shell.state.report_studio.student_evidence.clone();
    let collated = shell.state.report_studio.collated_evidence();
    let active_month = shell.state.active_month;
    let local_offset = shell.local_offset;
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
                    format!("{used_count} of {active_count} marked Used ✓ · {folded_count} folded")
                } else {
                    format!("{used_count} of {active_count} marked Used ✓")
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
                                        render_evidence_card(obs, active_month, local_offset, cx)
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

fn render_evidence_card(
    obs: Observation,
    active_month: YearMonth,
    local_offset: time::UtcOffset,
    cx: &mut Context<AppShell>,
) -> AnyElement {
    let obs_id = obs.id;
    let is_used = obs.used_in_report;
    let is_rollover = !obs.observed_at.starts_with(&active_month.to_string());
    let date_prefix = obs.observed_at.get(0..10).unwrap_or("");
    let time_label = format_local_time_label(&obs.observed_at, local_offset);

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
                    Button::new(SharedString::from(format!("toggle-used-{obs_id}")))
                        .xsmall()
                        .when_else(is_used, |btn| btn.primary(), |btn| btn.ghost())
                        .label(if is_used { "Used ✓" } else { "Mark Used" })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.toggle_report_observation_used(obs_id, !is_used, cx);
                        })),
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
                .children(obs.context_text.into_iter().map(|ctx| {
                    div()
                        .text_size(FontSize::XS)
                        .text_color(Palette::text_muted())
                        .child(format!("📍 {ctx}"))
                }))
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
