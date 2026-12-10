use fieldnotes_core::{DomainTag, Observation, YearMonth};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{Icon, IconName, Sizable, h_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use time::UtcOffset;

use crate::state::{QuickCaptureDateChoice, format_local_date_time_label};
use crate::theme::{FontSize, Palette, Radius, Spacing, semantic_pill_colors};
use crate::views::app_shell::AppShell;

/// Applies cohesive tactile press feedback to a `.relative()` interactive pill's `.active(...)`
/// style. Uses `top(px(1.0))` on a relative element so press-down shifts paint only without
/// reflowing siblings; omits spatial movement when `reduced_motion` is enabled.
pub fn pill_press_style(
    style: StyleRefinement,
    pressed_bg: Hsla,
    reduced_motion: bool,
) -> StyleRefinement {
    if reduced_motion {
        style.bg(pressed_bg).opacity(0.9)
    } else {
        style.bg(pressed_bg).opacity(0.88).top(px(1.0))
    }
}

pub fn toggle_pill(
    id: impl Into<ElementId>,
    label: &'static str,
    active: bool,
    reduced_motion: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let pressed_bg = if active {
        Palette::accent_soft_active()
    } else {
        Palette::surface_active()
    };
    let mut el = div()
        .id(id)
        .relative()
        .px(Spacing::MD)
        .py(Spacing::XS)
        .rounded(Radius::PILL)
        .cursor_pointer()
        .text_size(FontSize::XS)
        .font_weight(FontWeight::MEDIUM)
        .border_1()
        .on_click(on_click);

    if active {
        el = el
            .bg(Palette::accent_soft())
            .text_color(Palette::accent())
            .border_color(Palette::accent())
            .hover(|s| {
                s.border_color(Palette::accent_hover())
                    .text_color(Palette::accent_hover())
            });
    } else {
        el = el
            .bg(Palette::surface())
            .text_color(Palette::text_secondary())
            .border_color(Palette::border())
            .hover(|s| {
                s.bg(Palette::surface_hover())
                    .border_color(Palette::border_strong())
            });
    }

    el.active(move |s| pill_press_style(s, pressed_bg, reduced_motion))
        .child(label)
}

pub fn date_choice_picker(
    id_prefix: &'static str,
    date_choice: QuickCaptureDateChoice,
    custom_date_input: &Entity<InputState>,
    reduced_motion: bool,
    on_select: impl Fn(&mut AppShell, QuickCaptureDateChoice, &mut Context<AppShell>) + Copy + 'static,
    cx: &mut Context<AppShell>,
) -> impl IntoElement {
    let choices = [
        ("today", "Today", QuickCaptureDateChoice::Today),
        ("yesterday", "Yesterday", QuickCaptureDateChoice::Yesterday),
        ("custom", "Custom date", QuickCaptureDateChoice::Custom),
    ];

    h_flex()
        .w_full()
        .gap(Spacing::SM)
        .items_center()
        .child(
            div()
                .text_size(FontSize::XS)
                .font_weight(FontWeight::MEDIUM)
                .text_color(Palette::text_secondary())
                .child("When:"),
        )
        .children(choices.into_iter().map(|(suffix, label, choice)| {
            let active = date_choice == choice;
            let pressed_bg = if active {
                Palette::accent_soft_active()
            } else {
                Palette::surface_active()
            };
            let mut el = div()
                .id(SharedString::from(format!("{id_prefix}-{suffix}")))
                .relative()
                .px(Spacing::SM)
                .py(Spacing::XS)
                .rounded(Radius::SM)
                .cursor_pointer()
                .text_size(FontSize::XS)
                .font_weight(FontWeight::MEDIUM)
                .border_1()
                .on_click(cx.listener(move |this, _, _, cx| {
                    on_select(this, choice, cx);
                    cx.notify();
                }));

            if active {
                el = el
                    .bg(Palette::accent_soft())
                    .text_color(Palette::accent())
                    .border_color(Palette::accent())
                    .hover(|s| {
                        s.border_color(Palette::accent_hover())
                            .text_color(Palette::accent_hover())
                    });
            } else {
                el = el
                    .bg(Palette::surface())
                    .text_color(Palette::text_secondary())
                    .border_color(Palette::border())
                    .hover(|s| {
                        s.bg(Palette::surface_hover())
                            .border_color(Palette::border_strong())
                    });
            }
            el.active(move |s| pill_press_style(s, pressed_bg, reduced_motion))
                .child(label)
        }))
        .when(date_choice == QuickCaptureDateChoice::Custom, |this| {
            this.child(div().w(px(140.0)).child(Input::new(custom_date_input)))
        })
}

pub fn color_token_picker(
    id_prefix: &'static str,
    tokens: &'static [&'static str],
    selected: &str,
    on_select: impl Fn(&mut AppShell, &'static str) + Copy + 'static,
    cx: &mut Context<AppShell>,
) -> impl IntoElement {
    h_flex()
        .gap(Spacing::XS)
        .items_center()
        .children(tokens.iter().enumerate().map(|(idx, &token)| {
            let (bg, fg) = semantic_pill_colors(token);
            let is_chosen = selected == token;
            div()
                .id((id_prefix, idx))
                .px(Spacing::SM)
                .py(px(3.0))
                .rounded(Radius::PILL)
                .cursor_pointer()
                .bg(bg)
                .text_color(fg)
                .text_size(FontSize::XS)
                .border_1()
                .border_color(if is_chosen {
                    Palette::text_primary()
                } else {
                    Palette::transparent()
                })
                .hover(move |s| {
                    if is_chosen {
                        s.border_color(Palette::text_primary())
                    } else {
                        s.border_color(Palette::border_strong())
                    }
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    on_select(this, token);
                    cx.notify();
                }))
                .child(token)
        }))
}

