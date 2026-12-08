use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{Sizable, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use time::OffsetDateTime;

use crate::state::{DailyLogSection, group_observations_by_date};
use crate::theme::{FontSize, Palette, Radius, Spacing};
use crate::views::app_shell::AppShell;
use crate::views::observation_card::render_observation_card;
use crate::views::unsorted::render_unsorted_view;

pub fn render_daily_log(shell: &AppShell, cx: &mut Context<AppShell>) -> impl IntoElement {
    let section = shell.state.daily_log_section;
    let main_pane = match section {
        DailyLogSection::AllObservations => render_observations_feed(shell, cx).into_any_element(),
        DailyLogSection::Unsorted => render_unsorted_view(shell, cx).into_any_element(),
    };

    h_flex()
        .flex_1()
        .w_full()
        .items_start()
        .gap(Spacing::XL)
        .child(render_daily_log_sidebar(shell, cx))
        .child(main_pane)
}

fn render_daily_log_sidebar(shell: &AppShell, cx: &mut Context<AppShell>) -> impl IntoElement {
    let section = shell.state.daily_log_section;
    let unresolved_count = shell.state.unresolved_inbox_count();

    v_flex()
        .w(px(220.0))
        .flex_shrink_0()
        .p(Spacing::MD)
        .gap(Spacing::XS)
        .rounded(Radius::LG)
        .bg(Palette::surface())
        .border_1()
        .border_color(Palette::border())
        .child(
            div()
                .px(Spacing::SM)
                .pb(Spacing::XS)
                .text_size(FontSize::XS)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(Palette::text_muted())
                .child("VIEWS"),
        )
        .child(sidebar_nav_row(
            "sidebar-all-observations",
            "All Observations",
            None,
            section == DailyLogSection::AllObservations,
            cx.listener(|this, _, _, cx| {
                this.state
                    .set_daily_log_section(DailyLogSection::AllObservations);
                cx.notify();
            }),
        ))
        .child(sidebar_nav_row(
            "sidebar-unsorted-inbox",
            "Unsorted",
            (unresolved_count > 0).then_some(unresolved_count),
            section == DailyLogSection::Unsorted,
            cx.listener(|this, _, _, cx| {
                this.state.set_daily_log_section(DailyLogSection::Unsorted);
                cx.notify();
            }),
        ))
}

fn sidebar_nav_row(
    id: &'static str,
    label: &'static str,
    badge_count: Option<usize>,
    active: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let mut row = h_flex()
        .id(id)
        .w_full()
        .px(Spacing::SM)
        .py(px(6.0))
        .rounded(Radius::SM)
        .justify_between()
        .items_center()
        .cursor_pointer()
        .text_size(FontSize::SM)
        .on_click(on_click);

    if active {
        row = row
            .bg(Palette::accent_soft())
            .text_color(Palette::accent())
            .font_weight(FontWeight::SEMIBOLD);
    } else {
        row = row
            .text_color(Palette::text_secondary())
            .font_weight(FontWeight::MEDIUM);
    }

    row.child(label).when_some(badge_count, |this, count| {
        this.child(
            div()
                .px(px(6.0))
                .py(px(1.0))
                .rounded(Radius::PILL)
                .bg(Palette::milestone_bg())
                .text_color(Palette::milestone_fg())
                .text_size(FontSize::XS)
                .font_weight(FontWeight::SEMIBOLD)
                .child(count.to_string()),
        )
    })
}

fn render_observations_feed(shell: &AppShell, cx: &mut Context<AppShell>) -> impl IntoElement {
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
