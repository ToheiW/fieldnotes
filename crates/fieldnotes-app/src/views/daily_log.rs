use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{Icon, IconName, Sizable, h_flex, v_flex};
use gpui_kit::*;
use time::OffsetDateTime;

use crate::state::{DailyLogSection, SidebarFilter, group_observations_by_date};
use crate::theme::{FontSize, Palette, Radius, Spacing, semantic_pill_colors};
use crate::views::app_shell::AppShell;
use crate::views::daily_log_sidebar::render_daily_log_sidebar;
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
        .min_h_0()
        .w_full()
        .items_stretch()
        .gap(Spacing::XL)
        .child(render_daily_log_sidebar(shell, cx))
        .child(main_pane)
}

fn render_observations_feed(shell: &AppShell, cx: &mut Context<AppShell>) -> impl IntoElement {
    let today_local = OffsetDateTime::now_utc()
        .to_offset(shell.local_offset)
        .date();
    let visible_observations = shell.state.visible_daily_log_observations();
    let groups = group_observations_by_date(&visible_observations, today_local, shell.local_offset);
    let search_active = shell.state.search.is_active();
    let has_filters = shell.state.daily_log_filter.has_active_filters();

    let mut feed_column = v_flex()
        .flex_1()
        .min_h_0()
        .h_full()
        .w_full()
        .max_w(px(760.0))
        .gap(Spacing::MD);

    if search_active {
        feed_column =
            feed_column.child(render_search_banner(shell, visible_observations.len(), cx));
    } else if has_filters {
        feed_column = feed_column.child(render_active_filters_bar(shell, cx));
    }

    if groups.is_empty() {
        let empty_card = if search_active {
            render_empty_search_card(&shell.state.search.query, cx).into_any_element()
        } else if has_filters {
            render_empty_filtered_card(cx).into_any_element()
        } else {
            render_empty_month_card(cx).into_any_element()
        };
        feed_column = feed_column.child(empty_card);
    } else {
        let mut group_elements: Vec<AnyElement> = Vec::with_capacity(groups.len());
        for group in groups {
            let count = group.observations.len();
            let count_label = if count == 1 {
                "1 note".to_owned()
            } else {
                format!("{count} notes")
            };
            let mut cards: Vec<AnyElement> = Vec::with_capacity(count);
            for obs in &group.observations {
                cards.push(render_observation_card(shell, obs, cx).into_any_element());
            }
            group_elements.push(
                v_flex()
                    .w_full()
                    .gap(Spacing::SM)
                    .child(
                        h_flex()
                            .w_full()
                            .gap(Spacing::SM)
                            .items_center()
                            .child(
                                div()
                                    .text_size(FontSize::SM)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(Palette::text_secondary())
                                    .child(group.label),
                            )
                            .child(
                                div()
                                    .text_size(FontSize::XS)
                                    .text_color(Palette::text_muted())
                                    .child(count_label),
                            )
                            .child(div().flex_1().h(px(1.0)).bg(Palette::border())),
                    )
                    .children(cards)
                    .into_any_element(),
            );
        }
        feed_column = feed_column.child(
            v_flex()
                .id("daily-log-feed")
                .flex_1()
                .min_h_0()
                .w_full()
                .gap(Spacing::LG)
                .overflow_y_scrollbar()
                .children(group_elements),
        );
    }

    feed_column
}

fn render_search_banner(
    shell: &AppShell,
    result_count: usize,
    cx: &mut Context<AppShell>,
) -> impl IntoElement {
    let query = shell.state.search.query.trim().to_owned();
    let status = if shell.state.search.loading {
        format!("Searching all months for \"{query}\"...")
    } else {
        let noun = if result_count == 1 {
            "observation"
        } else {
            "observations"
        };
        format!("{result_count} {noun} matching \"{query}\" across all months")
    };

    h_flex()
        .w_full()
        .px(Spacing::MD)
        .py(Spacing::SM)
        .rounded(Radius::MD)
        .bg(Palette::accent_soft())
        .border_1()
        .border_color(Palette::accent())
        .justify_between()
        .items_center()
        .child(
            div()
                .text_size(FontSize::SM)
                .font_weight(FontWeight::MEDIUM)
                .text_color(Palette::accent())
                .child(status),
        )
        .child(
            Button::new("clear-search-banner-btn")
                .ghost()
                .xsmall()
                .label("Clear Search")
                .on_click(cx.listener(|this, _, window, cx| {
                    this.clear_search(window, cx);
                })),
        )
}

