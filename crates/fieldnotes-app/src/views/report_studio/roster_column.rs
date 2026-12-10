use fieldnotes_core::ReportStatus;
use gpui_kit::component::input::Input;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{Sizable, h_flex, v_flex};
use gpui_kit::*;

use crate::theme::{FontSize, Palette, Radius, Spacing, semantic_pill_colors};
use crate::views::app_shell::AppShell;

pub fn render_roster_column(shell: &AppShell, cx: &mut Context<AppShell>) -> impl IntoElement {
    let (done_count, total_count) = shell.state.report_studio_progress();
    let motion_now = shell.motion_frame_now;
    let animated_ratio = shell.motion.report_progress_ratio(motion_now);
    let is_complete = total_count > 0 && done_count == total_count;
    let completion_pulse = shell.motion.completion_pulse_intensity(motion_now);
    let selected_student_id = shell.state.report_studio.selected_student_id;
    let filtered: Vec<_> = shell
        .state
        .filtered_report_roster()
        .into_iter()
        .cloned()
        .collect();

    v_flex()
        .w(px(268.0))
        .flex_shrink_0()
        .h_full()
        .min_h_0()
        .p(Spacing::MD)
        .gap(Spacing::MD)
        .rounded(Radius::LG)
        .bg(Palette::surface())
        .border_1()
        .border_color(Palette::border())
        .child(
            v_flex()
                .w_full()
                .gap(Spacing::XS)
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
                                .child("Class Progress"),
                        )
                        .child({
                            let mut badge = div()
                                .py(px(1.0))
                                .rounded(Radius::PILL)
                                .border_1()
                                .text_size(FontSize::XS)
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(Palette::accent())
                                .child(format!("{done_count} / {total_count} Done"));
                            if is_complete {
                                let (pill_bg, pill_border) =
                                    Palette::completion_pill_colors(completion_pulse);
                                badge = badge.px(px(7.0)).bg(pill_bg).border_color(pill_border);
                            } else {
                                badge = badge.border_color(Palette::transparent());
                            }
                            badge
                        }),
                )
                .child(
                    div()
                        .w_full()
                        .h(px(6.0))
                        .rounded(Radius::PILL)
                        .bg(Palette::surface_subtle())
                        .overflow_hidden()
                        .child(
                            div()
                                .h_full()
                                .w(relative(animated_ratio))
                                .rounded(Radius::PILL)
                                .bg(Palette::accent()),
                        ),
                ),
        )
        .child(
            div().w_full().child(
                Input::new(&shell.report_studio_search_input)
                    .small()
                    .cleanable(true),
            ),
        )
        .child(
            v_flex()
                .id("report-studio-roster-list")
                .flex_1()
                .min_h_0()
                .w_full()
                .gap(px(4.0))
                .overflow_y_scrollbar()
                .child(if filtered.is_empty() {
                    let empty_message = if shell.state.report_roster.is_empty() {
                        "No active Students in this Class yet."
                    } else {
                        "No Students match this filter."
                    };
                    div()
                        .py(Spacing::MD)
                        .text_size(FontSize::XS)
                        .text_color(Palette::text_muted())
                        .child(empty_message)
                        .into_any_element()
                } else {
                    v_flex()
                        .w_full()
                        .gap(px(4.0))
                        .children(filtered.into_iter().map(|entry| {
                            let student_id = entry.student.id;
                            let is_selected = selected_student_id == Some(student_id);
                            let (avatar_bg, avatar_fg) =
                                semantic_pill_colors(&entry.student.avatar_color);
                            let initial = entry
                                .student
                                .short_name
                                .chars()
                                .next()
                                .unwrap_or('?')
                                .to_uppercase()
                                .to_string();

                            let (status_bg, status_fg) = match entry.report_status {
                                ReportStatus::Done => (Palette::accent_soft(), Palette::accent()),
                                ReportStatus::Draft => {
                                    (Palette::milestone_bg(), Palette::milestone_fg())
                                }
                                ReportStatus::Todo => {
                                    (Palette::surface_subtle(), Palette::text_muted())
                                }
                            };

                            let mut row = h_flex()
                                .id(SharedString::from(format!(
                                    "report-roster-student-{student_id}"
                                )))
                                .w_full()
                                .px(Spacing::SM)
                                .py(px(7.0))
                                .rounded(Radius::MD)
                                .cursor_pointer()
                                .justify_between()
                                .items_center()
                                .border_1()
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.select_report_studio_student(student_id, window, cx);
                                }));

                            if is_selected {
                                row = row
                                    .bg(Palette::accent_soft())
                                    .border_color(Palette::accent())
                                    .hover(|s| s.bg(Palette::accent_soft()));
                            } else {
                                row = row
                                    .bg(Palette::surface())
                                    .border_color(Palette::surface())
                                    .hover(|s| s.bg(Palette::surface_hover()));
                            }

                            row.child(
                                h_flex()
                                    .gap(Spacing::SM)
                                    .items_center()
                                    .child(
                                        div()
                                            .w(px(24.0))
                                            .h(px(24.0))
                                            .rounded(Radius::PILL)
                                            .bg(avatar_bg)
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .text_size(FontSize::XS)
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(avatar_fg)
                                            .child(initial),
                                    )
                                    .child(
                                        v_flex()
                                            .child(
                                                div()
                                                    .text_size(FontSize::SM)
                                                    .font_weight(if is_selected {
                                                        FontWeight::SEMIBOLD
                                                    } else {
                                                        FontWeight::MEDIUM
                                                    })
                                                    .text_color(Palette::text_primary())
                                                    .child(entry.student.short_name),
                                            )
                                            .child(
                                                div()
                                                    .text_size(FontSize::XS)
                                                    .text_color(Palette::text_muted())
                                                    .child(if entry.observation_count == 1 {
                                                        "1 note".to_owned()
                                                    } else {
                                                        format!("{} notes", entry.observation_count)
                                                    }),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .px(px(7.0))
                                    .py(px(2.0))
                                    .rounded(Radius::PILL)
                                    .bg(status_bg)
                                    .text_color(status_fg)
                                    .text_size(FontSize::XS)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(entry.report_status.display_label()),
                            )
                        }))
                        .into_any_element()
                }),
        )
}
