mod classes_tab;
mod preferences_tab;
mod students_tab;
mod tags_tab;

use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{Icon, IconName, Sizable, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::state::SettingsTab;
use crate::theme::{FontSize, Palette, Spacing};
use crate::views::app_shell::AppShell;
use crate::views::components::error_banner;

use self::classes_tab::render_classes_tab;
use self::preferences_tab::render_preferences_tab;
use self::students_tab::render_students_tab;
use self::tags_tab::render_domain_tags_tab;

const SETTINGS_DRAWER_WIDTH: f32 = 540.0;

pub fn render_settings_sheet(
    shell: &AppShell,
    drawer_progress: f32,
    scrim_progress: f32,
    reduced_motion: bool,
    cx: &mut Context<AppShell>,
) -> impl IntoElement {
    let tab = shell.state.settings_tab;
    let is_open = shell.state.settings_open;
    let drawer_progress = drawer_progress.clamp(0.0, 1.0);
    let scrim_progress = scrim_progress.clamp(0.0, 1.0);

    let drawer = v_flex()
        .w(px(SETTINGS_DRAWER_WIDTH))
        .h_full()
        .bg(Palette::surface())
        .border_l_1()
        .border_color(Palette::border())
        .shadow_lg()
        .when(reduced_motion, |this| {
            this.mr(px(0.0)).opacity(drawer_progress)
        })
        .when(!reduced_motion, |this| {
            this.mr(px(-SETTINGS_DRAWER_WIDTH * (1.0 - drawer_progress)))
        })
        .when(is_open, |this| {
            // Stop clicks inside the drawer from reaching the scrim dismiss handler.
            this.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        })
        .child(render_sheet_header(cx))
        .child(render_sheet_tabs(tab, cx))
        .when_some(shell.state.status_error.clone(), |this, err| {
            this.child(div().mx(Spacing::LG).mt(Spacing::SM).child(error_banner(
                "settings-dismiss-error",
                err,
                cx,
            )))
        })
        .child(
            v_flex()
                .id("settings-sheet-body")
                .flex_1()
                .min_h_0()
                .overflow_y_scrollbar()
                .p(Spacing::LG)
                .gap(Spacing::LG)
                .child(match tab {
                    SettingsTab::Classes => render_classes_tab(shell, cx).into_any_element(),
                    SettingsTab::Students => render_students_tab(shell, cx).into_any_element(),
                    SettingsTab::DomainTags => render_domain_tags_tab(shell, cx).into_any_element(),
                    SettingsTab::Preferences => {
                        render_preferences_tab(shell, cx).into_any_element()
                    }
                }),
        );

    div()
        .id("settings-sheet-scrim")
        .absolute()
        .inset_0()
        .overflow_hidden()
        .bg(Palette::overlay_scrim_at(scrim_progress))
        .flex()
        .justify_end()
        .when(is_open, |this| {
            this.on_click(cx.listener(|this, _, _, cx| {
                this.state.close_settings();
                cx.notify();
            }))
        })
        .child(drawer)
}

fn render_sheet_header(cx: &mut Context<AppShell>) -> impl IntoElement {
    h_flex()
        .w_full()
        .px(Spacing::LG)
        .py(Spacing::MD)
        .justify_between()
        .items_center()
        .border_b_1()
        .border_color(Palette::border())
        .child(
            div()
                .text_size(FontSize::LG)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(Palette::text_primary())
                .child("Class & Roster Settings"),
        )
        .child(
            Button::new("close-settings-btn")
                .ghost()
                .small()
                .icon(Icon::new(IconName::Close).small())
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.close_settings();
                    cx.notify();
                })),
        )
}

fn render_sheet_tabs(active: SettingsTab, cx: &mut Context<AppShell>) -> impl IntoElement {
    let tabs = [
        ("tab-classes", "Classes", SettingsTab::Classes),
        ("tab-students", "Students", SettingsTab::Students),
        ("tab-tags", "Domain Tags", SettingsTab::DomainTags),
        ("tab-prefs", "Coverage Radar", SettingsTab::Preferences),
    ];

    h_flex()
        .w_full()
        .px(Spacing::LG)
        .pt(Spacing::SM)
        .gap(Spacing::SM)
        .border_b_1()
        .border_color(Palette::border())
        .children(tabs.into_iter().map(|(id, label, target)| {
            let is_active = active == target;
            div()
                .id(id)
                .pb(Spacing::SM)
                .px(Spacing::XS)
                .cursor_pointer()
                .text_size(FontSize::SM)
                .font_weight(if is_active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .text_color(if is_active {
                    Palette::accent()
                } else {
                    Palette::text_secondary()
                })
                .when(!is_active, |this| {
                    this.hover(|s| s.text_color(Palette::text_primary()))
                })
                .border_b_2()
                .border_color(if is_active {
                    Palette::accent()
                } else {
                    Palette::transparent()
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.state.set_settings_tab(target);
                    cx.notify();
                }))
                .child(label)
        }))
}

pub(super) fn section_label(text: &str) -> impl IntoElement {
    div()
        .text_size(FontSize::XS)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(Palette::text_muted())
        .child(text.to_owned())
}

pub(super) fn field_label(text: &str) -> impl IntoElement {
    div()
        .text_size(FontSize::XS)
        .font_weight(FontWeight::MEDIUM)
        .text_color(Palette::text_secondary())
        .child(text.to_owned())
}