fn render_active_filters_bar(shell: &AppShell, cx: &mut Context<AppShell>) -> impl IntoElement {
    let mut chips: Vec<AnyElement> = Vec::new();

    if shell.state.daily_log_filter.sidebar == SidebarFilter::Starred {
        chips.push(
            h_flex()
                .id("active-filter-starred")
                .px(Spacing::SM)
                .py(px(3.0))
                .gap(Spacing::XS)
                .items_center()
                .rounded(Radius::PILL)
                .cursor_pointer()
                .bg(Palette::accent_soft())
                .text_color(Palette::accent())
                .border_1()
                .border_color(Palette::transparent())
                .hover(|s| s.border_color(Palette::accent()))
                .text_size(FontSize::XS)
                .font_weight(FontWeight::MEDIUM)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state
                        .daily_log_filter
                        .set_sidebar(SidebarFilter::AllObservations);
                    cx.notify();
                }))
                .child(
                    Icon::new(IconName::StarFill)
                        .xsmall()
                        .text_color(Palette::accent()),
                )
                .child("Starred")
                .child(
                    Icon::new(IconName::Close)
                        .xsmall()
                        .text_color(Palette::accent()),
                )
                .into_any_element(),
        );
    }

    if let Some(student) = shell.state.selected_student() {
        let (bg, fg) = semantic_pill_colors(&student.avatar_color);
        let label = format!("Student: {}", student.short_name);
        chips.push(
            h_flex()
                .id("active-filter-student")
                .px(Spacing::SM)
                .py(px(3.0))
                .gap(Spacing::XS)
                .items_center()
                .rounded(Radius::PILL)
                .cursor_pointer()
                .bg(bg)
                .text_color(fg)
                .border_1()
                .border_color(Palette::transparent())
                .hover(move |s| s.border_color(fg))
                .text_size(FontSize::XS)
                .font_weight(FontWeight::MEDIUM)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.daily_log_filter.clear_student();
                    cx.notify();
                }))
                .child(label)
                .child(Icon::new(IconName::Close).xsmall().text_color(fg))
                .into_any_element(),
        );
    }

    for &tag_id in &shell.state.daily_log_filter.selected_tag_ids {
        if let Some(tag) = shell.state.domain_tags.iter().find(|t| t.id == tag_id) {
            let (bg, fg) = semantic_pill_colors(&tag.color_token);
            let label = format!("#{}", tag.name);
            chips.push(
                h_flex()
                    .id(SharedString::from(format!("active-filter-tag-{tag_id}")))
                    .px(Spacing::SM)
                    .py(px(3.0))
                    .gap(Spacing::XS)
                    .items_center()
                    .rounded(Radius::PILL)
                    .cursor_pointer()
                    .bg(bg)
                    .text_color(fg)
                    .border_1()
                    .border_color(Palette::transparent())
                    .hover(move |s| s.border_color(fg))
                    .text_size(FontSize::XS)
                    .font_weight(FontWeight::MEDIUM)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.state.daily_log_filter.toggle_tag(tag_id);
                        cx.notify();
                    }))
                    .child(label)
                    .child(Icon::new(IconName::Close).xsmall().text_color(fg))
                    .into_any_element(),
            );
        }
    }

    h_flex()
        .w_full()
        .px(Spacing::MD)
        .py(Spacing::SM)
        .rounded(Radius::MD)
        .bg(Palette::surface())
        .border_1()
        .border_color(Palette::border())
        .justify_between()
        .items_center()
        .child(h_flex().flex_wrap().gap(Spacing::XS).children(chips))
        .child(
            Button::new("clear-all-filters-btn")
                .ghost()
                .xsmall()
                .label("Clear filters")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.daily_log_filter.clear_all();
                    cx.notify();
                })),
        )
}

fn render_empty_search_card(query: &str, cx: &mut Context<AppShell>) -> impl IntoElement {
    let trimmed = query.trim().to_owned();
    v_flex()
        .w_full()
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
                .child(format!("No observations match \"{trimmed}\"")),
        )
        .child(
            div()
                .text_size(FontSize::SM)
                .text_color(Palette::text_secondary())
                .child("Search checks observation text, context/location, Student names & nicknames, and Domain Tags across every month in this Class."),
        )
        .child(
            h_flex().child(
                Button::new("empty-search-clear-btn")
                    .ghost()
                    .small()
                    .label("Clear Search")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.clear_search(window, cx);
                    })),
            ),
        )
}

fn render_empty_filtered_card(cx: &mut Context<AppShell>) -> impl IntoElement {
    v_flex()
        .w_full()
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
                .child("No observations match the active filters"),
        )
        .child(
            div()
                .text_size(FontSize::SM)
                .text_color(Palette::text_secondary())
                .child(
                    "Clear one or more sidebar filters to view the rest of this month's Daily Log.",
                ),
        )
        .child(
            h_flex().child(
                Button::new("empty-filter-clear-btn")
                    .ghost()
                    .small()
                    .label("Clear Filters")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.daily_log_filter.clear_all();
                        cx.notify();
                    })),
            ),
        )
}

fn render_empty_month_card(cx: &mut Context<AppShell>) -> impl IntoElement {
    v_flex()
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
}
