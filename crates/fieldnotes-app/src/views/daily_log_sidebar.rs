use fieldnotes_core::CoverageStatus;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{Sizable, h_flex, v_flex};
use gpui_kit::*;

use crate::state::{DailyLogSection, SidebarFilter};
use crate::theme::{FontSize, Palette, Radius, Spacing, semantic_pill_colors};
use crate::views::app_shell::AppShell;

pub fn render_daily_log_sidebar(shell: &AppShell, cx: &mut Context<AppShell>) -> impl IntoElement {
    let total_count = shell.state.observations.len();
    let unresolved_count = shell.state.unresolved_inbox_count();
    let starred_count = shell
        .state
        .observations
        .iter()
        .filter(|o| o.starred)
        .count();
    let active_section = shell.state.daily_log_section;
    let active_sidebar = shell.state.daily_log_filter.sidebar;
    let selected_student_id = shell.state.daily_log_filter.selected_student_id;
    let selected_tag_ids = shell.state.daily_log_filter.selected_tag_ids.clone();
    let domain_tags = shell.state.domain_tags.clone();
    let radar_entries = shell.state.coverage_radar.clone();
    let target = shell.state.settings.coverage_radar_target;

    v_flex()
        .id("daily-log-sidebar")
        .w(px(264.0))
        .flex_shrink_0()
        .h_full()
        .gap(Spacing::LG)
        .overflow_y_scrollbar()
        .child(
            // Quick Filters: All Observations / Starred
            v_flex()
                .w_full()
                .p(Spacing::MD)
                .gap(Spacing::XS)
                .rounded(Radius::LG)
                .bg(Palette::surface())
                .border_1()
                .border_color(Palette::border())
                .child(
                    div()
                        .pb(Spacing::XS)
                        .text_size(FontSize::XS)
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(Palette::text_muted())
                        .child("FILTERS"),
                )
                .child(sidebar_filter_row(
                    "sidebar-filter-all",
                    "All Observations",
                    total_count,
                    false,
                    active_section == DailyLogSection::AllObservations
                        && active_sidebar == SidebarFilter::AllObservations,
                    cx.listener(|this, _, window, cx| {
                        this.state
                            .set_daily_log_section(DailyLogSection::AllObservations);
                        this.state
                            .daily_log_filter
                            .set_sidebar(SidebarFilter::AllObservations);
                        if this.state.search.is_active() {
                            this.clear_search(window, cx);
                        } else {
                            cx.notify();
                        }
                    }),
                ))
                .child(sidebar_filter_row(
                    "sidebar-unsorted-inbox",
                    "Unsorted",
                    unresolved_count,
                    unresolved_count > 0,
                    active_section == DailyLogSection::Unsorted,
                    cx.listener(|this, _, window, cx| {
                        this.state.set_daily_log_section(DailyLogSection::Unsorted);
                        if this.state.search.is_active() {
                            this.clear_search(window, cx);
                        } else {
                            cx.notify();
                        }
                    }),
                ))
                .child(sidebar_filter_row(
                    "sidebar-filter-starred",
                    "★ Starred",
                    starred_count,
                    false,
                    active_section == DailyLogSection::AllObservations
                        && active_sidebar == SidebarFilter::Starred,
                    cx.listener(|this, _, window, cx| {
                        this.state
                            .set_daily_log_section(DailyLogSection::AllObservations);
                        this.state
                            .daily_log_filter
                            .set_sidebar(SidebarFilter::Starred);
                        if this.state.search.is_active() {
                            this.clear_search(window, cx);
                        } else {
                            cx.notify();
                        }
                    }),
                )),
        )
        .child(
            // Domain Tag filter chips
            v_flex()
                .w_full()
                .p(Spacing::MD)
                .gap(Spacing::SM)
                .rounded(Radius::LG)
                .bg(Palette::surface())
                .border_1()
                .border_color(Palette::border())
                .child(
                    h_flex()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .child(
                            div()
                                .text_size(FontSize::XS)
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(Palette::text_muted())
                                .child("DOMAIN TAGS"),
                        )
                        .child(if selected_tag_ids.is_empty() {
                            div().into_any_element()
                        } else {
                            Button::new("clear-tag-filters-btn")
                                .ghost()
                                .xsmall()
                                .label("Clear")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.state.daily_log_filter.clear_tags();
                                    cx.notify();
                                }))
                                .into_any_element()
                        }),
                )
                .child(h_flex().flex_wrap().gap(Spacing::XS).children(
                    domain_tags.into_iter().map(|tag| {
                        let tag_id = tag.id;
                        let is_selected = selected_tag_ids.contains(&tag_id);
                        let (bg, fg) = semantic_pill_colors(&tag.color_token);
                        let mut chip = div()
                            .id(SharedString::from(format!("sidebar-tag-{tag_id}")))
                            .px(Spacing::SM)
                            .py(px(3.0))
                            .rounded(Radius::PILL)
                            .cursor_pointer()
                            .border_1()
                            .text_size(FontSize::XS)
                            .font_weight(if is_selected {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::MEDIUM
                            })
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.state
                                    .set_daily_log_section(DailyLogSection::AllObservations);
                                this.state.daily_log_filter.toggle_tag(tag_id);
                                if this.state.search.is_active() {
                                    this.clear_search(window, cx);
                                } else {
                                    cx.notify();
                                }
                            }));

                        if is_selected {
                            chip = chip.bg(bg).text_color(fg).border_color(fg);
                        } else {
                            chip = chip
                                .bg(Palette::surface_subtle())
                                .text_color(Palette::text_secondary())
                                .border_color(Palette::border());
                        }

                        chip.child(format!("#{}", tag.name))
                    }),
                )),
        )
        .child(
            // Coverage Radar: active Students sorted lowest-count first
            v_flex()
                .w_full()
                .p(Spacing::MD)
                .gap(Spacing::SM)
                .rounded(Radius::LG)
                .bg(Palette::surface())
                .border_1()
                .border_color(Palette::border())
                .child(
                    h_flex()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .child(
                            div()
                                .text_size(FontSize::XS)
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(Palette::text_muted())
                                .child("COVERAGE RADAR"),
                        )
                        .child(
                            div()
                                .text_size(FontSize::XS)
                                .text_color(Palette::text_muted())
                                .child(format!("target {target}/mo")),
                        ),
                )
                .child(if radar_entries.is_empty() {
                    div()
                        .text_size(FontSize::XS)
                        .text_color(Palette::text_muted())
                        .child("No active students in this Class yet.")
                        .into_any_element()
                } else {
                    v_flex()
                        .w_full()
                        .gap(px(4.0))
                        .children(radar_entries.into_iter().map(|entry| {
                            let student_id = entry.student.id;
                            let is_selected = selected_student_id == Some(student_id);
                            let (avatar_bg, avatar_fg) =
                                semantic_pill_colors(&entry.student.avatar_color);
                            let initial = entry
                                .student
                                .short_name
                                .chars()
                                .next()
                                .unwrap_or('?')
                                .to_uppercase()
                                .to_string();
                            let dot_color = match entry.status {
                                CoverageStatus::Zero => Palette::radar_zero(),
                                CoverageStatus::Low => Palette::radar_low(),
                                CoverageStatus::Good => Palette::radar_good(),
                            };

                            let mut row = h_flex()
                                .id(SharedString::from(format!("radar-student-{student_id}")))
                                .w_full()
                                .px(Spacing::SM)
                                .py(px(6.0))
                                .rounded(Radius::MD)
                                .cursor_pointer()
                                .justify_between()
                                .items_center()
                                .border_1()
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.state
                                        .set_daily_log_section(DailyLogSection::AllObservations);
                                    this.state.daily_log_filter.toggle_student(student_id);
                                    if this.state.search.is_active() {
                                        this.clear_search(window, cx);
                                    } else {
                                        cx.notify();
                                    }
                                }));

                            if is_selected {
                                row = row
                                    .bg(Palette::accent_soft())
                                    .border_color(Palette::accent());
                            } else {
                                row = row.bg(Palette::surface()).border_color(Palette::surface());
                            }

                            row.child(
                                h_flex()
                                    .gap(Spacing::SM)
                                    .items_center()
                                    .child(
                                        div()
                                            .w(px(24.0))
                                            .h(px(24.0))
                                            .rounded(Radius::PILL)
                                            .bg(avatar_bg)
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .text_size(FontSize::XS)
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(avatar_fg)
                                            .child(initial),
                                    )
                                    .child(
                                        div()
                                            .text_size(FontSize::SM)
                                            .font_weight(if is_selected {
                                                FontWeight::SEMIBOLD
                                            } else {
                                                FontWeight::MEDIUM
                                            })
                                            .text_color(Palette::text_primary())
                                            .child(entry.student.short_name),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .gap(Spacing::SM)
                                    .items_center()
                                    .child(
                                        div()
                                            .text_size(FontSize::XS)
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(Palette::text_secondary())
                                            .child(entry.observation_count.to_string()),
                                    )
                                    .child(
                                        div()
                                            .w(px(8.0))
                                            .h(px(8.0))
                                            .rounded(Radius::PILL)
                                            .bg(dot_color),
                                    ),
                            )
                        }))
                        .into_any_element()
                }),
        )
}

fn sidebar_filter_row(
    id: &'static str,
    label: &'static str,
    count: usize,
    highlight_badge: bool,
    active: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let mut row = h_flex()
        .id(id)
        .w_full()
        .px(Spacing::SM)
        .py(px(6.0))
        .rounded(Radius::MD)
        .cursor_pointer()
        .justify_between()
        .items_center()
        .on_click(on_click);

    if active {
        row = row.bg(Palette::accent_soft()).text_color(Palette::accent());
    } else {
        row = row.text_color(Palette::text_primary());
    }

    let badge = if highlight_badge {
        div()
            .px(px(6.0))
            .py(px(1.0))
            .rounded(Radius::PILL)
            .bg(Palette::milestone_bg())
            .text_color(Palette::milestone_fg())
            .text_size(FontSize::XS)
            .font_weight(FontWeight::SEMIBOLD)
            .child(count.to_string())
    } else {
        div()
            .text_size(FontSize::XS)
            .text_color(if active {
                Palette::accent()
            } else {
                Palette::text_muted()
            })
            .child(count.to_string())
    };

    row.child(
        div()
            .text_size(FontSize::SM)
            .font_weight(if active {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::MEDIUM
            })
            .child(label),
    )
    .child(badge)
}
