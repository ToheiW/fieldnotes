use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Sizable, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::state::{AppMode, SettingsTab};
use crate::theme::{FontSize, Palette, Radius, Spacing};
use crate::views::app_shell::AppShell;
use crate::views::components::error_banner;
use crate::views::daily_log::render_daily_log;
use crate::views::report_studio::render_report_studio;

pub fn render_workspace(shell: &AppShell, cx: &mut Context<AppShell>) -> impl IntoElement {
    let active_class = shell.state.active_class().cloned();
    let active_students: Vec<_> = shell.state.active_students().into_iter().cloned().collect();
    let month_label = shell.state.active_month.display_label();
    let target = shell.state.settings.coverage_radar_target;
    let mode = shell.state.mode;
    let global_error = if shell.state.settings_open {
        None
    } else {
        shell.state.status_error.clone()
    };

    v_flex()
        .flex_1()
        .min_h_0()
        .w_full()
        .p(Spacing::XL)
        .gap(Spacing::LG)
        .bg(Palette::canvas())
        .when_some(global_error, |this, err| {
            this.child(error_banner("workspace-dismiss-error", err, cx))
        })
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
                    AppMode::ReportStudio => render_report_studio(shell, cx).into_any_element(),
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
