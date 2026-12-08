use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::Input;
use gpui_kit::component::{Icon, IconName, Sizable, h_flex};
use gpui_kit::*;

use crate::state::{AppMode, SettingsTab};
use crate::theme::{FontSize, Palette, Radius, Spacing};
use crate::views::app_shell::AppShell;

pub fn render_top_bar(shell: &AppShell, cx: &mut Context<AppShell>) -> impl IntoElement {
    let active_classes = shell.state.active_classes();
    let active_class_label = shell
        .state
        .active_class()
        .map(|c| format!("{} · {}", c.name, c.academic_year))
        .unwrap_or_else(|| "No Active Class".to_owned());
    let has_multiple_classes = active_classes.len() > 1;
    let month_label = shell.state.active_month.display_label();
    let mode = shell.state.mode;

    h_flex()
        .w_full()
        .h(px(54.0))
        .px(Spacing::LG)
        .bg(Palette::surface())
        .border_b_1()
        .border_color(Palette::border())
        .justify_between()
        .items_center()
        .child(
            // Left: Class switcher & Month switcher
            h_flex()
                .gap(Spacing::MD)
                .items_center()
                .child(
                    div()
                        .text_size(FontSize::BASE)
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(Palette::text_primary())
                        .child("FieldNotes"),
                )
                .child(div().w(px(1.0)).h(px(18.0)).bg(Palette::border()))
                .child(
                    Button::new("class-switcher-btn")
                        .ghost()
                        .small()
                        .label(active_class_label)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            if has_multiple_classes {
                                this.cycle_active_class(cx);
                            } else {
                                this.open_settings(SettingsTab::Classes, window, cx);
                            }
                        })),
                )
                .child(
                    h_flex()
                        .gap(Spacing::XS)
                        .items_center()
                        .px(Spacing::XS)
                        .py(px(2.0))
                        .rounded(Radius::MD)
                        .bg(Palette::surface_subtle())
                        .child(
                            Button::new("month-prev-btn")
                                .ghost()
                                .xsmall()
                                .icon(Icon::new(IconName::ChevronLeft).xsmall())
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.prev_month(cx);
                                })),
                        )
                        .child(
                            div()
                                .px(Spacing::SM)
                                .text_size(FontSize::SM)
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(Palette::text_primary())
                                .child(month_label),
                        )
                        .child(
                            Button::new("month-next-btn")
                                .ghost()
                                .xsmall()
                                .icon(Icon::new(IconName::ChevronRight).xsmall())
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.next_month(cx);
                                })),
                        ),
                ),
        )
        .child(
            // Center: Two-mode segmented toggle (Daily Log / Report Studio)
            h_flex()
                .p(px(3.0))
                .gap(px(2.0))
                .rounded(Radius::MD)
                .bg(Palette::surface_subtle())
                .border_1()
                .border_color(Palette::border())
                .child(mode_segment(
                    "mode-daily-log",
                    "Daily Log",
                    mode == AppMode::DailyLog,
                    AppMode::DailyLog,
                    cx,
                ))
                .child(mode_segment(
                    "mode-report-studio",
                    "Report Studio",
                    mode == AppMode::ReportStudio,
                    AppMode::ReportStudio,
                    cx,
                )),
        )
        .child(
            // Right: Full-Class search (⌘F), + Quick Note (⌘K), and Settings / Roster trigger
            h_flex()
                .gap(Spacing::SM)
                .items_center()
                .child(
                    div()
                        .w(px(220.0))
                        .child(Input::new(&shell.search_input).small().cleanable(true)),
                )
                .child(
                    Button::new("quick-note-btn")
                        .primary()
                        .small()
                        .label("+ Quick Note  ⌘K")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_quick_capture_modal(window, cx);
                        })),
                )
                .child(
                    Button::new("open-settings-btn")
                        .ghost()
                        .small()
                        .icon(Icon::new(IconName::Settings).small())
                        .label("Settings")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_settings(SettingsTab::Classes, window, cx);
                        })),
                ),
        )
}

fn mode_segment(
    id: &'static str,
    label: &'static str,
    active: bool,
    target: AppMode,
    cx: &mut Context<AppShell>,
) -> impl IntoElement {
    let mut el = div()
        .id(id)
        .px(Spacing::MD)
        .py(px(5.0))
        .rounded(Radius::SM)
        .cursor_pointer()
        .text_size(FontSize::SM)
        .font_weight(if active {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        })
        .on_click(cx.listener(move |this, _, window, cx| {
            this.state.set_mode(target);
            if target == AppMode::ReportStudio {
                let text = this.state.report_studio.draft_text.clone();
                this.sync_report_editor_value(text, window, cx);
                this.load_selected_report_student_data(cx);
            }
            cx.notify();
        }));

    if active {
        el = el
            .bg(Palette::surface())
            .text_color(Palette::text_primary())
            .shadow_xs();
    } else {
        el = el.text_color(Palette::text_secondary());
    }

    el.child(label)
}
