use gpui_kit::component::button::Button;
use gpui_kit::component::{Disableable, Icon, IconName, Sizable, h_flex, v_flex};
use gpui_kit::*;

use crate::theme::{FontSize, Palette, Radius, Spacing};
use crate::views::app_shell::AppShell;

use super::section_label;

pub(super) fn render_preferences_tab(
    shell: &AppShell,
    cx: &mut Context<AppShell>,
) -> impl IntoElement {
    let target = shell.state.settings.coverage_radar_target;

    v_flex()
        .gap(Spacing::MD)
        .p(Spacing::MD)
        .rounded(Radius::MD)
        .bg(Palette::canvas())
        .border_1()
        .border_color(Palette::border())
        .child(section_label("Coverage Radar Monthly Target"))
        .child(
            div()
                .text_size(FontSize::SM)
                .line_height(relative(1.5))
                .text_color(Palette::text_secondary())
                .child("Students below this non-duplicate monthly Observation count are highlighted in the Coverage Radar sidebar."),
        )
        .child(
            h_flex()
                .gap(Spacing::SM)
                .items_center()
                .child(
                    Button::new("target-dec-btn")
                        .outline()
                        .small()
                        .icon(Icon::new(IconName::Minus).xsmall())
                        .disabled(target <= 1)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if target > 1 {
                                this.update_coverage_target(target - 1, cx);
                            }
                        })),
                )
                .child(
                    div()
                        .min_w(px(40.0))
                        .px(Spacing::MD)
                        .py(Spacing::XS)
                        .rounded(Radius::SM)
                        .bg(Palette::surface())
                        .border_1()
                        .border_color(Palette::border())
                        .text_center()
                        .text_size(FontSize::LG)
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(Palette::text_primary())
                        .child(target.to_string()),
                )
                .child(
                    Button::new("target-inc-btn")
                        .outline()
                        .small()
                        .icon(Icon::new(IconName::Plus).xsmall())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.update_coverage_target(target + 1, cx);
                        })),
                )
                .child(
                    div()
                        .ml(Spacing::XS)
                        .text_size(FontSize::SM)
                        .text_color(Palette::text_muted())
                        .child("observations / month"),
                ),
        )
}
