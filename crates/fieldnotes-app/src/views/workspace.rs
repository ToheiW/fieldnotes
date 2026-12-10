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
    let initial_loaded = shell.state.initial_loaded;
    let active_class_name = shell.state.active_class().map(|c| c.name.clone());
    let has_active_students = !shell.state.active_students().is_empty();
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
        .px(Spacing::XL)
        .py(Spacing::LG)
        .gap(Spacing::MD)
        .bg(Palette::canvas())
        .when_some(global_error, |this, err| {
            this.child(error_banner("workspace-dismiss-error", err, cx))
        })
        .child(if !initial_loaded {
            render_loading_placeholder().into_any_element()
        } else {
            match active_class_name {
                None => render_empty_class_card(cx).into_any_element(),
                Some(class_name) => v_flex()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .gap(Spacing::MD)
                    .when(!has_active_students, |this| {
                        this.child(render_empty_students_strip(class_name, cx))
                    })
                    .child(match mode {
                        AppMode::DailyLog => render_daily_log(shell, cx).into_any_element(),
                        AppMode::ReportStudio => render_report_studio(shell, cx).into_any_element(),
                    })
                    .into_any_element(),
            }
        })
}

fn render_loading_placeholder() -> impl IntoElement {
    v_flex()
        .flex_1()
        .w_full()
        .items_center()
        .justify_center()
        .child(
            div()
                .text_size(FontSize::SM)
                .text_color(Palette::text_muted())
                .child("Loading workspace…"),
        )
}

fn render_empty_students_strip(class_name: String, cx: &mut Context<AppShell>) -> impl IntoElement {
    h_flex()
        .w_full()
        .px(Spacing::MD)
        .py(Spacing::SM)
        .gap(Spacing::MD)
        .rounded(Radius::MD)
        .bg(Palette::surface())
        .border_1()
        .border_color(Palette::border())
        .justify_between()
        .items_center()
        .child(
            div()
                .flex_1()
                .text_size(FontSize::SM)
                .text_color(Palette::text_secondary())
                .child(format!(
                    "No active Students in {class_name} yet. Add your class roster to enable @mentions and Coverage Radar."
                )),
        )
        .child(
            Button::new("add-students-cta")
                .small()
                .label("Add Students")
                .on_click(cx.listener(|this, _, window, cx| {
                    this.open_settings(SettingsTab::Students, window, cx);
                })),
        )
}

fn render_empty_class_card(cx: &mut Context<AppShell>) -> impl IntoElement {
    v_flex()
        .flex_1()
        .w_full()
        .items_center()
        .justify_center()
        .child(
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
                ),
        )
}