pub fn error_banner(
    id: &'static str,
    message: String,
    cx: &mut Context<AppShell>,
) -> impl IntoElement {
    h_flex()
        .w_full()
        .px(Spacing::MD)
        .py(Spacing::SM)
        .gap(Spacing::SM)
        .rounded(Radius::SM)
        .bg(Palette::danger_soft())
        .border_1()
        .border_color(Palette::danger())
        .justify_between()
        .items_center()
        .child(
            Icon::new(IconName::CircleAlert)
                .small()
                .text_color(Palette::danger()),
        )
        .child(
            div()
                .flex_1()
                .text_color(Palette::danger())
                .text_size(FontSize::SM)
                .child(message),
        )
        .child(
            Button::new(id)
                .ghost()
                .xsmall()
                .label("Dismiss")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.clear_error();
                    cx.notify();
                })),
        )
}

pub fn evidence_metadata_row(
    obs: &Observation,
    active_month: YearMonth,
    local_offset: UtcOffset,
) -> impl IntoElement {
    let is_rollover = !obs.observed_at.starts_with(&active_month.to_string());
    let timestamp_label = format_local_date_time_label(&obs.observed_at, local_offset);

    h_flex()
        .gap(Spacing::XS)
        .items_center()
        .child(
            div()
                .text_size(FontSize::XS)
                .text_color(Palette::text_muted())
                .child(timestamp_label),
        )
        .when(obs.is_quote, |row| {
            row.child(
                div()
                    .px(px(6.0))
                    .py(px(1.0))
                    .rounded(Radius::PILL)
                    .bg(Palette::quote_border())
                    .text_size(FontSize::XS)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(Palette::text_primary())
                    .child("Quote"),
            )
        })
        .when(obs.is_milestone, |row| {
            row.child(
                div()
                    .px(px(6.0))
                    .py(px(1.0))
                    .rounded(Radius::PILL)
                    .bg(Palette::milestone_bg())
                    .text_size(FontSize::XS)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(Palette::milestone_fg())
                    .child("Milestone"),
            )
        })
        .when(is_rollover, |row| {
            row.child(
                div()
                    .px(px(6.0))
                    .py(px(1.0))
                    .rounded(Radius::PILL)
                    .bg(Palette::surface_subtle())
                    .text_size(FontSize::XS)
                    .text_color(Palette::text_secondary())
                    .child("Prior Month"),
            )
        })
}

pub fn domain_tag_pills(tags: &[DomainTag]) -> impl IntoElement {
    h_flex()
        .flex_wrap()
        .gap(Spacing::XS)
        .items_center()
        .children(tags.iter().map(|tag| {
            let (tag_bg, tag_fg) = semantic_pill_colors(&tag.color_token);
            div()
                .px(px(6.0))
                .py(px(1.0))
                .rounded(Radius::PILL)
                .bg(tag_bg)
                .text_color(tag_fg)
                .text_size(FontSize::XS)
                .child(format!("#{}", tag.name))
        }))
}

#[cfg(test)]
mod tests {
    use gpui_kit::{Length, StyleRefinement, px};

    use super::pill_press_style;
    use crate::theme::Palette;

    #[test]
    fn pill_press_style_nudges_down_and_dims_in_normal_motion() {
        let style = pill_press_style(StyleRefinement::default(), Palette::surface_active(), false);
        assert_eq!(style.opacity, Some(0.88));
        assert_eq!(style.inset.top, Some(Length::Definite(px(1.0).into())));
        assert!(style.background.is_some());
    }

    #[test]
    fn pill_press_style_omits_spatial_shift_under_reduced_motion() {
        let style = pill_press_style(
            StyleRefinement::default(),
            Palette::accent_soft_active(),
            true,
        );
        assert_eq!(style.opacity, Some(0.9));
        assert_eq!(style.inset.top, None);
        assert!(style.background.is_some());
    }
}
