use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::Input;
use gpui_kit::component::{Disableable, Icon, IconName, Sizable, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::state::{AppMode, SettingsTab};
use crate::theme::{FontSize, Palette, Radius, Spacing};
use crate::views::app_shell::AppShell;

const CLASS_MENU_TOP_REST: f32 = 50.0;
const CLASS_MENU_DROP_OFFSET: f32 = 6.0;

pub fn render_top_bar(shell: &AppShell, cx: &mut Context<AppShell>) -> impl IntoElement {
    let initial_loaded = shell.state.initial_loaded;
    let active_class = shell.state.active_class();
    let has_active_class = active_class.is_some();
    let active_class_label = active_class
        .map(|c| format!("{} · {}", c.name, c.academic_year))
        .unwrap_or_else(|| "No Active Class".to_owned());
    let class_menu_open = shell.state.class_menu_open;
    let class_menu_progress = shell
        .motion
        .class_menu_progress(shell.motion_frame_now)
        .clamp(0.0, 1.0);
    let reduced_motion = shell.motion.reduced_motion;
    let month_label = shell.state.active_month.display_label();
    let is_other_month = shell.state.active_month != shell.state.current_month;
    let mode = shell.state.mode;
    let unresolved_inbox = shell.state.unresolved_inbox_count();
    let daily_log_badge =
        (mode == AppMode::ReportStudio && unresolved_inbox > 0).then_some(unresolved_inbox);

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
            // Left: App title, Class switcher, and Month switcher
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
                .child(if initial_loaded {
                    render_class_switcher_trigger(
                        active_class_label,
                        has_active_class,
                        class_menu_open,
                        class_menu_progress,
                        reduced_motion,
                        cx,
                    )
                    .into_any_element()
                } else {
                    div()
                        .px(Spacing::SM)
                        .text_size(FontSize::SM)
                        .text_color(Palette::text_muted())
                        .child("Loading…")
                        .into_any_element()
                })
                .child(
                    h_flex()
                        .gap(Spacing::XS)
                        .items_center()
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
                                    h_flex()
                                        .min_w(px(90.0))
                                        .px(Spacing::SM)
                                        .justify_center()
                                        .items_center()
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
                        )
                        .when(is_other_month, |this| {
                            this.child(
                                Button::new("month-today-btn")
                                    .ghost()
                                    .xsmall()
                                    .label("Today")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.jump_to_current_month(cx);
                                    })),
                            )
                        }),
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
                    daily_log_badge,
                    cx,
                ))
                .child(mode_segment(
                    "mode-report-studio",
                    "Report Studio",
                    mode == AppMode::ReportStudio,
                    AppMode::ReportStudio,
                    None,
                    cx,
                )),
        )
        .child(
            // Right: Full-Class search (⌘F), + Quick Note (⌘K), and Settings trigger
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
                        .disabled(!has_active_class)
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

fn render_class_switcher_trigger(
    label: String,
    has_active_class: bool,
    open: bool,
    progress: f32,
    reduced_motion: bool,
    cx: &mut Context<AppShell>,
) -> impl IntoElement {
    let chevron = if reduced_motion {
        Icon::new(if open {
            IconName::ChevronUp
        } else {
            IconName::ChevronDown
        })
        .xsmall()
        .text_color(Palette::text_muted())
    } else {
        Icon::new(IconName::ChevronDown)
            .xsmall()
            .text_color(Palette::text_muted())
            .rotate(radians(std::f32::consts::PI * progress.clamp(0.0, 1.0)))
    };

    h_flex()
        .id("class-switcher-btn")
        .px(Spacing::SM)
        .py(px(5.0))
        .gap(Spacing::XS)
        .rounded(Radius::SM)
        .items_center()
        .cursor_pointer()
        .border_1()
        .bg(if open {
            Palette::surface_subtle()
        } else {
            Palette::transparent()
        })
        .border_color(if open {
            Palette::border()
        } else {
            Palette::transparent()
        })
        .hover(|s| s.bg(Palette::surface_hover()))
        .on_click(cx.listener(|this, _, _, cx| {
            this.state.toggle_class_menu();
            cx.notify();
        }))
        .child(
            div()
                .text_size(FontSize::SM)
                .font_weight(FontWeight::MEDIUM)
                .text_color(if has_active_class {
                    Palette::text_primary()
                } else {
                    Palette::text_secondary()
                })
                .child(label),
        )
        .child(chevron)
}

/// Top-level positioned dropdown overlay for switching active Classes without clipping.
pub fn render_class_switcher_menu(
    shell: &AppShell,
    progress: f32,
    reduced_motion: bool,
    cx: &mut Context<AppShell>,
) -> impl IntoElement {
    let is_open = shell.state.class_menu_open;
    let progress = progress.clamp(0.0, 1.0);
    let top_px = if reduced_motion {
        CLASS_MENU_TOP_REST
    } else {
        CLASS_MENU_TOP_REST - CLASS_MENU_DROP_OFFSET * (1.0 - progress)
    };
    let active_class_id = shell.state.active_class_id;
    let active_classes: Vec<_> = shell.state.active_classes().into_iter().cloned().collect();

    div()
        .absolute()
        .inset_0()
        .child(
            div()
                .id("class-switcher-backdrop")
                .absolute()
                .inset_0()
                .when(is_open, |this| {
                    this.on_click(cx.listener(|this, _, _, cx| {
                        this.state.close_class_menu();
                        cx.notify();
                    }))
                }),
        )
        .child(
            v_flex()
                .id("class-switcher-menu")
                .absolute()
                .top(px(top_px))
                .left(px(112.0))
                .w(px(240.0))
                .p(Spacing::XS)
                .gap(px(2.0))
                .rounded(Radius::MD)
                .bg(Palette::surface())
                .border_1()
                .border_color(Palette::border_strong())
                .shadow_lg()
                .opacity(progress)
                .when(is_open, |this| {
                    this.on_mouse_down(MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                })
                .when(active_classes.is_empty(), |menu| {
                    menu.child(
                        div()
                            .px(Spacing::SM)
                            .py(Spacing::XS)
                            .text_size(FontSize::XS)
                            .text_color(Palette::text_muted())
                            .child("No active Classes yet"),
                    )
                })
                .children(active_classes.into_iter().map(|class| {
                    let class_id = class.id;
                    let is_current = active_class_id == Some(class_id);
                    h_flex()
                        .id(SharedString::from(format!(
                            "class-menu-item-{}",
                            class_id.0
                        )))
                        .w_full()
                        .px(Spacing::SM)
                        .py(px(6.0))
                        .gap(Spacing::SM)
                        .rounded(Radius::SM)
                        .items_center()
                        .justify_between()
                        .cursor_pointer()
                        .when(is_current, |row| row.bg(Palette::accent_soft()))
                        .hover(move |s| {
                            if is_current {
                                s.bg(Palette::accent_soft())
                            } else {
                                s.bg(Palette::surface_hover())
                            }
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.switch_class(class_id, cx);
                        }))
                        .child(
                            h_flex()
                                .gap(Spacing::XS)
                                .items_center()
                                .child(
                                    div()
                                        .text_size(FontSize::SM)
                                        .font_weight(if is_current {
                                            FontWeight::SEMIBOLD
                                        } else {
                                            FontWeight::MEDIUM
                                        })
                                        .text_color(Palette::text_primary())
                                        .child(class.name),
                                )
                                .child(
                                    div()
                                        .text_size(FontSize::XS)
                                        .text_color(Palette::text_muted())
                                        .child(class.academic_year),
                                ),
                        )
                        .child(h_flex().w(px(16.0)).justify_end().items_center().when(
                            is_current,
                            |slot| {
                                slot.child(
                                    Icon::new(IconName::Check)
                                        .xsmall()
                                        .text_color(Palette::accent()),
                                )
                            },
                        ))
                }))
                .child(
                    div()
                        .w_full()
                        .h(px(1.0))
                        .my(Spacing::XS)
                        .bg(Palette::border()),
                )
                .child(
                    h_flex()
                        .id("class-menu-manage")
                        .w_full()
                        .px(Spacing::SM)
                        .py(px(6.0))
                        .gap(Spacing::SM)
                        .rounded(Radius::SM)
                        .items_center()
                        .cursor_pointer()
                        .hover(|s| s.bg(Palette::surface_hover()))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_settings(SettingsTab::Classes, window, cx);
                        }))
                        .child(
                            Icon::new(IconName::Settings)
                                .xsmall()
                                .text_color(Palette::text_secondary()),
                        )
                        .child(
                            div()
                                .text_size(FontSize::SM)
                                .text_color(Palette::text_secondary())
                                .child("Manage Classes…"),
                        ),
                ),
        )
}

fn mode_segment(
    id: &'static str,
    label: &'static str,
    active: bool,
    target: AppMode,
    badge_count: Option<usize>,
    cx: &mut Context<AppShell>,
) -> impl IntoElement {
    let mut el = h_flex()
        .id(id)
        .px(Spacing::MD)
        .py(px(5.0))
        .gap(Spacing::XS)
        .items_center()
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
        el = el.text_color(Palette::text_secondary()).hover(|s| {
            s.bg(Palette::surface_hover())
                .text_color(Palette::text_primary())
        });
    }

    el.child(label).when_some(badge_count, |this, count| {
        this.child(
            div()
                .px(px(5.0))
                .py(px(1.0))
                .rounded(Radius::PILL)
                .bg(Palette::accent_soft())
                .text_color(Palette::accent())
                .text_size(FontSize::XS)
                .font_weight(FontWeight::SEMIBOLD)
                .child(count.to_string()),
        )
    })
}
