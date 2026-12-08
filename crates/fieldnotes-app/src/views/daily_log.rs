use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{Sizable, h_flex, v_flex};
use gpui_kit::*;
use time::OffsetDateTime;

use crate::state::group_observations_by_date;
use crate::theme::{FontSize, Palette, Radius, Spacing};
use crate::views::app_shell::AppShell;
use crate::views::observation_card::render_observation_card;

pub fn render_daily_log(shell: &AppShell, cx: &mut Context<AppShell>) -> impl IntoElement {
    let today_local = OffsetDateTime::now_utc()
        .to_offset(shell.local_offset)
        .date();
    let groups =
        group_observations_by_date(&shell.state.observations, today_local, shell.local_offset);

    if groups.is_empty() {
        return v_flex()
            .w_full()
            .max_w(px(640.0))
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
                    .child("No observations logged for this month yet"),
            )
            .child(
                div()
                    .text_size(FontSize::SM)
                    .text_color(Palette::text_secondary())
                    .child("Press ⌘K or click + Quick Note to capture a classroom moment in under 5 seconds."),
            )
            .child(
                h_flex().child(
                    Button::new("empty-daily-log-cta")
                        .primary()
                        .small()
                        .label("+ Quick Note (⌘K)")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_quick_capture_modal(window, cx);
                        })),
                ),
            )
            .into_any_element();
    }

    let mut group_elements: Vec<AnyElement> = Vec::with_capacity(groups.len());
    for group in groups {
        let mut cards: Vec<AnyElement> = Vec::with_capacity(group.observations.len());
        for obs in &group.observations {
            cards.push(render_observation_card(shell, obs, cx).into_any_element());
        }
        group_elements.push(
            v_flex()
                .w_full()
                .gap(Spacing::SM)
                .child(
                    div()
                        .text_size(FontSize::XS)
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(Palette::text_muted())
                        .child(group.label),
                )
                .children(cards)
                .into_any_element(),
        );
    }

    v_flex()
        .id("daily-log-feed")
        .flex_1()
        .w_full()
        .max_w(px(760.0))
        .gap(Spacing::LG)
        .overflow_y_scrollbar()
        .children(group_elements)
        .into_any_element()
}
