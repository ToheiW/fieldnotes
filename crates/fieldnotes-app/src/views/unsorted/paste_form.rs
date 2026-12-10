use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::Textarea;
use gpui_kit::component::{Disableable, Sizable, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::theme::{FontSize, Palette, Radius, Spacing};
use crate::views::app_shell::AppShell;

pub(super) fn render_paste_form(shell: &AppShell, cx: &mut Context<AppShell>) -> impl IntoElement {
    let is_empty = shell
        .unsorted_paste_input
        .read(cx)
        .value()
        .trim()
        .is_empty();

    v_flex()
        .w_full()
        .p(Spacing::LG)
        .gap(Spacing::SM)
        .rounded(Radius::LG)
        .bg(Palette::surface())
        .border_1()
        .border_color(Palette::border())
        .child(
            div()
                .text_size(FontSize::SM)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(Palette::text_primary())
                .child("Quick Paste"),
        )
        .child(
            div()
                .text_size(FontSize::XS)
                .text_color(Palette::text_muted())
                .child("Drop messy phone notes, WeChat snippets, or a voice transcript to triage later."),
        )
        .child(Textarea::new(&shell.unsorted_paste_input))
        .child(
            h_flex().w_full().justify_end().child(
                Button::new("unsorted-paste-save-btn")
                    .when(!is_empty, |btn| btn.primary())
                    .small()
                    .disabled(is_empty)
                    .label("Add to Unsorted")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.submit_unsorted_paste(window, cx);
                    })),
            ),
        )
}
