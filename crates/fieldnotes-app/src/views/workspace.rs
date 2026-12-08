use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Sizable, h_flex, v_flex};
use gpui_kit::*;

use crate::state::{AppMode, SettingsTab};
use crate::theme::{FontSize, Palette, Radius, Spacing, semantic_pill_colors};
use crate::views::app_shell::AppShell;
use crate::views::daily_log::render_daily_log;

pub fn render_workspace(shell: &AppShell, cx: &mut Context<AppShell>) -> impl IntoElement {
    let active_class = shell.state.active_class().cloned();
    let active_students: Vec<_> = shell.state.active_students().into_iter().cloned().collect();
    let month_label = shell.state.active_month.display_label();
    let target = shell.state.settings.coverage_radar_target;
    let mode = shell.state.mode;

    v_flex()
        .flex_1()
        .min_h_0()
        .w_full()
        .p(Spacing::XL)
        .gap(Spacing::LG)
        .bg(Palette::canvas())
        .child(match active_class {
            None => render_empty_class_card(cx).into_any_element(),
            Some(class) => v_flex()
                .flex_1()
                .min_h_0()
                .w_full()
                .gap(Spacing::LG)
                .child(
                    h_flex()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .child(
                            v_flex()
                                .gap(Spacing::XS)
                                .child(
                                    div()
                                        .text_size(FontSize::XL)
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(Palette::text_primary())
                                        .child(match mode {
                                            AppMode::DailyLog => {
                                                format!("Daily Log · {} ({month_label})", class.name)
                                            }
                                            AppMode::ReportStudio => format!(
                                                "Report Studio · {} ({month_label})",
                                                class.name
                                            ),
                                        }),
                                )
                                .child(
                                    div()
                                        .text_size(FontSize::SM)
                                        .text_color(Palette::text_muted())
                                        .child(format!(
                                            "{} active students · Coverage Radar target: {target} notes/month",
                                            active_students.len()
                                        )),
                                ),
                        )
                        .child(
                            Button::new("manage-roster-cta")
                                .primary()
                                .small()
                                .label("Manage Roster")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.open_settings(SettingsTab::Students, window, cx);
                                })),
                        ),
                )
                .child(match mode {
                    AppMode::DailyLog => render_daily_log(shell, cx).into_any_element(),
                    AppMode::ReportStudio => {
                        render_student_chips_card(&active_students, cx).into_any_element()
                    }
                })
                .into_any_element(),
        })
}

fn render_empty_class_card(cx: &mut Context<AppShell>) -> impl IntoElement {
    v_flex()
        .w_full()
        .max_w(px(520.0))
        .p(Spacing::XL)
        .gap(Spacing::MD)
        .rounded(Radius::LG)
        .bg(Palette::surface())
        .border_1()
        .border_color(Palette::border())
        .child(
            div()
                .text_size(FontSize::LG)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(Palette::text_primary())
                .child("Welcome to FieldNotes"),
        )
        .child(
            div()
                .text_size(FontSize::BASE)
                .text_color(Palette::text_secondary())
                .child("Create your first academic-year Class and add Students in Settings to start capturing classroom observations."),
        )
        .child(
            h_flex().child(
                Button::new("create-first-class-btn")
                    .primary()
                    .label("Create Class")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_settings(SettingsTab::Classes, window, cx);
                    })),
            ),
        )
}

fn render_student_chips_card(
    students: &[fieldnotes_core::Student],
    cx: &mut Context<AppShell>,
) -> impl IntoElement {
    v_flex()
        .w_full()
        .p(Spacing::LG)
        .gap(Spacing::MD)
        .rounded(Radius::LG)
        .bg(Palette::surface())
        .border_1()
        .border_color(Palette::border())
        .child(
            div()
                .text_size(FontSize::SM)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(Palette::text_secondary())
                .child("Class Roster"),
        )
        .child(if students.is_empty() {
            h_flex()
                .gap(Spacing::MD)
                .items_center()
                .child(
                    div()
                        .text_size(FontSize::SM)
                        .text_color(Palette::text_muted())
                        .child("No active students yet. Add students in Settings or import via fieldnotes-mcp."),
                )
                .child(
                    Button::new("add-students-empty-btn")
                        .ghost()
                        .small()
                        .label("Add Students")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_settings(SettingsTab::Students, window, cx);
                        })),
                )
                .into_any_element()
        } else {
            h_flex()
                .flex_wrap()
                .gap(Spacing::SM)
                .children(students.iter().map(|student| {
                    let (bg, fg) = semantic_pill_colors(&student.avatar_color);
                    let pronouns = if student.pronouns.is_empty() {
                        String::new()
                    } else {
                        format!(" · {}", student.pronouns)
                    };
                    h_flex()
                        .px(Spacing::MD)
                        .py(px(5.0))
                        .rounded(Radius::PILL)
                        .bg(bg)
                        .text_color(fg)
                        .text_size(FontSize::SM)
                        .font_weight(FontWeight::MEDIUM)
                        .child(format!("{}{pronouns}", student.short_name))
                }))
                .into_any_element()
        })
}
