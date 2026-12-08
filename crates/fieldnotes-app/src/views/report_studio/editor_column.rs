use fieldnotes_core::ReportStatus;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::Textarea;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{Sizable, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::theme::{FontSize, Palette, Radius, Spacing};
use crate::views::app_shell::AppShell;

pub fn render_editor_column(shell: &AppShell, cx: &mut Context<AppShell>) -> impl IntoElement {
    let selected_student = shell.state.selected_report_student().cloned();
    let current_report = shell.state.selected_report().cloned();
    let status = current_report
        .as_ref()
        .map_or(ReportStatus::Todo, |r| r.status);
    let is_done = status == ReportStatus::Done;
    let word_count = shell.state.report_studio.word_count();
    let auto_save_label = shell.state.report_studio.auto_save_status.label();
    let compare_prev = shell.state.report_studio.compare_prev_month;
    let prev_month_label = shell.state.active_month.prev().display_label();
    let prev_report = shell.state.report_studio.previous_report.clone();
    let copied_feedback = shell.state.report_studio.copied_feedback;

    v_flex()
        .flex_1()
        .min_w(px(360.0))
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
                .items_center()
                .justify_center()
                .child(
                    div()
                        .text_size(FontSize::SM)
                        .text_color(Palette::text_muted())
                        .child("Select a Student to draft or review their monthly Report."),
                )
                .into_any_element(),
            Some(student) => v_flex()
                .flex_1()
                .min_h_0()
                .w_full()
                .gap(Spacing::MD)
                .child(
                    // Header: Student name, status pill, Compare Prev Month toggle, Mark Done toggle
                    h_flex()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .gap(Spacing::SM)
                        .child(
                            h_flex()
                                .gap(Spacing::SM)
                                .items_center()
                                .child(
                                    div()
                                        .text_size(FontSize::BASE)
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(Palette::text_primary())
                                        .child(format!("{}'s Report", student.short_name)),
                                )
                                .child(
                                    div()
                                        .px(px(8.0))
                                        .py(px(2.0))
                                        .rounded(Radius::PILL)
                                        .bg(if is_done {
                                            Palette::accent_soft()
                                        } else {
                                            Palette::surface_subtle()
                                        })
                                        .text_color(if is_done {
                                            Palette::accent()
                                        } else {
                                            Palette::text_secondary()
                                        })
                                        .text_size(FontSize::XS)
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(status.display_label()),
                                ),
                        )
                        .child(
                            h_flex()
                                .gap(Spacing::XS)
                                .items_center()
                                .child(
                                    Button::new("compare-prev-month-btn")
                                        .xsmall()
                                        .when_else(
                                            compare_prev,
                                            |btn| btn.primary(),
                                            |btn| btn.ghost(),
                                        )
                                        .label("Compare Prev Month")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.state.report_studio.toggle_compare_prev_month();
                                            cx.notify();
                                        })),
                                )
                                .child(
                                    Button::new("mark-report-done-btn")
                                        .xsmall()
                                        .when_else(is_done, |btn| btn.ghost(), |btn| btn.primary())
                                        .label(if is_done {
                                            "Reopen Draft"
                                        } else {
                                            "Mark Done ✓"
                                        })
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            let next = if is_done {
                                                ReportStatus::Draft
                                            } else {
                                                ReportStatus::Done
                                            };
                                            this.set_selected_report_status(next, cx);
                                        })),
                                ),
                        ),
                )
                .child(if compare_prev {
                    // Read-only previous month comparison panel
                    v_flex()
                        .id("prev-month-report-panel")
                        .w_full()
                        .max_h(px(160.0))
                        .p(Spacing::MD)
                        .gap(Spacing::XS)
                        .rounded(Radius::MD)
                        .bg(Palette::surface_subtle())
                        .border_1()
                        .border_color(Palette::border())
                        .overflow_y_scrollbar()
                        .child(
                            h_flex()
                                .w_full()
                                .justify_between()
                                .items_center()
                                .child(
                                    div()
                                        .text_size(FontSize::XS)
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(Palette::text_secondary())
                                        .child(format!(
                                            "Previous Month · {prev_month_label} (Read-only)"
                                        )),
                                )
                                .child(if let Some(prev) = &prev_report {
                                    div()
                                        .text_size(FontSize::XS)
                                        .text_color(Palette::text_muted())
                                        .child(prev.status.display_label())
                                        .into_any_element()
                                } else {
                                    div().into_any_element()
                                }),
                        )
                        .child(
                            div()
                                .text_size(FontSize::SM)
                                .text_color(Palette::text_secondary())
                                .child(
                                    prev_report
                                        .as_ref()
                                        .map(|r| r.draft_text.clone())
                                        .filter(|t| !t.trim().is_empty())
                                        .unwrap_or_else(|| {
                                            format!("No Report recorded for {prev_month_label}.")
                                        }),
                                ),
                        )
                        .into_any_element()
                } else {
                    div().into_any_element()
                })
                .child(
                    // Single-narrative Report editor
                    v_flex()
                        .flex_1()
                        .min_h_0()
                        .w_full()
                        .child(Textarea::new(&shell.report_editor_input)),
                )
                .child(
                    // Footer: live word count, auto-save status, Copy for School Template
                    h_flex()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .pt(Spacing::XS)
                        .border_t_1()
                        .border_color(Palette::border())
                        .child(
                            h_flex()
                                .gap(Spacing::MD)
                                .items_center()
                                .child(
                                    div()
                                        .text_size(FontSize::XS)
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(Palette::text_secondary())
                                        .child(format!(
                                            "{word_count} {}",
                                            if word_count == 1 { "word" } else { "words" }
                                        )),
                                )
                                .child(
                                    div()
                                        .text_size(FontSize::XS)
                                        .text_color(Palette::text_muted())
                                        .child(auto_save_label),
                                ),
                        )
                        .child(
                            Button::new("copy-school-template-btn")
                                .primary()
                                .small()
                                .label(if copied_feedback {
                                    "Copied ✓"
                                } else {
                                    "Copy for School Template"
                                })
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.copy_report_for_school_template(cx);
                                })),
                        ),
                )
                .into_any_element(),
        })
}
